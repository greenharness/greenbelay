+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: an own-process integration test now fails when the `marker_changed()` pairs in `migrate::run` are removed; a single call of a pair stays unobservable.

`crates/greenbelay-guard/tests/marker_cache.rs` (one test, so it may set the
process environment) caches "not done", runs `machine_in` forward, and reads
again against a deliberately stale snapshot; then the same in reverse. Deleting
the forward pair or the reverse pair fails it (both checked by mutation). No
production seam. Not covered: removing one call of a pair, since nothing reads
between the two in a single thread; the risk is a concurrent reader caching a
stale answer in that window.
