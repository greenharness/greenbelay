//! `features-unsynced` — a push of a branch that changes code a feature owns
//! and no file under `features/` (decisions ADR-0093, `harness.feature-map`,
//! the t06 sync mechanism).
//!
//! ```sh
//! git push -u origin feat/tick   # crates/relais/src/programme/tick.rs changed, features/ not
//! ```
//!
//! A feature file stays true by the plan's `## Features` delta. Nothing
//! counted the pull requests that changed a feature's code and left its file
//! alone, so whether the delta is written could not be measured. This rule
//! counts them, one journal line per push, and ships at `observe`: it prints
//! nothing. It moves to `advise` after two weeks of relais pull requests if
//! fewer than 1 in 4 flagged branches are then called `aligned` by the
//! implementation review; it never denies (`max_stance` is `advise`).
//!
//! ## Where it speaks
//!
//! `examine` fires on the shape of a push, as `push-browser-check` does.
//! `confirm` resolves the push (`greenbelay_guard::push_target`, which reads
//! `amont land` too) and, for each pushed branch of a repository whose pushed
//! commit has a `features/` tree, reads the branch's changes since its
//! merge-base with the remote's default branch:
//!
//! - a change under `features/`: journalled `synced`, silent;
//! - otherwise, greencrag's `for` over the product paths (what the features
//!   block's `is_excluded` leaves) names the owning features: the rule fires,
//!   and the hook journals it `watched` at `observe`;
//! - greencrag cannot answer, or the pushed commit is not the checkout's
//!   `HEAD` (greencrag reads the working tree's map): journalled
//!   `unverifiable` with the cause, silent.
//!
//! Every journal line of this rule carries `repo=<name> branch=<b>` in its
//! excerpt, so the count is read per branch: the latest line per repository
//! and branch wins (`docs/features-unsynced.md` has the command).

use crate::implementation_review as review;
use greenbelay_guard::git;
use greenbelay_guard::journal;
use greenbelay_guard::push_target::{self, Kind, Push, Target};
use greenbelay_guard::rules::{
    Confirmed, Context, Evidence, Examine, Finding, Rule, Stance, Trend,
};
use greenbelay_guard::shell::Parsed;
use std::path::Path;
use std::time::Duration;

pub const RULE_ID: &str = "features-unsynced";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    prevents: "A pull request that changes a feature's code and not its feature file, uncounted",
    irreversible: false,
    default_stance: Stance::Observe,
    max_stance: Stance::Advise,
    evidence: Evidence {
        per_1000: 0.0,
        measured: "2026-12-09",
        trend: Trend::Rare,
    },
    examine: Examine::Legacy(examine),
    confirm: Some(confirm),
};

/// greencrag's `for` is given this long on a push; past it, the push goes on
/// and the line says `unverifiable`.
const DEADLINE: Duration = Duration::from_secs(5);
/// Feature ids named in one excerpt; the rest are a count.
const MAX_NAMED: usize = 8;
const FEATURES_DIR: &str = "features";

const REMEDY: &str = "Add a `## Features` section to the plan naming the feature files and the \
                      Rules or Scenarios this change adds or changes, and change those files under \
                      features/ in this branch; leave it if the change is aligned (a refactor, or \
                      behaviour the files already state).";

fn examine(parsed: &Parsed) -> Option<Finding> {
    let cmd = push_target::find(parsed)?;
    if cmd.is_dry_run() || cmd.has_short('n') {
        return None;
    }
    if cmd
        .operands()
        .iter()
        .skip(2)
        .any(|w| to_default_branch(&w.text))
    {
        return None;
    }
    Some(Finding {
        reason: "This push changes code a feature owns and no file under features/.".to_string(),
        remedy: REMEDY.to_string(),
        span: cmd.at..cmd.end,
    })
}

fn to_default_branch(refspec: &str) -> bool {
    let dst = refspec.rsplit(':').next().unwrap_or(refspec);
    let dst = dst.strip_prefix('+').unwrap_or(dst);
    let dst = dst.strip_prefix("refs/heads/").unwrap_or(dst);
    matches!(dst, "main" | "master")
}

