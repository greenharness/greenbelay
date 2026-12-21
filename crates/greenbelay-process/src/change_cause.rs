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
use std::path::{Component, Path, PathBuf};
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
/// The conventional types that are another reason (ADR-0079): a feature, a
/// rename, a fix to the guidance itself. Any other type is judged as a fix.
const EXEMPT_TYPES: [&str; 10] = [
    "feat", "refactor", "docs", "chore", "test", "build", "ci", "style", "perf", "revert",
];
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
        let trimmed = line.trim_start();
        let mark = ["```", "~~~"].into_iter().find(|m| trimmed.starts_with(m));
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
        let trimmed = trimmed.trim_start_matches(['>', '-', '*', '+', ' ', '\t']);
        let trimmed = trimmed
            .strip_prefix("[ ]")
            .or_else(|| trimmed.strip_prefix("[x]"))
            .unwrap_or(trimmed)
            .trim_start_matches(['*', ' ']);
        let Some(head) = trimmed
            .get(..label.len())
            .filter(|h| h.eq_ignore_ascii_case(label))
        else {
            continue;
        };
        let rest = trimmed[head.len()..].trim_start_matches('*');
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
        if EXEMPT_TYPES.contains(&ty) {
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
    "                     (--base <ref> | --path <path>... [--plan-file <file>]...)\n",
    "\n",
    "A fix to a harness part names `Cause:` and `Target:`, or `Exempt: <reason>`,\n",
    "in the body or a changed plan (decisions ADR-0079; docs/change-cause.md).\n",
    "exit: 0 not refused, 1 refused, 2 usage, 3 an I/O or git failure (never 0)\n"
);

struct Opts {
    title: String,
    body_file: Option<String>,
    base: Option<String>,
    paths: Vec<String>,
    plan_files: Vec<String>,
    json: bool,
    quiet: bool,
}

/// Where standard input comes from: a terminal cannot supply a body.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stdin {
    Terminal,
    Piped,
}

impl Stdin {
    fn of_process() -> Stdin {
        if std::io::stdin().is_terminal() {
            Stdin::Terminal
        } else {
            Stdin::Piped
        }
    }
}

/// What the arguments ask for.
enum Parsed {
    Help,
    Run(Opts),
}

fn parse(args: &[OsString], stdin: Stdin) -> Result<Parsed, String> {
    let mut title = None;
    let mut opts = Opts {
        title: String::new(),
        body_file: None,
        base: None,
        paths: Vec::new(),
        plan_files: Vec::new(),
        json: false,
        quiet: false,
    };
    let mut words = Vec::new();
    for arg in args {
        let word = arg
            .to_str()
            .ok_or_else(|| format!("argument {arg:?} is not UTF-8"))?;
        words.push(word.to_string());
    }
    let mut remaining = words.into_iter();
    while let Some(word) = remaining.next() {
        // `--name=value` is `--name value`.
        let (name, inline) = match word.split_once('=') {
            Some((name, value)) if name.starts_with("--") => {
                (name.to_string(), Some(value.to_string()))
            }
            _ => (word.clone(), None),
        };
        let mut value = |what: &str| {
            inline
                .clone()
                .or_else(|| remaining.next())
                .ok_or_else(|| format!("{what} needs a value"))
        };
        match name.as_str() {
            "--help" | "-h" => return Ok(Parsed::Help),
            "--title" => title = Some(value("--title")?),
            "--body-file" => opts.body_file = Some(value("--body-file")?),
            "--base" => opts.base = Some(value("--base")?),
            "--path" => opts.paths.push(value("--path")?),
            "--plan-file" => opts.plan_files.push(value("--plan-file")?),
            "--json" | "--quiet" if inline.is_some() => {
                return Err(format!("{name} takes no value"));
            }
            "--json" => opts.json = true,
            "--quiet" => opts.quiet = true,
            other => return Err(format!("unknown argument `{other}`")),
        }
    }
    opts.title = title.ok_or("--title is required")?;
    if opts
        .base
        .as_deref()
        .is_some_and(|base| base.starts_with('-'))
    {
        return Err("--base takes a ref, not an option".into());
    }
    if opts.base.is_some() && (!opts.paths.is_empty() || !opts.plan_files.is_empty()) {
        return Err("--base cannot be combined with --path or --plan-file".into());
    }
    if opts.base.is_none() && opts.paths.is_empty() {
        return Err("name the changed paths: --base <ref> or --path <path>".into());
    }
    if opts.body_file.as_deref() == Some("-") && stdin == Stdin::Terminal {
        return Err(
            "--body-file - needs a piped body; give --body-file <file> or pipe it in".into(),
        );
    }
    Ok(Parsed::Run(opts))
}

