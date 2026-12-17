+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Give the worktree verbs typed errors and a command enum

## Question

The `worktree start|finish` verbs build their refusal and stop messages as
free-form strings, and their subcommand is matched by string. A caller that
wants to branch on a refusal reads prose. Should the verbs use a typed error
enum whose variants name each refusal and stop, and a command enum for the
subcommand, with the JSON `reason` taken from the variant?

## Look at

- The `worktree` module's error and command handling (t03, decisions
  `docs/programmes/mechanical-verbs/t03-worktree-verbs.md`, Resolution).

## Answer looks like

- Each exit-2 refusal and each exit-1 stop is one variant, the JSON `reason`
  is the variant's name, and the existing tests pass unchanged apart from the
  messages they pin.
