//! The features of the changed paths in an implementation-review brief
//! (decisions ADR-0093, the t05 authority table, t07's seat).
//!
//! greencrag owns the feature map (`features/*.md`) and answers
//! `greencrag.for/1` (which feature owns each path) and `greencrag.show/1` (one
//! feature in full). This module asks, once per brief, and renders a
//! `# Features for the changed paths` block. The map is optional input:
//! every greencrag failure degrades the block to one `unverifiable` line and
//! one stderr notice, and never fails the brief (unlike greentopo's).

use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::time::{Duration, Instant};

use greenbelay_guard::names::BIN;
use serde::Deserialize;

use crate::bounded_run::{no_program_on_path, run_spec, RunError, RunSpec};

/// The schema token of `greencrag for --json`.
pub const FOR_SCHEMA: &str = "greencrag.for/1";
/// The schema token of `greencrag show --json`.
pub const SHOW_SCHEMA: &str = "greencrag.show/1";
/// The directory that makes a repository's brief carry the block.
const FEATURES_DIR: &str = "features";
/// One deadline covers `for` and every `show`.
const DEADLINE: Duration = Duration::from_secs(10);
/// Features shown in full, in id order; the rest are ids only.
const MAX_FEATURES: usize = 8;
/// `unmapped:` lines shown; the rest are a count.
const MAX_UNMAPPED: usize = 20;
/// The block's size cap in tokens.
const MAX_TOKENS: usize = 2_000;
/// A token is this many bytes: greenbelay has no tokenizer, and the cap is a
/// guard, not a budget.
/// holds-until: a tokenizer is in the tree, or Phase 2's measure on real
/// briefs says bytes/4 is off by more than a quarter.
const BYTES_PER_TOKEN: usize = 4;
/// Paths under these prefixes have no feature by design: documents, the map
/// itself, and repository configuration, not product code, so `unmapped:`
/// does not count them (test code and [`CONFIG_FILES`] are excluded too).
/// holds-until: greencrag's `for` grows an ignore setting (then this moves there).
const EXCLUDED_PREFIXES: [&str; 10] = [
    "docs/",
    "changes/",
    ".adr/",
    "features/",
    ".github/",
    ".forgejo/",
    ".gitea/",
    ".circleci/",
    ".cargo/",
    ".claude/",
];
/// Build and repository configuration, manifests and lockfiles, excluded by
/// file name in any directory.
/// holds-until: greencrag's `for` grows an ignore setting (then this moves there).
const CONFIG_FILES: [&str; 25] = [
    "Makefile",
    ".gitlab-ci.yml",
    "greengate.conf",
    "greengate.pack",
    "AGENTS.md",
    "CLAUDE.md",
    "relais.toml",
    "greenlift.toml",
    "greenspotter.toml",
    "greenharness.toml",
    ".adr.yaml",
    ".gitignore",
    ".gitattributes",
    "rust-toolchain.toml",
    "Cargo.toml",
    "Cargo.lock",
    "package.json",
    "package-lock.json",
    "pnpm-lock.yaml",
    "pnpm-workspace.yaml",
    "yarn.lock",
    "go.mod",
    "go.sum",
    "pyproject.toml",
    "uv.lock",
];
/// Bytes of greencrag's stderr a notice keeps.
const NOTICE_CAUSE_BYTES: usize = 200;
/// Bytes of one greencrag answer that are read.
const ANSWER_CAP: usize = 1 << 20;
const STDERR_CAP: usize = 4096;
const PROGRAM: &str = "greencrag";

/// The lead: the t05 table, the authority order and the finding lines, as a
/// versioned copy of what the decisions say (`greencrag.for/1` and `.show/1`
/// are the schemas it was written against).
const LEAD: &str = "\
Each feature below is a file under features/ that owns code paths and states Rules and Scenarios. \
Class every changed path against its feature, and say so with the finding lines at the end of your result.\n\
\n\
Authority order: a governing ADR (`governed_by`), then the landed plan's feature delta, then the feature file, then the code. \
A git diff narrows where to look and never decides authority.\n\
\n\
| Situation | Class | You do |\n\
|---|---|---|\n\
| Code and feature file agree, or the plan's feature delta says the code follows it | aligned | nothing |\n\
| The code changes a feature's behaviour and the PR carries no feature delta | model-right | advise a feature delta |\n\
| A governing ADR disagrees with the feature file or the code | model-right or code-right: the side that disagrees with it | advise a fix to that side |\n\
| Neither side matches the plan or the ADR, or two authorities conflict | neither-right | rework: the PR is held until a plan or a feature delta settles it |\n\
| The code or the map cannot be read | unverifiable | rework: held, as neither-right |\n\
| A changed path no feature owns (`unmapped:`) | unmapped | advise a feature file |\n\
\n\
Redesign test: if the feature file were rewritten to match the code, would a Rule or Scenario the plan or an ADR still requires be lost? \
If yes the code is wrong; if no the feature file is.\n\
Only `neither-right` and `unverifiable` block; every other class advises.\n\
\n\
Finding lines, grouped by the one root decision that settles several findings: `Drift: <n> findings, <k> root decisions`, then one line each: \
`drift | <class> | <authority: ADR id, plan path or feature id> | <feature id or path> | <reason, one line>`.\n";

/// Why the feature map could not be read. A typed cause, so the notice, the
/// degraded line and the tests all speak of the same thing.
#[derive(Debug, PartialEq, Eq)]
pub enum Degrade {
    /// No `GREENBELAY_GREENCRAG`, and nothing named greencrag on PATH.
    NotInstalled,
    /// The program (the override, or what PATH holds) could not be run.
    Unrunnable { program: String, why: String },
    /// Exited non-zero (`None`: by a signal). `for` exits 0 for any answer, so
    /// this is a failure, never "no match".
    Exit { code: Option<i32>, stderr: String },
    /// The deadline passed and the child was killed.
    Timeout { secs: u64 },
    /// The deadline was already gone before a `show` started.
    Deadline,
    /// Git could not list the changed paths, so greencrag was never asked.
    Unlisted(String),
    /// Reading or writing the child's pipes failed.
    Io(String),
    /// The answer was not the JSON that was asked for.
    BadJson(String),
    /// The answer named a schema this reader does not know.
    UnknownSchema {
        found: String,
        expected: &'static str,
    },
}

