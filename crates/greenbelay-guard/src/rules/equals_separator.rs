//! `equals-separator` — a bare word that begins with `=`.
//!
//! ```sh
//! sed -n '1,40p' a.rs; echo ===; sed -n '1,40p' b.rs
//! until [ "$st" == "completed" ]; do sleep 10; done
//! ```
//!
//! zsh's `EQUALS` option replaces a word beginning with `=` by the path of
//! the command named after it: `=ls` is `/bin/ls`. So `echo ===` asks for a
//! command called `==`, `[ "$a" == "b" ]` asks for one called `=`, and the
//! lookup fails — `== not found` — with a twist bash never taught anyone:
//! the failure aborts the WHOLE command list. Every clause after the
//! separator is lost, and a wait loop written with `==` dies on its first
//! test. Inside `[[ … ]]` the same `==` is fine, which is why the rule steps
//! around that clause.
//!
//! Loud, mostly: 91% of the real firings came back `is_error`. That is why it
//! ships observing — the repeat rate on the next call (19% when measured) is
//! the number that decides whether it earns `advise`.

use crate::rules::rewrite::{self, Edit};
use crate::rules::tool_shell;
use crate::rules::{Confirmed, Context, Dialect, Evidence, Examine, Finding, Rule, Stance, Trend};
use crate::shell::{Parsed, Simple, Word};

