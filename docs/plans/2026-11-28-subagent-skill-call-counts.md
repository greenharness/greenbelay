---
status: active
branch: prog/follow-ups/f131-publish-without-skill-message
repos: [greenbelay]
adrs: [ADR-0080]
plan-id: p-01M8H9V7CTW4SX77S9VMWV7D3N
---
# A subagent's own skill call counts

## Review panel
👉 **Decide:** none — approve if deriving the subagent's transcript from `agent_id`, deny kept, is the whole fix.
📍 greenbelay · 2 phases · 1 release · next: Phase 1. Panel: backend, lang:rust, tui, unix (opus), codex.
**Changed by review:** missing or unreadable agent file named in the deny; incomplete scans stay advise; source carried beside `agent_transcript`.
**Verdicts:** round 2: unix approve, backend approve-with-changes (re-run ×2), rust, tui approve-with-changes; codex approve-with-changes; 6 carried; words 877 → 1257 (×1.43, highs and fixes to wrong statements); remove 0, merge 0.
📄 Full reviews: [2026-11-28-subagent-skill-call-counts.reviews.md](2026-11-28-subagent-skill-call-counts.reviews.md)

## Picture

```
 subagent PreToolUse field        6.18.3 reads   after
 -------------------------        ------------   ---------------------
 transcript_path (the parent) --> parent      --> parent
 agent_id = a15c...           --> ignored     --> subagents/agent-<id>
 agent_transcript_path        --> never sent      .jsonl, if it exists
```

The Skill call lives in the subagent's file, which 6.18.3 never opened.

## Goal
decisions follow-ups f131. `publish-without-skill` refused programme ticket
agents' merges (f118 on greengate#549, f120 on homelab#1370, t25, t26) even
with the `merge-when-green` Skill call in the same turn. After this change a
subagent's own Skill call covers its merge, and the refusal names the turn
window and the transcript(s) it read. Released as a greenbelay patch and
installed on this Mac.

## Diagnosis (diagnosing-bugs, 2026-11-28)
- **Red loop, already run.** The f120 subagent transcript
  (`<driver session>/subagents/agent-a15c508234fe36e21.jsonl`) cut at the
  refused curl (line 507, Skill call at 502, its result "Launching skill" at
  503 and the isMeta "Skill /merge-when-green is already loaded above" at
  504), replayed through the installed 6.18.3 `greenbelay hook` with a parent
  transcript holding no call:
  - payload with `agent_transcript_path` → silent (passes);
  - payload with `agent_id` only, no `agent_transcript_path` → **deny**,
    the exact refusal f120 saw.
- **Root cause.** Claude Code 2.1.332's hook input schema (read from the
  binary) puts `agent_transcript_path` on `SubagentStop` only. `PreToolUse`
  inside a subagent carries `transcript_path` (the parent's) and `agent_id`.
  greenbelay reads `agent_transcript_path` from every payload, so on a
  subagent's Bash call it is always `None`, and only the parent transcript
  is read. A subagent's Skill call is never seen; its merge passes only when
  the parent (the driver) called the skill since the person's last prompt.
- **Id shape.** greenbelay's own per-agent records name the driver's
  agents `<session>.<agent_id>.log` with `agent_id` = `a15c508234fe36e21`,
  and the transcript is `<session>/subagents/agent-a15c508234fe36e21.jsonl`.
- **"Already loaded".** The re-call's assistant `tool_use` line (502) is
  written as for a first call, so the window scanner already counts it; the
  "already loaded" string line is an isMeta user entry with no origin, so
  it is no prompt. A test pins both.
- The existing `a_subagent_counts_its_own_call_and_its_parents` test sends
  `agent_transcript_path`, a field that never arrives on `PreToolUse`, which
  is why the suite stayed green.

## Non-goals
- f132 (`plan-review record` / `plan-apply` find no reviewers for a ticket
  agent): a CLI with no hook payload, so a different lookup; not this fix.
- The window itself (current turn + one human prompt) and the stance.
- Globbing `subagents/*.jsonl`: a sibling agent's call must not cover this
  agent.

## Code review
- greenbelay: backend, lang:rust, unix (tui left out: one refusal line changes, no interactive output)

## Behaviour
- `payload.rs`: `agent_transcript` is `agent_transcript_path` when sent;
  otherwise, when `agent_id` is present and made only of `[A-Za-z0-9_-]`, and
  `transcript_path` is `<dir>/<session>.jsonl` (`<session>` is that file's
  stem and passes `session_state::usable_id`; `session_id` is not compared),
  it is `<dir>/<session>/subagents/agent-<agent_id>.jsonl` **when that path
  is a regular file** (`symlink_metadata().is_file()`). A missing or
  non-regular file leaves it `None`, so the rule reads the parent
  as today (deny on no call), never weakening to "unknown → advise".
  That deny says so: "this agent's transcript was not found at `<path>`, so
  only the parent's was read", and its remedy says calling the skill again
  will not help and to ask the person (f120 re-called it 3 times under the
  old wording); the journal excerpt reads `read=parent:agent-missing`.
- A main-session payload (no `agent_id`) never looks under `subagents/`.
- `publish-without-skill`:
  - a derived agent transcript with a filesystem open, seek or read error
    counts as absent. A scan that runs past the read-back budget, or a file
    that ends in a line still being written, stays `unknown` (Advise
    ceiling) unless another transcript covers the publish; the parent and a
    sent `agent_transcript_path` keep today's handling;
  - a subagent's own call in its transcript covers its publish (the
    transcript has no human prompt, so it covers the rest of its run);
  - the pass is journalled with who covered it:
    `skill_called_in_this_turn_by_this_agent` /
    `…_by_the_parent` (and the same for the previous turn); each window
    keeps the transcript it came from, and when both are equally near the
    agent's own call is credited; the prefix
    `skill_called_in_this_turn` stays for existing readers;
  - the refusal keeps "Call the <skill> skill first" in the first 80
    columns, says the window as "no call of it is in this turn or the one
    human prompt before it", and ends with `Read: <path>[, <path>].` naming
    each transcript it read (added in `confirm`'s `Window::Outside` branch
    only; `examine` has no transcript list, and
    `the_refusal_leads_with_the_skill` still passes); the journal excerpt gains `read=parent` or
    `read=agent+parent`.