fn read(path: &Path) -> Result<String, String> {
    if path == Path::new("-") {
        let mut text = String::new();
        std::io::stdin()
            .read_to_string(&mut text)
            .map_err(|e| format!("cannot read the body from stdin: {e}"))?;
        return Ok(text);
    }
    std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
}

/// The repository root and the paths `git diff -z --name-only --no-renames
/// <base>...HEAD` lists, split on NUL. A deleted file is a changed path: removing
/// a hook is a harness change.
fn changed_paths(base: &str) -> Result<(PathBuf, Vec<String>), String> {
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .args(args)
            .output()
            .map_err(|e| format!("cannot run git: {e}"))?;
        if out.status.success() {
            Ok(out.stdout)
        } else {
            Err(format!(
                "git {} failed: {}\n  fix: check the ref name; in a shallow clone run git fetch --unshallow",
                args.join(" "),
                String::from_utf8_lossy(&out.stderr).trim()
            ))
        }
    };
    let top = git(&["rev-parse", "--show-toplevel"])?;
    let top = PathBuf::from(String::from_utf8_lossy(&top).trim());
    let range = format!("{base}...HEAD");
    let listed = git(&["diff", "-z", "--name-only", "--no-renames", &range])?;
    let paths = listed
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .collect();
    Ok((top, paths))
}

/// Writes one line. A broken pipe ends quietly (the exit code is the
/// verdict); any other write error is reported by the caller as exit 3.
fn out_line(stream: &mut impl std::io::Write, text: &str) -> Result<(), String> {
    match writeln!(stream, "{text}") {
        Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => Err(format!("cannot write: {e}")),
        _ => Ok(()),
    }
}

fn rerun(opts: &Opts) -> String {
    let mut line = format!(
        "{} change-cause --title '<title>'",
        greenbelay_guard::bin!()
    );
    if opts.body_file.is_some() {
        line.push_str(" --body-file <file>");
    }
    match &opts.base {
        Some(base) => line.push_str(&format!(" --base {base}")),
        None => line.push_str(" --path <path> --plan-file <file>"),
    }
    line
}

/// The command: exit 0 not refused, 1 refused, 2 usage, 3 I/O or git failure.
pub fn run(args: &[OsString]) -> ExitCode {
    match run_checked(args) {
        Ok(code) => code,
        Err(why) => {
            eprintln!("{}: change-cause: error: {why}", greenbelay_guard::bin!());
            ExitCode::from(3)
        }
    }
}

