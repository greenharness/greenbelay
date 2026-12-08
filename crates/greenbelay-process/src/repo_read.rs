//! Reads of a checkout's git state shared by the preview gate and the
//! programme pass: the repository names a person knows it by, the first plan
//! a branch adds, and `git` itself. Neither of those modules imports the other
//! for these.

use std::path::{Path, PathBuf};

pub(crate) fn git(dir: &Path, args: &[&str]) -> Option<String> {
    greenbelay_guard::git::stdout_in(dir, args).filter(|s| !s.is_empty())
}

/// The names a person knows a checkout by, most specific first: its
/// directory, the main worktree's directory (a task worktree is
/// `app-wt-x`; the person calls it `app`), and the origin repository's name.
pub(crate) fn checkout_names(repo: &Path) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |s: &str| {
        let s = s.trim();
        if !s.is_empty() && !out.iter().any(|o| o == s) {
            out.push(s.to_string());
        }
    };
    if let Some(n) = repo.file_name() {
        push(&n.to_string_lossy());
    }
    if let Some(common) = git(
        repo,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    ) {
        let common = PathBuf::from(common);
        if common.file_name().is_some_and(|n| n == ".git") {
            if let Some(n) = common.parent().and_then(Path::file_name) {
                push(&n.to_string_lossy());
            }
        }
    }
    if let Some(url) = git(repo, &["remote", "get-url", "origin"]) {
        let last = url
            .trim_end_matches('/')
            .rsplit(['/', ':'])
            .next()
            .unwrap_or("");
        push(last.trim_end_matches(".git"));
    }
    out
}

/// The first plan the branch adds: `(commit, path)` of the earliest
/// `docs/plans/<name>` added in `from..commit`.
pub(crate) fn first_plan(repo: &Path, from: &str, commit: &str) -> Option<(String, String)> {
    let log = git(
        repo,
        &[
            "log",
            "--reverse",
            "--diff-filter=A",
            "--format=%H",
            "--name-only",
            &format!("{from}..{commit}"),
            "--",
            "docs/plans/",
        ],
    )?;
    let mut at: Option<&str> = None;
    for line in log.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(name) = line.strip_prefix("docs/plans/") {
            if let Some(c) = at.filter(|_| crate::plan_phases::is_plan_name(name)) {
                return Some((c.to_string(), line.to_string()));
            }
        } else if line.len() >= 40 && line.bytes().all(|b| b.is_ascii_hexdigit()) {
            at = Some(line);
        }
    }
    None
}
