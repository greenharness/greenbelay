+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# A plan-review record cannot bind a ticket agent's panel

## Question

A programme ticket agent's panel is refused on every transcript with "no
completed plan-review". The seats ran in subagent sessions, so the record
never sees them. The drivers fall back to a `.reviews.md` sidecar. The
failures were seen on 2026-11-26 (an-t28, an-t29, an-t30, an-t31).

## Look at

- The plan-review record in `src/` (how it finds a session's transcript).
- Subagent transcripts under `<session>/subagents/*.jsonl`. the implementation
  review already reads them (greenbelay 6.7.0).

## Answer looks like

- A ticket agent's panel binds its plan, reading the seats' subagent
  transcripts.
- The `.reviews.md` sidecar fallback is no longer needed for these runs.

## Resolution

gist: `plan-review record` and `plan-apply` now also read `<session>/subagents/*.jsonl`, so a ticket agent's panel binds with no `--transcript` and no `.reviews.md` sidecar.

`discover` lists each project's own transcripts and its sessions' side transcripts, newest first, and skips unread every file that cannot outrank a current-body review already found. One shared no-match line names the directory searched. An explicit `--transcript` stays exact. Plan: `docs/plans/2026-11-29-plan-review-finds-side-transcripts.md`. This supersedes the unpushed f132 attempt, whose code is reused.
