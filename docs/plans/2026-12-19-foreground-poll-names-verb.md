---
status: approved
branch: prog/bounded-waits/t07-foreground-poll-names-verb
repos: [greenbelay]
adrs: []
ticket: decisions:bounded-waits/t07-foreground-poll-names-verb
---
# foreground-poll names the verb for what the loop waits on

## Goal

G4: `foreground-poll`'s remedy names the verb for each wait target. Today it
says only "run it in the background". The remedy reads the loop's target from
the command text (t01: task output 99.7% readable, PR checks 98.9%, CI run
22.9% to one target) and names:

- a Claude task's `…/tasks/*.output` file: no loop, the completion notice
  arrives on its own;
- `gh pr checks|view`: `greengate ci wait --pr N`;
- `gh run`, a Forgejo commit-status or `actions/runs` URL: `greengate ci wait
  --run ID | --sha S`;
- `relais status|events <run>`: `relais wait run <id>` (relais 0.115 or newer);
- `relais programme`: `relais programme wait <ticket>`;
- a land receipt: `greengate land --wait <receipt>`; `greengate slot`: `slot
  run --wait S`;
- any other target keeps the background advice.

## Steps

1. In `foreground_poll.rs`, `target(raw) -> Target` over the loop's raw text
   in t01's order (programme, slot or land, PR, CI, relais run, task output);
   `finding` takes the target and picks the remedy.
2. Rewrite decision: the rule **names, it does not rewrite** (`Rewrite::None`
   stays). A loop's exit test is free text (`grep -q 'rc='`), only 22.9% of CI
   loops reduce to one target, and each verb has its own exit contract
   (0/10/11/75) the loop's follow-up code does not read. A rewrite would
   change what the command means.
3. Unit tests on t01's two literal examples plus one per target and the
   fallthrough; corpus cases if the corpus pins the remedy text.
4. Changelog entry under Unreleased.

## Non-goals

No rewrite; no version probe of relais or greengate (the text says which
release a verb needs); no change to `confirm` or the budget logic.

## Verification

`cargo test -p greenbelay-guard`: all tests pass, 1114 in the lib. Inputs and
expected remedies, pinned by tests: t01's task-output loop → "completion
notice arrives on its own", no `run_in_background`; t01's `gh pr checks 1129`
loop → `greengate ci wait --pr 1129`; `gh run watch 33107191361` →
`ci wait --run 33107191361`; a loop with a curl health check → the background
advice; `gh pr checks 229; until curl …; do sleep 5; done` → background (the
target is read from the loop alone).

## Code review

greenbelay: none — one rule's advice text and its tests.

Pinned by: `a_task_output_loop_is_answered_by_the_completion_notice` (t01 example 1),
`a_pr_checks_loop_names_ci_wait_with_the_number` (example 2), `each_target_names_its_verb`,
`the_target_is_read_from_the_loop_alone`, `a_task_path_elsewhere_in_the_command_is_not_the_loops_target`.
`the_task_variable_must_be_the_one_the_loop_uses` (not `$URL`, not the prefix of `$FILE`).
