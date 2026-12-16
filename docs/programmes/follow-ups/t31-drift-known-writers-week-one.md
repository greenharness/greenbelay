+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
due = "2026-12-16"
+++
# Drift known writers: the week-one recount

## Question

A week after t10's release (6.28.0, PR #427): how many
`home-fingerprint-drift` paths were listed against counted? Does a live
plugin refresh change only the 5 cut keys, and does greengate write only
`trusted` and `knownidentity`? The agent judges, on request.

## Look at

- `~/.claude/greenbelay/journal.log*` since the install of 6.28.0; the journal
  says `broken` for both listed and counted
- `t10-drift-known-writers.md`, Resolution

## Answer looks like

The two counts and yes or no for each writer, with a ticket for any write the
cut keys do not cover.

## Resolution

gist: from 2026-12-09 to 2026-12-16, 434 drift advices carried 15 listed paths and 749 counted ones (529 plugin refresh, 220 branch or greengate keys); no write fell outside the cut keys.

The journal cannot split listed from counted: `home-fingerprint-drift` rows
say `broken` for any change and `held` for none (305 rows kept since
2026-12-15, 54 broken). The count comes from the advice text in the session
transcripts under `~/.claude/projects`, one per session and timestamp.

- Listed against counted: 15 of 434 advices listed a path; the rest listed
  nothing and ended on `Nothing to restore.`. Paths listed: `~/.claude/settings.json`
  (the residue the check exists for) and one `.git/config` of a scratch repository
  (`priv-t138`) that its own session edited.
- Plugin refresh: counted 529 times, never with `installed_plugins.json` or
  another plugin file listed, so it changed only the cut keys. Yes.
- greengate and git branch writes: counted 220 times, never with `~/.gitconfig`
  or a repository config listed beyond that deliberate edit. Yes.
- No ticket filed: no write fell outside the cut keys. The counts are
  approximate (transcript copies were deduplicated by session and timestamp).
