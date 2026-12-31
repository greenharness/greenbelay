//! The implementation review (ADR-0022, `work.implementation-review`):
//! before the push of a branch that carries a plan, one independent
//! reviewer has read the diff against the plan and the active rules, and
//! its verdict is bound to the tree it read.
//!
//! A review is bound to the **content id** of the commit it read (attest
//! SPEC, "Content id"; not attest's canonical tree, which counts whether a
//! plan exists): the sha256 of `git ls-tree -r -z --full-tree <rev>`'s entries — mode,
//! type, object id and path, in git's own order — with every entry under
//! `docs/plans/` left out. So recording the review in the plan never makes
//! it stale, a later code change does, and the id is 64 hex whatever the
//! repository's object format. It is computed read-only: no index, no
//! object written, nothing to clean up if the hook is killed.
//!
//! The repository in a block is named by the basename of the parent of
//! `git rev-parse --git-common-dir`, so a worktree checked out as
//! `amont-agent-wt-x` still says `amont-agent`, and `tree-sha` and the
//! rule cannot disagree on the name.
//!
//! ## What the hook reads
//!
//! A push is judged by `confirm` (the rule is `rules::implementation_review`):
//! the pushed commit, the base it grew from (the remote's default branch,
//! never the branch's own tracking ref — once a branch is published its
//! plan commit is on the remote too, and a later push compared to the
//! tracking ref would show no `docs/plans/` change and skip the rule for
//! good), whether `docs/plans/` changed since that base, the content id,
//! and then a binding: a completed `implementation-review` agent in this
//! session's transcript whose block names this repository and tree, or a
//! pass remembered under `<state>/implementation-review/by-tree/`.
//!
//! A pass also holds for another tree with the same **branch patch** when
//! the repository's rule files are unchanged (ADR-0034,
//! `work.implementation-review-binding`): a conflict-free rebase onto a
//! moved `main` changes the tree, not the diff the reviewer read. The patch
//! is `git diff --binary <merge-base> <pushed> -- . ':!docs/plans'` hashed by
//! `git patch-id --verbatim`; the rules are `AGENTS.md`, `AGENTS.override.md`,
//! `CLAUDE.md`, `CLAUDE.local.md`, `GEMINI.md`, `.adr.yaml`, `.adr/` and
//! `.claude/` in the pushed tree, matched in any ASCII case. A pass is filed
//! under `by-patch/` too, and a hit there is journalled `reviewed-by-patch`.
//! When the branch changes the root `CHANGELOG.md`, the pass is also filed
//! under a release-notes-tolerant key ([`notes_patch`]): a release that only
//! moved that file's context keeps it, journalled
//! `reviewed-by-patch-notes-moved` (ADR-0059).
//!
//! The verdict is read, not assumed: a review that said `rework` and got
//! no later delta on the same tree is not a pass. Only the hook writes a
//! pass file — from a transcript binding, or from the person's `Overrule`
//! on a marked question — and a Bash, Write or Edit under that directory
//! is refused by the hook itself, outside any stance, because under `deny`
//! a pass file is a trust boundary.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use crate::code_review::Declared;

use crate::candidates_block::Reviewed;
use crate::content_id::content_id;
use crate::plan_review::{completed_agents_resumable, resumable_rounds, Completed, Dropped};
use crate::provenance::Review as Bound;
use crate::provenance::{ProfileHow, ProfileVerdict};
use greenbelay_guard::git;
use greenbelay_guard::journal;
use greenbelay_guard::names::DATA_DIR;
use greenbelay_guard::rules::{Confirmed, Context, Stance};
use greenbelay_guard::sha256::{hex, sha256};
use greenbelay_guard::shell::Simple;

pub const RULE_ID: &str = "implementation-review";
/// The agent type the reviewer is launched as; a prefix, like the panel's.
const AGENT: &str = "implementation-review";
/// Opens a review block in the reviewer's prompt.
pub const BLOCK_OPEN: &str = "<<<TREE ";
const BLOCK_CLOSE: &str = ">>>";
/// The directory a review does not bind to: the plan's own record.
const PLANS_PATH: &str = "docs/plans";
/// The marker a person's overrule question carries.
const MARKER: &str = "[implementation-review ";
const OVERRULE: &str = "Overrule";
/// Follows the tree in a marker that overrules a code-review profile.
const PROFILE_KEY: &str = " profile=";

// ---------------------------------------------------------------- the tree

/// The files whose content a review was read against, besides the diff:
/// the repository's active rules. Lowercase: [`RuleFiles::covers`] matches a
/// path in any ASCII case, as a case-insensitive filesystem opens it.
const RULE_FILES: &[&[u8]] = &[
    b"agents.md",
    b"agents.override.md",
    b"claude.md",
    b"claude.local.md",
    b"gemini.md",
    b".adr.yaml",
];
const RULE_DIRS: &[&[u8]] = &[b".adr/", b".claude/"];

/// What a pass carries over to another tree: the branch patch and the
/// fingerprint of the rule files. Both must match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchKey {
    pub patch: String,
    /// The release-notes-tolerant patch ([`notes_patch`]), when the branch
    /// changes the root `CHANGELOG.md`: the same pass also holds when only
    /// that file's context or blank lines moved (ADR-0059).
    pub notes: Option<String>,
    /// The records-tolerant patch ([`records_patch`]): the same pass also
    /// holds when only markdown under `docs/programmes/` changed.
    pub records: Option<String>,
    pub rules: String,
    /// [`rules_other_fingerprint`]: a profile pass carries over a changed
    /// `rules` only when this is unchanged and the rules the seat judges in
    /// full are too (ADR-0118). `None` when git cannot answer: no such carry.
    pub rules_other: Option<String>,
}

impl PatchKey {
    /// The ids a pass is filed and looked up under, exact first.
    fn ids(&self) -> impl Iterator<Item = (&str, PatchMatch)> {
        std::iter::once((self.patch.as_str(), PatchMatch::Exact))
            .chain(
                self.notes
                    .as_deref()
                    .map(|notes| (notes, PatchMatch::NotesMoved)),
            )
            .chain(
                self.records
                    .as_deref()
                    .map(|records| (records, PatchMatch::RecordsMoved)),
            )
    }
}

/// Which key a remembered pass was found under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PatchMatch {
    /// The same branch patch.
    Exact,
    /// Only the root `CHANGELOG.md`'s context or blank lines moved.
    NotesMoved,
    /// Only markdown under `docs/programmes/` moved.
    RecordsMoved,
}

impl PatchMatch {
    /// The store directory the key's passes live in.
    fn dir(self) -> &'static str {
        match self {
            PatchMatch::Exact => "by-patch",
            PatchMatch::NotesMoved => "by-notes-patch",
            PatchMatch::RecordsMoved => "by-records-patch",
        }
    }

    /// The word a carried pass's `how` starts with.
    fn how(self) -> &'static str {
        match self {
            PatchMatch::Exact => "patch",
            PatchMatch::NotesMoved => "patch-notes-moved",
            PatchMatch::RecordsMoved => "patch-records-moved",
        }
    }
}

/// Whether filing a pass under its patch keys replaces a record already
/// there: a new review does; refiling a pass found by tree does not, so the
/// record keeps naming the tree that was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refile {
    All,
    Missing,
}

/// How a pass is filed under its patch keys: the `how` it records and
/// whether it replaces a record already there.
#[derive(Debug, Clone, Copy)]
struct Filing<'a> {
    how: &'a str,
    refile: Refile,
}

/// The one release-notes file whose context may move under a pass: a
/// release rewrites the lines around a branch's `## Unreleased` entry.
const NOTES_FILE: &str = "CHANGELOG.md";

/// The patch with the root `CHANGELOG.md` read by its changed text only:
/// the sha256 of the `git patch-id --verbatim` of everything else (without
/// `docs/plans/`) and of that file's changed lines inside its `-U0` hunks,
/// in order, blank ones left out (`\ No newline` markers count).
///
/// `Ok(None)` when the branch leaves the file alone (the exact key says it
/// all) or when the file is not a regular file of the same mode on both
/// sides. `Err` when git cannot answer. Either way only the exact key holds:
/// the push gets a clean miss, never a carry.
pub fn notes_patch(repo: &Path, merge_base: &str, pushed: &str) -> Result<Option<String>, String> {
    let run = |args: &[&str], stdin: Option<&[u8]>| -> Result<Vec<u8>, String> {
        git::bytes_in(repo, args, stdin)
            .map_err(|e| format!("git could not be run: {e}"))?
            .ok_or_else(|| format!("`git {}` failed", args[0]))
    };
    let status = run(
        &[
            "diff",
            "--name-status",
            "--no-renames",
            merge_base,
            pushed,
            "--",
            NOTES_FILE,
        ],
        None,
    )?;
    if String::from_utf8_lossy(&status).trim() != format!("M\t{NOTES_FILE}") {
        return Ok(None);
    }
    let mode = |rev: &str| -> Result<String, String> {
        let entry = run(&["ls-tree", rev, "--", NOTES_FILE], None)?;
        String::from_utf8_lossy(&entry)
            .split_whitespace()
            .next()
            .map(str::to_string)
            .ok_or_else(|| format!("no {NOTES_FILE} at {rev}"))
    };
    let (before, after) = (mode(merge_base)?, mode(pushed)?);
    if before != after || !matches!(before.as_str(), "100644" | "100755") {
        return Ok(None);
    }
    let rest = run(
        &[
            "diff",
            "--binary",
            "--no-ext-diff",
            "--no-textconv",
            "--no-color",
            merge_base,
            pushed,
            "--",
            ".",
            &format!(":!{PLANS_PATH}"),
            &format!(":!{NOTES_FILE}"),
        ],
        None,
    )?;
    let rest_id = if rest.is_empty() {
        String::new()
    } else {
        let out = run(&["patch-id", "--verbatim"], Some(&rest))?;
        String::from_utf8_lossy(&out)
            .split_whitespace()
            .next()
            .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_hexdigit()))
            .map(str::to_string)
            .ok_or("`git patch-id` printed no id")?
    };
    // `--text`: a file git would call binary still shows its lines, so an
    // edit to it can never hash to nothing.
    let notes = run(
        &[
            "diff",
            "-U0",
            "--text",
            "--no-ext-diff",
            "--no-textconv",
            "--no-color",
            merge_base,
            pushed,
            "--",
            NOTES_FILE,
        ],
        None,
    )?;
    let mut bytes = b"notes-patch v1\0".to_vec();
    bytes.extend_from_slice(rest_id.as_bytes());
    bytes.push(0);
    // The file header comes before the first hunk; inside hunks every line
    // is content, whatever it starts with (`----` is a removed `---`).
    let mut hunks = 0usize;
    for line in notes.split(|byte| *byte == b'\n') {
        if line.starts_with(b"@@") {
            hunks += 1;
            continue;
        }
        if hunks == 0 {
            continue;
        }
        let content = matches!(line.first(), Some(b'+' | b'-' | b'\\'));
        if content && !line[1..].iter().all(u8::is_ascii_whitespace) {
            bytes.extend_from_slice(line);
            bytes.push(b'\n');
        }
    }
    if hunks == 0 {
        return Err(format!("`git diff` showed no hunk for {NOTES_FILE}"));
    }
    Ok(Some(hex(&sha256(&bytes))))
}

const RECORDS_DIR: &str = "docs/programmes";

/// A path an agent loads as instructions wherever it sits (a nested
/// `claude*.md`, `AGENTS.md`, `AGENTS.override.md`, `GEMINI.md`, or anything
/// under a `.claude/` directory): never a record, though its name ends in
/// `.md`. ASCII case is ignored, since macOS opens `claude.md` where
/// `CLAUDE.md` is asked for.
fn instructions(path: &str) -> bool {
    let path = path.to_ascii_lowercase();
    let name = path.rsplit('/').next().unwrap_or(&path);
    (name.starts_with("claude") && name.ends_with(".md"))
        || matches!(name, "agents.md" | "agents.override.md" | "gemini.md")
        || path.split('/').any(|part| part == ".claude")
}

/// The `git patch-id --verbatim` of the branch's diff without `docs/plans/`
/// and without markdown under `docs/programmes/` (top level or nested).
///
/// `Ok(None)` when that diff is empty (nothing is filed or looked up), or when
/// `docs/programmes/` shows, on either side, a mode other than 100644 or a
/// type change: a symlink named `*.md` is never carried unread. `Err` when git
/// cannot answer. Either way only the other keys hold.
pub fn records_patch(
    repo: &Path,
    merge_base: &str,
    pushed: &str,
) -> Result<Option<String>, String> {
    let run = |args: &[&str], stdin: Option<&[u8]>| -> Result<Vec<u8>, String> {
        git::bytes_in(repo, args, stdin)
            .map_err(|e| format!("git could not be run: {e}"))?
            .ok_or_else(|| format!("`git {}` failed", args[0]))
    };
    let raw = run(
        &[
            "diff",
            "--raw",
            "-z",
            "--no-renames",
            "--no-ext-diff",
            "--no-textconv",
            "--no-color",
            merge_base,
            pushed,
            "--",
            &format!("{RECORDS_DIR}/"),
        ],
        None,
    )?;
    // `-z`: `:<mode> <mode> <sha> <sha> <status>` NUL `<path>` NUL, per entry.
    let raw = String::from_utf8_lossy(&raw);
    let mut parts = raw.split('\0').filter(|part| !part.is_empty());
    while let Some(meta) = parts.next() {
        let mut fields = meta.trim_start_matches(':').split_whitespace();
        let (Some(before), Some(after), Some(status), Some(path)) =
            (fields.next(), fields.next(), fields.nth(2), parts.next())
        else {
            return Ok(None);
        };
        let plain = |mode: &str| matches!(mode, "100644" | "000000");
        if !plain(before) || !plain(after) || status.starts_with('T') || instructions(path) {
            return Ok(None);
        }
    }
    let diff = run(
        &[
            "diff",
            "--binary",
            "--no-ext-diff",
            "--no-textconv",
            "--no-color",
            merge_base,
            pushed,
            "--",
            ".",
            &format!(":!{PLANS_PATH}"),
            &format!(":(exclude,glob){RECORDS_DIR}/**/*.md"),
        ],
        None,
    )?;
    if diff.is_empty() {
        return Ok(None);
    }
    let out = run(&["patch-id", "--verbatim"], Some(&diff))?;
    String::from_utf8_lossy(&out)
        .split_whitespace()
        .next()
        .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(|id| Some(id.to_string()))
        .ok_or_else(|| "`git patch-id` printed no id".into())
}

/// The `git patch-id --verbatim` of the branch's diff since `merge_base`,
/// `docs/plans/` left out. `Err` on an empty diff or any failure: a key
/// that cannot be computed carries nothing over.
pub fn branch_patch(repo: &Path, merge_base: &str, pushed: &str) -> Result<String, String> {
    let diff = git::bytes_in(
        repo,
        &[
            "diff",
            "--binary",
            "--no-ext-diff",
            "--no-textconv",
            "--no-color",
            merge_base,
            pushed,
            "--",
            ".",
            &format!(":!{PLANS_PATH}"),
        ],
        None,
    )
    .map_err(|e| format!("git could not be run: {e}"))?
    .ok_or("`git diff` against the base failed")?;
    if diff.is_empty() {
        return Err("the branch changes nothing outside docs/plans/".into());
    }
    let out = git::bytes_in(repo, &["patch-id", "--verbatim"], Some(&diff))
        .map_err(|e| format!("git could not be run: {e}"))?
        .ok_or("`git patch-id` failed")?;
    let out = String::from_utf8_lossy(&out);
    out.split_whitespace()
        .next()
        .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_string)
        .ok_or_else(|| "`git patch-id` printed no id".into())
}

/// The sha256 of the rule files' entries in `rev`'s tree.
pub fn rules_fingerprint(repo: &Path, rev: &str) -> Result<String, String> {
    rule_files_fingerprint(repo, rev, RuleFiles::All)
}

/// The fleet packs a repository vendors: a pack refresh moves only these.
const RULE_PACKS: &[u8] = b".adr/packs/";

/// [`rules_fingerprint`] without the vendored packs (ADR-0118): what a
/// profile's judged carry needs unchanged, since a seat reads AGENTS.md,
/// AGENTS.override.md, CLAUDE.md, CLAUDE.local.md, GEMINI.md, `.claude/` and
/// the repository's own records whole, whatever the case of their names.
pub fn rules_other_fingerprint(repo: &Path, rev: &str) -> Result<String, String> {
    rule_files_fingerprint(repo, rev, RuleFiles::OutsidePacks)
}

/// Which rule files a fingerprint covers.
#[derive(Clone, Copy)]
enum RuleFiles {
    All,
    OutsidePacks,
}

impl RuleFiles {
    fn covers(self, path: &[u8]) -> bool {
        let path = path.to_ascii_lowercase();
        let rule =
            RULE_FILES.contains(&path.as_slice()) || RULE_DIRS.iter().any(|d| path.starts_with(d));
        match self {
            RuleFiles::All => rule,
            RuleFiles::OutsidePacks => rule && !path.starts_with(RULE_PACKS),
        }
    }
}

fn rule_files_fingerprint(repo: &Path, rev: &str, files: RuleFiles) -> Result<String, String> {
    let spec = format!("{rev}^{{tree}}");
    let entries = git::ls_tree_entries(repo, &spec)
        .map_err(|e| format!("git could not be run in {}: {e}", repo.display()))?
        .ok_or_else(|| format!("`{rev}` does not name a tree in {}", repo.display()))?;
    let mut bytes: Vec<u8> = Vec::new();
    for entry in entries {
        let path = entry
            .iter()
            .position(|c| *c == b'\t')
            .map(|i| &entry[i + 1..])
            .unwrap_or(&entry[..]);
        if files.covers(path) {
            bytes.extend_from_slice(&entry);
            bytes.push(0);
        }
    }
    Ok(hex(&sha256(&bytes)))
}

/// Both halves of the key for `pushed`, or why either cannot be computed:
/// a miss, never a pass, and the caller says the reason when it holds.
pub fn patch_key(repo: &Path, merge_base: &str, pushed: &str) -> Result<PatchKey, String> {
    Ok(PatchKey {
        patch: branch_patch(repo, merge_base, pushed)?,
        notes: notes_patch(repo, merge_base, pushed).ok().flatten(), // a notes key git cannot compute is a clean miss, never a carry
        records: records_patch(repo, merge_base, pushed).ok().flatten(), // likewise for the records key
        rules: rules_fingerprint(repo, pushed)?,
        rules_other: rules_other_fingerprint(repo, pushed).ok(), // none: no judged carry, a clean miss
    })
}

/// The repository's name for a block: the basename of the directory that
/// holds its common `.git`, whichever worktree `repo` is.
pub fn repo_name(repo: &Path) -> Option<String> {
    let common = git::stdout_in(repo, &["rev-parse", "--git-common-dir"])?;
    if common.is_empty() {
        return None;
    }
    let common = PathBuf::from(common);
    let common = if common.is_absolute() {
        common
    } else {
        repo.join(common)
    };
    let common = std::fs::canonicalize(&common).unwrap_or(common);
    common
        .parent()
        .and_then(Path::file_name)
        .map(|n| n.to_string_lossy().into_owned())
        .filter(|n| !n.is_empty())
}

/// The review block a reviewer's prompt carries.
pub fn block(repo: &str, sha: &str) -> String {
    format!("{BLOCK_OPEN}repo={repo} sha={sha}{BLOCK_CLOSE}")
}

/// The `(repo, sha)` of every review block in a prompt. A sha that is not
/// 64 hex is not a binding.
pub fn parse_blocks(prompt: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = prompt;
    while let Some(at) = rest.find(BLOCK_OPEN) {
        rest = &rest[at + BLOCK_OPEN.len()..];
        let Some(end) = rest.find(BLOCK_CLOSE) else {
            break;
        };
        let inner = &rest[..end];
        rest = &rest[end..];
        let Some(body) = inner.strip_prefix("repo=") else {
            continue;
        };
        let Some(split) = body.rfind(" sha=") else {
            continue;
        };
        let repo = body[..split].trim().to_string();
        let sha = body[split + 5..].trim().to_ascii_lowercase();
        if repo.is_empty() || !is_sha256(&sha) {
            continue;
        }
        out.push((repo, sha));
    }
    out
}

pub fn is_sha256(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn short(sha: &str) -> &str {
    &sha[..sha.len().min(12)]
}

// ---------------------------------------------------------------- the verdict

/// What a reviewer's result said, read from its first `Verdict:` line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Approve,
    ApproveWithChanges,
    Rework,
}

impl Verdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Verdict::Approve => "approve",
            Verdict::ApproveWithChanges => "approve-with-changes",
            Verdict::Rework => "rework",
        }
    }
}

/// The verdict a result text states, or `None` when it states none the
/// contract knows — which is not a pass.
pub fn verdict_of(result: &str) -> Option<Verdict> {
    let line = result.lines().find(|l| l.contains("Verdict:"))?;
    let after = line.split_once("Verdict:")?.1;
    let word: String = after
        .trim()
        .trim_start_matches(['*', '`', '_', ' '])
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect::<String>()
        .to_ascii_lowercase();
    match word.as_str() {
        "approve-with-changes" => Some(Verdict::ApproveWithChanges),
        "approve" | "approved" => Some(Verdict::Approve),
        "rework" => Some(Verdict::Rework),
        _ => None,
    }
}

