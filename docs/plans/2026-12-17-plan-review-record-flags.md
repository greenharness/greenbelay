---
status: active
branch: prog/mechanical-verbs/t05-plan-review-verbs
repos: [greenbelay]
adrs: []
ticket: decisions:mechanical-verbs/t05-plan-review-verbs
plan-id: p-01MA11JQ6AX1QHT8CGA5XXSR35
---
# Plan-review record takes flags, not hand JSON

## Review panel

👉 **Decide:** none — approve if flags on `record` and `plan-apply` are the right first slice of t05.
📍 greenbelay · 1 phase · 1 release · next: Phase 1. Panel: backend, rust, unix, tui (sonnet-5-5).
**Changed by review:** open findings exit 3, not 2; `role#n` resolves in the attach round; stdin never read with a flag.
**Verdicts:** r1 four approve-with-changes; r2 four; final four; 19 carried; words 362 → 617 (×1.70, fixes of unverifiable statements); remove 0, merge 0.
📄 Full reviews: [2026-12-17-plan-review-record-flags.reviews.md](2026-12-17-plan-review-record-flags.reviews.md)

## Goal

G3 of the mechanical-verbs programme: plan-review bookkeeping needs no hand-typed JSON. Invariant: which findings to accept stays with the agent; the hooks' checks are not weakened.

`plan-review record` and `plan-apply` take their findings as `role#n` flags. The finding's severity comes from the reviewer's own output in the transcript. A finding the agent leaves unlisted is an open choice: it is printed and nothing is written.

## Non-goals

- Seat prompts, the shared brief, `--write-comment` and `plan-review section` stay as follow-ups: each is its own verb, and this PR builds the one that causes 81% of the record failures.
- No change to what the plan-review-panel hook parses or accepts.

## Code review

- greenbelay: backend, lang:rust, unix (tui left out: flags and one stderr line, no screen)

## Behaviour

- `plan-review record <plan> --accept backend#1,unix#3 --reject platform#2 --decision tui#1 [--note role#n=text]... [--transcript p]`: reads each completed reviewer's numbered findings from the transcript, attaches the listed dispositions, and writes the rows. `role#n` resolves against the round the stdin form attaches to (`attach_round`); a `role#n` outside it is a usage error. Flags may repeat and merge; a `role#n` under two flags is refused, naming both; `--note` splits on the first `=` only and its text is not comma-split.
- Open findings: a finding of that round with no flag and no disposition row yet (latest row wins, so a re-run does not re-report settled ones) is printed to stdout as one JSON line `{"open":"role#n","severity":"high"}`, one stderr line names the rerun, and the exit is 3. The check runs before any ledger write, so nothing is written. An unflagged finding whose severity cannot be read is still open: it blocks with `"severity":null`.
- Exit codes: 0 written, 2 usage error (an unknown `role#n` names the token and lists the valid ones), 3 open findings, 1 unchanged (every listed row already exists with the same disposition). USAGE documents the flags, `--note` and the codes. Stdout stays empty on success, and a closed stdout pipe is not an error.
- With a flag, stdin is never read, so an inherited open pipe cannot hang the command. The stderr output names the transcript read.
- The stdin JSON form stays. A `disposition` whose first word (case-sensitive, up to a space or colon) is exactly `accepted`, `rejected` or `decision` is read as that word, the rest becomes the row's `note` field, and one stderr line says so. `accepted-with-changes` and any other value are still refused, with the refusal naming the flag form.
- `plan-apply <plan> --accept role#n,...` takes the same list in place of stdin JSON.
- `plan-panel --code-review --repos a,b` reads the repositories from the flag when the plan has no machine comment. When the plan has one and the flag differs, the comment wins: the command fails and prints both lists.

## Phases

- [ ] Phase 1 — the flags, the lenient disposition and `--repos`, with tests that replay a recorded round through the verbs and the hook: `src/main.rs`, `crates/greenbelay-process/src/review_outcomes.rs`, `crates/greenbelay-process/src/plan_apply.rs`, `tests/plan_review.rs`.

## Verification

- Replay: a transcript with reviewer outputs recorded through `--accept/--reject/--decision` writes ledger rows equal (`recorded_at` masked) to the same round recorded with hand JSON, and the hook accepts the result.
- An unlisted finding: exit 3, one `open` line on stdout, ledger byte-identical. A re-run after a full record reports none.
- An unknown or duplicated `role#n`, and a role outside `attach_round`: exit 2, nothing written.
- stdin `disposition` `accepted: reason` reads `accepted` with `note`; `accepted-with-changes` and `maybe` are refused.
- `--code-review --repos a,b` without a comment lists a and b; with a differing comment it fails printing both.
- `cargo test` and the repository's gates pass.

<!-- panel: repos=greenbelay adds= reviewers=backend,language,tui,unix body-sha=8abcaae7b25e -->
