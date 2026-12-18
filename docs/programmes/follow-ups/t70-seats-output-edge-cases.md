+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# plan-panel --seats: output edge cases

## Question

The seats review carried these edge cases as deliberate follow-ups. Which of
them should be fixed?

- The `{shared brief}` slot in each seat is not defused, so a plan that
  contains that literal text gets it replaced.
- A file the Phases name that cannot be read is reported as `not found`.
- greentopo output with a key that starts with `-` is passed on as a flag.
- The two open-choice `println!` lines kill the binary with SIGPIPE when the
  pipe is closed.
- A drive-letter path such as `C:foo` relies on the canonical-path check
  alone.
- The cap test's stub greentopo ignores `--top`.

## Look at

- `greenbelay plan-panel --seats` (greenharness/greenbelay#545) and
  `docs/plans/2026-12-17-plan-panel-seat-prompts.md`, its Implementation review
  section.
- The Resolution of `t11-plan-panel-seat-prompts` in the decisions repository's
  mechanical-verbs programme.

## Answer looks like

A PR that fixes the items worth fixing, each with a test. The PR closes each of
the others with one line saying why it stays.

## Resolution

gist: all six `--seats` edge cases fixed, each with a test: the slot is defused in the brief, an unreadable file is `unreadable`, a `-` key never reaches `resolve`, the open choice exits 3 (1 on a real write error) without `println!`, a drive prefix is outside, and the cap stub needs `--top`.

Answer: fix all six; none was worth keeping, each fix is a few lines. The brief writes `{shared brief}` as `[shared brief]`; a seat's review block is left as is (its path is the file the seat opens), so a plan stored under a path holding the slot is the one known exception. A named file whose lookup fails with anything but `NotFound`/`NotADirectory` is `unavailable: file: <repo>/<path>: unreadable: <error>`, never masked by another repository. A greentopo key starting with `-` is the gap `greentopo resolve "<key>": starts with "-", not passed`, Debug-escaped. The open-choice lines go through `open_choice`, a helper over any `Write` (3 on a written line or `BrokenPipe`, 1 with `plan-panel: write:` otherwise), unit-tested on every CI OS; on Unix a closed pipe still ends the verb by SIGPIPE, as for every other write of it, while on Windows `println!` used to panic. `inside()` refuses a `Prefix` component (`C:foo` on Windows). Plan: `docs/plans/2026-12-18-seats-output-edge-cases.md`.
