+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Check the `fixed` beacon at the receiver after release

## Question

t52 (#517) made `fixed` and `fix-dropped` rows emit `harness.fire` with
verdict `warn`, but no rule is at stance `fix` by default, and the receiver
was not queried. After the release that carries #517, does one `fixed` call
at stance `fix` give exactly one `warn` `harness.fire` at the receiver, and
does the `retro` reader of `greenbelay-rollup-v1` see `firings` step for
that rule?

## Look at

- t52 Resolution: "Follow-up carried".
- `crates/greenbelay-guard/src/beacon.rs`: `fire`.
- The receiver's stored `harness.fire` events (blue-factory).

## Answer looks like

- One `fixed` call observed as one `warn` event, with the event id and the
  roll-up's `firings` step recorded in this ticket's Resolution; or a fault,
  filed as its own ticket.
