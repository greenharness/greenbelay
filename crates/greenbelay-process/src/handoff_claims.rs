//! The `handoff-claims` judgement of a `Stop`: a turn that ends with the
//! handoff marker (`safe to /clear`) hands the next session a `## Handoff`
//! and a `next:` prompt. Each path they name in backticks must exist and each
//! commit must resolve, or the next session goes after something that is not
//! there. `docs/plans/2026-12-12-handoff-claims-resolve.md` is the
//! specification.
//!
//! Reading the claims out of text is pure ([`claims`], [`handoff_section`],
//! [`marker_prompt`]); [`check`] stats the paths and asks git about the
//! commits, within the Stop's deadline; [`on_stop`] is the shell around them.
//! Every failure to establish a fact leaves the claim unchecked, never
//! failed.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Instant;

use greenbelay_guard::decision::{self, Decision};
use greenbelay_guard::git::{bytes_bounded_without, BoundedFailure};
use greenbelay_guard::journal;
use greenbelay_guard::payload::Stop;
use greenbelay_guard::rules::handoff_claims::RULE;
use greenbelay_guard::rules::Stance;
use serde_json::Value;

use crate::clear_boundary::{self, MARKER};

/// The most claims one Stop checks, in reading order across its sources.
pub(crate) const MAX_CLAIMS: usize = 40;

/// The most failed claims a note lists; the rest are counted.
pub(crate) const MAX_LISTED: usize = 5;

/// The largest handoff file read; a larger one is read up to this size.
pub(crate) const MAX_FILE_BYTES: u64 = 256 * 1024;

/// The git variables that would point `rev-parse` at another repository
/// than `-C <top>`: removed from every git this rule runs.
const GIT_REPOSITORY_VARIABLES: [&str; 6] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
];

/// Words that say a path on their line is not there yet, or not any more.
const ABSENCE_WORDS: [&str; 10] = [
    "create", "write", "add", "new", "will", "removed", "deleted", "gone", "missing", "no",
];

/// Words that, right before a hex span, say it is another kind of id than a
/// commit: a `greenbelay tree-sha` tree, a preview, a digest, a run.
const OTHER_IDS: [&str; 11] = [
    "tree", "preview", "digest", "body", "blob", "id", "sha256", "run", "session", "plan-id", "key",
];

/// What a claim names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Commit,
    Path,
    /// `<name>#<digits>`: recognised, never checked (it needs the forge).
    Pr,
}

/// Where a text comes from, which decides what counts as a claim in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Origin {
    /// A `## Handoff` section of a file: backticked spans.
    Handoff,
    /// The `next:` prompt of the marker line: its words, absolute and `~/`
    /// paths and commits only, since the prompt's repository is not known.
    Prompt,
}

/// One claim, with the paragraph it was read from: a markdown line wraps,
/// so the repository a claim is in may be named a line above it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Claim {
    pub(crate) text: String,
    pub(crate) kind: Kind,
    pub(crate) line: String,
}

/// Whether a line starts a new paragraph: a list item or a heading.
fn opens_paragraph(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("- ")
        || trimmed.starts_with("* ")
        || trimmed.starts_with('#')
        || trimmed.split_once(". ").is_some_and(|(number, _)| {
            !number.is_empty() && number.chars().all(|c| c.is_ascii_digit())
        })
}

/// The paragraph each line belongs to, joined with spaces: blank lines,
/// fences, list items and headings start a new one.
fn paragraphs<'a>(lines: &[&'a str]) -> Vec<String> {
    let mut of_line = vec![0usize; lines.len()];
    let mut texts: Vec<Vec<&'a str>> = Vec::new();
    let mut open = false;
    for (at, line) in lines.iter().enumerate() {
        if line.trim().is_empty() || is_fence(line) {
            open = false;
            texts.push(vec![line]);
            of_line[at] = texts.len() - 1;
            continue;
        }
        if !open || opens_paragraph(line) {
            texts.push(Vec::new());
            open = true;
        }
        let last = texts.len() - 1;
        texts[last].push(line.trim());
        of_line[at] = last;
    }
    let joined: Vec<String> = texts.iter().map(|lines| lines.join(" ")).collect();
    of_line.into_iter().map(|at| joined[at].clone()).collect()
}

