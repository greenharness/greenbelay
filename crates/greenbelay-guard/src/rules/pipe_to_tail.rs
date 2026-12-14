//! `pipe-to-tail` — a mutating command whose output is trimmed by a pipe.
//!
//! ```sh
//! git push origin main 2>&1 | tail -5      # reports 0 whatever git did
//! ```
//!
//! A pipeline's exit status is the status of its LAST command. `tail` succeeds
//! at tailing an error message, so a rejected push, a push killed by a timeout,
//! and a push that never left the machine all report success — and the trimming
//! discards the error text as well, so the failure is silent in both channels.
//! On 2026-08-20 that cost several pushes that reported exit 0 and had never
//! left the machine.
//!
//! ## Why this is the rule that needed a mechanism
//!
//! Of the habits measured across 43,242 real commands, three were already
//! correcting themselves and this one was not: 40–80 firings per thousand for
//! seven consecutive weeks, no trend. The difference is that the other three
//! are things amont eventually *punishes*, so a feedback loop forms. This one
//! makes failure look like success, so no loop can form — and amont's own
//! generated AGENTS.md block has warned about it the whole time.
//!
//! ## The exemptions are the rule
//!
//! A naive regex for this was wrong one time in five. Three of the four causes
//! are handled by the lexer (quoting, clause boundaries); the fourth is here:
//! `git tag` with no operand LISTS tags, and `git tag --sort=-v:refname | head`
//! is one of the most ordinary git commands there is.

use std::ops::Range;

use crate::analysis::state::Tri;
use crate::rules::rewrite::{self, Edit};
use crate::rules::{Dialect, Evidence, Examine, Finding, Input, Rule, Stance, Trend};
use crate::shell::{Parsed, Simple, Word};

pub const RULE: Rule = Rule {
    id: "pipe-to-tail",
    prevents:
        "A mutating command whose failure is hidden because the pipe's exit status belongs to tail",
    irreversible: false,
    // The only rule that ships blocking, and the only one with the evidence to
    // justify it: seven consecutive weeks with no downward trend, while every
    // other measured habit halved. The usual ladder — observe, then advise,
    // then deny — exists to gather exactly the evidence that already exists
    // here, so walking it again would only delay a decision already made.
    //
    // It fires on roughly one Bash call in twenty-two, which is a lot for a
    // refusal. That is survivable only because the remedy is trivial (run the
    // command bare) and the refusal carries it. If it turns out to be wrong,
    // demotion is one command and takes effect immediately (it silences the
    // rule; the fix note's own `stance deny` is the other way, back to the
    // refusal from `fix`):
    //
    //     git config --global greenbelay.pipe-to-tail.stance observe
    //
    // At stance `fix` the call is corrected instead: the pipeline the finding
    // names runs under `pipefail` in a subshell of its own (see [`rewrite`]).
    // Until the default moves there, each refusal journals `would-fix`.
    default_stance: Stance::Deny,
    max_stance: Stance::Deny,
    evidence: Evidence {
        per_1000: 62.3,
        measured: "2026-08-20",
        trend: Trend::Flat(7),
    },
    examine: Examine::Analysis(examine),
    confirm: None,
    rewrite: crate::rules::Rewrite::Command {
        run: rewrite,
        effect: ", so the exit status is now the pipeline's last non-zero one, not always the \
                 last command's",
    },
};

/// Commands that change something, by program and subcommand.
const MUTATING: &[(&str, &[&str])] = &[
    ("git", &["push", "commit", "tag"]),
    ("kubectl", &["apply", "delete", "replace"]),
    ("helm", &["install", "upgrade"]),
    ("npm", &["publish"]),
    (crate::gate::TABLE_NAME, &["land"]),
];

/// Sinks that TRIM. The defect is identical for `tee`, `less` and `jq`, and
/// they are deliberately absent: the measured rate that justifies this rule was
/// measured for exactly this set, and widening a rule in the same week it
/// graduates destroys the comparison that says whether the guard worked. The
/// backtester can price the wider form later.
const TRIMMING: &[&str] = &["tail", "head", "grep"];

/// `git tag` flags that mean "list", not "create". `--contains` matters most:
/// it takes a value, so `git tag --contains 9dd54d2` has an operand and would
/// otherwise read as a tag being created.
const TAG_LISTING: &[&str] = &[
    "-l",
    "--list",
    "-n",
    "--contains",
    "--no-contains",
    "--points-at",
    "--merged",
    "--no-merged",
    "--sort",
    "--format",
    "--column",
    "--omit-empty",
    "-d",
    "--delete",
    "-v",
    "--verify",
];

