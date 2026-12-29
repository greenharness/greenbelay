+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# programme map parser accepts charter_tickets and lane

## Question

`push-preview` reads a programme map's front matter and accepts only
`status`, `approved` and `pause`
(`crates/greenbelay-process/src/programme.rs`, `map_status`). Any other key
makes the map authorise nothing. The relais `programme` skill writes
`charter_tickets` and documents `lane`, so every approved map that carries
either one loses its preview pass. Accept both keys, without reading their
values, then release and upgrade this host.

## Look at

- `map_status` and its tests in `crates/greenbelay-process/src/programme.rs`.
  An unknown key still authorises nothing.
- A ticket's front matter may carry `lane` too: check how it is parsed.
- On 2026-12-29 (greenbelay 6.39.0) `charter_tickets` is in the maps of
  bounded-waits, mechanical-verbs, rnd-ci-rollout and vertical-slices in
  `decisions`. The refusal holds
  `vertical-slices/still-fire-migrate-duro-app-to-slices`.

## Answer looks like

A released greenbelay, installed on this host, that gives the preview pass to
an approved map carrying `charter_tickets` or `lane`.
