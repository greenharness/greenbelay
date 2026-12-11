---
status: done
branch: prog/follow-ups/t33-push-preview-names-missing-ticket-plan
repos: [greenbelay]
adrs: [ADR-0098]
ticket: greenbelay:follow-ups/t33-push-preview-names-missing-ticket-plan
plan-id: p-01M9KGAEQS714W28BR7WS9M4X0
---
# Push preview names the missing ticket plan

## Review panel

👉 **Decide:** none — approve if a drive's `prog/` push with no ticket plan should get the plan fix, not a person's approval.
📍 greenbelay · 1 phase · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-5), codex.
**Changed by review:** the existing-plan fix amends the plan's adding commit (Codex); the rebase runs with no editor; `<repo>` is a valid alias, never a bare placeholder.
**Verdicts:** final 4 approve; codex rework (resolved); 9 carried; words 649 → 922 (×1.42, blocking fixes exempt); remove 0, merge 0.
📄 Full reviews: [2026-12-11-push-preview-names-missing-ticket-plan.reviews.md](2026-12-11-push-preview-names-missing-ticket-plan.reviews.md)

## Picture

```
 push of prog/<slug>/<id>, UI change, no approval
          |
  programme_of(first plan)
    Ok(Some)   -> pass, journal `programme`     (unchanged)
    Err(cause) -> cause/fix, generic remedy     (unchanged)
    Ok(None) -+- prog/<slug>/<id> -> NEW: plan remedy
              |    "add docs/plans/<date>-<slug>.md with
              |     ticket: <repo>:<slug>/<id>, land again"
              +- any other branch -> generic remedy (unchanged)
```

A drive's branch name already says which ticket it is; the guard says that back instead of asking for a person.

## Goal

On 2026-12-11 a drive ticket session (greenrack f22) pushed `prog/<slug>/<id>` with no plan naming `ticket:`. The push-preview guard printed the person-approval remedy, which a drive cannot follow, so the session held the ticket. When the pushed branch is `prog/<slug>/<id>` and the branch's first plan names no `ticket:`, the finding should say so and give the plan remedy instead.

## Non-goals

- Any change to when the guard fires, its stance, or the programme pass itself (ADR-0098).
- Branches not named `prog/<slug>/<id>`, and a plan that names a `ticket:` the pass rejects: they keep today's cause, fix and remedy. The second still sends a drive to the person; it is filed as a follow-up.
- A release: the next release carries it.

## Code review

- greenbelay: backend, lang:rust, tui (unix left out: no exit code, signal or stream changes; the text moves within the existing finding)

## Behaviour

A push of `prog/<slug>/<id>` (both parts matching `^[a-z0-9][a-z0-9._-]*$`) that carries an interface change, has no approval, and whose branch adds no plan, or whose first added plan has no `ticket:`:

- reason: `No plan on prog/<slug>/<id> names its ticket, so the programme pass cannot cover this push.`
- remedy, no plan: `Add docs/plans/<YYYY-MM-DD>-<plan-slug>.md as the branch's first plan, with ticket: <repo>:<slug>/<id> in its front matter, commit it, then land again (amont land, or git push <remote> prog/<slug>/<id>).`
- remedy, a first plan without `ticket:`: the pass reads that plan as the commit that added it, so a later edit does not count: `Add ticket: <repo>:<slug>/<id> to docs/plans/<that>.md in the commit that added it, <sha>: git commit --fixup=<sha>; GIT_SEQUENCE_EDITOR=true git rebase -i --autosquash <merge-base>; then land again (amont land, or git push <remote> prog/<slug>/<id>; --force-with-lease if the branch is already on the remote).` Each command on its own line; no editor opens. `<sha>` and `<merge-base>` are filled in; `<remote>` stays literal, as in today's remedy.
- `<repo>` is this repository's name when `docs/programmes/<slug>/map.md` exists at its default branch. Otherwise the `ticket:` value reads `<repo-holding-the-map>:<slug>/<id>`, and the remedy adds that it is the repository holding `docs/programmes/<slug>/map.md`; never a bare `<map-repo>`.
- the person-approval text (`preview register`, the marked question) does not appear.
- stderr carries `cause: <reason>` and `fix: <remedy>`, as every other programme cause does; the finding stays on stdout.
- stance: as today's unapproved push (advise by default), and deny when the commit carries a picked mockup.
- the journal excerpt is `ticket-plan-missing <branch>`.

An approved preview of the commit still passes the push, as today.

## Design

- `programme.rs`: `pub(crate) fn missing_ticket_plan(repo, dst, commit) -> Option<Cause>`. It strips `refs/heads/`, requires `prog/<slug>/<id>` with `valid_key_part` on both, and reads the branch's first plan with `first_plan` from the merge-base (as `programme_of` does) to choose between the two fixes. Any git failure (no remote, no default base, no merge-base) returns `None`, so the generic remedy stays. It costs about 3 local git calls, no network, only on a `prog/` branch with no ticket plan. `cat-file -e` runs through the quiet runner `programme_of` uses (null stdin, stderr discarded). When `git cat-file -e <base>:docs/programmes/<slug>/map.md` succeeds, `<repo>` is the first name passing `valid_key_part` of: the primary checkout's directory, this checkout's directory, the origin URL's basename (all names `programme_of` accepts); with none valid, the `<repo-holding-the-map>` wording.
- `preview.rs`: `standing` calls it only when `programme_of` returned `Ok(None)` and the evidence return did not fire, on the path to `Standing::Approval`; `Standing::Approval` gains `missing_plan: bool` beside `cause`. `needs_preview` returns a new `Needs::TicketPlan { mockup, reason, fix }` for that case when the commit is unapproved (after printing `cause:`/`fix:`). `Needs` loses `Copy` (keeps `Clone`): it now holds strings.
- `push_preview.rs` `confirm`: `Needs::TicketPlan` → `Confirmed::YesSaying { floor: mockup.then_some(Stance::Deny), ceiling: None, reason, excerpt, remedy: Some(fix) }`.
- `CHANGELOG.md` `## Unreleased`: a `minor:` note.

