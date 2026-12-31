# The features sync count

A repository may keep a feature map: one file per feature under
`features/`, each owning code paths by its `code:` globs (decisions
ADR-0099, `harness.feature-map`). A feature file stays true by the plan:
the agent names, in a `## Features` section, the feature files the change
touches, and changes them in the same branch. The `features-unsynced` rule
counts the branches that change a feature's code and no file under
`features/`, so whether that happens can be measured.

## What it counts

On every `git push` or `amont land` of a branch (not a dry run, not to
`main` or `master`), in a repository whose pushed commit has a
`features/` directory, the rule reads the branch's changes since its
merge-base with the remote's default branch and writes one journal line:

| Outcome | When |
|---|---|
| `watched` | greencrag's `for` says a feature owns a changed product path, and nothing under `features/` changed |
| `synced` | a path under `features/` changed |
| `unowned` | nothing under `features/` changed and no feature owns a changed product path (a branch whose owned change was reverted ends here too) |
| `unverifiable` | greencrag failed or took over 5 s, git could not list the changes, or the pushed commit is not the checkout's `HEAD` (greencrag reads the working tree's map); the line ends `cause=<why>` |

No line is written when the repository has no map. Product paths leave out `docs/`, `changes/`,
`.adr/`, test code, the map and tool directories (`features/`, `.github/`, `.forgejo/`, `.gitea/`,
`.circleci/`, `.cargo/`, `.claude/`) and build or repository configuration files (`Makefile`,
manifests, lockfiles and the like), as the review brief's features block does. Every outcome lets
the push through.

Each line's excerpt starts `repo=<name> branch=<branch> tree=<id>`; a
`watched` line adds `features=<ids> paths=<n>` (at most 8 ids, then
`+N`; `<n>` counts the changed paths a feature owns). The excerpt keys are
append-only: the count recipe and the later join with the implementation
reviews read them, so a key is never renamed or removed. A push of several
branches writes one line per branch.

## Stance

The rule ships at `observe`: it prints nothing, and the journal is the
count. Its ceiling is `advise`
(`git config --global greenbelay.features-unsynced.stance advise`): the author
is then told `<n> changed paths belong to features <a>, <b> (+<m> more)
and no file under features/ changed.`, and to add the
`## Features` delta, or to leave it if the change is aligned. `deny` is
capped at `advise`: only the implementation review holds a pull request
over drift. There is no stance below `observe`; retiring the rule is a
release that removes it.

It moves to `advise` after two weeks of relais pull requests if fewer than
1 in 4 flagged branches are then called `aligned` by their implementation
review (decisions t06).

## Reading the count

`greenbelay explain` replays transcripts and does not read the journal.
The count reads the journal and its rotated generations; the latest line per
repository and branch wins (by timestamp), so a branch pushed `watched`
and then `synced` counts as synced. It prints one
`<repo> <branch> <outcome>` line per branch, and nothing when there is none:

```sh
set -- ~/.claude/greenbelay/journal.log*
awk '$1 == "F" && $3 == "features-unsynced" && $4 != "unconfirmed" { r = ""; b = ""; for (i = 10; i <= NF; i++) { if ($i ~ /^repo=/) r = substr($i, 6); if ($i ~ /^branch=/) b = substr($i, 8) } k = r " " b; if (r != "" && b != "" && b != "t25-probe" && $2 >= t[k]) { t[k] = $2; o[k] = $5 } } END { for (k in o) print k, o[k] }' "$@" | sort
```

A replay run with `GREENBELAY_PROBE=1` writes no journal line, and the
recipe also drops the `t25-probe` branch name. The hook's own
`unconfirmed <why>` lines, written whenever a push is not counted, are
left out.

- Flagged branches: the lines ending `watched`.
- The graduation denominator: the lines ending `watched` or `synced`.
- Over the first 50 lines, `unverifiable` should stay at most 1 in 5; more
  means greencrag is failing on pushes.
