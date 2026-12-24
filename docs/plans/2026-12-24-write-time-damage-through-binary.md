---
status: done
branch: prog/follow-ups/frozen-moon-drive-the-write-time-damaged-sidecar-path-throug
repos: [greenbelay]
ticket: greenbelay:follow-ups/frozen-moon-drive-the-write-time-damaged-sidecar-path-throug
plan-id: p-01MAK6ESVX4C6G4GH9TAHBPN3T
---
# Drive the write-time sidecar damage through the binary

## Review panel

👉 **Decide:** none — approve if a FIFO behind a swapped symlink pauses the binary between its two sidecar reads.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet).
**Changed by review:** `b` must stay a FIFO (the link alone cannot show a write); the child wait has the deadline; a mutation row proves the test can fail.
**Verdicts:** round 1 3 approve-with-changes, 1 approve; round 2 4 approve; 0 carried; words 718 → 812 (×1.13); remove 1, merge 0.
📄 Full reviews: [2026-12-24-write-time-damage-through-binary.reviews.md](2026-12-24-write-time-damage-through-binary.reviews.md)

## Picture

```
binary:  plan() --read--> fp.json -> FIFO a  <-- test writes a valid doc
         (test swaps fp.json -> FIFO b, then closes a)
         audit ...
         write() --read--> fp.json -> FIFO b <-- test writes []
         => not recorded (...); <same remedy as pre-run>
```

The binary reads the sidecar twice; the test answers the first read with a
valid document and the second with `[]`, so the damage lands mid-run.

## Goal

The write-time damaged-sidecar remedy (`WriteError::Damaged` →
`write_failure_note` → `damaged_remedy`, t103, PR #636) is pinned through the
real `greenbelay output-audit` binary, not only by the unit test that damages
the sidecar between `plan` and `write`: an integration test damages the
sidecar while the binary runs, and asserts the write-time remedy line equals
the pre-run one. This answers the ticket: the unit test alone is not enough,
because only the binary shows that `src/main.rs` passes the same path and the
same `rerun("")` to both call sites.

## Non-goals

- No production change: no test hook, no environment variable, no new flag in
  the binary. The pause between `plan` and `write` comes from the filesystem.
- No change to the wording, exit codes or audit output.
- No Windows coverage: the seam needs named pipes (`mkfifo`), so the test is
  `#[cfg(unix)]`, as the other stream tests in that file are.

## The seam

`plan` and `write` each call `fs::read_to_string(<sidecar>)`, which follows a
symlink and blocks on a FIFO until a writer opens it. The test makes the
sidecar path a symlink to FIFO `a`:

1. Start the binary with `--fingerprint <dir>/fp.json`.
2. Open `a` for writing (blocks until `plan` opens it) and write a valid
   sidecar document of the current recipe (taken from a baseline run on a
   plain file beforehand).
3. Before closing `a`, point the symlink at FIFO `b` (a new symlink renamed
   over the old one, atomic). Then close `a`: `plan` reads to EOF and judges
   the document good. Swapping before the close means `write` can never open
   `a` again, so there is no race between the two reads.
4. Open `b` for writing (blocks until `write` opens it), write `[]`, close.
   `write` finds the sidecar damaged (`is not a JSON object`).
5. Wait for the binary, under the same deadline: exit 1, the audit on stdout, the symlink still
   naming `b`, and `b` still a FIFO (`write_atomic` writes through a symlink, so
   only `b`'s file type shows that nothing was written).

Every blocking open runs on a helper thread with a 60-second deadline; on a
miss the test kills the child and fails with the child's stderr (the detached
thread ends with the test process), so a binary that never reads the sidecar
fails the test instead of hanging it.

The pre-run case is the same path holding `[]` as a plain file (remove the
symlink first: writing through it would block on FIFO `b`): exit 1 and
`… fingerprint <path>: <path> is not a JSON object; <remedy>`.

## Phases

- Phase 1 — `tests/output_audit_fingerprint.rs`, `docs/programmes/follow-ups/frozen-moon-drive-the-write-time-damaged-sidecar-path-throug.md`; one PR.

## Steps

1. In `tests/output_audit_fingerprint.rs`, add the unix-only test
   `a_sidecar_damaged_during_the_run_gets_the_pre_run_remedy` with the seam
   above, and a small helper that opens a FIFO for writing under a deadline.
   Create the FIFOs with `Command::new("mkfifo")` (no `unsafe`, no new
   dependency).
2. Assert: the write-time stderr line holds `not recorded (`, the
   `is not a JSON object` cause and `; the audit above is complete`, stdout
   holds the audit, and the line ends with the same remedy text (from
   `to start a new baseline` to the end of the line) as the pre-run stderr;
   the remedy names the sidecar path as given (the symlink), not FIFO `b`.
3. Record the answer in the ticket's Resolution (`status = "closed"`,
   `gist:`).

## Verification

| Check | Input | Expected | Observed |
|---|---|---|---|
| write-time through the binary | sidecar swapped from a valid document to `[]` between the binary's two reads | exit 1; stderr `not recorded (… is not a JSON object); the audit above is complete; to start a new baseline …: rm <fp.json> && greenbelay output-audit … --fingerprint <fp.json>` | exit 1, stdout non-empty; stderr holds `not recorded (`, `is not a JSON object` and `; the audit above is complete; `, then the remedy `to start a new baseline (this discards the recorded runs): rm …/fp.json && greenbelay output-audit --since 2026-12-14T00:00:00Z --until 2026-12-21T00:00:00Z --transcripts …/transcripts --fingerprint …/fp.json` |
| pre-run, same path | `fp.json` holding `[]` | exit 1; the same remedy text | remedy strings equal (`assert_eq!`) |
| no write over the sidecar | after the write-time run | `fp.json` is still a symlink to `b`, and `b` is still a FIFO (a write goes through the link and renames over `b`) | `read_link` is `b`, `b` is a FIFO |
| suite | `cargo test --test output_audit_fingerprint`, then `cargo test --workspace` | pass | workspace on tree `0c1b7e26` (round 1, before the `Running` guard): 70 test binaries, 3173 passed, 0 failed, at load average ~560. Final tree `32759a41`: `output_audit_fingerprint` 13 passed; the new test 20/20 repeated runs, 0.19 s each (50/50 on round 1). `STEP` 60 s is over 200× the slowest seen (0.65 s for the whole file under load) |
| the test can fail | temporarily pass `rerun("--rebaseline")` to `write_failure_note` in `src/main.rs`, run the new test, revert | fails on the remedy comparison | failed at `assert_eq!(remedy_in(&err), pre_remedy)`: the write-time remedy ended `… --fingerprint …/fp.json --rebaseline`; `src/main.rs` reverted |

## Code review

- greenbelay: lang:rust (backend, unix, tui left out: one test added, no production code and no output change)

## Implementation review

- implementation-review (opus): round 1 approve-with-changes, 4 fixed (send reason, workspace and timing recorded, evidence); Delta approve-with-changes, plan text fixed; 89k+33k, 75 s.
- lang:rust (sonnet): round 1 approve-with-changes, `Running` drop guard added; Delta approve; 44k+14k, 32 s.
- `AGENTS.md` regenerated by `greengate agents-md` (the commit gate reported it behind); it rides this branch.

## Outcome

The unit test was not enough on its own; the binary now pins the write-time
remedy against the pre-run one. The pre-run case runs before the symlink is
made, so the plan's "remove the symlink first" is moot (deliberate order).

<!-- panel: repos=greenbelay adds= reviewers=backend,lang:rust,tui,unix body-sha=86c5b2e3b553 -->
