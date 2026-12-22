"""Tests of change_cause_recount.py: a real git repository, `gh` and the
checker stubbed (no build). The checker's own diff and plan handling is
covered by tests/change_cause.rs.

Run: python3 -I scripts/test_change_cause_recount.py (CI's `rust` job and
`make lint` do).
"""

import datetime
import importlib.util
import json
import os
import signal
import subprocess
import sys
import tempfile
import time
import unittest

SCRIPT = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                      "change_cause_recount.py")
SPEC = importlib.util.spec_from_file_location("change_cause_recount", SCRIPT)
recount = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(recount)

GH = """#!/bin/sh
printf '%s\\n' "$*" >> "$STUB/gh.log"
[ -e "$STUB/gh.fail" ] && { echo boom >&2; exit 4; }
cat "$STUB/prs.json"
"""

# Refuses a diff that holds a rules/ path, and records each diff it read.
CHECKER = """#!{python}
import json, os, signal, subprocess, sys, time
if sys.argv[1] == "--version":
    print("greenbelay 9.9.9"); sys.exit(0)
stub = os.environ["STUB"]
base = [a for a in sys.argv if a.startswith("--base=")][0][7:]
paths = subprocess.check_output(
    ["git", "diff", "--name-only", base + "...HEAD"], text=True).split()
with open(stub + "/diffs.log", "a") as log:
    log.write(" ".join(paths) + "\\n")
mode = os.environ.get("MODE", "")
# A good verdict first: only the exit status may make these fail.
if mode in ("exit2", "exit101", "signal"):
    print('{{"verdict": "not-harness"}}', flush=True)
if mode == "exit2": sys.exit(2)
if mode == "exit101": sys.exit(101)
if mode == "signal": os.kill(os.getpid(), signal.SIGKILL)
if mode == "junk": print("not json"); sys.exit(0)
if mode == "hang":
    open(stub + "/hanging", "w").close(); time.sleep(30)
refused = any(p.startswith("rules/") for p in paths)
print(json.dumps({{"verdict": "refused" if refused else "not-harness"}}))
sys.exit(1 if refused else 0)
"""


