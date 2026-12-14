//! The Bash rewriters replayed over real commands.
//!
//! `fixtures/fix-backtest.jsonl` holds one JSON string per line: Bash
//! commands from two weeks of real sessions on which `pipe-to-tail`,
//! `glob-in-flag-value` or `equals-separator` fired, reduced to their
//! structure (every free word is a placeholder `w1`, `w2`…; programs, flag
//! names, operators, quoting and punctuation are kept). Each was kept only
//! when `greenbelay check` fired the same of the three rules on the reduced
//! form as on the original. The generator is `scripts/fix-backtest-fixture.py`.
//!
//! Every firing whose rewrite is made must come back as a command that no
//! longer fires; each rewriter itself returns `None` unless the argv is
//! unchanged but for quoting (or, for `pipe-to-tail`, the added
//! `set -o pipefail`). A firing with no rewrite falls back to the refusal,
//! so the share of those is measured, and held to a floor, not hidden.

use greenbelay_guard::rules::{self, Dialect, Input, Rewrite, Rule};

const FIXTURE: &str = include_str!("fixtures/fix-backtest.jsonl");

/// Each rule, the firings the fixture must hold for it, and the share of
/// them (in percent) whose rewrite must be made.
const RULES: [(&Rule, usize, usize); 3] = [
    (&rules::pipe_to_tail::RULE, 100, MIN_PIPE),
    (&rules::glob_in_flag_value::RULE, 100, MIN_GLOB),
    (&rules::equals_separator::RULE, 50, MIN_EQUALS),
];
/// Measured 125 of 150 (83%): a `head` or early-exiting `grep` sink keeps
/// the refusal, since under `pipefail` it would report SIGPIPE (141).
const MIN_PIPE: usize = 80;
const MIN_GLOB: usize = 95;
const MIN_EQUALS: usize = 95;

fn commands() -> Vec<String> {
    FIXTURE
        .lines()
        .map(|line| serde_json::from_str(line).expect("one JSON string per line"))
        .collect()
}

fn fires(rule: &Rule, command: &str) -> bool {
    let parsed = greenbelay_guard::shell::lex(command);
    rule.judge(&Input::new(command, Dialect::Zsh, &parsed))
        .is_some()
}

#[test]
fn every_rewrite_made_no_longer_fires() {
    let commands = commands();
    for (rule, at_least, min_share) in RULES {
        let Rewrite::Command { run: rewrite, .. } = rule.rewrite else {
            panic!("{} has no command rewriter", rule.id);
        };
        let (mut fired, mut made) = (0usize, 0usize);
        for command in &commands {
            if !fires(rule, command) {
                continue;
            }
            fired += 1;
            let Some(after) = rewrite(command, Dialect::Zsh) else {
                continue;
            };
            made += 1;
            assert_ne!(
                &after, command,
                "{}: a rewrite that changed nothing",
                rule.id
            );
            assert!(
                !fires(rule, &after),
                "{}: still fires after the rewrite\n  before: {command}\n  after:  {after}",
                rule.id
            );
            assert_eq!(
                rewrite(&after, Dialect::Zsh),
                None,
                "{}: the rewrite is not stable: {after}",
                rule.id
            );
        }
        eprintln!(
            "{}: {fired} firings, {made} rewritten, {} left to the refusal",
            rule.id,
            fired - made
        );
        assert!(fired >= at_least, "{}: only {fired} firings", rule.id);
        assert!(
            made * 100 >= fired * min_share,
            "{}: {made} of {fired} rewritten, under {min_share}%",
            rule.id
        );
    }
}

/// The fix note appends `effect` straight after the corrected command, so a
/// non-empty one must bring its own `, `.
#[test]
fn every_effect_reads_as_a_clause() {
    for (rule, _, _) in RULES {
        let Rewrite::Command { effect, .. } = rule.rewrite else {
            continue;
        };
        assert!(
            effect.is_empty() || effect.starts_with(", "),
            "{}: {effect:?}",
            rule.id
        );
    }
}

/// Prints a spread of pairs per rule, for the hand check the plan asks for:
/// `cargo test -p greenbelay-guard --test fix_backtest -- --ignored --nocapture`.
#[test]
#[ignore = "prints samples for a hand check; asserts nothing"]
fn samples_for_the_hand_check() {
    let commands = commands();
    for (rule, _, _) in RULES {
        let Rewrite::Command { run: rewrite, .. } = rule.rewrite else {
            continue;
        };
        let pairs: Vec<(String, Option<String>)> = commands
            .iter()
            .filter(|c| fires(rule, c))
            .map(|c| (c.clone(), rewrite(c, Dialect::Zsh)))
            .collect();
        let step = (pairs.len() / 12).max(1);
        for (before, after) in pairs.iter().step_by(step) {
            eprintln!("[{}]\n  {before}\n  {after:?}", rule.id);
        }
    }
}
