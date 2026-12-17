# Full reviews: plan-panel writes the machine comment

Round 1 (sha 0398b346029b): four seats, all approve-with-changes, all findings accepted and applied by hand.

- backend: two writes (`plan-id:` then comment) race and can half-finish; sha vs front matter unstated; last Verification row unobservable.
- lang:rust: `ensure` cannot take the commented text (blocking); `Meta.adds` is already expanded; flag loop treats `--write-comment` as an operand; tests; trailing bytes.
- unix: temp-file and signal behaviour; stdout/exit on already-current; usage text; no trailing newline.
- tui: usage text and the stale "need --code-review" error; stdout/stderr contract; actionable failure wording; `--adds=` form.

Round 2 (sha 4e05788491d4): backend and lang:rust, both approve-with-changes; every round-1 finding resolved. Carried into implementation (medium or low after round 2):

- backend: keep the plan's mode bits and write through a symlink; "last line" means last non-blank line; EPIPE Verification row; Picture skip reason.
- lang:rust: `ensure_with` takes the lock and writes on the `Kept` path too, skips both only when `new_text` equals `on_disk`; `remember` takes the body sha of `new_text`.