/// A line that speaks of previews: its hex spans are preview ids unless the
/// word before one says it is a commit.
fn speaks_of_previews(line: &str) -> bool {
    line.split_whitespace().any(|word| {
        let word = word
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        word == "preview" || word == "previews"
    })
}

/// Words that, right before a hex span, say it is a commit.
const COMMIT_WORDS: [&str; 5] = ["commit", "tip", "sha", "head", "at"];

/// Whether a line opens or closes a fenced code block.
fn is_fence(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("```") || trimmed.starts_with("~~~")
}

/// The body of the first `## Handoff` section outside fenced code blocks:
/// the lines after the heading, up to the next `#` or `##` heading.
pub(crate) fn handoff_section(markdown: &str) -> Option<String> {
    let mut fenced = false;
    let mut body: Option<Vec<&str>> = None;
    for line in markdown.lines() {
        if is_fence(line) {
            fenced = !fenced;
        }
        if !fenced && !is_fence(line) {
            let heading = line.trim_end();
            if body.is_some() && (heading.starts_with("# ") || heading.starts_with("## ")) {
                break;
            }
            if body.is_none() && heading == "## Handoff" {
                body = Some(Vec::new());
                continue;
            }
        }
        if let Some(lines) = body.as_mut() {
            lines.push(line);
        }
    }
    body.map(|lines| lines.join("\n"))
}

/// The prompt of the message's marker line, ``safe to /clear; next: `<prompt>` ``,
/// without its backticks.
pub(crate) fn marker_prompt(message: &str) -> Option<&str> {
    message.lines().rev().find_map(|line| {
        let rest = line.trim().strip_prefix(MARKER)?;
        let rest = rest.trim_start().strip_prefix(';')?.trim_start();
        let rest = rest.strip_prefix("next:")?.trim();
        let inner = rest.strip_prefix('`')?.strip_suffix('`')?;
        (!inner.is_empty()).then_some(inner)
    })
}

