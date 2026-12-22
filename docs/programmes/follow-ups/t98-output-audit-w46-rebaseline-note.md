+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Note the one-time rebaseline against 2026-W46

## Question

From t87 (PR #595). `2026-W46.json`, the first baseline week of the whole-file-dump recount, was counted before 6.10.0 and has no fingerprint sidecar; it cannot be re-run because its transcripts rotated out. A comparison against it is by rows only. The first recount that compares W46 with a fingerprinted week (2026-W51 or later) needs a one-time note saying that, so nobody reads the W46 rows as recipe-checked.

## Look at

- t87's Resolution (the second baseline week, `2026-W51.json` and `2026-W51.fp.json` under `~/.local/state/greenbelay/output-audit/`)
- the whole-file-dump recount (greenbelay#314, blue-factory t23)

## Answer looks like

A note in the recount's record (or the `output-audit` docs) that W46 is compared by rows only and W51 is the first fingerprinted baseline, and where the recount that uses it lives.
