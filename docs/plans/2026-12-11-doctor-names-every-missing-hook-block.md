---
status: done
branch: prog/follow-ups/f48-greenbelay-doctor-missing-hook-block
repos: [greenbelay]
adrs: []
ticket: decisions:follow-ups/f48-greenbelay-doctor-missing-hook-block
---
# Doctor names every missing hook block

## Goal

`greenbelay doctor` compares the installed hook entries with the ones this
version ships (`settings::TARGETS`) and names each missing one. Today it does so
only on the single-file path, and only 4 of the entries have a test. When the
guard is installed in two settings files, `configured` returns the "runs twice"
warning before it looks for missing entries, so an install lacking a new block
passes unremarked. Hooks merge across files, so the missing set is computed
over the union of every file's installs.

## Non-goals

No change to severity: a partial install stays a warning (exit 0), as the
liveness tests rely on. No change to `install`.

## Code review

- greenbelay: none — a small change in `doctor.rs` with tests; one implementation review at F4b.

## Phases

1. `configured` in `crates/greenbelay-guard/src/doctor.rs`: with several files, append the missing entries (over the union) to the warning's detail.
2. `tests/doctor.rs`: one test removes each `TARGETS` entry in turn and expects doctor to name it; one test splits an install over two files with a block absent from both.

## Verification

| Input | Expected | Actual |
| --- | --- | --- |
| each of the `TARGETS` entries removed in turn, `greenbelay doctor` | `missing: <event> <matcher>` | named for every entry (`every_shipped_hook_entry_is_named_when_missing`) |
| two settings files, `PreToolUse Grep` in neither | the two-files warning and the missing name | old code: test red, the warning lacks the name; new code: green |
| built binary, user and project settings both without `PreToolUse Grep`, `greenbelay doctor` | the two-files warning names the missing block | printed `installed in 2 settings files`, the two paths, then `missing: PreToolUse Grep. Re-run `greenbelay install --write` once the extra file is gone` (the run's exit 1 is the scratch tree's unregistered plugin, not this finding) |
| `cargo test --test doctor` | pass | exit 0 |

## Decision log

- 2026-12-11: no `## Review panel`: a small, test-backed change under an approved programme.

## Implementation review

- implementation-review (opus): approve-with-changes. Finding 1 (real-input check) fixed: the row above. Finding 2 (the two-file test builds its own `Command`): `deliberate: it mirrors the existing two_installs_are_reported_as_a_double_fire, which needs the project directory as cwd; the scratch tree sets CLAUDE_CONFIG_DIR and a missing GREENBELAY_OFF cannot make doctor omit the finding.` All six candidates fine.
