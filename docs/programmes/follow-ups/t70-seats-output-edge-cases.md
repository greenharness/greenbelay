+++
type = "task"
mode = "afk"
status = "open"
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
