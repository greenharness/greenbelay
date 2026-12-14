//! `glob-in-flag-value` — a glob inside a flag's value, unquoted.
//!
//! ```sh
//! grep -rn "value-streams" app/ --include=*.tsx --include=*.ts
//! kubectl get pods -o custom-columns=NAME:.metadata.name,READY:.status.containerStatuses[*].ready
//! ```
//!
//! The shell expands `--include=*.ts` before grep ever sees it. Under zsh,
//! which is what the Bash tool runs on a Mac, a glob that matches nothing is
//! a hard error and the command never starts — `no matches found:
//! --include=*.ts` — while one that matches a file in the current directory
//! silently becomes `--include=app.ts`, and grep narrows to that one name
//! without a word. Either way the exit status belongs to whatever clause came
//! next: measured over 32,555 real calls, 95% of these came back reporting
//! success.
//!
//! Quoting is always the right spelling, so a fire on a glob that happened to
//! match is still a true positive.

use crate::rules::rewrite::{self, Edit};
use crate::rules::tool_shell;
use crate::rules::{Confirmed, Context, Dialect, Evidence, Examine, Finding, Rule, Stance, Trend};
use crate::shell::{Parsed, Word};

pub const RULE: Rule = Rule {
    id: "glob-in-flag-value",
    prevents: "The shell expanding a glob inside a flag value, or failing on it, before the program sees it",
    irreversible: false,
    default_stance: Stance::Advise,
    max_stance: Stance::Deny,
    evidence: Evidence {
        // 132 zsh diagnostics in 32,555 calls, flat across five weeks
        // (8.3 · 3.3 · 4.1 · 1.6 · 6.0 · 5.5) and 95% of them reported as
        // success by the tool. Advises from the start for the same reason
        // `stale-base` does: nothing fails, so nothing corrects.
        per_1000: 4.3,
        measured: "2026-09-09",
        trend: Trend::Flat(5),
    },
    examine: Examine::Legacy(examine),
    confirm: Some(confirm),
    rewrite: crate::rules::Rewrite::Command {
        run: rewrite,
        effect: "",
    },
};

/// The flag and the glob of a `--flag=glob` word, when the shell would expand it.
fn glob_flag(word: &Word) -> Option<(&str, &str)> {
    // `rc=$?` is not a glob: the lexer blanks `$(…)` and `${…}` but a
    // bare `$?` or `$VAR` stays, and nothing here can expand it.
    if word.quoted || word.text.contains('$') {
        return None;
    }
    let eq = word.text.find('=')?;
    // `=foo` is `equals-separator`'s shape, not a flag value.
    if eq == 0 || !tool_shell::has_glob(&word.text[eq + 1..]) {
        return None;
    }
    Some((&word.text[..eq], &word.text[eq + 1..]))
}

/// The command with each such value single-quoted, or `None` when it cannot
/// be done without guessing: another shell than zsh or bash, a word whose
/// source is not its own text (an escape), or a result that fires again or
/// whose argv is not the original's.
fn rewrite(command: &str, dialect: Dialect) -> Option<String> {
    if !matches!(dialect, Dialect::Zsh | Dialect::Bash) {
        return None;
    }
    let parsed = crate::shell::lex(command);
    let mut edits = Vec::new();
    for cmd in parsed.judgeable() {
        for w in cmd.args() {
            let Some((flag, glob)) = glob_flag(w) else {
                continue;
            };
            if w.raw != w.text {
                return None;
            }
            edits.push(Edit {
                span: w.at..w.at + w.raw.len(),
                was: w.raw.clone(),
                with: format!("{flag}={}", rewrite::single_quote(glob)),
            });
        }
    }
    if edits.is_empty() {
        return None;
    }
    let fixed = rewrite::apply(command, edits)?;
    let after = crate::shell::lex(&fixed);
    let text = |_: &crate::shell::Simple, w: &Word| w.text.clone();
    (examine(&after).is_none() && rewrite::argv(&parsed, text) == rewrite::argv(&after, text))
        .then_some(fixed)
}