class Recount(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.root = scratch.name
        self.stub = os.path.join(self.root, "stub")
        self.repo = os.path.join(self.root, "repo")
        origin = os.path.join(self.root, "origin.git")
        os.makedirs(self.stub)
        self.env = dict(os.environ, STUB=self.stub,
                        PATH=self.stub + os.pathsep + os.environ["PATH"],
                        GIT_CONFIG_GLOBAL=os.devnull,
                        GIT_CONFIG_NOSYSTEM="1",
                        GIT_AUTHOR_NAME="a", GIT_AUTHOR_EMAIL="a@b",
                        GIT_COMMITTER_NAME="a", GIT_COMMITTER_EMAIL="a@b")
        self.env.pop("GITHUB_STEP_SUMMARY", None)
        self.executable("gh", GH)
        self.executable("greenbelay", CHECKER.format(python=sys.executable))
        self.git("init", "-q", "--bare", origin, cwd=self.root)
        self.git("init", "-q", "-b", "main", self.repo, cwd=self.root)
        self.git("remote", "add", "origin", origin)
        fork = self.commit("README.md")
        # PR 1, rebase-merged: the harness change is its first commit.
        self.git("checkout", "-q", "-b", "pr1")
        self.commit("rules/a.rs")
        head1 = self.commit("docs/a.md")
        self.git("checkout", "-q", "main")
        self.commit("other.md")
        self.git("cherry-pick", fork + "..pr1")
        merge1 = self.git("rev-parse", "HEAD")
        # PR 2, merged with a merge commit.
        self.git("checkout", "-q", "-b", "pr2")
        head2 = self.commit("src/b.rs")
        self.git("checkout", "-q", "main")
        self.git("merge", "-q", "--no-ff", "-m", "merge", "pr2")
        merge2 = self.git("rev-parse", "HEAD")
        self.git("push", "-q", "origin", "main", head1 + ":refs/pull/1/head",
                 head2 + ":refs/pull/2/head")
        self.prs([self.pr(1, "fix: [a](x) <b>", merge1),
                  self.pr(2, "fix: b", merge2)])

    def executable(self, name, text):
        path = os.path.join(self.stub, name)
        with open(path, "w") as file:
            file.write(text)
        os.chmod(path, 0o755)

    def git(self, *args, cwd=None):
        return subprocess.check_output(["git", *args], cwd=cwd or self.repo,
                                       env=self.env, text=True).strip()

    def commit(self, path):
        full = os.path.join(self.repo, path)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w") as file:
            file.write(path)
        self.git("add", path)
        self.git("commit", "-q", "-m", path)
        return self.git("rev-parse", "HEAD")

    def pr(self, number, title, merge):
        return {"number": number, "title": title, "body": "",
                "url": f"https://x/{number}", "mergeCommit": {"oid": merge}}

    def prs(self, prs):
        with open(os.path.join(self.stub, "prs.json"), "w") as file:
            json.dump(prs, file)

    def argv(self, *args):
        return [sys.executable, "-I", SCRIPT, "--binary",
                os.path.join(self.stub, "greenbelay"), "--repo", "o/r",
                "--month", "2026-11", *args]

    def script(self, *args, **env):
        return subprocess.run(self.argv(*args), cwd=self.repo, text=True,
                              env=dict(self.env, **env), capture_output=True)

    def worktrees(self):
        return self.git("worktree", "list")

    def test_counts_whole_prs_and_removes_the_worktree(self):
        before = self.worktrees()
        summary = os.path.join(self.root, "summary.md")
        done = self.script(GITHUB_STEP_SUMMARY=summary)
        self.assertEqual(done.returncode, 0, done.stderr)
        for line in ("| refused | 1 |", "| not-harness | 1 |",
                     "PRs listed: 2", "greenbelay 9.9.9", ": 0%",
                     r"- refused: [#1 fix: \[a\](x) \<b\>](https://x/1)",
                     "candidate escape"):
            self.assertIn(line, done.stdout)
        with open(summary) as file:
            self.assertEqual(file.read(), done.stdout)
        with open(os.path.join(self.stub, "diffs.log")) as file:
            self.assertEqual(file.read().splitlines(),
                             ["docs/a.md rules/a.rs", "src/b.rs"])
        with open(os.path.join(self.stub, "gh.log")) as file:
            self.assertIn("merged:2026-11-01..2026-11-30", file.read())
        self.assertEqual(self.worktrees(), before)

    def test_no_judged_fix_has_no_share(self):
        with open(os.path.join(self.stub, "prs.json")) as file:
            self.prs(json.load(file)[1:])
        self.assertIn("n/a (0 judged)", self.script().stdout)

    def assert_no_counts(self, done, code=1):
        self.assertEqual(done.returncode, code, done.stderr)
        self.assertEqual(done.stdout, "")
        self.assertTrue(done.stderr.strip())

    def test_a_checker_failure_prints_no_counts(self):
        before = self.worktrees()
        for mode, said in (("exit2", "exited 2"), ("exit101", "exited 101"),
                           ("signal", "exited -9"), ("junk", "verdict")):
            with self.subTest(mode):
                done = self.script(MODE=mode)
                self.assert_no_counts(done)
                self.assertIn(said, done.stderr)
                self.assertIn("#1:", done.stderr)
        self.assertEqual(self.worktrees(), before)

    def test_a_gh_git_or_list_failure_prints_no_counts(self):
        before = self.worktrees()
        self.assert_no_counts(self.script("--limit", "2"))
        open(os.path.join(self.stub, "gh.fail"), "w").close()
        self.assert_no_counts(self.script())
        os.remove(os.path.join(self.stub, "gh.fail"))
        self.prs([self.pr(77, "fix: no such pull ref", "0" * 40)])
        self.assert_no_counts(self.script())
        self.assertEqual(self.worktrees(), before)

    def test_a_bad_gh_item_is_named(self):
        for merge in (None, {}, {"oid": "-x"}):
            with self.subTest(merge=merge):
                listed_pr = self.pr(5, "fix: x", "0" * 40)
                listed_pr["mergeCommit"] = merge
                self.prs([listed_pr])
                done = self.script()
                self.assert_no_counts(done)
                self.assertIn("gh pr list item", done.stderr)

    def test_a_stuck_call_is_cut_off(self):
        before = self.worktrees()
        done = self.script("--timeout", "3", MODE="hang")
        self.assert_no_counts(done)
        self.assertIn("did not finish in 3", done.stderr)
        self.assertIn("change-cause --json", done.stderr)
        self.assertEqual(self.worktrees(), before)

    def test_bad_arguments_are_usage(self):
        for args in (("--month", "2026-13"), ("--month", "nov"),
                     ("--month", "2026-1"), ("--limit", "0"),
                     ("--limit", "1001"), ("--timeout", "0"),
                     ("--timeout", "nan"), ("--timeout", "inf")):
            with self.subTest(args):
                self.assert_no_counts(self.script(*args), code=2)

    def test_the_default_month_in_january_is_december(self):
        month, first, last = recount.month_range("", datetime.date(2027, 1, 1))
        self.assertEqual((month, str(first), str(last)),
                         ("2026-12", "2026-12-01", "2026-12-31"))

    def test_sigterm_removes_the_worktree(self):
        before = self.worktrees()
        process = subprocess.Popen(
            self.argv(), cwd=self.repo, env=dict(self.env, MODE="hang"),
            stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.addCleanup(process.kill)
        marker = os.path.join(self.stub, "hanging")
        deadline = time.monotonic() + 30
        while not os.path.exists(marker) and time.monotonic() < deadline:
            time.sleep(0.05)
        self.assertTrue(os.path.exists(marker), "the checker never ran")
        process.send_signal(signal.SIGTERM)
        out, _ = process.communicate(timeout=60)
        self.assertEqual((process.returncode, out), (143, b""))
        self.assertEqual(self.worktrees(), before)


if __name__ == "__main__":
    unittest.main()
