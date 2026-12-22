#!/usr/bin/env python3
"""Recount how `greenbelay change-cause` judges the PRs merged in one month.

    change_cause_recount.py --binary <greenbelay> --repo <owner/name>
                            [--month YYYY-MM] [--limit N] [--timeout SECONDS]

Run from a checkout whose `origin` serves refs/pull/<n>/head. Each PR's head
is checked out in a temporary worktree and judged with `--base <merge>^1`, so
the diff is the whole PR for a merge, squash or rebase merge and the plans
are read as the gate saw them. The counts are retrospective: the current
checker over the PR's current title and body.

Exit 0 reported, 1 a gh, git or checker failure (no counts), 2 usage.
"""

import argparse
import dataclasses
import datetime
import enum
import json
import os
import re
import signal
import subprocess
import sys
import tempfile

# GitHub's search returns at most this many results: a larger limit could not
# tell a cut list from a whole one.
SEARCH_CAP = 1000
# Seconds any one gh, git or checker call may take, unless --timeout says.
DEFAULT_TIMEOUT_SECONDS = 300


class Verdict(enum.Enum):
    NAMED = "named"
    EXEMPT = "exempt"
    EXEMPT_BY_TYPE = "exempt-by-type"
    REFUSED = "refused"
    NOT_HARNESS = "not-harness"


@dataclasses.dataclass(frozen=True)
class PullRequest:
    number: int
    title: str
    body: str
    url: str
    merge_oid: str


class Failed(Exception):
    pass


def run(argv, timeout_seconds, cwd=None, ok=(0,)):
    try:
        done = subprocess.run(
            argv, cwd=cwd, capture_output=True, text=True, errors="replace",
            stdin=subprocess.DEVNULL, timeout=timeout_seconds,
            env=dict(os.environ, GIT_TERMINAL_PROMPT="0"))
    except subprocess.TimeoutExpired as error:
        raise Failed(f"{' '.join(argv[:4])} did not finish in "
                     f"{timeout_seconds} s") from error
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


def merged_prs(repo, first, last, limit, timeout_seconds):
    out = run(["gh", "pr", "list", "--repo", repo, "--base", "main",
               "--state", "merged", "--search", f"merged:{first}..{last}",
               "--limit", str(limit), "--json",
               "number,title,body,url,mergeCommit"], timeout_seconds)
    try:
        listed = json.loads(out)
    except ValueError as error:
        raise Failed(f"gh pr list printed no JSON: {error}") from error
    if not isinstance(listed, list):
        raise Failed("gh pr list printed no list")
    if len(listed) >= limit:
        raise Failed(f"gh pr list returned {len(listed)} PRs, the limit: "
                     "some may be missing")
    return [pull_request(listed_pr) for listed_pr in listed]


def pull_request(listed_pr):
    """One `gh pr list` item, checked: it is another program's output."""
    try:
        pr = PullRequest(listed_pr["number"], listed_pr["title"],
                         listed_pr["body"] or "", listed_pr["url"],
                         listed_pr["mergeCommit"]["oid"])
    except (KeyError, TypeError) as error:
        raise Failed(f"gh pr list item lacks a field ({error!r}): "
                     f"{str(listed_pr)[:200]}") from error
    texts = (pr.title, pr.body, pr.url, pr.merge_oid)
    if not (isinstance(pr.number, int)
            and all(isinstance(text, str) for text in texts)
            and re.fullmatch(r"[0-9a-f]{40,64}", pr.merge_oid)):
        raise Failed(f"gh pr list item has a bad field: {str(listed_pr)[:200]}")
    return pr


def judge(binary, tree, body_file, pr, timeout_seconds):
    run(["git", "fetch", "-q", "origin", f"refs/pull/{pr.number}/head"],
        timeout_seconds, cwd=tree)
    run(["git", "checkout", "-q", "--detach", "FETCH_HEAD"], timeout_seconds,
        cwd=tree)
    with open(body_file, "w", encoding="utf-8") as file:
        file.write(pr.body)
    out = run([binary, "change-cause", "--json", f"--title={pr.title}",
               f"--body-file={body_file}", f"--base={pr.merge_oid}^1"],
              timeout_seconds, cwd=tree, ok=(0, 1))
    try:
        return Verdict(json.loads(out)["verdict"])
    except (ValueError, KeyError, TypeError) as error:
        raise Failed("the checker printed no known verdict") from error