fn examine(parsed: &Parsed) -> Option<Finding> {
    for cmd in parsed.judgeable() {
        for w in cmd.args() {
            let Some((flag, glob)) = glob_flag(w) else {
                continue;
            };
            return Some(Finding {
                reason: format!(
                    "`{}` is expanded by the shell before the program sees it. Under zsh a \
                     glob that matches nothing is a hard error — `no matches found` — and the \
                     command never runs, while one that matches a file in the current \
                     directory silently becomes that one filename. Either way the exit status \
                     belongs to whatever clause came next.",
                    w.text
                ),
                remedy: format!(
                    "Quote the value so the glob reaches the program that understands it: \
                     `{flag}='{glob}'`.",
                ),
                span: w.at..w.at + w.raw.len(),
            });
        }
    }
    None
}

fn confirm(_ctx: &Context, _f: &Finding) -> Confirmed {
    match tool_shell::zsh() {
        Ok(()) => Confirmed::Yes,
        Err(why) => Confirmed::No(why),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_glob_value_is_quoted_and_the_result_is_stable() {
        let fixed = rewrite(
            "grep -rn x . --include=*.ts --exclude=*.min.js",
            Dialect::Zsh,
        )
        .unwrap();
        assert_eq!(fixed, "grep -rn x . --include='*.ts' --exclude='*.min.js'");
        assert_eq!(rewrite(&fixed, Dialect::Zsh), None);
    }

    #[test]
    fn a_value_with_a_variable_is_left_to_the_refusal_or_nothing() {
        assert_eq!(rewrite("grep x --include=$PAT*", Dialect::Zsh), None);
    }

    #[test]
    fn a_quoted_value_needs_no_rewrite() {
        assert_eq!(rewrite("grep x --include='*.ts'", Dialect::Bash), None);
    }

    #[test]
    fn another_shell_gets_no_rewrite() {
        // PowerShell does not glob or expand `=` in native arguments: nothing to fix.
        assert_eq!(
            rewrite("grep -r x --include=*.ts .", Dialect::Unknown),
            None
        );
    }
    use crate::shell::lex;

    fn fires(command: &str) -> bool {
        examine(&lex(command)).is_some()
    }

    #[test]
    fn an_unquoted_glob_in_a_flag_value_fires() {
        assert!(fires(
            "grep -rn x app/ --include=*.tsx --include=*.ts | head -50"
        ));
        assert!(fires(
            "grep -rln --include=*.meta.ts \"\" packages/ui/src | wc -l"
        ));
        assert!(fires(
            "kubectl get pods -o custom-columns=NAME:.metadata.name,READY:.status.containerStatuses[*].ready"
        ));
        assert!(fires(
            "kubectl get pods -o jsonpath={.items[*].metadata.name}"
        ));
        assert!(fires("grep -rn x --include=*.rs crates/*/tests/ | head"));
    }

    #[test]
    fn a_quoted_value_or_a_plain_one_is_silent() {
        assert!(!fires(
            "grep -rn foo app/ --include='*.tsx' --include='*.ts' | head"
        ));
        assert!(!fires("grep -rn bar src/ --include=\"*.rs\" | head"));
        assert!(!fires(
            "grep -rn baz . --exclude-dir=node_modules --include=Makefile"
        ));
        assert!(!fires(
            "kubectl get pods -o jsonpath='{.items[*].metadata.name}'"
        ));
        assert!(!fires("rg -n --glob '*.ts' useLinkTarget app/ | head -20"));
        assert!(!fires("kubectl delete pod x --wait=false"));
        assert!(!fires("git log --format=%h -3"));
        assert!(!fires("bash -c 'grep -rn foo . --include=*.rs' | head"));
        assert!(!fires("python3 -c \"print('--include=*.ts')\""));
        assert!(!fires("echo ===; ls"));
        assert!(!fires("cmd; rc=$?; echo rc=$?"));
        assert!(!fires("grep -rn x --include=$EXT . | head"));
    }

    #[test]
    fn the_span_is_the_word() {
        let f = examine(&lex("grep -rn x app/ --include=*.ts | head")).unwrap();
        assert_eq!(
            &"grep -rn x app/ --include=*.ts | head"[f.span],
            "--include=*.ts"
        );
    }
}
