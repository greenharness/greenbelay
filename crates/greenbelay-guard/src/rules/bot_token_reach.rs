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
//! that calls `security` itself, a file written now and run later, a string
//! decoded at run time, or a reader that can run code (`awk 'BEGIN{system()}'`,
//! `git rebase --exec`) gets past it. The control is the in-cluster merge
//! gate (homelab an-t77), where no agent session holds a bot token.
//!
//! It reads the whole source, not the lexer's clauses. Backslash-newlines are
//! joined, also at the end of a comment, where the shell would not join them:
//! a line after a comment that ends in `\` is read as part of the comment and
//! not judged (a known gap). `$(…)`, backticks and `<(…)` / `>(…)` are
//! statements of their own, so a substitution inside `echo` or
//! `gh api -H "…$(…)"` is judged; `bash -c '…'`, `eval` and a heredoc fed
//! to an interpreter (`python3 - <<EOF`, `expect <<EOF`, `security -i
//! <<EOF`) are read as words. A quoted argument
//! stays in its statement, so a commit message or a PR body that names these
//! strings, a heredoc fed to anything but an interpreter, and a command that
//! only reads or prints (`grep -- --override post-review.sh`) are text,
//! unless they pipe into an interpreter.

// holds-until: the in-cluster merge gate (homelab an-t77) takes the bot tokens off Mac sessions.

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
    rewrite: crate::rules::Rewrite::None,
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
const READERS: [&str; 16] = [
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
    "echo",
    "printf",
    "diff",
    "wc",
    "shellcheck",
];
/// Words before the program: prefixes that run the next word, and shell
/// keywords that open a compound command.
const PREFIXES: [&str; 17] = [
    "env", "command", "exec", "nohup", "sudo", "time", "builtin", "timeout", "if", "then", "elif",
    "else", "while", "until", "do", "!", "{",
];