/// The `Drift: <n> findings, <k> root decisions` line a review prints when
/// its brief carried the features block (ADR-0099).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriftLine {
    pub findings: u32,
    pub roots: u32,
}

/// The first drift line of a result, or `None`. The line must start with
/// `Drift:` once markdown emphasis, a list bullet, a quote marker and spaces
/// are stripped, and both counts must be digits: a mention mid-sentence, or
/// the lead's `<n>` template echoed back, is not a drift line.
pub fn drift_of(result: &str) -> Option<DriftLine> {
    result.lines().find_map(drift_line)
}

fn drift_line(line: &str) -> Option<DriftLine> {
    let lead = |c: char| matches!(c, '*' | '`' | '_' | '-' | '>') || c.is_whitespace();
    // After `Drift:` only emphasis and spaces: a `-` there would read `-1` as 1.
    let emphasis = |c: char| matches!(c, '*' | '`' | '_') || c.is_whitespace();
    let rest = keyword(line.trim_start_matches(lead), &["drift:"])?;
    let (findings, rest) = count(rest.trim_start_matches(emphasis))?;
    let rest = keyword(rest.trim_start(), &["findings", "finding"])?;
    let rest = rest.trim_start().strip_prefix(',')?;
    let (roots, rest) = count(rest.trim_start())?;
    keyword(rest.trim_start(), &["root decisions", "root decision"])?;
    Some(DriftLine { findings, roots })
}

/// `text` after the first of `words` it starts with, ignoring ASCII case.
fn keyword<'a>(text: &'a str, words: &[&str]) -> Option<&'a str> {
    words.iter().find_map(|word| {
        let head = text.get(..word.len())?;
        head.eq_ignore_ascii_case(word)
            .then(|| text.get(word.len()..))
            .flatten()
    })
}

/// The decimal count `text` starts with, and what follows it.
fn count(text: &str) -> Option<(u32, &str)> {
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    let n = text.get(..digits)?.parse().ok()?;
    Some((n, text.get(digits..)?))
}

/// The reviews this session completed, in launch order: what each bound
/// and what it said. A reviewer resumed with `SendMessage` on a new block is
/// a review of its own ([`completed_agents_resumable`]).
#[derive(Clone)]
pub struct Review {
    pub repo: String,
    pub sha: String,
    pub verdict: Option<Verdict>,
    /// The sha of the prompt's `<<<RULES …>>>` line, when it has a valid one.
    pub rules_sha: Option<String>,
    /// The candidates the prompt listed and the result ruled on.
    pub candidates: Reviewed,
    /// The result's drift line, when it printed one.
    pub drift: Option<DriftLine>,
}

/// The reviews of the session's side transcripts (`<session>/subagents/*.jsonl`:
/// the agents it started, which run their own reviews), then of its main
/// transcript. Side transcripts come first, oldest write first
/// ([`side_transcripts_by_time`]), so a caller that takes the last matching
/// review prefers the newest one and, for the same tree, the main
/// transcript's. A file's write time is when its agent last wrote anything,
/// not when it reviewed, so the order alone could let an older side approve
/// outrank a later side rework: [`hold_side_reworks`] fails that closed. An
/// unreadable main transcript is an error; an unreadable side transcript is
/// skipped, since it is only more evidence.
pub fn reviews(transcript: &Path) -> std::io::Result<Vec<Review>> {
    let main = std::fs::File::open(transcript)?;
    let mut files = Vec::new();
    for side in side_transcripts_by_time(transcript) {
        if let Ok(file) = std::fs::File::open(&side) {
            files.push(reviews_in(std::io::BufReader::new(file)));
        }
    }
    let mut out = hold_side_reworks(files, |r| (r.repo.clone(), r.sha.clone()), |r| r.verdict);
    out.extend(reviews_in(std::io::BufReader::new(main)));
    Ok(out)
}

/// The side transcripts' reviews, file after file, then once more each tree's
/// last verdict in a file when it is not an approve and another file approved
/// that tree: across agents, a rework (or an unread verdict) for a tree is
/// then the last side match unless its own file approved that tree later.
/// Nothing else moves, so a lookup across trees sees each file's own order.
/// Times are only the files' (see [`side_transcripts_by_time`]); holding the
/// rework needs none.
fn hold_side_reworks<R: Clone, K: PartialEq>(
    files: Vec<Vec<R>>,
    key: impl Fn(&R) -> K,
    verdict: impl Fn(&R) -> Option<Verdict>,
) -> Vec<R> {
    let approves = |r: &R| {
        matches!(
            verdict(r),
            Some(Verdict::Approve | Verdict::ApproveWithChanges)
        )
    };
    let mut held = Vec::new();
    for (index, file) in files.iter().enumerate() {
        for (at, review) in file.iter().enumerate() {
            let last_in_file = !file[at + 1..].iter().any(|later| key(later) == key(review));
            // Only another agent's approve of the same tree can be misordered
            // by write time; holding every rework would also reorder lookups
            // across trees (a profile carry takes the newest earlier tree).
            let approved_elsewhere = files.iter().enumerate().any(|(other, f)| {
                other != index && f.iter().any(|r| key(r) == key(review) && approves(r))
            });
            if last_in_file && !approves(review) && approved_elsewhere {
                held.push(review.clone());
            }
        }
    }
    let mut out: Vec<R> = files.into_iter().flatten().collect();
    out.extend(held);
    out
}

/// The session's side transcripts, oldest last write first, so that across
/// agents the review written last comes last. A file whose time cannot be
/// read sorts first, as the oldest; the sort is stable, so equal times keep
/// the name order of [`crate::plan_review::side_transcripts`].
fn side_transcripts_by_time(transcript: &Path) -> Vec<PathBuf> {
    let mut files: Vec<(Option<std::time::SystemTime>, PathBuf)> =
        crate::plan_review::side_transcripts(transcript)
            .into_iter()
            .map(|file| {
                let written = std::fs::metadata(&file).and_then(|m| m.modified()).ok();
                (written, file)
            })
            .collect();
    files.sort_by_key(|(written, _)| *written);
    files.into_iter().map(|(_, file)| file).collect()
}

/// The implementation-review rounds this session resumed with `SendMessage`
/// that did not count ([`resumable_rounds`]): side transcripts first, in the
/// order of [`reviews`], then the main one; each file in line order. An
/// unreadable file adds none: this only explains a refusal.
pub fn dropped_in(transcript: &Path) -> Vec<Dropped> {
    let mut files = side_transcripts_by_time(transcript);
    files.push(transcript.to_path_buf());
    files
        .iter()
        .filter_map(|f| std::fs::File::open(f).ok())
        .flat_map(|f| resumable_rounds(std::io::BufReader::new(f), AGENT).1)
        .collect()
}

/// The dropped rounds a stale refusal names: at most the last 3, each id
/// printed through [`printable_id`], then how many earlier ones were cut.
/// Each round's next step follows it once, for the last round named, so a
/// single round reads as one sentence. Empty when there are none.
fn dropped_sentences(dropped: &[&Dropped]) -> String {
    const SHOWN: usize = 3;
    let Some(last) = dropped.last() else {
        return String::new();
    };
    let cut = dropped.len().saturating_sub(SHOWN);
    let mut out = String::new();
    if cut > 0 {
        let noun = if cut == 1 { "round is" } else { "rounds are" };
        out.push_str(&format!(" {cut} earlier resumed {noun} not shown."));
    }
    for d in &dropped[cut..] {
        out.push_str(&format!(
            " A resumed round was not counted: SendMessage {} to {} ({}).",
            printable_id(&d.id),
            printable_id(&d.to),
            d.why.says()
        ));
    }
    if dropped.len() > 1 {
        out.push_str(&format!(
            " For the last: {}",
            lower_first(last.why.next_step())
        ));
    } else {
        out.push_str(&format!(" {}", last.why.next_step()));
    }
    out
}

/// `sentence` with its first letter lower-cased, to follow a "For the last:"
/// lead-in.
fn lower_first(sentence: &str) -> String {
    let mut chars = sentence.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// An id read from a transcript, as one line can carry it: cut to 64
/// characters (never a byte slice, which panics inside a multi-byte
/// character), then control characters escaped, so an escape is never cut
/// in half.
fn printable_id(id: &str) -> String {
    id.chars()
        .take(64)
        .flat_map(|c| {
            let escaped: Vec<char> = if c.is_control() {
                c.escape_default().collect()
            } else {
                vec![c]
            };
            escaped
        })
        .collect()
}

fn reviews_in(reader: impl std::io::BufRead) -> Vec<Review> {
    completed_agents_resumable(reader, AGENT)
        .into_iter()
        .flat_map(|c: Completed| {
            let verdict = verdict_of(&c.result);
            let rules_sha = crate::review_brief::parse_rules_sha(&c.prompt);
            let candidates = Reviewed::read(c.agent_id.as_deref(), &c.prompt, &c.result);
            let drift = drift_of(&c.result);
            parse_blocks(crate::code_review::header(&c.prompt))
                .into_iter()
                .map(move |(repo, sha)| Review {
                    repo,
                    sha,
                    verdict,
                    rules_sha: rules_sha.clone(),
                    candidates: candidates.clone(),
                    drift,
                })
        })
        .collect()
}

// ---------------------------------------------------------------- the store

fn store() -> Option<PathBuf> {
    Some(journal::dir()?.join(RULE_ID))
}

fn private_dir(dir: &Path) -> Option<()> {
    std::fs::create_dir_all(dir).ok()?;
    journal::private(dir, 0o700);
    Some(())
}

fn pass_file(repo: &str, sha: &str) -> Option<PathBuf> {
    if repo.contains('/') || repo.contains("..") || !is_sha256(sha) {
        return None;
    }
    Some(
        store()?
            .join("by-tree")
            .join(repo)
            .join(format!("{sha}.json")),
    )
}

/// The verdict a remembered pass carries (`approve`, `approve-with-changes`
/// or `overruled`), if this repository and tree have one.
pub fn remembered(repo: &str, sha: &str) -> Option<String> {
    remembered_pass(repo, sha).map(|pass| pass.verdict)
}

/// A remembered verdict and the rules line the passing review's prompt
/// carried.
struct Pass {
    verdict: String,
    prompt_rules: PromptRules,
    candidates: Reviewed,
}

/// What a passing review's prompt said about the rules it was given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PromptRules {
    /// The pass was remembered before the rules line was stored.
    NotRecorded,
    /// The prompt carried no rules line.
    Absent,
    /// The prompt's rules line, 64 hex.
    Sha(String),
}

/// How [`PromptRules::Absent`] is stored: the field is kept, and empty, so
/// it reads apart from a pass that predates the field.
const RULES_ABSENT_STORED: &str = "";

impl PromptRules {
    fn of_prompt(sha: Option<&str>) -> PromptRules {
        sha.map_or(PromptRules::Absent, |sha| PromptRules::Sha(sha.to_string()))
    }

    /// The stored `prompt_rules_sha`: `null` (not recorded), `""` (absent)
    /// or the sha.
    fn stored(&self) -> Option<&str> {
        match self {
            PromptRules::NotRecorded => None,
            PromptRules::Absent => Some(RULES_ABSENT_STORED),
            PromptRules::Sha(sha) => Some(sha),
        }
    }

    fn from_stored(stored: Option<&str>) -> PromptRules {
        match stored {
            None => PromptRules::NotRecorded,
            Some(RULES_ABSENT_STORED) => PromptRules::Absent,
            Some(sha) => PromptRules::Sha(sha.to_string()),
        }
    }
}

fn pass_of(stored_record: &serde_json::Value) -> Option<Pass> {
    Some(Pass {
        verdict: stored_record.get("verdict")?.as_str()?.to_string(),
        prompt_rules: PromptRules::from_stored(
            stored_record
                .get("prompt_rules_sha")
                .and_then(serde_json::Value::as_str),
        ),
        candidates: Reviewed::from_json(stored_record.get("candidates")),
    })
}

fn remembered_pass(repo: &str, sha: &str) -> Option<Pass> {
    let f = pass_file(repo, sha)?;
    pass_of(&serde_json::from_str(&std::fs::read_to_string(f).ok()?).ok()?)
}

/// Written only by the hook: from a transcript binding whose verdict is a
/// pass, or from the person's `Overrule` of a `rework`.
fn remember(
    repo: &str,
    sha: &str,
    verdict: &str,
    how: &str,
    prompt_rules: &PromptRules,
    candidates: &Reviewed,
) -> Option<()> {
    let f = pass_file(repo, sha)?;
    private_dir(f.parent()?)?;
    let body = serde_json::json!({
        "repo": repo,
        "tree": sha,
        "verdict": verdict,
        "agent": AGENT,
        "how": how,
        "prompt_rules_sha": prompt_rules.stored(),
        "candidates": candidates.to_json(),
    })
    .to_string();
    greenbelay_guard::atomic::write_atomic(&f, &body).ok()?;
    journal::private(&f, 0o600);
    Some(())
}

fn patch_file(repo: &str, patch: &str, kind: PatchMatch) -> Option<PathBuf> {
    if repo.contains('/')
        || repo.contains("..")
        || patch.is_empty()
        || !patch.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return None;
    }
    Some(
        store()?
            .join(kind.dir())
            .join(repo)
            .join(format!("{patch}.json")),
    )
}

/// The pass remembered for this patch, when its rules match: the verdict,
/// the tree it was given for, and the key it was found under, exact first.
fn remembered_patch(repo: &str, key: &PatchKey) -> Option<(Pass, String, PatchMatch)> {
    key.ids().find_map(|(id, kind)| {
        let file = patch_file(repo, id, kind)?;
        let record: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()?;
        if record.get("rules")?.as_str()? != key.rules {
            return None;
        }
        Some((
            pass_of(&record)?,
            record.get("tree")?.as_str()?.to_string(),
            kind,
        ))
    })
}

/// Files a pass under its patch too, so a conflict-free rebase keeps it,
/// and under the release-notes-tolerant key when there is one.
fn remember_patch(
    repo: &str,
    key: &PatchKey,
    tree: &str,
    verdict: &str,
    filing: Filing,
    prompt_rules: &PromptRules,
    candidates: &Reviewed,
) -> Option<()> {
    for (id, kind) in key.ids() {
        let file = patch_file(repo, id, kind)?;
        if filing.refile == Refile::Missing && file.exists() {
            continue;
        }
        private_dir(file.parent()?)?;
        let body = serde_json::json!({
            "repo": repo,
            "patch": id,
            "rules": key.rules,
            "tree": tree,
            "verdict": verdict,
            "agent": AGENT,
            "how": filing.how,
            "prompt_rules_sha": prompt_rules.stored(),
            "candidates": candidates.to_json(),
        })
        .to_string();
        greenbelay_guard::atomic::write_atomic(&file, &body).ok()?;
        journal::private(&file, 0o600);
    }
    Some(())
}

/// What a passed review of a branch read: the pushed head, its merge-base
/// and the tree. `review-brief --interdiff` starts a delta from `head`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchPass {
    pub head: String,
    pub base: String,
    pub tree: String,
}

impl BranchPass {
    /// A record whose three fields are object ids; anything else is no
    /// record, so a damaged file never names a head.
    fn from_record(record: &serde_json::Value) -> Option<Self> {
        let id = |field: &str| {
            record
                .get(field)?
                .as_str()
                .filter(|value| {
                    (40..=64).contains(&value.len()) && value.bytes().all(|b| b.is_ascii_hexdigit())
                })
                .map(str::to_string)
        };
        Some(Self {
            head: id("head")?,
            base: id("base")?,
            tree: id("tree")?,
        })
    }
}

/// The store directory of a role's branch records: the implementation
/// review's, or a code-review profile's slug.
fn role_dir(profile: Option<&str>) -> Option<String> {
    match profile {
        None => Some(AGENT.to_string()),
        Some(profile) => crate::code_review::slug(profile),
    }
}

/// `by-branch/<repo>/<role>/<sha256(dst)>.json`: what this role's last pass
/// of the remote branch `dst` read.
fn branch_file(repo: &str, profile: Option<&str>, dst: &str) -> Option<PathBuf> {
    if repo.contains('/') || repo.contains("..") || dst.is_empty() {
        return None;
    }
    Some(
        store()?
            .join("by-branch")
            .join(repo)
            .join(role_dir(profile)?)
            .join(format!("{}.json", hex(&sha256(dst.as_bytes())))),
    )
}

/// Records what a fresh pass of this role read. Last writer wins: a
/// branch's newest pass is the one a delta starts from. Written
/// atomically; a failure only loses the hint.
fn remember_branch(repo: &str, profile: Option<&str>, dst: &str, pass: &BranchPass) -> Option<()> {
    let file = branch_file(repo, profile, dst)?;
    private_dir(file.parent()?)?;
    let body = serde_json::json!({
        "repo": repo,
        "branch": dst,
        "head": pass.head,
        "base": pass.base,
        "tree": pass.tree,
    })
    .to_string();
    greenbelay_guard::atomic::write_atomic(&file, &body).ok()?;
    journal::private(&file, 0o600);
    Some(())
}

/// What this role's last pass of the remote branch `dst` read, when a
/// well-formed record is kept.
pub fn reviewed_head(repo: &str, profile: Option<&str>, dst: &str) -> Option<BranchPass> {
    let record: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(branch_file(repo, profile, dst)?).ok()?)
            .ok()?;
    BranchPass::from_record(&record)
}

/// The remote ref a push of the current branch updates, as the push check
/// sees it (`target.dst`) for `git push` and `amont land`: the branch of the
/// same name. A push to another name (`HEAD:refs/heads/other`) is keyed
/// there, and the brief then finds no record and says so. `None` on a
/// detached HEAD.
pub fn branch_ref(repo: &Path) -> Option<String> {
    let branch = git::stdout_in(repo, &["symbolic-ref", "--quiet", "--short", "HEAD"])?;
    Some(format!("refs/heads/{branch}"))
}

// The code-review profiles (ADR-0052).

/// A completed review by one code-review profile's agent (ADR-0052), bound
/// to the profile its launch prompt named.
#[derive(Clone)]
pub struct ProfileReview {
    pub repo: String,
    pub sha: String,
    pub profile: String,
    pub agent: String,
    pub verdict: Option<Verdict>,
    /// The `<<<RULES sha=…>>>` the prompt carried: the pass records the
    /// seat's `judged` only when it equals the rules now (ADR-0118).
    pub rules_sha: Option<String>,
}

/// The code-review profile reviews this session completed, in launch order.
/// A launch counts for a profile only when its agent is the one the profile
/// maps to and its prompt's header ([`crate::code_review::header`]) carries
/// exactly one `Profile:` line naming that profile. The review blocks it binds
/// are read from the same header. A resumed round inherits the profile of its
/// launch and may omit the line; one that names another profile counts for
/// nothing. Like [`reviews`], it reads the side transcripts first, oldest
/// write first, and the main transcript last, skipping an unreadable side
/// transcript. Each file is read on its own: a resumed round counts only in
/// the transcript that holds its launch.
pub fn profile_reviews(transcript: &Path) -> std::io::Result<Vec<ProfileReview>> {
    let main = std::fs::read(transcript)?;
    let mut files = Vec::new();
    for side in side_transcripts_by_time(transcript) {
        if let Ok(bytes) = std::fs::read(&side) {
            files.push(profile_reviews_in(&bytes));
        }
    }
    let mut out = hold_side_reworks(
        files,
        |r| (r.repo.clone(), r.sha.clone(), r.profile.clone()),
        |r| r.verdict,
    );
    out.extend(profile_reviews_in(&main));
    Ok(out)
}

fn profile_reviews_in(bytes: &[u8]) -> Vec<ProfileReview> {
    let mut completed = completed_agents_resumable(bytes, "code-review-");
    completed.extend(completed_agents_resumable(bytes, "interface-review"));
    let mut launched: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut out = Vec::new();
    for c in completed {
        let lines = crate::code_review::profile_lines(&c.prompt);
        let inherited = c.agent_id.as_ref().and_then(|id| launched.get(id));
        let profile = if c.resumed {
            match (lines.as_slice(), inherited) {
                ([], Some(profile)) => Some(profile.clone()),
                ([line], Some(profile)) if line == profile => Some(profile.clone()),
                _ => None,
            }
        } else {
            match lines.as_slice() {
                [line] => Some(line.to_string()),
                _ => None,
            }
        };
        let Some(profile) = profile.filter(|profile| {
            crate::code_review::agent_for(profile).is_some_and(|(agent, _)| agent == c.agent)
        }) else {
            continue;
        };
        if !c.resumed {
            if let Some(id) = &c.agent_id {
                launched.insert(id.clone(), profile.clone());
            }
        }
        let verdict = verdict_of(&c.result);
        let rules_sha = crate::review_brief::parse_rules_sha(&c.prompt);
        out.extend(
            parse_blocks(crate::code_review::header(&c.prompt))
                .into_iter()
                .map(|(repo, sha)| ProfileReview {
                    repo,
                    sha,
                    profile: profile.clone(),
                    agent: c.agent.clone(),
                    verdict,
                    rules_sha: rules_sha.clone(),
                }),
        );
    }
    out
}

