---
status: done
branch: prog/blue-factory/t09-greenbelay-emits
repos: [greenbelay, governance-contract]
adrs: [ADR-0090, ADR-0036, ADR-0011]
plan-id: p-01M8NNM53E451D5BSNNS7MZ93Z
---
# greenbelay emits load and fire beacons

## Review panel
👉 **Decide:** none — approve if opt-in by endpoint plus `GREENBELAY_BEACONS=on`, spool in `beacons.jsonl`, and a Phase 0 hook-env spike is the bet.
📍 greenbelay, governance-contract · 4 phases · 1 release · 1 step for you · next: Phase 0. Panel: architect, backend, lang:rust, po, tui, unix (sonnet-5-5), codex (gpt).
**Changed by review:** opt-in needs `GREENBELAY_BEACONS=on`; spool locking and a drop at 2 MiB; load inventory covers assertions, computed after consent.
**Verdicts:** round 2: 1 approve, 5 approve-with-changes, codex approve-with-changes; backend approve on final; 22 carried; words 1,026 → 1,515 (×1.48, highs exempt); remove 0, merge 0.
📄 Full reviews: [2026-11-30-greenbelay-emits-beacons.reviews.md](2026-11-30-greenbelay-emits-beacons.reviews.md)

## Picture

```
 SessionStart ──► decide() ──► beacon::load ──┐
                                              ├─► [endpoint set, opted in,
 any rule firing ► journal::record_in ────────┤    not tightened off?]
        (Bucket::of is Some)  beacon::fire ───┘        │ yes
                                                       ▼
                                  ~/.claude/greenbelay/beacons.jsonl
                                  (JSON lines; rotate 1 MiB, cap 2 MiB)
                                                       │
                                       t10 sender ◄────┘  (not this plan)
```

The picture shows the one new path; the verdict path is untouched.

## Goal
blue-factory t09. greenbelay becomes the first tool to emit `harness.load`
(SessionStart: release, rule-set identity, armed rules with stances) and
`harness.fire` (one per firing, with `arm`) to a local spool, to the schema
of ADR-0090 / governance-contract. Nothing is written until the operator
opts in; no verdict changes. The sender (t10) reads the spool later.

## Non-goals
- No sender, OTLP client or collector: t10 and t11.
- No `harness.outcome`; no `beacons` field in `greenharness.toml` (t12).
- No change to the journal's format or retention; no command text, excerpt
  or path in a beacon.

## Code review
- greenbelay: backend, lang:rust, unix (tui left out: no argument, output or exit-status change)
- governance-contract: none — merged before this branch as governance-contract#2 (schema data only, no code)

