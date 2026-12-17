//! `greenbelay plan-review section`: fills the two mechanical lines of a
//! plan's `## Review panel` section, the `📍` counts line and the
//! `**Verdicts:**` line, from `counts=`, the recorded verdicts and the ledger
//! (docs/plans/2026-12-17-plan-review-section-verb.md).
//!
//! The `👉 **Decide:**` and `**Changed by review:**` lines are the agent's:
//! the verb never writes them and names the missing ones as an open choice.
//! The section is outside `plan-sha`, so the body sha is the same before and
//! after, and the machine comment stays the last line.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use greenbelay_guard::names::BIN;
use serde_json::Value;

use crate::plan_review::{self, Counts};
use crate::plan_text::{Fence, REVIEW_SECTION};
use crate::review_outcomes::{is_disposition_schema, is_outcome_schema, read_rows};

pub const USAGE: &str = concat!(
    "\
usage: ",
    greenbelay_guard::bin!(),
    " plan-review section <plan.md> [--next <action>]

Fill the `📍` counts line and the `**Verdicts:**` line of the plan's
`## Review panel` section from `counts=`, the plan's recorded reviews and the
ledger. An existing line is replaced in place; a missing one is inserted
(`📍` after the Decide line, else after a `⚠ unreviewed` line, else after the
heading; `**Verdicts:**` after the Changed-by line, else after `📍`). Nothing
else in the file changes, so the plan's body sha is the same before and after.

The Decide and Changed-by lines are yours: the verb never writes them. When one
is missing, or the `next:` action is unknown, stdout is one JSON line,
{\"open\":[\"decide\",\"changed-by\",\"next\"]} (the missing ones), and the exit is
still 0 (the file is written and nothing failed; `plan-review record` exits 3
because it writes nothing). With nothing open stdout is empty. stderr is one
plain status line.

`next` is `--next`, else the existing line's `next:`, else the clause is left
out. The verdicts are those of the top recorded round, one per role; `carried`
counts findings (across rounds) whose latest disposition note starts with the
word `carried`. The ledger holds no finding kind, so the `remove`/`merge`
clause is not written: add it by hand when it applies.

Exit 1: no `## Review panel` heading, no `repos=` in the machine comment, no
recorded reviews of the plan, an I/O error, or the plan changed while it was
read. Exit 2: usage. stdin is never read.
"
);

/// Words at which the `📍` line starts dropping its optional parts.
const WORD_BUDGET: usize = 20;

/// What the ledger says about one plan.
#[derive(Debug, Default, PartialEq)]
pub struct Ledger {
    /// The top round, one seat per role: `(role, model)`.
    pub seats: Vec<(String, String)>,
    /// Verdict -> seats, over the top round.
    pub verdicts: BTreeMap<String, usize>,
    /// Findings, across rounds, whose latest disposition note is `carried…`.
    pub carried: usize,
}

fn text<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v.get(k).and_then(|x| x.as_str())
}

/// Whether `note` starts with the whole word `carried`, ignoring case.
fn is_carried(note: &str) -> bool {
    let n = note.trim_start();
    n.get(..7)
        .is_some_and(|w| w.eq_ignore_ascii_case("carried"))
        && !n[7..].starts_with(|c: char| c.is_alphanumeric() || c == '_')
}

