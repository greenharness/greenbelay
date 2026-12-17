---
status: done
branch: prog/mechanical-verbs/t12-plan-panel-write-comment
repos: [greenbelay]
adrs: []
ticket: decisions:mechanical-verbs/t12-plan-panel-write-comment
plan-id: p-01MA1FK2NW6B1598BWW45GC5AF
---
# plan-panel writes the machine comment

## Review panel

👉 **Decide:** none — approve if one atomic write of `plan-id:` and the comment is the right shape for the verb.
📍 greenbelay · 1 phase · 1 PR · next: Phase 1. Panel: backend, rust, unix, tui (sonnet-5-5).
**Changed by review:** `plan_id::ensure_with` makes one write; raw `adds=` parse; usage text, stdout/stderr contract and more tests.
**Verdicts:** r1 four approve-with-changes; r2 two approve-with-changes; 9 carried; words 669 → 1046 (×1.56, fixes of blocking or unverifiable statements); remove 0, merge 0.
📄 Full reviews: [2026-12-17-plan-panel-write-comment.reviews.md](2026-12-17-plan-panel-write-comment.reviews.md)

## Goal

G3 of the mechanical-verbs programme: plan-review bookkeeping needs no hand-typed JSON and no hand-assembled seat prompts. Invariant: `repos` and `adds` stay the agent's judgement; the hook's checks are not weakened.

An agent types the plan's last line, `<!-- panel: repos=… adds=… reviewers=… body-sha=… -->`, by hand, and gets `reviewers=` and `body-sha=` wrong or stale. `greenbelay plan-panel --write-comment` writes it: the agent supplies `repos` and `adds`; the verb computes the rest.

## Non-goals

- Seat prompts (`--seats`, `--brief`) and `plan-review section` are t11 and t13.
- No change to what the plan-review-panel hook parses or accepts, and no release (t14).

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: one flag and one stderr line, no screen)

## Behaviour

- `greenbelay plan-panel --write-comment [--repos a,b] [--adds ui,cli] <plan.md>` writes the machine comment as the plan's last line, replacing an existing comment there and otherwise appending after one blank line. On every exit 0 it prints the comment line, and only that, on stdout (copy-pasteable, the same on a repeat run), and one plain-text line on stderr: `plan-panel: wrote <file>` (with ` (assigned plan-id …)` when the id was added) or `plan-panel: <file> already current`. The file is written before stdout is, so a closed pipe (SIGPIPE, as for every greenbelay command) leaves it whole.
- `reviewers=` is every role of the full panel for the plan's seats (the roles of its classes, not the delta `plan-panel` lists, so a refresh on `panel=current` still names them), comma-separated and sorted, `lang:<x>` kept as such; nothing in the repositories parses `reviewers=`, so the form is the skills' own. `body-sha=` is the 12-character body sha. Both are computed exactly as `plan-panel` computes them, so a plan written by the verb is judged current by the hook with no edit.
- `--repos` and `--adds` are the agent's judgement. When the plan already has a comment, a missing `--repos` or `--adds` keeps that comment's value (its raw `adds=` tokens, unexpanded; `plan_comment.rs` parses them itself because `meta()` expands them through `seat_class`, and it shares the validation wording with `meta()`; a test keeps `adds=large` across a refresh), so step 7's refresh is `plan-panel --write-comment <plan>` alone. With no comment and no `--repos`, exit 2. An invalid repository name or `adds` value exits 2 with the same wording as the comment parser, and nothing is written. `--adds ""` clears the adds.
- The first write also gives the plan its `plan-id:`, as `plan-panel` does. A second run with the same inputs leaves the file byte-identical. Editing the body and running it again refreshes `body-sha=`; editing only `## Review panel` or the comment does not change it.
- Order: the comment is built in memory, the seats and the sha are computed on that text, and only then does the verb write once. A new `plan_id::ensure_with(plan_file, on_disk, new_text)` takes the ledger lock, re-reads the file and refuses it when it differs from `on_disk`, and writes `with_id(new_text, id)` atomically, so the `plan-id:` and the comment land in one write (`ensure` compares the file with the text it is given and cannot be passed the commented text). The temp file is created in the plan's directory and renamed over it, and removed on error. When the panel cannot be computed, or the plan changed under the verb, nothing is written, not even a `plan-id:`, exit 1; each reason names the cause and the next command (an unresolvable repository is named, rerun with a corrected `--repos`; a changed plan, rerun the same command). `body-sha=` does not cover front matter, so adding the `plan-id:` does not stale it. A machine comment anywhere but the last line exits 1 naming the line; the replaced last-line comment keeps the bytes after it, and a plan with no trailing newline gets exactly one.
- Flags: the flag loop in `run_plan_panel` learns `--write-comment` (mode) and `--adds` (value) and loosens the `--repos` guard to either mode; `--write-comment` is a mode flag like `--code-review`; `--adds` takes a value (`--adds=` and `--adds ""` clear it). `--repos` here replaces a differing comment; the `--code-review` rule that the comment wins does not apply.
- Exit 0 written or already current, 1 failure, 2 usage error. `--write-comment` conflicts with `--code-review` (exit 2). `-C`, `--base` stay `--code-review` only. Three usage errors, each exit 2: "-C and --base need --code-review", "--repos needs --code-review or --write-comment", "--adds needs --write-comment"; and "two modes" for both mode flags. `PLAN_PANEL_USAGE` documents `--write-comment`, `--adds` (`--adds=` is the form shown; a trailing `--adds` exits 2 with "needs a value"), the reworded `--repos` line and the exit codes, in lines of 80 columns or fewer.

