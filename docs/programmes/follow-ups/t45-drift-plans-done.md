+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# Mark the drift-block and unmapped-test-path plans done

## Question

Two plans still read as unfinished though their work shipped. `docs/plans/2026-12-09-review-reads-the-drift-block.md` says `status: active` with Phase 4 (the release) unticked, though v6.29.0 shipped (#436) and was installed here. `docs/plans/2026-12-09-unmapped-drops-test-paths.md` says `status: active` with Phase 2 (the release) unticked, though 6.28.1 shipped (#433). Should both plans be marked done, with their phases ticked and their releases named?

## Look at

- decisions `docs/programmes/feature-map/t22-review-reads-the-block.md`, Resolution: the release PR, the tag and the install
- decisions `docs/programmes/feature-map/t23-unmapped-drops-test-paths.md`, Resolution: the 6.28.1 release
- the two plans' front matter and `## Phases` in greenbelay `docs/plans/`

## Answer looks like

A merged docs pull request in which both plans read `status: done` and every phase is ticked, each naming its release.

## Resolution

gist: both plans marked `status: done`, their release phases ticked, releases named (6.29.0 #436; 6.28.1 #435).

The drift-block plan's Phase 4 is ticked with greenbelay 6.29.0 (#436); the unmapped-test-paths plan's Phase 2 with greenbelay 6.28.1 (release PR #435). Docs only, no plan of its own.
