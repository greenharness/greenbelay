//! `greenbelay change-cause`: a mistake-reducing change to a harness part
//! names its `Cause:` and `Target:`, or an exemption (decisions ADR-0079,
//! `harness.change-targets-a-counted-cause`).
//!
//! [`judge`] is pure; [`run`] reads git and the files. The check asks that a
//! cause is named, not that it is a valid one. The harness-path list is a
//! private copy: a new harness directory is added to [`DIRS`] and to the
//! table test.

use std::ffi::OsString;
use std::io::{IsTerminal as _, Read as _};
use std::path::{Component, Path};
use std::process::{Command, ExitCode};

/// The verdict on one change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// No changed path is a harness part.
    NotHarness,
    /// A harness change of another type (a feature, a rename, a fix to the
    /// guidance itself).
    ExemptByType(String),
    /// An `Exempt: <reason>` line.
    Exempt(String),
    /// Both `Cause:` and `Target:` are named.
    Named,
    /// A mistake-reducing harness change missing these labels.
    Refused(Vec<&'static str>),
}

impl Verdict {
    pub fn refused(&self) -> bool {
        matches!(self, Verdict::Refused(_))
    }
    /// The `verdict` word of the JSON output.
    pub fn word(&self) -> &'static str {
        match self {
            Verdict::NotHarness => "not-harness",
            Verdict::ExemptByType(_) => "exempt-by-type",
            Verdict::Exempt(_) => "exempt",
            Verdict::Named => "named",
            Verdict::Refused(_) => "refused",
        }
    }
}

/// Directories that hold a harness part: hook and guard rules, hooks,
/// skills, agent definitions, assertions.
const DIRS: [&str; 5] = ["rules", "hooks", "skills", "agents", "assertions"];
const ALWAYS_ON: [&str; 3] = ["AGENTS.md", "CLAUDE.md", "GEMINI.md"];

/// Whether a changed path is a harness part: a hook or guard rule, a skill,
/// an agent, a gate, or always-on text. Anchored at the repository root;
/// `docs/`, `tests/` and fixtures never match.
pub fn is_harness_path(path: &str) -> bool {
    let comps: Vec<&str> = Path::new(path)
        .components()
        .filter_map(|c| match c {
            Component::Normal(s) => s.to_str(),
            _ => None,
        })
        .collect();
    let (Some(&first), Some(&last)) = (comps.first(), comps.last()) else {
        return false;
    };
    if matches!(first, "docs" | "tests" | "target") || comps.contains(&"fixtures") {
        return false;
    }
    if ALWAYS_ON.contains(&last) || last == "SKILL.md" || path == "greengate.conf" {
        return true;
    }
    if first == "plugin" || first == ".claude" {
        return comps.len() > 1;
    }
    // The directories a part lives in: `<dir>/…` at the top, `src/<dir>/…`,
    // or `crates/<crate>/src/<dir>/…`; the file itself is not a directory.
    let rest: &[&str] = match first {
        "crates" if comps.get(2) == Some(&"src") => &comps[3..],
        "crates" => return false,
        "src" => &comps[1..],
        _ => &comps[..],
    };
    rest.len() > 1 && DIRS.contains(&rest[0])
}

/// The conventional type of a title: `fix(scope)!: x` gives `fix`. A title
/// that is not conventional (`Fix: x`, `Update the hook`) gives `None`.
fn title_type(title: &str) -> Option<&str> {
    let head = title.split_once(':')?.0.trim_end_matches('!');
    let ty = head.split('(').next()?;
    (!ty.is_empty() && ty.chars().all(|c| c.is_ascii_lowercase())).then_some(ty)
}

/// The values of the `label:` lines outside fenced code blocks (``` and
/// ~~~, also indented). A line may start with indent, a list marker, a quote
/// mark or `**`.
fn labelled(text: &str, label: &str) -> Vec<String> {
    let mut fence: Option<&str> = None;
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim_start();
        let mark = ["```", "~~~"].into_iter().find(|m| t.starts_with(m));
        match (fence, mark) {
            (None, Some(m)) => {
                fence = Some(m);
                continue;
            }
            (Some(open), Some(m)) if open == m => {
                fence = None;
                continue;
            }
            (Some(_), _) => continue,
            _ => {}
        }
        let t = t.trim_start_matches(['>', '-', '*', '+', ' ', '\t']);
        let t = t
            .strip_prefix("[ ]")
            .or_else(|| t.strip_prefix("[x]"))
            .unwrap_or(t)
            .trim_start_matches(['*', ' ']);
        let Some(head) = t
            .get(..label.len())
            .filter(|h| h.eq_ignore_ascii_case(label))
        else {
            continue;
        };
        let rest = t[head.len()..].trim_start_matches('*');
        let Some(value) = rest.strip_prefix(':') else {
            continue;
        };
        let value = value.trim_start_matches('*').trim();
        if !value.is_empty() {
            out.push(value.to_string());
        }
    }
    out
}

