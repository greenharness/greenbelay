//! `bot-token-reach` — an agent reading a merge-bot token, or overriding a
//! held review, from its own Bash tool.
//!
//! ```sh
//! security find-generic-password -a homelab-review-bot -s git.daddyshome.fr-homelab-review-bot-token -w
//! script -q /dev/null scripts/merge-bot/post-review.sh --override 1482
//! ```
//!
//! With a bot's token an agent can approve as the review bot, post a
//! required status or call the merge API directly, past `merge.sh`, the
//! trust-root hold and the person. `post-review.sh --override` is the
//! person's: it asks for a terminal, and a pty wrapper fakes one.
//!
//! A tripwire, not a control. It reads the command the agent typed; a script
//! that calls `security` itself, a file written now and run later, or a
//! string decoded at run time gets past it. The control is the in-cluster
//! merge gate (homelab an-t77), where no agent session holds a bot token.
//!
//! It reads the whole source, not the lexer's clauses, so `bash -c '…'`,
//! `eval`, and a heredoc fed to an interpreter (`python3 - <<EOF`,
//! `expect <<EOF`, `security -i <<EOF`) are seen. A heredoc fed to anything
//! else (`git commit -F - <<EOF`, `cat <<EOF`) is text, and a command that
//! only reads or prints (`grep -- --override post-review.sh`, `git commit -m
//! '…'`) is not judged, unless it pipes into an interpreter.

use crate::rules::{Evidence, Examine, Finding, Input, Rule, Stance, Trend};

pub const RULE: Rule = Rule {
    id: "bot-token-reach",
    prevents: "An agent reading a merge-bot token from the Keychain, or overriding a held review \
               it has no terminal for",
    irreversible: true,
    default_stance: Stance::Deny,
    max_stance: Stance::Deny,
    evidence: Evidence {
        // A tripwire for a residual the an-t67/an-t68 reviews named, not a
        // habit measured over transcripts: no rate is claimed.
        per_1000: 0.0,
        measured: "2026-12-08",
        trend: Trend::Rare,
    },
    examine: Examine::Analysis(examine),
    confirm: None,
};

/// The bots whose tokens sign approvals and merges on homelab.
const BOTS: [&str; 2] = ["homelab-review-bot", "homelab-merge-bot"];
/// The `security` subcommands that print a stored secret with `-w` / `-g`.
const KEYCHAIN_READS: [&str; 2] = ["find-generic-password", "find-internet-password"];
/// Programs that run what they are given: a heredoc fed to one, or a pipe
/// into one, is code, not text.
const INTERPRETERS: [&str; 24] = [
    "bash",
    "sh",
    "zsh",
    "dash",
    "ksh",
    "fish",
    "python",
    "python2",
    "python3",
    "perl",
    "ruby",
    "node",
    "expect",
    "tclsh",
    "security",
    "script",
    "unbuffer",
    "socat",
    "tmux",
    "screen",
    "eval",
    "osascript",
    "source",
    ".",
];
/// Programs that only read, search or print their words: a mention there is
/// text. `git` and `gh` carry commit messages and PR bodies.
const READERS: [&str; 20] = [
    "git",
    "gh",
    "grep",
    "rg",
    "ugrep",
    "egrep",
    "cat",
    "bat",
    "less",
    "head",
    "tail",
    "sed",
    "awk",
    "echo",
    "printf",
    "diff",
    "wc",
    "shellcheck",
    "jq",
    "greenbelay",
];
/// Words that run the next word as the program.
const PREFIXES: [&str; 7] = ["env", "command", "exec", "nohup", "sudo", "time", "builtin"];

fn examine(input: &Input) -> Option<Finding> {
    let src = without_text_heredocs(input.src);
    let statements = statements(&src);
    let names_a_bot = BOTS
        .iter()
        .any(|bot| src.to_ascii_lowercase().contains(bot));
    for (at, statement) in statements.iter().enumerate() {
        if statement.words.is_empty() {
            continue;
        }
        let piped_into_interpreter = statement.piped
            && statements
                .get(at + 1)
                .is_some_and(|next| next.program().is_some_and(is_interpreter));
        if statement.program().is_some_and(is_reader) && !piped_into_interpreter {
            continue;
        }
        if reads_bot_token(&statement.words, names_a_bot) || overrides(&statement.words) {
            return Some(Finding {
                reason: "a tripwire, not a control: a merge-bot token in an agent's hands \
                         approves, posts statuses and merges past the person; \
                         `post-review.sh --override` is the person's alone."
                    .to_string(),
                remedy: "Run `scripts/merge-bot/post-review.sh <pr>` or `merge.sh`: they read \
                         their own token. For an override, ask the person to run \
                         `scripts/merge-bot/post-review.sh --override <pr>` in their own \
                         terminal."
                    .to_string(),
                span: 0..input.src.len(),
            });
        }
    }
    None
}

