//! Which review seats a plan earns from the files its Phases name, and which
//! part of a diff a code-review profile reads (decisions ADR-0061,
//! `work.review-seats`, `work.review-slices`).
//!
//! One table answers both questions, so the panel and the brief can never
//! disagree about what a file is. Pure: paths in, classes out. The repository
//! listing that attributes a path to a repository comes from the caller.

use std::collections::BTreeSet;

/// Files whose name alone says what they are.
const KNOWN_FILES: [&str; 14] = [
    "Cargo.toml",
    "Cargo.lock",
    "go.mod",
    "go.sum",
    "package.json",
    "tsconfig.json",
    "pyproject.toml",
    "Dockerfile",
    "Makefile",
    "Chart.yaml",
    "kustomization.yaml",
    "kustomization.yml",
    "Kustomization",
    "CHANGELOG",
];

/// Extensions a backticked span may end in to count as a path.
const KNOWN_EXTENSIONS: [&str; 26] = [
    "rs", "go", "py", "pyi", "ts", "tsx", "js", "jsx", "mts", "cts", "mjs", "cjs", "css", "scss",
    "html", "vue", "svelte", "md", "mdx", "toml", "yaml", "yml", "json", "tf", "sh", "cases",
];

/// Rendered files: what a person sees (react, ui-design).
const UI_EXTENSIONS: [&str; 7] = [".tsx", ".jsx", ".css", ".scss", ".html", ".vue", ".svelte"];

/// YAML that is configuration of a tool, never a deployment: read as
/// nothing rather than as `ops`.
const NOT_OPS_YAML: [&str; 4] = [
    ".adr.yaml",
    "pnpm-lock.yaml",
    "pnpm-workspace.yaml",
    ".pre-commit-config.yaml",
];

fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn extension(path: &str) -> Option<&str> {
    let base = basename(path);
    base.rsplit_once('.')
        .map(|(_, e)| e)
        .filter(|_| !base.starts_with('.') || base.matches('.').count() > 1)
}

/// The path a backticked span names, if it names one: no space, not a
/// flag, a URL or an assignment, and either a directory path or a file this
/// table knows. A `:<line>` or `:<line>-<line>` suffix is dropped.
pub fn path_in_span(span: &str) -> Option<String> {
    let text = span.trim();
    if text.is_empty()
        || text.contains(char::is_whitespace)
        || text.starts_with('-')
        || text.contains("://")
        || text.contains(['=', '<', '>', '(', ')', '{', '}', '*', '$', '|', '\''])
    {
        return None;
    }
    let without_line = match text.split_once(':') {
        Some((path, line))
            if line
                .chars()
                .all(|ch| ch.is_ascii_digit() || ch == '-' || ch == ',') =>
        {
            path
        }
        Some(_) => return None,
        None => text,
    };
    let path = without_line
        .trim_end_matches(['.', ',', ';'])
        .trim_start_matches("./");
    if path.is_empty() || path.starts_with('/') || path.starts_with('~') || path.contains("..") {
        return None;
    }
    let known_file = KNOWN_FILES.contains(&basename(path));
    let known_ext = extension(path).is_some_and(|e| KNOWN_EXTENSIONS.contains(&e));
    let looks_like_dir = path.ends_with('/') && path.len() > 1;
    (known_file || known_ext || (looks_like_dir && path.contains('/'))).then(|| path.to_string())
}

/// The spans between backticks on one line, single backticks only.
fn spans(line: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(start) = rest.find('`') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('`') else { break };
        out.push(&after[..end]);
        rest = &after[end + 1..];
    }
    out
}

/// One phase of `## Phases`: its label (`Phase 2`) and the paths it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phase {
    pub label: String,
    pub paths: Vec<String>,
}

/// The phases of a plan body and the paths each names. A phase is a
/// top-level list item under `## Phases`, labelled by its own `Phase <n>`
/// or else by its place (`phase 3`), its continuation lines included; or a
/// `### Phase <n>` heading with everything under it. A `🧑` decision is not a
/// phase. Only Phases count: Context and evidence cite files a plan does not
/// change.
pub fn phases(body: &str) -> Vec<Phase> {
    phase_spans(body)
        .into_iter()
        .filter(|s| !s.label.is_empty())
        .map(|s| Phase {
            label: s.label,
            paths: s.paths,
        })
        .collect()
}