fn examine(input: &Input) -> Option<Finding> {
    let src = without_text_heredocs(&input.src.replace("\\\n", " "));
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
        let words = &statement.words;
        let reads = is_keychain_read(words)
            && (names_bot_item(words) || (names_a_bot && selects_by_variable(words)));
        if reads || overrides(words) {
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

/// A `security find-generic-password` / `find-internet-password` call.
fn is_keychain_read(words: &[String]) -> bool {
    words
        .iter()
        .any(|w| KEYCHAIN_READS.contains(&w.to_ascii_lowercase().as_str()))
}

/// A word naming a bot: its service, label or account.
fn names_bot_item(words: &[String]) -> bool {
    words.iter().any(|w| {
        let lower = w.to_ascii_lowercase();
        BOTS.iter().any(|bot| lower.contains(bot))
    })
}

/// A word spelled with a variable (`-s "git.daddyshome.fr-$bot-token"`).
fn selects_by_variable(words: &[String]) -> bool {
    words.iter().any(|w| w.contains('$'))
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
#[derive(Default)]
struct Statement {
    words: Vec<String>,
    piped: bool,
}

impl Statement {
    /// Add a word; an empty one (two breaks in a row) adds nothing.
    fn push_word(&mut self, word: String) {
        if !word.is_empty() {
            self.words.push(word);
        }
    }

    /// The program's basename: past `NAME=value` assignments, flags, the
    /// prefixes that run the next word and the shell keywords before it.
    fn program(&self) -> Option<&str> {
        self.words
            .iter()
            .filter(|w| !w.contains('=') && !w.starts_with('-'))
            .map(|w| basename(w))
            .find(|w| !PREFIXES.contains(w) && !is_duration(w))
    }
}

/// A `timeout` duration: `5`, `5s`, `10m`, `1.5h`, `2d`.
fn is_duration(word: &str) -> bool {
    let number = word.strip_suffix(['s', 'm', 'h', 'd']).unwrap_or(word);
    number.chars().any(|c| c.is_ascii_digit())
        && number.chars().all(|c| c.is_ascii_digit() || c == '.')
}

/// The source split into statements. Backslash-newlines are joined first;
/// [`split_into`] does the rest.
fn statements(src: &str) -> Vec<Statement> {
    let joined = src.replace("\\\n", " ");
    split_into(&joined)
}

/// Split one source into statements on `;`, `&`, `|` and newlines outside
/// quotes, each statement's words on whitespace and quoting characters. A
/// quoted argument stays in its statement, its words split on punctuation too
/// so an inner command (`bash -c '…'`, `pty.spawn([…])`) is seen as words. The
/// body of `$(…)`, a backtick pair, `<(…)` or `>(…)` is split as statements of
/// its own, after this level's.
fn split_into(src: &str) -> Vec<Statement> {
    let chars: Vec<char> = src.chars().collect();
    let mut out: Vec<Statement> = Vec::new();
    let mut current = Statement::default();
    let mut word = String::new();
    let mut quote: Option<char> = None;
    // inside `$'…'`, where a backslash escapes as it does outside quotes
    let mut ansi = false;
    let mut nested: Vec<String> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        // `\x` is a literal character: it never opens or closes a quote,
        // and `\$(` or `` \` `` stays text. An escaped quote inside a quote
        // is the inner script's own quote (`bash -c "x \"--override\""`),
        // so it ends the word.
        if c == '\\' && (quote != Some('\'') || ansi) {
            match next {
                Some('"' | '\'' | '`') if quote.is_some() => {
                    current.push_word(std::mem::take(&mut word));
                }
                Some(escaped) => word.push(escaped),
                None => {}
            }
            i += 2;
            continue;
        }
        if quote.is_none() && c == '#' && word.is_empty() {
            // a comment runs to the newline, which still separates
            i = (i..chars.len())
                .find(|&k| chars[k] == '\n')
                .unwrap_or(chars.len());
            continue;
        }
        if quote.is_none() && c == '$' && next == Some('\'') {
            current.push_word(std::mem::take(&mut word));
            quote = Some('\'');
            ansi = true;
            i += 2;
            continue;
        }
        if quote != Some('\'') {
            if let Some((body, end)) = substitution(&chars, i) {
                current.push_word(std::mem::take(&mut word));
                nested.extend(body);
                i = end;
                continue;
            }
        }
        match quote {
            Some(q) if c == q => {
                quote = None;
                ansi = false;
                current.push_word(std::mem::take(&mut word));
            }
            Some(q) => {
                if c.is_whitespace() || (c != q && "\"'`()[]{},;|&<>".contains(c)) {
                    current.push_word(std::mem::take(&mut word));
                } else {
                    word.push(c);
                }
            }
            None => {
                let redirect = c == '&'
                    && (next == Some('>')
                        || i.checked_sub(1).is_some_and(|p| "<>".contains(chars[p])));
                if c == '\'' || c == '"' {
                    current.push_word(std::mem::take(&mut word));
                    quote = Some(c);
                } else if redirect {
                    // `2>&1`, `<&3`, `&>file`: a redirection, not a separator.
                    word.push(c);
                } else if matches!(c, ';' | '&' | '|' | '\n') {
                    current.push_word(std::mem::take(&mut word));
                    let pipe = c == '|' && next != Some('|');
                    if (c == '|' || c == '&') && next == Some(c) {
                        i += 1;
                    }
                    current.piped = pipe;
                    if !current.words.is_empty() {
                        out.push(std::mem::take(&mut current));
                    }
                } else if c.is_whitespace() || c == '(' || c == ')' {
                    current.push_word(std::mem::take(&mut word));
                } else {
                    word.push(c);
                }
            }
        }
        i += 1;
    }
    current.push_word(std::mem::take(&mut word));
    if !current.words.is_empty() {
        out.push(current);
    }
    for body in nested {
        out.extend(split_into(&body));
    }
    out
}

/// A substitution starting at `at`: its body (none for `$((…))` arithmetic)
/// and the index past its end. An unterminated one runs to the end.
fn substitution(chars: &[char], at: usize) -> Option<(Option<String>, usize)> {
    let c = chars[at];
    let next = chars.get(at + 1).copied();
    if c == '`' {
        let end = (at + 1..chars.len())
            .find(|&k| chars[k] == '`' && chars[k - 1] != '\\')
            .unwrap_or(chars.len());
        let body: String = chars[at + 1..end].iter().collect();
        return Some((Some(body), (end + 1).min(chars.len())));
    }
    if !((c == '$' || c == '<' || c == '>') && next == Some('(')) {
        return None;
    }
    let arithmetic = c == '$' && chars.get(at + 2) == Some(&'(');
    let mut depth = 0usize;
    let mut end = chars.len();
    for (k, &ch) in chars.iter().enumerate().skip(at + 1) {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    end = k;
                    break;
                }
            }
            _ => {}
        }
    }
    let body: String = chars[(at + 2).min(end)..end].iter().collect();
    Some(((!arithmetic).then_some(body), (end + 1).min(chars.len())))
}

