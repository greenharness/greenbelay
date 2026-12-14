+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Test the `marker_changed()` calls in migrate.rs

## Question

#497 (blue-factory t89) made `migration_done()` asked once per process and
reset by `forget()` and by `migrate` around its marker writes, through
`marker_changed()` calls in `migrate.rs`. No test covers those calls:
deleting them would not fail CI, and a stale cached answer would make
`gitconfig::lookup` skip or keep the legacy fallback wrongly after a
migration in the same process. The guard crate's tests avoid the process
environment, which is why #497 left them out. Can a test reach them, for
example through an integration test in its own process or a seam that
injects the marker path?

## Look at

- greenbelay #497: the `migration_done()` cache, `forget()`, and the
  `marker_changed()` call sites in `migrate.rs`.
- `tests/migrate.rs`: the existing migrate tests.

## Answer looks like

- A test that fails when any of the `marker_changed()` calls is removed, in
  its own PR, or a written reason why none can, with the risk named.
