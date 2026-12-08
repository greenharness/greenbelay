+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# Tidy the features block's runner, advice and Ctrl-C

## Question

Three low findings from the 6.25.0 features-block reviews (PR #400), none
blocking:

1. The runner (`RunSpec`, `run_spec`, `no_program_on_path`) sits inside
   `review_brief.rs`, and `features_block.rs` imports it back (architect).
   Move it to its own module that both use.
2. `next_step` gives the install advice for every degrade cause, also when
   greencrag is installed but timed out or failed (backend, rust). Give each
   cause its own advice.
3. A Ctrl-C during the brief leaves a bounded, read-only greencrag child
   running until it times out (unix). Kill the child when the brief is
   interrupted.

## Look at

- `crates/greenbelay-process/src/review_brief.rs`, `features_block.rs`
- `tests/review_brief.rs` (the fake greencrag)
- `docs/plans/2026-12-06-features-block-in-review-brief.md`
- decisions `docs/programmes/feature-map/t21-build-drift-block.md`, Resolution

## Answer looks like

A PR with the runner in its own module, one advice per degrade cause with a
test each, and the child killed when the brief is interrupted (a test, or a
stated reason why there is none), in a greenbelay patch release.

## Resolution

gist: the runner is its own module, each degrade cause has its own advice, and an interrupted brief stops greencrag and dies by the signal.

Plan and verification: `docs/plans/2026-12-08-features-block-runner-tidy.md`.
Ships as the next greenbelay patch release.
