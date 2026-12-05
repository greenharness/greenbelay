+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# work-overlap sees writes made through Bash

## Question

On 2026-11-30 a duplicate of decisions `code-size-signals` t10 was written
in `greenbelay-wt-t10-size`, beside a live `greenbelay-wt-size-notice`
doing the same ticket, and `work-overlap` never fired: the edits went
through Bash (python and sed heredoc writes), and the rule reads only Edit,
MultiEdit and Write. Should `work-overlap` also fire on a Bash command that
writes into a tracked file of a repository another live session works in,
and how does it tell a write from a read without false alarms?

## Look at

- `crates/greenbelay-guard/src/rules/work_overlap.rs` and the activity reader
  it shares with `greenbelay board` (`docs/board.md` § `work-overlap`).
- The shell analysis's write targets (redirects `>`/`>>`, `tee`, `sed -i`,
  `python - <<EOF` with `open(..., "w")` is opaque) and how
  `workspace-root-write` already reads Bash write targets.
- The plan "A plan names its ticket" (decisions
  `docs/plans/2026-11-30-a-plan-names-its-ticket.md`), which left this out of
  scope; `claim` now asks the board, so this is the last of the four misses.

## Answer looks like

A plan: which Bash write shapes count (redirect, `tee`, `sed -i`, a known
writer), what an opaque write does (nothing, or a journalled `unknown`), the
stance it ships at, and a backtest count over 30 days of how often a Bash
write landed in a repository with another live session, with false-positive
samples read.

## Resolution

gist: yes, journal a Bash write at observe first; advise only when the write lands in a worktree a live peer shares or whose branch names the same ticket. A bare "same repository" would fire on 65% of sessions.

decided-by: agent (ADR-0080); reopen: set status = "open" in docs/programmes/follow-ups/t11-work-overlap-sees-bash-writes.md

**Which Bash shapes count.** Four are writes into a path the command names:
`>` and `>>` to a file, `tee [-a] <file>`, `sed -i` / `perl -i` on a file,
and a script run from a heredoc (`python - <<EOF`) that calls
`open(..., "w"|"a")` or `write_text`. The first three give a target the shell
analysis already extracts (as `workspace-root-write` does); the target is
resolved against the command's `cd` or the cwd. A target under `/tmp`,
`/var`, `/dev` or `$HOME` state is not a tracked file and does not count. The
script shape has no knowable target: it is an **opaque write**. An opaque
write is journalled as `unknown` and says nothing to the person. It is also
what the 2026-11-30 incident used (python and sed heredocs), so the opaque
shape must still reach the same decision as a known target, by the worktree
the command runs in (its `cd` or cwd), not by the file.

**False alarms.** A `>` inside a quoted commit message, a heredoc body, a
`2>&1`, a `-> ` in prose, and a `cat > /tmp/x` all look like writes to a
regex. The shell analysis already parses redirects as tokens, so reuse its
write targets and never grep the command text. Reads (`cat f`, `sed -n`,
`grep`, `git`) never match.

**Stance.** Observe first (journal only, no message), ceiling advise as the
rule's today. The reason is the backtest below: "another live session in the
same repository" is true for most Bash writes, because a programme drive
deliberately runs sibling worktrees of one repository. The 2026-11-30
duplicate was not two sessions in one repository: it was two worktrees on one
ticket. So the advice fires only when the written worktree is **shared** with
a live peer, or the peer's branch or plan names the **same ticket** (the
`ticket:` key the board already reads, and `claim` already asks). Everything
else stays a journal line. Promote to advise after a week of journal if the
firings read as true.

**Backtest** (30 days of transcripts, 753 sessions, 2,507 Bash tool calls
whose command matched a write shape with a non-scratch target; "live peer" =
another session with any tool call in the same repository, worktrees merged,
in the preceding 2 h; `/tmp/t11bt/bt2.py`, a heuristic over command text, not
the shell analysis):

| shape | writes | with a live peer |
|---|---|---|
| redirect | 1,768 | 1,265 |
| python/heredoc write | 1,198 | 836 |
| `sed -i` | 89 | 71 |
| `tee` | 7 | 5 |

(a call can match two shapes). Counted once per session and repository, as
the rule tells once: 549 pairs, 359 (65%) with a live peer at the first
write. Read 25 samples: the majority are programme-sibling worktrees
(greengate-wt-f32 beside f40/f44/f53, duro-app-wt-t24 beside t26), which are
true "peer in the repository" and not duplicate work; the rest are false
positives of the heuristic (a `>` in a commit message, `cd /tmp` scratch whose
cwd was in a repository). None of the 25 was a same-ticket duplicate, so the
shared-worktree/same-ticket narrowing is what makes it worth advising. The
transcripts cannot say which peer shared a worktree or ticket, so the count of
narrowed firings is left to the observe journal.

**Follow-up (build, one session):** a task ticket, `work-overlap` reads Bash
write targets from the shell analysis, journals `work-overlap` (observe) with
shape `redirect|tee|sed-i|script` and `shared-worktree|same-ticket|repo-only`,
advises only on the first two cases, `docs/board.md` § `work-overlap` updated.