/// The plan's rows of `rows`: by `plan_id` when the plan has one, else by
/// `plan_path`. A plan with no rows is `Err`.
pub fn gather(rows: &[Value], plan_id: Option<&str>, plan_path: &str) -> Result<Ledger, String> {
    let mine = |r: &Value| match plan_id {
        Some(id) => text(r, "plan_id") == Some(id),
        None => text(r, "plan_path") == Some(plan_path),
    };
    let reviews: Vec<&Value> = rows
        .iter()
        .filter(|r| text(r, "schema").is_some_and(is_outcome_schema) && mine(r))
        .collect();
    let Some(top) = reviews
        .iter()
        .filter_map(|r| r.get("round").and_then(|n| n.as_u64()))
        .max()
    else {
        return Err("no recorded reviews of this plan; run: greenbelay plan-review record <plan> --accept ...".into());
    };
    // The latest row per role of the top round.
    let mut seats: BTreeMap<&str, &Value> = BTreeMap::new();
    for r in reviews
        .iter()
        .filter(|r| r.get("round").and_then(|n| n.as_u64()) == Some(top))
    {
        if let Some(role) = text(r, "role") {
            seats.insert(role, r);
        }
    }
    let mut verdicts = BTreeMap::new();
    let mut listed = Vec::new();
    for (role, r) in &seats {
        let model = text(r, "model").unwrap_or("").trim_start_matches("claude-");
        listed.push(((*role).to_string(), model.to_string()));
        if let Some(v) = text(r, "verdict") {
            *verdicts.entry(v.to_string()).or_insert(0) += 1;
        }
    }
    // Carried: the latest note per finding (role, n), over every round, in
    // ledger order; a disposition row names its reviewer by agent id.
    let agents: BTreeMap<&str, &str> = reviews
        .iter()
        .filter_map(|r| Some((text(r, "agent_id")?, text(r, "role")?)))
        .collect();
    let mut notes: BTreeMap<(String, u64), bool> = BTreeMap::new();
    for r in rows {
        let schema = text(r, "schema").unwrap_or("");
        if is_outcome_schema(schema) && mine(r) {
            let role = text(r, "role").unwrap_or("");
            for f in r
                .get("findings")
                .and_then(|f| f.as_array())
                .into_iter()
                .flatten()
            {
                if let (Some(n), Some(note)) =
                    (f.get("n").and_then(|n| n.as_u64()), text(f, "note"))
                {
                    notes.insert((role.to_string(), n), is_carried(note));
                }
            }
        } else if is_disposition_schema(schema) {
            let role = text(r, "agent_id").and_then(|a| agents.get(a)).copied();
            if let (Some(role), Some(n)) = (role, r.get("n").and_then(|n| n.as_u64())) {
                // A disposition row without a note clears an earlier one.
                notes.insert(
                    (role.to_string(), n),
                    text(r, "note").is_some_and(is_carried),
                );
            }
        }
    }
    Ok(Ledger {
        seats: listed,
        verdicts,
        carried: notes.values().filter(|c| **c).count(),
    })
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The counts of the `📍` line in words, dropping what the skill drops first
/// while the line is over budget: `words`, merge candidates, then the
/// repository names past three (`N repos`). PRs equal to the repository count
/// are always left out, and zero counts never show.
fn panel_line(
    repos: &[String],
    c: &Counts,
    next: Option<&str>,
    seats: &[(String, String)],
) -> String {
    let render = |words: bool, merge: bool, names: bool| {
        let mut parts: Vec<String> = Vec::new();
        parts.push(if names || repos.len() <= 3 {
            repos.join(", ")
        } else {
            format!("{} repos", repos.len())
        });
        let mut push = |n: usize, one: &str, many: &str| {
            if n > 0 {
                parts.push(plural(n, one, many));
            }
        };
        push(c.phases, "phase", "phases");
        if c.prs != repos.len() {
            push(c.prs, "PR", "PRs");
        }
        push(c.releases, "release", "releases");
        push(c.person, "decision", "decisions");
        push(c.steps, "step for you", "steps for you");
        if merge {
            push(
                c.merge_candidates.len(),
                "merge candidate",
                "merge candidates",
            );
        }
        if words {
            push(c.words, "word", "words");
        }
        if let Some(n) = next {
            parts.push(format!("next: {n}"));
        }
        let models: std::collections::BTreeSet<&str> =
            seats.iter().map(|(_, m)| m.as_str()).collect();
        let roles = if models.len() == 1 && !models.contains("") {
            format!(
                "{} ({})",
                seats
                    .iter()
                    .map(|(r, _)| r.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
                models.iter().next().unwrap_or(&"")
            )
        } else {
            seats
                .iter()
                .map(|(r, m)| {
                    if m.is_empty() {
                        r.clone()
                    } else {
                        format!("{r} ({m})")
                    }
                })
                .collect::<Vec<_>>()
                .join(", ")
        };
        format!("📍 {}. Panel: {roles}.", parts.join(" · "))
    };
    let budget = |l: &str| l.split_whitespace().filter(|w| *w != "·").count();
    for (words, merge, names) in [
        (true, true, true),
        (false, true, true),
        (false, false, true),
        (false, false, false),
    ] {
        let line = render(words, merge, names);
        if budget(&line) <= WORD_BUDGET {
            return line;
        }
    }
    render(false, false, false)
}

/// `**Verdicts:** 2 approve-with-changes, 1 approve; 3 carried; words 776 →
/// 900 (×1.16).`
fn verdict_line(l: &Ledger, c: &Counts) -> String {
    let mut by_count: Vec<(&String, &usize)> = l.verdicts.iter().collect();
    by_count.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    let verdicts = if by_count.is_empty() {
        "no verdicts".to_string()
    } else {
        by_count
            .iter()
            .map(|(v, n)| format!("{n} {v}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let words = match c.round1_words {
        Some(first) if first > 0 => format!(
            "words {first} → {} (×{:.2})",
            c.words,
            c.words as f64 / first as f64
        ),
        _ => format!("words {}", c.words),
    };
    format!("**Verdicts:** {verdicts}; {} carried; {words}.", l.carried)
}

/// What the plan's `📍` line says after `next:`, if anything.
pub fn existing_next(text: &str) -> Option<String> {
    let line = text.lines().find(|l| l.trim_start().starts_with('📍'))?;
    let after = &line[line.find("next: ")? + "next: ".len()..];
    let end = after.find(". Panel:").or_else(|| after.rfind('.'))?;
    let next = after[..end].trim();
    (!next.is_empty()).then(|| next.to_string())
}

/// The plan text with its two lines written, and what is still open.
#[derive(Debug, PartialEq)]
pub struct Spliced {
    pub text: String,
    pub open: Vec<&'static str>,
}

fn starts(line: &str, marks: &[&str]) -> bool {
    let t = line.trim_start().trim_start_matches(['-', ' ']);
    marks.iter().any(|m| t.starts_with(m))
}

/// Writes `panel` and `verdicts` into the review section, line endings kept.
/// `None` when the plan has no `## Review panel` heading.
pub fn splice(text: &str, panel: &str, verdicts: &str) -> Option<Spliced> {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_string).collect();
    let mut fence = Fence::default();
    let (mut head, mut end) = (None, lines.len());
    for (i, line) in lines.iter().enumerate() {
        if let Some(title) = fence.h2(line.trim_end_matches(['\r', '\n'])) {
            if head.is_some() {
                end = i;
                break;
            }
            if title == REVIEW_SECTION {
                head = Some(i);
            }
        }
    }
    let head = head?;
    let find = |lines: &[String], end: usize, marks: &[&str]| {
        (head + 1..end).find(|&i| starts(&lines[i], marks))
    };
    let set = |lines: &mut Vec<String>, at: usize, new: &str, replace: bool| {
        // The last line of a file may have no terminator.
        let line = format!("{new}{eol}");
        if replace {
            lines[at] = line;
        } else {
            if at > 0 && !lines[at - 1].ends_with('\n') {
                lines[at - 1].push_str(eol);
            }
            lines.insert(at, line);
        }
    };
    // The 📍 line.
    match find(&lines, end, &["📍"]) {
        Some(i) => set(&mut lines, i, panel, true),
        None => {
            let at = find(&lines, end, &["👉", "**Decide"])
                .or_else(|| find(&lines, end, &["⚠"]))
                .map(|i| i + 1)
                .unwrap_or_else(|| {
                    let mut at = head + 1;
                    while at < end && lines[at].trim().is_empty() {
                        at += 1;
                    }
                    at
                });
            set(&mut lines, at, panel, false);
            end += 1;
        }
    }
    // The Verdicts line.
    match find(&lines, end, &["**Verdicts:**"]) {
        Some(i) => set(&mut lines, i, verdicts, true),
        None => {
            let anchor = find(&lines, end, &["**Changed by review"])
                .or_else(|| find(&lines, end, &["📍"]))
                .unwrap_or(head);
            set(&mut lines, anchor + 1, verdicts, false);
            end += 1;
        }
    }
    let mut open = Vec::new();
    if find(&lines, end, &["👉", "**Decide"]).is_none() {
        open.push("decide");
    }
    if find(&lines, end, &["**Changed by review"]).is_none() {
        open.push("changed-by");
    }
    Some(Spliced {
        text: lines.concat(),
        open,
    })
}

/// Writes `new` over `path` through a temp file of the same mode, unless it
/// equals `original`. `before_rename` runs after the temp file is written; the
/// file is then re-read, and a change since `original` stops the write.
pub fn write_atomic(
    path: &Path,
    original: &str,
    new: &str,
    before_rename: impl FnOnce(),
) -> Result<bool, String> {
    if original == new {
        return Ok(false);
    }
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy())
        .unwrap_or_default();
    let tmp = dir.join(format!(".{name}.section.{}", std::process::id()));
    let io = |what: &str| {
        let what = what.to_string();
        move |e: std::io::Error| format!("{what}: {e}")
    };
    std::fs::write(&tmp, new).map_err(io(&format!("cannot write {}", tmp.display())))?;
    let result = (|| {
        let perms = std::fs::metadata(path)
            .map_err(io(&format!("cannot stat {}", path.display())))?
            .permissions();
        std::fs::set_permissions(&tmp, perms)
            .map_err(io(&format!("cannot set the mode of {}", tmp.display())))?;
        before_rename();
        let now = std::fs::read_to_string(path)
            .map_err(io(&format!("cannot read {}", path.display())))?;
        if now != original {
            return Err(format!(
                "{} changed while it was read; nothing written, run it again",
                path.display()
            ));
        }
        std::fs::rename(&tmp, path).map_err(io(&format!("cannot replace {}", path.display())))
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result.map(|()| true)
}

pub fn run(args: &[OsString]) -> (String, ExitCode) {
    let args: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let usage = |why: &str| {
        eprint!("{BIN}: {why}\n\n{USAGE}");
        (String::new(), ExitCode::from(2))
    };
    let fail = |why: &str| {
        eprintln!("{BIN}: {why}");
        (String::new(), ExitCode::from(1))
    };
    if args.iter().any(|a| a == "--help" || a == "-h") {
        return (USAGE.to_string(), ExitCode::SUCCESS);
    }
    let (mut plan, mut next): (Option<&String>, Option<String>) = (None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--next" {
            match it.next() {
                Some(v) => next = Some(v.clone()),
                None => return usage("--next needs an action"),
            }
        } else if let Some(v) = a.strip_prefix("--next=") {
            next = Some(v.to_string());
        } else if a.starts_with('-') || plan.is_some() {
            return usage(&format!("unexpected argument `{a}`"));
        } else {
            plan = Some(a);
        }
    }
    let Some(plan) = plan else {
        return usage("section needs a plan file");
    };
    if next.as_deref().is_some_and(|n| n.trim().is_empty()) {
        return usage("--next needs an action");
    }
    let path = PathBuf::from(plan);
    let original = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => return fail(&format!("cannot read {}: {e}", path.display())),
    };
    let meta = match plan_review::meta(&original) {
        Ok(m) => m,
        Err(why) => return fail(&format!("{why} (the machine comment names repos=)")),
    };
    let real = plan_review::real(&path).display().to_string();
    let id = crate::plan_id::read(&original);
    let ledger_path = match greenbelay_guard::journal::dir() {
        Some(d) => d.join("plan-review").join("outcomes.jsonl"),
        None => return fail("no home directory, so the ledger cannot be located"),
    };
    let rows = match read_rows(&ledger_path) {
        Ok(r) => r,
        Err(e) => return fail(&format!("cannot read {}: {e}", ledger_path.display())),
    };
    let ledger = match gather(&rows, id.as_ref().map(|i| i.as_str()), &real) {
        Ok(l) => l,
        Err(why) => return fail(&why),
    };
    let round1 = id.as_ref().and_then(crate::review_outcomes::round1_body);
    let counts = plan_review::counts(&original, &meta.repos, round1.as_deref());
    let next = next.or_else(|| existing_next(&original));
    let panel = panel_line(&meta.repos, &counts, next.as_deref(), &ledger.seats);
    let verdicts = verdict_line(&ledger, &counts);
    let Some(spliced) = splice(&original, &panel, &verdicts) else {
        return fail("the plan has no `## Review panel` heading; add the section first");
    };
    let wrote = match write_atomic(&path, &original, &spliced.text, || {}) {
        Ok(w) => w,
        Err(why) => return fail(&why),
    };
    let mut open = spliced.open;
    if next.is_none() {
        open.push("next");
    }
    let name = path.display();
    if wrote {
        eprint!("{name}: wrote counts and verdicts");
    } else {
        eprint!("{name}: unchanged");
    }
    if !open.is_empty() {
        eprint!("; missing: {} (yours to write)", open.join(", "));
    }
    eprintln!();
    let out = if open.is_empty() {
        String::new()
    } else {
        format!("{}\n", serde_json::json!({ "open": open }))
    };
    (out, ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const SCHEMA: &str = greenbelay_guard::names::REVIEW_OUTCOME_SCHEMA;
    const DISP: &str = greenbelay_guard::names::REVIEW_DISPOSITION_SCHEMA;

    fn review(role: &str, model: &str, round: u64, verdict: &str, findings: Value) -> Value {
        json!({"schema": SCHEMA, "role": role, "model": model, "round": round,
            "verdict": verdict, "agent_id": format!("{role}{round}"), "plan_id": "p-1",
            "plan_path": "/p.md", "findings": findings})
    }

    fn counts(words: usize, first: Option<usize>) -> Counts {
        let text = format!(
            "# T\n\n## Phases\n\n- [ ] Phase 1 — x\n\n{}",
            "w ".repeat(words)
        );
        let mut c = plan_review::counts(&text, &["greenbelay".to_string()], None);
        c.words = words;
        c.round1_words = first;
        c
    }

    const PLAN: &str = "# T\n\n## Review panel\n\n👉 **Decide:** none\n**Changed by review:** x\n📄 Full reviews: a.md\n\n## Body\n\ntext\n<!-- panel: repos=greenbelay -->\n";

    #[test]
    fn the_top_round_gives_one_seat_per_role_and_the_verdict_counts() {
        let rows = vec![
            review("backend", "claude-sonnet-5-5", 1, "rework", json!([])),
            review("tui", "claude-sonnet-5-5", 1, "approve", json!([])),
            review(
                "backend",
                "claude-sonnet-5-5",
                2,
                "approve-with-changes",
                json!([]),
            ),
            review(
                "unix",
                "claude-sonnet-5-5",
                2,
                "approve-with-changes",
                json!([]),
            ),
            review("x", "m", 1, "approve", json!([])),
        ];
        let rows: Vec<Value> = rows
            .into_iter()
            .map(|mut r| {
                if r["role"] == "x" {
                    r["plan_id"] = json!("p-other");
                }
                r
            })
            .collect();
        let l = gather(&rows, Some("p-1"), "/p.md").unwrap();
        assert_eq!(
            l.seats,
            vec![
                ("backend".into(), "sonnet-5-5".into()),
                ("unix".into(), "sonnet-5-5".into())
            ]
        );
        assert_eq!(l.verdicts.get("approve-with-changes"), Some(&2));
        assert_eq!(l.verdicts.len(), 1);
    }

    #[test]
    fn a_plan_without_an_id_is_matched_by_path_and_one_without_rows_is_an_error() {
        let mut r = review("backend", "m", 1, "approve", json!([]));
        r["plan_id"] = Value::Null;
        assert!(gather(&[r.clone()], None, "/p.md").is_ok());
        assert!(gather(&[r], None, "/other.md")
            .unwrap_err()
            .contains("record"));
        assert!(gather(&[], Some("p-1"), "/p.md").is_err());
    }

    #[test]
    fn carried_is_the_latest_note_per_finding_as_a_whole_word() {
        let rows = vec![
            review(
                "backend",
                "m",
                1,
                "approve",
                json!([{"n": 1, "note": "carried into implementation"},
                       {"n": 2, "note": "carriedover"},
                       {"n": 3, "note": "Carried: later"},
                       {"n": 4, "note": "carried"}]),
            ),
            json!({"schema": DISP, "agent_id": "backend1", "n": 4, "note": "rejected: dup"}),
        ];
        assert_eq!(gather(&rows, Some("p-1"), "/p.md").unwrap().carried, 2);
        assert!(is_carried("carried: x") && !is_carried("carriedover") && !is_carried("car"));
    }

    #[test]
    fn the_verdict_line_computes_the_ratio_and_falls_back_without_a_round_one() {
        let l = Ledger {
            seats: vec![],
            verdicts: BTreeMap::from([("approve".into(), 1), ("approve-with-changes".into(), 2)]),
            carried: 3,
        };
        assert_eq!(
            verdict_line(&l, &counts(1250, Some(1000))),
            "**Verdicts:** 2 approve-with-changes, 1 approve; 3 carried; words 1000 → 1250 (×1.25)."
        );
        assert!(verdict_line(&l, &counts(1250, None)).ends_with("words 1250."));
        assert!(verdict_line(&l, &counts(1250, Some(0))).ends_with("words 1250."));
    }

    #[test]
    fn the_counts_line_drops_parts_in_the_skills_order() {
        let seats = vec![("backend".to_string(), "sonnet-5-5".to_string())];
        let mut c = counts(3100, None);
        c.phases = 1;
        c.prs = 1;
        c.releases = 2;
        c.person = 1;
        c.merge_candidates = vec![(2, 3)];
        let repos = vec!["greenbelay".to_string()];
        assert_eq!(
            panel_line(&repos, &c, Some("Phase 1"), &seats),
            "📍 greenbelay · 1 phase · 2 releases · 1 decision · 1 merge candidate · 3100 words · next: Phase 1. Panel: backend (sonnet-5-5)."
        );
        let many: Vec<String> = ["a", "b", "c", "d"].iter().map(|s| s.to_string()).collect();
        c.prs = 2;
        let long = panel_line(&many, &c, Some("Phase 1"), &seats);
        assert!(!long.contains("words") && !long.contains("merge"), "{long}");
        assert!(long.contains("a, b, c, d"), "{long}");
        let seats6: Vec<(String, String)> = ["backend", "rust", "tui", "unix", "po", "architect"]
            .iter()
            .map(|r| (r.to_string(), "sonnet-5-5".to_string()))
            .collect();
        let longer = panel_line(&many, &c, Some("Phase 1"), &seats6);
        assert!(longer.contains("4 repos"), "{longer}");
    }

    #[test]
    fn it_replaces_the_two_owned_lines_and_keeps_every_other_byte() {
        let with = PLAN.replace(
            "📄",
            "📍 old · next: Phase 2. Panel: x.\n**Verdicts:** old.\n📄",
        );
        let s = splice(&with, "📍 NEW", "**Verdicts:** NEW").unwrap();
        assert_eq!(s.text, PLAN.replace("📄", "📍 NEW\n**Verdicts:** NEW\n📄"));
        assert!(s.open.is_empty());
        assert_eq!(
            splice(&s.text, "📍 NEW", "**Verdicts:** NEW").unwrap().text,
            s.text
        );
    }

    #[test]
    fn missing_lines_are_inserted_by_the_anchor_chain_and_named_open() {
        let bare = "# T\n\n## Review panel\n\n📄 Full reviews: a.md\n\n## Body\n\n<!-- panel: repos=r -->\n";
        let s = splice(bare, "📍 P", "**Verdicts:** V").unwrap();
        assert_eq!(
            s.text,
            "# T\n\n## Review panel\n\n📍 P\n**Verdicts:** V\n📄 Full reviews: a.md\n\n## Body\n\n<!-- panel: repos=r -->\n"
        );
        assert_eq!(s.open, vec!["decide", "changed-by"]);
        let skipped = "# T\n\n## Review panel\n\n⚠ unreviewed: no time\n\n## B\n";
        let s = splice(skipped, "📍 P", "**Verdicts:** V").unwrap();
        assert!(s
            .text
            .contains("⚠ unreviewed: no time\n📍 P\n**Verdicts:** V\n"));
        let decided = "# T\n\n## Review panel\n\n👉 **Decide:** none\n\n## B\n";
        let s = splice(decided, "📍 P", "**Verdicts:** V").unwrap();
        assert!(s.text.contains("none\n📍 P\n**Verdicts:** V\n\n## B"));
        assert_eq!(s.open, vec!["changed-by"]);
        assert!(splice("# T\n\n## Body\n", "a", "b").is_none());
    }

    #[test]
    fn line_endings_and_a_heading_inside_a_fence_are_respected() {
        let crlf = PLAN.replace('\n', "\r\n");
        let s = splice(&crlf, "📍 P", "**Verdicts:** V").unwrap();
        assert!(s.text.contains("📍 P\r\n") && s.text.contains("**Verdicts:** V\r\n"));
        assert!(!s.text.replace("\r\n", "").contains('\n'));
        let fenced = "# T\n\n```md\n## Review panel\n```\n";
        assert!(splice(fenced, "a", "b").is_none());
    }

    #[test]
    fn the_next_action_is_read_back_from_the_line() {
        assert_eq!(
            existing_next("📍 r · 1 phase · next: Phase 1. Panel: backend."),
            Some("Phase 1".into())
        );
        assert_eq!(existing_next("📍 r · 1 phase. Panel: backend."), None);
        assert_eq!(existing_next("no line"), None);
    }

    #[test]
    fn the_write_is_atomic_keeps_the_mode_and_stops_on_a_concurrent_change() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("gb-section-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("p.md");
        std::fs::write(&p, "old\n").unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o640)).unwrap();
        assert_eq!(write_atomic(&p, "old\n", "old\n", || {}), Ok(false));
        assert_eq!(write_atomic(&p, "old\n", "new\n", || {}), Ok(true));
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "new\n");
        assert_eq!(
            std::fs::metadata(&p).unwrap().permissions().mode() & 0o777,
            0o640
        );
        let err = write_atomic(&p, "new\n", "newer\n", || {
            std::fs::write(&p, "someone else\n").unwrap()
        })
        .unwrap_err();
        assert!(err.contains("changed while"), "{err}");
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "someone else\n");
        let left: Vec<_> = std::fs::read_dir(&dir).unwrap().collect();
        assert_eq!(left.len(), 1, "no temp file is left behind");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
