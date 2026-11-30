# Full reviews: greenbelay emits load and fire beacons

Panel: architect, backend, lang:rust, po, tui, unix (sonnet-5-5), then codex (gpt). Round 1 on body `de0a1bcaf3fc` (1,050 words), round 2 on `fc6a68d5abc9` (1,273), Codex and the backend re-runs on later bodies; final body `04e6f7cf79ee`.

## Round 1
- **tui**, approve-with-changes: no operator visibility → a `doctor` line; refusals.md lines 40 and 53; off-switch values; rotation visibility; CHANGELOG lead. All accepted.
- **backend**, approve-with-changes: the endpoint alone is not consent → add `GREENBELAY_BEACONS=on`; fire `dedup_key`; git-read cost; spool size and rotation race; weak repo hash; live-proof wording. All accepted.
- **unix**, approve-with-changes: rotation race; one `write_all` on `O_APPEND`; 0600 and `O_NOFOLLOW`; consent precedence with `OTEL_SDK_DISABLED`; fire `dedup_key`; no stdout/stderr; `.1` drain. All accepted.
- **po**, approve-with-changes: Phase 0 spike on hook env; cost bound and measures; live proof needs a second session; acceptance check named; contract amendment justified. All accepted.
- **architect**, approve-with-changes: `rules_sha` computed in root; emit at call sites (rejected: 25 sites, one witness, ADR-0036); spool versioning; `rules_sha` serialization; no git spawn without consent. Accepted except the call-site proposal.
- **lang:rust**, approve-with-changes: UUID source; own append, 4 KiB cap; tests that could not fail; env closure; root computes `rules_sha`. All accepted.

## Round 2
Highs applied: `journal::open_private` is private (rust); a project settings `env` can enable beacons (backend); never rotate over an existing `.1` (unix).

**Carried into implementation** (not edited in):
- `record_in_with(dir, entry, env)`, signature of `record_in` unchanged; cite the `ENV_PROBE` early return; local-filesystem note (rust).
- Load line cap of 64 KiB and a test that it holds every id; lock file 0600 and `O_NOFOLLOW`; `doctor` exit status unchanged (unix).
- `doctor`: say which environment it read and offer a hook's view; one fact per line under 80 columns, `~` for home, RFC 3339 UTC time; name an unrecognised `GREENBELAY_BEACONS` value; show the endpoint host (tui, architect).
- A pre-ship latency measurement, consent on vs off, 200 runs, ≤ +5 ms; merge Phase 2 into Phase 1's PR (backend).
- Delivery measure and the Phase 0 fallback wording; reopen Consent if the hook does not see the env (po).
- Spool contract for t10 (t10 reads `.1` then the live file, deletes `.1` after the ack) and a pinned `rules_sha` sort order (architect).
- The `rules_sha` test vector in the contract battery is not done here; t10 or t12 carries it.
- `tool_use_id` stays null on fires (a session-level join); plumbing the hook's id to `record_in` is a follow-up (codex 1).
- Validate emitted lines against the pinned schema with a real validator in CI (codex 5).
- Lock verification rows and the handoff's home in `docs/configuration.md` (backend).

## Codex (final)
Approve-with-changes. High: the lock lets late appends reach `.1` (fixed: one nonblocking advisory lock across checks, rotation and append); the load inventory omitted assertions (fixed: complete inventory, test that every fire id is in it); the no-consent wording ignored the journal and heartbeat (fixed). High, carried: `tool_use_id`. Medium, carried: a real schema validator. Then backend: three small edits (picture label, `spool full` state, lazy inventory after consent); final verdict approve.