## Phases

- [x] Phase 1 — the plan remedy: `crates/greenbelay-process/src/programme.rs`, `crates/greenbelay-process/src/preview.rs`, `crates/greenbelay-process/src/push_preview.rs`, `tests/preview.rs`, `CHANGELOG.md`.

## Verification

- Phase 1: `cargo test --test preview` passes with three new cases: a `prog/p/t01` branch with no plan gets the plan remedy naming `ticket: app:p/t01` and not `preview register`; a `prog/p/t01` branch whose first plan has no `ticket:` gets the remedy naming that plan; a `prog/p/t01` branch whose plan names its open ticket is covered (journal `programme`, no finding). Both no-ticket cases assert stdout holds the finding, stderr holds `cause:` and `fix:` and no git noise, and neither holds `preview register`. Also: a `prog/` push carrying a picked mockup is denied with the plan remedy; a map absent from the default branch gives the `<repo-holding-the-map>` wording; a `prog/` branch with no remote keeps `preview register`; a unit test returns `None` for `prog/a` and `prog/a/b/c`. A `feat/x` push with no plan still prints `preview register`. `cargo test -p greenbelay-process`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` exit 0.
  Observed: `cargo test --test preview` 99 passed (six new drive cases: no plan, a plan without `ticket:`, a plan naming its ticket, a picked mockup held at deny, no map, no remote plus `feat/x` keeping `preview register`); `cargo test -p greenbelay-process` 469 passed (unit tests `only_a_two_part_prog_branch_is_a_drive_branch`, `a_path_is_quoted_only_when_the_shell_would_split_it`); clippy `-D warnings` and `fmt --check` exit 0, after the review fixes and after the rebase.
- Recovery: running each remedy's commands verbatim in a test, with no editor configured and stdin closed, makes the next push covered (journal `programme`); for the existing plan, a `ticket:` added by a later commit stays uncovered.
  Observed: in `a_drive_branch_with_no_plan_gets_the_plan_remedy_and_following_it_covers` a plan with `ticket: app:p/t01` makes the next push journal `programme`; in `a_drive_branch_whose_plan_names_no_ticket_is_told_to_fix_the_adding_commit` a later `ticket:` commit stays `ticket-plan-missing`, and the printed `git add`, `git commit --fixup`, `GIT_SEQUENCE_EDITOR=true git rebase -i --autosquash` lines run verbatim (no editor, stdin closed) leave a clean tree and a covered push.
- Piloted: the hook run on a `prog/` push in a scratch repository prints the new remedy.
  Observed: the debug binary on a scratch `prog/p/t01` push with a plan lacking `ticket:` exited 0 (advise), stderr `cause: No plan on prog/p/t01 names its ticket, so the programme pass cannot cover this push.` then `fix:` naming `ticket: app:p/t01` and the three commands on their own lines; stdout carried the same text, no `preview register`; journal `push-preview advise … ticket-plan-missing prog/p/t01`.

## Outcome

As built, after the implementation review: `Standing::Approval` carries `blocker: Option<Blocker>` (`Ticket` or `MissingPlan`) instead of the Design's `missing_plan: bool`. The remedy differs from Behaviour's one-line text: the no-plan fix is two lines and ends `Then land again: amont land (or git push <remote> prog/<slug>/<id>).` with no `--force-with-lease` (a plan commit fast-forwards); the fixup fix puts `git add <plan>` (shell-quoted when needed), `git commit --fixup=<sha>` and the rebase on their own lines, says to resolve or `git rebase --abort` a stopped rebase, and keeps `--force-with-lease` for a branch already on the remote; the `<repo-holding-the-map>` explanation is a trailing line. `missing_ticket_plan` also returns `None` when the plan cannot be read or names a ticket after all.

## Implementation review

- implementation-review: approve-with-changes, then Delta approve-with-changes. Fixed: no-remote assert, force clause only on rebase. Deliberate: pack refresh (worktree-task Start); untested early `None` (`programme_of` answers first). 115k, 105 s.
- backend: approve-with-changes, then Delta approve. Fixed: rebase-conflict clause, unreadable plan → `None`, quoted path. 61k, 35 s.
- lang:rust: approve-with-changes, then Delta approve. Fixed: `Blocker` enum, land text per arm. 75k, 29 s.
- tui: approve-with-changes, then Delta approve. Fixed: multi-line fix, land line, trailing map line. Deliberate: plan's cause sentence, ADR-0098's "programme pass". 60k, 26 s.

<!-- panel: repos=greenbelay adds= reviewers=backend,lang:rust,tui,unix body-sha=3b4f4140b5f5 -->