/// The claims of `text`, in reading order.
pub(crate) fn claims(text: &str, origin: Origin) -> Vec<Claim> {
    let mut found = Vec::new();
    let mut fenced = false;
    // A prompt is one line of `;`-separated clauses: each is read as a line,
    // so a word in one clause says nothing about a path in another.
    let lines: Vec<&str> = match origin {
        Origin::Handoff => text.lines().collect(),
        Origin::Prompt => text.lines().flat_map(|line| line.split(';')).collect(),
    };
    let contexts = match origin {
        Origin::Handoff => paragraphs(&lines),
        Origin::Prompt => lines.iter().map(|line| line.to_string()).collect(),
    };
    for (line, context) in lines.iter().copied().zip(contexts) {
        if is_fence(line) {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let absent = says_absent(line);
        let spans: Vec<(String, &str)> = match origin {
            Origin::Handoff => backticked(line),
            Origin::Prompt => {
                let words: Vec<&str> = line
                    .split_whitespace()
                    .map(|word| word.trim_matches(|c: char| ",;()".contains(c)))
                    .map(|word| word.strip_suffix('.').unwrap_or(word))
                    .collect();
                words
                    .iter()
                    .enumerate()
                    .map(|(at, word)| {
                        let before = at
                            .checked_sub(1)
                            .map_or_else(String::new, |prior| last_word(words[prior]));
                        (before, *word)
                    })
                    .collect()
            }
        };
        for (before, span) in spans {
            if let Some(kind) = classify(span, origin) {
                if kind == Kind::Path && absent {
                    continue;
                }
                if kind == Kind::Commit
                    && (OTHER_IDS.contains(&before.as_str())
                        || (speaks_of_previews(line) && !COMMIT_WORDS.contains(&before.as_str())))
                {
                    continue;
                }
                found.push(Claim {
                    text: strip_line_suffix(span).to_string(),
                    kind,
                    line: context.clone(),
                });
            }
        }
    }
    found
}

/// The spans between single backticks on a line, each with the word right
/// before it; an unmatched last backtick opens nothing.
fn backticked(line: &str) -> Vec<(String, &str)> {
    let parts: Vec<&str> = line.split('`').collect();
    let closed = parts.len() - 1 - (parts.len() - 1) % 2;
    parts
        .iter()
        .enumerate()
        .filter(|(at, span)| at % 2 == 1 && *at < closed && !span.is_empty())
        .map(|(at, span)| (last_word(parts[at - 1]), *span))
        .collect()
}

/// The last whitespace-delimited word of `text`, lowercased, its punctuation
/// trimmed but for `-`.
fn last_word(text: &str) -> String {
    text.split_whitespace()
        .next_back()
        .unwrap_or("")
        .trim_matches(|c: char| !(c.is_alphanumeric() || c == '-'))
        .to_lowercase()
}

/// Whether a line says what it names is not there yet or any more: one of
/// [`ABSENCE_WORDS`], or `not yet`, as whitespace-delimited words with their
/// punctuation trimmed, so `/missing/wt` is not the word `missing`.
fn says_absent(line: &str) -> bool {
    let words: Vec<String> = line
        .split_whitespace()
        .map(|word| {
            word.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
        })
        .collect();
    words
        .iter()
        .any(|word| ABSENCE_WORDS.contains(&word.as_str()))
        || words
            .windows(2)
            .any(|pair| pair[0] == "not" && pair[1] == "yet")
}

/// A trailing `:<line>` or `:<line>:<column>` dropped.
fn strip_line_suffix(span: &str) -> &str {
    let mut rest = span;
    for _ in 0..2 {
        match rest.rsplit_once(':') {
            Some((head, tail))
                if !head.is_empty()
                    && !tail.is_empty()
                    && tail.chars().all(|c| c.is_ascii_digit()) =>
            {
                rest = head;
            }
            _ => break,
        }
    }
    rest
}

/// What a span claims, or `None` for prose.
fn classify(span: &str, origin: Origin) -> Option<Kind> {
    if span.is_empty() || span.chars().any(char::is_whitespace) {
        return None;
    }
    if is_pr(span) {
        return (origin == Origin::Handoff).then_some(Kind::Pr);
    }
    let span = strip_line_suffix(span);
    if is_commit(span) {
        return Some(Kind::Commit);
    }
    if span.starts_with('-')
        || span.contains("://")
        || span
            .chars()
            .any(|c| "<>{}*?$|;=@…:'\"()[]\\`!&%".contains(c))
    {
        return None;
    }
    if is_absolute_path(span) {
        return Some(Kind::Path);
    }
    (origin == Origin::Handoff && is_relative_path(span)).then_some(Kind::Path)
}

fn is_pr(span: &str) -> bool {
    span.split_once('#').is_some_and(|(name, number)| {
        !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
            && !number.is_empty()
            && number.chars().all(|c| c.is_ascii_digit())
    })
}

/// 7 to 40 lowercase hex characters with a digit and a letter, and not a
/// number written with an exponent (`1e10000`).
fn is_commit(span: &str) -> bool {
    let hex = (7..=40).contains(&span.len())
        && span
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c));
    let digit = span.chars().any(|c| c.is_ascii_digit());
    let letter = span.chars().any(|c| c.is_ascii_alphabetic());
    let exponent = span.split_once('e').is_some_and(|(mantissa, power)| {
        !mantissa.is_empty()
            && !power.is_empty()
            && mantissa.chars().all(|c| c.is_ascii_digit())
            && power.chars().all(|c| c.is_ascii_digit())
    });
    hex && digit && letter && !exponent
}

/// `/a/b…` or `~/…`: an absolute path of at least two segments, so a slash
/// command (`/clear`) is not one.
fn is_absolute_path(span: &str) -> bool {
    if let Some(rest) = span.strip_prefix("~/") {
        return !rest.is_empty();
    }
    span.strip_prefix('/')
        .is_some_and(|rest| rest.trim_end_matches('/').contains('/'))
}

