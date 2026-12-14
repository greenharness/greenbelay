//! What every rewriter shares: applying span edits, quoting a word, and the
//! check that a rewrite changed the quoting of the command and nothing else.
//!
//! A rewriter is a pure `fn(&str, Dialect) -> Option<String>` beside its rule.
//! `None` is always safe: the hook then refuses the command as it did before
//! there were rewriters, and never lets a half-trusted correction through.

use crate::shell::{Parsed, Simple, Word};
use std::ops::Range;

/// One replacement in the original command: `span` held `was`, now holds `with`.
pub struct Edit {
    pub span: Range<usize>,
    pub was: String,
    pub with: String,
}

/// The edits applied right to left, so an earlier span is never shifted by a
/// later one. `None` when a span does not hold what the lexer said it held
/// (a stale offset), or when two spans overlap.
pub fn apply(source: &str, mut edits: Vec<Edit>) -> Option<String> {
    edits.sort_by_key(|edit| edit.span.start);
    if edits
        .windows(2)
        .any(|pair| pair[0].span.end > pair[1].span.start)
    {
        return None;
    }
    let mut out = source.to_string();
    for edit in edits.iter().rev() {
        if source.get(edit.span.clone())? != edit.was {
            return None;
        }
        out.replace_range(edit.span.clone(), &edit.with);
    }
    Some(out)
}

/// `text` as one single-quoted shell word; an embedded `'` closes the quote,
/// is escaped, and reopens it.
pub fn single_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

/// Programs whose effect on the shell itself would stop at a subshell's
/// closing parenthesis. A denylist: a function call that changes state is not
/// on it, which matters only for the clauses of a pipeline a rewriter wraps.
const SHELL_STATE: &[&str] = &[
    "cd", "pushd", "popd", "exec", "export", "unset", "set", "setopt", "unsetopt", "source", ".",
    "alias", "trap", "ulimit", "umask", "shopt", "declare", "typeset", "local", "readonly", "eval",
    "read", "wait", "fg", "bg",
];

/// Whether running `clause` in a subshell would lose an effect it has on the
/// shell: a state-changing builtin, a bare assignment, or a clause inside a
/// substitution (wrapping there could turn `$(` into `$((`). An unreadable
/// clause is judged as changing it.
pub fn changes_shell(clause: &Simple) -> bool {
    if clause.opaque.is_some() || clause.nested.is_some() {
        return true;
    }
    match clause.program() {
        Some(program) => SHELL_STATE.contains(&program),
        // Words but no program: only assignments, which the subshell drops.
        None => !clause.words.is_empty(),
    }
}

/// The unquoted text of every word of every clause, `normalised` per word.
/// Two commands with the same list run the same argv under any shell that
/// reads their quoting the same way.
pub fn argv(parsed: &Parsed, normalised: impl Fn(&Simple, &Word) -> String) -> Vec<Vec<String>> {
    parsed
        .clauses()
        .iter()
        .map(|clause| {
            clause
                .words
                .iter()
                .map(|word| normalised(clause, word))
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_apply_from_the_right_and_keep_the_rest() {
        let edits = vec![
            Edit {
                span: 0..1,
                was: "a".into(),
                with: "xx".into(),
            },
            Edit {
                span: 4..5,
                was: "c".into(),
                with: "yyy".into(),
            },
        ];
        assert_eq!(apply("a b c d", vec![]).as_deref(), Some("a b c d"));
        assert_eq!(apply("a b c d", edits).as_deref(), Some("xx b yyy d"));
    }

    #[test]
    fn a_stale_or_overlapping_edit_is_refused() {
        let stale = vec![Edit {
            span: 0..1,
            was: "z".into(),
            with: "q".into(),
        }];
        assert_eq!(apply("abc", stale), None);
        let overlap = vec![
            Edit {
                span: 0..2,
                was: "ab".into(),
                with: "x".into(),
            },
            Edit {
                span: 1..3,
                was: "bc".into(),
                with: "y".into(),
            },
        ];
        assert_eq!(apply("abc", overlap), None);
    }

    #[test]
    fn a_single_quote_inside_is_escaped() {
        assert_eq!(single_quote("a*b"), "'a*b'");
        assert_eq!(single_quote("it's"), "'it'\\''s'");
    }
}
