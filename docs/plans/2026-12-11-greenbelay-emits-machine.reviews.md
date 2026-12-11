# Full reviews: greenbelay emits machine

Round 1 (backend, lang:rust, unix, tui): all approve-with-changes. Accepted: non-atomic salt creation (high, three seats), data directory may not exist (high), `event_id`'s clock fallback never reused (medium), docs contents (medium), concurrency and manual verification.
Rejected: a stderr diagnostic on omit, because beacons write to neither stdout nor stderr (ADR-0090).

Round 2 (all four): approve-with-changes, nothing high that is open.
Carried into implementation:
- unique temp name (`event_id`-based) and removal on every error path;
- `sync_all` on the temp before the link;
- symlink salt detected with `symlink_metadata`, test with a symlink to a 32-byte file;
- docs list each omit cause with its fix, name the default data directory, and use `shasum -a 256`;
- `hard_link` unsupported filesystems omit `machine` (documented);
- a leftover `machine.salt.*.tmp` is harmless.
