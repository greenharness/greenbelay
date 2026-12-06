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