/// One line of at most `cap` bytes: control characters become spaces, runs of
/// white space collapse, and the cut falls on a character boundary.
fn one_line(text: &str, cap: usize) -> String {
    let flat: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let flat = flat.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.len() <= cap {
        return flat;
    }
    let mut end = cap;
    while !flat.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &flat[..end])
}

impl Degrade {
    /// What went wrong, on one line, with no next step.
    pub fn cause(&self) -> String {
        match self {
            Degrade::NotInstalled => "greencrag is not installed".to_string(),
            Degrade::Unrunnable { program, why } => format!(
                "greencrag could not be run (`{}`): {}",
                one_line(program, NOTICE_CAUSE_BYTES),
                one_line(why, NOTICE_CAUSE_BYTES)
            ),
            Degrade::Exit { code, stderr } => {
                let how = match code {
                    Some(code) => format!("exited {code}"),
                    None => "was killed by a signal".to_string(),
                };
                if stderr.is_empty() {
                    format!("greencrag {how}")
                } else {
                    format!("greencrag {how}: {}", one_line(stderr, NOTICE_CAUSE_BYTES))
                }
            }
            Degrade::Timeout { secs } => format!("greencrag timed out after {secs} s"),
            Degrade::Deadline => "the deadline passed".to_string(),
            Degrade::Unlisted(why) => format!(
                "git could not list the changed paths: {}",
                one_line(why, NOTICE_CAUSE_BYTES)
            ),
            Degrade::Io(why) => format!(
                "greencrag's pipes failed: {}",
                one_line(why, NOTICE_CAUSE_BYTES)
            ),
            Degrade::BadJson(why) => format!(
                "greencrag printed output that is not the expected JSON: {}",
                one_line(why, NOTICE_CAUSE_BYTES)
            ),
            Degrade::UnknownSchema { found, expected } => format!(
                "greencrag printed schema `{}`, not `{expected}`",
                one_line(found, 64)
            ),
        }
    }

    /// The step that fixes it, for the program that was run.
    fn next_step(&self, program: &Program) -> String {
        // greencrag's `for` needs a path, and reads the map of the directory it runs in.
        let by_hand = format!("{} for --json -- README.md", program.shell_word());
        let rerun = format!("then rerun `{BIN} review-brief`.");
        match self {
            Degrade::NotInstalled => {
                format!("Put greencrag on PATH or set GREENBELAY_GREENCRAG=<path>, {rerun}")
            }
            Degrade::Unrunnable { .. } => match program {
                Program::Override(_) => format!(
                    "Set GREENBELAY_GREENCRAG to a runnable greencrag, or unset it to use the one on PATH, {rerun}"
                ),
                Program::OnPath => format!(
                    "Fix the greencrag on PATH or set GREENBELAY_GREENCRAG to a runnable one, {rerun}"
                ),
            },
            Degrade::Exit { code, stderr } if code.is_none() || stderr.is_empty() => format!(
                "Run `{by_hand}` from the repository root to see why it failed, {rerun}"
            ),
            Degrade::Exit { .. } => format!("Fix what greencrag reported, {rerun}"),
            Degrade::Timeout { secs } => format!(
                "Run `time {by_hand}` from the repository root to see where it stalls (no answer within {secs} s), {rerun}"
            ),
            Degrade::Deadline | Degrade::Unlisted(_) => format!("Rerun `{BIN} review-brief`."),
            Degrade::Io(_) => format!(
                "Rerun `{BIN} review-brief`; if the pipes fail again, run `{by_hand}` from the repository root."
            ),
            Degrade::BadJson(_) => match program {
                Program::Override(path) => format!(
                    "Check that GREENBELAY_GREENCRAG names greencrag and not another program (it is `{}`), {rerun}",
                    one_line(&path.to_string_lossy(), NOTICE_CAUSE_BYTES)
                ),
                Program::OnPath => format!(
                    "Check that the greencrag on PATH is greencrag and not another program, {rerun}"
                ),
            },
            Degrade::UnknownSchema { .. } => {
                format!("Upgrade whichever of greencrag and {BIN} is behind, {rerun}")
            }
        }
    }
}

/// Which greencrag is run: the one on PATH, or `GREENBELAY_GREENCRAG`'s.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Program {
    OnPath,
    Override(OsString),
}

impl Program {
    fn as_os_str(&self) -> &OsStr {
        match self {
            Program::OnPath => OsStr::new(PROGRAM),
            Program::Override(path) => path,
        }
    }

    /// The program as one word of a shell command a person can paste. A path
    /// that cannot be printed whole is named through its variable.
    fn shell_word(&self) -> String {
        let text = match self {
            Program::OnPath => return PROGRAM.to_string(),
            Program::Override(path) => path.to_str(),
        };
        match text {
            Some(text) if !text.chars().any(char::is_control) => {
                let plain = |c: char| c.is_ascii_alphanumeric() || "_./-".contains(c);
                if text.chars().all(plain) {
                    text.to_string()
                } else {
                    format!("'{}'", text.replace('\'', r"'\''"))
                }
            }
            _ => "\"$GREENBELAY_GREENCRAG\"".to_string(),
        }
    }
}

/// Whether the feature map was read.
#[derive(Debug, PartialEq, Eq)]
pub enum MapState {
    Ok,
    Unverifiable(Degrade),
}

/// The block for the brief and the one stderr notice that goes with it.
#[derive(Debug, PartialEq, Eq)]
pub struct FeaturesBlock {
    pub text: String,
    pub notice: Option<String>,
    pub state: MapState,
}

/// The block is built only for a repository that has a `features/` directory.
pub fn applies(repo: &Path) -> bool {
    repo.join(FEATURES_DIR).is_dir()
}

/// The greencrag program to run: `GREENBELAY_GREENCRAG` wins over PATH, and an
/// override that cannot be run is a failure, not "not installed".
fn program() -> Result<Program, Degrade> {
    match std::env::var_os(greenbelay_guard::env_var!("GREENCRAG")).filter(|p| !p.is_empty()) {
        Some(program) => Ok(Program::Override(program)),
        None if no_program_on_path(PROGRAM) => Err(Degrade::NotInstalled),
        None => Ok(Program::OnPath),
    }
}

