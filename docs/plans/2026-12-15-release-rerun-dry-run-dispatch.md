---
status: done
branch: prog/follow-ups/t54-release-rerun-dry-run-dispatch
repos: [greenbelay]
ticket: greenbelay:follow-ups/t54-release-rerun-dry-run-dispatch
plan-id: p-01M9W80WQRC3W9ZSHK5R30G52K
---
# Dry-run dispatch for Release rerun

## Review panel

👉 **Decide:** none — approve if a dry-run-only dispatch is the whole change.
📍 greenbelay · 1 phase · 1 PR · next: Phase 1. Panel: architect, backend, lang:rust, platform, po, tui, unix (sonnet).
**Changed by review:** exit-code table; dry-run lines say what a real run would do; post-merge checks named.
**Verdicts:** 7 approve-with-changes; round 2 backend 2 medium carried into implementation; words 211 → 330; remove 0, merge 0.

## Goal

`release-rerun.yaml` runs only on `workflow_run`, from the default branch's
copy, so a change to its logic first meets a real stalled release. Add a
`workflow_dispatch` trigger with a `run_id` input that classifies that
Release run's attempt 1 with the same script and reruns nothing.

## Phases

### Phase 1 — `.github/workflows/release-rerun.yaml`, the trigger


- `workflow_dispatch` input `run_id` (required, string); the job runs for a
  dispatch regardless of the run's conclusion.
- A dispatch checks out `github.sha` (the dispatched ref) so a branch's copy
  of `scripts/release_rerun.py` is the one exercised; `workflow_run` still
  checks out the default branch.
- Exit codes (`scripts/release_rerun.py`): 0 rerun, 1 skip, 2 usage (the
  `run_id` digits guard also exits 2), 3 crash. A real run reruns on 0 only; a
  dry run passes on 0 and 1, fails on 2 and 3, and never calls `gh run rerun`.
- `RUN_ID` comes from the event or the input; `DRY_RUN` is true for a
  dispatch. After the decision the step prints `dry run: would rerun the
  failed jobs; nothing rerun` (exit 0) or `dry run: would not rerun; nothing
  rerun` (exit 1), and on exit 2 or 3 writes the error and the usage
  `gh workflow run release-rerun.yaml --ref <branch> -f run_id=<digits>` to
  the step summary.

## Non-goals

- No `concurrency` key (t55) and no first-real-run check (t56).
- No attempt input: attempt 1 is what the real path reads.
- Accepted: `actions: write` is not narrowed for dispatch (write access
  already allows a rerun) and `run_id` is not checked to be a Release run.

## Verification

- The YAML parses; `python3 -I scripts/test_release_rerun.py` passes, unchanged.
- GitHub lists a `workflow_dispatch` only once the file is on the default
  branch, so the first dispatch happens after merge; later changes dispatch
  with `--ref <branch>`. After merge: a stalled run id, a real-failure or
  successful run id, `abc`: each prints a decision and the dry-run line (`abc`
  fails with exit 2, no API call), and `gh run view <id> --json attempt` stays 1.

## Code review
- greenbelay: platform


## Full reviews (reference)

Round 1: architect, backend, lang:rust (no Rust in scope), platform, po, tui, unix all approve-with-changes (low/medium: verification wording, dry-run lines, accepted risks). Round 2: backend approve-with-changes (expected line per input; `run_id=1` 404 case), carried into implementation.
<!-- panel: repos=greenbelay adds=ops reviewers=architect,backend,lang:rust,platform,po,tui,unix body-sha=51552cfabff8 -->

## Verification record

Observed before the push (stub `gh`, the step's shell extracted from the workflow):

- Dry run, real-failure jobs: `run 5: skip: real failure in a`, then `dry run: would not rerun; nothing rerun`, exit 0, `gh run rerun` never called.
- `run_id=abc`: exit 2 with the usage in the summary, no API call.
- `gh api` fails (a missing run): exit 3, the cause and usage in the summary. Unparsable jobs: exit 3, `err.txt` shown, no rerun.
- `bash -n` ok; the YAML loads; `python3 -I scripts/test_release_rerun.py` OK.
- Pending until after merge (GitHub lists a dispatch only then): the dispatches on a stalled run, a real-failure or successful run, and `abc`.