- Other readers of `agent_transcript` now get the subagent file in a
  subagent, as their comments already intend: `cd-carries-over`
  (`agent_transcript.or(transcript)`), `bug-nudge` (reads both),
  `greenbelay-process` `preview.rs`. The full suite runs.

## Phases
- [ ] Phase 1 — red tests first, then the fix, in one commit:
  `tests/publish_without_skill.rs` (real payload shape: `agent_id` only,
  subagent file at the derived path with the real line 1 (the task prompt) and the 502–504 lines → silent, red on
  6.18.3; neither file calls → deny, not advise; a sibling agent's call →
  deny; a main payload with a `subagents/` file holding a call → deny; the
  derived file at mode 000, and a directory at the derived path → deny, not
  advise; a derived file ending in a half-written line, and one whose call
  lies past the read-back budget → advise when the parent has no call;
  refusal names window and files; `agent_id` sent but no subagent file →
  deny naming the missing path, with no "re-run" remedy), `crates/greenbelay-guard/src/payload.rs` (unit test: `agent_id` `"../x"` or `"a b"` with a planted file at the would-be path → `agent_transcript` None),
  `crates/greenbelay-guard/src/rules/publish_without_skill.rs`,
  `Bash`/`Context` carry where the agent transcript came from (sent,
  derived, derived-but-missing with its path) so `confirm` can treat derived
  as absent and name a missing path; every `Context { .. }` site updated
  (`src/hook.rs`, `crates/greenbelay-process/src/preview.rs`, rule and
  assertion test helpers),
  `crates/greenbelay-guard/src/skill_window.rs` (I/O failure told apart from
  an incomplete scan; doc comment),
  `crates/greenbelay-guard/src/rules/mod.rs` (doc comment)
- [ ] Phase 2 — release through `tag-release`, install, `greenbelay --version`:
  `CHANGELOG.md`, `Cargo.toml`, `Cargo.lock`

## Decision log
- 2026-11-28 — panel round 1 applied with `plan-apply --transcript <this
  agent's side transcript>`; its auto-lookup found no transcript (f132), and
  the 4 unmatched patches (tui#2, unix#1 twice, lang:rust#1) were applied by
  hand. Rejected: backend#3/#4 (one payload unit test pins the field all
  three readers share), lang:rust#3 (unix#1 makes an unreadable derived file
  absent instead), unix#2's `session_id` comparison (lang:rust#1: the stem).
- 2026-11-28 — derive the path from `agent_id` rather than glob the
  `subagents/` directory, because only this agent's call should cover this
  agent's publish.
- 2026-11-28 — derive only when the file exists, so a path guess that is
  wrong keeps today's deny instead of silently dropping to advise.
- 2026-11-28 — exempt from harness.change-targets-a-counted-cause (ADR-0079):
  this fixes a guard that misreads its input (a bug), it does not add a part
  to reduce a counted mistake.

## Verification
- Phase 1: `cargo test --test publish_without_skill` — the new subagent test
  fails on origin/main (deny) and passes after; whole workspace suite green.
- Piloted: the f120 replay above through the branch binary with `agent_id`
  only → silent, journalled `by_this_agent`; a copy with every structured
  `merge-when-green` Skill call removed (whole JSONL lines kept), checked to
  hold no call, with a parent holding none → deny naming the window and
  both files.
- Live (after install): a ticket agent's own merge passes and the journal
  line reads `skill_called_in_this_turn_by_this_agent`; a pass
  `…_by_the_parent` does not count as the proof. Over 7 days: 0
  `publish-without-skill` denies on payloads with `agent_id` (was 4: f118, f120, t25, t26).

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix,codex body-sha=3adc461a9493 -->