// greencrag's documents, as greenbelay reads them: its own types, unknown
// fields ignored, so a greencrag that adds a field does not break the brief.

#[derive(Deserialize)]
struct Envelope {
    schema: String,
}

#[derive(Deserialize)]
struct ForV1 {
    #[serde(default)]
    features: Vec<ForFeature>,
    #[serde(default)]
    unmatched_paths: Vec<String>,
    #[serde(default)]
    skipped: Vec<serde_json::Value>,
}

#[derive(Deserialize)]
struct ForFeature {
    id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    file: String,
    #[serde(default)]
    matched_code: Vec<String>,
}

#[derive(Deserialize)]
struct ShowV1 {
    #[serde(default)]
    governed_by: Vec<String>,
    #[serde(default)]
    scenarios: Vec<ShowScenario>,
    #[serde(default)]
    rules: Vec<ShowRule>,
}

#[derive(Deserialize)]
struct ShowScenario {
    name: String,
}

#[derive(Deserialize)]
struct ShowRule {
    n: u64,
    text: String,
}

/// What greencrag said about the changed paths, before it is laid out.
struct Fetched {
    features: Vec<(ForFeature, Result<ShowV1, Degrade>)>,
    /// `for`'s features past [`MAX_FEATURES`]: never asked about.
    beyond: Vec<ForFeature>,
    unmatched: Vec<String>,
    skipped: Vec<String>,
}

/// Parses a greencrag answer: the `{schema}` envelope first, then the typed
/// document.
fn parse<T: for<'de> Deserialize<'de>>(bytes: &[u8], schema: &'static str) -> Result<T, Degrade> {
    let envelope: Envelope =
        serde_json::from_slice(bytes).map_err(|e| Degrade::BadJson(e.to_string()))?;
    if envelope.schema != schema {
        return Err(Degrade::UnknownSchema {
            found: envelope.schema,
            expected: schema,
        });
    }
    serde_json::from_slice(bytes).map_err(|e| Degrade::BadJson(e.to_string()))
}

/// One greencrag call under the shared deadline: its stdout, or why not.
fn call(
    program: &OsStr,
    repo: &Path,
    args: &[&str],
    stdin: Option<&[u8]>,
    deadline: Instant,
    limit: Duration,
) -> Result<Vec<u8>, Degrade> {
    if Instant::now() >= deadline {
        return Err(Degrade::Deadline);
    }
    let spec = RunSpec {
        program,
        name: PROGRAM,
        dir: repo,
        args,
        envs: &[("NO_COLOR", "1")],
        stdin,
        own_group: true,
        stdout_cap: ANSWER_CAP,
        stderr_cap: STDERR_CAP,
    };
    let answer = run_spec(&spec, deadline, limit).map_err(|why| match why {
        RunError::Spawn { error, .. } => Degrade::Unrunnable {
            program: program.to_string_lossy().into_owned(),
            why: error.to_string(),
        },
        RunError::Timeout { secs, .. } => Degrade::Timeout { secs },
        RunError::Io { what, .. } => Degrade::Io(what),
    })?;
    if !answer.status.success() {
        return Err(Degrade::Exit {
            code: answer.status.code(),
            stderr: answer.stderr.lines().next().unwrap_or_default().to_string(),
        });
    }
    Ok(answer.stdout)
}

/// `for` over the changed paths (NUL-separated on stdin: nothing in argv can
/// read as a flag), then `show` for each of the first [`MAX_FEATURES`].
fn fetch(
    program: &OsStr,
    repo: &Path,
    paths: &[Vec<u8>],
    deadline: Instant,
    limit: Duration,
) -> Result<Fetched, Degrade> {
    let root = repo.to_string_lossy();
    let mut stdin = Vec::new();
    for path in paths {
        stdin.extend_from_slice(path);
        stdin.push(0);
    }
    let printed = call(
        program,
        repo,
        &["for", "--json", "-z", "--stdin", "-C", &root],
        Some(&stdin),
        deadline,
        limit,
    )?;
    let mut mapped: ForV1 = parse(&printed, FOR_SCHEMA)?;
    let beyond = mapped
        .features
        .split_off(mapped.features.len().min(MAX_FEATURES));
    let mut features = Vec::with_capacity(mapped.features.len());
    for feature in mapped.features {
        let shown = call(
            program,
            repo,
            &["show", "--json", "-C", &root, "--", &feature.id],
            None,
            deadline,
            limit,
        )
        .and_then(|bytes| parse::<ShowV1>(&bytes, SHOW_SCHEMA));
        features.push((feature, shown));
    }
    let skipped = mapped
        .skipped
        .iter()
        .map(|row| match row {
            serde_json::Value::String(text) => text.clone(),
            other => {
                let field = |name: &str| other.get(name).and_then(serde_json::Value::as_str);
                match (field("file").or_else(|| field("path")), field("reason")) {
                    (Some(file), Some(reason)) => format!("{file}: {reason}"),
                    _ => other.to_string(),
                }
            }
        })
        .collect();
    Ok(Fetched {
        features,
        beyond,
        unmatched: mapped.unmatched_paths,
        skipped,
    })
}

/// A path no feature owns by design: a document or repository configuration
/// (an [`EXCLUDED_PREFIXES`] prefix or a [`CONFIG_FILES`] name) or test code
/// ([`is_test_path`]). None is product code, and a feature map maps only
/// product code, so `unmapped:` lists none; the closing line counts them as
/// `excluded`.
fn is_excluded(path: &str) -> bool {
    EXCLUDED_PREFIXES
        .iter()
        .any(|prefix| path.starts_with(prefix))
        || path
            .rsplit('/')
            .next()
            .is_some_and(|file| CONFIG_FILES.contains(&file))
        || is_test_path(path)
}

/// Test code: a path with a `tests` directory among its segments, or a file
/// named `tests.rs`. The path is repository-relative with `/` separators, as
/// greencrag's `for` gives it. The decisions t10 pilot measure found three
/// test files listed as unmapped beside one product file (relais #755).
fn is_test_path(path: &str) -> bool {
    let (dirs, file) = path.rsplit_once('/').unwrap_or(("", path));
    file == "tests.rs" || dirs.split('/').any(|segment| segment == "tests")
}