fn profile_pass_file(profile: &str, repo: &str, sha: &str) -> Option<PathBuf> {
    if repo.contains('/') || repo.contains("..") || !is_sha256(sha) {
        return None;
    }
    Some(
        store()?
            .join("by-profile")
            .join(crate::code_review::slug(profile)?)
            .join("by-tree")
            .join(repo)
            .join(format!("{sha}.json")),
    )
}

fn profile_patch_file(profile: &str, repo: &str, patch: &str, kind: PatchMatch) -> Option<PathBuf> {
    if repo.contains('/')
        || repo.contains("..")
        || patch.is_empty()
        || !patch.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return None;
    }
    Some(
        store()?
            .join("by-profile")
            .join(crate::code_review::slug(profile)?)
            .join(kind.dir())
            .join(repo)
            .join(format!("{patch}.json")),
    )
}

fn write_profile_pass(file: &Path, body: &serde_json::Value) -> Option<()> {
    private_dir(file.parent()?)?;
    greenbelay_guard::atomic::write_atomic(file, &body.to_string()).ok()?;
    journal::private(file, 0o600);
    Some(())
}

fn profile_record(profile: &str, repo: &str, sha: &str) -> Option<serde_json::Value> {
    let file = profile_pass_file(profile, repo, sha)?;
    serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()
}

fn remembered_profile(profile: &str, repo: &str, sha: &str) -> Option<String> {
    Some(
        profile_record(profile, repo, sha)?
            .get("verdict")?
            .as_str()?
            .to_string(),
    )
}

/// How a remembered profile pass bound, from what it recorded.
fn remembered_how(profile: &str, repo: &str, sha: &str) -> ProfileHow {
    let record = profile_record(profile, repo, sha);
    let field = |key: &str| {
        record
            .as_ref()
            .and_then(|r| r.get(key))
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let how = field("how");
    if field("verdict") == "overruled" {
        ProfileHow::Overruled
    } else if how.starts_with("carried-from") {
        ProfileHow::Carried
    } else if how.starts_with("patch") {
        ProfileHow::ByPatch
    } else {
        ProfileHow::Reviewed
    }
}

/// The content id a remembered profile pass read: what it recorded, else the
/// tree (a pass from before `read` was stored).
fn remembered_read(profile: &str, repo: &str, sha: &str) -> String {
    profile_record(profile, repo, sha)
        .and_then(|r| r.get("read")?.as_str().map(str::to_string))
        .unwrap_or_else(|| sha.to_string())
}

/// What a profile pass recorded about the review beyond its tree, so that a
/// later push can check whether it carries (ADR-0052): the commit the review
/// read, the plan that declared the profile and a digest of the repository's
/// parsed `## Code review` declaration. A pass without them never carries.
struct Basis {
    commit: String,
    plan: String,
    declaration: String,
}

fn remember_profile(
    profile: &str,
    repo: &str,
    sha: &str,
    verdict: &str,
    how: &str,
    read: &str,
    basis: Option<&Basis>,
) -> Option<()> {
    let mut body = serde_json::json!({
        "repo": repo,
        "tree": sha,
        "profile": profile,
        "verdict": verdict,
        "agent": crate::code_review::agent_for(profile)?.0,
        "how": how,
        "read": read,
    });
    if let Some(basis) = basis {
        body["commit"] = basis.commit.clone().into();
        body["plan"] = basis.plan.clone().into();
        body["declaration"] = basis.declaration.clone().into();
    }
    write_profile_pass(&profile_pass_file(profile, repo, sha)?, &body)
}

/// A profile pass found under a patch key.
struct PatchHit {
    verdict: String,
    tree: String,
    kind: PatchMatch,
    /// The rule files moved since the review, and the rules this seat
    /// judges in full did not (ADR-0118).
    rules_moved: bool,
}

/// A profile's pass remembered for this patch, exact first. An exact
/// `rules` match under any key wins; only then may a record whose rules
/// moved carry, when nothing outside the vendored packs moved and the
/// seat's judged rules, `judged_now()`, equal what it recorded. A record
/// without `judged` or `rules_other` needs the exact match.
fn remembered_profile_patch(
    profile: &str,
    repo: &str,
    key: &PatchKey,
    judged_now: &dyn Fn() -> Option<SeatRules>,
) -> Option<PatchHit> {
    let filed_pass = |id: &str, kind: PatchMatch| -> Option<serde_json::Value> {
        let file = profile_patch_file(profile, repo, id, kind)?;
        serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()
    };
    let hit = |filed: &serde_json::Value, kind, rules_moved| {
        Some(PatchHit {
            verdict: filed.get("verdict")?.as_str()?.to_string(),
            tree: filed.get("tree")?.as_str()?.to_string(),
            kind,
            rules_moved,
        })
    };
    let exact = key.ids().find_map(|(id, kind)| {
        let filed = filed_pass(id, kind)?;
        (filed.get("rules")?.as_str()? == key.rules)
            .then(|| hit(&filed, kind, false))
            .flatten()
    });
    if exact.is_some() {
        return exact;
    }
    let other = key.rules_other.as_deref()?;
    let mut now: Option<Option<SeatRules>> = None; // greentopo runs at most once
    key.ids().find_map(|(id, kind)| {
        let filed = filed_pass(id, kind)?;
        if filed.get("rules_other")?.as_str()? != other {
            return None;
        }
        let judged = filed.get("judged")?.as_str()?;
        let now = now.get_or_insert_with(judged_now).as_ref()?;
        (judged == now.judged)
            .then(|| hit(&filed, kind, true))
            .flatten()
    })
}

/// What one seat is judged on now: the hash of all the code rules, as a
/// reviewer's `<<<RULES sha=…>>>` line names them, and `judged`, the sha256
/// of the rules that seat reads in full. The index lines the seat also sees
/// are deliberately outside `judged` (ADR-0118).
struct SeatRules {
    rules_sha: String,
    judged: String,
}

impl SeatRules {
    fn of(rules: &crate::review_brief::Rules, role: &str) -> Option<SeatRules> {
        let section = crate::code_review::judge_section(&rules.json, role).ok()?;
        Some(SeatRules {
            rules_sha: rules.sha.clone(),
            judged: crate::review_brief::sha_of(section.as_bytes()),
        })
    }
}

fn remember_profile_patch(
    profile: &str,
    repo: &str,
    key: &PatchKey,
    tree: &str,
    verdict: &str,
    filing: Filing,
    judged: Option<&str>,
) -> Option<()> {
    for (id, kind) in key.ids() {
        let file = profile_patch_file(profile, repo, id, kind)?;
        if filing.refile == Refile::Missing && file.exists() {
            continue;
        }
        let mut body = serde_json::json!({
            "repo": repo,
            "patch": id,
            "rules": key.rules,
            "tree": tree,
            "profile": profile,
            "verdict": verdict,
            "agent": crate::code_review::agent_for(profile)?.0,
            "how": filing.how,
        });
        // Both or neither, in the same single write as `rules`.
        if let (Some(judged), Some(other)) = (judged, key.rules_other.as_deref()) {
            body["judged"] = judged.into();
            body["rules_other"] = other.into();
        }
        write_profile_pass(&file, &body)?;
    }
    Some(())
}

/// Where a declared profile stands on the pushed tree.
enum Standing {
    /// How the pass bound, and the content id its review read.
    Passed(ProfileHow, String),
    /// The latest review of the tree said this (`rework`, or nothing the
    /// contract reads).
    Reworked(String, String),
    Missing,
}

/// The profiles the branch's plans declare for this repository.
#[derive(Default)]
struct Declaration {
    profiles: Vec<String>,
    /// The first plan that declares them.
    plan: String,
    /// Whether any plan has a `## Code review` section.
    any_section: bool,
    /// The sha256 of this repository's parsed declarations, in plan order.
    digest: String,
    /// The reason of a `none — copy of fp:<12 hex>` line: a claim the hook
    /// verifies, never trusts.
    copy_of: Option<String>,
}

/// What this session's profile reviews say about carrying a pass.
enum SessionCarry {
    /// The profile's latest review of an earlier branch tree is not
    /// `approve`: nothing carries, not even a filed pass.
    Blocked,
    /// It is an `approve` whose commits all held the declaration in force.
    Carry {
        /// The content id the review read.
        reviewed_id: String,
        /// What the carried pass records.
        kept: Basis,
    },
    /// The session says nothing that decides it: filed passes may.
    Undecided,
}

/// The per-profile half of the push judgement: every code-review profile
/// the branch's plans declare for this repository needs its own pass on the
/// pushed tree. A plan with no section requires none.
struct ProfileGate<'a> {
    repo: &'a Path,
    name: &'a str,
    tree: &'a str,
    key: Option<&'a PatchKey>,
    plans: &'a [String],
    pushed: &'a str,
    merge_base: &'a str,
    /// The remote ref the push updates: the key of the by-branch record.
    dst: &'a str,
    transcript: Option<&'a Path>,
    stance: Stance,
    /// The branch changes nothing outside docs/plans/ (a successful
    /// `git diff --quiet`; a failed one is `false`).
    plan_only: bool,
}

/// The skipped plan paths, comma-separated, when the branch's own plans are a
/// strict subset of the changed ones; `None` when nothing is skipped.
fn narrowed_note(texts: &[(&String, String)], own_plans: &[String]) -> Option<String> {
    if own_plans.is_empty() || own_plans.len() >= texts.len() {
        return None;
    }
    let skipped: Vec<&str> = texts
        .iter()
        .map(|(path, _)| path.as_str())
        .filter(|path| !own_plans.iter().any(|o| o == path))
        .collect();
    Some(skipped.join(", "))
}

/// Whether a plan's front matter names `branch` as its own.
fn names_branch(plan_text: &str, branch: &str) -> bool {
    let (front, _) = crate::plans::split_front_matter(plan_text);
    crate::plans::field(front, "branch").is_some_and(|value| {
        let unquoted = ['"', '\'']
            .iter()
            .find_map(|q| value.strip_prefix(*q).and_then(|v| v.strip_suffix(*q)))
            .unwrap_or(&value);
        unquoted.trim() == branch
    })
}

/// How a declaration read at a commit treats a pointer plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Canonical {
    /// Follow `canonical:` to the plan root's checkout: right for the pushed
    /// commit, whose declaration is the one in force now.
    Follow,
    /// A pointer records no revision of its canonical file, so what it
    /// declared at an earlier commit cannot be proven: give no declaration.
    Unproven,
}

impl ProfileGate<'_> {
    fn declaration(&self) -> Result<Declaration, String> {
        self.declaration_of(self.pushed, self.plans, Canonical::Follow)
            .map(|found| found.unwrap_or_else(Declaration::default))
    }

    /// The declaration as `commit` held it, read from the plans it changed
    /// since the merge-base, for a session carry. `None` when it cannot be
    /// read or proven (a pointer plan), so nothing carries from it.
    fn declaration_at(&self, commit: &str) -> Option<Declaration> {
        let changed = git::stdout_in(
            self.repo,
            &[
                "diff",
                "--name-only",
                self.merge_base,
                commit,
                "--",
                PLANS_PATH,
            ],
        )?;
        let plans: Vec<String> = changed
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect();
        self.declaration_of(commit, &plans, Canonical::Unproven)
            .ok()
            .flatten()
    }

    /// A pointer's own line that differs from the line its canonical plan now
    /// holds for this repository is journalled: the pointer's line wins, and
    /// the drift should not go unseen.
    fn note_drift(&self, path: &str, text: &str, own: &BTreeMap<String, Declared>) {
        let Ok(Some(then)) = crate::code_review::canonical_text(text)
            .and_then(|canonical| crate::code_review::parse(&canonical))
        else {
            return;
        };
        if own.get(self.name) == then.get(self.name) {
            return;
        }
        let line = |map: &BTreeMap<String, Declared>| {
            map.get(self.name)
                .map_or_else(|| "not declared".to_string(), Declared::describe)
        };
        note(
            "pointer-line-drift",
            "-",
            self.name,
            &format!(
                "{path}: pointer `{}`, canonical `{}`",
                line(own),
                line(&then)
            ),
        );
    }

    fn declaration_of(
        &self,
        commit: &str,
        plans: &[String],
        canonical: Canonical,
    ) -> Result<Option<Declaration>, String> {
        let mut found = Declaration::default();
        let mut described = String::new();
        // A plan deleted on the branch is not there to declare anything.
        let texts: Vec<(&String, String)> = plans
            .iter()
            .filter_map(|path| {
                git::stdout_in(self.repo, &["show", &format!("{commit}:{path}")])
                    .map(|text| (path, text))
            })
            .collect();
        // Only the branch's own plan owes its reviews: a plan the branch
        // merely touches (a front-matter rename) is not this branch's work.
        // An empty set (no `refs/heads/` dst, or no plan naming the branch)
        // keeps every changed plan.
        let own_plans = self
            .dst
            .strip_prefix("refs/heads/")
            .map(|branch| {
                texts
                    .iter()
                    .filter(|(_, text)| names_branch(text, branch))
                    .map(|(path, _)| (*path).clone())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        if canonical == Canonical::Follow {
            if let Some(skipped) = narrowed_note(&texts, &own_plans) {
                note("push-plans-narrowed", "-", self.name, &skipped);
            }
        }
        for (path, text) in &texts {
            if !own_plans.is_empty() && !own_plans.iter().any(|o| o == *path) {
                continue;
            }
            let (path, text) = (*path, text.as_str());
            let has_section = crate::code_review::has_own_section(text);
            if canonical == Canonical::Unproven
                && crate::code_review::is_pointer(text)
                && !has_section
            {
                return Ok(None);
            }
            let declared = crate::code_review::declared_text(text)
                .and_then(|text| crate::code_review::parse(&text))
                .map_err(|why| {
                    format!("the code review declared in {path} cannot be read: {why}")
                })?;
            let Some(declared) = declared else { continue };
            crate::code_review::require_own_line(text, &declared, self.name)
                .map_err(|why| format!("the code review declared in {path}: {why}"))?;
            if has_section && canonical == Canonical::Follow {
                self.note_drift(path, text, &declared);
            }
            found.any_section = true;
            if let Some(line) = declared.get(self.name) {
                described.push_str(&line.describe());
                described.push('\n');
            }
            if let Some(crate::code_review::Declared::NoReview { reason }) = declared.get(self.name)
            {
                if reason.starts_with(COPY_PREFIX) && found.copy_of.is_none() {
                    found.copy_of = Some(reason.clone());
                    if found.plan.is_empty() {
                        found.plan = path.clone();
                    }
                }
            }
            if let Some(crate::code_review::Declared::Profiles { profiles, .. }) =
                declared.get(self.name)
            {
                if found.plan.is_empty() {
                    found.plan = path.clone();
                }
                for profile in profiles {
                    if !found.profiles.contains(profile) {
                        found.profiles.push(profile.clone());
                    }
                }
            }
        }
        found.digest = hex(&sha256(described.as_bytes()));
        Ok(Some(found))
    }

    /// The commits of the branch after the merge-base, newest first, each
    /// with its content id. Computed once per push and shared by every
    /// profile.
    fn branch(&self) -> Vec<(String, String)> {
        git::stdout_in(
            self.repo,
            &["rev-list", self.pushed, &format!("^{}", self.merge_base)],
        )
        .map(|out| {
            out.lines()
                .map(str::trim)
                .filter_map(|commit| {
                    let id = content_id(self.repo, commit).ok()?;
                    Some((commit.to_string(), id))
                })
                .collect()
        })
        .unwrap_or_default()
    }

    /// The basis a pass for the pushed tree records: the newest branch
    /// commit whose content id is the pushed tree, with the plan and
    /// declaration digest now in force. `None` when the commit cannot be
    /// found, so the pass cannot carry.
    fn basis(&self, declared: &Declaration, branch: &[(String, String)]) -> Option<Basis> {
        let (commit, _) = branch.iter().find(|(_, id)| id == self.tree)?;
        Some(Basis {
            commit: commit.clone(),
            plan: declared.plan.clone(),
            declaration: declared.digest.clone(),
        })
    }

    /// The session's say on carrying `profile`: its latest review, in launch
    /// order, of a tree of the branch other than the pushed one.
    fn session_carry(
        &self,
        profile: &str,
        declared: &Declaration,
        branch: &[(String, String)],
        reviews: &[ProfileReview],
    ) -> SessionCarry {
        let Some(latest) = reviews.iter().rev().find(|review| {
            review.repo == self.name
                && review.profile == profile
                && review.sha != self.tree
                && branch.iter().any(|(_, id)| *id == review.sha)
        }) else {
            return SessionCarry::Undecided;
        };
        if latest.verdict != Some(Verdict::Approve) {
            note(
                "profile-carry-blocked",
                "-",
                self.name,
                &format!(
                    "tree={} profile={profile} by {} verdict={}",
                    short(self.tree),
                    &latest.sha[..12],
                    latest.verdict.map_or("none", Verdict::as_str)
                ),
            );
            return SessionCarry::Blocked;
        }
        // A content id leaves docs/plans/ out, so a plan-only commit keeps
        // the tree: every branch commit with the reviewed tree is one the
        // review may have read, and each must hold the declaration in force
        // now. One that differs, or cannot be read, carries nothing.
        let commits: Vec<&String> = branch
            .iter()
            .filter(|(_, id)| *id == latest.sha)
            .map(|(commit, _)| commit)
            .collect();
        let Some(newest) = commits.first() else {
            return SessionCarry::Undecided;
        };
        let same = commits.iter().all(|commit| {
            self.declaration_at(commit)
                .is_some_and(|then| then.plan == declared.plan && then.digest == declared.digest)
        });
        if !same {
            note(
                "profile-carry-declaration-differs",
                "-",
                self.name,
                &format!(
                    "tree={} profile={profile} reviewed {}: a commit with that tree holds another, an unreadable or a pointer declaration",
                    short(self.tree),
                    &latest.sha[..12]
                ),
            );
            return SessionCarry::Undecided;
        }
        SessionCarry::Carry {
            reviewed_id: latest.sha.clone(),
            kept: Basis {
                commit: (*newest).clone(),
                plan: declared.plan.clone(),
                declaration: declared.digest.clone(),
            },
        }
    }

    /// An `approve` this profile gave an earlier commit of the branch that
    /// still stands: the commit is in `pushed ^merge-base` (an ancestor of
    /// the pushed commit, strictly after the current merge-base, so a
    /// rebased branch or a merged plan's review never matches), and the
    /// pass recorded the same plan and declaration digest. Returns the
    /// content id the review read and the basis the carried pass keeps.
    fn carried(
        &self,
        profile: &str,
        declared: &Declaration,
        branch: &[(String, String)],
    ) -> Option<(String, Basis)> {
        for (_, id) in branch {
            if id == self.tree {
                continue;
            }
            let Some(record) = profile_record(profile, self.name, id) else {
                continue;
            };
            let field = |key: &str| record.get(key).and_then(serde_json::Value::as_str);
            let (Some("approve"), Some(reviewed), Some(plan), Some(digest)) = (
                field("verdict"),
                field("commit"),
                field("plan"),
                field("declaration"),
            ) else {
                continue;
            };
            let Some((_, reviewed_id)) = branch.iter().find(|(commit, _)| commit == reviewed)
            else {
                continue;
            };
            if plan == declared.plan && digest == declared.digest {
                return Some((
                    reviewed_id.clone(),
                    Basis {
                        commit: reviewed.to_string(),
                        plan: plan.to_string(),
                        declaration: digest.to_string(),
                    },
                ));
            }
        }
        None
    }

    fn standing<'r>(
        &self,
        profile: &str,
        declared: &Declaration,
        basis: Option<&Basis>,
        branch: &[(String, String)],
        reviews: &dyn Fn() -> &'r [ProfileReview],
        judged: &dyn Fn() -> Option<SeatRules>,
    ) -> Standing {
        let (name, tree) = (self.name, self.tree);
        if let Some(verdict) = remembered_profile(profile, name, tree) {
            if let Some(key) = self.key {
                remember_profile_patch(
                    profile,
                    name,
                    key,
                    tree,
                    &verdict,
                    Filing {
                        how: "tree",
                        refile: Refile::Missing,
                    },
                    // Not a fresh review here: `judged` is recorded only when
                    // the review that read those rules is filed.
                    None,
                );
            }
            return Standing::Passed(
                remembered_how(profile, name, tree),
                remembered_read(profile, name, tree),
            );
        }
        if let Some(PatchHit {
            verdict,
            tree: old_tree,
            kind,
            rules_moved,
        }) = self
            .key
            .and_then(|key| remembered_profile_patch(profile, name, key, judged))
        {
            if rules_moved {
                note(
                    if verdict == "overruled" {
                        "overruled-by-patch-rules-moved"
                    } else {
                        "reviewed-by-patch-rules-moved"
                    },
                    "-",
                    name,
                    &format!(
                        "tree={} profile={profile} standing=carried-judged-rules-unchanged {} {}",
                        short(tree),
                        kind.how(),
                        short(&old_tree)
                    ),
                );
            }
            remember_profile(
                profile,
                name,
                tree,
                &verdict,
                &format!(
                    "{} {}{}",
                    kind.how(),
                    short(&old_tree),
                    if rules_moved { " rules-moved" } else { "" }
                ),
                // The review read `old_tree`, not this one: no commit here
                // is what it read, so this pass cannot carry.
                &old_tree,
                None,
            );
            let how = if verdict == "overruled" {
                ProfileHow::Overruled
            } else {
                ProfileHow::ByPatch
            };
            return Standing::Passed(how, old_tree);
        }
        let Some(latest) = reviews()
            .iter()
            .rev()
            .find(|r| r.repo == name && r.sha == tree && r.profile == profile)
        else {
            let carry = match self.session_carry(profile, declared, branch, reviews()) {
                SessionCarry::Blocked => None,
                SessionCarry::Carry { reviewed_id, kept } => Some((reviewed_id, kept)),
                SessionCarry::Undecided => self.carried(profile, declared, branch),
            };
            if let Some((reviewed_id, kept)) = carry {
                let stat = git::stdout_in(
                    self.repo,
                    &["diff", "--shortstat", &kept.commit, self.pushed],
                )
                .unwrap_or_default();
                remember_profile(
                    profile,
                    name,
                    tree,
                    "approve",
                    &format!("carried-from {}", &reviewed_id[..12]),
                    &reviewed_id,
                    Some(&kept),
                );
                note(
                    "profile-carried",
                    "-",
                    name,
                    &format!(
                        "tree={} profile={profile} carried-from {} {stat}",
                        short(tree),
                        &reviewed_id[..12]
                    ),
                );
                return Standing::Passed(ProfileHow::Carried, reviewed_id);
            }
            return Standing::Missing;
        };
        match latest.verdict {
            Some(verdict @ (Verdict::Approve | Verdict::ApproveWithChanges)) => {
                remember_profile(
                    profile,
                    name,
                    tree,
                    verdict.as_str(),
                    "transcript",
                    tree,
                    basis,
                );
                if let Some(key) = self.key {
                    remember_profile_patch(
                        profile,
                        name,
                        key,
                        tree,
                        verdict.as_str(),
                        Filing {
                            how: "transcript",
                            refile: Refile::All,
                        },
                        // Only the rules this seat read: a prompt naming other
                        // rules, or none, records no `judged` and needs the
                        // exact fingerprint later.
                        judged()
                            .filter(|now| {
                                latest.rules_sha.as_deref() == Some(now.rules_sha.as_str())
                            })
                            .map(|now| now.judged)
                            .as_deref(),
                    );
                }
                remember_branch(
                    name,
                    Some(profile),
                    self.dst,
                    &BranchPass {
                        head: self.pushed.to_string(),
                        base: self.merge_base.to_string(),
                        tree: tree.to_string(),
                    },
                );
                Standing::Passed(ProfileHow::Reviewed, tree.to_string())
            }
            other => Standing::Reworked(
                latest.agent.clone(),
                other
                    .map(Verdict::as_str)
                    .unwrap_or("no verdict this guard can read")
                    .to_string(),
            ),
        }
    }

    /// What holds the push, when the implementation review has passed: the
    /// verdict of every declared profile, in declaration order, when each has
    /// a pass (empty when none is declared).
    fn hold(&self, implementation: Implementation) -> Result<Vec<ProfileVerdict>, Judged> {
        // A branch that changes nothing outside docs/plans/ has no code for a
        // profile to read: implementation-review alone checks its record.
        // Decided before the declaration is read, so an unreadable one cannot
        // hold a plan-only push.
        if self.plan_only {
            note(
                "profiles-plan-only",
                "-",
                self.name,
                &format!("tree={}", short(self.tree)),
            );
            return Ok(Vec::new());
        }
        let mut declared = match self.declaration() {
            Ok(declared) => declared,
            Err(why) if self.stance == Stance::Deny => {
                return Err(unknown(Some(self.tree), &why));
            }
            Err(why) => {
                note(
                    "profiles-unreadable",
                    "-",
                    self.name,
                    &format!("tree={} {why}", short(self.tree)),
                );
                return Ok(Vec::new());
            }
        };
        let mut copy_miss: Option<String> = None;
        if declared.profiles.is_empty() {
            if let Some(reason) = declared.copy_of.clone() {
                match self.copy_outcome(&reason) {
                    CopyOutcome::Hit => return Ok(Vec::new()),
                    CopyOutcome::Unknown(why) if self.stance == Stance::Deny => {
                        return Err(unknown(Some(self.tree), &why));
                    }
                    CopyOutcome::Unknown(why) => {
                        note(
                            "profiles-unreadable",
                            "-",
                            self.name,
                            &format!("tree={} {why}", short(self.tree)),
                        );
                        return Ok(Vec::new());
                    }
                    CopyOutcome::Miss { cause, roles } => {
                        declared.profiles = roles;
                        copy_miss = Some(format!(
                            "the declared copy `{}` did not match ({cause}), so the full code review is required.",
                            reason.trim()
                        ));
                    }
                }
            }
        }
        if declared.profiles.is_empty() {
            if !declared.any_section {
                note(
                    "undeclared-profiles",
                    "-",
                    self.name,
                    &format!("tree={}", short(self.tree)),
                );
            }
            return Ok(Vec::new());
        }
        let loaded: std::cell::OnceCell<Vec<ProfileReview>> = std::cell::OnceCell::new();
        let reviews = || -> &[ProfileReview] {
            loaded.get_or_init(|| {
                self.transcript
                    .and_then(|path| profile_reviews(path).ok())
                    .unwrap_or_default()
            })
        };
        let branch = self.branch();
        let basis = self.basis(&declared, &branch);
        let mut missing: Vec<String> = Vec::new();
        // The roles `review-brief --profile` takes, one per missing agent.
        let mut missing_roles: Vec<&str> = Vec::new();
        let mut reworked: Vec<String> = Vec::new();
        let mut passed: Vec<ProfileVerdict> = Vec::new();
        // The code rules, read once for every profile and only when a fresh
        // review is filed or a judged carry is tried (ADR-0118). A greentopo
        // that fails gives no `judged`: no carry, a clean miss.
        let code_rules: std::cell::OnceCell<Option<crate::review_brief::Rules>> =
            std::cell::OnceCell::new();
        for profile in &declared.profiles {
            let judged = || -> Option<SeatRules> {
                let rules = code_rules
                    .get_or_init(|| crate::review_brief::rules(self.repo).ok())
                    .as_ref()?;
                SeatRules::of(rules, profile)
            };
            match self.standing(
                profile,
                &declared,
                basis.as_ref(),
                &branch,
                &reviews,
                &judged,
            ) {
                Standing::Passed(how, content) => passed.push(ProfileVerdict {
                    role: profile.clone(),
                    how,
                    content,
                }),
                Standing::Missing => {
                    missing_roles.push(profile);
                    missing.push(match crate::code_review::agent_for(profile) {
                        Some((agent, Some(language))) => format!("{agent} --lang {language}"),
                        Some((agent, None)) => agent,
                        None => profile.clone(),
                    });
                }
                Standing::Reworked(agent, verdict) => reworked.push(format!(
                    "the code review of {} tree {} by {agent} (`--profile {profile}`) said {verdict}, and no delta followed.",
                    self.name,
                    short(self.tree)
                )),
            }
        }
        if missing.is_empty() && reworked.is_empty() {
            self.register(&declared, &passed, implementation, &reviews);
            return Ok(passed);
        }
        let mut reason = copy_miss.map(|why| format!("{why} ")).unwrap_or_default();
        reason.push_str(&reworked.join(" "));
        if !missing.is_empty() {
            if !reason.is_empty() && !reason.ends_with(' ') {
                reason.push(' ');
            }
            reason.push_str(&format!(
                "missing code review of {} tree {}: {} (declared in {}). Launch them on this tree, or narrow ## Code review with a reason.",
                self.name,
                short(self.tree),
                missing.join(", "),
                declared.plan
            ));
            // Each agent's brief, ready to run: the brief opens with this
            // tree's TREE block, so no separate `tree-sha --block`.
            let dir = self
                .repo
                .to_str()
                .filter(|d| !d.contains('\''))
                .map(|d| format!(" -C '{d}'"))
                .unwrap_or_default();
            let briefs: Vec<String> = missing_roles
                .iter()
                .map(|role| {
                    format!(
                        "`{} review-brief{dir} --profile {role}`",
                        greenbelay_guard::bin!()
                    )
                })
                .collect();
            reason.push_str(&format!(" Their briefs: {}.", briefs.join(", ")));
        }
        reason.push(' ');
        reason.push_str(LAUNCH_PROMPT_SHAPE);
        Err(Judged::Profiles {
            reason,
            excerpt: format!(
                "tree={} review={} verdict=-",
                short(self.tree),
                if missing.is_empty() {
                    "profile-rework"
                } else {
                    "profile-missing"
                }
            ),
        })
    }
}

