+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: the output-audit probe table has a probe for each of the ten dump classes and every kind, and a test fails naming a class that has none.

2026-12-22. Plan `docs/plans/2026-12-22-output-fingerprint-probe-coverage.md`.

- **Four probes added**, for the mixed-output variants of whole-many, window, window-many and mixed. The old test matched text fragments, so it did not see them missing.
- **A class cannot be added unseen:** the `listed!` macro writes each enum and its `ALL` from one list (`Kind`, `DumpShape`, `DumpOutput`), and `every_reported_class_has_a_probe` compares whole classes.
- **Still a sample:** a change inside a class that no probe exercises moves no digest; the `holds-until` comment says so.
- **The digest moved once.** No command is classified differently, so counts stay comparable, but the next recount over `2026-W51.fp.json` needs `--rebaseline`.