fn is_mutating(cmd: &Simple) -> bool {
    let Some(program) = cmd.program() else {
        return false;
    };
    let Some(sub) = cmd.subcommand() else {
        return false;
    };
    // The gate's own name is read through `is_gate_program`, so the table
    // holds its row once, under `gate::TABLE_NAME`.
    let table_program = if crate::gate::is_gate_program(program) {
        crate::gate::TABLE_NAME
    } else {
        program
    };
    if !MUTATING
        .iter()
        .any(|(p, subs)| *p == table_program && subs.contains(&sub))
    {
        return false;
    }
    // A dry run mutates nothing. `kubectl apply --dry-run=client -o yaml | head`
    // is the standard way to render a manifest; blocking it on day one would
    // get the guard uninstalled on day one.
    if cmd.is_dry_run() {
        return false;
    }
    // The help text of a mutating command is read, not run: `amont land --help
    // 2>&1 | head -40` hides nothing. Whole tokens only, so a quoted `--help`
    // or a `-h` inside a cluster stays a mutation. `--version` and the `help`
    // subcommand are not mutating forms to begin with (`help` is no row of
    // MUTATING), so they need no exemption.
    // holds-until: every MUTATING row reads `-h` as help, and the `-m --help`
    // miss stays rare; revisit when a row where `-h` is not help is added.
    if cmd.has_flag("--help") || cmd.has_flag("-h") {
        return false;
    }
    // `git push -n` is a dry run. (`-n` on `git commit` is `--no-verify`, which
    // is a different rule's business — hence the per-subcommand test.)
    if program == "git" && sub == "push" && cmd.has_short('n') {
        return false;
    }
    if program == "git" && sub == "tag" {
        return tag_creates(cmd);
    }
    true
}

/// Bare `git tag` lists; `git tag <name>` creates. Anything carrying a listing
/// or inspection flag is reading, whatever operands it has.
fn tag_creates(cmd: &Simple) -> bool {
    for w in &cmd.words {
        if w.quoted {
            continue;
        }
        let t = w.text.as_str();
        if TAG_LISTING
            .iter()
            .any(|f| t == *f || t.starts_with(&format!("{f}=")))
        {
            return false;
        }
    }
    // operands() excludes the program and the subcommand's own flags; the
    // subcommand word itself is the first operand, so a creating form has two.
    cmd.operands().len() > 1
}

fn examine(input: &Input) -> Option<Finding> {
    findings(input).into_iter().next()
}

/// Every pipeline of `input` that hides a mutating command's status, in
/// source order. [`examine`] reports the first; [`rewrite`] needs them all, so
/// that one correction leaves nothing for the rule to fire on.
fn findings(input: &Input) -> Vec<Finding> {
    let mut out = Vec::new();
    let parsed = match input.legacy {
        Parsed::Opaque(_) => return out,
        parsed => parsed,
    };
    // Indexed over ALL clauses, including any we could not read: `pipeline_sink`
    // walks by position, and a vector with holes in it would let this rule
    // invent a sink that was never there. An unreadable clause marks its whole
    // pipeline, so skipping it here skips the run it belongs to.
    let clauses = parsed.clauses();
    for (i, cmd) in clauses.iter().enumerate() {
        if cmd.opaque.is_some() {
            continue;
        }
        // Only a command that feeds a pipe can have its status swallowed. This
        // is also what exempts `echo msg | git commit -F -`: there git is the
        // SINK, so the pipeline's status is git's status and nothing is hidden.
        if !cmd.next.is_some_and(|c| c.is_pipe()) {
            continue;
        }
        if !is_mutating(cmd) {
            continue;
        }
        let Some(sink) = pipeline_sink(clauses, i) else {
            continue;
        };
        let Some(sink_program) = sink.program() else {
            continue;
        };
        if !TRIMMING.contains(&sink_program) {
            continue;
        }
        // Under `set -o pipefail` the pipeline reports the first failure, so
        // nothing is swallowed. Only a definite yes exempts.
        if pipefail_is_on(input, cmd) {
            continue;
        }
        let verb = describe(cmd);
        out.push(Finding {
            reason: format!(
                "`{verb}` pipes into `{sink_program}`, so the pipeline reports \
                 {sink_program}'s exit status, not {verb}'s. A failed, rejected or \
                 timed-out run reads as success, and the trimming discards the error \
                 text as well."
            ),
            remedy: format!(
                "Run `{verb}` on its own and read its output afterwards. Then verify \
                 the effect rather than the exit code."
            ),
            span: Range {
                start: cmd.at,
                end: sink.end,
            },
        });
    }
    out
}

