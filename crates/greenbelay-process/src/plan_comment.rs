//! `plan-panel --write-comment`: the machine comment on a plan's last line,
//! written by the verb instead of typed.
//!
//! `repos=` and `adds=` are the agent's judgement and come from the caller
//! (or the comment already there); `reviewers=` and `body-sha=` are
//! computed, exactly as `plan-panel` computes them, so the plan-review-panel
//! hook reads the written plan as it stands. The comment is built in
//! memory, the seats and the sha are computed on that text, and the plan's
//! `plan-id:` and the comment land in one atomic write
//! ([`crate::plan_id::ensure_with`]): a failure writes nothing.

use crate::plan_id::{self, Assigned};
use crate::plan_review::{meta, roles, seating};
use crate::plan_text::{is_machine_comment, shas};
use std::path::Path;

/// What the agent decided. `None` keeps the comment's own value.
#[derive(Debug, Default)]
pub struct Request {
    pub repos: Option<Vec<String>>,
    pub adds: Option<Vec<String>>,
}

/// Why nothing was written.
#[derive(Debug, PartialEq)]
pub enum CommentError {
    /// What the caller asked is wrong: exit 2.
    Usage(String),
    /// The plan or its panel could not be read or written: exit 1.
    Failed(String),
}

/// The written comment line and what was done to the file.
#[derive(Debug, PartialEq)]
pub struct Written {
    /// The comment, without its line ending.
    pub line: String,
    /// False when the file already held exactly this.
    pub changed: bool,
    /// The `plan-id:` note, when the file got one.
    pub id_note: Option<String>,
}

/// The raw `key=` tokens of a comment line, unexpanded and unvalidated.
fn raw(line: &str, key: &str) -> Option<Vec<String>> {
    line.trim()
        .trim_start_matches("<!-- panel:")
        .trim_end_matches("-->")
        .split_whitespace()
        .find_map(|t| t.strip_prefix(key))
        .map(|v| {
            v.split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect()
        })
}

/// The 1-based line of a machine comment outside fenced code, other than
/// the last non-blank line.
fn stray_comment(lines: &[&str], last: Option<usize>) -> Option<usize> {
    let mut fence: Option<&str> = None;
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim_start();
        let mark = if t.starts_with("```") {
            Some("```")
        } else if t.starts_with("~~~") {
            Some("~~~")
        } else {
            None
        };
        if let Some(m) = mark {
            fence = match fence {
                None => Some(m),
                Some(open) if open == m => None,
                other => other,
            };
            continue;
        }
        if fence.is_none() && Some(i) != last && is_machine_comment(l) {
            return Some(i + 1);
        }
    }
    None
}

fn comment_line(repos: &[String], adds: &[String], tail: Option<(&str, &str)>) -> String {
    let mut line = format!(
        "<!-- panel: repos={} adds={}",
        repos.join(","),
        adds.join(",")
    );
    if let Some((reviewers, sha)) = tail {
        line.push_str(&format!(" reviewers={reviewers} body-sha={sha}"));
    }
    line.push_str(" -->");
    line
}

/// `text` with `line` as its last line: the existing comment replaced in
/// place (its line ending kept, the bytes after it too), else appended
/// after one blank line. One terminating newline in either case.
fn with_comment(text: &str, last: Option<usize>, line: &str) -> String {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut out = String::with_capacity(text.len() + line.len() + 2);
    match last {
        Some(i) => {
            for (j, l) in lines.iter().enumerate() {
                if j == i {
                    out.push_str(line);
                    out.push_str(if l.ends_with("\r\n") { "\r\n" } else { "\n" });
                } else {
                    out.push_str(l);
                }
            }
        }
        None => {
            let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
            out.push_str(text.trim_end());
            out.push_str(eol);
            out.push_str(eol);
            out.push_str(line);
            out.push_str(eol);
        }
    }
    out
}

/// Writes the machine comment on `plan_file`'s last line.
pub fn write(plan_file: &Path, req: &Request) -> Result<Written, CommentError> {
    let text = std::fs::read_to_string(plan_file)
        .map_err(|e| CommentError::Failed(format!("cannot read {}: {e}", plan_file.display())))?;
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let last = lines
        .iter()
        .rposition(|l| !l.trim().is_empty())
        .filter(|&i| is_machine_comment(lines[i]));
    if let Some(n) = stray_comment(&lines, last) {
        return Err(CommentError::Failed(format!(
            "{}:{n}: a machine comment that is not the plan's last line; move or delete it, then rerun",
            plan_file.display()
        )));
    }
    let existing = last.map(|i| lines[i]);
    let repos = match (&req.repos, existing.and_then(|l| raw(l, "repos="))) {
        (Some(r), _) => r.clone(),
        (None, Some(r)) => r,
        (None, None) => return Err(CommentError::Usage(
            "the plan has no machine comment to refresh; name its repositories with --repos <a,b>"
                .into(),
        )),
    };
    let adds = match (&req.adds, existing.and_then(|l| raw(l, "adds="))) {
        (Some(a), _) => a.clone(),
        (None, Some(a)) => a,
        (None, None) => Vec::new(),
    };
    // The comment parser's own checks, in its own words.
    let draft = with_comment(&text, last, &comment_line(&repos, &adds, None));
    // A bad value is the caller's (exit 2) when a flag gave it, the plan's
    // (exit 1) when it came from the comment already there.
    let m = meta(&draft).map_err(|why| {
        let from_flag = if why.contains("`adds=`") {
            req.adds.is_some()
        } else {
            req.repos.is_some()
        };
        if from_flag {
            CommentError::Usage(why)
        } else {
            CommentError::Failed(format!(
                "{}: {why}; fix the comment or pass --repos/--adds",
                plan_file.display()
            ))
        }
    })?;
    let seated = seating(&m, &draft).map_err(|why| {
        CommentError::Failed(format!(
            "{why}; fix --repos (or the repository's name or location) and rerun the same command"
        ))
    })?;
    let sha = shas(&draft)
        .map_err(|e| CommentError::Failed(e.to_string()))?
        .sha;
    let reviewers = roles(&seated.classes)
        .into_iter()
        .collect::<Vec<_>>()
        .join(",");
    let line = comment_line(
        &repos,
        &adds,
        Some((&reviewers, sha.get(..12).unwrap_or(&sha))),
    );
    let new_text = with_comment(&text, last, &line);
    let assigned = plan_id::ensure_with(plan_file, &text, &new_text).map_err(|e| {
        CommentError::Failed(format!("{e}; nothing was written, rerun the same command"))
    })?;
    Ok(Written {
        line,
        changed: new_text != text || !matches!(assigned, Assigned::Kept(_)),
        id_note: assigned.note(),
    })
}
