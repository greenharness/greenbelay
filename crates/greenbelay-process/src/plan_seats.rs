//! `plan-panel --seats` and `--brief`: the seat prompts of a panel round and
//! the shared brief, as text. Nothing here judges: the round and the brief's
//! key terms are the caller's, and a missing one is an open choice the caller
//! prints, never a guess.

use std::ffi::OsStr;
use std::path::Path;
use std::time::{Duration, Instant};

use crate::bounded_run::run_bounded_for;

use crate::plan_review::{self, Panel, SliceFor};

/// The fixed tail of a round-1 prompt.
pub const TAIL_ROUND_1: &str = "Read the plan at the block's path. Open at most 10 more files or 1,500 lines. Follow your output contract.";
/// The line a round-2 prompt adds after the fixed tail: what the verb cannot
/// print is named.
pub const TAIL_ROUND_2: &str = "Add: that reviewer's round-1 findings and the diff of the plan since round 1. Answer resolved / not resolved / new blocker for each.";
/// The deadline of each external command of the brief.
const DEADLINE: Duration = Duration::from_secs(10);
/// The deadline of the whole brief: every command shares it, so twenty slow
/// resolves cannot add up to minutes.
const TOTAL_DEADLINE: Duration = Duration::from_secs(30);
/// The reason of a source reached after the total deadline is spent.
const TOTAL_EXCEEDED: &str = "total deadline exceeded";
/// The most decision keys the brief resolves.
const MAX_KEYS: usize = 20;
/// The largest file whose lines the brief counts.
const MAX_COUNTED_BYTES: u64 = 1 << 20;

/// The deadline of one command: tests shorten it through the environment.
fn deadline() -> Duration {
    std::env::var(greenbelay_guard::env_var!("BRIEF_DEADLINE_MS"))
        .ok()
        .and_then(|v| v.parse().ok())
        .map(Duration::from_millis)
        .unwrap_or(DEADLINE)
}

/// The total deadline of the brief: tests shorten it through the environment.
fn total_deadline() -> Duration {
    std::env::var(greenbelay_guard::env_var!("BRIEF_TOTAL_DEADLINE_MS"))
        .ok()
        .and_then(|v| v.parse().ok())
        .map(Duration::from_millis)
        .unwrap_or(TOTAL_DEADLINE)
        // The knob only shortens: a huge value would overflow the `Instant`.
        .min(TOTAL_DEADLINE)
}