/// The end of every per-profile refusal: what a launch prompt must carry for
/// the run to count, so a brief kept in a file still binds.
const LAUNCH_PROMPT_SHAPE: &str = "Start each launch prompt with its brief's `<<<TREE …>>>` line, its `<<<RULES …>>>` line if it has one, and exactly one `Profile: <role>` line (`<role>` is the brief's `--profile` value), copied above any heading, fence or diff (the brief itself opens with a heading); the rest of the brief may be a file the prompt names. A `SendMessage` delta opens the same way; it may leave the `Profile:` line out.";

/// The start of a `none —` reason that claims the change copies a registered
/// block.
const COPY_PREFIX: &str = "copy of fp:";

/// How long the hook gives `git diff` to fingerprint the branch.
const FINGERPRINT_BUDGET: std::time::Duration = std::time::Duration::from_secs(10);

/// What the implementation review of the pushed tree said, for the one
/// decision that needs it: whether the tree may register as a block.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Implementation {
    Approved,
    Otherwise,
}

/// The hook's verdict on a `copy of fp:<12 hex>` declaration.
enum CopyOutcome {
    Hit,
    /// The full set of profiles the change needs, and the named cause.
    Miss {
        cause: String,
        roles: Vec<String>,
    },
    /// The roles the change needs could not be told, so neither a hit nor a
    /// miss with a full set can be stated.
    Unknown(String),
}

/// Backend first, then the rest in set order.
fn ordered(roles: &std::collections::BTreeSet<String>) -> Vec<String> {
    let mut out: Vec<String> = roles.iter().filter(|r| *r == "backend").cloned().collect();
    out.extend(roles.iter().filter(|r| *r != "backend").cloned());
    out
}

/// The agent behind each role and the sha256 of its file (`-` when no source
/// carries one), sorted by agent name. An agent file that exists and cannot
/// be read, or directories that cannot be listed, are an error.
pub fn agent_digests(repo: &Path, roles: &[String]) -> Result<Vec<(String, String)>, String> {
    let agents: std::collections::BTreeSet<String> = roles
        .iter()
        .filter_map(|role| crate::code_review::agent_for(role))
        .map(|(agent, _)| agent)
        .collect();
    let mut digests = Vec::new();
    for agent in agents {
        let files = crate::agents::agent_files(repo, &agent)
            .ok_or_else(|| "the agent directories cannot be listed".to_string())?;
        let mut digest = "-".to_string();
        for path in files {
            match std::fs::read(&path) {
                Ok(bytes) => {
                    digest = hex(&sha256(&bytes));
                    break;
                }
                Err(why) if why.kind() == std::io::ErrorKind::NotFound => {}
                Err(why) => return Err(format!("cannot read {}: {why}", path.display())),
            }
        }
        digests.push((agent, digest));
    }
    Ok(digests)
}

/// One digest of the agents a generation was registered under.
pub fn agents_digest(agents: &[(String, String)]) -> String {
    let lines: String = agents
        .iter()
        .map(|(agent, digest)| format!("{agent}\t{digest}\n"))
        .collect();
    hex(&sha256(lines.as_bytes()))
}

/// The roles the files of `merge_base..pushed` (without `docs/plans/`) call
/// for, seated from the repository's areas as `code_review` seats them.
pub fn roles_needed(
    repo: &Path,
    merge_base: &str,
    pushed: &str,
) -> Result<std::collections::BTreeSet<String>, String> {
    let plans_excluded = format!(":(top,exclude){PLANS_PATH}");
    let listing = git::stdout_in(
        repo,
        &[
            "-c",
            "core.quotepath=false",
            "diff",
            "--name-only",
            "--no-renames",
            "--no-relative",
            merge_base,
            pushed,
            "--",
            ":(top)",
            &plans_excluded,
        ],
    )
    .ok_or_else(|| "git failed".to_string())?;
    let paths: Vec<String> = listing
        .lines()
        .map(str::to_string)
        .filter(|path| !path.is_empty())
        .collect();
    let areas = crate::plan_review::repo_areas(repo)
        .map_err(|why| format!("repository areas unavailable: {why}"))?
        .ok_or_else(|| "repository areas unavailable".to_string())?;
    Ok(crate::code_review::code_roles(&crate::file_types::classes(
        &paths, &areas,
    )))
}

/// Whether a registered, unrevoked generation of the block `full`, for
/// today's rules and agents, covers every role in `needed`; else the named
/// cause of the miss.
pub fn registered_cover(
    repo: &Path,
    base: &Path,
    full: &str,
    wanted_id: &str,
    needed: &std::collections::BTreeSet<String>,
) -> Result<(), String> {
    if let Some(because) = crate::block_registry::revoked(base, full) {
        return Err(format!("revoked: {because}"));
    }
    let entries = crate::block_registry::entries(base, full);
    if entries.is_empty() {
        return Err(format!("no entry for {wanted_id}"));
    }
    let rules =
        crate::review_brief::rules_sha(repo).map_err(|why| format!("rules unavailable: {why}"))?;
    let mut role_gap: Option<String> = None;
    let mut agent_change: Option<String> = None;
    for entry in &entries {
        if entry.generation.rules_sha != rules {
            continue;
        }
        let now = agent_digests(repo, &entry.registered.roles)?;
        if agents_digest(&now) != entry.generation.agent_digest {
            let changed: Vec<&str> = now
                .iter()
                .filter(|pair| !entry.registered.agents.contains(pair))
                .map(|(agent, _)| agent.as_str())
                .collect();
            agent_change.get_or_insert_with(|| {
                format!("agent {} changed since registration", changed.join(", "))
            });
            continue;
        }
        match needed
            .iter()
            .find(|role| !entry.registered.roles.contains(role))
        {
            Some(role) => {
                role_gap.get_or_insert_with(|| format!("role {role} not covered"));
            }
            None => return Ok(()),
        }
    }
    Err(role_gap
        .or(agent_change)
        .unwrap_or_else(|| "rules changed since registration".to_string()))
}

impl ProfileGate<'_> {
    /// The roles the files of the branch (without `docs/plans/`) call for,
    /// seated from the repository's areas as `code_review` seats them.
    fn needed_roles(&self) -> Result<std::collections::BTreeSet<String>, String> {
        roles_needed(self.repo, self.merge_base, self.pushed)
    }

    fn copy_outcome(&self, reason: &str) -> CopyOutcome {
        let needed = match self.needed_roles() {
            Ok(needed) => needed,
            Err(cause) => {
                note(
                    "profiles-copy-missed",
                    "-",
                    self.name,
                    &format!("tree={} {cause}", short(self.tree)),
                );
                return CopyOutcome::Unknown(cause);
            }
        };
        let roles = ordered(&needed);
        let outcome = self.verify_copy(reason, &needed);
        match outcome {
            Ok(fingerprint) => {
                note(
                    "profiles-copy-matched",
                    "-",
                    self.name,
                    &format!("tree={} fp:{}", short(self.tree), &fingerprint[..12]),
                );
                self.record_copy(&fingerprint);
                CopyOutcome::Hit
            }
            Err(cause) => {
                note(
                    "profiles-copy-missed",
                    "-",
                    self.name,
                    &format!("tree={} {cause}", short(self.tree)),
                );
                CopyOutcome::Miss { cause, roles }
            }
        }
    }

    fn record_copy(&self, fingerprint: &str) {
        let Some(base) = journal::dir() else {
            return;
        };
        let branch = self.dst.trim_start_matches("refs/heads/");
        if let Err(why) =
            crate::block_registry::record_copy(&base, fingerprint, self.name, self.pushed, branch)
        {
            note(
                "block-copy-unrecorded",
                "-",
                self.name,
                &format!("tree={} {why}", short(self.tree)),
            );
        }
    }

    /// The full fingerprint the declaration names when the change really is
    /// that registered block, else the named cause of the miss.
    fn verify_copy(
        &self,
        reason: &str,
        needed: &std::collections::BTreeSet<String>,
    ) -> Result<String, String> {
        let wanted = reason
            .strip_prefix("copy of ")
            .and_then(|rest| rest.split_whitespace().next())
            .and_then(|token| token.strip_prefix("fp:"))
            .map_or_else(String::new, str::to_string);
        let wanted_id = format!("fp:{wanted}");
        // A reason must name exactly 12 lowercase hex characters.
        if wanted.len() != 12
            || !wanted
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        {
            return Err(format!("no entry for {wanted_id}"));
        }
        if self.stance != Stance::Deny {
            return Err(format!(
                "the hook is not enforcing, so {wanted_id} is not verified"
            ));
        }
        let fingerprint = match crate::block_fingerprint::fingerprint(
            self.repo,
            self.merge_base,
            self.pushed,
            std::time::Instant::now() + FINGERPRINT_BUDGET,
        ) {
            Ok(Some(fingerprint)) => fingerprint,
            Ok(None) => return Err("binary diff".to_string()),
            Err(why) => return Err(format!("git failed: {why}")),
        };
        if fingerprint.short() != wanted_id {
            return Err(format!(
                "no entry for {wanted_id} (this change is {})",
                fingerprint.short()
            ));
        }
        let full = fingerprint.full().to_string();
        let Some(base) = journal::dir() else {
            return Err(format!("no entry for {wanted_id}"));
        };
        registered_cover(self.repo, &base, &full, &wanted_id, needed)?;
        self.pin_passed(&base, &full).map(|()| full)
    }

    fn pin_passed(&self, base: &Path, fingerprint: &str) -> Result<(), String> {
        let missing = || {
            format!(
                concat!(
                    "no passed pin check; run ",
                    greenbelay_guard::bin!(),
                    " review-brief -C {}"
                ),
                self.repo.display()
            )
        };
        let record =
            crate::block_registry::read_pin(base, fingerprint, self.tree).ok_or_else(missing)?;
        if let crate::block_registry::Pin::Failed { why } = &record.pin {
            return Err(format!("pin check failed: {why}"));
        }
        if record.gh_override_set && !crate::pin_check::gh_override_set() {
            return Err(
                "the pin record was made with GREENBELAY_GH set; run review-brief without it"
                    .to_string(),
            );
        }
        Ok(())
    }

    /// Record the pushed change as a reviewed block when every profile of the
    /// full set for its file classes said `approve` for this exact content id,
    /// in the transcript, and the implementation review approved it.
    fn register<'r>(
        &self,
        declared: &Declaration,
        passed: &[ProfileVerdict],
        implementation: Implementation,
        reviews: &dyn Fn() -> &'r [ProfileReview],
    ) {
        if implementation != Implementation::Approved
            || declared.profiles.is_empty()
            || passed
                .iter()
                .any(|p| matches!(p.how, ProfileHow::Overruled | ProfileHow::Carried))
        {
            return;
        }
        let approved = declared.profiles.iter().all(|profile| {
            reviews()
                .iter()
                .rev()
                .find(|r| r.repo == self.name && r.sha == self.tree && r.profile == *profile)
                .is_some_and(|r| r.verdict == Some(Verdict::Approve))
        });
        if !approved {
            return;
        }
        let Some(base) = journal::dir() else {
            return self.unregistered("no journal directory");
        };
        let needed = match self.needed_roles() {
            Ok(needed) => needed,
            Err(why) => return self.unregistered(&why),
        };
        let declared_set: std::collections::BTreeSet<String> =
            declared.profiles.iter().cloned().collect();
        if declared_set != needed {
            let relation = if declared_set.is_subset(&needed) {
                "narrower than"
            } else {
                "differs from"
            };
            return self.unregistered(&format!(
                "declared set {relation} {}",
                ordered(&needed).join(", ")
            ));
        }
        let fingerprint = match crate::block_fingerprint::fingerprint(
            self.repo,
            self.merge_base,
            self.pushed,
            std::time::Instant::now() + FINGERPRINT_BUDGET,
        ) {
            Ok(Some(fingerprint)) => fingerprint,
            Ok(None) => return self.unregistered("binary diff"),
            Err(why) => return self.unregistered(&format!("git failed: {why}")),
        };
        let full = fingerprint.full();
        if crate::block_registry::revoked(&base, full).is_some() {
            return self.unregistered("revoked");
        }
        let rules_sha = match crate::review_brief::rules_sha(self.repo) {
            Ok(rules_sha) => rules_sha,
            Err(why) => return self.unregistered(&format!("rules unavailable: {why}")),
        };
        let roles = ordered(&declared_set);
        let agents = match agent_digests(self.repo, &roles) {
            Ok(agents) => agents,
            Err(why) => return self.unregistered(&why),
        };
        let generation = crate::block_registry::Generation {
            rules_sha,
            agent_digest: agents_digest(&agents),
        };
        let known = crate::block_registry::entries(&base, full)
            .iter()
            .any(|entry| entry.generation == generation);
        if known {
            return;
        }
        let registered = crate::block_registry::EntryData {
            roles,
            agents,
            source_branch: self.dst.trim_start_matches("refs/heads/").to_string(),
            source_repo: Some(self.name.to_string()),
            content_id: self.tree.to_string(),
        };
        match crate::block_registry::register_entry(&base, full, &generation, &registered) {
            Ok(()) => note(
                "block-registered",
                "-",
                self.name,
                &format!("tree={} {}", short(self.tree), fingerprint.short()),
            ),
            Err(why) => self.unregistered(&why.to_string()),
        }
    }

    fn unregistered(&self, cause: &str) {
        note(
            "block-unregistered",
            "-",
            self.name,
            &format!("tree={} {cause}", short(self.tree)),
        );
    }
}

