# Full reviews: harness change names its cause

Round 1 and round 2 ran on sonnet-5-5: backend, lang:rust, unix, tui, po, architect. Every verdict was approve-with-changes. Round 1 patches were applied by hand into the body (the findings are in the plan's Steps, Non-goals and Verification); the architect's shared-matcher finding was rejected as a refactor outside the ticket. Round 2 findings are listed under "Carried into implementation" in the plan.

## Carried into implementation
Round-2 findings, all medium or low, kept beside the body: split the `git diff -z` output on NUL and pass `--no-renames` (tests: a newline in a path, a rename out of `hooks/`); no merge base is exit 3; `--base` with `--plan-file` is exit 2; the rerun command shows `--body-file FILE`, never `-`; exit 3 and TTY messages name the fix; a path over 80 columns is never wrapped; `~~~` and indented fences are tested; one non-conventional title row (`Fix: x`); the fixture counts are measured at implementation, every refusal read by hand (up to 20) against the one-fifth bar, and acceptance is refused above 0 and under about 20% of the harness fix PRs; a pure `plan_paths` helper selects the plans; the docs note the third private path list; `tui` stays declared for the refusal text; `--help` lists the exit codes; a write error on either stream ends quietly.