/// A relative path with a `/`, whose last segment has a letter-led extension
/// or which ends with `/`, and whose first segment is not a host name.
fn is_relative_path(span: &str) -> bool {
    if span.starts_with('/') || span.starts_with('~') || !span.contains('/') {
        return false;
    }
    let first = span.split('/').next().unwrap_or("");
    if looks_like_host(first) {
        return false;
    }
    if span.ends_with('/') {
        // `app/` alone is a notion (every repository's `app/`), not a claim.
        let dir = span.trim_end_matches('/');
        return dir.contains('/') && dir.chars().any(|c| c != '.');
    }
    let last = span.rsplit('/').next().unwrap_or("");
    last.rsplit_once('.')
        .is_some_and(|(_, extension)| extension.starts_with(|c: char| c.is_ascii_alphabetic()))
}

/// `example.com`: a dotted name that does not start with a dot and ends in
/// a letter-only label.
fn looks_like_host(segment: &str) -> bool {
    !segment.starts_with('.')
        && segment.contains('.')
        && segment
            .rsplit('.')
            .next()
            .is_some_and(|label| label.len() >= 2 && label.chars().all(|c| c.is_ascii_alphabetic()))
        && segment
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
}

/// A text to check, and where its relative paths resolve.
#[derive(Debug, Clone)]
pub(crate) struct Source {
    /// How the note names it: the file relative to its repository top, or
    /// `the next: prompt`.
    pub(crate) label: String,
    /// The repository top its relative paths resolve against.
    pub(crate) top: Option<PathBuf>,
    pub(crate) text: String,
    pub(crate) origin: Origin,
}

/// Why a claim failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Failure {
    NoSuchPath,
    /// No candidate repository resolves it; the first candidate's name.
    NoSuchCommit(String),
}

/// One failed claim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Failed {
    pub(crate) claim: String,
    pub(crate) failure: Failure,
    pub(crate) source: String,
}

/// What [`check`] found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Report {
    pub(crate) failed: Vec<Failed>,
    pub(crate) checked: usize,
    pub(crate) unchecked: usize,
    /// Every claim read, PR claims and those past [`MAX_CLAIMS`] included.
    pub(crate) total: usize,
}

/// The facts [`check`] asks about, so a test can stand in for the
/// filesystem and git.
pub(crate) trait World {
    /// Whether `path` exists (a dangling symlink counts); `None` when it
    /// cannot be told.
    fn exists(&self, path: &Path) -> Option<bool>;
    /// Whether `sha` names a commit in the repository at `top`; `None` when
    /// git could not answer before the deadline.
    fn resolves(&self, top: &Path, sha: &str) -> Option<bool>;
    /// Whether `dir` is a git checkout (has a `.git`).
    fn is_checkout(&self, dir: &Path) -> bool;
    /// Whether the deadline has passed.
    fn expired(&self) -> bool;
}

/// The live world: the filesystem and git, under one deadline.
pub(crate) struct Live {
    pub(crate) deadline: Instant,
}

/// git under `deadline`, with [`GIT_REPOSITORY_VARIABLES`] removed.
fn git(dir: &Path, args: &[&str], deadline: Instant) -> Result<Vec<u8>, BoundedFailure> {
    bytes_bounded_without(dir, args, &GIT_REPOSITORY_VARIABLES, deadline)
}

impl World for Live {
    fn exists(&self, path: &Path) -> Option<bool> {
        match std::fs::symlink_metadata(path) {
            Ok(_) => Some(true),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Some(false),
            Err(_) => None,
        }
    }

    fn resolves(&self, top: &Path, sha: &str) -> Option<bool> {
        let object = format!("{sha}^{{commit}}");
        let args = [
            "rev-parse",
            "--verify",
            "--quiet",
            "--end-of-options",
            object.as_str(),
        ];
        // `rev-parse --verify --quiet` exits 1 for a name that is no
        // commit; any other failure says nothing about the commit.
        match git(top, &args, self.deadline) {
            Ok(_) => Some(true),
            Err(BoundedFailure::Exited { code: Some(1), .. }) => Some(false),
            Err(_) => None,
        }
    }