// ---------------------------------------------------------------- the push

/// What the hook found out about a push.
pub enum Judged {
    /// The rule has nothing to say: the reason is the journal's
    /// `unconfirmed` reason.
    Decline(&'static str),
    /// The rule speaks: the reason to say, and the journal excerpt.
    Say { reason: String, excerpt: String },
    /// A declared code-review profile has no pass: the reason names what to
    /// launch, so the rule's own remedy (the implementation review) is not
    /// added.
    Profiles { reason: String, excerpt: String },
    /// The agent the rule needs is not installed: said, never held.
    Gap { reason: String, excerpt: String },
    /// The push's shape cannot be read, so under deny it is held. Its
    /// remedy is how to run it readably, never the review steps: nothing is
    /// known yet to need a review (the 2026-12-11 audit counted 649 such
    /// refusals in 14 days, each told to launch one).
    Unreadable {
        reason: String,
        excerpt: String,
        remedy: String,
    },
}

/// How to run the push in `cmd` so that this guard can read it: the land
/// alone in its own call, in the foreground, after one `cd <repo> &&`.
fn readable_remedy(ctx: &Context, repo: Option<&Path>, cmd: &Simple) -> String {
    if !greenbelay_guard::land::is_land(cmd) {
        return "Push a branch by name, in its own command (`git push <remote> <ref>`); \
                this guard then reads what it publishes."
            .to_string();
    }
    // The program with any wrapper (`timeout`, `env`, `sudo`) peeled off:
    // the readable land runs bare.
    let program = cmd.program().unwrap_or("greengate");
    let cd = match repo.and_then(Path::to_str) {
        Some(dir) if !dir.contains('\'') => format!("cd '{dir}' && "),
        _ => String::new(),
    };
    let args = cmd.args().get(1..).unwrap_or_default();
    // A wait publishes nothing: it is read when it runs alone and unwrapped.
    // Never answer it with a land, which would publish.
    if let Some(at) = args
        .iter()
        .position(|w| w.text == "--wait" || w.text.starts_with("--wait="))
    {
        let path = match args[at].text.strip_prefix("--wait=") {
            Some(p) => Some(p),
            None => args.get(at + 1).map(|w| w.text.as_str()),
        }
        .filter(|p| {
            !p.is_empty() && !p.contains(['\'', '$', '`']) && !args.iter().any(|w| w.expanded)
        });
        let path = path.map_or("<receipt>".to_string(), |p| format!("'{p}'"));
        return format!(
            "This follows a detached land and publishes nothing; it is read when it runs alone \
             in its own call, with no wrapper and no other flag: `{program} land --wait {path}`."
        );
    }
    // The land is named exactly only when every word is one the readable
    // shape takes: a dropped flag (`--help`, an unknown one) would turn the
    // suggestion into a different command, maybe one that publishes.
    let mut flags: Vec<&str> = Vec::new();
    let mut exact = true;
    let mut words = args.iter();
    while let Some(w) = words.next() {
        if w.quoted || w.expanded {
            exact = false;
            break;
        }
        match w.text.as_str() {
            f @ ("--json" | "--detach" | "--force") => flags.push(f),
            "--tag" => match words.next().filter(|n| !n.quoted && !n.expanded) {
                Some(name) => {
                    flags.push("--tag");
                    flags.push(&name.text);
                }
                None => {
                    exact = false;
                    break;
                }
            },
            other if other.starts_with("--tag=") => flags.push(other),
            _ => {
                exact = false;
                break;
            }
        }
    }
    let tagged = flags.iter().any(|f| f.starts_with("--tag"));
    let detach = ctx.background && !tagged;
    if !exact {
        let mut remedy =
            "Run the land alone in its own call, in the foreground, after at most one \
                          `cd <dir> &&`, with no flag but `--json`, `--detach`, `--force` or \
                          `--tag <name>`; this guard then reads what it would push."
                .to_string();
        if detach {
            remedy.push_str(&format!(" {}", detached_note(program)));
        }
        return remedy;
    }
    if detach && !flags.contains(&"--detach") {
        flags.insert(0, "--detach");
    }
    let land = std::iter::once(program)
        .chain(std::iter::once("land"))
        .chain(flags.iter().copied())
        .collect::<Vec<_>>()
        .join(" ");
    let mut remedy = format!(
        "Run the land as its own call, in the foreground: `{cd}{land}`. \
         A command it was chained to goes in an earlier call, and the call's exit code is then the land's."
    );
    if flags.contains(&"--detach") {
        remedy.push_str(&format!(" {}", detached_note(program)));
    }
    remedy
}

/// What a detached land does, said wherever one is suggested.
fn detached_note(program: &str) -> String {
    format!(
        "A detached land exits at once and prints the `{program} land --wait <receipt>` \
         command that follows it; a long land is waited on that way, never in the background."
    )
}

/// Judge the push in `cmd`, whose clause runs in `cwd`.
pub fn judge_push(ctx: &Context, cmd: &Simple, stance: Stance) -> Judged {
    use greenbelay_guard::push_target::{self, Kind, Push};
    let (repo, targets) = match push_target::resolve_for(ctx, cmd) {
        Push::Resolved { repo, targets, .. } => (repo, targets),
        Push::DryRun => return Judged::Decline("dry-run"),
        Push::DeleteOnly => return Judged::Decline("delete-only"),
        // The gate refuses this land and names no push: nothing is published.
        Push::Refused(_) => return Judged::Decline("land-refused"),
        Push::Unresolvable { shape, repo } => {
            // Under `deny` an unreadable shape is held, so `--all` is not the
            // way around the gate; otherwise it is journalled and passes.
            return if stance == Stance::Deny {
                let Judged::Say { reason, excerpt } =
                    unknown(None, &format!("the push cannot be read: {shape}"))
                else {
                    unreachable!("unknown() always says")
                };
                Judged::Unreadable {
                    reason,
                    excerpt,
                    // A variable `cd` names the session's repository, not
                    // the one the land runs in: never print a `cd` to it.
                    remedy: readable_remedy(
                        ctx,
                        repo.as_deref()
                            .filter(|_| shape != push_target::VARIABLE_CD),
                        cmd,
                    ),
                }
            } else {
                Judged::Decline("unresolvable")
            };
        }
    };
    let Some(target) = targets.iter().find(|t| t.kind == Kind::Branch) else {
        return Judged::Decline("no-branch");
    };
    let pushed = target.src.as_str();
    // Commits some remote already has are not this push's work: seeding a
    // fork reaches here with no default branch on the fork, and used to ask
    // for a review of upstream's history.
    if git::nothing_new(&repo, pushed) {
        return Judged::Decline("nothing-new");
    }
    let merge_base = match default_base(&repo, &target.remote) {
        Some(base) => match git::stdout_in(&repo, &["merge-base", pushed, &base]) {
            Some(merge_base) => merge_base,
            None => {
                return unknown(
                    None,
                    &format!("`git merge-base {} {base}` failed", short(pushed)),
                )
            }
        },
        // No default branch is known locally. Only a remote that answers, now,
        // that it holds no ref at all is the first push to an empty repository,
        // judged against the empty tree; anything else stays unknown.
        None => match empty_remote_base(&repo, &target.remote) {
            Some(empty_tree) => empty_tree,
            None => {
                return unknown(
                    None,
                    &format!(
                    "no default branch of `{}` is known here (no {0}/HEAD, {0}/main or {0}/master)",
                    target.remote
                ),
                )
            }
        },
    };
    let Some(changed) = git::stdout_in(
        &repo,
        &["diff", "--name-only", &merge_base, pushed, "--", PLANS_PATH],
    ) else {
        return unknown(None, "`git diff` against the base failed");
    };
    if changed.trim().is_empty() {
        return Judged::Decline("no-plan");
    }
    let tree = match content_id(&repo, pushed) {
        Ok(t) => t,
        Err(why) => return unknown(None, &why),
    };
    let Some(name) = repo_name(&repo) else {
        return unknown(Some(&tree), "the repository has no name");
    };
    // The branch patch, computed once: a pass found here or below is filed
    // under it, and a miss by tree is looked up by it.
    let key = patch_key(&repo, &merge_base, pushed);
    let plans: Vec<String> = changed
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    // Said when the push is held: no earlier review could carry over.
    let unkeyed = key
        .as_ref()
        .err()
        .map(|why| format!(" No earlier review could carry over by patch: {why}."))
        .unwrap_or_default();
    let key = key.ok();
    let push = crate::provenance::Push {
        repo: &repo,
        name: &name,
        pushed,
        patch: key.as_ref().map(|k| k.patch.as_str()),
        plans: &plans,
        target,
    };
    let plans_excluded = format!(":(top,exclude){PLANS_PATH}/");
    let plan_only = match git::diff_quiet_in(
        &repo,
        &[
            "diff",
            "--quiet",
            "--no-ext-diff",
            "--no-textconv",
            "--no-relative",
            "--ignore-submodules=none",
            &merge_base,
            pushed,
            "--",
            ":(top)",
            &plans_excluded,
        ],
    ) {
        Ok(same) => same,
        // Not an answer: keep the profiles required, and say why.
        Err(why) => {
            note(
                "profiles-plan-only-unknown",
                "-",
                &name,
                &format!("tree={} {why}", short(&tree)),
            );
            false
        }
    };
    let gate = ProfileGate {
        repo: &repo,
        name: &name,
        tree: &tree,
        key: key.as_ref(),
        plans: &plans,
        pushed,
        merge_base: &merge_base,
        dst: &target.dst,
        transcript: ctx.transcript,
        stance,
        plan_only,
    };
    if let Some(Pass {
        verdict,
        prompt_rules,
        candidates,
    }) = remembered_pass(&name, &tree)
    {
        if let Some(k) = &key {
            remember_patch(
                &name,
                k,
                &tree,
                &verdict,
                Filing {
                    how: "tree",
                    refile: Refile::Missing,
                },
                &prompt_rules,
                &candidates,
            );
        }
        let profiles = match gate.hold(if verdict == "approve" {
            Implementation::Approved
        } else {
            Implementation::Otherwise
        }) {
            Ok(profiles) => profiles,
            Err(held) => return held,
        };
        let overruled = verdict == "overruled";
        provenance(
            &push,
            if overruled {
                Bound::Overruled
            } else {
                Bound::Reviewed
            },
            &tree,
            &profiles,
        );
        if !overruled {
            check_remembered_rules(&repo, &name, &tree, &prompt_rules);
            check_candidates(&name, &tree, &candidates);
        }
        return Judged::Decline(if overruled { "overruled" } else { "reviewed" });
    }
    if let Some((pass, old_tree, kind)) = key.as_ref().and_then(|k| remembered_patch(&name, k)) {
        let Pass {
            verdict,
            prompt_rules,
            candidates,
        } = pass;
        remember(
            &name,
            &tree,
            &verdict,
            &format!("{} {}", kind.how(), short(&old_tree)),
            &prompt_rules,
            &candidates,
        );
        let profiles = match gate.hold(if verdict == "approve" {
            Implementation::Approved
        } else {
            Implementation::Otherwise
        }) {
            Ok(profiles) => profiles,
            Err(held) => return held,
        };
        let overruled = verdict == "overruled";
        provenance(
            &push,
            if overruled {
                Bound::Overruled
            } else {
                Bound::ByPatch
            },
            &old_tree,
            &profiles,
        );
        if !overruled {
            check_remembered_rules(&repo, &name, &tree, &prompt_rules);
            check_candidates(&name, &tree, &candidates);
        }
        return Judged::Decline(match (overruled, kind) {
            (true, PatchMatch::Exact) => "overruled-by-patch",
            (true, PatchMatch::NotesMoved) => "overruled-by-patch-notes-moved",
            (true, PatchMatch::RecordsMoved) => "overruled-by-patch-records-moved",
            (false, PatchMatch::Exact) => "reviewed-by-patch",
            (false, PatchMatch::NotesMoved) => "reviewed-by-patch-notes-moved",
            (false, PatchMatch::RecordsMoved) => "reviewed-by-patch-records-moved",
        });
    }
    let Some(transcript) = ctx.transcript else {
        return unknown(Some(&tree), "the payload carried no transcript_path");
    };
    let reviews = match reviews(transcript) {
        Ok(r) => r,
        Err(e) => {
            return unknown(
                Some(&tree),
                &format!(
                    "the transcript {} could not be read: {e}",
                    transcript.display()
                ),
            )
        }
    };
    let mine: Vec<&Review> = reviews.iter().filter(|r| r.repo == name).collect();
    if let Some(latest) = mine.iter().rev().find(|r| r.sha == tree) {
        return match latest.verdict {
            Some(Verdict::Rework) | None => Judged::Say {
                reason: format!(
                    "the implementation review of {name} tree {} said {}, and no delta followed.",
                    short(&tree),
                    latest
                        .verdict
                        .map(Verdict::as_str)
                        .unwrap_or("no verdict this guard can read")
                ),
                excerpt: format!(
                    "tree={} review=rework verdict={}",
                    short(&tree),
                    latest.verdict.map(Verdict::as_str).unwrap_or("-")
                ),
            },
            Some(v) => {
                // Before any pass is filed: a held review must leave nothing
                // a later push could carry.
                if let Some(held) = check_drift(&repo, &name, &tree, pushed, latest, &mine) {
                    return held;
                }
                let prompt_rules = PromptRules::of_prompt(latest.rules_sha.as_deref());
                let candidates = &latest.candidates;
                remember(
                    &name,
                    &tree,
                    v.as_str(),
                    "transcript",
                    &prompt_rules,
                    candidates,
                );
                remember_branch(
                    &name,
                    None,
                    &target.dst,
                    &BranchPass {
                        head: pushed.to_string(),
                        base: merge_base.to_string(),
                        tree: tree.to_string(),
                    },
                );
                if let Some(k) = &key {
                    remember_patch(
                        &name,
                        k,
                        &tree,
                        v.as_str(),
                        Filing {
                            how: "transcript",
                            refile: Refile::All,
                        },
                        &prompt_rules,
                        candidates,
                    );
                }
                let profiles = match gate.hold(if v == Verdict::Approve {
                    Implementation::Approved
                } else {
                    Implementation::Otherwise
                }) {
                    Ok(profiles) => profiles,
                    Err(held) => return held,
                };
                provenance(&push, Bound::Reviewed, &tree, &profiles);
                check_remembered_rules(&repo, &name, &tree, &prompt_rules);
                check_candidates(&name, &tree, candidates);
                Judged::Decline("reviewed")
            }
        };
    }
    if let Some(older) = mine.last() {
        // The head that stale review read, when this branch's last pass
        // recorded it: a delta then reads only what changed since.
        let delta = reviewed_head(&name, None, &target.dst)
            .filter(|pass| pass.tree == older.sha)
            .map(|pass| {
                format!(
                    concat!(
                        " A delta reads only what changed: `",
                        greenbelay_guard::bin!(),
                        " review-brief --interdiff {}` (a profile seat adds `--profile <role>`)."
                    ),
                    short(&pass.head)
                )
            })
            .unwrap_or_default();
        // A Delta resumed on this very tree that did not count: say which.
        let dropped = dropped_in(transcript);
        let here: Vec<&Dropped> = dropped
            .iter()
            .filter(|d| {
                parse_blocks(crate::code_review::header(&d.message))
                    .iter()
                    .any(|(repo, sha)| *repo == name && *sha == tree)
            })
            .collect();
        let dropped = dropped_sentences(&here);
        return Judged::Say {
            reason: format!(
                "the implementation review of {name} read tree {}; this push carries tree {} (stale).{dropped}{unkeyed}{delta}",
                short(&older.sha),
                short(&tree)
            ),
            excerpt: format!("tree={} review=stale verdict=-", short(&tree)),
        };
    }
    if !crate::agents::carried(crate::agents::Need::ImplementationReview, &repo)
        && !std::env::current_dir().is_ok_and(|cwd| {
            crate::agents::carried(crate::agents::Need::ImplementationReview, &cwd)
        })
    {
        return Judged::Gap {
            reason: crate::agents::gap_line(crate::agents::Need::ImplementationReview),
            excerpt: format!("tree={} review=gap verdict=-", short(&tree)),
        };
    }
    Judged::Say {
        reason: format!(
            "no implementation review of {name} tree {} is in this session.{unkeyed}",
            short(&tree)
        ),
        excerpt: format!("tree={} review=missing verdict=-", short(&tree)),
    }
}

/// What the drift check did with a push, as `drift-checked` journals it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DriftOutcome {
    Passed,
    Held,
}

impl DriftOutcome {
    fn as_str(self) -> &'static str {
        match self {
            Self::Passed => "passed",
            Self::Held => "held",
        }
    }
}

/// Whether the pushed commit keeps a feature map: then its brief carried the
/// features block, and its review owes a drift line. A git error owes
/// nothing, so it never holds a push.
fn feature_map_in(repo: &Path, pushed: &str) -> bool {
    git::stdout_in(
        repo,
        &[
            "ls-tree",
            "--full-tree",
            "--name-only",
            pushed,
            "--",
            "features/",
        ],
    )
    .is_some_and(|listing| !listing.trim().is_empty())
}

/// The drift line an approving review owes in a repository with a feature
/// map (ADR-0099): journalled as `drift-checked`, and a missing one held
/// once per tree. When an earlier approving review of the same tree lacked
/// it too, the push passes with `drift=missing outcome=passed`, so a
/// reviewer on an older agent file costs one round, never a held push.
/// The hook runs once per push attempt, so a tree held twice journals
/// `outcome=held` twice: the recount reads one line per attempt.
fn check_drift(
    repo: &Path,
    name: &str,
    tree: &str,
    pushed: &str,
    latest: &Review,
    mine: &[&Review],
) -> Option<Judged> {
    if !feature_map_in(repo, pushed) {
        return None;
    }
    let drift_note = |drift: Option<DriftLine>, outcome: DriftOutcome| {
        let drift = drift.map_or_else(
            || "missing".to_owned(),
            |line| format!("{}/{}", line.findings, line.roots),
        );
        note(
            "drift-checked",
            "-",
            name,
            &format!(
                "tree={} drift={drift} outcome={}",
                short(tree),
                outcome.as_str()
            ),
        );
    };
    if latest.drift.is_some() {
        drift_note(latest.drift, DriftOutcome::Passed);
        return None;
    }
    let approving_misses = mine
        .iter()
        .filter(|r| {
            r.sha == tree
                && r.drift.is_none()
                && matches!(
                    r.verdict,
                    Some(Verdict::Approve | Verdict::ApproveWithChanges)
                )
        })
        .count();
    if approving_misses >= 2 {
        drift_note(None, DriftOutcome::Passed);
        return None;
    }
    drift_note(None, DriftOutcome::Held);
    Some(Judged::Say {
        reason: format!(
            "the implementation review of {name} tree {} has no Drift line, which a repository with a feature map owes.\n\
             Run the review again (a Delta is enough: its drift lines class the whole branch). Its result must carry a line such as `Drift: 0 findings, 0 root decisions`, \
             with the review's own counts in place of the zeros, then one `drift |` line per finding.\n\
             If the reviewer's agent file predates this check, install the current implementation-review.md from the skills repository first.",
            short(tree)
        ),
        excerpt: format!(
            "tree={} review=drift-missing verdict={}",
            short(tree),
            latest.verdict.map(Verdict::as_str).unwrap_or("-")
        ),
    })
}

/// The advise-only comparison of the rules a passing review read with the
/// rules now: journalled, never holding the push. `prompt_rules` is what the
/// pass remembered: `NotRecorded` (from before the line was stored) journals
/// `rules-unknown`; `Absent` and `Sha` are compared with `rules_sha` now.
fn check_remembered_rules(repo: &Path, name: &str, tree: &str, prompt_rules: &PromptRules) {
    let excerpt = match prompt_rules {
        PromptRules::NotRecorded => "review=rules-unknown",
        PromptRules::Absent => {
            crate::review_brief::rules_excerpt(None, &crate::review_brief::rules_sha(repo))
        }
        PromptRules::Sha(seen) => {
            crate::review_brief::rules_excerpt(Some(seen), &crate::review_brief::rules_sha(repo))
        }
    };
    note(
        "rules-checked",
        "-",
        name,
        &format!("tree={} {excerpt}", short(tree)),
    );
}

