//! `pnpm-store-prune` — a manual `pnpm store prune`.
//!
//! `pnpm store prune` deletes store files whose hard-link count is 1.
//! esbuild's and msgpackr-extract's postinstall steps unlink the store copy of
//! a file they replace, so a prune removes tarballs the lockfiles still pin and
//! `pnpm install --offline` then fails in every repository sharing the store.
//!
//! Matched on the parsed program and its operands, never on raw text, so an
//! echoed or quoted `pnpm store prune` stays silent. `subcommand()` is
//! git-specific and returns `None` after `pnpm --dir x`, so the operands are
//! scanned for the adjacent pair `store`, `prune`.

use std::path::Path;

use crate::rules::{Evidence, Examine, Finding, Input, Rewrite, Rule, Stance, Trend};
use crate::shell::{lex_unhidden, Parsed, Simple, Word, SHELLS};

pub const RULE: Rule = Rule {
    id: "pnpm-store-prune",
    prevents: "Pruning the shared pnpm store, which removes tarballs the lockfiles still pin and breaks offline installs everywhere",
    irreversible: true,
    default_stance: Stance::Observe,
    max_stance: Stance::Deny,
    evidence: Evidence {
        per_1000: 0.1,
        measured: "2026-12-21",
        trend: Trend::Rare,
    },
    examine: Examine::Analysis(examine),
    confirm: None,
    rewrite: Rewrite::None,
};

// holds-until: a miss in the backtest, or a pnpm release (read at 9.x) that adds a
// valued global option; an unlisted one reads its value as the command (silent).
/// pnpm's global options that take a separate value: `pnpm -C run store prune`
/// has the directory `run`, not a runner.
const VALUED: &[&str] = &[
    "-C",
    "-F",
    "--dir",
    "--filter",
    "--filter-prod",
    "--store-dir",
    "--cache-dir",
    "--state-dir",
    "--modules-dir",
    "--virtual-store-dir",
    "--lockfile-dir",
    "--workspace-dir",
    "--reporter",
    "--loglevel",
    "--registry",
    "--use-node-version",
    "--network-concurrency",
];

/// How deep a `bash -c '…'` string is read for a nested command.
const NESTING: usize = 3;

const SAFE: &str = "`pnpm store status` and `pnpm store path` are safe.";
const SCRIPT: &str = "scripts/pnpm-store-heal.mjs";
const CONFIG_LINE: &str =
    "git config --global greenbelay.plan-review.greenrack.path <absolute-path-to-greenrack>";

/// `s` as one shell word for the host's shell.
fn shell_word(s: &str) -> String {
    let shell = if cfg!(windows) {
        Shell::Windows
    } else {
        Shell::Posix
    };
    quote_word(s, shell)
}

/// Which quoting form a word is written in.
#[derive(Clone, Copy)]
enum Shell {
    Posix,
    Windows,
}

/// `word` as one shell word. POSIX: bare when it holds only `[A-Za-z0-9_./-]`,
/// else in single quotes with `'` written as `'\''`. Windows (cmd and
/// PowerShell, which do not read single quotes): bare when it holds only
/// `[A-Za-z0-9_./\\:-]`, else in double quotes with `"` doubled.
fn quote_word(word: &str, shell: Shell) -> String {
    let (extra_bare, quoted): (&[char], String) = match shell {
        Shell::Posix => (&[], format!("'{}'", word.replace('\'', "'\\''"))),
        Shell::Windows => (&['\\', ':'], format!("\"{}\"", word.replace('"', "\"\""))),
    };
    let is_bare = |c: char| {
        c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '/' | '-') || extra_bare.contains(&c)
    };
    if !word.is_empty() && word.chars().all(is_bare) {
        word.to_string()
    } else {
        quoted
    }
}

/// The advice, given the directory the plan root puts `greenrack` in. The
/// heal script is named by absolute path only when it exists there and the
/// path is valid UTF-8 without a newline; any other case gives the
/// unresolved text, which names the directory tried and how to set it.
fn remedy_for(root: Option<&Path>) -> String {
    let dir = root.map(|r| crate::plan_root::locate(r, "greenrack"));
    remedy_at(dir.as_deref())
}

// `remedy_for` reads `git config` (the per-name `.path` key), so the unit tests
// call `remedy_at` with the directory itself and stay independent of the host.