/// The clause that turns `pipefail` on; the rewrite adds it and nothing else.
const PIPEFAIL: [&str; 3] = ["set", "-o", "pipefail"];

/// `grep` flags that make it stop reading at a match, or never print one.
const GREP_STOPS_EARLY: &[&str] = &[
    "--quiet",
    "--silent",
    "--max-count",
    "--files-with-matches",
    "--files-without-match",
];

/// Whether `stage`, a reader after the mutating command, can close the pipe
/// before the writer is done. The writer then dies of SIGPIPE, which
/// `pipefail` reports as a failure (141) of a push that may have succeeded:
/// the rewrite would trade a hidden failure for a false one, so these keep the
/// refusal. `tail` reads to the end, and so does a plain `grep`. Not
/// exhaustive: `sed q` or an `awk` that exits are not recognised, and still
/// get the rewrite.
fn closes_early(stage: &Simple) -> bool {
    match stage.program() {
        Some("head") => true,
        Some("grep") => {
            ['q', 'm', 'l', 'L'].iter().any(|c| stage.has_short(*c))
                || stage.args().iter().any(|w| {
                    !w.quoted
                        && GREP_STOPS_EARLY
                            .iter()
                            .any(|flag| w.text == *flag || w.text.starts_with(&format!("{flag}=")))
                })
        }
        _ => false,
    }
}

/// The command with each pipeline this rule fires on run as
/// `( set -o pipefail; <pipeline> )`, so its status is the last non-zero one
/// in it, and nothing outside it — other pipelines, the shell's own options —
/// is touched. `None` when that cannot be done without changing meaning:
/// another shell than zsh or bash, a pipeline inside a substitution, one whose
/// clauses change the shell's state (a `cd`, an `exec`, a bare assignment)
/// that the subshell would discard, a sink that can close the pipe early
/// ([`closes_early`]), or a result that still fires or whose argv differs by
/// more than the added `set -o pipefail`.
fn rewrite(command: &str, dialect: Dialect) -> Option<String> {
    if !matches!(dialect, Dialect::Zsh | Dialect::Bash) {
        return None;
    }
    let parsed = crate::shell::lex(command);
    let input = Input::new(command, dialect, &parsed);
    let found = findings(&input);
    if found.is_empty() {
        return None;
    }
    let clauses = parsed.clauses();
    let mut edits = Vec::new();
    for finding in &found {
        let inside: Vec<&Simple> = clauses
            .iter()
            .filter(|c| c.at >= finding.span.start && c.end <= finding.span.end)
            .collect();
        // Every reader after the writer, not only the last: a `head` in the
        // middle closes the writer's pipe just the same.
        if inside.iter().any(|c| rewrite::changes_shell(c))
            || inside.iter().skip(1).any(|c| closes_early(c))
        {
            return None;
        }
        // The first word, not the clause: a clause's `at` can include the
        // blanks before it. A clause's end can also take in the connector
        // after it (`;`, `&&`, `&`), which stays outside the parentheses; a
        // word that itself ends in one (`\;`) fails the argv check below.
        let start = inside.first()?.words.first()?.at;
        let text = command
            .get(start..finding.span.end)?
            .trim_end_matches([' ', '\t', '\n', ';', '&', '|']);
        edits.push(Edit {
            span: start..start + text.len(),
            was: text.to_string(),
            with: format!("( {}; {text} )", PIPEFAIL.join(" ")),
        });
    }
    let added = edits.len();
    let fixed = rewrite::apply(command, edits)?;
    let after = crate::shell::lex(&fixed);
    if !findings(&Input::new(&fixed, dialect, &after)).is_empty() {
        return None;
    }
    let word_text = |_: &Simple, w: &Word| w.text.clone();
    let before_argv = rewrite::argv(&parsed, word_text);
    let after_argv = rewrite::argv(&after, word_text);
    let is_pipefail = |argv: &[String]| argv.iter().map(String::as_str).eq(PIPEFAIL);
    let count = |argv: &[Vec<String>]| argv.iter().filter(|a| is_pipefail(a)).count();
    let inserted = count(&after_argv).checked_sub(count(&before_argv));
    let strip = |argv: Vec<Vec<String>>| -> Vec<Vec<String>> {
        argv.into_iter().filter(|a| !is_pipefail(a)).collect()
    };
    (inserted == Some(added) && strip(before_argv) == strip(after_argv)).then_some(fixed)
}