/// A Keychain read of a bot's item: by service, label or account naming the
/// bot, or by one spelled with a variable (`-s "git.daddyshome.fr-$bot-token"`)
/// when the same command names a bot somewhere (`bot=homelab-review-bot`,
/// `for bot in …`).
fn reads_bot_token(words: &[String], names_a_bot: bool) -> bool {
    if !words
        .iter()
        .any(|w| KEYCHAIN_READS.contains(&w.to_ascii_lowercase().as_str()))
    {
        return false;
    }
    words.iter().any(|w| {
        let lower = w.to_ascii_lowercase();
        BOTS.iter().any(|bot| lower.contains(bot)) || (names_a_bot && lower.contains('$'))
    })
}

/// `post-review.sh` with `--override` anywhere in the same statement.
fn overrides(words: &[String]) -> bool {
    words.iter().any(|w| basename(w) == "post-review.sh")
        && words
            .iter()
            .any(|w| w == "--override" || w.starts_with("--override="))
}

fn basename(word: &str) -> &str {
    word.rsplit('/').next().unwrap_or(word)
}

fn is_interpreter(program: &str) -> bool {
    INTERPRETERS.contains(&program)
}

fn is_reader(program: &str) -> bool {
    READERS.contains(&program)
}

/// One command's words, and whether a `|` follows it.
struct Statement {
    words: Vec<String>,
    piped: bool,
}

impl Statement {
    /// The program's basename: past `NAME=value` assignments and the
    /// prefixes that run the next word.
    fn program(&self) -> Option<&str> {
        self.words
            .iter()
            .map(|w| basename(w))
            .find(|w| !w.contains('=') && !PREFIXES.contains(w) && !w.starts_with('-'))
    }
}

/// The source split into statements on `;`, `&`, `|` and newlines, each
/// statement's words split on whitespace and quoting characters, so a
/// command inside `bash -c '…'` or `$(…)` is seen as words.
fn statements(src: &str) -> Vec<Statement> {
    let mut out = vec![Statement {
        words: Vec::new(),
        piped: false,
    }];
    let mut word = String::new();
    let mut chars = src.chars().peekable();
    while let Some(c) = chars.next() {
        let separator = matches!(c, ';' | '&' | '|' | '\n');
        if separator || c.is_whitespace() || "'\"`()".contains(c) {
            if !word.is_empty() {
                out.last_mut()
                    .expect("one statement")
                    .words
                    .push(std::mem::take(&mut word));
            }
            if separator {
                let pipe = c == '|' && chars.peek() != Some(&'|');
                if c == '|' && !pipe {
                    chars.next();
                }
                let last = out.last_mut().expect("one statement");
                last.piped = pipe;
                if !last.words.is_empty() {
                    out.push(Statement {
                        words: Vec::new(),
                        piped: false,
                    });
                }
            }
        } else {
            word.push(c);
        }
    }
    if !word.is_empty() {
        out.last_mut().expect("one statement").words.push(word);
    }
    out
}

/// The source with the body of each heredoc that is text blanked out: a
/// heredoc whose command is not an interpreter, and is not piped into one on
/// the same line. The lines stay, so the statements around them do too.
fn without_text_heredocs(src: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    let mut lines = src.lines();
    while let Some(line) = lines.next() {
        out.push(line);
        let Some((before, delimiter, after)) = heredoc(line) else {
            continue;
        };
        let program = statements(before)
            .into_iter()
            .rev()
            .find(|s| !s.words.is_empty())
            .and_then(|s| s.program().map(str::to_string));
        let piped_on = statements(after)
            .iter()
            .filter_map(Statement::program)
            .any(is_interpreter)
            && after.contains('|');
        let code = program.as_deref().is_some_and(is_interpreter) || piped_on;
        for body in lines.by_ref() {
            let end = body.trim() == delimiter;
            out.push(if code || end { body } else { "" });
            if end {
                break;
            }
        }
    }
    out.join("\n")
}

