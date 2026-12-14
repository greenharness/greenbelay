#!/usr/bin/env python3
"""release_rerun.py decides whether a failed Release run is worth one rerun.

Reads the run's attempt's jobs JSON (`attempts/<n>/jobs`: the object GitHub returns, or
its `jobs` list) from the file named by argv[1] and prints one line:

    rerun: <n> job(s) not acquired
    skip: <reason>

Exit 0 means rerun the failed jobs (at least one failed job, every one
unacquired; skipped jobs are ignored), 1 means leave the run alone, 2 is a
usage error and 3 an unreadable input: only 0 and 1 are decisions. A job counts
as NOT ACQUIRED when GitHub never gave it a runner: conclusion `cancelled`, no
`runner_name`, no step with a conclusion, and about 15 minutes between
`created_at` and `completed_at` (t46's signature). Any other failed, cancelled
or timed-out job is a real failure, and one of those means no rerun at all.
Standard library only; Python 3.11 or later.
"""

import json
import sys
from datetime import datetime

# GitHub gives up on placing a macOS job after about 15 minutes. A job
# cancelled sooner was superseded or cancelled by a person: not ours to rerun.
MIN_WAIT_SECONDS = 14 * 60
BAD = {"failure", "cancelled", "timed_out", "action_required", "startup_failure"}


def _parse_timestamp(text):
    return datetime.fromisoformat(text.replace("Z", "+00:00"))


def unacquired(job):
    if job.get("conclusion") != "cancelled" or job.get("runner_name"):
        return False
    if any(s.get("conclusion") for s in job.get("steps") or []):
        return False
    try:
        wait = (_parse_timestamp(job["completed_at"]) - _parse_timestamp(job["created_at"])).total_seconds()
    except (KeyError, TypeError, ValueError):
        return False
    return wait >= MIN_WAIT_SECONDS


def decide(jobs):
    bad = [j for j in jobs if j.get("conclusion") in BAD]
    if not bad:
        return False, "no failed job"
    real = [j for j in bad if not unacquired(j)]
    if real:
        return False, "real failure in " + ", ".join(sorted(j.get("name", "?") for j in real))
    return True, f"{len(bad)} job(s) not acquired"


def main(argv):
    if len(argv) != 2:
        print("usage: release_rerun.py <jobs.json>", file=sys.stderr)
        return 2
    try:
        with open(argv[1]) as f:
            document = json.load(f)
        jobs = document["jobs"] if isinstance(document, dict) else document
        ok, why = decide(jobs)
    except Exception as e:  # a crash must not look like a skip (exit 1)
        print(f"error: {type(e).__name__}: {e}", file=sys.stderr)
        return 3
    print(("rerun: " if ok else "skip: ") + why)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
