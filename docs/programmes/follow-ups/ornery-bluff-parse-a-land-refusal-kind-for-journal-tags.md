+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Parse a land refusal kind for journal tags

## Question

`push_target::lead_with_refusal` tags the journal excerpt
`land-refused=<first word of the reason>`. A reason taken from a gate's stderr
line (no JSON reason) gives `land-refused=the`. Should the reason be parsed once
into a kind?

## Look at

- `crates/greenbelay-guard/src/push_target.rs`: `lead_with_refusal`, `refusal_lead`.
- `crates/greenbelay-guard/src/land.rs`: `Refusal` and `land::read_answer`.
- `docs/plans/2026-12-18-guard-judges-conditional-land-refusals.md`: kept there as
  `deliberate:`.

## Answer looks like

- A `RefusalKind` (`BehindBase`, `ForeignTip`, `Other(String)`) parsed once in
  `land::read_answer`; `Other` tagged `land-refused=other`; `refusal_lead` keyed
  on the kind.
- Unit tests of the foreign-tip and other `Fix:` lines at 80 columns.

## Done when

No stderr wording reaches the `land-refused=` tag and the tests pass.
