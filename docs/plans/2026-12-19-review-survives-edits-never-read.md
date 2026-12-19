---
canonical: decisions:docs/plans/2026-12-19-review-survives-edits-never-read.md
phases: [2, 3]
status: done
---
Part of [A review survives edits it never read](https://github.com/fredericrous/decisions/blob/main/docs/plans/2026-12-19-review-survives-edits-never-read.md).

## Code review

- greenbelay: backend, lang:rust (unix, tui left out: no flag, stream or exit code changes; only new journal and decline strings are added)

## Phases

- [x] Phase 2 — the records key (`feat(review): records edits keep the review`)
- [x] Phase 3 — profiles carry over unjudged rules (`feat(review): profiles carry over unjudged rules`); pack refreshed so it carries ADR-0118

## Verification

| check | input | expected | actual |
|---|---|---|---|
| Phase 2, unit | `records_patch` on scratch repos | equal with and without top-level and nested `docs/programmes/*.md` edits; differs on a code line; `None` for a records-and-plans-only branch; `.toml`, `docs/programmes-old/`, `x/docs/programmes/` stay in; symlink, executable and type change give `None`; a nested `CLAUDE.md`, `AGENTS.md`, `GEMINI.md` or `.claude/` file gives `None` | the key with `docs/programmes/map.md` (top level) and `follow-ups/t1.md` edited equalled the code-only key; a changed code line gave another key; a records-and-plans-only branch gave `None`; `.toml`, `docs/programmes-old/t1.md` and `x/docs/programmes/t1.md` each gave a key unlike the code-only one; a symlink, an executable, a type change and each of the four instruction paths gave `None` |
| Phase 2, hook | pass on tree A, then a `docs/programmes/` edit, then a `src/` edit | allowed, journalled `reviewed-by-patch-records-moved`, `how` `patch-records-moved …`; the `src/` edit is stale; AGENTS.md beside a record edit and a `.toml` record are stale | the record-edit push was silent and its journal line held ` unconfirmed reviewed-by-patch-records-moved `; the pass `how` began `patch-records-moved `; a second, top-level `docs/programmes/map.md` edit was silent too; the `src/` edit, AGENTS.md beside a record, and `docs/programmes/map.toml` each drew advice containing `(stale)` |
| Phase 3, hook | backend pass on rules J (prompt naming the rules then), `main` refreshes `.adr/packs/`, greentopo now adds a rule only unix judges | profile carried, implementation-review not | the push without a new implementation review spoke; with it, silent; exactly one journal line, `reviewed-by-patch-rules-moved`, holding `profile=backend standing=carried-judged-rules-unchanged patch <12 hex>`; the pass `how` was `patch <12 hex> rules-moved`; under the records key the line read `… patch-records-moved <12 hex>` |
| Phase 3, precedence and roles | rules unchanged, a ticket edit; backend and unix declared, only unix's judged rule changed | exact match wins; each seat on its own rules | the first: silent, no rules-moved line, `how` `patch-records-moved <12 hex>`; the second: the push named `code-review-unix` and not `code-review-backend`, one rules-moved line for `profile=backend` |
| Phase 3, negative | judged rule changed; AGENTS.md beside the pack; a pass filed with no `judged`; a seat prompt naming other rules; greentopo failing at the push | each a miss | each push named `code-review-backend` as missing, and no rules-moved line was written |
| Real input | the built `greenbelay` binary, fed hook payloads from a pipe in scratch clones, by the hook tests above | a carry prints nothing | substituted: no hand-made land payload was run (see the Decision log) |
| Cost | the git calls the new keys add, on this branch's own push, 10 runs | under 200 ms | 189 ms at load average 24 (the existing patch key: 86 ms) |
| Suites | `cargo test -p greenbelay-process`, `cargo test --test implementation_review`, `cargo clippy --workspace --all-targets -D warnings` | pass | 683 passed, 0 failed; clippy clean |

## Decision log

- 2026-12-19 — The relais run for Phase 2 spent 3.3 h queued for a host slot (load average 80–130) and stopped on its time budget. Its patch was applied by hand; its unit and hook tests were missing from the candidate, so they were written here. Phase 3 was written by hand for the same reason.
- 2026-12-19 — `judged` is computed from one `greentopo rules` run per push, made only when a fresh profile review is filed or a judged carry is tried; the push's existing rules check runs its own.
- 2026-12-19 — The real-input check ran as the hook tests: each spawns the built `greenbelay` binary and pipes a hook payload to it in a scratch clone with a bare origin. On a carry the hook said nothing (`Said::Silent`: no stdout, no decision text) and journalled the lines above. A separate hand-made land payload would exercise the same binary path, so it was not run.
- 2026-12-19 — Implementation review round 1 (implementation-review, backend, lang:rust), each approve-with-changes. Applied: the nested `CLAUDE.md`/`AGENTS.md`/`GEMINI.md`/`.claude/` files under `docs/programmes/` give no records key (backend); a pass records `judged` only when its seat's prompt named the rules now (backend); the `--raw` diff read with `-z`, parsed once; the rule-file filter an enum, not a flag; banners and a one-letter name removed; unix-only tests gated; precedence and cross-role tests added. Rejected: journalling a records-key error (the notes key does the same, and `branch_patch` fails loudly on the same git failure); a `OnceCell` handed in (the caller's cell already caches the greentopo run).

- 2026-12-19 — Implementation review round 2: backend and lang:rust approve; implementation-review asked for the test field `w` renamed `world` and two Verification rows with observed results, both applied. Carried into implementation, not applied: backend's low finding that `instructions()` matches names case-sensitively and misses `CLAUDE.local.md` (filed as a follow-up).

## Outcome

Ticket and programme edits no longer stale any review; a pack refresh stales only the seats whose judged rules changed.