## Behaviour
**Consent.** A beacon is written only when all hold: `GREENBELAY_BEACONS_ENDPOINT`
(the collector's OTLP endpoint; Claude Code strips every `OTEL_*` variable from a
hook's environment, Phase 0) is non-empty in the hook's environment;
`GREENBELAY_BEACONS` is `on`; and nothing tightens it. Managed settings `env` is the intended place to set both; the hook cannot tell it from a project `.claude/settings.json` `env`, so a repository can enable beacons toward its own endpoint (a beacon holds only the redacted fields below, and `doctor` prints the endpoint host). Tighten: `OTEL_SDK_DISABLED=true`,
`GREENBELAY_BEACONS` `0`/`off`/`false`/`no`, or git config
`greenbelay.beacons = false`; any off value wins; no git config or file enables. Values are trimmed and case-insensitive; an unrecognised value
counts as off and `doctor` says so. Without consent the beacon path does no spool I/O, spawns no additional git process and creates no beacon file or lock. Existing journal, heartbeat and other hook behavior continues unchanged. The git key is read once per
process, after the env checks. The endpoint value is never written.
Consent takes an env-lookup closure, so unit tests never mutate the process
environment.

**Spool.** `beacons.jsonl` beside `journal.log`, created 0600 by `beacon.rs` itself, refusing a symlinked spool or lock
before the open (`symlink_metadata`; the 0700 directory is the user's own, and
`O_NOFOLLOW` needs a per-platform constant or `libc`), directory 0700 via the
pub `journal::private`. `beacon.rs` has
its own append (not the journal's, which folds into the roll-up): one line
built in memory with its newline, one `write_all` on an `O_APPEND` fd, line
capped at 4 KiB (a sender skips a malformed or unterminated line). `event_id`
is a UUID v4 from 16 bytes of `/dev/urandom`, else sha256 of pid, nanoseconds
and a counter; it and `dedup_key` are fixed at write time. Use a stable lock file with a nonblocking OS advisory exclusive lock, released automatically on process exit. Every writer acquires it before checking sizes, rotating, opening and appending, and closes its spool fd before releasing it; contention drops that beacon. Past 1 MiB, rename the active file to `beacons.jsonl.1` only when `.1` is absent. Under the same lock, reject an append when the combined size of both files plus the complete new line would exceed 2 MiB. Document the t10 handoff protocol now: draining/removing `.1` uses this same lock, so no writer can append to a drained inode. Test paused writers, rotation, simulated sender drain, contention and process death; reconcile accepted event IDs across both files and drained output. Beacon code never
writes to stdout or stderr. Every failure is swallowed in the hook.

**`harness.fire`.** Emitted from `journal::record_in` after the probe return
(the one witness of a firing, ADR-0036; the env-lookup closure and spool dir
are parameters), only when `Bucket::of(stance, outcome)` is `Some`:
`Denied` → `block`, `Advised` → `warn`, `Watched` and `Unconfirmed` →
`pass`. Notes and activity records emit nothing. Fields: `rule`, `verdict`,
`arm` (the journal's `live`/`shadow`), the full `session_id`, `tool`
`greenbelay`, `repo` `sha256:<hex of the repository name>` (guessable for a
common name; said in `docs/configuration.md`), `tool_use_id` null,
`occurred_at` RFC 3339 UTC, `dedup_key` `<session>:<rule>:<event_id>`. No
excerpt or command. The doctor probe and scratch-dir callers write to their
own dir, never the real spool.

**`harness.load`.** Emitted once from the SessionStart branch of `decide`
after `enter_session`: `parts ["greenbelay"]`, `version`, `rules_sha`,
`rules` (rule id → this machine's resolved stance, from the config snapshot:
two spawns in the ordinary unset-config case). The root crate assembles a unique inventory of every part that can produce a classified firing: `RULES`, assertions, and any separately dispatched rules. It computes `rules_sha` and `rules` from this inventory, using the appropriate stance resolver for each part, lazily and only after the consent check passes (no-consent SessionStart spawns nothing for it), and passes them in (the guard cannot name the inventory, ADR-0011). Tests exercise assertion and separately dispatched firings and require every emitted fire id to appear in the load inventory. `rules_sha`
is sha256 of the shipped inventory sorted by id, each `id=default-stance\n`:
the release's identity, unchanged by local stances. `dedup_key`
`<session>:greenbelay:load`.

**`doctor`.** One plain-text line, "in this shell": `beacons: off (no
endpoint)`, `off (not opted in)`, `off by <switch>`, or `on (spool <path>,
<n> lines, last write <time>)`; `spool unwritable: <path>: <reason>` and
`spool full: beacons dropped` (`.1` present and 2 MiB reached) when they hold; it also prints `rules_sha`.

**Verdicts unchanged.** A beacon failure changes no `Decision`; the corpus
backtest output is byte-identical with and without consent.

**Docs (ADR-0090).** `docs/refusals.md` lines 40 ("No telemetry") and 53
("never transmitted anywhere") say instead: the journal stays on the
machine; a separate redacted beacon stream exists, off until opted in; what
a beacon holds (rule id, verdict, arm, session id, release, hashed repo),
what it never holds (command, path, excerpt), the off switches and the
`doctor` command. `docs/configuration.md` lists both enable variables and
every off switch with examples. The CHANGELOG entry leads with the opt-in.

## Phases
- [x] Phase 0 — spike: log in a real Claude Code session whether the hook
  process sees the settings `env` endpoint; if not, name the fallback key
  in `docs/plans/2026-11-30-greenbelay-emits-beacons.md` before Phase 1
- [x] Phase 1 — the emitter, `doctor` line and tests:
  `crates/greenbelay-guard/src/beacon.rs` (new),
  `crates/greenbelay-guard/src/lib.rs`, `crates/greenbelay-guard/src/journal.rs`,
  `crates/greenbelay-guard/src/names.rs`, `crates/greenbelay-guard/src/doctor.rs`,
  `src/hook.rs`, `src/rule_table.rs`, `tests/beacons.rs`
- [x] Phase 2 — docs and notes: `docs/refusals.md`, `docs/configuration.md`,
  `CHANGELOG.md`
- [x] Phase 3 — release (tag-release), install, live proof: `Cargo.toml`,
  `Cargo.lock`, `CHANGELOG.md`

### 🧑 Your steps
- `GREENBELAY_BEACONS=on` and `GREENBELAY_BEACONS_ENDPOINT` in Claude Code managed settings `env`, for each machine that should send — because beacons are off until the operator sets both (the live proof uses throwaway values)

## Decision log
- 2026-11-30 — governance-contract#2 first (additive `version`, `rules_sha`,
  `rules` on `harness.load`): t08's load allowed only `parts` and
  `unevaluatedProperties: false` would drop every load beacon. Contract
  commit `8292241` (merged); a `rules_sha` test vector in the battery is
  carried, not done here.
- 2026-11-30 — fire beacons ride `Bucket::of`, the journal's own test for "a
  firing", so notes cannot become fake fires.
- 2026-11-30 — opt-in is endpoint plus `GREENBELAY_BEACONS=on` (stricter than
  ADR-0090's endpoint-only text, which a local setting may not loosen), after
  the review: the endpoint is shared with other OTLP users (panel, backend).
- 2026-11-30 (review) — `libc` dropped: `lock.rs` already owns `flock` (it gains `unlock`), the spool refuses a symlink by `symlink_metadata` instead of `O_NOFOLLOW` (a per-platform constant), and the guard's `Inventory::collect` takes the table the root passes in. Left as they are, deliberate: the wider `pub` surface of `beacon.rs` (the tests and `doctor` use it) and `Dropped::Io(String)` (nothing reads the cause yet).
- 2026-11-30 — emit inside `record_in`, not at its 25 call sites: one witness
  (architect proposed call sites; rejected).
- 2026-11-30 Phase 0 — a real `claude -p` session with a settings `env`
  holding `GREENBELAY_BEACONS=on` and `OTEL_EXPORTER_OTLP_ENDPOINT`, and a
  SessionStart hook dumping its environment: the hook saw `GREENBELAY_BEACONS`
  and `CLAUDE_CODE_ENABLE_TELEMETRY` but no `OTEL_*` variable, also when the
  parent shell exported it. The consent gate therefore uses
  `GREENBELAY_BEACONS_ENDPOINT` in place of the OTLP variables (OTEL_SDK_DISABLED
  is then moot). t10's sender reads the same variable and passes it to its OTLP
  client; it does not run as a hook, so it may also use the OTEL ones.

## Verification
- Phase 0: a logged hook run shows the endpoint variable present or absent → observed (see the Decision log, 2026-11-30 Phase 0)
  →
  the gate's source, or the fallback.
- Phase 1: every outcome literal grepped from `hook.rs`, through the mapping →
  only `denied`/`advised`/`watched`/`unconfirmed` emit → `tests/beacons.rs`.
- Phase 1: no consent → denied firing and SessionStart preserve baseline journal/heartbeat effects, create no beacon spool or lock, and incur no additional git spawns; test the beacon path separately for zero I/O before consent. Consent → valid lines (required fields, `repo`
  pattern, `verdict` enum, no extra property, no command text, no endpoint
  string) → `tests/beacons.rs` (spawned binary).
- Phase 1: each off switch, and each unrecognised value, with consent → no beacon spool or lock; existing hook effects remain unchanged and the precedence line holds.
- Phase 1: a spool whose parent is a regular file → same `Decision` and
  stdout, nothing on stderr; the corpus backtest with and without consent →
  identical bytes.
- Phase 1: SessionStart with consent → one `harness.load`; `rules_sha` equal
  under two local stance configs, `rules` different.
- Phase 1: 1,000 `event_id`s distinct; 20 parallel hooks across the cap →
  every line parses; a threshold-parameter rotation unit test in `beacon.rs`.
- Phase 1: the conformance battery's valid cases copied as a fixture pass the
  same field checks.
- Phase 1: `doctor` text for each state, at 80 columns with `NO_COLOR=1`.
- Phase 3: the installed release, a real session with throwaway endpoint and
  `GREENBELAY_BEACONS=on`, one denied command → `jq -r .event beacons.jsonl |
  sort -u` lists both kinds and `rules_sha` equals `doctor`'s; a second
  session without the variables leaves the file byte-identical.

### Observed (before the push)
- Phase 0: the hook saw `GREENBELAY_BEACONS` and `CLAUDE_CODE_ENABLE_TELEMETRY`, no `OTEL_*`; the gate moved to `GREENBELAY_BEACONS_ENDPOINT` (Decision log).
- Phase 1, tests: input `cargo test --workspace --locked --features test-hooks` → expected all green → actual 55 suites ok before review; after review, `tests/beacons.rs` 20 tests and the `beacon` unit tests ok, and 30 repeat runs of the beacons binary with no failure after the fork-safe unlock (the failure it fixed: a lock still held through a forked child's copy of the descriptor).
- Phase 1, the corpus: input `greenbelay corpus check` with and without consent → expected identical output, exit code and no spool → actual identical (`the_corpus_check_is_identical_with_and_without_consent`).
- Phase 1, a killed holder: input a python process holding `beacons.lock`, then killed → expected the hook drops and exits 0 with the same Decision while held, and writes after the kill → actual as expected (`a_killed_lock_holder_does_not_wedge_the_spool`).
- Phase 1, the inventory: input `RULES`, `work-owner` and every assertion → expected each in `Inventory::collect` → actual (`every_part_that_can_fire_is_in_the_beacon_inventory`).
- Phase 1, piloted: the built binary, scratch `CLAUDE_CONFIG_DIR`, `GREENBELAY_BEACONS=on` and an endpoint: SessionStart → one `harness.load` (`version` 6.18.5, `rules_sha`, `rules` with stances); `git push … | tail` → deny, and one `harness.fire` (`rule` pipe-to-tail, `verdict` block, no command, `tool_use_id` null); the `work-owner` journal note → no beacon; the same push without the variables → the same deny, the spool still 2 lines.
- Phase 2: `docs/refusals.md`, `docs/configuration.md#beacons`, README and CHANGELOG say the journal stays local and the beacon stream is opt-in.
- Phase 3, the live session: input the installed 6.19.0 (brew), a real `claude -p` session with `GREENBELAY_BEACONS=on` and a throwaway `GREENBELAY_BEACONS_ENDPOINT` in its settings `env`, asked to run `git push origin main 2>&1 | tail -3` → expected a deny, and `beacons.jsonl` holding a `harness.load` and a `harness.fire` with the release's `rules_sha` → actual: `jq -r .event beacons.jsonl | sort -u` lists both; the load has `version` 6.19.0, `rules_sha` `sha256:9d6912e1…cc0a6` (equal to the one `doctor` prints) and 65 rules; the fire is `pipe-to-tail`, `block`, `live`; the endpoint is not in the file. A second session without the variables left the file byte-identical (same `cksum`, 2,745 bytes).
- Phase 3, the release: PR #364, tag `v6.19.0`, the Release workflow `success` on all 15 jobs, 8 assets, `greenbelay-guard` 6.19.0 on crates.io, `brew upgrade` to 6.19.0.

## Implementation review
- implementation-review: approve-with-changes (4 blocking: flag argument, `libc` where `lock.rs` owns flock, swallowed unlock, an `OnceLock`; high: three plan checks without a test), then approve-with-changes (blocking: a flag closure in a test; medium: a symlinked lock file, a death test skipped without python3; low: doctor read through a symlinked spool, the plan's `O_NOFOLLOW` text), then approve on the final tree and again on the rebased one; all fixed except two lows left `deliberate: doctor_and_the_writer_agree_on_full tests the shared predicate and each caller has its own test`, and a length assert that proves less than its message says; 40 candidates ruled fine, one violation fixed; ~110k/66k/76k.
- code-review-backend: approve-with-changes (4 low: torn line, silent cap, doctor/writer predicate, doctor created the spool), delta approve-with-changes (3 low: a doctor-creates-nothing test, symlink race `deliberate: user-owned 0700 directory`, non-unix doctor state `deliberate: unix only`); ~70k/31k.
- code-review-lang:rust: approve-with-changes (5 low), delta approve; wide `pub` surface and `Dropped::Io(String)` `deliberate: tests and doctor use them, nothing reads the cause yet`; ~57k/32k.
- code-review-unix: approve-with-changes (3 low), delta approve; doctor made read-only, guarded unlock; symlink check before open `deliberate: user-owned 0700 directory`; ~63k/33k.

## Post-release measures
- Hook p95, consent on vs off; to be judged by the owner: above +5 ms, default off.

## Outcome
Shipped in greenbelay 6.19.0 (PR #363, release #364), with governance-contract#2 (merged first). Phase 0 changed the design: Claude Code strips `OTEL_*` from a hook's environment, so consent is `GREENBELAY_BEACONS=on` plus `GREENBELAY_BEACONS_ENDPOINT`. The author found a real lock bug before review (a forked child's copy of the descriptor kept the lock held), fixed by unlocking by name; the review then dropped the `libc` dependency, so `lock.rs` owns that unlock.

Not done, carried as blue-factory tickets: `tool_use_id` on fires (null now, a session-level join) is t40; validating emitted lines against the pinned schema with a real validator in CI, and a `rules_sha` test vector in the contract battery, is t41; the post-release measures (hook p95 with consent on vs off, spool bytes and drops per session) are t39, due 2026-12-14. The sender that drains `.1` is t10.

<!-- panel: repos=greenbelay,governance-contract adds=contract reviewers=architect,backend,lang:rust,po,tui,unix,codex body-sha=fa0c9633c209 -->