## Phases

- [x] Phase 1 — the verb, the usage text and tests: `src/main.rs`, `crates/greenbelay-process/src/plan_comment.rs`, `crates/greenbelay-process/src/plan_id.rs`, `crates/greenbelay-process/src/lib.rs`, `tests/plan_review.rs`.

## Verification

- A recorded plan (the `tests/plan_review.rs` world, a transcript of the full panel bound to the plan's block): `--write-comment --repos tool` appends one blank line and the comment, and the plan-review-panel hook, run on that file with the transcript, accepts it unchanged (the existing tests' fixtures; t05's replay did not run the hook).
- The same call again: file byte-identical. A body edit then a bare `--write-comment`: only `body-sha=` changes.
- `--adds ui` keeps `adds=ui` on a bare refresh; `--adds ""` clears it. A bad repo name, a bad adds value and a missing `--repos` with no comment exit 2 with the file untouched.
- An unresolvable repository leaves the file byte-identical, exit 1, with no `plan-id:` added.
- A first write on a plan with no `plan-id:`: the hook accepts the file unchanged. A plan with a `plan-id:` and a stale `body-sha=` keeps its id. A plan with no trailing newline: one terminating newline, a second run byte-identical. A comment that is not the last line: exit 1, file untouched.
- `adds=large` survives a bare refresh; a bare refresh on `panel=current` still names every `reviewers=` role.
- A file edit injected between the read and the write (a unit test of `ensure_with_in` through its `after_lock` seam, kept-id path included): `Changed`, the injected edit survives; the verb maps it to exit 1.
- `--help` lists `--write-comment` and `--adds`, no line over 80 columns; stdout of a write is exactly one line, stderr exactly one.
- `cargo test --test plan_review` runs the new cases above and reports 0 failures; the repository's gates pass at commit.

## Observed results

- Hook: `a_written_comment_is_accepted_by_the_hook_and_a_second_run_changes_nothing` writes the comment on a plan with none, binds the full panel to it and the hook answers silent; the second run is byte-identical and says `already current`.
- Refresh: a body edit then a bare run moves only the comment line, the `plan-id:` is kept; `adds=large` survives a bare refresh, `--adds=` and `--adds ""` clear it, `--repos` replaces the comment.
- Refusals (plan byte-identical): no comment and no `--repos` exit 2; bad adds, bad name, a trailing `--repos` exit 2; an unresolvable repository exit 1 with no `plan-id:` added; a comment that is not last exit 1; no trailing newline gets one.
- Flags and help: `--adds` without `--write-comment`, both modes, `-C` with the verb exit 2; help within 80 columns. `plan_id::ensure_with` has three unit tests (one write for id and text, no lock when current; an approved id whose body moved is replaced in the same write; an injected edit is refused on the kept-id path). A bad value already in the comment exits 1, from a flag exits 2 (decided per field); a CRLF plan keeps CRLF and its sha agrees.
- Dogfood: the plan's own comment was written by the verb and equals the hand-typed one.
- Review fixes: one stderr line (`wrote <file> (assigned plan-id …)`), CRLF plans keep their line ending when the comment is appended, a write error on stdout other than a closed pipe is told and exits 1 (the plan is whole, a rerun prints it).
- Departure from the plan text: a closed stdout kills the binary with SIGPIPE like every greenbelay command (`die_on_sigpipe`), not exit 0; the file is written first and stays whole. Not built: the mode-bit test (`write_atomic` carries the mode already), a symlink test.

## Decision log

- Picture: skipped. One verb with one flow of one part; adding the section after the panel would have staled every seat.

## Implementation review

- implementation-review (opus): round 1 approve-with-changes, 2 blocking (dropped results) fixed; Delta approve-with-changes (CRLF test, per-field exit) fixed.
- code-review backend: round 1 and Delta approve-with-changes; one stderr line, CRLF append and test, per-field exit codes fixed. Confirming Delta approve; the exit-code field match on `meta`'s wording is pinned by a test (`deliberate: follow-up to return a typed field`).
- implementation-review confirming Delta: approve-with-changes, both Delta findings resolved; the one-letter `m` (the `Meta` of the draft comment, used twice 15 lines apart, ruled fine by the Delta before) is `deliberate: cosmetic, after the Delta`.
- code-review lang:rust: round 1 approve-with-changes; Delta approve; `CommentError` typed variants, duplicate fence tracking and raw-string `Request` are `deliberate: two exit-code variants carry the hints; the fence helper is private`.
- code-review unix: round 1 approve-with-changes, one stderr line fixed; Delta approve; `--write-comment=x` is `deliberate: same as --code-review=x`; a stdout write error other than a closed pipe exits 1.

<!-- panel: repos=greenbelay adds= reviewers=backend,lang:rust,tui,unix body-sha=d20e5f83b678 -->