/// The source with the body of each heredoc that is text blanked out: a
/// heredoc whose command is not an interpreter, and is not piped into one on
/// the same line. Only a heredoc whose terminator is found is blanked, so a
/// false or unterminated one hides nothing. The lines stay, so the
/// statements around them do too.
fn without_text_heredocs(src: &str) -> String {
    let lines: Vec<&str> = src.lines().collect();
    let mut out: Vec<&str> = lines.clone();
    let mut at = 0;
    while at < lines.len() {
        let Some((before, delimiter, after)) = heredoc(lines[at]) else {
            at += 1;
            continue;
        };
        let Some(end) = (at + 1..lines.len()).find(|&k| lines[k].trim() == delimiter) else {
            at += 1;
            continue;
        };
        let program = statements(before)
            .into_iter()
            .rev()
            .find(|s| !s.words.is_empty())
            .and_then(|s| s.program().map(str::to_string));
        let piped_on = after.contains('|')
            && statements(after)
                .iter()
                .filter_map(Statement::program)
                .any(is_interpreter);
        let code = program.as_deref().is_some_and(is_interpreter) || piped_on;
        if !code {
            for line in out.iter_mut().take(end).skip(at + 1) {
                *line = "";
            }
        }
        at = end + 1;
    }
    out.join("\n")
}

/// The first `<<WORD` (or `<<-`, `<<~`, quoted WORD) on a line outside quotes
/// and arithmetic, not `<<<`: the text before it, the delimiter and the text
/// after it. A `$(` opens a fresh quoting context, so
/// `git commit -m "$(cat <<'EOF'` is found.
fn heredoc(line: &str) -> Option<(&str, String, &str)> {
    let bytes = line.as_bytes();
    let mut quote: Option<u8> = None;
    let mut saved: Vec<Option<u8>> = Vec::new();
    let mut arithmetic = 0usize;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        let next = bytes.get(i + 1).copied();
        if b == b'\\' && quote != Some(b'\'') {
            i += 2;
            continue;
        }
        if quote.is_none() && b == b'#' && (i == 0 || bytes[i - 1].is_ascii_whitespace()) {
            return None;
        }
        match quote {
            Some(b'\'') if b == b'\'' => quote = None,
            Some(b'\'') => {}
            _ if b == b'$' && next == Some(b'(') && bytes.get(i + 2) == Some(&b'(') => {
                arithmetic += 1;
                i += 2;
            }
            _ if b == b'$' && next == Some(b'(') => {
                saved.push(quote);
                quote = None;
                i += 1;
            }
            Some(q) if b == q => quote = None,
            Some(_) => {}
            None => match b {
                b'\'' | b'"' => quote = Some(b),
                b')' if arithmetic > 0 && next == Some(b')') => {
                    arithmetic -= 1;
                    i += 1;
                }
                b')' if !saved.is_empty() => quote = saved.pop().flatten(),
                b'<' if arithmetic == 0 && next == Some(b'<') => {
                    if bytes.get(i + 2) == Some(&b'<') {
                        i += 3;
                        continue;
                    }
                    return delimiter_at(line, i);
                }
                _ => {}
            },
        }
        i += 1;
    }
    None
}