fn confirm(context: &Context, _finding: &Finding) -> Confirmed {
    let Some(cmd) = push_target::find(context.parsed) else {
        return Confirmed::No("the push could not be read a second time");
    };
    let (repo, targets) = match push_target::resolve_for(context, cmd) {
        Push::Resolved { repo, targets } => (repo, targets),
        Push::DryRun => return Confirmed::No("dry-run"),
        Push::DeleteOnly => return Confirmed::No("delete-only"),
        Push::Refused(_) => return Confirmed::No("land-refused"),
        Push::Unresolvable { .. } => return Confirmed::No("unresolvable"),
    };
    let Some(name) = review::repo_name(&repo) else {
        return Confirmed::No("the repository has no name");
    };
    let mut said = Confirmed::No("no-feature-map");
    for target in targets.iter().filter(|t| t.kind == Kind::Branch) {
        match judge(&repo, &name, target) {
            Judged::Unsynced { reason, excerpt } => {
                return Confirmed::YesSaying {
                    floor: None,
                    ceiling: Some(Stance::Advise),
                    reason,
                    excerpt,
                    remedy: None,
                }
            }
            Judged::Quiet(why) => said = Confirmed::No(why),
        }
    }
    said
}

/// What one pushed branch showed.
#[derive(Debug, PartialEq, Eq)]
enum Judged {
    /// Code a feature owns changed and `features/` did not.
    Unsynced { reason: String, excerpt: String },
    /// Nothing to count, or a line already journalled (`synced`,
    /// `unverifiable`): the reason the rule stays silent.
    Quiet(&'static str),
}

fn judge(repo: &Path, name: &str, target: &Target) -> Judged {
    let branch = target
        .dst
        .strip_prefix("refs/heads/")
        .unwrap_or(&target.dst);
    let pushed = target.src.as_str();
    let head =
        |tree: Option<&str>| format!("repo={name} branch={branch} tree={}", tree.unwrap_or("-"));
    // `ls-tree -d`: a missing path is empty output on exit 0, a broken
    // repository a failure, and a file named `features` is not a map.
    match git::stdout_in(
        repo,
        &["ls-tree", "-d", "--name-only", pushed, "--", FEATURES_DIR],
    ) {
        None => {
            unverifiable(
                name,
                &head(None),
                "`git ls-tree` of the pushed commit failed",
            );
            return Judged::Quiet("unverifiable");
        }
        Some(listed) if listed.trim().is_empty() => return Judged::Quiet("no-feature-map"),
        Some(_) => {}
    }
    let tree = crate::content_id::content_id(repo, pushed).ok();
    let tree = tree.as_deref().map(short);
    let changed = match changed_paths(repo, pushed) {
        Ok(changed) => changed,
        Err(why) => {
            unverifiable(name, &head(tree), &why);
            return Judged::Quiet("unverifiable");
        }
    };
    let map_prefix = format!("{FEATURES_DIR}/");
    if changed.iter().any(|path| path.starts_with(&map_prefix)) {
        record(name, "synced", &head(tree));
        return Judged::Quiet("synced");
    }
    if !pushed_is_head(repo, pushed) {
        unverifiable(
            name,
            &head(tree),
            "the pushed commit is not the checkout's HEAD, and greencrag reads the working tree's map",
        );
        return Judged::Quiet("unverifiable");
    }
    let owners = match crate::features_block::owners(repo, &changed, DEADLINE) {
        Ok(owners) => owners,
        Err(why) => {
            unverifiable(name, &head(tree), &why.cause());
            return Judged::Quiet("unverifiable");
        }
    };
    if owners.is_empty() {
        return Judged::Quiet("no-owned-code");
    }
    Judged::Unsynced {
        reason: reason(&owners),
        excerpt: format!(
            "{} features={} paths={}",
            head(tree),
            named(&owners),
            changed.len()
        ),
    }
}

/// The changed paths of the branch: its merge-base with the remote's default
/// branch to the pushed commit, a rename read as a deletion and an addition.
fn changed_paths(repo: &Path, pushed: &str) -> Result<Vec<String>, String> {
    let Some(base) = review::default_base(repo, "origin") else {
        return Err("no default branch of `origin` is known".to_string());
    };
    let Some(merge_base) = git::stdout_in(repo, &["merge-base", &base, pushed]) else {
        return Err(format!("`git merge-base {base}` failed"));
    };
    let range = format!("{}..{pushed}", merge_base.trim());
    let out = match git::bytes_in(
        repo,
        &["diff", "--no-renames", "--name-only", "-z", &range],
        None,
    ) {
        Ok(Some(out)) => out,
        Ok(None) => return Err("`git diff --name-only` failed".to_string()),
        Err(e) => return Err(format!("`git diff --name-only` could not be run: {e}")),
    };
    Ok(out
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| String::from_utf8_lossy(p).into_owned())
        .collect())
}

