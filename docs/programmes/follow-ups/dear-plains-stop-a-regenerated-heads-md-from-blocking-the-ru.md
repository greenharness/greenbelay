+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Stop a regenerated HEADS.md from blocking the rules-moved carry

## Question

Should `rules_other_fingerprint` in
`crates/greenbelay-process/src/implementation_review.rs` leave out the
generated `.adr/records/HEADS.md`, so a pack refresh that only rewrites it no
longer blocks the `reviewed-by-patch-rules-moved` carry?

## Look at

- `rules_other_fingerprint` and what it covers.
- ADR-0118's wording on rule files outside `.adr/packs/`: check it first.
- Closed ticket sable-puzzle: two relais pushes of one pack refresh should have
  carried (both commits resolve to the same 281 rules) but missed on `HEADS.md`;
  all 3 pack commits on relais since v6.36.0 also touched another rule file.

## Answer looks like

- A fix with a test that a `HEADS.md`-only change keeps the carry, or a
  statement that ADR-0118 forbids it.

## Done when

The fix is merged, or the ADR conflict is in this ticket's Resolution.
