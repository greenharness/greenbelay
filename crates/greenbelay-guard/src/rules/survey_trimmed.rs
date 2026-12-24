//! `survey-trimmed` — a survey of in-flight work piped into `head` or `tail`.
//!
//! ```sh
//! greenbelay board --repo x | head -15     # hides the rows past fifteen
//! ```
//!
//! The board, the programme frontier and the host slots list what other
//! sessions are working. A cut shows no sign of the rows it dropped, so a
//! session reads a short list as the whole one. On 2026-11-30
//! `greenbelay board | head -15` hid a worktree doing the same ticket.
//!
//! The rule is a text match on command names: it imports nothing from relais
//! or greengate (ADR-0091, under the tool boundaries of ADR-0075). The
//! surveyed commands are one table, [`SURVEYS`]. `pipefail` exempts nothing,
//! because the defect is the cut rows, not the exit status. A `grep` before
//! the cut does not exempt it either: `board | grep x | head` still cuts.
//!
//! Known limit: the subcommand is read as the leading words that are not
//! flags, so a global option with a value before it (`relais --dir d
//! programme list | head`) is not matched.

use std::ops::Range;

use crate::names::{BIN, CONFIG_PREFIX};
use crate::rules::pipe_to_tail::pipeline_sink;
use crate::rules::{Evidence, Examine, Finding, Input, Rule, Stance, Trend};
use crate::shell::{Parsed, Simple};

pub const RULE: Rule = Rule {
    id: "survey-trimmed",
    prevents: "A survey of in-flight work read cut short, so a session misses the work another session has under way",
    irreversible: false,
    default_stance: Stance::Deny,
    max_stance: Stance::Deny,
    evidence: Evidence {
        per_1000: EVIDENCE_PER_1000,
        measured: EVIDENCE_MEASURED,
        trend: Trend::Flat(4),
    },
    examine: Examine::Analysis(examine),
    confirm: None,
    rewrite: crate::rules::Rewrite::None,
};

/// 1,499 of 122,251 calls, `greenbelay backtest --rule survey-trimmed --since
/// 2026-10-31`; weekly 0.5 to 20.8, rising since the board shipped.
const EVIDENCE_PER_1000: f32 = 12.3;
const EVIDENCE_MEASURED: &str = "2026-11-30";

/// Surveyed commands: a program basename and the operands that follow it.
const SURVEYS: &[(&str, &[&str])] = &[
    ("greenbelay", &["board"]),
    ("greenlift", &["programme", "frontier"]),
    ("greenlift", &["programme", "list"]),
    ("greenlift", &["programme", "next"]),
    ("relais", &["programme", "frontier"]),
    ("relais", &["programme", "list"]),
    ("relais", &["programme", "next"]),
    ("greengate", &["slots"]),
];

const CUTTING: &[&str] = &["head", "tail"];

fn basename(program: &str) -> &str {
    program.rsplit('/').next().unwrap_or(program)
}

/// The surveyed command `cmd` runs, spelled as the user would, if any.
fn survey(cmd: &Simple) -> Option<String> {
    let program = basename(cmd.program()?);
    let args = cmd.args();
    if args
        .iter()
        .any(|w| !w.quoted && matches!(w.text.as_str(), "--help" | "-h"))
    {
        return None;
    }
    let operands: Vec<&str> = args
        .iter()
        .filter(|w| !w.quoted && !w.text.starts_with('-'))
        .map(|w| w.text.as_str())
        .collect();
    SURVEYS
        .iter()
        .find(|(name, subs)| *name == program && operands.starts_with(subs))
        .map(|(name, subs)| format!("{name} {}", subs.join(" ")))
}

/// The first `head` or `tail` after clause `from` in its pipeline.
fn cutter(clauses: &[Simple], from: usize) -> Option<(&Simple, &str)> {
    let sink = pipeline_sink(clauses, from)?;
    let sink_index = clauses.iter().position(|c| std::ptr::eq(c, sink))?;
    clauses[from + 1..=sink_index].iter().find_map(|c| {
        let program = basename(c.program()?);
        CUTTING.iter().find(|n| **n == program).map(|n| (c, *n))
    })
}

fn examine(input: &Input) -> Option<Finding> {
    let parsed = match input.legacy {
        Parsed::Opaque(_) => return None,
        parsed => parsed,
    };
    let clauses = parsed.clauses();
    for (i, cmd) in clauses.iter().enumerate() {
        if cmd.opaque.is_some() || !cmd.next.is_some_and(|c| c.is_pipe()) {
            continue;
        }
        let Some(verb) = survey(cmd) else {
            continue;
        };
        let Some((cut, cut_program)) = cutter(clauses, i) else {
            continue;
        };
        return Some(Finding {
            reason: format!(
                "`{verb}` is piped into `{cut_program}`, which cuts the survey short: \
                 the rows past the cut are hidden silently, and they may be work \
                 another session is doing."
            ),
            remedy: format!(
                "Run `{verb}` bare, or filter it with `grep` or `jq`. If the refusal is \
                 wrong for you, demote it: `git config --global {CONFIG_PREFIX}{}.stance \
                 advise` ({BIN} reads it at once).",
                RULE.id
            ),
            span: Range {
                start: cmd.at,
                end: cut.end,
            },
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::lex;

    #[test]
    fn the_finding_names_the_cut_and_the_demotion() {
        let command = "greenbelay board --repo x | head -15";
        let parsed = lex(command);
        let input = Input::new(command, crate::rules::Dialect::Bash, &parsed);
        let finding = examine(&input).expect("fires");
        assert_eq!(
            finding.reason,
            "`greenbelay board` is piped into `head`, which cuts the survey short: \
             the rows past the cut are hidden silently, and they may be work \
             another session is doing."
        );
        assert_eq!(
            finding.remedy,
            "Run `greenbelay board` bare, or filter it with `grep` or `jq`. If the refusal is \
             wrong for you, demote it: `git config --global greenbelay.survey-trimmed.stance \
             advise` (greenbelay reads it at once)."
        );
    }
}
