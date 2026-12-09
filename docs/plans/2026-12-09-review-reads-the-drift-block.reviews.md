# Full reviews: Review reads the drift block

Each seat's verdict, its findings and their dispositions, and the tokens and wall time it took. Every seat ran on sonnet; Codex ran on its own model.

## Round 1 (body fef60bef22fa)

- **backend**: approve-with-changes (20k tokens, 21 s).
  - Accepted: blocking `adds=contract`; high, the hold had no exit (taken as the once-per-tree escape); medium, Phase 3–5 checks; low, the size of the delta brief.
- **lang:rust**: approve-with-changes (30k tokens, 42 s).
  - Accepted: high, the check must sit before `remember(`; medium, match only at line start; medium, owed from the pushed tree's `features/`; low, `notices` and the interdiff `changed_names`.
  - Answered: medium, an old agent file holds for good (the escape).
  - Rejected: medium, a golden string from main, since scratch paths make it unstable.
  - No edit: low, Rework journalling, which already holds.
- **tui**: approve-with-changes (17k tokens, 24 s).
  - Accepted: medium, hold text with a concrete example; medium, no `|` in the reason, at most 100 characters; low, leading `-`, `>` and spaces.
  - Decided by the agent: medium, which escape (once per tree).
  - Rejected: low, a bound on `## Plan`'s line index.
- **unix**: approve-with-changes (19k tokens, 19 s).
  - Accepted: medium, install by temp file and rename, then a sha check; medium, the same hook outcome as an unreadable verdict; low, one append; low, the degrade statement.
  - Answered: medium, the escape.
  - Rejected: low, a `| head` test, since stdout writing is unchanged.

## Round 2 (body d838985db5e1)

- **backend** delta: approve-with-changes (31k tokens, 12 s), all resolved.
  - Carried: low, Rework journalling wording; low, `>` in the strip list; low, "once per tree" in the contract bullet.
- **lang:rust** delta: approve-with-changes (38k tokens, 15 s), all resolved.
  - Carried: low, one journal entry per tree; low, a test that the escape is per tree; low, an unwritable-journal test; low, interdiff wall time.
- **tui** delta: approve-with-changes (24k tokens, 11 s). Resolved, and finding 4's rejection accepted.
  - Carried: low, a stderr line on the second-miss pass; low, a snapshot test.
- **unix** delta: approve-with-changes (26k tokens, 10 s). Resolved, and finding 5's rejection accepted.
  - Carried: low, `>` in the strip list; low, the second-miss pass is not a verified pass.
- **architect** (joined at round 2): approve-with-changes (21k tokens, 21 s).
  - Applied: medium, ADR-0099 must merge before the release, since it corrects a wrong ordering.
  - Carried: medium, a journal field contract; low, unix in the code review line; low, `ls-tree` only on an approve without a line.
- **po** (joined at round 2): approve-with-changes (18k tokens, 18 s).
  - Applied: high, a seeded-drift pilot; high, a measure and rollback section.
  - Rejected: medium, a separate release for the value slice, since one release is cheaper and the rollback covers the risk.
  - Carried: medium, a list of the machines; low, a 20 KB bound.
- **backend** re-run on the final body: approve-with-changes (35k tokens, 12 s).
  - Carried: low, an outcome field in the journal (implemented as `outcome=held|passed`); low, phase order.

## Codex (body b15f24dc9d9a)

approve-with-changes, run on Codex's own model, about 4 min.

- Applied: high, a Delta's drift lines must class the whole branch; medium, ADR-0099 must also replace the output clause.
- The backend re-run on bce511a26b7b approved with changes (39k tokens, 11 s).
  - Carried: medium, the interdiff note needs a Behaviour line and a test (built, and tested in Phase 1); low, the Decision log said "both clauses".
