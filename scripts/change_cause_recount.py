#!/usr/bin/env python3
"""Recount how `greenbelay change-cause` judges the PRs merged in one month.

    change_cause_recount.py --binary <greenbelay> --repo <owner/name>
                            [--month YYYY-MM] [--limit N]

Run from a checkout whose `origin` serves refs/pull/<n>/head. Each PR's head
is checked out in a temporary worktree and judged with `--base <merge>^1`, so
the diff is the whole PR for a merge, squash or rebase merge and the plans
are read as the gate saw them. The counts are retrospective: the current
checker over the PR's current title and body.

Exit 0 reported, 1 a gh, git or checker failure (no counts), 2 usage.
"""

import argparse
import datetime
import json
import os
import re
import signal
import subprocess
import sys
import tempfile

VERDICTS = ("named", "exempt", "exempt-by-type", "refused", "not-harness")


class Failed(Exception):
    pass


def run(argv, cwd=None, ok=(0,)):
    try:
        done = subprocess.run(argv, cwd=cwd, capture_output=True, text=True,
                              errors="replace")
    except OSError as error:
        raise Failed(f"cannot run {argv[0]}: {error}") from error
    if done.returncode not in ok:
        raise Failed(f"{' '.join(argv[:4])} exited {done.returncode}: "
                     f"{done.stderr.strip()}")
    return done.stdout


def month_range(month, today):
    """(month, first day, last day); an empty month is the one before today."""
    if not month:
        last = today.replace(day=1) - datetime.timedelta(days=1)
        month = f"{last.year:04}-{last.month:02}"
    if not re.fullmatch(r"[0-9]{4}-(0[1-9]|1[0-2])", month):
        raise ValueError(f"month {month!r} is not YYYY-MM")
    first = datetime.date(int(month[:4]), int(month[5:]), 1)
    following = (first + datetime.timedelta(days=32)).replace(day=1)
    return month, first, following - datetime.timedelta(days=1)


def merged_prs(repo, first, last, limit):
    out = run(["gh", "pr", "list", "--repo", repo, "--base", "main",
               "--state", "merged", "--search", f"merged:{first}..{last}",
               "--limit", str(limit), "--json",
               "number,title,body,url,mergeCommit"])
    try:
        prs = json.loads(out)
    except ValueError as error:
        raise Failed(f"gh pr list printed no JSON: {error}") from error
    if len(prs) >= limit:
        raise Failed(f"gh pr list returned {len(prs)} PRs, the limit: "
                     "some may be missing")
    return prs


def judge(binary, tree, body_file, pr):
    run(["git", "fetch", "-q", "origin", f"refs/pull/{pr['number']}/head"],
        cwd=tree)
    run(["git", "checkout", "-q", "--detach", "FETCH_HEAD"], cwd=tree)
    with open(body_file, "w", encoding="utf-8") as file:
        file.write(pr.get("body") or "")
    out = run([binary, "change-cause", "--json", f"--title={pr['title']}",
               f"--body-file={body_file}",
               f"--base={pr['mergeCommit']['oid']}^1"], cwd=tree, ok=(0, 1))
    try:
        verdict = json.loads(out)["verdict"]
    except (ValueError, KeyError, TypeError) as error:
        raise Failed(f"#{pr['number']}: the checker printed no verdict") from error
    if verdict not in VERDICTS:
        raise Failed(f"#{pr['number']}: unknown verdict {verdict!r}")
    return verdict


def recount(binary, prs):
    """[(pr, verdict)], in one temporary worktree removed on every exit."""
    with tempfile.TemporaryDirectory(prefix="change-cause-") as scratch:
        tree = os.path.join(scratch, "tree")
        run(["git", "worktree", "add", "-q", "--detach", tree, "HEAD"])
        try:
            body = os.path.join(scratch, "body.md")
            return [(pr, judge(binary, tree, body, pr)) for pr in prs]
        finally:
            run(["git", "worktree", "remove", "--force", tree])


def link_text(title):
    """A PR title is untrusted: it must not end the link or add markup."""
    flat = " ".join(title.split())
    return re.sub(r"([\\`*_\[\]<>|])", r"\\\1", flat)


def report(month, version, judged):
    counts = {v: sum(1 for _, got in judged if got == v) for v in VERDICTS}
    fixes = counts["named"] + counts["refused"]
    share = f"{100 * counts['named'] // fixes}%" if fixes else "n/a (0 judged)"
    lines = [f"## change-cause recount, {month}", "",
             f"Checker: {version}. PRs listed: {len(judged)}.", "",
             "| verdict | PRs |", "|---|---|"]
    lines += [f"| {v} | {counts[v]} |" for v in VERDICTS]
    lines += ["", f"Named share, named/(named+refused): {share}", ""]
    for pr, verdict in judged:
        if verdict == "refused":
            lines.append(f"- refused: [#{pr['number']} "
                         f"{link_text(pr['title'])}]({pr['url']})")
    lines += ["", "Retrospective: the current checker over each PR's current "
              "title and body. A refused PR is a candidate escape, not proof "
              "that it merged red."]
    return "\n".join(lines) + "\n"


def interrupted(signum, _frame):
    # Raised as an exception so the worktree's `finally` runs.
    sys.exit(128 + signum)


def main(argv=None, today=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--binary", required=True)
    parser.add_argument("--repo", required=True)
    parser.add_argument("--month", default="")
    parser.add_argument("--limit", type=int, default=1000)
    args = parser.parse_args(argv)
    today = today or datetime.datetime.now(datetime.timezone.utc).date()
    try:
        month, first, last = month_range(args.month, today)
    except ValueError as error:
        parser.error(str(error))
    signal.signal(signal.SIGTERM, interrupted)
    signal.signal(signal.SIGINT, interrupted)
    binary = os.path.abspath(args.binary)
    try:
        version = run([binary, "--version"]).strip()
        judged = recount(binary, merged_prs(args.repo, first, last, args.limit))
    except Failed as error:
        print(f"change-cause recount of {month} failed: {error}",
              file=sys.stderr)
        return 1
    text = report(month, version, judged)
    sys.stdout.write(text)
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a", encoding="utf-8") as file:
            file.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