fn tokens(text: &str) -> usize {
    text.len().div_ceil(BYTES_PER_TOKEN)
}

/// One feature in full: where it lives, what governs it, its Rules and the
/// names of its Scenarios.
fn detail(feature: &ForFeature, shown: &ShowV1) -> String {
    let mut out = format!(
        "## {} \u{2014} {}\n",
        one_line(&feature.id, 200),
        one_line(&feature.title, 200)
    );
    if !feature.file.is_empty() {
        out.push_str(&format!("file: {}\n", one_line(&feature.file, 200)));
    }
    if !feature.matched_code.is_empty() {
        let shown_code: Vec<String> = feature
            .matched_code
            .iter()
            .take(5)
            .map(|p| one_line(p, 200))
            .collect();
        let more = feature.matched_code.len().saturating_sub(5);
        out.push_str(&format!("matched: {}", shown_code.join(", ")));
        if more > 0 {
            out.push_str(&format!(" (+{more} more)"));
        }
        out.push('\n');
    }
    if shown.governed_by.is_empty() {
        out.push_str("governed_by: none\n");
    } else {
        let ids: Vec<String> = shown.governed_by.iter().map(|g| one_line(g, 100)).collect();
        out.push_str(&format!("governed_by: {}\n", ids.join(", ")));
    }
    if !shown.rules.is_empty() {
        out.push_str("Rules:\n");
        for rule in &shown.rules {
            out.push_str(&format!("- {}. {}\n", rule.n, one_line(&rule.text, 400)));
        }
    }
    if !shown.scenarios.is_empty() {
        out.push_str("Scenarios:\n");
        for scenario in &shown.scenarios {
            out.push_str(&format!("- {}\n", one_line(&scenario.name, 200)));
        }
    }
    out
}

fn id_line(feature: &ForFeature) -> String {
    format!(
        "- {} \u{2014} {}\n",
        one_line(&feature.id, 200),
        one_line(&feature.title, 200)
    )
}

/// The line that opens the block. `review-without-features` looks for it.
pub(crate) const HEADING: &str = "# Features for the changed paths";

fn closing(matched: usize, unmapped: usize, excluded: usize, state: &str) -> String {
    format!(
        "Matched {matched} features (cap {MAX_FEATURES}); unmapped {unmapped}; excluded {excluded}; feature map: {state}.\n"
    )
}

/// The block for what greencrag said. Pure: no process, no clock.
fn render(fetched: &Fetched) -> String {
    let mut out = format!("{HEADING}\n\n{LEAD}\n");
    let cap = MAX_TOKENS;
    let mut ids_only: Vec<&ForFeature> = Vec::new();
    let mut gaps = Vec::new();
    let mut full = true;
    for (feature, shown) in &fetched.features {
        match shown {
            Ok(shown) if full => {
                let text = detail(feature, shown);
                if tokens(&out) + tokens(&text) > cap {
                    full = false;
                    ids_only.push(feature);
                } else {
                    out.push_str(&text);
                    out.push('\n');
                }
            }
            Ok(_) => ids_only.push(feature),
            Err(why) => {
                gaps.push(format!(
                    "gap: `greencrag show {}` gave nothing ({}); read features/ by hand.\n",
                    one_line(&feature.id, 200),
                    why.cause()
                ));
                ids_only.push(feature);
            }
        }
    }
    ids_only.extend(fetched.beyond.iter());
    if !ids_only.is_empty() {
        out.push_str(&format!(
            "Ids only (past {MAX_FEATURES} features or {MAX_TOKENS} tokens, or `show` failed):\n"
        ));
        for feature in &ids_only {
            out.push_str(&id_line(feature));
        }
        for gap in &gaps {
            out.push_str(gap);
        }
        out.push('\n');
    }
    let (excluded, product): (Vec<&String>, Vec<&String>) =
        fetched.unmatched.iter().partition(|p| is_excluded(p));
    for path in product.iter().take(MAX_UNMAPPED) {
        out.push_str(&format!("unmapped: {}\n", one_line(path, 300)));
    }
    if product.len() > MAX_UNMAPPED {
        out.push_str(&format!(
            "unmapped: and {} more\n",
            product.len() - MAX_UNMAPPED
        ));
    }
    if !fetched.skipped.is_empty() {
        let skipped: Vec<String> = fetched.skipped.iter().map(|s| one_line(s, 200)).collect();
        out.push_str(&format!("skipped feature files: {}\n", skipped.join("; ")));
    }
    out.push_str(&closing(
        fetched.features.len() + fetched.beyond.len(),
        product.len(),
        excluded.len(),
        "ok",
    ));
    out
}

/// The block for a map that could not be read: the lead and one line.
fn render_degraded(why: &Degrade) -> String {
    format!(
        "{HEADING}\n\n{LEAD}\ndrift | unverifiable | none | all changed paths | {}\n{}",
        why.cause(),
        closing(0, 0, 0, &format!("unverifiable ({})", why.cause()))
    )
}

/// The block for the brief: `paths` are the changed paths as git printed
/// them, bytes and all. Never fails; a map that cannot be read is an
/// `unverifiable` block and a notice.
pub fn features(repo: &Path, paths: &[Vec<u8>]) -> FeaturesBlock {
    match program() {
        Ok(program) => features_with(&program, repo, paths, DEADLINE),
        Err(why) => degraded(why, &Program::OnPath),
    }
}

/// [`features`] over what listing the changed paths answered. A git error
/// still writes the block, degraded: a brief of a repository with a map never
/// lacks it.
pub(crate) fn features_of_listing(
    repo: &Path,
    listed: Result<&[Vec<u8>], String>,
) -> FeaturesBlock {
    match listed {
        Ok(paths) => features(repo, paths),
        Err(error) => {
            let notice = format!(
                "features block unverifiable: {}",
                one_line(&error, NOTICE_CAUSE_BYTES)
            );
            let why = Degrade::Unlisted(error);
            FeaturesBlock {
                text: render_degraded(&why),
                notice: Some(notice),
                state: MapState::Unverifiable(why),
            }
        }
    }
}