    fn is_checkout(&self, dir: &Path) -> bool {
        dir.join(".git").exists()
    }

    fn expired(&self) -> bool {
        Instant::now() >= self.deadline
    }
}

/// The checkouts beside the source's repository a paragraph names.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Siblings {
    Found(Vec<PathBuf>),
    /// A `<name>#<n>` names a repository with no checkout beside: the
    /// paragraph's commits may be there, so they cannot be checked.
    Unseen,
}

/// The checkouts beside `top` a paragraph names: `<name>#<n>`, or a word
/// that is the name of a checkout there or starts with one and a `-`.
fn siblings(line: &str, top: Option<&Path>, world: &impl World) -> Siblings {
    let Some(parent) = top.and_then(Path::parent) else {
        return Siblings::Found(Vec::new());
    };
    let mut found = Vec::new();
    let mut unseen = false;
    for word in line.split(|c: char| !(c.is_ascii_alphanumeric() || "-_.#".contains(c))) {
        let (name, pr) = match word.split_once('#') {
            Some((name, number))
                if !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()) =>
            {
                (name, true)
            }
            _ => (word, false),
        };
        if name.is_empty() || name.starts_with('.') || name.contains('#') {
            continue;
        }
        // `homelab-wt-f135`, a worktree since removed, names `homelab`: the
        // longest hyphen prefix that is a checkout beside.
        let checkout = std::iter::successors(Some(name), |rest| {
            rest.rsplit_once('-').map(|(head, _)| head)
        })
        .filter(|candidate| !candidate.is_empty())
        .map(|candidate| parent.join(candidate))
        .find(|dir| Some(dir.as_path()) == top || world.is_checkout(dir));
        match checkout {
            Some(dir) if Some(dir.as_path()) == top => {}
            Some(dir) => {
                if !found.contains(&dir) {
                    found.push(dir);
                }
            }
            None if pr => unseen = true,
            None => {}
        }
    }
    if unseen {
        Siblings::Unseen
    } else {
        Siblings::Found(found)
    }
}

/// What one claim came to.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Verdict {
    Passed,
    Failed(Failure),
    /// Nothing could establish it: never reported as failed.
    Unchecked,
}

impl Verdict {
    /// The verdict of a path whose existence is `known`.
    fn of_path(known: Option<bool>) -> Self {
        match known {
            Some(true) => Verdict::Passed,
            Some(false) => Verdict::Failed(Failure::NoSuchPath),
            None => Verdict::Unchecked,
        }
    }
}

/// The verdict of one claim: it passes when any candidate repository has it,
/// fails only when every candidate answers that it does not.
fn judge(
    claim: &Claim,
    source: &Source,
    cwd_top: Option<&Path>,
    home: Option<&Path>,
    world: &impl World,
) -> Verdict {
    let mut candidates: Vec<PathBuf> = Vec::new();
    for top in [source.top.as_deref(), cwd_top].into_iter().flatten() {
        if !candidates.iter().any(|seen| seen == top) {
            candidates.push(top.to_path_buf());
        }
    }
    let siblings = siblings(&claim.line, source.top.as_deref().or(cwd_top), world);
    match claim.kind {
        Kind::Pr => Verdict::Unchecked,
        Kind::Path => {
            let text = claim.text.as_str();
            if let Some(rest) = text.strip_prefix("~/") {
                return match home {
                    Some(home) => Verdict::of_path(world.exists(&home.join(rest))),
                    None => Verdict::Unchecked,
                };
            }
            if text.starts_with('/') {
                return Verdict::of_path(world.exists(Path::new(text)));
            }
            if let Siblings::Found(found) = siblings {
                candidates.extend(found);
            }
            // `greentopo/relais.toml` names a file of the checkout beside
            // whose name is its first segment.
            if let Some(parent) = source.top.as_deref().or(cwd_top).and_then(Path::parent) {
                let first = text.split('/').next().unwrap_or("");
                if !first.starts_with('.') && world.is_checkout(&parent.join(first)) {
                    candidates.push(parent.to_path_buf());
                }
            }
            if candidates.is_empty() {
                return Verdict::Unchecked;
            }
            let answers: Vec<Option<bool>> = candidates
                .iter()
                .map(|top| world.exists(&top.join(text)))
                .collect();
            across(&answers, Failure::NoSuchPath)
        }
        Kind::Commit => {
            let found = match siblings {
                Siblings::Found(found) => found,
                Siblings::Unseen => return Verdict::Unchecked,
            };
            let Some(first) = candidates.first().or(found.first()).cloned() else {
                return Verdict::Unchecked;
            };
            candidates.extend(found);
            let answers: Vec<Option<bool>> = candidates
                .iter()
                .map(|top| world.resolves(top, &claim.text))
                .collect();
            let name = first.file_name().map_or_else(
                || first.display().to_string(),
                |name| name.to_string_lossy().into_owned(),
            );
            across(&answers, Failure::NoSuchCommit(name))
        }
    }
}

