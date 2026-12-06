# Full reviews (reference)

Round 1 (body e545796a0ba9), all approve-with-changes; tokens and seconds in brackets. Patches overlapped, so the accepted ones were merged by hand in one rewrite.
- architect [18k, 20 s]: shared diff helper must use `-z --no-renames`; one non-product filter for count and degrade text; drop Scenario trigger/outcome; `show` failure policy; override semantics. All accepted.
- backend [20k, 25 s]: `show` failure and overall deadline; argv safety; PR #717 count; architect in Code review; timeout test; fold fake tests into Phase 1; closing line carries the map state. All accepted.
- lang:rust [24k, 28 s]: `m` has no data source; `show` failure; explicit exit-status check; `env_var!` registration; git failure path; exclusion as a prefix const; hang test. Accepted; the multi-batch test was rejected because batching is gone.
- po [16k, 21 s]: after-release measure and rollback; real-binary run as a gate; `unverifiable` is rework-level; the exclusion named. All accepted.
- tui [16k, 18 s]: notice needs a next step; one line, capped; one degraded line, not one per path; deadline; excluded count shown. All accepted.
- unix [17k, 17 s]: stdin with `-z` instead of argv; causes told apart, stderr captured; child cleanup; override precedence. Accepted; the EPIPE-on-brief point was rejected (in-memory string).

Round 2 (body 10825f9c6a6c), all approve-with-changes, every round-1 finding resolved. One high, from lang:rust, backed by backend and unix: the stdin runner can deadlock on a full pipe. It was edited in; backend re-ran on the final body (06678f8ce319): **approve**, no new blocker.

Carried into implementation (medium or low after round 2, no edit):
- Picture still shows `git diff -z --name-only`; align it with `--no-renames` (architect).
- Check a push in a `features/` repository with no greencrag on PATH is held, and the notice is readable (architect).
- Phase 2's unmapped expectation: write the number (20 minus paths under the excluded prefixes) before the run, then compare (po).
- Rollback is a revert of the `build` wiring; no flag (po, backend).
- Name a next step per cause in the notice, and cut text at a UTF-8 character boundary; the degraded line's authority field is `none`, not `…` (tui, lang:rust, unix).
- Confirm `--stdin -z` with `greencrag for --help` before Phase 1 code, and record `for` plus `show` wall time (backend, lang:rust).
- Read degraded share and tokens from the closing line's `feature map:` field (backend).
- Join threads only after the kill, and close stdin on the early-exit path (backend).
- codex: skipped. It would send the plan and its repository paths to an outside vendor; say so to run it.

## Implementation review of the landed plan (tree 51b4dce9ada4, docs and a vendored pack only)

implementation-review: **approve**. Carried into Phase 1, `deliberate: no code in this tree`:
- Pass the deadline into the runner so timeout tests do not wait 10 s; keep one real-kill test.
- Put a `holds-until:` comment on the bytes/4 estimate and the excluded-prefix const.
- Align the Picture's `git diff` line with `--no-renames`.

Code-review profiles, all approve-with-changes, none with code to review; each point is a Phase 1 build note:
- backend: bound the `for` retry inside the one deadline; kill and drop stdin before the join, with a grandchild-holds-the-pipe test; one absolute deadline `Instant` shared by every call, a late `show` skipped with cause "deadline"; byte-identical covers the features block only (the decisions block changes for renames); an `#[ignore]`d test on the real binary; cut notices at a UTF-8 boundary.
- lang:rust: an `enum Degrade` with a typed cause (`Exit(Option<i32>)`, not a string) and an `Ok | Unverifiable(Degrade)` map state; parse a `{schema}` envelope first, then typed `ForV1`/`ShowV1`; carry changed paths as bytes (`OsString`), with a non-UTF-8 test; cut at a char boundary and cap the bytes read; kill the process group, not only the child; split `fetch` (I/O) from a pure `render`; `Option<Degrade>` for the notice.
- unix: process group and a bounded join, with a fake that forks a sleeper; a signal-killed child has its own cause, and SIGINT/SIGTERM kills the child and exits 130 without degrading; give `show` `Stdio::null()`, `NO_COLOR=1` and a capped capture; pass an absolute `-C` path; document `GREENBELAY_GREENCRAG` and its precedence in `review-brief --help`.
- architect: name the rollback (delete the one call in `build`, or an off switch); the lead is a versioned copy of greencrag's class table, tied to the `schema` string with a test (or read from `show`); parse greencrag JSON into greenbelay-owned types and ignore unknown fields; resolve the program path once in `build` and pass it in.
