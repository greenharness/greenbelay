#!/usr/bin/env python3
"""release_rerun.py reruns only a release that failed on unacquired jobs.

Run: python3 -I scripts/test_release_rerun.py (CI's `rust` job and
`make lint` do). Standard library only; Python 3.11 or later.
"""

import json
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parent / "release_rerun.py"


def job(name, conclusion, runner="r1", steps=("success",), end="10:05:00"):
    return {
        "name": name,
        "conclusion": conclusion,
        "runner_name": runner,
        "steps": [{"conclusion": c} for c in steps],
        "created_at": "2026-12-14T10:00:00Z",
        "completed_at": f"2026-12-14T{end}Z",
    }


def stuck(name="build (aarch64-apple-darwin)", end="10:15:01"):
    return job(name, "cancelled", runner=None, steps=(), end=end)


class ReleaseRerun(unittest.TestCase):
    def run_script(self, jobs, wrap=True):
        with tempfile.NamedTemporaryFile("w", suffix=".json") as f:
            json.dump({"jobs": jobs} if wrap else jobs, f)
            f.flush()
            p = subprocess.run([sys.executable, "-I", str(SCRIPT), f.name],
                               capture_output=True, text=True)
        return p.returncode, p.stdout.strip()

    def test_unacquired_only_reruns(self):
        rc, out = self.run_script([job("guard", "success"), stuck(),
                                   job("publish", "skipped", None, ())])
        self.assertEqual((rc, out), (0, "rerun: 1 job(s) not acquired"))

    def test_bare_list_is_read(self):
        self.assertEqual(self.run_script([stuck()], wrap=False)[0], 0)

    def test_real_failure_is_never_rerun(self):
        rc, out = self.run_script([stuck(), job("build (x86_64-unknown-linux-gnu)", "failure")])
        self.assertEqual(rc, 1)
        self.assertIn("real failure in build (x86_64-unknown-linux-gnu)", out)

    def test_cancelled_by_hand_is_not_unacquired(self):
        self.assertEqual(self.run_script([stuck(end="10:03:00")])[0], 1)

    def test_cancelled_with_a_runner_is_not_unacquired(self):
        self.assertEqual(self.run_script([job("build", "cancelled", end="10:15:01")])[0], 1)

    def test_cancelled_with_a_step_run_is_not_unacquired(self):
        j = stuck()
        j["steps"] = [{"conclusion": "success"}]
        self.assertEqual(self.run_script([j])[0], 1)

    def test_nothing_failed(self):
        self.assertEqual(self.run_script([job("guard", "success")]), (1, "skip: no failed job"))

    def test_wait_boundary(self):
        self.assertEqual(self.run_script([stuck(end="10:14:00")])[0], 0)
        self.assertEqual(self.run_script([stuck(end="10:13:59")])[0], 1)

    def test_missing_completed_at_is_not_unacquired(self):
        j = stuck()
        del j["completed_at"]
        self.assertEqual(self.run_script([j])[0], 1)

    def test_null_steps_still_unacquired(self):
        j = stuck()
        j["steps"] = None
        self.assertEqual(self.run_script([j])[0], 0)

    def test_timed_out_beside_stuck_is_real(self):
        self.assertEqual(self.run_script([stuck(), job("b", "timed_out")])[0], 1)

    def test_empty_list_skips(self):
        self.assertEqual(self.run_script([])[0], 1)

    def test_unreadable_input_is_an_error_not_a_skip(self):
        with tempfile.NamedTemporaryFile("w", suffix=".json") as f:
            p = subprocess.run([sys.executable, "-I", str(SCRIPT), f.name],
                               capture_output=True, text=True)
        self.assertEqual(p.returncode, 3)

    def test_two_unacquired_jobs(self):
        rc, out = self.run_script([stuck(), stuck("verify-brew")])
        self.assertEqual((rc, out), (0, "rerun: 2 job(s) not acquired"))


if __name__ == "__main__":
    unittest.main()
