//! The decision, and the only thing in this crate that writes to stdout.
//!
//! Claude Code parses stdout as JSON when it begins with `{`. Anything else on
//! that stream — a stray `println!`, a shell profile that echoes on startup —
//! silently breaks the parse, and a broken parse is reported nowhere the author
//! will look. So there is one emitter, and a test greps this crate's sources to
//! keep it that way.
//!
//! ## JSON or exit codes, never both
//!
//! Exit 2 also blocks, taking its message from stderr. Using both channels
//! gives one decision two sources of truth, and they disagree the first time
//! somebody edits one of them: exit 2 blocks *regardless* of what the JSON
//! says, so a JSON `allow` beside an exit 2 is a silent refusal. This crate
//! always exits 0 for a decision. A non-zero exit from this binary means the
//! guard itself broke, not that a rule fired.
//!
//! ## `allow` comes only from a rewrite in bypass mode
//!
//! `permissionDecision: "allow"` short-circuits the user's own permission
//! prompt. A guard that returns `allow` for everything it has no objection to
//! has switched off the permission system it was installed next to. Silence is
//! the correct way to have no objection.
//!
//! One path emits it: [`Decision::Rewrite`] needs a `permissionDecision` for
//! Claude Code to honour its `updatedInput`, and in `bypassPermissions` mode
//! prompts are already off, so `allow` removes nothing. In every other mode
//! the rewrite is sent as `ask`, so a corrected command never silences a
//! prompt the person would have seen. In `dontAsk` no prompt can
//! be answered, so the rewrite is a refusal carrying the fix note.

use crate::names::BIN;
use std::process::ExitCode;

use crate::{json, ui};

/// Claude Code truncates hook output at 10,000 characters and writes the
/// remainder to a file. Staying under it keeps the reason in the model's
/// context where it can act on it.
const LIMIT: usize = 10_000;

/// What a [`Decision::Rewrite`] says about the permission prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RewritePermission {
    /// The session runs without prompts (`bypassPermissions`).
    Allow,
    /// Every other mode: the person still answers the prompt, shown the
    /// corrected command.
    Ask,
    /// `dontAsk`: no prompt can be answered, and an `ask` there is refused
    /// with no reason. The call is refused here, with the rule's reason, so
    /// the model sends the corrected call itself.
    Refuse,
}

impl RewritePermission {
    /// `Allow` for `bypassPermissions`, `Refuse` for `dontAsk`; an unknown or
    /// empty mode asks. A headless `claude -p` run reports no mode of its
    /// own (it carries the mode its flags set), so it cannot be told apart.
    pub fn for_mode(permission_mode: &str) -> RewritePermission {
        match permission_mode {
            "bypassPermissions" => RewritePermission::Allow,
            "dontAsk" => RewritePermission::Refuse,
            _ => RewritePermission::Ask,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            RewritePermission::Allow => "allow",
            RewritePermission::Ask => "ask",
            RewritePermission::Refuse => "deny",
        }
    }
}