/// One phase or decision of `## Phases` and the lines it covers, as indices
/// into `body.lines()`, so its continuation lines and fenced examples are its
/// own. A `🧑` decision has an empty label. A top-level item runs to the next
/// item or the end of the section; a `### Phase <n>` heading to the next such
/// heading, `### 🧑` heading or the section's end. A `- 🧑` bullet under a
/// phase heading is a span nested in the phase's, listed after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhaseSpan {
    pub label: String,
    pub paths: Vec<String>,
    pub lines: std::ops::Range<usize>,
}

/// Every phase and decision of `## Phases`, with the lines each covers. The
/// section's text before the first one belongs to none. [`phases`] is this
/// without the decisions.
pub fn phase_spans(body: &str) -> Vec<PhaseSpan> {
    scan(body).spans
}

/// The heading of the person's checklist inside `## Phases`.
const STEPS_HEADING: &str = "### 🧑 Your steps";

/// The plain `- ` step bullets of a `### 🧑 Your steps` block inside
/// `## Phases`, without the marker or a `[ ] `/`[x] ` checkbox. The block is
/// neither a phase nor a decision; it ends at the next heading or the next
/// phase or decision item.
pub fn steps(body: &str) -> Vec<String> {
    scan(body).steps
}

/// The 1-based lines of a `### 🧑 Your steps` heading outside `## Phases`,
/// where it counts nothing.
pub fn misplaced_steps_headings(body: &str) -> Vec<usize> {
    scan(body).misplaced
}

/// Whether `## Phases` holds text, comment lines aside, and no phase is read
/// from it, decisions or not: its phases are in a form that is not one.
pub(crate) fn no_phase_read(body: &str) -> bool {
    let read = scan(body);
    read.has_text && read.spans.iter().all(|span| span.label.is_empty())
}

/// One flag per line of `body`: true for the lines of a steps block (its
/// heading and the lines under it, up to the next heading or the next phase
/// or decision item). `next_open` and `phase_count` skip them, so the block
/// is walked here and nowhere else.
pub(crate) fn steps_mask(body: &str) -> Vec<bool> {
    scan(body).steps_mask
}

struct Scan {
    spans: Vec<PhaseSpan>,
    steps: Vec<String>,
    misplaced: Vec<usize>,
    steps_mask: Vec<bool>,
    has_text: bool,
}

/// `text` without a leading `[ ] `/`[x] ` checkbox.
fn without_checkbox(text: &str) -> &str {
    let text = text.trim_start();
    ["[ ] ", "[x] ", "[X] "]
        .iter()
        .find_map(|checkbox| text.strip_prefix(checkbox))
        .unwrap_or(text)
        .trim_start()
}

fn item_text(line: &str) -> &str {
    without_checkbox(&line[2..])
}

/// The label an item or heading gives itself: `Phase <n>` for text that
/// starts with `Phase `.
fn own_label(text: &str) -> Option<String> {
    let number: String = text
        .strip_prefix("Phase ")?
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric())
        .collect();
    Some(format!("Phase {number}"))
}

/// The number a phase gives itself, dots kept (`1.2`), emphasis around it
/// ignored (`**Phase 1**`). `None` for text that starts with no `Phase <n>`.
fn own_number(text: &str) -> Option<&str> {
    let after = text
        .trim_start_matches(['*', '_', '`'])
        .strip_prefix("Phase ")?;
    let end = after
        .find(|c: char| !c.is_ascii_alphanumeric() && c != '.')
        .unwrap_or(after.len());
    let number = after[..end].trim_end_matches('.');
    number
        .starts_with(|c: char| c.is_ascii_digit())
        .then_some(number)
}

/// The number of a `### Phase <n>` heading, `<n>` starting with a digit.
fn heading_number(line: &str) -> Option<&str> {
    let title = without_checkbox(line.strip_prefix("### ")?);
    if !title.starts_with("Phase ") {
        return None;
    }
    own_number(title)
}

/// A span that starts at line `at` and is still open.
fn opened(label: String, at: usize) -> PhaseSpan {
    PhaseSpan {
        label,
        paths: Vec::new(),
        lines: at..usize::MAX,
    }
}