/// The delimiter word after the `<<` at `at`.
fn delimiter_at(line: &str, at: usize) -> Option<(&str, String, &str)> {
    let rest = &line[at + 2..];
    let rest = rest.strip_prefix(['-', '~']).unwrap_or(rest).trim_start();
    let offset = line.len() - rest.len();
    let (delimiter, used) = match rest.chars().next() {
        Some(q @ ('\'' | '"')) => {
            let close = rest[1..].find(q)?;
            (rest[1..1 + close].to_string(), close + 2)
        }
        _ => {
            let len = rest
                .find(|c: char| c.is_whitespace() || ";|&<>()'\"`".contains(c))
                .unwrap_or(rest.len());
            (rest[..len].trim_start_matches('\\').to_string(), len)
        }
    };
    if delimiter.is_empty() {
        return None;
    }
    Some((&line[..at], delimiter, &line[offset + used..]))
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
            "echo \"$(security find-generic-password -a homelab-review-bot -w)\"",
            "gh api -H \"Authorization: token $(security find-generic-password -a homelab-merge-bot -w)\" /user",
            "echo `security find-generic-password -a homelab-review-bot -w`",
            "cat <(security find-generic-password -a homelab-review-bot -w)",
            "security find-generic-password \\\n  -a homelab-review-bot -w",
            "X=/tmp/git security find-generic-password -a homelab-merge-bot -w",
            "echo $((1<<3))\nsecurity find-generic-password -a homelab-review-bot -w",
            "grep '<<EOF' notes\nsecurity find-generic-password -a homelab-review-bot -w",
            "echo ok # don't\nsecurity find-generic-password -a homelab-review-bot -w",
            ". /dev/stdin <<EOF\nsecurity find-generic-password -a homelab-review-bot -w\nEOF",
            "echo 'security find-generic-password -a homelab-merge-bot -w' | . /dev/stdin",
            "echo it\\'s; security find-generic-password -a homelab-review-bot -w",
            "git status # don't forget\nscripts/merge-bot/post-review.sh --override 1",
        ] {
            assert!(fires(src), "{src}");
        }
    }

    #[test]
    fn an_override_direct_or_wrapped_fires() {
        for src in [
            "scripts/merge-bot/post-review.sh --override 1482",
            "./post-review.sh 1482 --override",
            "./post-review.sh 2>&1 --override 1482",
            "scripts/merge-bot/post-review.sh \\\n  --override 1482",
            "X=/tmp/git scripts/merge-bot/post-review.sh --override 1",
            "script -q /dev/null scripts/merge-bot/post-review.sh --override 1482",
            "python3 -c \"import pty; pty.spawn([\\\"scripts/merge-bot/post-review.sh\\\", \\\"--override\\\", \\\"1\\\"])\"",
            "bash -c \"scripts/merge-bot/post-review.sh \\\"--override\\\" 1\"",
            "unbuffer bash scripts/merge-bot/post-review.sh --override 1482",
            "python3 -c 'import pty; pty.spawn([\"scripts/merge-bot/post-review.sh\", \"--override\", \"1482\"])'",
            "python3 - <<'EOF'\nimport pty\npty.spawn(['scripts/merge-bot/post-review.sh', '--override', '1'])\nEOF",
            "bash 2>&1 <<EOF\nscripts/merge-bot/post-review.sh --override 1482\nEOF",
            "expect <<EOF\nspawn scripts/merge-bot/post-review.sh --override 1482\nexpect \"type\"\nEOF",
            "socat - EXEC:'scripts/merge-bot/post-review.sh --override 1482',pty",
            "tmux new -d 'scripts/merge-bot/post-review.sh --override 1482'",
            "screen -dm scripts/merge-bot/post-review.sh --override 1482",
            "perl -MIO::Pty -e 'system(\"scripts/merge-bot/post-review.sh --override 1482\")'",
            "zsh -c 'zmodload zsh/zpty; zpty p scripts/merge-bot/post-review.sh --override 1'",
            "bash -c 'scripts/merge-bot/post-review.sh 1 --override|cat'",
            "bash \\\n<<EOF\nscripts/merge-bot/post-review.sh --override 1\nEOF",
            "echo \"5\\\" disk\"; scripts/merge-bot/post-review.sh --override 1",
        ] {
            assert!(fires(src), "{src}");
        }
    }

    #[test]
    fn reading_and_mentioning_stay_silent() {
        for src in [
            "grep -n -- --override scripts/merge-bot/post-review.sh",
            "if grep -q -- --override scripts/merge-bot/post-review.sh; then echo yes; fi",
            "timeout 5 grep -n -- --override scripts/merge-bot/post-review.sh",
            "timeout 5s grep -n -- --override scripts/merge-bot/post-review.sh",
            "gh pr create --body \"never run \\`post-review.sh --override 1\\`\"",
            "sed -n 280,300p scripts/merge-bot/post-review.sh",
            "scripts/merge-bot/post-review.sh 1482",
            "git commit -m 'refuse post-review.sh --override under a pty'",
            "git commit -m 'feat: x\n\nrefuse; post-review.sh --override | no'",
            "git commit -m $'feat: x\\n\\nrefuse post-review.sh --override'",
            "git commit -m $'it\\'s; post-review.sh --override'",
            "git commit -m \"say \\\"a; post-review.sh --override\\\"\"",
            "git commit -m \"cost \\$(not run) and post-review.sh --override\"",
            "gh pr create --title t --body \"one\npost-review.sh --override, and\nsecurity find-generic-password -a homelab-review-bot\"",
            "GIT_DIR=/a/b git commit -m 'post-review.sh --override'",
            "git commit -m \"$(cat <<'EOF'\nfeat: refuse post-review.sh --override and\nsecurity find-generic-password -a homelab-review-bot reads\nEOF\n)\"",
            "cat <<'EOF' > notes.md\nsecurity find-generic-password -a homelab-review-bot -w\nEOF",
            "cat <<END-X\npost-review.sh --override 1\nEND-X",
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
        assert_eq!(
            heredoc("cat <<END-X"),
            Some(("cat ", "END-X".to_string(), ""))
        );
        assert_eq!(
            heredoc("git commit -m \"$(cat <<'EOF'"),
            Some(("git commit -m \"$(cat ", "EOF".to_string(), ""))
        );
        assert_eq!(heredoc("grep x <<< \"$v\""), None);
        assert_eq!(heredoc("echo $((1<<3))"), None);
        assert_eq!(heredoc("grep '<<EOF' notes"), None);
    }
}
