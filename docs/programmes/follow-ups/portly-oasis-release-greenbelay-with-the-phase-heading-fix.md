+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Release greenbelay with the phase-heading fix

## Question

Filed on 2026-12-31 from decisions follow-ups f442. The phase-heading fix
(greenbelay#676, merged as `5499da621`) is on main but in no release:
`git tag --contains 5499da621` prints nothing, and the installed 6.40.0 still
reads `### Phase <n>` headings as no phase. Which release carries it, and is it
installed on this host?

f442 also left its worktree behind:
`~/Developer/Perso/greenbelay-wt-f442-phase-headings` (branch merged, tree
clean), which `greenbelay worktree finish` kept because a session that is gone
still owns it.

## Look at

- The `tag-release` skill, and `.github/workflows/release.yaml`.
- `greenbelay worktree finish --help`: what it asks before it removes a worktree.

## Answer looks like

A release whose tag contains `5499da621`, `greenbelay --version` on this host at
or above it, and the f442 worktree removed, or a Resolution naming what still
owns it.

## Resolution
