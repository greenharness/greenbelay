---
status: done
branch: prog/follow-ups/f70-clear-relay-near-miss-signal
repos: [greenbelay]
ticket: decisions:follow-ups/f70-clear-relay-near-miss-signal
---
# clear-relay says so when a handoff line almost matches

## Goal

A last line that starts `safe to /clear; next:` but fails the handoff matcher
writes one `near-miss` log entry with the reason and shows a toast saying why
the relay did not arm. It arms nothing.

## Non-goals

The line's grammar (backticked prompt, 2,000 characters) is unchanged. The park
line `safe to /clear; parked: …` is not a near miss.

## Code review

- greenbelay: lang:typescript

## Behaviour

`handoffPrompt` keeps its result; a new `nearMiss(answer)` reads the same last
line and returns a reason when the line starts `safe to /clear; next:` and the
matcher failed: `the line is not next: followed by one backticked prompt`,
`the prompt is empty`, or `the prompt is over 2000 characters`. The `turn.complete` handler, when the relay is
enabled and idle, logs `{event:'near-miss', reason}` and toasts
`clear-relay: not armed, <reason>`. Disarm behaviour is unchanged.

## Phases

- [x] Phase 1 — `nearMiss`, the log entry, the toast and tests: `plugin/clear-relay/hooks/register.ts`, `register.test.ts`

## Verification

The plugin's test run passes new tests: a bare (unbackticked) prompt, an empty
backticked prompt and an overlong one each log one `near-miss` with its reason,
toast, and arm nothing; the park line logs nothing.

## Observed

`claude plugin test plugin/clear-relay` → 54 pass, 0 fail on d53c19b6, including the four near-miss cases (bare prompt, text after the prompt, empty, overlong) and the disabled-relay case and the park-line case (no log entry, no toast).