def recount(binary, prs, timeout_seconds):
    """[(pr, verdict)], in one temporary worktree removed on every exit."""
    with tempfile.TemporaryDirectory(prefix="change-cause-") as scratch:
        tree = os.path.join(scratch, "tree")
        body = os.path.join(scratch, "body.md")
        judged = []
        try:
            run(["git", "worktree", "add", "-q", "--detach", tree, "HEAD"],
                timeout_seconds)
            for pr in prs:
                try:
                    verdict = judge(binary, tree, body, pr, timeout_seconds)
                    judged.append((pr, verdict))
                except Failed as error:
                    raise Failed(f"#{pr.number}: {error}") from error
        finally:
            remove_worktree(tree, timeout_seconds)
        return judged


def remove_worktree(tree, timeout_seconds):
    """A failure here is said, never raised: it must not replace the error or
    the signal that is already unwinding. Twice --force: a killed `worktree
    add` leaves its entry locked."""
    if not os.path.exists(tree):
        return
    try:
        run(["git", "worktree", "remove", "--force", "--force", tree],
            timeout_seconds)
    except Failed as error:
        print(f"warning: {error}; run `git worktree prune`", file=sys.stderr)


def link_text(title):
    """A PR title is untrusted: it must not end the link or add markup."""
    flat = " ".join(title.split())
    return re.sub(r"([\\`*_\[\]<>|])", r"\\\1", flat)


def report(month, version, judged):
    counts = {v: sum(1 for _, got in judged if got is v) for v in Verdict}
    named = counts[Verdict.NAMED]
    fixes = named + counts[Verdict.REFUSED]
    share = f"{100 * named // fixes}%" if fixes else "n/a (0 judged)"
    lines = [f"## change-cause recount, {month}", "",
             f"Checker: {version}. PRs listed: {len(judged)}.", "",
             "| verdict | PRs |", "|---|---|"]
    lines += [f"| {v.value} | {counts[v]} |" for v in Verdict]
    lines += ["", f"Named share, named/(named+refused): {share}", ""]
    for pr, verdict in judged:
        if verdict is Verdict.REFUSED:
            lines.append(f"- refused: [#{pr.number} "
                         f"{link_text(pr.title)}]({pr.url})")
    lines += ["", "Retrospective: the current checker over each PR's current "
              "title and body. A refused PR is a candidate escape, not proof "
              "that it merged red."]
    return "\n".join(lines) + "\n"


def interrupted(signum, _frame):
    print(f"change-cause recount: stopped by signal {signum}",
          file=sys.stderr)
    # Raised as an exception so the worktree's `finally` runs.
    sys.exit(128 + signum)


def main(argv=None, today=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--binary", required=True)
    parser.add_argument("--repo", required=True)
    parser.add_argument("--month", default="")
    parser.add_argument("--limit", type=int, default=SEARCH_CAP)
    parser.add_argument("--timeout", type=float,
                        default=DEFAULT_TIMEOUT_SECONDS)
    args = parser.parse_args(argv)
    today = today or datetime.datetime.now(datetime.timezone.utc).date()
    try:
        month, first, last = month_range(args.month, today)
    except ValueError as error:
        parser.error(str(error))
    if not 1 <= args.limit <= SEARCH_CAP:
        parser.error(f"--limit is 1 to {SEARCH_CAP}")
    if not 0 < args.timeout < float("inf"):
        parser.error("--timeout is a number of seconds above 0")
    signal.signal(signal.SIGTERM, interrupted)
    signal.signal(signal.SIGINT, interrupted)
    binary = os.path.abspath(args.binary)
    try:
        version = run([binary, "--version"], args.timeout).strip()
        prs = merged_prs(args.repo, first, last, args.limit, args.timeout)
        judged = recount(binary, prs, args.timeout)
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
