---
status: done
branch: prog/follow-ups/f453-greenbelay-code-review-briefs-as-files-unrecognised
repos: [greenbelay]
adrs: [ADR-0052]
ticket: decisions:follow-ups/f453-greenbelay-code-review-briefs-as-files-unrecognised
plan-id: p-01MB5TNNAVGZ8JS98BPVC9D44D
---
# A missing-profile refusal names the prompt shape

## Review panel

👉 **Decide:** none — approve if telling a refused agent the prompt shape is enough.
**Changed by review:** instruction wording; `rework` refusal covered too; tests in the push-hook harness.

📍 greenbelay · 1 phase · 512 words · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-6).
**Verdicts:** 3 approve-with-changes, 1 approve; 4 carried; words 485 → 512 (×1.06).
📄 Full reviews: [reviews](2026-12-31-missing-profile-refusal-names-shape.reviews.md), codex: approve, no findings.

## Picture

```
 today                              after this plan
 -----                              ---------------
 prompt: "Read brief.md"            prompt: "Read brief.md"
        |                                  |
        v                                  v
 push: "missing code review"        push: "missing code review ...
        |                            TREE and Profile: lines go in
        v                            the prompt; brief may be a file"
 agent: "files are not                     |
 recognised", declares none                v
                                    agent: relaunches, run counts
```

A refused agent used to guess why its profile run did not count; after this
plan the refusal tells it what the launch prompt must carry.

## Goal

A declared code-review profile whose brief is a file counts, and an agent can
learn how from the refusal itself.

Finding: the check already counts a file-briefed run. It reads the launch
prompt's header (the lines before the first heading, fence or diff) for the
`<<<TREE …>>>` line and one `Profile:` line; the rest of the brief may be any
file path. On greengate#784 the first launches carried neither line (only
"Read your full brief at /tmp/f285brief/backend.md"), and the later ones put
both under a `# Implementation review brief` heading, which is the body. The
refusal said only "Launch them on this tree", so the agent concluded that
briefs as files cannot be recognised.

## Non-goals

- Opening the brief file at push time. The pass binds what the launch asked
  for; a file under `/tmp` can be rewritten or gone by the push, so reading it
  then could bind a review to a tree it never read.
- Reading `TREE` or `Profile:` from the body of a prompt: an inlined brief or
  diff would then bind trees it only quotes.
- The implementation review's own refusal.
- Changing what counts as a pass.

## Code review

- greenbelay: backend, lang:rust (unix and tui left out: one sentence added to a refusal message; no flag, exit status or output format changes)

## Behaviour

Every per-profile refusal (a missing profile, or a `rework` with no counted
delta) ends with one more sentence, after the "Their briefs: …" list when there
is one:

"Start each launch prompt with its brief's `<<<TREE …>>>` line, its
`<<<RULES …>>>` line if it has one, and exactly one `Profile: <role>` line
(`<role>` is the brief's `--profile` value), copied above any heading, fence or
diff (the brief itself opens with a heading); the rest of the brief may be a
file the prompt names."

Nothing else changes: which runs count, the excerpt, the journal.

## Phases

- [x] Phase 1: add the sentence in
  `crates/greenbelay-process/src/implementation_review.rs`, quote it in
  `docs/implementation-review.md`, add the note to `CHANGELOG.md`, and test in
  `tests/implementation_review.rs` (the push-hook harness, isolated store).

## Verification

| check (`cargo test --workspace`, in `tests/implementation_review.rs`) | expected |
|---|---|
| push after a `code-review-backend` run whose prompt has the TREE and `Profile: backend` lines, then names a brief file | the profile passes |
| push after each of the two greengate#784 prompt shapes | refused, naming the profile as missing |
| push with no profile run | refused; the text ends with the new sentence |

## Observed

On tree of `c489253fd`, `greengate slot run -- cargo test --workspace --no-fail-fast`: exit 0, 70 `test result: ok` lines.

| check | observed |
|---|---|
| file brief under the TREE and `Profile: backend` lines | push silent, profile pass file written |
| the two greengate#784 prompt shapes | refused, `code-review-backend` named missing |
| no profile run | refused, ends with the sentence |
| `rework` with no delta | refused, names `--profile backend`, sentence once, at the end |

A first run through `slot run --detach` failed four signal tests of `tests/worktree.rs` (a detached job ignores SIGINT); they pass in the foreground.

## Decision log

- The `rework` line also names its `--profile` role: that refusal lists no brief, so the sentence had no value to point at (plan panel, carried).
- The sentence ends with "A `SendMessage` delta opens the same way; it may leave the `Profile:` line out." (code review: a delta is normally a resume).
- No counted target cause (ADR-0079): exempt as a fix to the guidance itself, a refusal that omitted the prompt shape.
- The check itself is unchanged: a brief kept in a file already counts. decided-by: agent (ADR-0080).

## Implementation review

- implementation-review: approve-with-changes; plan not yet recorded (fixed here), rework line and ADR-0079 (logged above). 95k 49s, 44k 29s.
- backend: approve-with-changes, delta approve; `SendMessage` clause added. 42k 33s, 21k 12s.
- lang:rust: approve; no findings. 46k 18s.

<!-- panel: repos=greenbelay adds= reviewers=backend,lang:rust,tui,unix body-sha=915a9c101f0f -->