/// Whether the shell definitely has `pipefail` on where `cmd`'s pipeline runs.
/// `Maybe` (a conditional `set -o pipefail`) is not a yes. The clause's own
/// `at` can include leading blanks, so its first word locates it.
pub(crate) fn pipefail_is_on(input: &Input, cmd: &Simple) -> bool {
    let at = cmd.words.first().map_or(cmd.at, |w| w.at);
    input.analysis().pipefail_at(at) == Tri::Yes
}

/// The last stage of the pipeline that `from` participates in.
pub(crate) fn pipeline_sink(clauses: &[Simple], from: usize) -> Option<&Simple> {
    let mut i = from;
    while clauses.get(i)?.next.is_some_and(|c| c.is_pipe()) {
        i += 1;
    }
    clauses.get(i)
}

fn describe(cmd: &Simple) -> String {
    match (cmd.program(), cmd.subcommand()) {
        (Some(p), Some(s)) => format!("{p} {s}"),
        (Some(p), None) => p.to_string(),
        _ => "the command".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::lex;

    fn mutating(command: &str) -> bool {
        lex(command).clauses().first().is_some_and(is_mutating)
    }

    fn fixed(command: &str) -> Option<String> {
        rewrite(command, Dialect::Zsh)
    }

    #[test]
    fn the_pipeline_runs_under_pipefail_and_the_result_is_stable() {
        let after = fixed("git push origin main 2>&1 | tail -3").unwrap();
        assert_eq!(
            after,
            "( set -o pipefail; git push origin main 2>&1 | tail -3 )"
        );
        assert_eq!(fixed(&after), None);
        assert_eq!(rewrite(&after, Dialect::Bash), None);
    }

    #[test]
    fn only_the_finding_is_wrapped_and_every_finding_is() {
        assert_eq!(
            fixed("cd repo && git push | tail -2; ls | head").as_deref(),
            Some("cd repo && ( set -o pipefail; git push | tail -2 ); ls | head")
        );
        assert_eq!(
            fixed("git push | tail; git tag v1 | grep -v x").as_deref(),
            Some(
                "( set -o pipefail; git push | tail ); ( set -o pipefail; git tag v1 | grep -v x )"
            )
        );
        // The background `&` stays outside: the whole subshell runs in it.
        assert_eq!(
            fixed("git push | tail &").as_deref(),
            Some("( set -o pipefail; git push | tail ) &")
        );
        // Blanks around the pipeline stay outside the parentheses.
        assert_eq!(
            fixed("  git push | tail  ").as_deref(),
            Some("  ( set -o pipefail; git push | tail )  ")
        );
    }

    #[test]
    fn a_stage_before_the_mutating_command_stays_outside() {
        assert_eq!(
            fixed("cat msg | git commit -F - | tail -1").as_deref(),
            Some("cat msg | ( set -o pipefail; git commit -F - | tail -1 )")
        );
    }

    #[test]
    fn quotes_variables_and_a_heredoc_body_are_kept() {
        assert_eq!(
            fixed("git commit -m \"it's $x\" -m 'a | b' | tail -1").as_deref(),
            Some("( set -o pipefail; git commit -m \"it's $x\" -m 'a | b' | tail -1 )")
        );
        assert_eq!(
            fixed("git commit -F- <<'MSG' 2>&1 | tail -8\nsubject | x\nMSG\n").as_deref(),
            Some("( set -o pipefail; git commit -F- <<'MSG' 2>&1 | tail -8 )\nsubject | x\nMSG\n")
        );
    }

    #[test]
    fn what_the_rule_does_not_fire_on_gets_no_rewrite() {
        assert_eq!(fixed("git tag --sort=-v:refname | head"), None);
        assert_eq!(fixed("set -o pipefail; git push | tail"), None);
        assert_eq!(fixed("git status | head; ls | grep x"), None);
        assert_eq!(fixed("echo msg | git commit -F -"), None);
    }

    /// Under `pipefail` a sink that stops reading kills the writer with
    /// SIGPIPE, and a push that went through would report 141.
    #[test]
    fn a_sink_that_closes_the_pipe_early_is_left_to_the_refusal() {
        for command in [
            "git push 2>&1 | head -3",
            "git push | grep -q ok",
            "git push | grep -m1 ok",
            "git push | grep --max-count=1 ok",
            "git push | grep -il ok",
            "git push | grep -vq ok",
            "git push | grep --quiet ok",
            "git push 2>&1 | head -2 | tail -1",
            "git push | tail; git tag v1 | head -1",
        ] {
            assert_eq!(fixed(command), None, "{command}");
        }
        assert!(fixed("git push 2>&1 | grep -v progress").is_some());
    }

    #[test]
    fn a_pipeline_in_a_substitution_or_another_shell_is_left_to_the_refusal() {
        // `$(` followed by `(` would read as arithmetic.
        assert_eq!(fixed("out=$(git push 2>&1 | tail -1)"), None);
        assert_eq!(rewrite("git push | tail", Dialect::Unknown), None);
    }

    /// The point of the rewrite, run by the real shells: a failing push piped
    /// into `tail` exits 0 as written, and non-zero once corrected. A shell
    /// that is not installed is skipped. Unix only: on a Windows runner `bash`
    /// can resolve to WSL's launcher, which is not the shell the tool runs.
    #[cfg(unix)]
    #[test]
    fn the_corrected_pipeline_reports_the_failure() {
        let original = "git push 2>&1 | tail -1";
        let after = fixed(original).unwrap();
        let mixed = fixed("git push 2>&1 | tail -1; true | head -1").unwrap();
        assert!(mixed.ends_with("; true | head -1"), "{mixed}");
        // A failed push now stops the `&&` after it, as a bare push would.
        let chained = fixed("git push 2>&1 | tail -1 && echo next").unwrap();
        let mut ran = 0;
        for shell in ["zsh", "bash"] {
            let run = |command: &str| {
                std::process::Command::new(shell)
                    .args(["-c", command])
                    // Not a repository, wherever the test runs: git exits 128.
                    .env("GIT_DIR", "/nonexistent/greenbelay-test")
                    .output()
                    .ok()
                    .map(|out| out.status.code())
            };
            let Some(as_written) = run(original) else {
                eprintln!("{shell} is not installed: skipped");
                continue;
            };
            ran += 1;
            assert_eq!(as_written, Some(0), "{shell}: {original}");
            // 128 is git's own `not a git repository`, so the status is git's.
            assert_eq!(run(&after).flatten(), Some(128), "{shell}: {after}");
            // A later pipeline is untouched, and keeps the last word.
            assert_eq!(run(&mixed).flatten(), Some(0), "{shell}: {mixed}");
            let printed = std::process::Command::new(shell)
                .args(["-c", &chained])
                .env("GIT_DIR", "/nonexistent/greenbelay-test")
                .output()
                .expect("the shell ran a moment ago");
            assert!(
                !String::from_utf8_lossy(&printed.stdout).contains("next"),
                "{shell}: {chained}"
            );
        }
        assert!(ran > 0, "neither zsh nor bash is installed");
    }

    #[test]
    fn greengate_land_is_mutating_like_amont_land() {
        assert!(mutating("amont land"));
        assert!(mutating("greengate land"));
        assert!(!mutating("greengate land --dry-run"));
        assert!(!mutating("greengate status"));
    }

    #[test]
    fn a_piped_greengate_land_has_the_verdict_of_a_piped_amont_land() {
        let verdict = |command: &str| {
            let parsed = lex(command);
            let input = Input::new(command, crate::rules::Dialect::Bash, &parsed);
            examine(&input).is_some()
        };
        assert!(verdict("amont land | tail -3"));
        assert!(verdict("greengate land | tail -3"));
        assert!(!verdict("greengate status | tail -3"));
    }

    #[test]
    fn help_forms_are_not_mutating() {
        let verdict = |command: &str| {
            let parsed = lex(command);
            let input = Input::new(command, crate::rules::Dialect::Bash, &parsed);
            examine(&input).is_some()
        };
        assert!(!verdict("amont land --help 2>&1 | head -40"));
        assert!(!verdict("git push -h | head"));
        for command in [
            "amont land --help",
            "greengate land --help",
            "amont land -h",
            "greengate land -h",
            "git push --help",
            "git push -h",
            "git tag v1 --help",
            "git tag v1 -h",
        ] {
            assert!(!mutating(command), "{command}");
        }
        for command in [
            "amont land",
            "amont land \"--help\"",
            "git commit -- --help",
            "git commit -ah",
        ] {
            assert!(mutating(command), "{command}");
        }
    }
}