/// The verdict over every candidate's answer: any yes passes; `failure`
/// only when every candidate says no; otherwise unchecked.
fn across(answers: &[Option<bool>], failure: Failure) -> Verdict {
    if answers.contains(&Some(true)) {
        Verdict::Passed
    } else if answers.iter().all(|answer| *answer == Some(false)) {
        Verdict::Failed(failure)
    } else {
        Verdict::Unchecked
    }
}

/// Check the claims of `sources`, the first [`MAX_CLAIMS`] in reading order.
pub(crate) fn check(
    sources: &[Source],
    cwd_top: Option<&Path>,
    home: Option<&Path>,
    world: &impl World,
) -> Report {
    let mut report = Report::default();
    let mut taken = 0;
    for source in sources {
        for claim in claims(&source.text, source.origin) {
            report.total += 1;
            if claim.kind == Kind::Pr {
                continue;
            }
            if taken >= MAX_CLAIMS || world.expired() {
                report.unchecked += 1;
                continue;
            }
            taken += 1;
            match judge(&claim, source, cwd_top, home, world) {
                Verdict::Unchecked => report.unchecked += 1,
                Verdict::Passed => report.checked += 1,
                Verdict::Failed(failure) => {
                    report.checked += 1;
                    report.failed.push(Failed {
                        claim: claim.text.clone(),
                        failure,
                        source: source.label.clone(),
                    });
                }
            }
        }
    }
    report
}

/// How the note names the `next:` prompt as a source.
const PROMPT_LABEL: &str = "the next: prompt";

/// The note's text at `stance`: the same body at advise and deny; the last
/// lines say what to do, which differs (a note leaves the clear to happen, a
/// Continue asks the agent to fix and end the turn again).
pub(crate) fn note(report: &Report, stance: Stance) -> String {
    let mut text = String::from("the handoff names what is not there:\n");
    for failed in report.failed.iter().take(MAX_LISTED) {
        let reason = match &failed.failure {
            Failure::NoSuchPath => "no such path:".to_string(),
            Failure::NoSuchCommit(repo) => format!("no such commit in {repo}:"),
        };
        let _ = writeln!(
            text,
            "  {reason}\n    {}\n    in {}",
            failed.claim, failed.source
        ); // writing to a String cannot fail
    }
    if report.failed.len() > MAX_LISTED {
        let _ = writeln!(
            text,
            "  and {} more not listed",
            report.failed.len() - MAX_LISTED
        ); // writing to a String cannot fail
    }
    // Why a claim went unchecked: the deadline, git, no repository or home
    // to look in, or the cap; the journal line keeps the counts. The reason
    // has its own line, so a three-digit count still fits 80 columns.
    let why = format!("no time, no answer from git, nowhere to look, or past {MAX_CLAIMS}");
    match report.unchecked {
        0 => {}
        1 => {
            let _ = writeln!(text, "1 claim not checked\n  ({why})."); // writing to a String cannot fail
        }
        n => {
            let _ = writeln!(text, "{n} claims not checked\n  ({why})."); // writing to a String cannot fail
        }
    }
    if stance == Stance::Advise {
        text.push_str("The clear is not blocked.\n");
    }
    let sources: BTreeSet<&str> = report.failed.iter().map(|f| f.source.as_str()).collect();
    for source in sources {
        // The action on one line and what follows on the next, so a long
        // path does not push the second half past the terminal's edge.
        if source == PROMPT_LABEL {
            text.push_str("Fix the next: prompt,\n");
        } else {
            let _ = writeln!(text, "Fix the ## Handoff in {source},"); // writing to a String cannot fail
        }
        text.push_str(match stance {
            Stance::Deny | Stance::Fix => "then end the turn again.\n",
            // `decide` is silent at observe: this arm is never shown.
            Stance::Advise | Stance::Observe => "then send the next: prompt again.\n",
        });
    }
    decision::phrase(RULE.id, text.trim_end(), "")
}

