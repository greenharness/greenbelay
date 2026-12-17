+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Add `--dry-run` to `worktree start` and `worktree finish`

## Question

`worktree start` and `worktree finish` act at once. An agent cannot see what
they would do before they do it, and the verbs have no preview. Should both
take `--dry-run`, which prints the JSON they would act on and changes nothing?

## Look at

- `greenbelay worktree start|finish` (t03, decisions
  `docs/programmes/mechanical-verbs/t03-worktree-verbs.md`, Resolution).

## Answer looks like

- `--dry-run` on both verbs exits with the same code the real run would give,
  creates or removes nothing, and a test checks that the worktree list and the
  branch list are unchanged after it.