/// A line that would pass for a seat header is indented, so a splitter sees
/// only the verb's own headers.
fn indent_headers(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        if line.starts_with("=== ") && line.ends_with(" ===") {
            out.push_str("  ");
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// The brief's text made safe to paste: seat-header lines indented, and the
/// slot's literal spelled so it cannot be taken for the slot.
fn defuse(text: &str) -> String {
    indent_headers(text).replace(BRIEF_SLOT, "[shared brief]")
}

/// The line where the shared brief goes in a seat prompt.
pub const BRIEF_SLOT: &str = "{shared brief}";

/// The lines under `Your slice:` and the block of one seat, as `plan-sha
/// --block` prints them for it.
fn seat_block(
    path: &Path,
    text: &str,
    sha: &str,
    role: &str,
    sliced: bool,
) -> Result<Vec<String>, String> {
    let lang = role.strip_prefix("lang:");
    let cut = if sliced {
        match plan_review::slice_for(text, role).map_err(|e| e.to_string())? {
            SliceFor::Slice(s) => Some(s),
            SliceFor::WholeBody(_) => None,
        }
    } else {
        None
    };
    let mut out = vec![plan_review::block(
        path,
        sha,
        lang,
        cut.as_ref().map(|s| s.sha.as_str()),
    )];
    if let Some(s) = &cut {
        out.push(plan_review::slice_note(&s.kept));
    }
    Ok(out)
}

/// One section per seat the panel needs, in the order `plan-panel` lists them.
pub fn seats(
    plan_file: &Path,
    text: &str,
    panel: &Panel,
    round: u8,
    with_brief: bool,
) -> Result<String, String> {
    if round != 1 && round != 2 {
        return Err(format!("round {round}: only 1 or 2"));
    }
    let path = plan_review::real(plan_file);
    let mut out = String::new();
    for role in &panel.needed {
        let sliced = panel.sliced.contains(role);
        let mut head = match plan_review::agent_for(role) {
            (agent, Some(lang)) => format!("{agent} --lang {lang}"),
            (agent, None) => agent,
        };
        if sliced {
            head.push_str(&format!(" --slice {role}"));
        }
        out.push_str(&format!("=== {head} ===\n"));
        for line in seat_block(&path, text, &panel.sha, role, sliced)? {
            out.push_str(indent_headers(&line).trim_end_matches('\n'));
            out.push('\n');
        }
        out.push_str(&format!("Round {round}.\n"));
        if with_brief {
            out.push_str(BRIEF_SLOT);
            out.push('\n');
        }
        out.push_str(TAIL_ROUND_1);
        out.push('\n');
        if round == 2 {
            out.push_str(TAIL_ROUND_2);
            out.push('\n');
        }
    }
    Ok(out)
}

/// One unavailable source: its line in the brief, and the same on stderr.
struct Gaps(Vec<String>);

impl Gaps {
    fn line(&mut self, source: &str, why: impl std::fmt::Display) -> String {
        let line = format!("unavailable: {source}: {why}");
        self.0.push(line.clone());
        format!("{line}\n")
    }
}

/// An argv spawn with no shell, stdin null and a deadline: the command's own,
/// cut to what is left of the brief's total `end`. The first stderr line is
/// the reason a non-zero exit gives.
fn run(program: &OsStr, dir: &Path, args: &[&str], end: Instant) -> Result<String, String> {
    let name = program.to_string_lossy();
    let left = end.saturating_duration_since(Instant::now());
    if left.is_zero() {
        return Err(TOTAL_EXCEEDED.to_string());
    }
    let ran = run_bounded_for(program, &name, dir, args, &[], deadline().min(left))
        .map_err(|e| e.to_string())?;
    if !ran.status.success() {
        return Err(format!(
            "{}: {}",
            ran.status,
            ran.stderr.lines().next().unwrap_or("").trim()
        ));
    }
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

fn greentopo_program() -> std::ffi::OsString {
    std::env::var_os(greenbelay_guard::env_var!("GREENTOPO"))
        .filter(|p| !p.is_empty())
        .unwrap_or_else(|| "greentopo".into())
}

/// The keys of a `greentopo relevant` ranking, in its order: the lines that
/// start with a score and then a key.
fn ranked_keys(out: &str) -> Vec<String> {
    out.lines()
        .filter_map(|l| {
            let mut w = l.split_whitespace();
            let (score, key) = (w.next()?, w.next()?);
            score.parse::<f64>().ok()?;
            Some(key.to_string())
        })
        .collect()
}

/// The decisions block: the first verdict line of each key `relevant` names.
fn decisions(dir: &Path, query: &str, gaps: &mut Gaps, end: Instant) -> String {
    let program = greentopo_program();
    let relevant_said = match run(
        &program,
        dir,
        &[
            "relevant",
            "--top",
            &(MAX_KEYS + 1).to_string(),
            "--text",
            query,
        ],
        end,
    ) {
        Ok(o) => o,
        Err(why) => return gaps.line("greentopo relevant", why),
    };
    let keys = ranked_keys(&relevant_said);
    if keys.is_empty() {
        let said = relevant_said.trim();
        return if said.is_empty() || said.contains("nothing in this corpus matched") {
            "none named\n".to_string()
        } else {
            gaps.line("greentopo relevant", "unparseable output")
        };
    }
    let mut out = String::new();
    let more_keys = keys.len() > MAX_KEYS;
    for key in keys.into_iter().take(MAX_KEYS) {
        if key.starts_with('-') {
            out.push_str(&gaps.line(
                &format!("greentopo resolve {key:?}"),
                "starts with \"-\", not passed",
            ));
            continue;
        }
        match run(&program, dir, &["resolve", &key], end) {
            Ok(o) => {
                let line = o.lines().next().unwrap_or("").trim();
                let cut: String = line.chars().take(400).collect();
                let more = if cut.len() < line.len() { " …" } else { "" };
                out.push_str(&format!("- {key}: {cut}{more}\n"));
            }
            Err(why) => out.push_str(&gaps.line(&format!("greentopo resolve {key}"), why)),
        }
    }
    if more_keys {
        out.push_str(&gaps.line("greentopo relevant", "truncated"));
    }
    out
}

/// A path the plan names that stays inside its repository.
fn inside(p: &str) -> bool {
    let path = Path::new(p);
    // A leading separator is rooted on every platform, `/etc/x` on Windows too.
    !p.starts_with(['/', '\\'])
        && path.is_relative()
        && !path.components().any(|c| {
            matches!(
                c,
                std::path::Component::ParentDir | std::path::Component::Prefix(_)
            )
        })
}

/// The shared brief, a function of the plan, the repositories' `origin/HEAD`
/// and greentopo's answers, all within one total deadline. A source that
/// cannot be read is one `unavailable:` line, also returned in the second part
/// for stderr.
pub fn brief(
    text: &str,
    panel: &Panel,
    header: &str,
    terms: &str,
) -> Result<(String, Vec<String>), String> {
    let meta = plan_review::meta(text)?;
    let root = plan_review::root();
    let dirs: Vec<(String, std::path::PathBuf)> = meta
        .repos
        .iter()
        .map(|r| {
            let dir = match &root {
                Some(root) => plan_review::locate(root, r),
                None => std::path::PathBuf::from(r),
            };
            (r.clone(), dir)
        })
        .collect();
    let mut gaps = Gaps(Vec::new());
    let end = Instant::now() + total_deadline();
    let mut out = format!("Panel: {header}\n");
    for (name, dir) in &dirs {
        out.push_str(&format!("Top level of {name} (origin/HEAD):\n"));
        match run(
            OsStr::new("git"),
            dir,
            &["ls-tree", "--name-only", "origin/HEAD"],
            end,
        ) {
            Ok(o) => out.push_str(&format!("{}\n", o.lines().collect::<Vec<_>>().join(" "))),
            Err(why) => out.push_str(&gaps.line(&format!("git ls-tree {name}"), why)),
        }
    }
    let title = plan_review::title(text).unwrap_or_default();
    let query = format!("{title} {terms}");
    let first = dirs
        .first()
        .map(|(_, d)| d.as_path())
        .unwrap_or(Path::new("."));
    out.push_str("Decisions the plan bears on (greentopo):\n");
    out.push_str(&decisions(first, query.trim(), &mut gaps, end));
    out.push_str("Files the plan names, with line counts:\n");
    let named = crate::file_types::named_paths(text);
    if named.is_empty() {
        out.push_str("none named\n");
    }
    for p in &named {
        out.push_str(&count_lines(p, &dirs, &meta.repos, &mut gaps));
    }
    if panel.classes.iter().any(|c| c == "ui") && design_lookup_installed() {
        out.push_str("Design lookup: run the design-system-lookup agent once on the plan and add its design-lookup block to every seat.\n");
    }
    Ok((format!("=== shared brief ===\n{}", defuse(&out)), gaps.0))
}

fn design_lookup_installed() -> bool {
    let dir = std::env::var_os("CLAUDE_CONFIG_DIR")
        .filter(|d| !d.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".claude")));
    dir.is_some_and(|d| d.join("agents/design-system-lookup.md").is_file())
}

/// A file that is not there: the next repository may have it.
fn absent(e: &std::io::Error) -> bool {
    matches!(
        e.kind(),
        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
    )
}

/// The line count of one named file, read only inside the repositories.
fn count_lines(
    p: &str,
    dirs: &[(String, std::path::PathBuf)],
    repos: &[String],
    gaps: &mut Gaps,
) -> String {
    if !inside(p) {
        return gaps.line("file", format!("{p}: outside repository"));
    }
    for (name, dir) in dirs {
        let f = dir.join(p);
        let unreadable = |gaps: &mut Gaps, e: std::io::Error| {
            gaps.line("file", format!("{name}/{p}: unreadable: {e}"))
        };
        let real = match f.canonicalize() {
            Ok(r) => r,
            Err(e) if absent(&e) => continue,
            Err(e) => return unreadable(gaps, e),
        };
        let base = match dir.canonicalize() {
            Ok(b) => b,
            Err(e) if absent(&e) => continue,
            Err(e) => return gaps.line("file", format!("{p}: repository {name} unreadable: {e}")),
        };
        if !real.starts_with(&base) {
            return gaps.line("file", format!("{p}: outside repository"));
        }
        let meta = match std::fs::metadata(&real) {
            Ok(m) => m,
            Err(e) if absent(&e) => continue,
            Err(e) => return unreadable(gaps, e),
        };
        if !meta.is_file() {
            continue;
        }
        if meta.len() > MAX_COUNTED_BYTES {
            return gaps.line("file", format!("{name}/{p}: truncated"));
        }
        let mut b = Vec::new();
        let read = std::fs::File::open(&real).and_then(|f| {
            std::io::Read::read_to_end(&mut std::io::Read::take(f, MAX_COUNTED_BYTES), &mut b)
        });
        match read {
            Ok(_) => {
                let n = b.iter().filter(|c| **c == b'\n').count()
                    + usize::from(b.last().is_some_and(|c| *c != b'\n'));
                return format!("{name}/{p}: {n} lines\n");
            }
            Err(e) if absent(&e) => continue,
            Err(e) => return unreadable(gaps, e),
        }
    }
    gaps.line("file", format!("{p}: not found in {}", repos.join(", ")))
}

#[cfg(test)]
mod tests {
    use super::defuse;

    #[test]
    fn a_spent_total_deadline_spawns_nothing() {
        let past = std::time::Instant::now();
        let got = super::run(
            std::ffi::OsStr::new("/nonexistent/never-spawned"),
            std::path::Path::new("."),
            &[],
            past,
        );
        assert_eq!(got, Err(super::TOTAL_EXCEEDED.to_string()));
    }

    #[test]
    fn a_line_that_looks_like_a_seat_header_is_indented() {
        assert_eq!(defuse("=== x ===\nok\n"), "  === x ===\nok\n");
        assert_eq!(defuse("a === b\n"), "a === b\n");
    }

    #[test]
    fn only_a_path_inside_the_repository_is_read() {
        assert!(super::inside("src/main.rs"));
        assert!(!super::inside("../outside.rs"));
        assert!(!super::inside("/etc/passwd"));
    }

    #[test]
    fn a_drive_or_unc_prefix_is_not_inside() {
        assert_eq!(super::inside("C:foo"), !cfg!(windows));
        assert_eq!(super::inside("C:\\x"), !cfg!(windows));
        assert!(!super::inside("\\foo"));
        assert!(!super::inside("\\\\?\\x"));
    }
}
