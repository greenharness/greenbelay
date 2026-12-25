+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# worktree start never probes a vendored pack

## Question

`greenbelay worktree start` stops with exit 1 (`pack behind`) when the pack is
behind, but `pack_probe` returns `none` unless the worktree root holds a
`greentopo.pack`. That file is the pack a corpus publishes (the decisions
repository has it). A repository that consumes one vendors it, as greenbelay
does, under the path `.adr.yaml` lists: `.adr/packs/decisions.pack`. So start
reports `"pack": "none"` in a consumer and the stop never fires. Seen
2026-12-25 on origin/main: `greentopo add --check --quiet --budget 20` exits 1
in greenbelay, which has no root `greentopo.pack`. No test covers the probe.

Refreshing the pack stays out of the verb: the t02 audit below decided on a
probe only, because the diff must be read.

## Look at

- `pack_probe` and its caller in `crates/greenbelay-process/src/worktree.rs`.
- `tests/worktree.rs`, which has no pack case.
- decisions `docs/programmes/mechanical-verbs/t02-worktree-steps-audit.md`,
  the pack refresh lines.

## Answer looks like

- The probe runs when the repository vendors a pack, and tests with a stub
  `greentopo` check three cases: a vendored pack that is behind exits 1 with
  `pack behind`, a current one exits 0, and a repository with no pack reads
  `none`.