fn pushed_is_head(repo: &Path, pushed: &str) -> bool {
    let commit = |rev: &str| {
        git::stdout_in(
            repo,
            &[
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("{rev}^{{commit}}"),
            ],
        )
    };
    match (commit("HEAD"), commit(pushed)) {
        (Some(head), Some(pushed)) => head.trim() == pushed.trim(),
        _ => false,
    }
}

fn short(id: &str) -> &str {
    id.get(..12).unwrap_or(id)
}

/// The owners for an excerpt: sorted ids, at most [`MAX_NAMED`], then `+N`.
fn named(owners: &[String]) -> String {
    let shown = owners
        .iter()
        .take(MAX_NAMED)
        .cloned()
        .collect::<Vec<_>>()
        .join(",");
    match owners.len().saturating_sub(MAX_NAMED) {
        0 => shown,
        more => format!("{shown},+{more}"),
    }
}

/// What the author reads at `advise`.
fn reason(owners: &[String]) -> String {
    let shown = owners
        .iter()
        .take(3)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    let more = match owners.len().saturating_sub(3) {
        0 => String::new(),
        n => format!(" (+{n} more)"),
    };
    let noun = if owners.len() == 1 {
        "feature"
    } else {
        "features"
    };
    let verb = if owners.len() == 1 { "owns" } else { "own" };
    format!("This push changes code the {noun} {shown}{more} {verb}, but no file under features/.")
}

fn record(name: &str, outcome: &str, excerpt: &str) {
    journal::record(&journal::Entry {
        rule: RULE_ID,
        stance: "-",
        outcome,
        session: "-",
        repo: name,
        mode: "-",
        excerpt,
    });
}

fn unverifiable(name: &str, head: &str, cause: &str) {
    record(name, "unverifiable", &format!("{head} cause={cause}"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use greenbelay_guard::shell::lex;

    fn fires(command: &str) -> bool {
        examine(&lex(command)).is_some()
    }

    #[test]
    fn a_push_and_a_land_are_examined() {
        assert!(fires("git push -u origin feat/x"));
        assert!(fires("cd ../wt && git push origin HEAD:feat/x"));
        assert!(fires("git -C ../wt push origin feat/x"));
        assert!(fires("amont land --json"));
    }

    #[test]
    fn a_dry_run_the_default_branch_and_other_commands_are_not() {
        assert!(!fires("git push --dry-run origin feat/x"));
        assert!(!fires("git push -n origin feat/x"));
        assert!(!fires("git pull"));
        assert!(!fires("echo git push"));
        assert!(!fires("git push origin main"));
        assert!(!fires("git push origin HEAD:refs/heads/master"));
    }

    #[test]
    fn the_rule_observes_and_never_denies() {
        assert_eq!(RULE.default_stance, Stance::Observe);
        assert_eq!(RULE.max_stance, Stance::Advise);
        assert_eq!(
            greenbelay_guard::stance::ladder(&RULE, Some(Stance::Deny)),
            Stance::Advise,
            "deny configured for the rule resolves to advise"
        );
    }

    #[test]
    fn owners_are_named_up_to_eight_then_counted() {
        let ids = |n: usize| (0..n).map(|i| format!("f{i:02}")).collect::<Vec<_>>();
        assert_eq!(named(&ids(2)), "f00,f01");
        assert_eq!(named(&ids(8)), "f00,f01,f02,f03,f04,f05,f06,f07");
        assert_eq!(named(&ids(10)), "f00,f01,f02,f03,f04,f05,f06,f07,+2");
    }

    #[test]
    fn the_advice_names_at_most_three_features() {
        let ids = |n: usize| (0..n).map(|i| format!("f{i}")).collect::<Vec<_>>();
        assert_eq!(
            reason(&ids(1)),
            "This push changes code the feature f0 owns, but no file under features/."
        );
        assert_eq!(
            reason(&ids(5)),
            "This push changes code the features f0, f1, f2 (+2 more) own, but no file under features/."
        );
    }
}