/// The files the turn's main chain wrote with Edit, Write or NotebookEdit,
/// in the order first written.
pub(crate) fn written_files(entries: &[Value]) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in entries {
        if clear_boundary::entry_type(entry) != "assistant" || clear_boundary::is_sidechain(entry) {
            continue;
        }
        for block in clear_boundary::blocks(entry) {
            if block["type"].as_str() != Some("tool_use") {
                continue;
            }
            let field = match block["name"].as_str().unwrap_or("") {
                "Edit" | "Write" => "/input/file_path",
                "NotebookEdit" => "/input/notebook_path",
                _ => continue,
            };
            if let Some(path) = block.pointer(field).and_then(Value::as_str) {
                let path = PathBuf::from(path);
                if path.is_absolute() && !files.contains(&path) {
                    files.push(path);
                }
            }
        }
    }
    files
}

/// The text of a regular file, at most [`MAX_FILE_BYTES`].
fn read_regular(path: &Path) -> Option<String> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(MAX_FILE_BYTES)
        .read_to_end(&mut bytes)
        .ok()?;
    // The cap may cut a character in two: the lossy decoding keeps the rest.
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

fn top_of(dir: &Path, deadline: Instant) -> Option<PathBuf> {
    let bytes = git(dir, &["rev-parse", "--show-toplevel"], deadline).ok()?;
    let top = String::from_utf8(bytes).ok()?;
    let top = top.trim();
    (!top.is_empty()).then(|| PathBuf::from(top))
}

/// The sources of a marker Stop: the `## Handoff` of each file the turn
/// wrote, then the marker line's prompt.
fn sources(stop: &Stop, entries: &[Value], deadline: Instant) -> Vec<Source> {
    let mut found = Vec::new();
    if let Some(window) = clear_boundary::turn_window(entries) {
        for file in written_files(window.entries) {
            let Some(section) = read_regular(&file).as_deref().and_then(handoff_section) else {
                continue;
            };
            let top = file.parent().and_then(|dir| top_of(dir, deadline));
            // git prints the top with symlinks resolved (`/private/var` for
            // `/var` on macOS) and, on Windows, in its own spelling, so both
            // are resolved before the top is taken off the file. The label
            // joins with `/` so it reads the same on every system.
            let resolved = std::fs::canonicalize(&file).unwrap_or_else(|_| file.clone());
            let label = top
                .as_deref()
                .map(|top| std::fs::canonicalize(top).unwrap_or_else(|_| top.to_path_buf()))
                .and_then(|top| {
                    resolved.strip_prefix(&top).ok().map(|inside| {
                        inside
                            .components()
                            .map(|part| part.as_os_str().to_string_lossy())
                            .collect::<Vec<_>>()
                            .join("/")
                    })
                })
                .unwrap_or_else(|| file.display().to_string());
            found.push(Source {
                label,
                top,
                text: section,
                origin: Origin::Handoff,
            });
        }
    }
    if let Some(prompt) = stop.last_message.as_deref().and_then(marker_prompt) {
        found.push(Source {
            label: PROMPT_LABEL.to_string(),
            top: None,
            text: prompt.to_string(),
            origin: Origin::Prompt,
        });
    }
    found
}

