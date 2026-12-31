# Refuse a review without features: reviews

## Full reviews (reference)

Round 1 (sonnet-5-6)
- backend, approve-with-changes (84k, 91 s): no live `SendMessage` check; `features/` tested in another checkout (rejected: the TREE sha is no git object); invisible broken resume judgement; one-sided replay; `fixed` journalled for a refused launch.
- lang:rust, approve-with-changes (55k, 73 s): judge the features rule first; notice text and a testable function; live `SendMessage` check; `features-unsynced` test; absolute paths first.
- tui, approve-with-changes (27k, 33 s): command per event; list the files read and not found; what to do when `review-brief` fails; notice text.
- unix, approve-with-changes (34k, 34 s): `key=/path` and `@/path`; `-C` in the command.

Round 2 (sonnet-5-6), carried into implementation
- backend, approve-with-changes (33k, 33 s): the refusal says to add `--plan <plan file>` when the branch does not change its plan.
- lang:rust, approve-with-changes (38k, 55 s): the `features-unsynced` test uses a stub greencrag that owns both config files, so it fails without the filter.
- tui, approve-with-changes (20k, 16 s): only absolute and `~/` words are listed as not found, first in both lists.
- unix, approve (22k, 15 s).

Codex, approve-with-changes, carried: at `observe` the features rule journals and adds no text to the other rule's note.
