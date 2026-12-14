+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Warn on an unbraced `$name:` followed by a letter in Bash commands

## Question

The Bash tool runs zsh. In zsh an unbraced `$NS:flux-preview-app` reads
`:f` and `:l` as parameter modifiers and drops `:fl` from the text, so
`system:serviceaccount:$NS:flux-preview-app` became
`system:serviceaccount:preview-pr-1752ux-preview-app`. That account has no
binding. an-t197 (homelab) ran its `kubectl auth can-i` loop and its
SubjectAccessReview this way and read every answer as "no". Its control,
written out in full, answered "yes", which hid the cause. homelab an-t200
(PR 1811) found it. The same trap applies to any `$VAR:<letter>` (`:h`,
`:t`, `:r`, `:e`, `:l`, `:u`, `:a`, `:s`…), and Kubernetes subject strings
are colon-separated, so it will recur.

Should a zsh guard in greenbelay's Bash checks warn on an unbraced `$name:`
followed by a letter, the way `equals-separator` and `glob-no-match` already
guard other zsh traps?

## Look at

- The existing zsh guards (`equals-separator`, `glob-in-flag-value`,
  `glob-no-match`): where they match a Bash tool command and how they warn.
- homelab `docs/programmes/agents-many-nodes/an-t200-preview-sar-answers-no.md`,
  its Cause section, for the exact reproduction.

## Answer looks like

A guard that flags `$name:` followed by a letter in a Bash tool command, with
a test that flags the unbraced form and passes `${name}:…`, or a decision
that the trap stays documented only. A warning, not a block: some uses are
intended.