/// What a passing review did with the candidates greenspotter listed: one
/// `candidates-checked` note, and one ruling record per ruled candidate.
/// Never holds the push: a ruling that cannot be written is journalled.
fn check_candidates(name: &str, tree: &str, candidates: &Reviewed) {
    note(
        "candidates-checked",
        "-",
        name,
        &format!("tree={} {}", short(tree), candidates.excerpt()),
    );
    if let Err(why) = crate::candidates_block::append_rulings(name, tree, candidates) {
        note(
            "rulings-write-failed",
            "-",
            name,
            &format!("tree={} {why}", short(tree)),
        );
    }
}

/// Files the provenance record of a pass and journals what came of it. A
/// failure never changes the judgment.
fn provenance(
    push: &crate::provenance::Push,
    review: Bound,
    review_content: &str,
    profiles: &[ProfileVerdict],
) {
    use crate::provenance::Filing;
    match crate::provenance::file(push, review, review_content, profiles) {
        Filing::Deferred => note(
            "provenance-deferred",
            "-",
            push.name,
            "the preview has not stood",
        ),
        Filing::Written(file) => note(
            "provenance-written",
            "-",
            push.name,
            &file.display().to_string(),
        ),
        Filing::Kept(file) => note(
            "provenance-kept",
            "-",
            push.name,
            &file.display().to_string(),
        ),
        Filing::Failed(why) => note("provenance-write-failed", "-", push.name, &why),
    }
}

fn unknown(tree: Option<&str>, why: &str) -> Judged {
    Judged::Say {
        reason: format!("whether this push was reviewed cannot be told: {why}"),
        excerpt: format!(
            "tree={} review=unknown verdict=-",
            tree.map(short).unwrap_or("-")
        ),
    }
}

/// The remote's default branch as last fetched: `<remote>/HEAD`, else
/// `<remote>/main`, else `<remote>/master`. Never `HEAD`: with the pushed
/// commit as its own base every push would show no plan.
pub(crate) fn default_base(repo: &Path, remote: &str) -> Option<String> {
    [
        format!("refs/remotes/{remote}/HEAD"),
        format!("refs/remotes/{remote}/main"),
        format!("refs/remotes/{remote}/master"),
    ]
    .into_iter()
    .find(|r| {
        git::stdout_in(
            repo,
            &[
                "rev-parse",
                "--verify",
                "--quiet",
                "--end-of-options",
                &format!("{r}^{{commit}}"),
            ],
        )
        .is_some_and(|s| !s.is_empty())
    })
}

/// The empty tree's id, when `remote` itself answers that it holds no ref
/// (no branch, no tag): the base of a first push, since every file of the
/// branch is then new. One bounded `ls-remote`, asked only where the push
/// would otherwise be refused. `None` for anything else: a remote with any
/// ref, one that cannot be reached or times out, a credential it would
/// prompt for. A silent remote is never read as an empty one.
pub fn empty_remote_base(repo: &Path, remote: &str) -> Option<String> {
    let listing = greenbelay_guard::assertions::read_briefly(repo, &["ls-remote", "--", remote])?;
    if !listing.is_empty() {
        return None;
    }
    git::stdout_in(repo, &["hash-object", "-t", "tree", "/dev/null"]).filter(|id| !id.is_empty())
}

/// The rule's `confirm`, for a push: what to say, or why not.
pub fn confirm_push(ctx: &Context, cmd: &Simple, stance: Stance) -> Confirmed {
    let refused = greenbelay_guard::push_target::refusal_of(ctx, cmd);
    greenbelay_guard::push_target::lead_with_refusal(
        confirm_judged(judge_push(ctx, cmd, stance)),
        refused.as_ref(),
        "",
    )
}

fn confirm_judged(judged: Judged) -> Confirmed {
    match judged {
        Judged::Decline(why) => Confirmed::No(why),
        Judged::Say { reason, excerpt } => Confirmed::YesSaying {
            remedy: None,
            floor: None,
            ceiling: None,
            reason,
            excerpt,
        },
        Judged::Profiles { reason, excerpt } => Confirmed::YesSaying {
            remedy: Some(String::new()),
            floor: None,
            ceiling: None,
            reason,
            excerpt,
        },
        Judged::Unreadable {
            reason,
            excerpt,
            remedy,
        } => Confirmed::YesSaying {
            remedy: Some(remedy),
            floor: None,
            ceiling: None,
            reason,
            excerpt,
        },
        // Said at most as advice: the review cannot be had here, so refusing
        // the push would hold it for something nobody can supply.
        Judged::Gap { reason, excerpt } => Confirmed::YesSaying {
            remedy: Some(String::new()),
            floor: None,
            ceiling: Some(Stance::Advise),
            reason,
            excerpt,
        },
    }
}

// ---------------------------------------------------------------- the guards

/// Whether a path is inside the pass-file store, compared lexically (`.`
/// and `..` folded, no symlink followed) and, where the store exists, by
/// its canonical form too. Only the hook writes there.
pub fn guards_path(path: &Path) -> Option<Guard> {
    HOOK_ONLY_DIRS
        .iter()
        .find(|d| journal::dir().is_some_and(|dir| guards_store(path, &dir.join(d))))
        .map(|d| guard_of(d))
}

fn guards_store(path: &Path, store: &Path) -> bool {
    let here = lexical(path);
    if here.starts_with(lexical(store)) {
        return true;
    }
    if let Ok(real) = std::fs::canonicalize(store) {
        if here.starts_with(&real) {
            return true;
        }
        // The path's own existing ancestor, resolved.
        if let Some(parent) = here.parent() {
            if let Ok(real_parent) = std::fs::canonicalize(parent) {
                return real_parent.starts_with(&real);
            }
        }
    }
    false
}

/// A path with `.` and `..` folded lexically.
pub fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Programs whose operand naming the store is taken as a write. A reader
/// (`ls`, `cat`, `find`, `grep`, `stat`, …) is not on this list, so looking
/// at the record is allowed; the list is the Bash half of a best-effort
/// guard, since a parser cannot see inside `python -c` beyond its words.
const WRITERS: &[&str] = &[
    "rm", "mv", "cp", "tee", "touch", "install", "truncate", "ln", "chmod", "chown", "mkdir",
    "rmdir", "dd", "sed", "perl", "ruby", "node", "deno", "python", "python3", "sh", "bash", "zsh",
    "dash", "fish", "sudo", "xargs", "rsync", "tar", "unzip", "chezmoi", "git",
];

/// The first clause of a command that would WRITE into the store: a redirect
/// into it (`> …/by-tree/…`), or a program on [`WRITERS`] with a word naming
/// it. A read — `ls`, `cat`, `find` of the pass files — passes: the record is
/// there to be looked at. Returns the clause's span.
pub fn store_clause(
    parsed: &greenbelay_guard::shell::Parsed,
) -> Option<(std::ops::Range<usize>, Guard)> {
    parsed.clauses().iter().find_map(|cmd| {
        let writer = cmd
            .program()
            .map(|p| p.rsplit('/').next().unwrap_or(p))
            .is_some_and(|p| WRITERS.contains(&p) || p.starts_with("python"));
        let named = |word: &str| store_named(word).map(guard_of);
        let hit = cmd
            .redirects
            .iter()
            .filter(|(op, _)| op.contains('>'))
            .find_map(|(_, w)| named(&w.text))
            .or_else(|| {
                writer
                    .then(|| cmd.words.iter().find_map(|w| named(&w.text)))
                    .flatten()
            });
        hit.map(|guard| (cmd.at..cmd.end, guard))
    })
}

/// Whether a shell word names the store, spelled with either separator:
/// Windows writes the same directory with backslashes.
pub fn names_store(word: &str) -> bool {
    store_named(word).is_some()
}

/// The hook-only directory a shell word names, if any.
fn store_named(word: &str) -> Option<&'static str> {
    let word = word.replace('\\', "/");
    HOOK_ONLY_DIRS.iter().copied().find(|d| {
        word.contains(&format!("{DATA_DIR}/{d}/"))
            || word.contains(&format!("{DATA_DIR}/{d}")) && word.ends_with(d)
    })
}

/// The directories under the config dir that only the hook writes.
const HOOK_ONLY_DIRS: &[&str] = &[RULE_ID, "provenance", crate::push_browser_check::RULE_ID];

/// What a refusal of a write into a hook-only directory says: the rule it
/// is journalled under, why the directory is the hook's, and what to do
/// instead. Each store names its own remedy.
pub struct Guard {
    pub rule_id: &'static str,
    pub reason: &'static str,
    pub remedy: &'static str,
}

fn guard_of(dir: &str) -> Guard {
    if dir == crate::push_browser_check::RULE_ID {
        Guard {
            rule_id: crate::push_browser_check::RULE_ID,
            reason: GUARD_BROWSER_REASON,
            remedy: GUARD_BROWSER_REMEDY,
        }
    } else {
        Guard {
            rule_id: RULE_ID,
            reason: GUARD_REASON,
            remedy: GUARD_REMEDY,
        }
    }
}

pub const GUARD_REASON: &str =
    "files under ~/.claude/greenbelay/implementation-review/ and ~/.claude/greenbelay/provenance/ are written by the hook alone: the pass files from a completed review in this session's transcript or the person's Overrule, the provenance records from a push the hook passed.";
pub const GUARD_REMEDY: &str =
    "Run the review (worktree-task F4b) or ask the person; never write the record by hand.";
const GUARD_BROWSER_REASON: &str =
    "files under ~/.claude/greenbelay/push-browser-check/ are written by the hook alone: the pass files from a completed browser-check of the pushed tree in this session's transcript.";
const GUARD_BROWSER_REMEDY: &str = concat!(
    "Launch the `browser-check` agent with the line `",
    greenbelay_guard::bin!(),
    " tree-sha --block -C <repo> <rev>` prints in its brief; never write the record by hand."
);

// ---------------------------------------------------------------- the person

/// What a marked question names: the repository, the tree, and the code-review
/// profile when the marker carries `profile=<role>` (`None` is the
/// implementation review itself):
/// `[implementation-review <repo>@<sha64> profile=<role>]`, the repository
/// split from the tree at the last `@`.
pub fn marker(question: &str) -> Option<(String, String, Option<String>)> {
    let start = question.find(MARKER)? + MARKER.len();
    let end = start + question[start..].find(']')?;
    let inner = question[start..end].trim();
    let (named, profile) = match inner.rfind(PROFILE_KEY) {
        Some(at) => {
            let profile = inner[at + PROFILE_KEY.len()..].trim();
            if !crate::code_review::valid_profile(profile) {
                return None;
            }
            (inner[..at].trim(), Some(profile.to_string()))
        }
        None => (inner, None),
    };
    let at = named.rfind('@')?;
    let repo = named[..at].trim().to_string();
    let sha = named[at + 1..].trim().to_ascii_lowercase();
    (!repo.is_empty() && is_sha256(&sha)).then_some((repo, sha, profile))
}

