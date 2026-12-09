+++
type = "task"
mode = "afk"
status = "open"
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
