+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# Tidy what t20's review left in the bounded runner

## Question

Low findings from t20's reviews (PR #425):

1. Move `run_bounded_for` beside `bounded_run` with a tool-neutral error;
   `pin_check` still gets a `GreentopoFailed` for `gh` (architect).
2. Add holds-until on the `Slot` spawn window.
3. Make `features_block::Program` `pub(crate)`.

## Look at

- `crates/greenbelay-process/src/`: `bounded_run`, `features_block.rs`, `pin_check`
- `docs/plans/2026-12-08-features-block-runner-tidy.reviews.md`

## Answer looks like

A PR doing each of the three with the tests green, or the stated reason one
is not worth doing.

## Resolution

gist: all three done: `run_bounded_for` lives in `bounded_run` returning `RunError`; the `Slot` spawn window carries `holds-until:`; `Program` is `pub(crate)`, `program()` private.

1. `bounded_run::run_bounded_for` returns `RunError`; `review_brief::run_bounded` maps it to `GreentopoFailed`, and `pin_check` prints the `RunError` itself. Its dead `NotInstalled` arm went (`gh_program()` already reports a missing `gh`). New tests cover spawn, timeout and answer, and the `review_brief` mapping.
2. A dateless `// holds-until:` on `Slot.spawning`, beside its sibling, names the window and the per-spawn handshake that would end it.
3. `features_block::Program` is `pub(crate)` (the `pub(crate) features_with` takes it); `program()` is private, since only `features()` calls it.

Plan: [docs/plans/2026-12-09-bounded-run-review-leftovers.md](../../plans/2026-12-09-bounded-run-review-leftovers.md).