/// [`features`] with the program and the deadline given, so a test names both.
pub(crate) fn features_with(
    program: &Program,
    repo: &Path,
    paths: &[Vec<u8>],
    limit: Duration,
) -> FeaturesBlock {
    if paths.is_empty() {
        return FeaturesBlock {
            text: render(&Fetched {
                features: Vec::new(),
                beyond: Vec::new(),
                unmatched: Vec::new(),
                skipped: Vec::new(),
            }),
            notice: None,
            state: MapState::Ok,
        };
    }
    match fetch(
        program.as_os_str(),
        repo,
        paths,
        Instant::now() + limit,
        limit,
    ) {
        Ok(fetched) => FeaturesBlock {
            text: render(&fetched),
            notice: None,
            state: MapState::Ok,
        },
        Err(why) => degraded(why, program),
    }
}

/// The product paths among `paths` (as git printed them): what
/// [`is_excluded`] leaves. Documents, the map, configuration and test code are not product
/// code.
pub(crate) fn product_paths(paths: &[Vec<u8>]) -> Vec<Vec<u8>> {
    paths
        .iter()
        .filter(|path| !is_excluded(&String::from_utf8_lossy(path)))
        .cloned()
        .collect()
}

/// What greencrag's `for` said about a set of paths, for a count.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Owners {
    /// The ids of the features that own any of the paths, sorted.
    pub ids: Vec<String>,
    /// How many of the paths a feature owns (the rest are unmatched).
    pub owned: usize,
}

/// The features that own any of `paths`, asked of greencrag's `for` once,
/// under `limit`. No path is no feature, and no call. The push rule
/// `features-unsynced` (`crate::features_sync`) counts with it, on
/// [`product_paths`].
pub(crate) fn owners(repo: &Path, paths: &[Vec<u8>], limit: Duration) -> Result<Owners, Degrade> {
    if paths.is_empty() {
        return Ok(Owners::default());
    }
    owners_with(&program()?, repo, paths, limit)
}

/// [`owners`] with the program given, so a test names it.
pub(crate) fn owners_with(
    program: &Program,
    repo: &Path,
    paths: &[Vec<u8>],
    limit: Duration,
) -> Result<Owners, Degrade> {
    let root = repo.to_string_lossy();
    let mut stdin = Vec::new();
    for path in paths {
        stdin.extend_from_slice(path);
        stdin.push(0);
    }
    let printed = call(
        program.as_os_str(),
        repo,
        &["for", "--json", "-z", "--stdin", "-C", &root],
        Some(&stdin),
        Instant::now() + limit,
        limit,
    )?;
    let mapped: ForV1 = parse(&printed, FOR_SCHEMA)?;
    let mut ids: Vec<String> = mapped.features.into_iter().map(|f| f.id).collect();
    ids.sort();
    ids.dedup();
    let owned = if ids.is_empty() {
        0
    } else {
        paths.len().saturating_sub(mapped.unmatched_paths.len())
    };
    Ok(Owners { ids, owned })
}