fn scan(body: &str) -> Scan {
    let mut fence = crate::plan_text::Fence::default();
    let mut inside = false;
    let mut in_steps = false;
    let mut out: Vec<PhaseSpan> = Vec::new();
    let mut steps: Vec<String> = Vec::new();
    let mut misplaced: Vec<usize> = Vec::new();
    let mut steps_mask: Vec<bool> = Vec::new();
    let close = |out: &mut Vec<PhaseSpan>, at: usize| {
        for open in out.iter_mut().filter(|s| s.lines.end == usize::MAX) {
            open.lines.end = at;
        }
    };
    // The open `###` block (a phase or a decision heading) and, in a phase
    // block, the open `- 🧑` bullet. Both index `out`.
    let mut block: Option<usize> = None;
    let mut nested: Option<usize> = None;
    // Whether a phase heading was read: only then is `### 🧑` a decision.
    let mut headed = false;
    // The numbers phases gave themselves so far, to know a repeat.
    let mut numbers: Vec<&str> = Vec::new();
    let mut has_text = false;
    let mut count = 0;
    for (i, line) in body.lines().enumerate() {
        count = i + 1;
        steps_mask.push(false);
        let prose = fence.prose(line);
        if let Some(decision) = nested {
            if !line.trim().is_empty() && !line.starts_with([' ', '\t']) {
                out[decision].lines.end = i;
                nested = None;
            }
        }
        if let Some(title) = prose.and_then(|t| t.strip_prefix("## ")) {
            if inside {
                close(&mut out, i);
            }
            inside = title.trim().trim_end_matches('#').trim_end() == "Phases";
            in_steps = false;
            (block, nested, headed) = (None, None, false);
            continue;
        }
        let text = line.trim();
        has_text |= inside && !text.is_empty() && !text.starts_with("<!--");
        if let Some(t) = prose {
            if t.trim_end() == STEPS_HEADING {
                if inside {
                    close(&mut out, i);
                    (block, nested) = (None, None);
                    in_steps = true;
                    steps_mask[i] = true;
                } else {
                    misplaced.push(i + 1);
                }
                continue;
            }
            if in_steps && t.starts_with('#') && t.trim_start_matches('#').starts_with(' ') {
                in_steps = false;
            }
        }
        if !inside || fence.open.is_some() {
            // A fenced example belongs to its phase's lines, but the paths
            // it shows are an example's, not the phase's (as before).
            if in_steps {
                steps_mask[i] = true;
            }
            continue;
        }
        let top = line.starts_with("- ") || line.starts_with("* ");
        if in_steps {
            if !top {
                steps_mask[i] = true;
                continue;
            }
            let text = item_text(line);
            if !(text.starts_with("Phase ") || text.starts_with('🧑')) {
                steps_mask[i] = true;
                if line.starts_with("- ") {
                    steps.push(text.to_string());
                }
                continue;
            }
            in_steps = false;
        }
        let phase_heading = prose
            .and_then(heading_number)
            // A repeated number is a detail section or a record, not a phase.
            .filter(|number| !numbers.contains(number));
        let decision_heading = headed && prose.is_some_and(|t| t.starts_with("### 🧑"));
        if phase_heading.is_some() || decision_heading {
            close(&mut out, i);
            headed = true;
            nested = None;
            block = Some(out.len());
            numbers.extend(phase_heading);
            let label = phase_heading.map(|number| format!("Phase {number}"));
            out.push(opened(label.unwrap_or_default(), i));
        } else if let Some(heading) = block {
            // A bullet under a heading is its text, a `- 🧑` under a phase
            // excepted.
            if top && !out[heading].label.is_empty() && item_text(line).starts_with('🧑') {
                nested = Some(out.len());
                out.push(opened(String::new(), i));
            }
        } else if top {
            close(&mut out, i);
            let item_text = item_text(line);
            numbers.extend(own_number(item_text));
            let label = if item_text.starts_with('🧑') {
                // A decision for the person ends the phase before it.
                String::new()
            } else {
                own_label(item_text).unwrap_or_else(|| {
                    let place = out.iter().filter(|p| !p.label.is_empty()).count() + 1;
                    format!("phase {place}")
                })
            };
            out.push(opened(label, i));
        }
        let current = match nested.or(block) {
            Some(open) => out.get_mut(open),
            None => out.last_mut().filter(|c| c.lines.end == usize::MAX),
        };
        if let Some(current) = current {
            for span in spans(line) {
                if let Some(p) = path_in_span(span) {
                    if !current.paths.contains(&p) {
                        current.paths.push(p);
                    }
                }
            }
        }
    }
    close(&mut out, count);
    Scan {
        spans: out,
        steps,
        misplaced,
        steps_mask,
        has_text,
    }
}

