+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Make the output-audit probe table follow the classifier

## Question

From t87 (PR #595). The recipe fingerprint's `script` part is a digest of the dump classifier's answers on a fixed probe table. The table is a sample: a classifier change that no probe exercises leaves the fingerprint unchanged, so a recount would not be refused. Extend the table to at least one probe per class the audit reports, and make a classifier change without a probe change visible (a test, or a check that every class has a probe).

## Look at

- `crates/greenbelay-guard/src/output_fingerprint.rs` (the probe table)
- `crates/greenbelay-guard/src/output_audit.rs` (the classes)

## Answer looks like

Each class in the audit output (whole-one, whole-many, window, window-many, mixed, and their mixed-output variants) has a probe; a test fails when a class is added without one. Changing the fingerprint moves the 2026-W51 sidecar, so say in the PR that the next recount needs `--rebaseline`.
