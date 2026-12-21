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

use crate::rules::{Evidence, Examine, Finding, Rule, Stance, Trend};
use crate::shell::Parsed;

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
    examine: Examine::Legacy(examine),
    confirm: None,
    rewrite: crate::rules::Rewrite::None,
};

/// Operands that make what follows an argument of another program, not a pnpm
/// subcommand: `pnpm run store prune` runs a script named `store`.
const RUNNERS: &[&str] = &["run", "exec", "dlx", "create"];

pub(crate) const REMEDY: &str = "`pnpm store status` and `pnpm store path` are safe. \
    For a store already damaged, from the greenrack checkout run \
    `node scripts/pnpm-store-heal.mjs --check` to report it, then the same \
    command without `--check` to repair it.";

fn examine(parsed: &Parsed) -> Option<Finding> {
    for cmd in parsed.judgeable() {
        let program = cmd.program();
        if program != Some("pnpm") && program != Some("corepack") {
            continue;
        }
        if cmd.has_flag("--help") || cmd.has_short('h') {
            continue;
        }
        let ops: Vec<&str> = cmd.operands().iter().map(|w| w.text.as_str()).collect();
        // `corepack pnpm store prune`: the first operand is the wrapped program.
        let ops = if program == Some("corepack") {
            match ops.split_first() {
                Some((&"pnpm", rest)) => rest.to_vec(),
                _ => continue,
            }
        } else {
            ops
        };
        let Some(at) = ops.windows(2).position(|p| p == ["store", "prune"]) else {
            continue;
        };
        if ops[..at].iter().any(|o| RUNNERS.contains(o)) {
            continue;
        }
        return Some(Finding {
            reason: "`pnpm store prune` deletes store files with a link count of 1, \
                     and esbuild's and msgpackr-extract's postinstall leave the \
                     store copy that way, so `pnpm install --offline` then fails \
                     for every repository sharing the store."
                .to_string(),
            remedy: REMEDY.to_string(),
            span: cmd.at..cmd.end,
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::lex;

    fn fires(command: &str) -> bool {
        examine(&lex(command)).is_some()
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
        ] {
            assert!(!fires(c), "should be silent: {c}");
        }
    }

    #[test]
    fn the_advice_names_the_safe_commands_and_the_heal_script() {
        let f = examine(&lex("pnpm store prune")).unwrap();
        assert!(f.remedy.contains("pnpm store status"));
        assert!(f.remedy.contains("pnpm-store-heal.mjs --check"));
        assert!(f.reason.contains("--offline"));
    }
}