/// The changed plans among `paths`: `docs/plans/*.md`, never a `.reviews.md`.
pub fn plan_paths<'a>(paths: &[&'a str]) -> Vec<&'a str> {
    paths
        .iter()
        .copied()
        .filter(|p| {
            p.starts_with("docs/plans/") && p.ends_with(".md") && !p.ends_with(".reviews.md")
        })
        .collect()
}

/// Judges one change from its title, PR body, the text of its changed plans
/// and its changed paths.
pub fn judge(title: &str, body: &str, plans: &[&str], paths: &[&str]) -> Verdict {
    if !paths.iter().any(|p| is_harness_path(p)) {
        return Verdict::NotHarness;
    }
    let mut texts = vec![body];
    texts.extend_from_slice(plans);
    if let Some(reason) = texts
        .iter()
        .find_map(|t| labelled(t, "Exempt").into_iter().next())
    {
        return Verdict::Exempt(reason);
    }
    if let Some(ty) = title_type(title) {
        if !matches!(ty, "fix" | "hotfix") {
            return Verdict::ExemptByType(ty.to_string());
        }
    }
    let has = |label| texts.iter().any(|t| !labelled(t, label).is_empty());
    let missing: Vec<&'static str> = [("Cause", "Cause:"), ("Target", "Target:")]
        .into_iter()
        .filter(|(label, _)| !has(label))
        .map(|(_, shown)| shown)
        .collect();
    if missing.is_empty() {
        Verdict::Named
    } else {
        Verdict::Refused(missing)
    }
}

const USAGE: &str = concat!(
    "usage: ",
    greenbelay_guard::bin!(),
    " change-cause --title <title> [--body-file <file>|-] [--quiet] [--json]\n",
    "                     (--base <ref> | [--path <path>]... [--plan-file <file>]...)\n",
    "\n",
    "A fix to a harness part names `Cause:` and `Target:`, or `Exempt: <reason>`,\n",
    "in the body or a changed plan (decisions ADR-0079).\n",
    "exit: 0 not refused, 1 refused, 2 usage, 3 an I/O or git failure (never 0)\n"
);

#[derive(Default)]
struct Opts {
    title: Option<String>,
    body_file: Option<String>,
    base: Option<String>,
    paths: Vec<String>,
    plan_files: Vec<String>,
    json: bool,
    quiet: bool,
}

fn parse(args: &[OsString]) -> Result<Opts, String> {
    let mut o = Opts::default();
    let mut it = args.iter().map(|a| a.to_string_lossy().into_owned());
    while let Some(a) = it.next() {
        let mut value = |what: &str| it.next().ok_or_else(|| format!("{what} needs a value"));
        match a.as_str() {
            "--title" => o.title = Some(value("--title")?),
            "--body-file" => o.body_file = Some(value("--body-file")?),
            "--base" => o.base = Some(value("--base")?),
            "--path" => o.paths.push(value("--path")?),
            "--plan-file" => o.plan_files.push(value("--plan-file")?),
            "--json" => o.json = true,
            "--quiet" => o.quiet = true,
            other => return Err(format!("unknown argument `{other}`")),
        }
    }
    if o.title.is_none() {
        return Err("--title is required".into());
    }
    if o.base.is_some() && (!o.paths.is_empty() || !o.plan_files.is_empty()) {
        return Err("--base cannot be combined with --path or --plan-file".into());
    }
    if o.base.is_none() && o.paths.is_empty() {
        return Err("name the changed paths: --base <ref> or --path <path>".into());
    }
    if o.body_file.as_deref() == Some("-") && std::io::stdin().is_terminal() {
        return Err("--body-file - needs a piped body; give --body-file FILE or pipe it in".into());
    }
    Ok(o)
}

