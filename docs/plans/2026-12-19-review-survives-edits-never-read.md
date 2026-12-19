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
| Phase 2, unit | `records_patch` on scratch repos | equal with and without top-level and nested `docs/programmes/*.md` edits; differs on a code line; `None` for a records-and-plans-only branch; `.toml`, `docs/programmes-old/`, `x/docs/programmes/` stay in; symlink, executable and type change give `None` | 4 tests pass; the top-level `docs/programmes/map.md` matches `**/*.md` |
| Phase 2, hook | pass on tree A, then a `docs/programmes/` edit, then a `src/` edit | allowed, journalled `reviewed-by-patch-records-moved`, `how` `patch-records-moved …`; the `src/` edit is stale; AGENTS.md beside a record edit and a `.toml` record are stale | 2 tests pass |
| Phase 3, hook | backend pass on rules J, `main` refreshes `.adr/packs/`, greentopo now adds a rule only unix judges | profile carried, one `reviewed-by-patch-rules-moved` line with `profile=backend standing=carried-judged-rules-unchanged patch …`, `how` ends ` rules-moved`; the same under the records key reads `patch-records-moved`; implementation-review is not carried | pass |
| Phase 3, negative | judged rule changed; AGENTS.md beside the pack; a pass filed with no `judged`; greentopo failing at the push | each asks for `code-review-backend`, no rules-moved line | pass |
| Real input | the built `greenbelay` binary fed hook payloads over a pipe in scratch clones (the hook tests above) | exit and streams as for `reviewed-by-patch`; a carry prints nothing | pass; no separate hand-fed land payload was run |
| Cost | the git calls the new keys add, on this branch's own push, 10 runs | under 200 ms | 189 ms at load average 24 (the existing patch key: 86 ms) |
| Suites | `cargo test -p greenbelay-process`, `cargo test --test implementation_review`, `cargo clippy --workspace --all-targets -D warnings` | pass | 683 passed, 0 failed; clippy clean |

## Decision log

- 2026-12-19 — The relais run for Phase 2 spent 3.3 h queued for a host slot (load average 80–130) and stopped on its time budget. Its patch was applied by hand; its unit and hook tests were missing from the candidate, so they were written here. Phase 3 was written by hand for the same reason.
- 2026-12-19 — `judged` is computed from one `greentopo rules` run per push, made only when a fresh profile review is filed or a judged carry is tried; the push's existing rules check runs its own.
- 2026-12-19 — Role A's `judged` can never serve role B: each profile's records live under its own `by-profile/<slug>/` directory, so no separate test.

## Outcome

Ticket and programme edits no longer stale any review; a pack refresh stales only the seats whose judged rules changed.