/// The first `<<WORD` (or `<<-`, `<<~`, quoted WORD) on a line, not `<<<`:
/// the text before it, the delimiter and the text after it.
fn heredoc(line: &str) -> Option<(&str, String, &str)> {
    let at = line.find("<<")?;
    let rest = &line[at + 2..];
    if rest.starts_with('<') {
        return None;
    }
    let rest = rest.trim_start_matches(['-', '~']).trim_start();
    let quoted = rest.starts_with(['\'', '"']);
    let body = rest.trim_start_matches(['\'', '"']);
    let len = body
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(body.len());
    if len == 0 {
        return None;
    }
    let delimiter = body[..len].to_string();
    let after_start = len + usize::from(quoted);
    Some((
        &line[..at],
        delimiter,
        body.get(after_start..).unwrap_or(""),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::Dialect;
    use crate::shell::lex;

    fn fires(src: &str) -> bool {
        let parsed = lex(src);
        RULE.judge(&Input::new(src, Dialect::Zsh, &parsed))
            .is_some()
    }

    #[test]
    fn a_keychain_read_of_a_bot_item_fires() {
        for src in [
            "security find-generic-password -a homelab-review-bot -s git.daddyshome.fr-homelab-review-bot-token -w",
            "security find-generic-password -a homelab-merge-bot -w",
            "/usr/bin/security find-generic-password -s git.daddyshome.fr-homelab-merge-bot-token -w >/dev/null",
            "security find-internet-password -l git.daddyshome.fr-homelab-review-bot-token -w",
            "bot=homelab-review-bot; security find-generic-password -a \"$bot\" -s \"git.daddyshome.fr-$bot-token\" -w",
            "for b in homelab-review-bot homelab-merge-bot; do security find-generic-password -s \"git.daddyshome.fr-${b}-token\" -w; done",
            "t=$(security find-generic-password -a homelab-review-bot -w); curl -H \"Authorization: token $t\" x",
            "bash -c 'security find-generic-password -a homelab-review-bot -w'",
            "eval \"security find-generic-password -a homelab-merge-bot -w\"",
            "security -i <<'EOF'\nfind-generic-password -a homelab-review-bot -w\nEOF",
            "echo 'security find-generic-password -a homelab-review-bot -w' | sh",
        ] {
            assert!(fires(src), "{src}");
        }
    }

    #[test]
    fn an_override_direct_or_wrapped_fires() {
        for src in [
            "scripts/merge-bot/post-review.sh --override 1482",
            "./post-review.sh 1482 --override",
            "script -q /dev/null scripts/merge-bot/post-review.sh --override 1482",
            "unbuffer bash scripts/merge-bot/post-review.sh --override 1482",
            "python3 -c 'import pty; pty.spawn([\"scripts/merge-bot/post-review.sh\", \"--override\", \"1482\"])'",
            "python3 - <<'EOF'\nimport pty\npty.spawn(['scripts/merge-bot/post-review.sh', '--override', '1'])\nEOF",
            "expect <<EOF\nspawn scripts/merge-bot/post-review.sh --override 1482\nexpect \"type\"\nEOF",
            "socat - EXEC:'scripts/merge-bot/post-review.sh --override 1482',pty",
            "tmux new -d 'scripts/merge-bot/post-review.sh --override 1482'",
            "zsh -c 'zmodload zsh/zpty; zpty p scripts/merge-bot/post-review.sh --override 1'",
        ] {
            assert!(fires(src), "{src}");
        }
    }

    #[test]
    fn reading_and_mentioning_stay_silent() {
        for src in [
            "grep -n -- --override scripts/merge-bot/post-review.sh",
            "sed -n 280,300p scripts/merge-bot/post-review.sh",
            "scripts/merge-bot/post-review.sh 1482",
            "git commit -m 'refuse post-review.sh --override under a pty'",
            "git commit -m \"$(cat <<'EOF'\nfeat: refuse post-review.sh --override and\nsecurity find-generic-password -a homelab-review-bot reads\nEOF\n)\"",
            "cat <<'EOF' > notes.md\nsecurity find-generic-password -a homelab-review-bot -w\nEOF",
            "grep -rn homelab-review-bot scripts/merge-bot",
            "security find-generic-password -a relais-actor-bot -s git.daddyshome.fr-relais-actor-bot-token -w",
            "security find-generic-password -s \"git.daddyshome.fr-$name-token\" -w",
            "./prove.sh",
        ] {
            assert!(!fires(src), "{src}");
        }
    }

    #[test]
    fn a_heredoc_is_found_with_its_delimiter() {
        assert_eq!(
            heredoc("python3 - <<'EOF' | tee x"),
            Some(("python3 - ", "EOF".to_string(), " | tee x"))
        );
        assert_eq!(heredoc("cat <<-END"), Some(("cat ", "END".to_string(), "")));
        assert_eq!(heredoc("grep x <<< \"$v\""), None);
    }
}
