//! `review-without-features`: does a message sent to an implementation
//! reviewer carry the features block of the repository under review?
//!
//! The repositories are the ones its `<<<TREE>>>` blocks name, else the ones
//! the TREE blocks of the files it names do, else the working directory's. One that keeps a map, by the same test
//! `review-brief` uses, asks for the block inline or in a file the message
//! names. The hook journals and phrases; this module only judges.

use std::collections::HashSet;
use std::io::Read;
use std::path::{Path, PathBuf};

use greenbelay_guard::names::BIN;
use greenbelay_guard::{payload, plan_root, push_target};

use crate::features_block::HEADING;
use crate::implementation_review::{parse_blocks, repo_name};

/// The agent type that is judged, at launch and when resumed.
pub const AGENT: &str = "implementation-review";
/// The most of a named file that is searched for the heading.
const FILE_CAP: u64 = 1 << 20;
/// Named files read per message.
const MAX_FILES: usize = 32;
/// Names listed in each of the refusal's two lists.
const MAX_LISTED: usize = 3;
/// Claude Code's agent id: `a` and sixteen hex digits.
const AGENT_ID_LEN: usize = 17;

/// How the message reaches the reviewer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Round {
    Launch,
    Resume,
}

/// Who a `SendMessage` goes to, as far as this rule cares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recipient {
    /// An `implementation-review` agent, and a message with a TREE block.
    Reviewer,
    /// An agent id with a TREE block and no readable `agentType`.
    Unknown,
    Other,
}