fn read(path: &str) -> Result<String, String> {
    if path == "-" {
        let mut s = String::new();
        std::io::stdin()
            .read_to_string(&mut s)
            .map_err(|e| format!("cannot read the body from stdin: {e}"))?;
        return Ok(s);
    }
    std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))
}

/// `git diff -z --name-only --no-renames <base>...HEAD`, split on NUL.
fn changed_paths(base: &str) -> Result<Vec<String>, String> {
    let out = Command::new("git")
        .args(["diff", "-z", "--name-only", "--no-renames"])
        .arg(format!("{base}...HEAD"))
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git diff {base}...HEAD failed: {}\n  fix: git fetch --unshallow, or git fetch origin {base}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(out
        .stdout
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| String::from_utf8_lossy(p).into_owned())
        .collect())
}

fn out_line(stream: &mut impl std::io::Write, text: &str) {
    // A write error, a broken pipe included, ends quietly: the exit code is the verdict.
    let _ = writeln!(stream, "{text}");
}

fn rerun(o: &Opts) -> String {
    let mut s = format!(
        "{} change-cause --title '<title>'",
        greenbelay_guard::bin!()
    );
    if o.body_file.is_some() {
        s.push_str(" --body-file FILE");
    }
    match &o.base {
        Some(b) => s.push_str(&format!(" --base {b}")),
        None => s.push_str(" --path … --plan-file …"),
    }
    s
}