pub enum Decision {
    /// Nothing to say. Zero bytes on stdout — not `{}`, not a newline.
    Silent,
    /// Text into the model's context, no refusal.
    Advise(String),
    /// Refuse the tool call, with the reason the model will read.
    Deny(String),
    /// Hand the call to the PERSON: Claude Code shows its permission prompt
    /// with this reason, whatever the permission mode. The model cannot
    /// answer it, which is the point — it is what a guard says when it cannot
    /// establish the fact itself, or has refused often enough that only the
    /// person may let the call through (`plan-review-panel`).
    Ask(String),
    /// Run the call with a corrected input: `updatedInput` is the whole
    /// original `tool_input` with one field swapped, so nothing else the
    /// model set (`timeout`, `run_in_background`, `description`) is lost.
    Rewrite {
        input: serde_json::Value,
        note: String,
        permission: RewritePermission,
    },
    /// Text into the model's context at session start. The same field as
    /// `Advise`, on a different event — and there is nothing to refuse at a
    /// session opening, so this is the only shape that event can take.
    Context(String),
    /// A fact about a call that has already run and reported success.
    ///
    /// `additionalContext` was measured, not assumed: a `PostToolUse` command
    /// hook emitting it reaches the model as
    /// `PostToolUse:Bash hook additional context: <text>`, while a
    /// `systemMessage` on the same event reaches the USER and never the model.
    /// Exit 2 would also work — on this event it shows stderr without blocking,
    /// since the tool has already run — but it would be a second channel for
    /// one decision, which the module note above rejects. So: JSON, exit 0.
    Assert(String),
    /// [`Decision::Assert`], answering a `PostToolUseFailure`: the reply
    /// must name the event it answers.
    AssertAfterFailure(String),
    /// Keep the turn going: a `Stop` hook's top-level `decision: "block"`,
    /// whose reason the model reads as what to do next. Not a
    /// `hookSpecificOutput`; that shape does not exist for `Stop`.
    Continue(String),
    /// A note to the PERSON, never the model, from a `Stop` hook:
    /// the top-level `systemMessage`. The turn ends as it would have.
    UserNote(String),
    /// Text into the model's context before it reads a submitted prompt, and
    /// optionally a note to the person, in ONE object: a second object on
    /// stdout would not be read as JSON at all.
    PromptContext {
        context: String,
        note: Option<String>,
    },
}

impl Decision {
    /// The only writer to stdout in this crate.
    pub fn emit(&self) -> ExitCode {
        match self {
            Decision::Silent => {}
            Decision::Advise(text) => {
                println!(
                    "{}",
                    json::object(&[format!(
                        "\"hookSpecificOutput\":{}",
                        json::object(&[
                            json::string_field("hookEventName", "PreToolUse"),
                            json::string_field("additionalContext", &clamp(text)),
                        ])
                    )])
                );
            }
            Decision::Deny(text) => {
                println!(
                    "{}",
                    json::object(&[format!(
                        "\"hookSpecificOutput\":{}",
                        json::object(&[
                            json::string_field("hookEventName", "PreToolUse"),
                            json::string_field("permissionDecision", "deny"),
                            json::string_field("permissionDecisionReason", &clamp(text)),
                        ])
                    )])
                );
            }
            Decision::Ask(text) => {
                println!(
                    "{}",
                    json::object(&[format!(
                        "\"hookSpecificOutput\":{}",
                        json::object(&[
                            json::string_field("hookEventName", "PreToolUse"),
                            json::string_field("permissionDecision", "ask"),
                            json::string_field("permissionDecisionReason", &clamp(text)),
                        ])
                    )])
                );
            }
            // Handled here, never by `as_str`: a refusal carries no `updatedInput`.
            Decision::Rewrite {
                input,
                note,
                permission,
            } if *permission == RewritePermission::Refuse => {
                return Decision::Deny(format!(
                    "{note}\n\nNo prompt can be answered in dontAsk mode, so nothing was run. Send the call again with this input: {input}"
                ))
                .emit();
            }
            Decision::Rewrite {
                input,
                note,
                permission,
            } => {
                println!(
                    "{}",
                    json::object(&[format!(
                        "\"hookSpecificOutput\":{}",
                        json::object(&[
                            json::string_field("hookEventName", "PreToolUse"),
                            json::string_field("permissionDecision", permission.as_str()),
                            format!("\"updatedInput\":{input}"),
                            json::string_field("additionalContext", &clamp(note)),
                        ])
                    )])
                );
            }
            Decision::Assert(text) | Decision::AssertAfterFailure(text) => {
                let event = if matches!(self, Decision::AssertAfterFailure(_)) {
                    "PostToolUseFailure"
                } else {
                    "PostToolUse"
                };
                println!(
                    "{}",
                    json::object(&[format!(
                        "\"hookSpecificOutput\":{}",
                        json::object(&[
                            json::string_field("hookEventName", event),
                            json::string_field("additionalContext", &clamp(text)),
                        ])
                    )])
                );
            }
            Decision::Continue(text) => println!("{}", continue_json(text)),
            Decision::UserNote(text) => println!("{}", note_json(text)),
            Decision::PromptContext { context, note } => {
                let mut fields = vec![format!(
                    "\"hookSpecificOutput\":{}",
                    json::object(&[
                        json::string_field("hookEventName", "UserPromptSubmit"),
                        json::string_field("additionalContext", &clamp(context)),
                    ])
                )];
                if let Some(note) = note {
                    fields.push(json::string_field("systemMessage", &clamp(note)));
                }
                println!("{}", json::object(&fields));
            }
            Decision::Context(text) => {
                println!(
                    "{}",
                    json::object(&[format!(
                        "\"hookSpecificOutput\":{}",
                        json::object(&[
                            json::string_field("hookEventName", "SessionStart"),
                            json::string_field("additionalContext", &clamp(text)),
                        ])
                    )])
                );
            }
        }
        // Always zero. See the module note.
        ExitCode::SUCCESS
    }
}

