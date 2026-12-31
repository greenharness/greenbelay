+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# plan-review record reads a resumed reviewer's resolved reply

## Question

In greenrack follow-ups f23, `plan-review record` could not record the round-2 rows:
it reported that `unix#1` had no readable severity. The row came from a resumed
reviewer whose reply marked the finding "resolved" rather than restating a severity.
How should `plan-review record` read a resumed reviewer's resolved reply?

Found by greenrack follow-ups f23 (greenrack#465).

## Look at

- The severity parser behind `greenbelay plan-review record`, and what a round-2
  (delta) row carries when a reviewer resumes and answers "resolved".
- The f23 session transcript (greenrack, session `0c82cddb-8605-44b8-a38d-1fbded9b3469`)
  for the exact reply.

## Answer looks like

A greenbelay PR where a resolved reply on a delta round records as resolved (or
keeps the round-1 severity), with a test using that reply's shape, and a clear
error only when a reply names neither.