fn run_checked(args: &[OsString]) -> Result<ExitCode, String> {
    let bin = greenbelay_guard::bin!();
    let opts = match parse(args, Stdin::of_process()) {
        Ok(Parsed::Help) => {
            out_line(&mut std::io::stdout(), USAGE.trim_end())?;
            return Ok(ExitCode::SUCCESS);
        }
        Ok(Parsed::Run(opts)) => opts,
        Err(why) => {
            eprintln!("{bin}: change-cause: {why}\n\n{USAGE}");
            return Ok(ExitCode::from(2));
        }
    };
    let body = match &opts.body_file {
        Some(file) => read(Path::new(file))?,
        None => String::new(),
    };
    let (root, paths, plan_files) = match &opts.base {
        Some(base) => {
            let (root, paths) = changed_paths(base)?;
            let refs: Vec<&str> = paths.iter().map(String::as_str).collect();
            let plans = plan_paths(&refs).into_iter().map(String::from).collect();
            (root, paths, plans)
        }
        None => (PathBuf::new(), opts.paths.clone(), opts.plan_files.clone()),
    };
    let mut plans = Vec::new();
    for file in &plan_files {
        let full = root.join(file);
        // Under --base a plan the change deleted is gone from the tree.
        if opts.base.is_some() && !full.exists() {
            continue;
        }
        plans.push(read(&full)?);
    }
    let path_refs: Vec<&str> = paths.iter().map(String::as_str).collect();
    let plan_refs: Vec<&str> = plans.iter().map(String::as_str).collect();
    let verdict = judge(&opts.title, &body, &plan_refs, &path_refs);
    let matched: Vec<&String> = paths.iter().filter(|path| is_harness_path(path)).collect();
    let mut stdout = std::io::stdout();
    let mut stderr = std::io::stderr();
    if opts.json {
        let (missing, reason) = match &verdict {
            Verdict::Refused(missing) => (missing.clone(), None),
            Verdict::Exempt(reason) | Verdict::ExemptByType(reason) => {
                (Vec::new(), Some(reason.as_str()))
            }
            Verdict::NotHarness | Verdict::Named => (Vec::new(), None),
        };
        let json = serde_json::json!({
            "verdict": verdict.word(), "missing": missing,
            "exempt_reason": reason, "paths": matched,
        });
        out_line(&mut stdout, &json.to_string())?;
    } else if !opts.quiet {
        let line = match &verdict {
            Verdict::Named => Some("ok (named)".to_string()),
            Verdict::NotHarness => Some("ok (not a harness change)".to_string()),
            Verdict::Exempt(reason) => Some(format!("ok (exempt: {reason})")),
            Verdict::ExemptByType(ty) => Some(format!("ok (exempt: type {ty})")),
            Verdict::Refused(_) => None,
        };
        if let Some(line) = line {
            out_line(&mut stdout, &format!("{bin}: change-cause: {line}"))?;
        }
    }
    if let Verdict::Refused(missing) = &verdict {
        let _ = out_line(
            &mut stderr,
            &format!(
                "{bin}: change-cause: refused: a fix touches the harness\nand misses {} (ADR-0079, docs/change-cause.md)",
                missing.join(" ")
            ),
        ); // the refusal exits 1 even when stderr is closed
        for path in matched.iter().take(5) {
            let _ = out_line(&mut stderr, &format!("  {path}")); // the refusal exits 1 even when stderr is closed
        }
        if matched.len() > 5 {
            let more = format!("  +{} more", matched.len() - 5);
            let _ = out_line(&mut stderr, &more); // the refusal exits 1 even when stderr is closed
        }
        let _ = out_line(
            &mut stderr,
            "Add to the PR body or the plan:\n  Cause: <the cause, as its owner spells it: a rule name>\n  Target: <its count, and what it should fall to>\nor, for another reason:\n  Exempt: <reason>",
        ); // the refusal exits 1 even when stderr is closed
        let _ = out_line(&mut stderr, &format!("Then rerun: {}", rerun(&opts))); // the refusal exits 1 even when stderr is closed
        return Ok(ExitCode::from(1));
    }
    Ok(ExitCode::SUCCESS)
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
        for title in [
            "Update the hook",
            "Fix: x",
            "fix : x",
            "bugfix: x",
            "fixup: x",
        ] {
            assert!(judge(title, "", &[], &[HOOK]).refused(), "{title}");
        }
        assert!(judge("hotfix!: x", "", &[], &[HOOK]).refused());
    }

    fn words(list: &[&str]) -> Vec<OsString> {
        list.iter().map(OsString::from).collect()
    }

    #[test]
    fn long_options_take_an_equals_and_help_is_not_a_value() {
        let Ok(Parsed::Run(opts)) = parse(&words(&["--title=fix: x", "--path=a"]), Stdin::Piped)
        else {
            panic!("--name=value parses");
        };
        assert_eq!((opts.title.as_str(), opts.paths.len()), ("fix: x", 1));
        let Ok(Parsed::Run(opts)) = parse(&words(&["--title", "-h", "--path", "a"]), Stdin::Piped)
        else {
            panic!("-h after --title is its value");
        };
        assert_eq!(opts.title, "-h");
        assert!(matches!(
            parse(&words(&["-h"]), Stdin::Piped),
            Ok(Parsed::Help)
        ));
    }

    #[test]
    fn usage_errors() {
        for args in [
            &["--path", "a"][..],
            // A flag that takes no value rejects one.
            &["--title", "t", "--path", "a", "--json=x"],
            &["--title", "t", "--path", "a", "--quiet=x"],
            &["--title", "t"],
            &["--title", "t", "--base", "-x"],
            &["--title", "t", "--base", "m", "--path", "a"],
            &["--title", "t", "--path", "a", "--body-file", "-"],
        ] {
            // A terminal stdin makes `--body-file -` a usage error.
            assert!(parse(&words(args), Stdin::Terminal).is_err(), "{args:?}");
        }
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
