+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Count GEMINI.md as guidance in the guidance guards

## Question

From t92 (PR #600). `GEMINI.md` is one of the harness instruction files (ADR-0079, and t86's harness-part list), but it is missing from `agent_guidance_written::is_guidance` (`crates/greenbelay-guard/src/rules/agent_guidance_written.rs`) and from `agent_guidance_shape::kind` (`crates/greenbelay-guard/src/rules/agent_guidance_shape.rs`), and the t92 session found no recorded reason. `implementation_review::RULE_FILES` (`crates/greenbelay-process/src/implementation_review.rs`) omits it too.

decided-by: agent (ADR-0080): add `GEMINI.md` to all three sets, as `change_cause::is_harness_path` already does. A file a reader can point an agent at is guidance; leaving it out is what drifted.

## Look at

- t92's Resolution (the three matchers and why they stay apart)
- `crates/greenbelay-guard/src/rules/agent_guidance_written.rs` (`is_guidance`)
- `crates/greenbelay-guard/src/rules/agent_guidance_shape.rs` (`kind`)
- `crates/greenbelay-process/src/implementation_review.rs` (`RULE_FILES`)

## Answer looks like

`GEMINI.md` is matched as guidance by `is_guidance` and `kind`, and listed in `RULE_FILES`, each with a table-test case. The change moves hook advice for `GEMINI.md` writes, so the test list names that change. `cargo test --workspace` passes.