/// Every path the plan's Phases name, in order, once each.
pub fn named_paths(body: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in phases(body).into_iter().flat_map(|p| p.paths) {
        if !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

/// The phases that name no path, for the advice (`Phase 5 names no file`).
pub fn phases_without_paths(body: &str) -> Vec<String> {
    phases(body)
        .into_iter()
        .filter(|p| p.paths.is_empty())
        .map(|p| p.label)
        .collect()
}

/// The language a path is written in, if any.
pub fn language(path: &str) -> Option<&'static str> {
    match basename(path) {
        "Cargo.toml" | "Cargo.lock" => return Some("rust"),
        "go.mod" | "go.sum" => return Some("go"),
        "pyproject.toml" => return Some("python"),
        "package.json" | "tsconfig.json" => return Some("typescript"),
        _ => {}
    }
    match extension(path)? {
        "rs" => Some("rust"),
        "go" => Some("go"),
        "py" | "pyi" => Some("python"),
        "ts" | "tsx" | "js" | "jsx" | "mts" | "cts" | "mjs" | "cjs" => Some("typescript"),
        _ => None,
    }
}

/// A file a person sees rendered, or a story of one.
pub fn is_ui(path: &str) -> bool {
    let base = basename(path);
    base.contains(".stories.") || UI_EXTENSIONS.iter().any(|e| base.ends_with(e))
}

/// A deployment or infrastructure file: Kubernetes, Helm, Flux, Terraform, a
/// container build, a CI workflow. Unresolved YAML counts, on purpose: a
/// `deployment.yaml` or `values.yaml` names nothing, and missing a platform
/// seat costs more than an extra one.
// holds-until: a manifest is recognised from its content (`kind:`) at the
// tree read the areas already make, or the ledger shows non-deploy YAML
// seating `platform` with no platform finding on 5 plans.
pub fn is_ops(path: &str) -> bool {
    let base = basename(path);
    if matches!(
        base,
        "kustomization.yaml" | "kustomization.yml" | "Kustomization" | "Chart.yaml" | "Dockerfile"
    ) || base.starts_with("Dockerfile.")
        || base.ends_with(".tf")
        || base.ends_with(".tf.json")
        || path.contains(".github/workflows/")
        || path.contains(".forgejo/workflows/")
    {
        return true;
    }
    (base.ends_with(".yaml") || base.ends_with(".yml")) && !NOT_OPS_YAML.contains(&base)
}

/// The review classes one path earns on its own: `lang:<x>`, `ui`, `ops`.
/// `cli` depends on the repository and is added by [`classes`].
pub fn path_classes(path: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    if let Some(l) = language(path) {
        out.insert(format!("lang:{l}"));
    }
    if is_ui(path) {
        out.insert("ui".to_string());
    }
    if is_ops(path) {
        out.insert("ops".to_string());
    }
    out
}

/// The named paths each repository holds, in the order of `trees` (a name
/// and its file listing): the file itself, a file under it as a directory,
/// a file in its parent directory (a new file in an existing directory), or,
/// for a bare file name, a file of that name anywhere. A path no repository
/// holds goes to every repository, so an unattributed path is never dropped.
pub fn attribute(paths: &[String], trees: &[(&str, &[String])]) -> Vec<Vec<String>> {
    let mut out = vec![Vec::new(); trees.len()];
    for path in paths {
        let named = path.trim_end_matches('/');
        let dir = format!("{named}/");
        let parent = parent_of(named);
        let tail = (!named.contains('/')).then(|| format!("/{named}"));
        let holds = |files: &[String]| {
            files.iter().any(|f| {
                f == named
                    || f.starts_with(&dir)
                    || parent.as_deref().is_some_and(|d| f.starts_with(d))
                    || tail.as_deref().is_some_and(|t| f.ends_with(t))
            })
        };
        let holders: Vec<usize> = (0..trees.len()).filter(|&i| holds(trees[i].1)).collect();
        let to = if holders.is_empty() {
            (0..trees.len()).collect()
        } else {
            holders
        };
        for i in to {
            out[i].push(path.clone());
        }
    }
    out
}

/// `a/b/` for `a/b/c.rs`: a new file in an existing directory is held by the
/// repository that has the directory. `None` for a top-level file.
fn parent_of(path: &str) -> Option<String> {
    let trimmed = path.trim_end_matches('/');
    trimmed.rsplit_once('/').map(|(dir, _)| format!("{dir}/"))
}

/// The classes a set of paths earns in one repository: each path's own
/// classes, plus `cli` when any of them is code and the repository has a
/// command line (`repo_areas` holds `cli`).
pub fn classes(paths: &[String], repo_areas: &BTreeSet<String>) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for p in paths {
        out.extend(path_classes(p));
    }
    if repo_areas.contains("cli") && paths.iter().any(|p| language(p).is_some()) {
        out.insert("cli".to_string());
    }
    out
}