fn degraded(why: Degrade, program: &Program) -> FeaturesBlock {
    FeaturesBlock {
        text: render_degraded(&why),
        notice: Some(format!(
            "the features block is unverifiable: {}. {}",
            why.cause(),
            why.next_step(program)
        )),
        state: MapState::Unverifiable(why),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feature(id: &str) -> ForFeature {
        ForFeature {
            id: id.to_string(),
            title: format!("Title of {id}"),
            file: format!("features/{id}.md"),
            matched_code: vec!["src/a.rs".to_string()],
        }
    }

    fn shown() -> ShowV1 {
        ShowV1 {
            governed_by: vec!["names.reveal-intent".to_string()],
            scenarios: vec![ShowScenario {
                name: "cli:x".to_string(),
            }],
            rules: vec![ShowRule {
                n: 1,
                text: "A rule.".to_string(),
            }],
        }
    }

    fn fetched(features: usize, unmatched: Vec<String>) -> Fetched {
        let all: Vec<ForFeature> = (0..features)
            .map(|n| feature(&format!("f{n:02}")))
            .collect();
        let mut head = all;
        let beyond = head.split_off(head.len().min(MAX_FEATURES));
        Fetched {
            features: head.into_iter().map(|f| (f, Ok(shown()))).collect(),
            beyond,
            unmatched,
            skipped: Vec::new(),
        }
    }

    #[test]
    fn a_feature_is_laid_out_with_its_governing_decisions_rules_and_scenarios() {
        let text = render(&fetched(1, Vec::new()));
        assert!(text.starts_with("# Features for the changed paths\n"));
        assert!(text.contains("## f00 \u{2014} Title of f00\n"), "{text}");
        assert!(
            text.contains("governed_by: names.reveal-intent\n"),
            "{text}"
        );
        assert!(text.contains("Rules:\n- 1. A rule.\n"), "{text}");
        assert!(text.contains("Scenarios:\n- cli:x\n"), "{text}");
        assert!(
            text.ends_with(
                "Matched 1 features (cap 8); unmapped 0; excluded 0; feature map: ok.\n"
            ),
            "{text}"
        );
    }

    #[test]
    fn past_eight_features_the_rest_are_ids_only() {
        let text = render(&fetched(11, Vec::new()));
        assert_eq!(text.matches("\n## f").count(), 8, "{text}");
        assert!(text.contains("Ids only"), "{text}");
        for id in ["f08", "f09", "f10"] {
            assert!(
                text.contains(&format!("- {id} \u{2014} Title of {id}\n")),
                "{text}"
            );
            assert!(!text.contains(&format!("## {id}")), "{text}");
        }
        assert!(text.contains("Matched 11 features (cap 8)"), "{text}");
    }

    #[test]
    fn past_the_token_cap_the_rest_are_ids_only() {
        let mut fetched_doc = fetched(3, Vec::new());
        fetched_doc.features[0].1.as_mut().unwrap().rules[0].text = "word ".repeat(100);
        fetched_doc.features[0]
            .1
            .as_mut()
            .unwrap()
            .rules
            .extend((2..40).map(|n| ShowRule {
                n,
                text: "x ".repeat(190),
            }));
        let text = render(&fetched_doc);
        assert!(tokens(&text) < MAX_TOKENS + 200, "{}", tokens(&text));
        assert!(text.contains("Ids only"), "{text}");
        assert!(text.contains("- f00 \u{2014} Title of f00\n"), "{text}");
        assert!(!text.contains("## f00"), "{text}");
    }

    #[test]
    fn unmapped_paths_are_capped_and_the_excluded_prefixes_are_counted_apart() {
        let mut unmatched: Vec<String> = (0..25).map(|n| format!("src/p{n:02}.rs")).collect();
        unmatched.extend(["docs/a.md", "changes/b.md", ".adr/c.md"].map(String::from));
        let text = render(&fetched(0, unmatched));
        assert_eq!(text.matches("\nunmapped: src/").count(), 20, "{text}");
        assert!(text.contains("unmapped: and 5 more\n"), "{text}");
        assert!(!text.contains("docs/a.md"), "{text}");
        assert!(
            text.contains("unmapped 25; excluded 3; feature map: ok."),
            "{text}"
        );
    }

    #[test]
    fn test_paths_are_counted_as_excluded_not_unmapped() {
        let unmatched = [
            "crates/relais/src/cli/mod.rs",
            "tests/a.rs",
            "crates/relais/tests/b.rs",
            "crates/relais/src/programme/tests.rs",
            "tests.rs",
            "src/contests/c.rs",
            "src/tests_util.rs",
            "testsuite/a.rs",
        ]
        .map(String::from)
        .to_vec();
        let text = render(&fetched(0, unmatched));
        let unmapped: Vec<&str> = text
            .lines()
            .filter_map(|line| line.strip_prefix("unmapped: "))
            .collect();
        assert_eq!(
            unmapped,
            [
                "crates/relais/src/cli/mod.rs",
                "src/contests/c.rs",
                "src/tests_util.rs",
                "testsuite/a.rs",
            ],
            "{text}"
        );
        assert!(
            text.contains("unmapped 4; excluded 4; feature map: ok."),
            "{text}"
        );
    }

    #[test]
    fn test_paths_past_the_unmapped_cap_are_all_counted_as_excluded() {
        let mut unmatched: Vec<String> = (0..30).map(|n| format!("tests/t{n:02}.rs")).collect();
        unmatched.push("src/lib.rs".to_string());
        let text = render(&fetched(0, unmatched));
        assert_eq!(text.matches("\nunmapped: ").count(), 1, "{text}");
        assert!(
            text.contains("unmapped 1; excluded 30; feature map: ok."),
            "{text}"
        );
    }

    #[test]
    fn documents_and_test_code_are_excluded_and_near_misses_are_not() {
        for (path, excluded) in [
            ("docs/a.md", true),
            ("tests/a.rs", true),
            ("a/tests/b.rs", true),
            ("a/b/tests/c/d.rs", true),
            ("a/tests.rs", true),
            ("tests.rs", true),
            ("tests", false),
            ("a/tests", false),
            ("src/tests_util.rs", false),
            ("src/contests/c.rs", false),
            ("testsuite/a.rs", false),
            ("src/lib.rs", false),
        ] {
            assert_eq!(is_excluded(path), excluded, "{path}");
        }
    }

    #[test]
    fn configuration_and_the_map_are_excluded_and_near_misses_are_not() {
        let unmatched = [
            "features/x.md",
            "Makefile",
            ".github/workflows/ci.yaml",
            "crates/a/Cargo.toml",
            "src/a.rs",
        ]
        .map(String::from)
        .to_vec();
        let text = render(&fetched(0, unmatched));
        assert_eq!(text.matches("\nunmapped: ").count(), 1, "{text}");
        assert!(text.contains("unmapped: src/a.rs\n"), "{text}");
        assert!(text.contains("unmapped 1; excluded 4;"), "{text}");
        for near in [
            "src/features/a.rs",
            "src/Makefile.rs",
            "src/cargo/x.rs",
            "a/.github/x.yaml",
            "featuresx/a.md",
        ] {
            assert!(!is_excluded(near), "{near}");
        }
    }

    #[test]
    fn a_failed_show_is_an_id_and_a_gap_line() {
        let mut fetched_doc = fetched(2, Vec::new());
        fetched_doc.features[1].1 = Err(Degrade::Timeout { secs: 10 });
        let text = render(&fetched_doc);
        assert!(text.contains("## f00"), "{text}");
        assert!(!text.contains("## f01"), "{text}");
        assert!(text.contains("- f01 \u{2014} Title of f01\n"), "{text}");
        assert!(text.contains("gap: `greencrag show f01`"), "{text}");
        assert!(text.contains("timed out after 10 s"), "{text}");
    }

    #[test]
    fn skipped_files_follow_the_paths() {
        let mut fetched_doc = fetched(0, Vec::new());
        fetched_doc.skipped = vec!["features/x.md: no front matter".to_string()];
        assert!(render(&fetched_doc)
            .contains("skipped feature files: features/x.md: no front matter\n"));
    }

    #[test]
    fn a_degraded_block_is_the_lead_and_one_line_with_a_notice() {
        let block = degraded(Degrade::NotInstalled, &Program::OnPath);
        assert!(block.text.contains(LEAD));
        assert_eq!(
            block
                .text
                .matches("drift | unverifiable | none | all changed paths |")
                .count(),
            1
        );
        assert!(block
            .text
            .contains("feature map: unverifiable (greencrag is not installed)."));
        let notice = block.notice.unwrap();
        assert_eq!(notice.lines().count(), 1);
        assert!(notice.contains("GREENBELAY_GREENCRAG=<path>"), "{notice}");
        assert!(notice.contains("rerun `"), "{notice}");
    }

    #[test]
    fn a_cause_is_one_line_cut_on_a_character_boundary() {
        let why = Degrade::Exit {
            code: Some(3),
            stderr: format!("bad\u{7}\n{}", "\u{e9}".repeat(300)),
        };
        let cause = why.cause();
        assert!(
            !cause.contains('\n') && !cause.contains('\u{7}'),
            "{cause:?}"
        );
        assert!(cause.starts_with("greencrag exited 3: bad "), "{cause}");
        assert!(cause.len() < 260, "{}", cause.len());
        assert_eq!(
            Degrade::Exit {
                code: None,
                stderr: String::new()
            }
            .cause(),
            "greencrag was killed by a signal"
        );
    }

    #[test]
    fn the_lead_names_what_blocks_and_the_finding_lines() {
        for needle in [
            "neither-right",
            "unverifiable",
            "Authority order",
            "Redesign test",
            "Drift: <n> findings, <k> root decisions",
            "drift | <class> | <authority",
        ] {
            assert!(LEAD.contains(needle), "{needle}");
        }
        assert!(tokens(LEAD) < 500, "{}", tokens(LEAD));
    }

    #[test]
    fn a_schema_other_than_the_one_asked_for_is_refused() {
        let bytes = br#"{"schema":"greencrag.for/2","features":[]}"#;
        assert_eq!(
            parse::<ForV1>(bytes, FOR_SCHEMA).err(),
            Some(Degrade::UnknownSchema {
                found: "greencrag.for/2".to_string(),
                expected: FOR_SCHEMA
            })
        );
        assert!(matches!(
            parse::<ForV1>(b"not json", FOR_SCHEMA),
            Err(Degrade::BadJson(_))
        ));
        let ok =
            br#"{"schema":"greencrag.for/1","future":1,"features":[],"unmatched_paths":["a"]}"#;
        assert_eq!(
            parse::<ForV1>(ok, FOR_SCHEMA).ok().unwrap().unmatched_paths,
            ["a"]
        );
    }

    #[test]
    fn no_changed_path_asks_greencrag_nothing() {
        let block = features_with(
            &overridden("/nonexistent/greencrag"),
            Path::new("."),
            &[],
            Duration::from_secs(1),
        );
        assert_eq!(block.state, MapState::Ok);
        assert!(block.notice.is_none());
    }

    fn every_cause() -> [Degrade; 8] {
        [
            Degrade::NotInstalled,
            Degrade::Unrunnable {
                program: "greencrag".into(),
                why: "denied".into(),
            },
            Degrade::Exit {
                code: Some(1),
                stderr: "boom".into(),
            },
            Degrade::Timeout { secs: 7 },
            Degrade::Deadline,
            Degrade::Io("broke".into()),
            Degrade::BadJson("nope".into()),
            Degrade::UnknownSchema {
                found: "x/9".into(),
                expected: FOR_SCHEMA,
            },
        ]
    }

    fn rerun() -> String {
        format!("then rerun `{BIN} review-brief`.")
    }

    fn overridden(path: &str) -> Program {
        Program::Override(OsString::from(path))
    }

    #[test]
    fn not_installed_advises_installing_it() {
        assert_eq!(
            Degrade::NotInstalled.next_step(&Program::OnPath),
            format!(
                "Put greencrag on PATH or set GREENBELAY_GREENCRAG=<path>, {}",
                rerun()
            )
        );
    }

    #[test]
    fn unrunnable_advises_by_where_the_program_came_from() {
        assert_eq!(
            every_cause()[1].next_step(&Program::OnPath),
            format!(
                "Fix the greencrag on PATH or set GREENBELAY_GREENCRAG to a runnable one, {}",
                rerun()
            )
        );
        // An override spelled like the program is still an override.
        assert_eq!(
            every_cause()[1].next_step(&overridden("greencrag")),
            format!(
                "Set GREENBELAY_GREENCRAG to a runnable greencrag, or unset it to use the one on PATH, {}",
                rerun()
            )
        );
    }

    #[test]
    fn a_failing_exit_that_said_why_advises_fixing_it() {
        assert_eq!(
            every_cause()[2].next_step(&Program::OnPath),
            format!("Fix what greencrag reported, {}", rerun())
        );
    }

    #[test]
    fn a_silent_exit_or_a_signal_death_advises_a_run_by_hand() {
        let expected = format!(
            "Run `greencrag for --json -- README.md` from the repository root to see why it failed, {}",
            rerun()
        );
        for (code, stderr) in [(Some(1), ""), (None, "boom")] {
            let why = Degrade::Exit {
                code,
                stderr: stderr.to_string(),
            };
            assert_eq!(why.next_step(&Program::OnPath), expected);
        }
    }

    #[test]
    fn a_timeout_names_its_seconds_and_the_program_that_was_run() {
        assert_eq!(
            Degrade::Timeout { secs: 7 }.next_step(&overridden("/a b/crag")),
            format!(
                "Run `time '/a b/crag' for --json -- README.md` from the repository root to see where it stalls (no answer within 7 s), {}",
                rerun()
            )
        );
    }

    #[test]
    fn a_path_is_one_shell_word_that_can_be_pasted() {
        assert_eq!(overridden("/x/crag-1.0").shell_word(), "/x/crag-1.0");
        assert_eq!(overridden("/it's;$x").shell_word(), r"'/it'\''s;$x'");
        assert_eq!(
            overridden("/a\nb").shell_word(),
            "\"$GREENBELAY_GREENCRAG\""
        );
        let long = format!("/{}", "a".repeat(300));
        assert_eq!(overridden(&long).shell_word(), long);
    }

    #[test]
    fn a_gone_deadline_advises_a_rerun() {
        assert_eq!(
            Degrade::Deadline.next_step(&Program::OnPath),
            format!("Rerun `{BIN} review-brief`.")
        );
    }

    #[test]
    fn failed_pipes_advise_a_rerun_then_a_run_by_hand() {
        assert_eq!(
            Degrade::Io("broke".into()).next_step(&Program::OnPath),
            format!(
                "Rerun `{BIN} review-brief`; if the pipes fail again, run `greencrag for --json -- README.md` from the repository root."
            )
        );
    }

    #[test]
    fn bad_json_advises_checking_which_program_answered() {
        assert_eq!(
            every_cause()[6].next_step(&Program::OnPath),
            format!(
                "Check that the greencrag on PATH is greencrag and not another program, {}",
                rerun()
            )
        );
        assert_eq!(
            every_cause()[6].next_step(&overridden("/x/crag")),
            format!(
                "Check that GREENBELAY_GREENCRAG names greencrag and not another program (it is `/x/crag`), {}",
                rerun()
            )
        );
    }

    #[test]
    fn an_unknown_schema_advises_an_upgrade() {
        assert_eq!(
            every_cause()[7].next_step(&Program::OnPath),
            format!(
                "Upgrade whichever of greencrag and {BIN} is behind, {}",
                rerun()
            )
        );
    }

    #[test]
    fn the_eight_advices_differ_and_only_one_spells_the_path_assignment() {
        let advices: Vec<String> = every_cause()
            .iter()
            .map(|cause| cause.next_step(&Program::OnPath))
            .collect();
        let distinct: std::collections::BTreeSet<&String> = advices.iter().collect();
        assert_eq!(distinct.len(), 8, "{advices:#?}");
        let literal: Vec<bool> = advices
            .iter()
            .map(|a| a.contains("GREENBELAY_GREENCRAG=<path>"))
            .collect();
        assert_eq!(
            literal,
            [true, false, false, false, false, false, false, false]
        );
    }

    #[test]
    fn a_program_that_cannot_run_is_unrunnable_and_names_it() {
        let block = features_with(
            &overridden("/nonexistent/greencrag"),
            Path::new("."),
            &[b"a.rs".to_vec()],
            Duration::from_secs(1),
        );
        match block.state {
            MapState::Unverifiable(Degrade::Unrunnable { program, .. }) => {
                assert_eq!(program, "/nonexistent/greencrag");
            }
            other => panic!("{other:?}"),
        }
        assert!(block.notice.unwrap().contains("/nonexistent/greencrag"));
    }

    #[cfg(unix)]
    fn script(name: &str, body: &str) -> std::path::PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!(
            "greenbelay-features-unit-{name}-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("greencrag");
        std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    /// Runs a fake, trying again when another test's fork still holds the
    /// script open for writing (ETXTBSY).
    #[cfg(unix)]
    fn run_fake(path: &Path, paths: &[Vec<u8>], limit: Duration) -> (FeaturesBlock, Duration) {
        let started = Instant::now();
        for _ in 0..20 {
            let block = features_with(
                &Program::Override(path.into()),
                Path::new("."),
                paths,
                limit,
            );
            let busy = matches!(&block.state,
                MapState::Unverifiable(Degrade::Unrunnable { why, .. }) if why.contains("busy"));
            if !busy {
                return (block, started.elapsed());
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        panic!("the fake stayed busy");
    }

    #[cfg(unix)]
    fn many_paths() -> Vec<Vec<u8>> {
        // Well over a 64 KiB pipe.
        (0..12_000)
            .map(|n| format!("src/dir/file-{n:06}.rs").into_bytes())
            .collect()
    }

    #[cfg(unix)]
    #[test]
    fn a_hanging_greencrag_is_killed_at_the_deadline() {
        let fake = script("hang", "sleep 30");
        let (block, took) = run_fake(&fake, &[b"a.rs".to_vec()], Duration::from_millis(600));
        assert_eq!(
            block.state,
            MapState::Unverifiable(Degrade::Timeout { secs: 0 })
        );
        assert!(took < Duration::from_secs(5), "{took:?}");
        assert!(
            block.text.contains("drift | unverifiable"),
            "{}",
            block.text
        );
    }

    #[cfg(unix)]
    #[test]
    fn over_64_kib_on_stdin_to_a_greencrag_that_exits_without_reading_degrades_with_its_exit() {
        let fake = script("early-exit", "echo nope >&2; exit 2");
        let (block, took) = run_fake(&fake, &many_paths(), Duration::from_secs(5));
        assert_eq!(
            block.state,
            MapState::Unverifiable(Degrade::Exit {
                code: Some(2),
                stderr: "nope".to_string()
            })
        );
        assert!(took < Duration::from_secs(4), "{took:?}");
    }

    #[cfg(unix)]
    #[test]
    fn over_64_kib_on_stdin_to_a_greencrag_that_sleeps_without_reading_degrades_in_time() {
        let fake = script("sleeper", "sleep 30");
        let (block, took) = run_fake(&fake, &many_paths(), Duration::from_millis(600));
        assert!(matches!(
            block.state,
            MapState::Unverifiable(Degrade::Timeout { .. })
        ));
        assert!(took < Duration::from_secs(5), "{took:?}");
    }

    #[cfg(unix)]
    #[test]
    fn a_grandchild_that_holds_the_pipe_open_is_killed_with_its_group() {
        let marker =
            std::env::temp_dir().join(format!("greenbelay-grandchild-{}", std::process::id()));
        let _ = std::fs::remove_file(&marker); // the marker may not exist yet
        let fake = script(
            "grandchild",
            &format!(
                "(sleep 2; echo alive > {}) &\necho '{{}}'",
                marker.display()
            ),
        );
        let (block, took) = run_fake(&fake, &[b"a.rs".to_vec()], Duration::from_millis(600));
        assert!(matches!(
            block.state,
            MapState::Unverifiable(Degrade::Timeout { .. })
        ));
        assert!(took < Duration::from_secs(5), "{took:?}");
        std::thread::sleep(Duration::from_millis(2_500));
        assert!(!marker.exists(), "the grandchild outlived the kill");
    }

    #[cfg(unix)]
    #[test]
    fn a_failing_exit_with_valid_json_and_a_signal_death_both_degrade() {
        let json = r#"{"schema":"greencrag.for/1","features":[],"unmatched_paths":[]}"#;
        let fake = script("exit1", &format!("cat >/dev/null; echo '{json}'; exit 1"));
        let (block, _) = run_fake(&fake, &[b"a.rs".to_vec()], Duration::from_secs(5));
        assert!(matches!(
            block.state,
            MapState::Unverifiable(Degrade::Exit { code: Some(1), .. })
        ));
        let fake = script("signal", "kill -9 $$");
        let (block, _) = run_fake(&fake, &[b"a.rs".to_vec()], Duration::from_secs(5));
        assert!(matches!(
            block.state,
            MapState::Unverifiable(Degrade::Exit { code: None, .. })
        ));
    }

    #[cfg(unix)]
    #[test]
    fn non_utf8_paths_reach_greencrag_as_the_bytes_git_printed() {
        let seen = std::env::temp_dir().join(format!("greenbelay-nonutf8-{}", std::process::id()));
        let fake = script("bytes", &format!("cat > {}", seen.display()));
        let paths = vec![b"caf\xe9.rs".to_vec(), b"a b\n.rs".to_vec()];
        let (_block, _) = run_fake(&fake, &paths, Duration::from_secs(5));
        assert_eq!(std::fs::read(&seen).unwrap(), b"caf\xe9.rs\0a b\n.rs\0");
    }
}