fn asks_dir() -> Option<PathBuf> {
    Some(store()?.join("asks"))
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Before an `AskUserQuestion` runs: remember a marked question, and whether
/// it arrived pre-answered, so the answer can be trusted or not.
pub fn on_pre_ask(ask: &greenbelay_guard::payload::Ask) {
    let marked: Vec<(String, String, Option<String>)> =
        ask.questions.iter().filter_map(|q| marker(q)).collect();
    if marked.is_empty() || ask.tool_use_id.is_empty() || ask.tool_use_id.contains('/') {
        return;
    }
    let Some(d) = asks_dir() else { return };
    if private_dir(&d).is_none() {
        return;
    }
    let names: Vec<String> = marked
        .iter()
        .map(|(repo, sha, profile)| match profile {
            Some(profile) => format!("{repo}@{sha}{PROFILE_KEY}{profile}"),
            None => format!("{repo}@{sha}"),
        })
        .collect();
    let _ = greenbelay_guard::atomic::write_atomic(
        &d.join(&ask.tool_use_id),
        &format!(
            "{}\t{}\t{}\t{}\n",
            ask.session.replace(['\t', '\n'], " "),
            ask.prefilled,
            names.join(","),
            now_ms()
        ),
    );
    if ask.prefilled {
        note("prefilled", &ask.session, &marked[0].0, &names.join(","));
    }
}

/// After an `AskUserQuestion`: an `Overrule` of a `rework` this session's
/// transcript shows is remembered as a pass; anything else changes nothing.
/// Returns what the session must hear when an overrule bound nothing.
pub fn on_post_ask(ask: &greenbelay_guard::payload::Ask) -> Option<String> {
    if !ask.questions.iter().any(|q| marker(q).is_some()) {
        return None;
    }
    let recorded = asks_dir()
        .map(|d| d.join(&ask.tool_use_id))
        .filter(|_| !ask.tool_use_id.is_empty() && !ask.tool_use_id.contains('/'))
        .and_then(|p| {
            let t = std::fs::read_to_string(&p).ok();
            let _ = std::fs::remove_file(&p);
            t
        });
    let Some(recorded) = recorded else {
        note(
            "unrecorded",
            &ask.session,
            "-",
            "marked question with no PreToolUse record",
        );
        return None;
    };
    let f: Vec<&str> = recorded.trim_end().split('\t').collect();
    if f.len() != 4 || f[0] != ask.session || f[1] != "false" {
        return None;
    }
    let mut said: Vec<String> = Vec::new();
    for question in &ask.questions {
        let Some((repo, sha, profile)) = marker(question) else {
            continue;
        };
        let reviewed = match &profile {
            Some(profile) => format!("code review ({profile})"),
            None => "implementation review".to_string(),
        };
        let label = ask
            .answers
            .iter()
            .find(|(q, _)| q == question)
            .map(|(_, l)| l.as_str())
            .unwrap_or("");
        if label != OVERRULE {
            if !label.is_empty() {
                note(
                    "answered",
                    &ask.session,
                    &repo,
                    &format!("tree={} answer={}", short(&sha), label.to_ascii_lowercase()),
                );
            }
            continue;
        }
        let Some(transcript) = ask.transcript.as_deref() else {
            note(
                "unknown",
                &ask.session,
                &repo,
                &format!("tree={} overrule without a transcript", short(&sha)),
            );
            said.push(format!(
                "The answer Overrule bound NOTHING for {repo} tree {} ({reviewed}): the question's event carried no transcript, so the rework it overrules cannot be seen.",
                short(&sha)
            ));
            continue;
        };
        let reworked = match &profile {
            None => reviews(transcript)
                .map(|rs| {
                    rs.iter()
                        .rev()
                        .find(|r| r.repo == repo && r.sha == sha)
                        .is_some_and(|r| matches!(r.verdict, Some(Verdict::Rework) | None))
                })
                .unwrap_or(false),
            Some(profile) => profile_reviews(transcript)
                .map(|rs| {
                    rs.iter()
                        .rev()
                        .find(|r| r.repo == repo && r.sha == sha && r.profile == *profile)
                        .is_some_and(|r| matches!(r.verdict, Some(Verdict::Rework) | None))
                })
                .unwrap_or(false),
        };
        if !reworked {
            note(
                "unbound",
                &ask.session,
                &repo,
                &format!("tree={} overrule with no rework to overrule", short(&sha)),
            );
            said.push(format!(
                "The answer Overrule bound NOTHING for {repo} tree {} ({reviewed}): no completed {reviewed} of that tree said rework in this session.",
                short(&sha)
            ));
            continue;
        }
        match &profile {
            None => {
                remember(
                    &repo,
                    &sha,
                    "overruled",
                    "person",
                    &PromptRules::NotRecorded,
                    &Reviewed::not_recorded(),
                );
            }
            Some(profile) => {
                remember_profile(profile, &repo, &sha, "overruled", "person", &sha, None);
            }
        }
        note(
            "overruled",
            &ask.session,
            &repo,
            &format!("tree={} review=overruled verdict=rework", short(&sha)),
        );
    }
    (!said.is_empty()).then(|| said.join("\n\n"))
}

/// One journal line under the rule's id, for what happens away from a push.
pub(crate) fn note(outcome: &str, session: &str, repo: &str, excerpt: &str) {
    journal::record(&journal::Entry {
        rule: RULE_ID,
        stance: "-",
        outcome,
        session,
        repo,
        mode: "-",
        excerpt,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content_id::content_id_of;

    #[test]
    fn a_drift_line_is_read_at_line_start_with_digits_only() {
        let line = |findings, roots| Some(DriftLine { findings, roots });
        assert_eq!(
            drift_of("Verdict: approve\nDrift: 2 findings, 1 root decisions"),
            line(2, 1)
        );
        assert_eq!(
            drift_of("**Drift:** 0 findings, 0 root decisions"),
            line(0, 0)
        );
        assert_eq!(drift_of("- drift: 1 finding, 1 root decision"), line(1, 1));
        assert_eq!(
            drift_of("> `Drift: 3 findings, 2 root decisions`"),
            line(3, 2)
        );
        assert_eq!(drift_of("Drift: <n> findings, <k> root decisions"), None);
        assert_eq!(
            drift_of("The review printed no Drift: 1 findings, 1 root decisions line"),
            None
        );
        assert_eq!(drift_of("Drift: 1 findings"), None);
        assert_eq!(drift_of("Drift: -1 findings, 0 root decisions"), None);
        assert_eq!(drift_of("Drift: >2 findings, 0 root decisions"), None);
        assert_eq!(drift_of("drift | model-right | plan | f | r"), None);
        assert_eq!(drift_of("Verdict: approve"), None);
        assert_eq!(
            drift_of("Drift: 99999999999 findings, 1 root decisions"),
            None
        );
    }

    /// A real session's launch of an implementation reviewer, resumed twice
    /// with `SendMessage` (2026-10-08), anonymised.
    const RESUMED: &str = include_str!("../../../tests/fixtures/sendmessage-resume.jsonl");

    /// [`RESUMED`] with its 1-based line `n` rewritten by `edit`, or left
    /// out when `edit` returns false.
    fn resumed_with(n: usize, edit: impl Fn(&mut serde_json::Value) -> bool) -> String {
        RESUMED
            .lines()
            .enumerate()
            .filter_map(|(i, l)| {
                if i + 1 != n {
                    return Some(format!("{l}\n"));
                }
                let mut e: serde_json::Value = serde_json::from_str(l).unwrap();
                edit(&mut e).then(|| format!("{e}\n"))
            })
            .collect()
    }

    /// The last round's SendMessage, answered on line 8, notified on 9.
    const LAST_SEND: &str = "toolu_01F8YNLtnZnv9jejY83usBMY";

    #[test]
    fn the_resume_fixture_drops_no_round() {
        let (completed, dropped) = resumable_rounds(RESUMED.as_bytes(), AGENT);
        assert_eq!(completed.len(), 3);
        assert!(dropped.is_empty());
    }

    /// An answer that carries no field the scanner looks for (an empty or
    /// absent `toolUseResult`, an unknown one) still answers its send: the
    /// round is named as dropped, not lost (codex, f179).
    #[test]
    fn a_marker_free_answer_is_a_dropped_round() {
        let shapes: [fn(&mut serde_json::Value); 3] = [
            |e| e["toolUseResult"] = serde_json::json!({}),
            |e| {
                e.as_object_mut().unwrap().remove("toolUseResult");
            },
            |e| e["toolUseResult"] = serde_json::json!({"wakeToken": "x"}),
        ];
        for shape in shapes {
            let t = resumed_with(8, |e| {
                shape(e);
                e["message"]["content"][0]["content"] =
                    serde_json::json!([{"type": "text", "text": "ok"}]);
                true
            });
            assert!(
                !t.lines().nth(7).unwrap().contains("AgentId"),
                "fixture shape"
            );
            let (completed, dropped) = resumable_rounds(t.as_bytes(), AGENT);
            assert_eq!(completed.len(), 2, "the launch and the first round");
            assert_eq!(dropped.len(), 1);
            assert_eq!(dropped[0].id, LAST_SEND);
            assert_eq!(dropped[0].to, "aa339dbce3244a139");
            assert_eq!(dropped[0].why, crate::plan_review::DropReason::NotResumed);
        }
        // No answer at all: never a round, so nothing is named.
        let t = resumed_with(8, |_| false);
        assert!(resumable_rounds(t.as_bytes(), AGENT).1.is_empty());
    }

    #[test]
    fn a_round_with_no_notification_is_named_as_pending() {
        let t = resumed_with(9, |_| false);
        let (completed, dropped) = resumable_rounds(t.as_bytes(), AGENT);
        assert_eq!(completed.len(), 2);
        assert_eq!(dropped.len(), 1);
        assert_eq!(dropped[0].id, LAST_SEND);
        assert_eq!(
            dropped[0].why,
            crate::plan_review::DropReason::NoNotification
        );
    }

    #[test]
    fn dropped_sentences_name_the_last_three_on_one_line() {
        let round = |id: &str, to: &str| Dropped {
            id: id.to_string(),
            to: to.to_string(),
            message: String::new(),
            why: crate::plan_review::DropReason::NotResumed,
        };
        assert_eq!(dropped_sentences(&[]), "");
        let long = format!("{}é{}", "a".repeat(63), "b".repeat(10));
        let all = [
            round("toolu_first", "agent0"),
            round("toolu_2", "agent\nwith a newline"),
            round(&long, "agent2"),
            round("toolu_4", "agent3\u{1b}[31m"),
        ];
        let refs: Vec<&Dropped> = all.iter().collect();
        let said = dropped_sentences(&refs);
        assert!(
            said.starts_with(" 1 earlier resumed round is not shown. A resumed round"),
            "{said}"
        );
        assert!(
            said.ends_with(" For the last: a fresh launch on this tree counts."),
            "{said}"
        );
        assert!(!said.contains("toolu_first"), "{said}");
        assert!(!said.chars().any(char::is_control), "{said:?}");
        assert!(said.contains("agent\\nwith a newline"), "{said}");
        assert!(
            said.contains(&format!("SendMessage {}é to", "a".repeat(63))),
            "{said}"
        );
        let order: Vec<usize> = ["toolu_2", "aaaa", "toolu_4"]
            .iter()
            .map(|id| said.find(id).unwrap())
            .collect();
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{said}");
        assert_eq!(said.matches("A resumed round was not counted").count(), 3);
    }
    const LAUNCH_TREE: &str = "6066ad987edfbbb3a514b6d9247b126a77a316db2e1350c226ffd14593a0ba35";
    const ROUND_2: &str = "b196a592b3b76cb75155b14491291a45602ae66c6f20ef18e4413a34169556ab";
    const ROUND_3: &str = "85f71e67db10c7737c55b27a3c5753b2617c58dec0d58e7ebae5085898cc12d7";

    /// The known answers attest's SPEC quotes under "Content id". Changing
    /// one is changing the definition: every stored review and approval
    /// would stop matching.
    #[test]
    fn the_content_id_gives_the_spec_known_answers() {
        let o1 = "1".repeat(40);
        let o2 = "2".repeat(40);
        let id = |recs: &[String]| {
            content_id_of(
                &recs
                    .iter()
                    .map(|r| r.as_bytes().to_vec())
                    .collect::<Vec<_>>(),
            )
        };
        // no records: the sha256 of the empty string
        assert_eq!(
            id(&[]),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            id(&[format!("100644 blob {o1}\tREADME.md")]),
            "6f0214fffd79cb8eb5afb2283e46911f5f9022a25b3f339ae8a50a1ee223a0b2"
        );
        // every record under the top-level docs/plans/ is left out, a
        // symlink too; a near name and a nested docs/plans/ are kept
        let several = [
            format!("100644 blob {o1}\tREADME.md"),
            format!("100644 blob {o2}\tdocs/plans/a.md"),
            format!("100644 blob {o2}\tdocs/plans-old/a.md"),
            format!("120000 blob {o1}\tdocs/plans/link"),
            format!("100644 blob {o1}\tx/docs/plans/a.md"),
        ];
        let several_id = "0fca850e419d8a202129087fd90f00fe285c4b9cc63b42f4db6162e0a2b12eaf";
        assert_eq!(id(&several), several_id);
        // so a plan's existence does not count, unlike attest's canon(T)
        assert_eq!(
            id(&[several[0].clone(), several[2].clone(), several[4].clone()]),
            several_id
        );
        // a raw path with a newline: no quoting, no decoding
        assert_eq!(
            id(&[
                format!("100644 blob {o1}\tdocs/a\nb.md"),
                format!("100644 blob {o2}\tdocs/plans/c\nd.md"),
            ]),
            "88a9c5d4a7b3892be98a8492631b3c436954c2000a038b5d641bd054e76e19e0"
        );
    }

    /// One foreground launch of `agent` with `prompt`, completed with `result`,
    /// as two transcript lines.
    fn foreground(id: &str, agent: &str, prompt: &str, result: &str) -> String {
        let launch = serde_json::json!({
            "type": "assistant",
            "message": {"role": "assistant", "content": [{
                "type": "tool_use", "id": id, "name": "Agent",
                "input": {"subagent_type": agent, "description": "review", "prompt": prompt}
            }]}
        });
        let done = serde_json::json!({
            "type": "user",
            "toolUseResult": {"status": "completed", "agentType": agent, "agentId": format!("a-{id}")},
            "message": {"role": "user", "content": [{
                "type": "tool_result", "tool_use_id": id,
                "content": [{"type": "text", "text": result}]
            }]}
        });
        format!("{launch}\n{done}\n")
    }

    #[test]
    fn a_review_run_by_an_agent_of_the_session_counts_for_its_tree() {
        // A programme ticket agent runs its own implementation review and a
        // declared profile; both live in its side transcript, none in the
        // session's main transcript (2026-11-15: such pushes were refused).
        let root = std::env::temp_dir().join(format!("greenbelay-ir-side-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root); // a leftover of an earlier run, or none
        let tree = "a".repeat(64);
        let block = format!("<<<TREE repo=greenbelay sha={tree}>>>");
        let side = foreground(
            "toolu_ir",
            AGENT,
            &format!("{block}\nRound 1."),
            "Verdict: approve\n",
        ) + &foreground(
            "toolu_be",
            "code-review-backend",
            &format!("{block}\nRound 1.\nProfile: backend"),
            "Verdict: approve\n",
        );
        let write = |rel: &str, text: &str| {
            let file = root.join(rel);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, text).unwrap();
        };
        write("p/abc.jsonl", "");
        write("p/abc/subagents/a.jsonl", &side);
        write("p/xyz.jsonl", "");
        write("p/xyz-other/subagents/a.jsonl", &side);

        let main = root.join("p/abc.jsonl");
        let found = reviews(&main).unwrap();
        assert_eq!(found.len(), 1, "the side transcript's review is read");
        assert_eq!(
            (found[0].sha.as_str(), found[0].verdict),
            (tree.as_str(), Some(Verdict::Approve))
        );
        let profiles = profile_reviews(&main).unwrap();
        assert_eq!(
            profiles.len(),
            1,
            "the side transcript's profile review is read"
        );
        assert_eq!(
            (
                profiles[0].profile.as_str(),
                profiles[0].sha.as_str(),
                profiles[0].verdict
            ),
            ("backend", tree.as_str(), Some(Verdict::Approve))
        );

        // Another session's agents never count for this one.
        let other = root.join("p/xyz.jsonl");
        assert!(reviews(&other).unwrap().is_empty());
        assert!(profile_reviews(&other).unwrap().is_empty());

        // The main transcript is read last: a caller taking the last match
        // prefers its verdict over a side transcript's for the same tree.
        write(
            "p/abc.jsonl",
            &foreground(
                "toolu_main",
                AGENT,
                &format!("{block}\nRound 1."),
                "Verdict: rework\n",
            ),
        );
        let found = reviews(&main).unwrap();
        assert_eq!(
            found.iter().map(|r| r.verdict).collect::<Vec<_>>(),
            vec![Some(Verdict::Approve), Some(Verdict::Rework)]
        );

        // An unreadable main transcript is still an error.
        assert!(reviews(&root.join("p/missing.jsonl")).is_err());
        assert!(profile_reviews(&root.join("p/missing.jsonl")).is_err());
        let _ = std::fs::remove_dir_all(&root); // this test's scratch: best effort
    }

    #[test]
    fn across_agents_the_review_written_last_comes_last() {
        // Two agents of one session reviewed the same tree. File names are
        // agent ids, with no order in time: `b` approved first, `a` asked for
        // rework later. The rework must be the last match, whatever the names.
        let root = std::env::temp_dir().join(format!("greenbelay-ir-order-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root); // a leftover of an earlier run, or none
        let tree = "b".repeat(64);
        let prompt = format!("<<<TREE repo=greenbelay sha={tree}>>>\nRound 1.");
        let side = root.join("p/abc/subagents");
        std::fs::create_dir_all(&side).unwrap();
        std::fs::write(root.join("p/abc.jsonl"), "").unwrap();
        let write_at = |name: &str, result: &str, secs: u64| {
            let file = side.join(name);
            std::fs::write(
                &file,
                foreground(&format!("toolu_{name}"), AGENT, &prompt, result),
            )
            .unwrap();
            let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs);
            std::fs::File::options()
                .write(true)
                .open(&file)
                .unwrap()
                .set_modified(at)
                .unwrap();
        };
        let main = root.join("p/abc.jsonl");
        let last = |main: &Path| reviews(main).unwrap().last().and_then(|r| r.verdict);

        write_at("b.jsonl", "Verdict: approve\n", 1_000);
        write_at("a.jsonl", "Verdict: rework\n", 2_000);
        assert_eq!(last(&main), Some(Verdict::Rework), "the later write wins");

        // `b` approved, then went on writing: its file is now the newer one.
        // A write time is not a review time, so the rework is held anyway.
        write_at("b.jsonl", "Verdict: approve\n", 3_000);
        assert_eq!(
            last(&main),
            Some(Verdict::Rework),
            "a side rework outlasts a side approve of the same tree"
        );

        // The same agent's later round approves: that clears its own rework.
        let rounds = foreground("toolu_r1", AGENT, &prompt, "Verdict: rework\n")
            + &foreground("toolu_r2", AGENT, &prompt, "Verdict: approve\n");
        std::fs::write(side.join("a.jsonl"), rounds).unwrap();
        std::fs::remove_file(side.join("b.jsonl")).unwrap();
        assert_eq!(
            last(&main),
            Some(Verdict::Approve),
            "a delta approve in the same file clears it"
        );

        // One agent's rework of an earlier tree, then its approve of the fixed
        // tree: with no other agent's approve of the earlier tree, nothing is
        // held, so the newest review across trees is still the approve.
        let fixed = "c".repeat(64);
        let fixed_prompt = format!("<<<TREE repo=greenbelay sha={fixed}>>>\nRound 1.");
        let one_agent = foreground("toolu_t1", AGENT, &prompt, "Verdict: rework\n")
            + &foreground("toolu_t2", AGENT, &fixed_prompt, "Verdict: approve\n");
        std::fs::write(side.join("a.jsonl"), one_agent).unwrap();
        let found = reviews(&main).unwrap();
        assert_eq!(
            found
                .iter()
                .map(|r| (r.sha.as_str(), r.verdict))
                .collect::<Vec<_>>(),
            vec![
                (tree.as_str(), Some(Verdict::Rework)),
                (fixed.as_str(), Some(Verdict::Approve))
            ],
            "no row is appended after the fixed tree's approve"
        );
        let _ = std::fs::remove_dir_all(&root); // this test's scratch: best effort
    }

    fn reviews_of(text: &str) -> Vec<(String, Option<Verdict>)> {
        completed_agents_resumable(text.as_bytes(), AGENT)
            .into_iter()
            .flat_map(|c| {
                let v = verdict_of(&c.result);
                parse_blocks(&c.prompt)
                    .into_iter()
                    .map(move |(_, sha)| (sha, v))
            })
            .collect()
    }

    #[test]
    fn each_resumed_round_is_a_review_of_its_own_tree() {
        assert_eq!(
            reviews_of(RESUMED),
            vec![
                (LAUNCH_TREE.to_string(), Some(Verdict::ApproveWithChanges)),
                (ROUND_2.to_string(), Some(Verdict::Approve)),
                (ROUND_3.to_string(), Some(Verdict::Approve)),
            ],
            "the launch keeps its own verdict"
        );
    }

    #[test]
    fn the_shared_reader_counts_the_launch_alone() {
        // What the plain reader returns: a resume is not a launch.
        let launches = crate::plan_review::completed_agents(RESUMED.as_bytes(), AGENT);
        assert_eq!(launches.len(), 1);
        assert!(launches[0].prompt.contains(LAUNCH_TREE));
        assert_eq!(
            verdict_of(&launches[0].result),
            Some(Verdict::ApproveWithChanges),
            "the rounds' notifications do not overwrite the launch's"
        );
    }

    #[test]
    fn a_resume_of_an_agent_that_is_not_a_reviewer_does_not_count() {
        let other = RESUMED.replace(
            "\"subagent_type\":\"implementation-review\"",
            "\"subagent_type\":\"general-purpose\"",
        );
        assert!(reviews_of(&other).is_empty());
        // The message went to another agent than the one that resumed.
        let elsewhere = RESUMED.replace(
            "\"to\":\"aa339dbce3244a139\"",
            "\"to\":\"a0000000000000000\"",
        );
        assert_eq!(reviews_of(&elsewhere).len(), 1);
    }

    #[test]
    fn a_resumed_round_needs_its_own_agents_structured_notification() {
        // Another task's id on the round's notifications.
        let lines: Vec<String> = RESUMED
            .lines()
            .map(|l| {
                if l.contains("\"origin\":{\"kind\":\"task-notification\"") {
                    l.replace(
                        "<task-id>aa339dbce3244a139</task-id>",
                        "<task-id>a0000000000000000</task-id>",
                    )
                } else {
                    l.to_string()
                }
            })
            .collect();
        assert_eq!(reviews_of(&lines.join("\n")).len(), 1);

        // The round's notifications echoed in a tool result and typed by a
        // person: neither was queued by Claude Code.
        let forged: Vec<String> = RESUMED
            .lines()
            .map(|l| {
                if l.contains("\"origin\":{\"kind\":\"task-notification\"") {
                    l.replace(
                        "\"origin\":{\"kind\":\"task-notification\"",
                        "\"origin\":{\"kind\":\"human\"",
                    )
                } else {
                    l.to_string()
                }
            })
            .collect();
        assert_eq!(reviews_of(&forged.join("\n")).len(), 1);
    }

    #[test]
    fn a_block_round_trips_and_a_short_sha_does_not_bind() {
        let sha = "a".repeat(64);
        let b = block("greenbelay", &sha);
        assert_eq!(b, format!("<<<TREE repo=greenbelay sha={sha}>>>"));
        assert_eq!(
            parse_blocks(&format!("Round 1.\n{b}\nbrief")),
            vec![("greenbelay".to_string(), sha.clone())]
        );
        assert!(parse_blocks("<<<TREE repo=x sha=abc123>>>").is_empty());
        assert!(parse_blocks("<<<TREE sha=abc>>>").is_empty());
        assert!(parse_blocks(&format!("<<<TREE repo= sha={sha}>>>")).is_empty());
    }

    #[test]
    fn the_sha_is_lowercased() {
        let sha = "A".repeat(64);
        let got = parse_blocks(&block("r", &sha));
        assert_eq!(got[0].1, "a".repeat(64));
    }

    #[test]
    fn the_verdict_is_the_first_verdict_line() {
        assert_eq!(
            verdict_of("Verdict: approve\nFindings:"),
            Some(Verdict::Approve)
        );
        assert_eq!(
            verdict_of("**Verdict: approve-with-changes**\n"),
            Some(Verdict::ApproveWithChanges)
        );
        assert_eq!(
            verdict_of("preamble\nVerdict: rework"),
            Some(Verdict::Rework)
        );
        assert_eq!(verdict_of("no verdict here"), None);
        assert_eq!(verdict_of("Verdict: maybe"), None);
    }

    #[test]
    fn the_marker_splits_at_the_last_at_and_wants_64_hex() {
        let sha = "b".repeat(64);
        assert_eq!(
            marker(&format!("[implementation-review my@repo@{sha}] Overrule?")),
            Some(("my@repo".to_string(), sha.clone(), None))
        );
        assert_eq!(marker("[implementation-review repo@abc] x"), None);
        assert_eq!(marker(&format!("[implementation-review @{sha}]")), None);
        assert_eq!(marker("[preview a1] x"), None);
    }

    #[test]
    fn the_marker_names_a_profile_when_it_carries_one() {
        let sha = "c".repeat(64);
        assert_eq!(
            marker(&format!(
                "[implementation-review app@{sha} profile=backend] ?"
            )),
            Some(("app".to_string(), sha.clone(), Some("backend".to_string())))
        );
        assert_eq!(
            marker(&format!(
                "[implementation-review app@{sha} profile=lang:rust] ?"
            )),
            Some((
                "app".to_string(),
                sha.clone(),
                Some("lang:rust".to_string())
            ))
        );
        assert_eq!(
            marker(&format!(
                "[implementation-review app@{sha} profile=wizard] ?"
            )),
            None
        );
    }

    #[test]
    fn lexical_folds_dot_and_dotdot() {
        assert_eq!(lexical(Path::new("/a/b/../c/./d")), PathBuf::from("/a/c/d"));
    }

    #[test]
    fn a_read_of_the_store_passes_and_a_write_does_not() {
        use greenbelay_guard::shell::lex;
        let store = "~/.claude/greenbelay/implementation-review/by-tree/r/x.json";
        for read in [
            format!("ls {store}"),
            format!("cat {store} | head"),
            "find ~/.claude/greenbelay/implementation-review -type f".to_string(),
            format!("grep verdict {store}"),
        ] {
            assert!(store_clause(&lex(&read)).is_none(), "{read}");
        }
        for write in [
            format!("echo '{{}}' > {store}"),
            format!("printf x >> {store}"),
            format!("rm -f {store}"),
            format!("cp /tmp/x {store}"),
            format!("python3 -c 'open(\"{store}\",\"w\")'"),
            format!("tee {store} < /dev/null"),
            format!("cat x | sudo tee {store}"),
        ] {
            assert!(store_clause(&lex(&write)).is_some(), "{write}");
        }
    }

    #[test]
    fn a_word_names_the_store_by_its_directory() {
        assert!(names_store(
            "/Users/me/.claude/greenbelay/implementation-review/by-tree/r/x.json"
        ));
        assert!(names_store("~/.claude/greenbelay/implementation-review"));
        assert!(names_store(
            "C:\\Users\\me\\.claude\\greenbelay\\implementation-review\\by-tree\\r\\x.json"
        ));
        assert!(!names_store("~/.claude/greenbelay/journal.log"));
        assert!(!names_store("implementation-review"));
        // The outcome ledger lives beside the store, not in it.
        assert!(!names_store(
            "~/.claude/greenbelay/implementation-review-outcomes/outcomes.jsonl"
        ));
    }

    /// The notes key of a throwaway repository whose base commit holds
    /// `base` and whose branch commit holds `head` (path, content pairs).
    fn notes_key(tag: &str, base: &[(&str, &str)], head: &[(&str, &str)]) -> Option<String> {
        let dir = {
            // Tests run in parallel and two of them build the same scenario:
            // each call gets its own directory.
            static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let call = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            std::env::temp_dir().join(format!(
                "greenbelay-notes-{tag}-{}-{call}",
                std::process::id()
            ))
        };
        let _ = std::fs::remove_dir_all(&dir); // absent on a first run, which is fine
        std::fs::create_dir_all(&dir).unwrap();
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .args(args)
                .current_dir(&dir)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .output()
                .unwrap();
            assert!(out.status.success(), "git {args:?}: {out:?}");
            String::from_utf8(out.stdout).unwrap().trim().to_string()
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["config", "user.email", "t@example.com"]);
        git(&["config", "user.name", "t"]);
        let commit = |files: &[(&str, &str)]| {
            for (path, body) in files {
                std::fs::write(dir.join(path), body).unwrap();
            }
            git(&["add", "."]);
            git(&["commit", "-qm", "c"]);
            git(&["rev-parse", "HEAD"])
        };
        let (from, to) = (commit(base), commit(head));
        let key = notes_patch(&dir, &from, &to).unwrap();
        let _ = std::fs::remove_dir_all(&dir); // best effort: a temp dir
        key
    }

    const BASE: &str = "# Changelog\nintro\n## Unreleased\n## v1\n- old\n";
    const ENTRY: &str = "# Changelog\nintro\n## Unreleased\n- new\n## v1\n- old\n";

    fn reviewed_key() -> String {
        notes_key(
            "reviewed",
            &[("CHANGELOG.md", BASE), ("a.rs", "1\n")],
            &[("CHANGELOG.md", ENTRY), ("a.rs", "2\n")],
        )
        .expect("a changelog edit has a notes key")
    }

    #[test]
    fn moved_changelog_context_or_a_blank_line_keeps_the_notes_key() {
        let moved = notes_key(
            "moved",
            &[
                (
                    "CHANGELOG.md",
                    "# Changelog\nintro, longer\n## Unreleased\n## v2\n## v1\n- old\n",
                ),
                ("a.rs", "1\n"),
            ],
            &[
                (
                    "CHANGELOG.md",
                    "# Changelog\nintro, longer\n## Unreleased\n- new\n\n## v2\n## v1\n- old\n",
                ),
                ("a.rs", "2\n"),
            ],
        );
        assert_eq!(moved.as_deref(), Some(reviewed_key().as_str()));
        // An entry that landed under another heading, same text: carried,
        // as ADR-0059 accepts.
        let heading = notes_key(
            "heading",
            &[
                (
                    "CHANGELOG.md",
                    "# Changelog\nintro\n## Unreleased\n## v2\n## v1\n- old\n",
                ),
                ("a.rs", "1\n"),
            ],
            &[
                (
                    "CHANGELOG.md",
                    "# Changelog\nintro\n## Unreleased\n## v2\n- new\n## v1\n- old\n",
                ),
                ("a.rs", "2\n"),
            ],
        );
        assert_eq!(heading.as_deref(), Some(reviewed_key().as_str()));
    }

    #[test]
    fn an_edited_or_reordered_entry_a_removed_rule_or_a_code_change_changes_it() {
        let reviewed = reviewed_key();
        let edited = notes_key(
            "edited",
            &[("CHANGELOG.md", BASE), ("a.rs", "1\n")],
            &[
                (
                    "CHANGELOG.md",
                    "# Changelog\nintro\n## Unreleased\n- newer\n## v1\n- old\n",
                ),
                ("a.rs", "2\n"),
            ],
        );
        assert_ne!(edited.as_deref(), Some(reviewed.as_str()));
        let two = "# Changelog\n## Unreleased\n- a\n- b\n## v1\n";
        let swapped = "# Changelog\n## Unreleased\n- b\n- a\n## v1\n";
        let base = "# Changelog\n## Unreleased\n## v1\n";
        assert_ne!(
            notes_key(
                "order-a",
                &[("CHANGELOG.md", base)],
                &[("CHANGELOG.md", two)]
            ),
            notes_key(
                "order-b",
                &[("CHANGELOG.md", base)],
                &[("CHANGELOG.md", swapped)]
            ),
        );
        // A removed `---` line shows as `----`: content, not a file header.
        let ruled = "# Changelog\nintro\n## Unreleased\n---\n## v1\n- old\n";
        let unruled = "# Changelog\nintro\n## Unreleased\n- new\n## v1\n- old\n";
        let removed = notes_key(
            "rule",
            &[("CHANGELOG.md", ruled), ("a.rs", "1\n")],
            &[("CHANGELOG.md", unruled), ("a.rs", "2\n")],
        );
        assert_ne!(removed.as_deref(), Some(reviewed.as_str()));
        let code = notes_key(
            "code",
            &[("CHANGELOG.md", BASE), ("a.rs", "1\n")],
            &[("CHANGELOG.md", ENTRY), ("a.rs", "3\n")],
        );
        assert_ne!(code.as_deref(), Some(reviewed.as_str()));
    }

    #[test]
    fn a_changelog_git_calls_binary_still_hashes_its_lines() {
        let attrs = (".gitattributes", "CHANGELOG.md binary\n");
        let entry = notes_key(
            "bin-a",
            &[attrs, ("CHANGELOG.md", BASE)],
            &[attrs, ("CHANGELOG.md", ENTRY)],
        );
        let other = notes_key(
            "bin-b",
            &[attrs, ("CHANGELOG.md", BASE)],
            &[
                attrs,
                (
                    "CHANGELOG.md",
                    "# Changelog\nintro\n## Unreleased\n- other\n## v1\n- old\n",
                ),
            ],
        );
        assert!(entry.is_some());
        assert_ne!(entry, other);
    }

    #[test]
    fn an_untouched_changelog_has_no_notes_key() {
        assert_eq!(
            notes_key("none", &[("a.rs", "1\n")], &[("a.rs", "2\n")]),
            None
        );
    }

    /// The records key of a throwaway repository whose base commit holds
    /// `base` and whose branch commit holds `head`. A body starting
    /// `@link:` writes a symlink to the rest; `@exec:` an executable file.
    fn records_key(tag: &str, base: &[(&str, &str)], head: &[(&str, &str)]) -> Option<String> {
        let dir = {
            static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let call = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            std::env::temp_dir().join(format!(
                "greenbelay-records-{tag}-{}-{call}",
                std::process::id()
            ))
        };
        let _ = std::fs::remove_dir_all(&dir); // absent on a first run, which is fine
        std::fs::create_dir_all(&dir).unwrap();
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .args(args)
                .current_dir(&dir)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .output()
                .unwrap();
            assert!(out.status.success(), "git {args:?}: {out:?}");
            String::from_utf8(out.stdout).unwrap().trim().to_string()
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["config", "user.email", "t@example.com"]);
        git(&["config", "user.name", "t"]);
        let commit = |files: &[(&str, &str)]| {
            for (path, body) in files {
                let file = dir.join(path);
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                let _ = std::fs::remove_file(&file); // a symlink replaced by a file, or the reverse
                #[cfg(unix)]
                if let Some(target) = body.strip_prefix("@link:") {
                    std::os::unix::fs::symlink(target, &file).unwrap();
                    continue;
                }
                #[cfg(unix)]
                if let Some(text) = body.strip_prefix("@exec:") {
                    use std::os::unix::fs::PermissionsExt;
                    std::fs::write(&file, text).unwrap();
                    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755))
                        .unwrap();
                    continue;
                }
                std::fs::write(&file, body).unwrap();
            }
            git(&["add", "-A"]);
            git(&["commit", "-qm", "c", "--allow-empty"]);
            git(&["rev-parse", "HEAD"])
        };
        let (from, to) = (commit(base), commit(head));
        let key = records_patch(&dir, &from, &to).unwrap();
        let _ = std::fs::remove_dir_all(&dir); // best effort: a temp dir
        key
    }

    fn code_only() -> String {
        records_key("code", &[("a.rs", "1\n")], &[("a.rs", "2\n")])
            .expect("a code change has a records key")
    }

    #[test]
    fn records_under_docs_programmes_leave_the_records_key_unchanged() {
        let with_records = records_key(
            "records",
            &[("a.rs", "1\n"), ("docs/programmes/map.md", "old\n")],
            &[
                ("a.rs", "2\n"),
                ("docs/programmes/map.md", "new\n"),
                ("docs/programmes/follow-ups/t1.md", "# t1\n"),
                ("docs/plans/p.md", "plan\n"),
            ],
        );
        assert_eq!(with_records.as_deref(), Some(code_only().as_str()));
        let code = records_key("code-3", &[("a.rs", "1\n")], &[("a.rs", "3\n")]);
        assert_ne!(code.as_deref(), Some(code_only().as_str()));
    }

    #[test]
    fn a_branch_of_records_and_plans_only_has_no_records_key() {
        assert_eq!(
            records_key(
                "only-records",
                &[("a.rs", "1\n")],
                &[
                    ("docs/programmes/t1.md", "# t1\n"),
                    ("docs/plans/p.md", "plan\n"),
                ],
            ),
            None
        );
    }

    #[test]
    fn near_names_and_other_files_stay_in_the_records_key() {
        let code = code_only();
        for (tag, path) in [
            ("toml", "docs/programmes/map.toml"),
            ("near", "docs/programmes-old/t1.md"),
            ("nested", "x/docs/programmes/t1.md"),
        ] {
            let key = records_key(tag, &[("a.rs", "1\n")], &[("a.rs", "2\n"), (path, "x\n")]);
            assert!(key.is_some(), "{path}");
            assert_ne!(key.as_deref(), Some(code.as_str()), "{path}");
        }
    }

    #[test]
    fn root_instruction_files_are_rule_files_and_nested_ones_are_not() {
        for (path, expected) in [
            ("AGENTS.md", true),
            ("CLAUDE.md", true),
            ("GEMINI.md", true),
            (".adr.yaml", true),
            ("claude.md", true),
            ("CLAUDE.local.md", true),
            ("Agents.md", true),
            ("AGENTS.override.md", true),
            (".ADR.yaml", true),
            (".Claude/rules.md", true),
            ("docs/GEMINI.md", false),
            ("docs/claude.md", false),
            ("claude-notes.md", false),
            (".claudette/x.md", false),
            ("README.md", false),
        ] {
            for files in [RuleFiles::All, RuleFiles::OutsidePacks] {
                assert_eq!(files.covers(path.as_bytes()), expected, "{path}");
            }
        }
        assert!(RuleFiles::All.covers(b".ADR/packs/x.pack"));
        assert!(!RuleFiles::OutsidePacks.covers(b".ADR/packs/x.pack"));
    }

    #[test]
    fn root_instruction_files_in_any_case_move_both_fingerprints() {
        let dir =
            std::env::temp_dir().join(format!("greenbelay-rule-files-case-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir); // absent on a first run, which is fine
        std::fs::create_dir_all(&dir).unwrap();
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .args(args)
                .current_dir(&dir)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .output()
                .unwrap();
            assert!(out.status.success(), "git {args:?}: {out:?}");
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["config", "user.email", "t@example.com"]);
        git(&["config", "user.name", "t"]);
        // A developer's own ignore file must not drop CLAUDE.local.md.
        git(&["config", "core.excludesFile", "/dev/null"]);
        let commit = |path: &str| {
            std::fs::write(dir.join(path), "x\n").unwrap();
            git(&["add", "-A"]);
            git(&["commit", "-qm", path]);
        };
        let both = |rev: &str| {
            (
                rules_fingerprint(&dir, rev).unwrap(),
                rules_other_fingerprint(&dir, rev).unwrap(),
            )
        };
        commit("a.rs");
        for path in ["claude.md", "CLAUDE.local.md"] {
            commit(path);
            let (parent, child) = (both("HEAD~1"), both("HEAD"));
            assert_ne!(parent.0, child.0, "{path}");
            assert_ne!(parent.1, child.1, "{path}");
        }
        commit("README.md");
        assert_eq!(both("HEAD~1"), both("HEAD"));
        let _ = std::fs::remove_dir_all(&dir); // best effort: a temp dir
    }

    #[test]
    fn an_instruction_file_under_docs_programmes_gives_no_records_key() {
        for (tag, path) in [
            ("claude", "docs/programmes/CLAUDE.md"),
            ("agents", "docs/programmes/follow-ups/AGENTS.md"),
            ("gemini", "docs/programmes/GEMINI.md"),
            ("dot-claude", "docs/programmes/.claude/rules.md"),
            ("claude-lower", "docs/programmes/claude.md"),
            ("claude-local", "docs/programmes/CLAUDE.local.md"),
            ("agents-mixed", "docs/programmes/follow-ups/Agents.md"),
            ("agents-override", "docs/programmes/AGENTS.override.md"),
            ("dot-claude-mixed", "docs/programmes/.Claude/rules.md"),
        ] {
            assert_eq!(
                records_key(tag, &[("a.rs", "1\n")], &[("a.rs", "2\n"), (path, "x\n")]),
                None,
                "{path}"
            );
        }
    }

    #[test]
    fn near_instruction_names_under_docs_programmes_stay_records() {
        let code = code_only();
        for (tag, path) in [
            ("about-claude", "docs/programmes/about-claude.md"),
            ("subagents", "docs/programmes/subagents.md"),
        ] {
            let key = records_key(tag, &[("a.rs", "1\n")], &[("a.rs", "2\n"), (path, "x\n")]);
            assert_eq!(key.as_deref(), Some(code.as_str()), "{path}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_symlink_or_an_executable_under_docs_programmes_gives_no_records_key() {
        for (tag, body) in [("link", "@link:../../a.rs"), ("exec", "@exec:#!/bin/sh\n")] {
            assert_eq!(
                records_key(
                    tag,
                    &[("a.rs", "1\n")],
                    &[("a.rs", "2\n"), ("docs/programmes/t1.md", body)],
                ),
                None,
                "{tag}"
            );
        }
        // A record turned into a symlink: a type change, no key either.
        assert_eq!(
            records_key(
                "typechange",
                &[("a.rs", "1\n"), ("docs/programmes/t1.md", "# t1\n")],
                &[
                    ("a.rs", "2\n"),
                    ("docs/programmes/t1.md", "@link:../../a.rs")
                ],
            ),
            None
        );
    }

    /// A pointer whose own section does not declare this repository gives
    /// no declaration at that commit, so nothing can carry from it; once it
    /// does, the commit declares through it.
    #[test]
    fn declaration_at_needs_the_pointers_own_line_for_this_repository() {
        let dir =
            std::env::temp_dir().join(format!("greenbelay-declaration-at-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir); // absent on a first run, which is fine
        std::fs::create_dir_all(dir.join(PLANS_PATH)).unwrap();
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .args(args)
                .current_dir(&dir)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .output()
                .unwrap();
            assert!(out.status.success(), "git {args:?}: {out:?}");
            String::from_utf8(out.stdout).unwrap().trim().to_string()
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["config", "user.email", "t@example.com"]);
        git(&["config", "user.name", "t"]);
        std::fs::write(dir.join("README.md"), "x\n").unwrap();
        git(&["add", "."]);
        git(&["commit", "-qm", "base"]);
        let base = git(&["rev-parse", "HEAD"]);
        let plan = format!("{PLANS_PATH}/p.md");
        let commit_with = |section: &str| {
            std::fs::write(
                dir.join(&plan),
                format!(
                    "---\ncanonical: decisions:docs/plans/p.md\nstatus: active\n---\n# X\n\n## Code review\n\n{section}\n"
                ),
            )
            .unwrap();
            git(&["add", "."]);
            git(&["commit", "-qm", section]);
            git(&["rev-parse", "HEAD"])
        };
        let invalid = commit_with("- other: backend");
        let valid = commit_with("- app: backend");
        let plans = vec![plan.clone()];
        let gate = ProfileGate {
            repo: &dir,
            name: "app",
            tree: "",
            key: None,
            plans: &plans,
            pushed: &valid,
            merge_base: &base,
            dst: "refs/heads/x",
            transcript: None,
            stance: Stance::Deny,
            plan_only: false,
        };
        assert!(gate.declaration_at(&invalid).is_none());
        let declared = gate
            .declaration_at(&valid)
            .expect("a valid own line declares");
        assert_eq!(declared.profiles, vec!["backend".to_string()]);
        let _ = std::fs::remove_dir_all(&dir); // a temp dir left behind is harmless
    }

    /// Only the branch's own plan (its front-matter `branch:`) owes its
    /// reviews; with none naming the branch, every changed plan counts.
    #[test]
    fn only_the_branchs_own_plan_owes_its_reviews() {
        let dir = std::env::temp_dir().join(format!("greenbelay-own-plan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir); // absent on a first run, which is fine
        std::fs::create_dir_all(dir.join(PLANS_PATH)).unwrap();
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .args(args)
                .current_dir(&dir)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .output()
                .unwrap();
            assert!(out.status.success(), "git {args:?}: {out:?}");
            String::from_utf8(out.stdout).unwrap().trim().to_string()
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["config", "user.email", "t@example.com"]);
        git(&["config", "user.name", "t"]);
        std::fs::write(dir.join("README.md"), "x\n").unwrap();
        git(&["add", "."]);
        git(&["commit", "-qm", "base"]);
        let base = git(&["rev-parse", "HEAD"]);
        let plan_of = |branch: &str, line: &str| {
            format!("---\nbranch: {branch}\nstatus: active\n---\n# X\n\n## Code review\n\n- app: {line}\n")
        };
        let write = |name: &str, text: &str| {
            std::fs::write(dir.join(PLANS_PATH).join(name), text).unwrap();
        };
        write("own.md", &plan_of("\"prog/x\"", "none — markdown only"));
        write("other.md", &plan_of("prog/other", "backend"));
        write("also.md", &plan_of("prog/x", "unix"));
        write("padded.md", &plan_of("  prog/pad  ", "lang:rust"));
        write("empty.md", &plan_of("", "tui"));
        write(
            "nosection.md",
            "---\nbranch: prog/nosec\n---\n# X\n\nno section\n",
        );
        write(
            "pointer.md",
            "---\ncanonical: decisions:docs/plans/p.md\nbranch: prog/other\n---\n# P\n",
        );
        git(&["add", "."]);
        git(&["commit", "-qm", "plans"]);
        let pushed = git(&["rev-parse", "HEAD"]);
        let own = format!("{PLANS_PATH}/own.md");
        let other = format!("{PLANS_PATH}/other.md");
        let also = format!("{PLANS_PATH}/also.md");
        let gate = |dst: &'static str, plans: &[String]| {
            let plans = plans.to_vec();
            let gate = ProfileGate {
                repo: &dir,
                name: "app",
                tree: "",
                key: None,
                plans: &plans,
                pushed: &pushed,
                merge_base: &base,
                dst,
                transcript: None,
                stance: Stance::Deny,
                plan_only: false,
            };
            gate.declaration().unwrap()
        };
        // The unrelated plan's profile is not owed; a quoted `branch:` matches.
        let declared = gate("refs/heads/prog/x", &[own.clone(), other.clone()]);
        assert!(declared.profiles.is_empty(), "{:?}", declared.profiles);
        // Every plan naming the branch counts.
        let declared = gate(
            "refs/heads/prog/x",
            &[own.clone(), also.clone(), other.clone()],
        );
        assert_eq!(declared.profiles, vec!["unix".to_string()]);
        // No plan names the branch: every changed plan counts, as before.
        let declared = gate("refs/heads/prog/none", &[own.clone(), other.clone()]);
        assert_eq!(declared.profiles, vec!["backend".to_string()]);
        // A dst outside refs/heads/ keeps every plan.
        let declared = gate("refs/tags/prog/x", &[own.clone(), other.clone()]);
        assert_eq!(declared.profiles, vec!["backend".to_string()]);
        // A padded `branch:` matches; an empty one, or none, is nobody's own.
        let padded = format!("{PLANS_PATH}/padded.md");
        let empty = format!("{PLANS_PATH}/empty.md");
        let declared = gate("refs/heads/prog/pad", &[padded.clone(), other.clone()]);
        assert_eq!(declared.profiles, vec!["lang:rust".to_string()]);
        let declared = gate("refs/heads/prog/x", &[empty, other.clone()]);
        assert_eq!(
            declared.profiles,
            vec!["tui".to_string(), "backend".to_string()]
        );
        // An own plan with no `## Code review` section owes nothing and
        // keeps the unrelated plan's profile out.
        let nosection = format!("{PLANS_PATH}/nosection.md");
        let declared = gate("refs/heads/prog/nosec", &[nosection, other.clone()]);
        assert!(declared.profiles.is_empty() && !declared.any_section);
        // A plan deleted on the branch does not widen the set.
        let declared = gate(
            "refs/heads/prog/x",
            &[own.clone(), format!("{PLANS_PATH}/gone.md"), other.clone()],
        );
        assert!(declared.profiles.is_empty());
        // The session carry reads through the same narrowing.
        // (it re-reads all seven plans changed since the base: without
        // narrowing, `pointer.md` would make it return `None`).
        let carried = gate_at(&dir, &base, &pushed);
        assert_eq!(carried.profiles, vec!["unix".to_string()]);
        let _ = std::fs::remove_dir_all(&dir); // a temp dir left behind is harmless
    }

    #[test]
    fn the_narrowing_note_names_only_the_skipped_plans() {
        let (a, b, c) = (
            "p/a.md".to_string(),
            "p/b.md".to_string(),
            "p/c.md".to_string(),
        );
        let texts = vec![
            (&a, String::new()),
            (&b, String::new()),
            (&c, String::new()),
        ];
        assert_eq!(
            narrowed_note(&texts, std::slice::from_ref(&a)).as_deref(),
            Some("p/b.md, p/c.md")
        );
        assert_eq!(narrowed_note(&texts, &[]), None);
        assert_eq!(
            narrowed_note(&texts, &[a.clone(), b.clone(), c.clone()]),
            None
        );
    }

    fn gate_at(dir: &Path, base: &str, pushed: &str) -> Declaration {
        let plans: Vec<String> = Vec::new();
        let gate = ProfileGate {
            repo: dir,
            name: "app",
            tree: "",
            key: None,
            plans: &plans,
            pushed,
            merge_base: base,
            dst: "refs/heads/prog/x",
            transcript: None,
            stance: Stance::Deny,
            plan_only: false,
        };
        gate.declaration_at(pushed).expect("declares")
    }

    #[test]
    fn a_reservation_push_owes_no_review_and_a_mixed_push_is_judged_on_its_branch() {
        use greenbelay_guard::rules::AgentTranscript;
        use greenbelay_guard::shell::lex;
        let dir =
            std::env::temp_dir().join(format!("greenbelay-ir-reserve-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir); // absent on a first run
        std::fs::create_dir_all(&dir).unwrap();
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .arg("-C")
                .arg(&dir)
                .args(args)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_SYSTEM", "/dev/null")
                .env("GIT_AUTHOR_NAME", "t")
                .env("GIT_AUTHOR_EMAIL", "t@t")
                .env("GIT_COMMITTER_NAME", "t")
                .env("GIT_COMMITTER_EMAIL", "t@t")
                .output()
                .unwrap();
            assert!(out.status.success(), "git {args:?}");
            String::from_utf8(out.stdout).unwrap().trim().to_string()
        };
        git(&["init", "-q", "-b", "main", "--template="]);
        git(&["remote", "add", "origin", "/nonexistent"]);
        let empty = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
        let root = git(&["commit-tree", empty, "-m", "reserve"]);
        git(&["commit", "-q", "--allow-empty", "-m", "work"]);
        let judge = |command: &str| {
            let parsed = lex(command);
            let context = Context {
                platform: None,
                cwd: &dir,
                parsed: &parsed,
                background: false,
                timeout_ms: None,
                tool_use_id: "",
                transcript: None,
                agent_transcript: AgentTranscript::Main,
                command,
                output: None,
                session: "",
                failed: false,
            };
            let cmd = greenbelay_guard::push_target::find(&parsed).expect("a push");
            judge_push(&context, cmd, Stance::Deny)
        };
        let dst = "refs/programmes/ids/x/amber-otter";
        match judge(&format!("git push origin {root}:{dst}")) {
            Judged::Decline(why) => assert_eq!(why, "no-branch"),
            _ => panic!("a reservation owes no review"),
        }
        // A branch beside it is still judged: it is not declined as "no-branch".
        let mixed = judge(&format!(
            "git push origin HEAD:refs/heads/feat/x {root}:{dst}"
        ));
        // Neither declined nor unreadable: before Kind::Reservation the
        // reservation refspec made the whole push unreadable.
        assert!(
            !matches!(mixed, Judged::Decline(_) | Judged::Unreadable { .. }),
            "a mixed push is judged on its branch"
        );
        let _ = std::fs::remove_dir_all(&dir); // a temp dir left behind is harmless
    }
}