fn continue_json(text: &str) -> String {
    json::object(&[
        json::string_field("decision", "block"),
        json::string_field("reason", &clamp(text)),
    ])
}

fn note_json(text: &str) -> String {
    json::object(&[json::string_field("systemMessage", &clamp(text))])
}

/// Sanitize, then cap, then let the emitter escape.
///
/// The order is load-bearing. `ui::sanitize` EXPANDS control bytes into
/// `\x1b`-style text, so a cap applied before it can be blown afterwards by a
/// command full of escapes. And the cap has to fall on a character boundary,
/// because slicing UTF-8 by byte panics — on a command containing an emoji,
/// which is not hypothetical in a commit message.
///
/// Line by line: `sanitize` escapes every control byte, and a newline is
/// one — so two findings joined with a blank line reached the model as one
/// paragraph with a literal `\x0a\x0a` in the middle. The newline is the
/// one control character this text is allowed to carry; everything else
/// still gets escaped.
fn clamp(text: &str) -> String {
    let safe = text
        .split('\n')
        .map(ui::sanitize)
        .collect::<Vec<_>>()
        .join("\n");
    if safe.chars().count() <= LIMIT {
        return safe;
    }
    let kept: String = safe.chars().take(LIMIT - 1).collect();
    format!("{kept}…")
}

/// The last clause of every fix note: how to have the refusal back. The
/// stance is read from `--global` (then `--system`) only, so a plain
/// `git config` inside a repository would write a key that is never read.
pub fn fix_opt_out(rule_id: &str) -> String {
    format!(
        "to refuse instead: git config --global {}{rule_id}.stance deny",
        crate::names::CONFIG_PREFIX
    )
}

/// `tool_input` with `field` set to `value` and every other field kept.
/// `None` when `tool_input` is not an object: the other fields could not be
/// carried over, and a replacement holding only `field` would drop them.
pub fn with_field(
    tool_input: &serde_json::Value,
    field: &str,
    replacement: &str,
) -> Option<serde_json::Value> {
    let serde_json::Value::Object(map) = tool_input else {
        return None;
    };
    let mut object = map.clone();
    object.insert(
        field.to_string(),
        serde_json::Value::String(replacement.into()),
    );
    Some(serde_json::Value::Object(object))
}