/// Why the message is refused, in the two halves a decision is phrased from.
#[derive(Debug, PartialEq, Eq)]
pub struct Refusal {
    pub repo: String,
    pub why: String,
    pub remedy: String,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Judgement {
    pub refusal: Option<Refusal>,
    /// TREE names that resolve to no directory: allowed, journalled.
    pub unresolved: Vec<String>,
}

/// Whom `to` names, read from the metadata beside the session's transcript. A
/// message with no TREE block is not a review round.
pub fn recipient(transcript: Option<&Path>, to: &str, message: &str) -> Recipient {
    if parse_blocks(message).is_empty() {
        return Recipient::Other;
    }
    let agent_type = transcript
        .and_then(|t| payload::derived_agent_transcript(t, to))
        .and_then(|path| read_head(&path.with_extension("meta.json")))
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        .and_then(|meta| Some(meta.get("agentType")?.as_str()?.to_string()));
    match agent_type {
        Some(found) if found == AGENT => Recipient::Reviewer,
        Some(_) => Recipient::Other,
        None if looks_like_agent_id(to) => Recipient::Unknown,
        None => Recipient::Other,
    }
}

fn looks_like_agent_id(to: &str) -> bool {
    to.len() == AGENT_ID_LEN
        && to
            .strip_prefix('a')
            .is_some_and(|hex| hex.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// The first [`FILE_CAP`] bytes of a regular file; `None` for anything else
/// (a FIFO would block the open).
fn read_head(path: &Path) -> Option<Vec<u8>> {
    if !std::fs::metadata(path).is_ok_and(|meta| meta.is_file()) {
        return None;
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(FILE_CAP)
        .read_to_end(&mut bytes)
        .ok()?;
    Some(bytes)
}

/// Judges one message to a reviewer, sent from `cwd`.
pub fn judge(message: &str, cwd: &Path, round: Round) -> Judgement {
    let mut judgement = Judgement::default();
    if message.lines().any(|line| line.trim_end() == HEADING) {
        return judgement;
    }
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let named = named_files(message, cwd, home.as_deref());
    if named.carries_block {
        return judgement;
    }
    // A brief of a repository with no map has no block to carry: its own TREE
    // line says whose it is when the message does not.
    let mut trees = tree_names(message);
    if trees.is_empty() {
        trees.clone_from(&named.trees);
    }
    if let Some(repo) = mapped_repository(trees, cwd, &mut judgement.unresolved) {
        judgement.refusal = Some(refusal(repo, round, &named));
    }
    judgement
}

/// The repositories the TREE blocks of `text` name.
fn tree_names(text: &str) -> Vec<String> {
    parse_blocks(text)
        .into_iter()
        .map(|(name, _)| name)
        .collect()
}

/// The first of `names` that keeps a feature map; with no name, the working
/// directory's repository when it keeps one.
fn mapped_repository(
    mut names: Vec<String>,
    cwd: &Path,
    unresolved: &mut Vec<String>,
) -> Option<String> {
    let here = push_target::toplevel(cwd).and_then(|top| Some((repo_name(&top)?, top)));
    if names.is_empty() {
        return here
            .filter(|(_, top)| crate::features_block::applies(top))
            .map(|(name, _)| name);
    }
    let mut seen = HashSet::new();
    names.retain(|name| seen.insert(name.clone()));
    let root = plan_root::explicit_root()
        .map(|(root, _)| root)
        .or_else(|| plan_root::fallback_root(cwd));
    let mut mapped = None;
    for name in names {
        let dir = match &here {
            Some((mine, top)) if plan_root::same_repository(&name, mine) => Some(top.clone()),
            _ => root
                .as_deref()
                .map(|root| plan_root::locate(root, &name))
                .filter(|dir| dir.is_dir()),
        };
        match dir {
            Some(dir) if mapped.is_none() && crate::features_block::applies(&dir) => {
                mapped = Some(name);
            }
            Some(_) => {}
            None => unresolved.push(name),
        }
    }
    mapped
}

#[derive(Default)]
struct Named {
    carries_block: bool,
    /// Files read that lack the heading.
    read: Vec<String>,
    /// The repositories the TREE blocks of those files name.
    trees: Vec<String>,
    /// Absolute and `~/` words that name nothing.
    missing: Vec<String>,
}

/// A word without its quotes, backticks, brackets, leading `@` and end
/// punctuation.
fn cleaned(word: &str) -> &str {
    let mut word = word;
    loop {
        let next = word
            .trim_matches(|c| "\"'`()[]{}<>".contains(c))
            .trim_start_matches('@')
            .trim_end_matches(|c| ".,;:!?".contains(c));
        if next == word {
            return word;
        }
        word = next;
    }
}

/// The files the message names: absolute and `~/` paths first, then paths
/// relative to `cwd`, at most [`MAX_FILES`] read.
fn named_files(message: &str, cwd: &Path, home: Option<&Path>) -> Named {
    let mut seen = HashSet::new();
    let mut anchored = Vec::new();
    let mut relative = Vec::new();
    for word in message.split_whitespace().map(cleaned) {
        let value = word.split_once('=').map(|(_, value)| cleaned(value));
        for word in [Some(word), value].into_iter().flatten() {
            if word.is_empty() || !seen.insert(word) {
                continue;
            }
            if let Some(rest) = word.strip_prefix("~/") {
                if let Some(home) = home {
                    anchored.push((word, home.join(rest)));
                }
            } else if Path::new(word).is_absolute() {
                anchored.push((word, PathBuf::from(word)));
            } else if !cwd.as_os_str().is_empty() {
                relative.push((word, cwd.join(word)));
            }
        }
    }
    let mut named = Named::default();
    let mut files = 0;
    let anchored_count = anchored.len();
    for (index, (word, path)) in anchored.into_iter().chain(relative).enumerate() {
        let is_anchored = index < anchored_count;
        if !is_anchored && files >= MAX_FILES {
            break;
        }
        match std::fs::metadata(&path) {
            Ok(meta) if meta.is_file() && files < MAX_FILES => {
                let Some(bytes) = read_head(&path) else {
                    continue;
                };
                files += 1;
                if bytes
                    .split(|b| *b == b'\n')
                    .any(|line| line.trim_ascii_end() == HEADING.as_bytes())
                {
                    named.carries_block = true;
                    return named;
                }
                named
                    .trees
                    .extend(tree_names(&String::from_utf8_lossy(&bytes)));
                named.read.push(word.to_string());
            }
            Ok(_) => {}
            Err(_) if is_anchored => named.missing.push(word.to_string()),
            Err(_) => {}
        }
    }
    named
}

fn listed(label: &str, names: &[String]) -> Option<String> {
    let shown: Vec<String> = names
        .iter()
        .take(MAX_LISTED)
        .map(|name| format!("`{name}`"))
        .collect();
    (!shown.is_empty()).then(|| format!("{label}: {}", shown.join(", ")))
}

fn refusal(repo: String, round: Round, named: &Named) -> Refusal {
    let lists: Vec<String> = [
        listed("read without it", &named.read),
        listed("not found", &named.missing),
    ]
    .into_iter()
    .flatten()
    .collect();
    let lists = if lists.is_empty() {
        String::new()
    } else {
        format!(" ({})", lists.join("; "))
    };
    let why = format!(
        "this implementation review of {repo} carries no features block: neither the message \
         nor a file it names has the line `{HEADING}`{lists}."
    );
    let (interdiff, full) = match round {
        Round::Launch => ("", ""),
        Round::Resume => (
            " --interdiff <reviewed head>",
            " When `--interdiff` is refused, the full brief (no `--interdiff`) serves.",
        ),
    };
    let remedy = format!(
        "Run `{BIN} review-brief -C <worktree under review>{interdiff} > <file>`, then send the \
         review again with the file's absolute path in the message.{full} Add `--plan <plan \
         file>` when the branch does not change its plan. If the command fails, fix what its \
         stderr names; if its brief has no such line, the branch predates `features/`: rebase it \
         first."
    );
    Refusal { repo, why, remedy }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_loses_its_wrapping_and_keeps_a_leading_dot() {
        for (word, path) in [
            ("`/tmp/a.md`.", "/tmp/a.md"),
            ("<@/tmp/a.md>,", "/tmp/a.md"),
            ("(\"~/a.md\"):", "~/a.md"),
            (".claude/brief.md", ".claude/brief.md"),
        ] {
            assert_eq!(cleaned(word), path, "{word}");
        }
    }

    #[test]
    fn an_agent_id_is_an_a_and_sixteen_hex_digits() {
        assert!(looks_like_agent_id("a8eda900ff7406c72"));
        for other in ["main", "perso-3b", "a8eda900", "b8eda900ff7406c72"] {
            assert!(!looks_like_agent_id(other), "{other}");
        }
    }
}