/// The command: exit 0 not refused, 1 refused, 2 usage, 3 I/O or git failure.
pub fn run(args: &[OsString]) -> ExitCode {
    let bin = greenbelay_guard::bin!();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let o = match parse(args) {
        Ok(o) => o,
        Err(why) => {
            eprintln!("{bin}: change-cause: {why}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    let fail = |why: String| {
        eprintln!("{bin}: change-cause: error: {why}");
        ExitCode::from(3)
    };
    let body = match o.body_file.as_deref().map(read).transpose() {
        Ok(b) => b.unwrap_or_default(),
        Err(why) => return fail(why),
    };
    let paths = match &o.base {
        Some(base) => match changed_paths(base) {
            Ok(p) => p,
            Err(why) => return fail(why),
        },
        None => o.paths.clone(),
    };
    let plan_files: Vec<String> = match &o.base {
        Some(_) => plan_paths(&paths.iter().map(String::as_str).collect::<Vec<_>>())
            .into_iter()
            .map(String::from)
            .collect(),
        None => o.plan_files.clone(),
    };
    let mut plans = Vec::new();
    for f in &plan_files {
        match read(f) {
            Ok(t) => plans.push(t),
            // A plan deleted by the change is not an error.
            Err(_) if o.base.is_some() && !Path::new(f).exists() => {}
            Err(why) => return fail(why),
        }
    }
    let title = o.title.as_deref().unwrap_or_default();
    let verdict = judge(
        title,
        &body,
        &plans.iter().map(String::as_str).collect::<Vec<_>>(),
        &paths.iter().map(String::as_str).collect::<Vec<_>>(),
    );
    let matched: Vec<&String> = paths.iter().filter(|p| is_harness_path(p)).collect();
    let mut stdout = std::io::stdout();
    if o.json {
        let (missing, reason) = match &verdict {
            Verdict::Refused(m) => (m.clone(), None),
            Verdict::Exempt(r) | Verdict::ExemptByType(r) => (vec![], Some(r.clone())),
            _ => (vec![], None),
        };
        let v = serde_json::json!({
            "verdict": verdict.word(), "missing": missing,
            "exempt_reason": reason, "paths": matched,
        });
        out_line(&mut stdout, &v.to_string());
    } else if !o.quiet {
        let line = match &verdict {
            Verdict::Named => "ok (named)".to_string(),
            Verdict::NotHarness => "ok (not a harness change)".to_string(),
            Verdict::Exempt(r) => format!("ok (exempt: {r})"),
            Verdict::ExemptByType(t) => format!("ok (exempt: type {t})"),
            Verdict::Refused(m) => format!("refused (missing {})", m.join(" ")),
        };
        if !verdict.refused() {
            out_line(&mut stdout, &format!("{bin}: change-cause: {line}"));
        }
    }
    if verdict.refused() {
        let mut e = std::io::stderr();
        out_line(
            &mut e,
            &format!(
                "{bin}: change-cause: refused: a fix touches the harness but names no\nCause:/Target: (ADR-0079)."
            ),
        );
        for p in matched.iter().take(5) {
            out_line(&mut e, &format!("  {p}"));
        }
        if matched.len() > 5 {
            out_line(&mut e, &format!("  +{} more", matched.len() - 5));
        }
        out_line(
            &mut e,
            "Add to the PR body or the plan:\n  Cause: <what led to the mistake>\n  Target: <harness part>\nor, for another reason:\n  Exempt: <reason>",
        );
        out_line(&mut e, &format!("Then rerun: {}", rerun(&o)));
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOOK: &str = "crates/greenbelay-guard/src/rules/pipe_to_tail.rs";

    #[test]
    fn harness_paths_are_anchored_and_tests_never_match() {
        for p in [
            HOOK,
            "crates/x/src/hooks/a.rs",
            "crates/x/src/assertions/a.rs",
            "plugin/clear-relay/hooks.json",
            ".claude/settings.json",
            "AGENTS.md",
            "skills/foo/SKILL.md",
            "greengate.conf",
            "src/rules/x.rs",
            "hooks/pre.sh",
            "agents/a.md",
        ] {
            assert!(is_harness_path(p), "{p}");
        }
        for p in [
            "docs/rules/x.md",
            "tests/fixtures/a/rules/b",
            "tests/hook.rs",
            "crates/x/tests/corpus/rules/a",
            "crates/x/src/lib.rs",
            "crates/x/src/rules.rs",
            "src/main.rs",
            "CHANGELOG.md",
            "docs/plans/a.md",
            "plugin",
        ] {
            assert!(!is_harness_path(p), "{p}");
        }
    }

    #[test]
    fn a_fix_with_no_labels_is_refused_naming_both() {
        assert_eq!(
            judge("fix(guard): x", "", &[], &[HOOK]),
            Verdict::Refused(vec!["Cause:", "Target:"])
        );
    }

    #[test]
    fn a_missing_target_is_named() {
        assert_eq!(
            judge("fix: x", "Cause: pipe-to-tail", &[], &[HOOK]),
            Verdict::Refused(vec!["Target:"])
        );
    }

    #[test]
    fn both_labels_pass_from_the_body_or_a_plan() {
        let both = "- **Cause:** `whole-file-dump`\n> Target: 5 to 2 a week";
        assert_eq!(judge("fix: x", both, &[], &[HOOK]), Verdict::Named);
        assert_eq!(
            judge("fix: x", "Cause: a", &["Target: b"], &[HOOK]),
            Verdict::Named
        );
    }

    #[test]
    fn an_empty_value_a_midline_label_and_a_fence_do_not_count() {
        for body in [
            "Cause:\nTarget:",
            "see Cause: x and Target: y",
            "```\nCause: a\nTarget: b\n```",
            "- item\n  ~~~\n  Cause: a\n  Target: b\n  ~~~",
        ] {
            assert!(judge("fix: x", body, &[], &[HOOK]).refused(), "{body}");
        }
        assert_eq!(
            judge("fix: x", "```\nx\n```\nCause: a\nTarget: b", &[], &[HOOK]),
            Verdict::Named
        );
    }

    #[test]
    fn exempt_needs_a_reason() {
        assert_eq!(
            judge("fix: x", "Exempt: a rename", &[], &[HOOK]),
            Verdict::Exempt("a rename".into())
        );
        assert!(judge("fix: x", "Exempt:", &[], &[HOOK]).refused());
    }

    #[test]
    fn other_types_are_exempt_and_a_fix_off_the_harness_is_not_judged() {
        assert_eq!(
            judge("feat: x", "", &[], &[HOOK]),
            Verdict::ExemptByType("feat".into())
        );
        assert_eq!(
            judge("fix: x", "", &[], &["src/main.rs"]),
            Verdict::NotHarness
        );
    }

    #[test]
    fn an_unconventional_title_fails_closed() {
        for t in ["Update the hook", "Fix: x", "fix : x"] {
            assert!(judge(t, "", &[], &[HOOK]).refused(), "{t}");
        }
        assert!(judge("hotfix!: x", "", &[], &[HOOK]).refused());
    }

    #[test]
    fn plans_are_selected_by_path() {
        assert_eq!(
            plan_paths(&[
                "docs/plans/a.md",
                "docs/plans/a.reviews.md",
                "docs/x.md",
                "src/a.md"
            ]),
            vec!["docs/plans/a.md"]
        );
    }
}