/// Whether a profile reads a path.
pub type Reads = Box<dyn Fn(&str) -> bool>;

/// What a code-review profile reads of a diff: `Some(test)` for a profile
/// whose files the table knows, `None` for one that reads the whole diff
/// (backend, architect, unix, tui).
pub fn profile_reads(profile: &str) -> Option<Reads> {
    if let Some(lang) = profile.strip_prefix("lang:") {
        let lang = lang.to_string();
        return Some(Box::new(move |p: &str| language(p) == Some(lang.as_str())));
    }
    match profile {
        "react" | "ui-design" => Some(Box::new(is_ui)),
        "platform" => Some(Box::new(is_ops)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_span_is_a_path_only_when_it_looks_like_one() {
        assert_eq!(
            path_in_span("crates/x/src/lib.rs:12"),
            Some("crates/x/src/lib.rs".into())
        );
        assert_eq!(
            path_in_span("plan_review.rs:1559-1561"),
            Some("plan_review.rs".into())
        );
        assert_eq!(path_in_span("Cargo.toml"), Some("Cargo.toml".into()));
        assert_eq!(path_in_span("docs/plans/"), Some("docs/plans/".into()));
        for not in [
            "classes_of",
            "seats=paths",
            "git diff --stat",
            "--no-renames",
            "https://x.org/a.md",
            "<repo>",
            "lang:rust",
            "~/.claude/plans/p.md",
            "/tmp/x.rs",
            "a.rs:foo",
        ] {
            assert_eq!(path_in_span(not), None, "{not}");
        }
    }

    #[test]
    fn only_phases_name_paths_and_each_phase_keeps_its_own() {
        let body = "## Context\n- cites `crates/other/src/x.rs`\n\n## Phases\n\
                    - [ ] Phase 1 — `src/a.rs` and\n  `docs/b.md`\n\
                    - [ ] 🧑 decision: pick `src/z.rs`?\n\
                    - [x] Phase 2 — release and install\n\n## Verification\n- `src/v.rs`\n";
        let ps = phases(body);
        assert_eq!(ps.len(), 2, "{ps:?}");
        assert_eq!(ps[0].label, "Phase 1");
        assert_eq!(ps[0].paths, vec!["src/a.rs", "docs/b.md"]);
        assert!(ps[1].paths.is_empty());
        assert_eq!(named_paths(body), vec!["src/a.rs", "docs/b.md"]);
        assert_eq!(phases_without_paths(body), vec!["Phase 2"]);
    }

    #[test]
    fn a_phase_without_its_number_is_labelled_by_its_place() {
        let body = "## Phases\n- [ ] build `src/a.rs`\n- [ ] release\n- x Phase 7 `x/y.rs`\n";
        assert_eq!(phases_without_paths(body), vec!["phase 2"]);
        // Only a checkbox is stripped: an item's own leading `x ` stays, so
        // `x Phase 7` is not read as Phase 7.
        assert_eq!(phases(body)[2].label, "phase 3");
    }

    #[test]
    fn spans_cover_each_phases_line_once_and_keep_fences_and_decisions() {
        let body = "# T\n## Phases\nIntro.\n- Phase 1 — `a.rs`\n  ```\n  - not an item `b.ts`\n  ```\n- 🧑 decide\n- Phase 2 — `c.ts`\n## After\n- not a phase\n";
        let s = phase_spans(body);
        let ranges: Vec<_> = s.iter().map(|p| p.lines.clone()).collect();
        assert_eq!(ranges, vec![3..7, 7..8, 8..9]);
        assert_eq!(s[0].paths, vec!["a.rs".to_string()]);
        assert_eq!(s[1].label, "");
        assert_eq!(phases(body).len(), 2);
    }

    #[test]
    fn a_fenced_example_inside_phases_names_nothing() {
        let body = "## Phases\n- [ ] Phase 1 — see below\n```\n- [ ] Phase 9 — `x/y.rs`\n```\n";
        assert!(named_paths(body).is_empty());
    }

    #[test]
    fn each_file_type_earns_its_class() {
        let c = |p: &str| path_classes(p).into_iter().collect::<Vec<_>>();
        assert_eq!(c("src/lib.rs"), vec!["lang:rust"]);
        assert_eq!(c("crates/x/Cargo.toml"), vec!["lang:rust"]);
        assert_eq!(c("web/App.tsx"), vec!["lang:typescript", "ui"]);
        assert_eq!(c("web/Button.stories.ts"), vec!["lang:typescript", "ui"]);
        assert_eq!(c("styles/a.css"), vec!["ui"]);
        assert_eq!(c("apps/web/deployment.yaml"), vec!["ops"]);
        assert_eq!(c("charts/x/values.yaml"), vec!["ops"]);
        assert_eq!(c("infra/main.tf.json"), vec!["ops"]);
        assert_eq!(c(".github/workflows/ci.yml"), vec!["ops"]);
        assert_eq!(c("Dockerfile"), vec!["ops"]);
        assert!(c(".adr.yaml").is_empty());
        assert!(c("docs/plan-review.md").is_empty());
        assert!(c("CHANGELOG.md").is_empty());
    }

    #[test]
    fn cli_comes_from_code_in_a_repository_with_a_command_line() {
        let cli = BTreeSet::from(["cli".to_string()]);
        let paths = vec!["src/dispatch.rs".to_string()];
        assert!(classes(&paths, &cli).contains("cli"));
        assert!(!classes(&paths, &BTreeSet::new()).contains("cli"));
        let docs = vec!["docs/x.md".to_string()];
        assert!(!classes(&docs, &cli).contains("cli"));
    }

    #[test]
    fn a_path_goes_to_the_repository_that_holds_it_or_to_every_one() {
        let app = vec!["src/main.rs".to_string(), "src/plan_review.rs".to_string()];
        let docs = vec!["adr/0001.md".to_string()];
        let trees = [("app", app.as_slice()), ("docs", docs.as_slice())];
        let paths: Vec<String> = [
            "src/main.rs",
            "src/new.rs",
            "plan_review.rs",
            "adr/0002.md",
            "adr/",
            "nowhere/x.go",
        ]
        .map(String::from)
        .to_vec();
        let got = attribute(&paths, &trees);
        assert_eq!(
            got[0],
            vec![
                "src/main.rs",
                "src/new.rs",
                "plan_review.rs",
                "nowhere/x.go"
            ]
        );
        assert_eq!(got[1], vec!["adr/0002.md", "adr/", "nowhere/x.go"]);
    }

    #[test]
    fn a_profile_reads_its_types_or_the_whole_diff() {
        let rust = profile_reads("lang:rust").expect("filtered");
        assert!(rust("crates/x/Cargo.toml") && rust("a.rs") && !rust("web/a.ts"));
        let platform = profile_reads("platform").expect("filtered");
        assert!(platform("k8s/deployment.yaml") && !platform("src/a.rs"));
        for whole in ["backend", "architect", "unix", "tui"] {
            assert!(profile_reads(whole).is_none(), "{whole}");
        }
    }
}

#[cfg(test)]
mod steps_tests {
    use super::*;

    const PLAN: &str = "## Goal\n\ng\n\n## Phases\n\n- Phase 1 — `a.rs` do\n- Phase 2 — `b.rs`\n- 🧑 decide\n- Phase 3 — `c.rs` last\n\n### 🧑 Your steps\n\n- [ ] cut a release\n- merge Phase 5\n\n## Other\n";

    #[test]
    fn steps_block_is_not_a_phase_and_ends_the_last_span() {
        let spans = phase_spans(PLAN);
        assert_eq!(phases(PLAN).len(), 3);
        assert_eq!(spans.len(), 4);
        let last = spans.last().unwrap();
        assert_eq!(PLAN.lines().nth(last.lines.end), Some("### 🧑 Your steps"));
        assert_eq!(steps(PLAN), vec!["cut a release", "merge Phase 5"]);
    }

    #[test]
    fn fenced_example_and_misplaced_heading_count_nothing() {
        let fenced = "## Phases\n\n- Phase 1 — x\n\n  ```\n### 🧑 Your steps\n- a\n  ```\n";
        assert!(steps(fenced).is_empty());
        assert_eq!(phases(fenced).len(), 1);
        let off = "## Notes\n\n### 🧑 Your steps\n\n- a\n\n## Phases\n\n- Phase 1 — x\n";
        assert!(steps(off).is_empty());
        assert_eq!(misplaced_steps_headings(off), vec![3]);
    }

    #[test]
    fn phase_after_steps_ends_the_block() {
        let plan = "## Phases\n\n- Phase 1 — x\n\n### 🧑 Your steps\n\n- s\n- Phase 4 — y\n";
        assert_eq!(steps(plan), vec!["s"]);
        assert_eq!(phases(plan).len(), 2);
    }
}

#[cfg(test)]
mod misplaced_steps_tests {
    use super::{misplaced_steps_headings, phase_spans};

    /// A steps heading outside `## Phases` is reported with its line, and the
    /// last phase's span ends before the heading, so `release` in a step is in
    /// no phase.
    #[test]
    fn a_misplaced_heading_is_reported_and_a_release_step_stays_out_of_its_phase() {
        let misplaced = "## Notes\n\n### 🧑 Your steps\n\n- `x`\n";
        assert_eq!(misplaced_steps_headings(misplaced), vec![3]);
        let plan = "## Phases\n\n- Phase 1 — `a.rs`\n\n### 🧑 Your steps\n\n- `cut a release` — because it needs a token\n";
        let spans = phase_spans(plan);
        let last = spans.last().expect("one phase");
        assert_eq!(last.lines.end, 4, "the span ends at the heading: {last:?}");
    }
}

#[cfg(test)]
mod heading_tests {
    use super::*;

    /// (label, paths) of every span, decisions with an empty label.
    fn read(phases: &str) -> Vec<(String, Vec<String>)> {
        phase_spans(&format!("## Phases\n\n{phases}"))
            .into_iter()
            .map(|s| (s.label, s.paths))
            .collect()
    }

    fn span(label: &str, paths: &[&str]) -> (String, Vec<String>) {
        (
            label.to_string(),
            paths.iter().map(|p| p.to_string()).collect(),
        )
    }

    #[test]
    fn bullets_and_the_heading_itself_belong_to_the_phase() {
        assert_eq!(
            read("### Phase 1: `a.rs`\n- do `b.rs`\n* and `c.rs`\n### [x] Phase 2\n- `d.rs`\n"),
            vec![
                span("Phase 1", &["a.rs", "b.rs", "c.rs"]),
                span("Phase 2", &["d.rs"]),
            ]
        );
    }

    #[test]
    fn another_heading_is_the_phases_text() {
        assert_eq!(
            read("### Phase 1\n`a.rs`\n### Tests\n- `t.rs`\n#### Detail\n`u.rs`\n"),
            vec![span("Phase 1", &["a.rs", "t.rs", "u.rs"])]
        );
    }

    #[test]
    fn a_decision_bullet_nests_and_the_phase_takes_the_later_paths() {
        let body = "## Phases\n### Phase 1\n`a.rs`\n- \u{1f9d1} which `d.rs`?\n  or `e.rs`\n\n- then `b.rs`\n";
        let spans = phase_spans(body);
        assert_eq!(spans.len(), 2);
        assert_eq!(spans[0].paths, vec!["a.rs", "b.rs"]);
        assert_eq!(spans[0].lines, 1..7);
        assert_eq!(spans[1].label, "");
        assert_eq!(spans[1].paths, vec!["d.rs", "e.rs"]);
        assert_eq!(spans[1].lines, 3..6);
    }

    #[test]
    fn a_decision_heading_holds_its_option_bullets() {
        assert_eq!(
            read("### Phase 1\n`a.rs`\n### \u{1f9d1} which?\n- one `b.rs`\n- \u{1f9d1} two\n### Options\n`c.rs`\n### Phase 2\n`d.rs`\n"),
            vec![
                span("Phase 1", &["a.rs"]),
                span("", &["b.rs", "c.rs"]),
                span("Phase 2", &["d.rs"]),
            ]
        );
    }

    #[test]
    fn the_steps_block_ends_the_phase_until_the_next_heading() {
        let body = "## Phases\n### Phase 1\n`a.rs`\n### \u{1f9d1} Your steps\n- cut `x.rs`\n- Phase 4 `y.rs`\n### Phase 2\n- `b.rs`\n";
        assert_eq!(steps(body), vec!["cut `x.rs`"]);
        let got: Vec<_> = phases(body).into_iter().map(|p| p.label).collect();
        assert_eq!(got, vec!["Phase 1", "Phase 4", "Phase 2"]);
        assert_eq!(named_paths(body), vec!["a.rs", "y.rs", "b.rs"]);
    }

    #[test]
    fn a_fenced_heading_and_a_heading_without_a_number_open_nothing() {
        assert_eq!(
            read("### Phase 1\n```\n### Phase 9\n`x.rs`\n```\n### Phase two\n`a.rs`\n"),
            vec![span("Phase 1", &["a.rs"])]
        );
    }

    #[test]
    fn a_heading_phase_may_name_no_file() {
        let body = "## Phases\n### Phase 1\n`a.rs`\n### Phase 2: release\n- install\n";
        assert_eq!(phases_without_paths(body), vec!["Phase 2"]);
    }

    #[test]
    fn a_repeated_number_opens_nothing() {
        // After an item: read as today, the item's text.
        assert_eq!(
            read("- Phase 1 `a.rs`\n### Phase 1 record\n`b.rs`\n"),
            vec![span("Phase 1", &["a.rs", "b.rs"])]
        );
        // After a heading: the text of the heading phase it sits in.
        assert_eq!(
            read("### Phase 1\n`a.rs`\n### Phase 2\n### Phase 1 record\n- `b.rs`\n"),
            vec![span("Phase 1", &["a.rs"]), span("Phase 2", &["b.rs"])]
        );
        // After a bold item, which keeps its place label.
        assert_eq!(
            read("- [ ] **Phase 1** `a.rs`\n### Phase 1 record\n`b.rs`\n"),
            vec![span("phase 1", &["a.rs", "b.rs"])]
        );
    }

    #[test]
    fn a_dotted_number_is_its_own_phase() {
        assert_eq!(
            read("### Phase 1.1: x\n`a.rs`\n### Phase 1.2\n`b.rs`\n### Phase 2.\n`c.rs`\n"),
            vec![
                span("Phase 1.1", &["a.rs"]),
                span("Phase 1.2", &["b.rs"]),
                span("Phase 2", &["c.rs"]),
            ]
        );
    }

    #[test]
    fn text_with_no_phase_is_no_phase_read_decisions_or_not() {
        assert!(no_phase_read("## Phases\n\n1. build `a.rs`\n"));
        assert!(no_phase_read(
            "## Phases\n\n1. build `a.rs`\n- \u{1f9d1} which?\n"
        ));
        assert!(!no_phase_read("## Phases\n\n<!-- panel: repos=r -->\n"));
    }

    #[test]
    fn a_place_label_is_not_a_repeat() {
        assert_eq!(
            read("- the intro `i.rs`\n### Phase 1\n- `a.rs`\n"),
            vec![span("phase 1", &["i.rs"]), span("Phase 1", &["a.rs"])]
        );
    }
}
