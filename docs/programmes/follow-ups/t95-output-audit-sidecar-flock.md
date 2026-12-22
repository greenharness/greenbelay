+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Lock the output-audit sidecar with File::lock

## Question

From t87 (PR #595). Two concurrent `output-audit --fingerprint` runs can lose a run entry in the sidecar: today a late concurrent write is caught only by a re-read check. `std::fs::File::lock` would close that, but it needs Rust 1.89 and the workspace `rust-version` is 1.85.0. Do this once the minimum supported Rust version reaches 1.89 (or with a crate already in the dependency tree, if one gives an advisory lock on both macOS and Linux).

Note from t96 (PR #616): the lock's failures should come back through the typed `WriteError` that `Plan::write` returns (`Changed`, `Damaged`, `Read`, `Write`), so a refused lock is told apart from an I/O failure the way `Plan::write` already does.

## Look at

- `crates/greenbelay-guard/src/output_fingerprint.rs` (the sidecar read-modify-write)
- `Cargo.toml` (`rust-version`)

## Answer looks like

The sidecar update holds an exclusive lock from read to rename; a test with two concurrent writers keeps both run entries. Or, while the MSRV stays below 1.89 and no dependency fits, a note here saying so and the ticket left open.

## Note (2026-12-22)

Checked, still blocked: the workspace `rust-version` is 1.85.0 (`Cargo.toml`),
below the 1.89 that `std::fs::File::lock` needs, and `Cargo.lock` holds no
crate that gives an advisory lock (no `libc`, `rustix`, `fs2`, `fs4` or
`fd-lock`; `std` has no `flock` either). Adding a dependency or raw `extern`
FFI for this one hold-until was judged not worth it. Left open: take it up
when `rust-version` reaches 1.89, then lock the sidecar from read to rename
and drop the `holds-until` comment in `Plan::write`.