pub const RULE: Rule = Rule {
    id: "equals-separator",
    prevents: "A bare word starting with = being read by the shell as a command or an expansion, not as a separator",
    irreversible: false,
    default_stance: Stance::Observe,
    max_stance: Stance::Deny,
    evidence: Evidence {
        // 78 zsh diagnostics in 32,555 calls (0.0 · 1.7 · 2.1 · 1.5 · 4.6 ·
        // 1.4 per week), all but a handful the `echo ===` idiom between two
        // file reads.
        per_1000: 2.5,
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

/// The words of one clause the shell would take for `=name` expansions.
fn bare_equals_words(cmd: &Simple) -> impl Iterator<Item = &Word> {
    // `[[ … ]]` is parsed by the shell, not expanded, so a `==` inside it
    // is the comparison it looks like. (`(( a == b ))` is the same, but the
    // lexer strips grouping, so it cannot be told apart here — and it did
    // not occur once in 32,555 real calls.)
    let double_bracket = cmd.words.iter().any(|w| !w.quoted && w.text == "[[");
    cmd.words.iter().filter(move |w| {
        // A lone `=` is literal; `EQUALS` needs a name to look up.
        !double_bracket && !w.quoted && w.text.len() >= 2 && w.text.starts_with('=')
    })
}

/// Whether a clause is a POSIX `[` or `test`, where `=` is the comparison.
fn is_posix_test(cmd: &Simple) -> bool {
    matches!(cmd.program(), Some("[" | "test"))
}

/// The command with each bare `=…` word quoted, and a `==` in a `[` or `test`
/// clause spelled `=`; `None` when that cannot be done without guessing:
/// another shell than zsh or bash, a word whose source is not its own text,
/// or a result that fires again or runs a different argv.
fn rewrite(command: &str, dialect: Dialect) -> Option<String> {
    if !matches!(dialect, Dialect::Zsh | Dialect::Bash) {
        return None;
    }
    let parsed = crate::shell::lex(command);
    let mut edits = Vec::new();
    for cmd in parsed.judgeable() {
        for word in bare_equals_words(cmd) {
            // `=ls -l` is the deliberate zsh form (the path of `ls`), and `=(…)`
            // is process substitution: quoting either would break a command
            // that works, so leave both to the refusal.
            if word.raw != word.text
                || cmd.program() == Some(word.text.as_str())
                || word.text.starts_with("=(")
            {
                return None;
            }
            let with = if word.text == "==" && is_posix_test(cmd) {
                String::from("=")
            } else {
                rewrite::single_quote(&word.text)
            };
            edits.push(Edit {
                span: word.at..word.at + word.raw.len(),
                was: word.raw.clone(),
                with,
            });
        }
    }
    if edits.is_empty() {
        return None;
    }
    let fixed = rewrite::apply(command, edits)?;
    let after = crate::shell::lex(&fixed);
    // `==` and `=` are the same comparison to `[`, so they are one word here.
    let text = |cmd: &Simple, word: &Word| {
        if word.text == "==" && is_posix_test(cmd) {
            String::from("=")
        } else {
            word.text.clone()
        }
    };
    (examine(&after).is_none() && rewrite::argv(&parsed, text) == rewrite::argv(&after, text))
        .then_some(fixed)
}

fn examine(parsed: &Parsed) -> Option<Finding> {
    let word = parsed
        .judgeable()
        .find_map(|cmd| bare_equals_words(cmd).next())?;
    let named = &word.text[1..];
    Some(Finding {
        reason: format!(
            "zsh replaces a word beginning with `=` by the path of the command named \
             after it, so `{}` looks up a command called `{named}` and fails — \
             `{named} not found` — and the failure aborts the whole command list: every \
             clause after it is skipped.",
            word.text
        ),
        remedy: String::from(
            "Quote the separator (`echo '==='`) or use characters that are not \
             operators (`---`, `###`); inside `[ ]` and `test` compare with a single \
             `=`, or use `[[ $a == b ]]`.",
        ),
        span: word.at..word.at + word.raw.len(),
    })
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
    fn a_bare_separator_is_quoted_and_the_result_is_stable() {
        let fixed = rewrite("cat a; echo ===; cat b", Dialect::Zsh).unwrap();
        assert_eq!(fixed, "cat a; echo '==='; cat b");
        assert_eq!(rewrite(&fixed, Dialect::Zsh), None);
    }

    #[test]
    fn a_double_equals_in_a_posix_test_becomes_one() {
        assert_eq!(
            rewrite("[ \"$a\" == b ] && echo yes", Dialect::Bash).unwrap(),
            "[ \"$a\" = b ] && echo yes"
        );
    }

    #[test]
    fn a_double_bracket_comparison_is_left_alone() {
        assert_eq!(rewrite("[[ $a == b ]]", Dialect::Zsh), None);
    }

    #[test]
    fn a_deliberate_command_path_expansion_is_left_to_the_refusal() {
        assert_eq!(rewrite("=ls -l", Dialect::Zsh), None);
        assert_eq!(rewrite("diff =(ls) b", Dialect::Zsh), None);
    }

    #[test]
    fn a_word_that_is_not_its_own_source_is_left_to_the_refusal() {
        assert_eq!(rewrite("echo \\===", Dialect::Zsh), None);
    }

    #[test]
    fn another_shell_gets_no_rewrite() {
        // PowerShell does not glob or expand `=` in native arguments: nothing to fix.
        assert_eq!(rewrite("echo ===", Dialect::Unknown), None);
    }
    use crate::shell::lex;

    fn fires(command: &str) -> bool {
        examine(&lex(command)).is_some()
    }

    #[test]
    fn a_bare_equals_word_fires() {
        assert!(fires("sed -n '1,4p' a.rs; echo ===; sed -n '1,4p' b.rs"));
        assert!(fires("head -8 a.rs; echo ======; head -6 b.rs"));
        assert!(fires("cat a | head -100 && echo ===== && cat b"));
        assert!(fires(
            "grep -n sub a.ts | head; echo ==SESSION; grep -n sub b.ts"
        ));
        assert!(fires(
            "echo ====DOC-CONSTS; sed -n 44,80p app/lib/landscapeDoc.ts"
        ));
        assert!(fires("[ \"$a\" == \"1\" ] && echo y"));
        assert!(fires(
            "until [ \"$st\" == \"completed\" ]; do sleep 5; done"
        ));
        assert!(fires("test x == y && echo same"));
    }

    #[test]
    fn a_quoted_or_bracketed_equals_is_silent() {
        assert!(!fires(
            "echo \"=== checkout ===\"; cat app/routes/billing.ts | head"
        ));
        assert!(!fires(
            "echo '=== api shape ==='; sed -n '1,50p' app/routes/api.ts"
        ));
        assert!(!fires("echo --- separator ---; ls"));
        assert!(!fires("[[ $a == 1 ]] && echo y"));
        assert!(!fires("if [ \"$a\" = \"1\" ]; then echo y; fi"));
        assert!(!fires("git log --oneline HEAD^..HEAD"));
        assert!(!fires("curl -s 'https://example.com/x?a==b' | head"));
        assert!(!fires("python3 -c \"print('===')\""));
        assert!(!fires(
            "grep -n \"kind === \" app/lib/dsl/compile.ts | head"
        ));
        assert!(!fires("kubectl delete pod x --wait=false"));
    }

    #[test]
    fn the_span_is_the_word() {
        let src = "cat a; echo ===; cat b";
        let f = examine(&lex(src)).unwrap();
        assert_eq!(&src[f.span], "===");
    }
}