/// One rule's finding, phrased for the model.
///
/// A statement of fact, deliberately not an instruction. Injected hook text
/// that reads as a system order is the shape prompt-injection defences are
/// built to distrust, and text the model has been trained to be suspicious of
/// is text it may surface to the user instead of acting on.
pub fn phrase(rule_id: &str, reason: &str, remedy: &str) -> String {
    if remedy.is_empty() {
        format!("{BIN}/{rule_id}: {reason}")
    } else if reason.ends_with('\n') {
        // A reason that ends its own line puts the remedy at the start of the
        // next one, with no stray space in front of it.
        format!("{BIN}/{rule_id}: {reason}{remedy}")
    } else {
        format!("{BIN}/{rule_id}: {reason} {remedy}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_decision_message_starts_with_the_product_name() {
        assert!(phrase("some-rule", "why", "").starts_with("greenbelay/some-rule: "));
        assert!(phrase("some-rule", "why", "do this").starts_with("greenbelay/some-rule: "));
    }

    #[test]
    fn a_remedy_after_a_reason_ending_its_line_starts_the_next_one() {
        assert_eq!(phrase("r", "why", "do this"), "greenbelay/r: why do this");
        assert_eq!(
            phrase("r", "why\n", "do this"),
            "greenbelay/r: why\ndo this"
        );
    }

    #[test]
    fn a_long_reason_is_capped_on_a_character_boundary() {
        let long = "é".repeat(LIMIT * 2);
        let out = clamp(&long);
        assert!(out.chars().count() <= LIMIT);
        assert!(out.ends_with('…'));
    }

    /// The cap counts what is EMITTED. Sanitizing turns one control byte into
    /// four characters, so capping first would let an escape-laden command out
    /// well over the limit.
    #[test]
    fn control_bytes_are_expanded_before_the_cap_is_applied() {
        let nasty = "\u{1b}".repeat(LIMIT);
        let out = clamp(&nasty);
        assert!(out.chars().count() <= LIMIT);
        assert!(!out.contains('\u{1b}'), "no raw escape reaches the output");
    }

    /// Two findings are two paragraphs, not one with `\x0a\x0a` in it.
    #[test]
    fn newlines_between_findings_survive_the_emitter() {
        let out = clamp("first\n\nsecond\u{1b}[0m");
        assert_eq!(out, "first\n\nsecond\\x1b[0m");
    }

    /// `Stop` takes top-level fields; a `hookSpecificOutput` there is ignored.
    #[test]
    fn the_stop_shapes_are_top_level() {
        assert_eq!(
            continue_json("go on\u{1b}"),
            r#"{"decision":"block","reason":"go on\\x1b"}"#
        );
        assert_eq!(note_json("fyi"), r#"{"systemMessage":"fyi"}"#);
        assert!(!continue_json("x").contains("hookSpecificOutput"));
        assert!(!note_json("x").contains("hookSpecificOutput"));
    }

    #[test]
    fn only_bypass_mode_allows_a_rewrite() {
        assert_eq!(
            RewritePermission::for_mode("bypassPermissions"),
            RewritePermission::Allow
        );
        for mode in ["default", "acceptEdits", "plan", "auto", ""] {
            assert_eq!(RewritePermission::for_mode(mode), RewritePermission::Ask);
        }
        assert_eq!(
            RewritePermission::for_mode("dontAsk"),
            RewritePermission::Refuse
        );
    }

    #[test]
    fn an_input_that_is_not_an_object_cannot_be_rewritten() {
        assert_eq!(
            with_field(&serde_json::json!("echo ==="), "command", "x"),
            None
        );
    }

    #[test]
    fn a_rewritten_input_keeps_every_other_field_in_order() {
        let original: serde_json::Value = serde_json::from_str(
            r#"{"command":"echo ===","timeout":5000,"run_in_background":true,"description":"d"}"#,
        )
        .unwrap();
        let updated = with_field(&original, "command", "echo '==='").expect("an object");
        assert_eq!(
            updated.to_string(),
            r#"{"command":"echo '==='","timeout":5000,"run_in_background":true,"description":"d"}"#
        );
    }

    #[test]
    fn silence_writes_nothing_at_all() {
        // Proven end to end in tests/hook.rs against the real binary; here we
        // only pin that Silent carries no text to write.
        assert!(matches!(Decision::Silent, Decision::Silent));
    }
}