/// The journal line of a report; a continued turn's is tagged, so a recount
/// counts a handoff once.
pub(crate) fn journal_what(report: &Report, turn: Turn) -> String {
    let what = journal_counts(report);
    match turn {
        Turn::Continued => format!("continued {what}"),
        Turn::Fresh => what,
    }
}

fn journal_counts(report: &Report) -> String {
    if report.failed.is_empty() {
        format!(
            "handoff-claims ok {}/{}, {} unchecked",
            report.checked, report.total, report.unchecked
        )
    } else {
        let claims: Vec<String> = report
            .failed
            .iter()
            .map(|failed| match &failed.failure {
                Failure::NoSuchPath => format!("path {}", failed.claim),
                Failure::NoSuchCommit(repo) => format!("commit {repo}:{}", failed.claim),
            })
            .collect();
        format!(
            "handoff-claims failed {}/{}, {} unchecked: {}",
            report.failed.len(),
            report.checked,
            report.unchecked,
            claims.join(" ")
        )
    }
}

/// The answer to a marker Stop, given the claims' report: silence at
/// `observe` or when nothing failed, else a note (advise) or a Continue
/// (deny), with the journal outcome.
pub(crate) fn decide(report: &Report, stance: Stance) -> (Decision, &'static str) {
    if report.failed.is_empty() {
        return (Decision::Silent, "watched");
    }
    match stance {
        Stance::Observe => (Decision::Silent, "observed"),
        Stance::Advise => (Decision::UserNote(note(report, stance)), "advised"),
        Stance::Deny | Stance::Fix => (Decision::Continue(note(report, stance)), "denied"),
    }
}

/// Whether a hook already kept this turn going.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Turn {
    Fresh,
    /// The handoff a `clear-at-boundary` Continue asked for.
    Continued,
}

impl Turn {
    fn of(stop: &Stop) -> Self {
        if stop.stop_hook_active {
            Turn::Continued
        } else {
            Turn::Fresh
        }
    }
}

/// The stance a Stop is answered at: in a continued turn at most `advise`,
/// so this rule never sends a second Continue.
pub(crate) fn capped(stance: Stance, turn: Turn) -> Stance {
    match turn {
        Turn::Continued => stance.min(Stance::Advise),
        Turn::Fresh => stance,
    }
}

/// A turn ending: when its last message carries the marker, check the
/// handoff's claims. Silent on a Stop without the marker or a handoff with
/// no claims; the stance is read only once a claim is
/// found.
pub fn on_stop(stop: &Stop, deadline: Instant, stance: impl FnOnce() -> Stance) -> Decision {
    if !stop
        .last_message
        .as_deref()
        .is_some_and(|m| m.contains(MARKER))
    {
        return Decision::Silent;
    }
    let Some(transcript) = stop.transcript.as_deref() else {
        return Decision::Silent;
    };
    let Ok(tail) = clear_boundary::read_tail_until(
        transcript,
        clear_boundary::TAIL_FIRST_CHUNK,
        clear_boundary::TAIL_CAP,
        |entries| clear_boundary::turn_window(entries).is_some(),
    ) else {
        return Decision::Silent;
    };
    let sources = sources(stop, &tail.entries, deadline);
    let cwd_top = stop.cwd.as_deref().and_then(|cwd| top_of(cwd, deadline));
    let home = clear_boundary::home_from(std::env::var_os("HOME"));
    let report = check(
        &sources,
        cwd_top.as_deref(),
        home.as_deref(),
        &Live { deadline },
    );
    if report.total == 0 {
        return Decision::Silent;
    }
    let turn = Turn::of(stop);
    let stance = capped(stance(), turn);
    let (answer, outcome) = decide(&report, stance);
    let repo = stop.cwd.as_deref().and_then(Path::file_name).map_or_else(
        || "-".to_string(),
        |name| name.to_string_lossy().into_owned(),
    );
    journal::record(&journal::Entry {
        rule: RULE.id,
        stance: stance.as_str(),
        outcome,
        session: &stop.session,
        repo: &repo,
        mode: stop.permission_mode.as_deref().unwrap_or("-"),
        excerpt: &journal_what(&report, turn),
    });
    answer
}

#[cfg(test)]
mod tests;
