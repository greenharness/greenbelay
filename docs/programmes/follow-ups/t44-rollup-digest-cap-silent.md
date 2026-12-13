+++
type = "task"
mode = "afk"
status = "open"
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

Open. Carried from the t43 plan's review (low and medium findings), not
from a measured miscount.