fn remedy_at(dir: Option<&Path>) -> String {
    let script = dir.map(|d| d.join(SCRIPT));
    let named = script
        .as_deref()
        .filter(|s| s.is_file())
        .and_then(Path::to_str)
        .filter(|s| !s.contains('\n'));
    match named {
        Some(path) => {
            let path = shell_word(path);
            format!(
                "{SAFE} For a store already damaged, run:\n  \
                 (dry run) node {path} --check\n  \
                 (apply)   node {path}"
            )
        }
        None => {
            let tried = dir
                .and_then(Path::to_str)
                .filter(|d| !d.contains('\n'))
                .map(|d| format!(" (looked in {d}, no {SCRIPT})"))
                .unwrap_or_default();
            format!(
                "{SAFE} For a store already damaged, run the greenrack checkout's \
                 `{SCRIPT} --check` to report it, then the same without `--check` \
                 to repair it. The greenrack checkout was not found{tried}; set its \
                 location with:\n  {CONFIG_LINE}"
            )
        }
    }
}

/// The rule's one effectful edge, run only once it has matched. `Input` carries
/// no cwd, so the fallback root is the hook process's own working directory,
/// which the harness starts in the session's; any failure gives the unresolved
/// text.
fn remedy() -> String {
    remedy_for(crate::plan_root::root().as_deref())
}

fn examine(input: &Input) -> Option<Finding> {
    // The legacy reading hides a `bash -c` pipeline; this rule reads the string.
    examine_at(&lex_unhidden(input.src), NESTING, None)
}

/// `outer` is the span of the enclosing `bash -c` clause, when reading its string.
fn examine_at(
    parsed: &Parsed,
    depth: usize,
    outer: Option<std::ops::Range<usize>>,
) -> Option<Finding> {
    for cmd in parsed.clauses() {
        let span = outer.clone().unwrap_or(cmd.at..cmd.end);
        // `bash -c 'pnpm store prune'`: read the string the shell runs.
        if depth > 0 && cmd.program().is_some_and(|p| SHELLS.contains(&p)) {
            let prog = cmd.program().unwrap_or_default();
            let args = cmd.args();
            let script = args
                .iter()
                .position(|w| !w.quoted && is_c_option(prog, &w.text))
                .and_then(|i| script_word(prog, args, i));
            if let Some(script) = script {
                let inner = lex_unhidden(&script.text);
                if let Some(f) = examine_at(&inner, depth - 1, Some(span.clone())) {
                    return Some(f);
                }
            }
        }
        if is_prune(cmd) {
            return Some(Finding {
                reason: "`pnpm store prune` deletes store files with a link count of 1, \
                         and esbuild's and msgpackr-extract's postinstall leave the \
                         store copy that way, so `pnpm install --offline` then fails \
                         for every repository sharing the store."
                    .to_string(),
                remedy: remedy(),
                span,
            });
        }
    }
    None
}

/// The word `-c` runs: the first operand after the cluster at `cluster_at`. The shell
/// goes on reading options there, so `bash -c -O extglob '…'` runs the third
/// word. fish is apart: its `-c` takes the next word as the command.
fn script_word<'a>(program: &str, args: &'a [Word], cluster_at: usize) -> Option<&'a Word> {
    if program == "fish" {
        return args.get(cluster_at + 1);
    }
    let attaches = attaches_values(program);
    let mut at = cluster_at + 1 + valued_words(program, &args.get(cluster_at)?.text);
    while let Some(word) = args.get(at) {
        match word.text.as_str() {
            "--" | "-" => return args.get(at + 1),
            // zsh and ksh end the options at a bare `+`; the others read on.
            "+" if attaches => return args.get(at + 1),
            "+" => at += 1,
            // bash and dash refuse a long option here, and run nothing.
            long if long.starts_with("--") && !attaches => return None,
            long if long.starts_with("--") => at += 1,
            cluster if cluster.starts_with(['-', '+']) => at += 1 + valued_words(program, cluster),
            _ => return Some(word),
        }
    }
    None
}

/// zsh and ksh read what follows `o` in a cluster as its value (`-onomatch`).
fn attaches_values(program: &str) -> bool {
    matches!(program, "zsh" | "ksh")
}

