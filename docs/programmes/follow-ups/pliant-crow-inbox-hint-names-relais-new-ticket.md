+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# inbox hint names relais new-ticket

## Question

greenbelay's inbox hint (`WHERE_TO_FILE`, `crates/greenbelay-process/src/inbox.rs:220`) tells a session to file an unfiled line "as a task ticket in the plan's programme map, or else in docs/programmes/follow-ups/", which leaves the id to the session. Since relais v0.117.0, ids come only from `relais programme new-ticket <slug> --name "<name>"` (ADR-0116; exit 23 keeps the line in the inbox). The hint should name that command.

## Look at

`crates/greenbelay-process/src/inbox.rs` (`WHERE_TO_FILE`, `phrase`) and its tests.

## Answer looks like

A greenbelay PR whose hint reads "file it with `relais programme new-ticket <slug> --name …` (in the plan's map, else follow-ups), then remove its line", merged after relais v0.117.0 is released.
