+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# the roll-up's 256-digest cap truncates silently

## Question

t43 added a roll-up line `E <ts> <digests>` that names the records already
folded at the watermark second `W`, capped at 256 digests (first 256 in
journal order). A second with more than 256 records that splits across a
rotation keeps only the first 256 digests, so the extras can be counted twice.
Nothing records that the cap was hit. Should the roll-up say so when it
truncates (a warning, a journal row, or a count), or is the silent residue
acceptable at the busiest second measured (15 of 17,800 records)?

## Look at

- `crates/greenbelay-guard/src/rollup.rs`: the `E` line's write and its cap.
- `crates/greenbelay-guard/src/journal.rs`: where `load` and `fold_text`
  consume the digests at `W`.

## Answer looks like

Either a visible signal when the cap is reached (and a test that pins it), or
a recorded decision that the silent residue stays, with the cap's reason.

## Resolution

gist: a fold that cuts the roll-up's `E` line at 256 digests writes a `rollup-capped - - - edge-capped-<n>` journal row, so the cap is no longer silent.

`fold_text` counts the digests it cut (`edge_cut`); `fold_generation` returns `Folded::EdgeCapped(n)` and `journal::rotate` writes the row. It is its own outcome, not `rollup-failed`, because both loss scans read every `rollup-failed` row as a deleted generation and would restart session coverage; nothing is lost here. A future-dated drop keeps its `future-ts-<n>` reason and wins. The row is informational, with no stderr or exit-code change. Tests pin 300 records (`EdgeCapped(44)`), 257 (`EdgeCapped(1)`), a full 256 and a refold (`Counted`), an oversized `E` parsed without a cut, and the rotation row. Plan: `docs/plans/2026-12-13-rollup-digest-cap-signal.md`.