/// How many following words a cluster's value-taking options consume: `o` takes
/// a value in every shell, and only as the last letter where it can be attached;
/// `O` takes one outside zsh, where it is `CORRECT_ALL`.
fn valued_words(program: &str, cluster: &str) -> usize {
    let letters = cluster.get(1..).unwrap_or_default();
    let (letters, last_o) = match letters.split_once('o') {
        Some((before, attached)) if attaches_values(program) => {
            (before, usize::from(attached.is_empty()))
        }
        _ => (letters, 0),
    };
    let separate = letters
        .chars()
        .filter(|&letter| letter == 'o' || (letter == 'O' && program != "zsh"))
        .count();
    last_o + separate
}

/// `-c`, or a short-option cluster holding `c` (`-lc`, `-ic`). Where a value can
/// be attached, a `c` after `o` belongs to it (`-onomatch`).
fn is_c_option(program: &str, t: &str) -> bool {
    t.strip_prefix('-').is_some_and(|r| {
        let flags = match r.split_once('o') {
            Some((before, _)) if attaches_values(program) => before,
            _ => r,
        };
        flags.contains('c') && r.chars().all(|c| c.is_ascii_alphabetic())
    })
}

/// Whether the clause is pnpm's `store prune`, read as pnpm reads it: global
/// options (and their values) are skipped, then the first word is the command.
fn is_prune(cmd: &Simple) -> bool {
    let program = cmd.program();
    if program != Some("pnpm") && program != Some("corepack") {
        return false;
    }
    if cmd.has_flag("--help") || cmd.has_short('h') {
        return false;
    }
    let mut words: Vec<&str> = Vec::new();
    let mut args = cmd.args().iter();
    let mut after_ddash = false;
    while let Some(w) = args.next() {
        let t = w.text.as_str();
        if !after_ddash && !w.quoted && t == "--" {
            after_ddash = true;
        } else if after_ddash || !t.starts_with('-') {
            words.push(t);
        } else if VALUED.contains(&t) {
            args.next();
        }
    }
    let mut words = words.into_iter();
    // `corepack pnpm@9 store prune`: the first word is the wrapped program.
    if program == Some("corepack") {
        match words.next() {
            Some(p) if p == "pnpm" || p.starts_with("pnpm@") => {}
            _ => return false,
        }
    }
    words.next() == Some("store") && words.next() == Some("prune")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(command: &str) -> Option<Finding> {
        let parsed = crate::shell::lex(command);
        examine(&Input::new(
            command,
            crate::rules::Dialect::Unknown,
            &parsed,
        ))
    }

    fn fires(command: &str) -> bool {
        run(command).is_some()
    }

    #[test]
    fn fires_wherever_it_sits() {
        for c in [
            "pnpm store prune",
            "cd x && pnpm store prune",
            "pnpm -C x store prune",
            "pnpm --dir x store prune",
            "pnpm --dir=x store prune",
            "pnpm store prune --force",
            "corepack pnpm store prune",
            "corepack pnpm@9 store prune",
            "pnpm store --store-dir X prune",
            "pnpm -C run store prune",
            "pnpm --dir exec store prune",
            "env pnpm store prune",
            "sudo pnpm store prune",
            "sudo -u root env FOO=1 pnpm store prune",
            "bash -c 'pnpm store prune'",
            "sh -c \"cd x && pnpm store prune\"",
            "sudo bash -c 'corepack pnpm@9 store prune'",
            "ls | pnpm store prune; echo done",
        ] {
            assert!(fires(c), "should fire: {c}");
        }
    }

    #[test]
    fn stays_silent_on_everything_else() {
        for c in [
            "pnpm store add left-pad",
            "pnpm store path",
            "pnpm store status",
            "pnpm install",
            "pnpm prune",
            "echo pnpm store prune",
            "git commit -m \"pnpm store prune\"",
            "pnpm run store prune",
            "pnpm exec store prune",
            "pnpm store add prune",
            "pnpm store path prune",
            "pnpm store prune --help",
            "pnpm store prune -h",
            "pnpm add store prune",
            "pnpm -C x add store prune",
            "pnpm dlx store prune",
            "corepack enable pnpm",
            "corepack yarn store prune",
            "bash -c 'echo pnpm store prune'",
            "bash -c 'pnpm install'",
        ] {
            assert!(!fires(c), "should be silent: {c}");
        }
    }

    fn tmp(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("gb-pnpm-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d); // a leftover of an earlier run, or none
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn with_script(dir: &std::path::Path) {
        std::fs::create_dir_all(dir.join("scripts")).unwrap();
        std::fs::write(dir.join(SCRIPT), "").unwrap();
    }

    #[test]
    fn the_advice_names_the_safe_commands_and_the_heal_script() {
        let f = run("pnpm store prune").unwrap();
        assert!(f.remedy.contains("pnpm store status"));
        assert!(f.remedy.contains("pnpm-store-heal.mjs"));
        assert!(f.remedy.contains("--check"));
        assert!(f.reason.contains("--offline"));
    }

    #[test]
    fn a_resolved_greenrack_gives_an_absolute_path_for_both_commands() {
        let root = tmp("plain");
        with_script(&root.join("greenrack"));
        let r = remedy_at(Some(&root.join("greenrack")));
        let script = root.join("greenrack").join(SCRIPT);
        let script = shell_word(script.to_str().unwrap());
        assert!(
            r.contains(&format!("(dry run) node {script} --check\n")),
            "{r}"
        );
        assert!(r.contains(&format!("(apply)   node {script}")), "{r}");
        assert!(!r.contains("from the greenrack checkout"), "{r}");
        let _ = std::fs::remove_dir_all(&root); // scratch under the temp dir
    }

    #[test]
    fn a_path_with_a_space_or_a_quote_is_quoted_for_the_shell() {
        let root = tmp("quote");
        let odd = root.join("my dir's");
        with_script(&odd.join("greenrack"));
        let r = remedy_at(Some(&odd.join("greenrack")));
        let script = odd.join("greenrack").join(SCRIPT);
        let word = shell_word(script.to_str().unwrap());
        if cfg!(windows) {
            assert!(word.starts_with('"'), "{word}");
        } else {
            assert!(word.starts_with('\'') && word.contains("'\\''"), "{word}");
        }
        assert!(r.contains(&format!("node {word} --check")), "{r}");
        assert_eq!(shell_word("/a/b-c_d.mjs"), "/a/b-c_d.mjs");
        let _ = std::fs::remove_dir_all(&root); // scratch under the temp dir
    }

    #[test]
    fn a_windows_path_is_double_quoted_and_a_posix_one_single_quoted() {
        let path = r#"C:\my dir\it's "x"\heal.mjs"#;
        assert_eq!(
            quote_word(path, Shell::Windows),
            r#""C:\my dir\it's ""x""\heal.mjs""#
        );
        assert_eq!(
            quote_word(path, Shell::Posix),
            r#"'C:\my dir\it'\''s "x"\heal.mjs'"#
        );
        assert_eq!(quote_word(r"C:\a\b-c.mjs", Shell::Windows), r"C:\a\b-c.mjs");
        assert_eq!(quote_word("/a/b-c_d.mjs", Shell::Windows), "/a/b-c_d.mjs");
        assert_eq!(quote_word("/a b", Shell::Posix), "'/a b'");
        assert_eq!(quote_word("", Shell::Windows), "\"\"");
    }

    #[test]
    fn without_the_script_the_advice_says_where_it_looked_and_how_to_set_it() {
        let root = tmp("absent");
        std::fs::create_dir_all(root.join("greenrack")).unwrap();
        for r in [remedy_at(Some(&root.join("greenrack"))), remedy_at(None)] {
            assert!(r.contains(CONFIG_LINE), "{r}");
            assert!(r.contains("pnpm-store-heal.mjs --check"), "{r}");
            assert!(!r.contains("(dry run)"), "{r}");
        }
        assert!(remedy_at(Some(&root.join("greenrack"))).contains("looked in"));
        // A file where the root directory is expected.
        let file = root.join("afile");
        std::fs::write(&file, "").unwrap();
        assert!(remedy_at(Some(&file)).contains(CONFIG_LINE));
        let _ = std::fs::remove_dir_all(&root); // scratch under the temp dir
    }

    #[test]
    fn a_command_that_is_not_a_prune_does_not_fire() {
        assert!(run("pnpm store status").is_none());
    }
}
