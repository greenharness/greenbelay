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

use crate::rules::{Evidence, Examine, Finding, Input, Rewrite, Rule, Stance, Trend};
use crate::shell::{lex_unhidden, Parsed, Simple, SHELLS};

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

const REMEDY: &str = "`pnpm store status` and `pnpm store path` are safe. \
    For a store already damaged, from the greenrack checkout run \
    `node scripts/pnpm-store-heal.mjs --check` to report it, then the same \
    command without `--check` to repair it.";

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
            let args = cmd.args();
            let script = args
                .iter()
                .position(|w| !w.quoted && w.text == "-c")
                .and_then(|i| args.get(i + 1));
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
                remedy: REMEDY.to_string(),
                span,
            });
        }
    }
    None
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

    #[test]
    fn the_advice_names_the_safe_commands_and_the_heal_script() {
        let f = run("pnpm store prune").unwrap();
        assert!(f.remedy.contains("pnpm store status"));
        assert!(f.remedy.contains("pnpm-store-heal.mjs --check"));
        assert!(f.reason.contains("--offline"));
    }
}
