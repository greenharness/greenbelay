//! `amont-agent plan-review record`: what each plan-review reviewer did,
//! kept so the panel can later be judged on its own record
//! (docs/plans/2026-10-11-plan-review-learns-model.md).
//!
//! The ledger is `<journal dir>/plan-review/outcomes.jsonl`, one JSON object
//! per completed reviewer, deduped by agent id. The plan body each round
//! reviewed is kept once under `plan-review/bodies/<sha>.md`, because the
//! plan file keeps changing and the ledger holds only the sha.

use greenbelay_guard::names::BIN;
use std::collections::{BTreeMap, BTreeSet};

use crate::plan_id::PlanId;
use std::ffi::OsString;
use std::io::{BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::plan_review::{self, Completed, AGENT_PREFIX};

pub const USAGE: &str = concat!(
    "\
usage: ",
    greenbelay_guard::bin!(),
    " plan-review record <plan.md> [--transcript <path>]
                          [--accept role#n,...] [--reject role#n,...]
                          [--decision role#n,...] [--note role#n=text]...
       ",
    greenbelay_guard::bin!(),
    " plan-review section <plan.md> [--next <action>]
       ",
    greenbelay_guard::bin!(),
    " plan-review stats [--json] [--model <id>]
       ",
    greenbelay_guard::bin!(),
    " plan-review stats --time [--since <YYYY-MM-DD>] [--json]

Append one row per completed plan-review reviewer of the plan to
~/.claude/greenbelay/plan-review/outcomes.jsonl, skipping agents already
recorded (by agent id), and save each reviewed plan body once under
plan-review/bodies/.

The reviewers come from the session transcript: --transcript, or else, of
the transcripts under ~/.claude/projects modified in the last 7 days that
reviewed this plan, the one that reviewed its current body, then the newest.
A session's side transcripts (<session>/subagents/*.jsonl, where a programme
ticket agent's own panel ran) are among those candidates.

Dispositions as flags (no stdin is read): each finding of the top round's
reviewers is named `role#n` (the reviewer's role and the finding's number) and
listed under --accept, --reject or --decision; flags may repeat. --note
role#n=text keeps a reason (the text may hold `=` and commas; the first `=`
splits). A finding no flag names and no earlier disposition settles is open:
it is printed on stdout as {\"open\":\"role#n\",\"severity\":\"high\"}, nothing
is written, and the exit is 3. Exit 1 on a flag run means every row was already
recorded (a failure to read the ledger or transcript is exit 1 too, with its
reason on stderr); 2 is a usage error (a `role#n` that names no finding, or one
under two flags). Example: record plan.md --accept backend#1,unix#3 --reject tui#2
--note tui#2=\"no screen\".

stdin: a JSON array of findings (empty stdin is `[]`):
  {\"role\": str, \"severity\": \"blocking\"|\"high\"|\"medium\"|\"low\",
   \"disposition\": \"accepted\"|\"rejected\"|\"decision\" (a reason after the word,
   `rejected: duplicate`, is kept as the row's `note`),
   \"n\": number (optional), \"section\": str (optional), \"area\": str (optional)}
They are attached to the rows written by this call for the highest round.

stats: one row per (role, model) of the plan-review and implementation-review
ledgers: reviews, findings by severity, accepted findings by severity (plan
review `accepted`, implementation review `fixed`), unresolved findings and
accepted-plus-unresolved high-or-blocking findings per review. A parsed
finding is `accepted` when a merge row of its body applied `role#n`, else
`unresolved`; a later disposition row wins. A row with 20 or more reviews and
under 0.05 per review is marked `retire-candidate` (ADR-0042). Each row also
shows its cost: `ktok/review` and `ktok/serious` over the reviews that carry
`tokens`, `s/review` over those that carry `seconds`, `-` where none does, and
`cost-missing=N` for the reviews without `tokens`. Stats also list
reviews that predate finding parsing, seats whose verdict has no parsed
finding, and plans whose hook record was skipped. --json prints one array;
--model keeps one model.

stats --time: each landed plan's time to done (ADR-0070). A plan is a
docs/plans/*.md file with `branch:` in its front matter, in a repository under
the plan root. Its start is the first panel round of its reviewed body (found
by the machine comment's body-sha); done is the commit that sets `status:
done`. Transcript entries are attributed by the worktree branch their cwd is
on. One row per plan: elapsed, blocked (gates, tests, agents and relais calls
the session waited on, overlaps counted once), person (gaps over 10 minutes
ended by the person), stops and word growth since round 1; unfinished plans,
the unattributed time and the exclusions follow, then a summary. Plans the
ledger does not know are marked unreviewed and stay out of the medians.
--since keeps the plans done on or after that day, and every unfinished one.
--json prints one object with `schema`, `plans`, `unfinished`,
`unattributed`, `exclusions` and `summary` (per plan also prs, releases,
questions, resource hours and the sessions [{id, from, to}]). It reads only
the transcripts, this ledger and git. Progress goes to stderr when it is a
terminal and --json is off.

Exit 0 when the ledger is up to date, 1 when a reviewer has no agent id, no
transcript names the plan or the ledger cannot be written, 2 on a usage error
(including malformed findings). stats --time exits 0 on a report (also with
no plans), 1 when the plan root, the ledger or the transcripts cannot be read
(one stderr line: `greenbelay: <what>: <path>: <reason>. Run: <command>`), 2 on
a usage error: an unknown flag, a malformed --since, --model with --time, or
--since without --time.
"
);

use greenbelay_guard::names::{self, old};

const SCHEMA: &str = names::REVIEW_OUTCOME_SCHEMA;
const MERGE_SCHEMA: &str = names::REVIEW_MERGE_SCHEMA;
const DISPOSITION_SCHEMA: &str = names::REVIEW_DISPOSITION_SCHEMA;

/// Whether `schema` is a review-outcome row's, under either name.
pub(crate) fn is_outcome_schema(schema: &str) -> bool {
    schema == SCHEMA || schema == old::REVIEW_OUTCOME_SCHEMA
}

/// Whether `schema` is a review-merge row's, under either name.
pub(crate) fn is_merge_schema(schema: &str) -> bool {
    schema == MERGE_SCHEMA || schema == old::REVIEW_MERGE_SCHEMA
}

/// Whether `schema` is a review-disposition row's, under either name.
pub(crate) fn is_disposition_schema(schema: &str) -> bool {
    schema == DISPOSITION_SCHEMA || schema == old::REVIEW_DISPOSITION_SCHEMA
}

/// Whether `schema` is an implementation-review outcome row's, under either
/// name.
pub(crate) fn is_impl_schema(schema: &str) -> bool {
    schema == IMPL_SCHEMA || schema == old::IMPL_REVIEW_OUTCOME_SCHEMA
}
pub(crate) const SEVERITIES: [&str; 4] = ["blocking", "high", "medium", "low"];
const DISPOSITIONS: [&str; 3] = ["accepted", "rejected", "decision"];
const LOCK_FILE: &str = "outcomes.jsonl.lock";
const WEEK: u64 = 7 * 86_400;
const BODY_TTL: u64 = 90 * 86_400;

/// Runs the verb and returns what it says on stdout, for `main` to print:
/// stdout is written only from there (`only_the_emitter_writes_to_stdout`).
pub fn run(args: &[OsString]) -> (String, ExitCode) {
    let args: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    // `section` reads its own arguments, `--help` included.
    if args.first().map(String::as_str) == Some("section") {
        let rest: Vec<OsString> = args[1..].iter().map(OsString::from).collect();
        return crate::plan_review_section::run(&rest);
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        return (USAGE.to_string(), ExitCode::SUCCESS);
    }
    let usage = |why: &str| {
        eprint!("{BIN}: {why}\n\n{USAGE}");
        (String::new(), ExitCode::from(2))
    };
    let mut it = args.iter();
    match it.next().map(String::as_str) {
        Some("record") => {}
        Some("stats") => return run_stats(&args[1..]),
        _ => return usage("plan-review takes one verb: record, section or stats"),
    }
    let mut plan: Option<&String> = None;
    // The last `--transcript` wins, in either form.
    let mut transcript: Option<String> = None;
    let mut operands_only = false;
    let mut flags = Flags::default();
    while let Some(a) = it.next() {
        if !operands_only && a == "--" {
            operands_only = true;
        } else if let Some((flag, rest)) = disposition_flag(a).filter(|_| !operands_only) {
            let value = match rest {
                Some(v) => v.to_string(),
                None => match it.next() {
                    Some(v) => v.clone(),
                    None => return usage(&format!("--{flag} needs role#n[,role#n...]")),
                },
            };
            if let Err(why) = flags.add(flag, &value) {
                return usage(&why);
            }
        } else if !operands_only && a == "--transcript" {
            let Some(v) = it.next() else {
                return usage("--transcript needs a path");
            };
            transcript = Some(v.clone());
        } else if let Some(v) = a.strip_prefix("--transcript=").filter(|_| !operands_only) {
            transcript = Some(v.to_string());
        } else if (!operands_only && a.starts_with('-') && a != "-") || plan.is_some() {
            return usage(&format!("unexpected argument `{a}`"));
        } else {
            plan = Some(a);
        }
    }
    let Some(plan) = plan else {
        return usage("record needs a plan file");
    };
    if flags.seen && flags.given.is_empty() {
        return usage("a disposition flag needs role#n[,role#n...]");
    }
    if flags.any() {
        return match record_flagged(Path::new(plan), transcript.map(PathBuf::from), &flags) {
            Ok(Flagged::Done(said, code)) => {
                eprint!("{said}");
                (String::new(), ExitCode::from(code))
            }
            Ok(Flagged::Open(lines, said)) => {
                eprint!("{said}");
                (lines, ExitCode::from(3))
            }
            Ok(Flagged::Usage(why)) => usage(&why),
            Err(why) => {
                eprintln!("{BIN}: {why}");
                (String::new(), ExitCode::from(1))
            }
        };
    }
    if !flags.notes.is_empty() {
        return usage("--note needs --accept, --reject or --decision");
    }
    let mut stdin = String::new();
    if let Err(e) = std::io::stdin().read_to_string(&mut stdin) {
        return usage(&format!("stdin cannot be read: {e}"));
    }
    let findings = match parse_findings(&stdin) {
        Ok(f) => f,
        Err(why) => return usage(&why),
    };
    match record(Path::new(plan), transcript.map(PathBuf::from), &findings) {
        // A status line, not data: stderr (cli.basics.stdout-is-data-stderr-is-talk).
        Ok((said, code)) => {
            eprint!("{said}");
            (String::new(), ExitCode::from(code))
        }
        Err(why) => {
            eprintln!("{BIN}: {why}");
            (String::new(), ExitCode::from(1))
        }
    }
}

/// The disposition flag `a` is, with its inline value for `--flag=value`.
fn disposition_flag(a: &str) -> Option<(&'static str, Option<&str>)> {
    for flag in ["accept", "reject", "decision", "note"] {
        let long = format!("--{flag}");
        if a == long {
            return Some((flag, None));
        }
        if let Some(v) = a.strip_prefix(&format!("{long}=")) {
            return Some((flag, Some(v)));
        }
    }
    None
}

/// The dispositions given as flags: `role#n` under `--accept`, `--reject`
/// or `--decision`, and the free text of `--note role#n=text`.
#[derive(Default)]
struct Flags {
    /// `role#n` as written → (role, n, disposition, the flag that named it).
    given: BTreeMap<String, (String, u64, &'static str, &'static str)>,
    notes: BTreeMap<String, String>,
    /// A disposition flag was seen, even with an empty list: stdin is then
    /// never read.
    seen: bool,
}

/// A `role#n` token split into its role and number.
fn split_token(tok: &str) -> Option<(String, u64)> {
    let (role, n) = tok.rsplit_once('#')?;
    (!role.is_empty()).then_some(())?;
    Some((role.to_string(), n.parse().ok()?))
}

impl Flags {
    fn any(&self) -> bool {
        self.seen || !self.given.is_empty()
    }

    fn add(&mut self, flag: &'static str, value: &str) -> Result<(), String> {
        if flag == "note" {
            // The first `=` splits; the text keeps any other `=` and comma.
            let (tok, text) = value
                .split_once('=')
                .ok_or_else(|| format!("--note takes role#n=text, not `{value}`"))?;
            split_token(tok).ok_or_else(|| format!("--note: `{tok}` is not role#n"))?;
            if self
                .notes
                .insert(tok.to_string(), text.to_string())
                .is_some()
            {
                return Err(format!("--note {tok} is given twice"));
            }
            return Ok(());
        }
        let disposition = match flag {
            "accept" => "accepted",
            "reject" => "rejected",
            "decision" => "decision",
            other => return Err(format!("--{other} is not a disposition flag")),
        };
        self.seen = true;
        for tok in value.split(',').map(str::trim).filter(|t| !t.is_empty()) {
            let (role, n) =
                split_token(tok).ok_or_else(|| format!("--{flag}: `{tok}` is not role#n"))?;
            if let Some((_, _, _, other)) = self.given.get(tok) {
                return Err(if *other == flag {
                    format!("{tok} is named twice under --{flag}")
                } else {
                    format!("{tok} is named under --{other} and under --{flag}")
                });
            }
            self.given
                .insert(tok.to_string(), (role, n, disposition, flag));
        }
        Ok(())
    }
}

/// A finding a flag can name: its severity and its reviewer's agent id.
type Avail<'a> = (Option<Severity>, Option<&'a str>);

/// What `record` with disposition flags came to.
enum Flagged {
    /// What was said on stderr, and the exit code.
    Done(String, u8),
    /// The open findings as JSON lines for stdout, and the stderr line.
    Open(String, String),
    /// A usage error.
    Usage(String),
}

/// `record` with the dispositions as flags: the findings are the numbered
/// ones in the top round's reviewer output, so nobody types their severity.
/// A finding no flag names and no disposition row settles is open; the open
/// ones are listed and nothing is written.
fn record_flagged(
    plan: &Path,
    transcript: Option<PathBuf>,
    flags: &Flags,
) -> Result<Flagged, String> {
    let store = prepare_store()?;
    let _held = lock_ledger(&store)?;
    let text = std::fs::read_to_string(plan)
        .map_err(|e| format!("cannot read {}: {e}", plan.display()))?;
    let real = plan_review::real(plan).to_string_lossy().into_owned();
    let plan_sha = crate::plan_text::body_sha(&text);
    let (transcript, found) = match transcript {
        Some(t) => {
            let l = launches_resumable(&t, &real)
                .map_err(|e| format!("cannot read transcript {}: {e}", t.display()))?;
            (t, l)
        }
        None => discover(&real, &plan_sha, launches_resumable)
            .ok_or_else(|| no_transcript_message(&real))?,
    };
    let Some(top) = found.last().map(|l| l.sha.clone()) else {
        return Err(format!(
            "{} has no completed plan-review of {real}",
            transcript.display()
        ));
    };
    // The latest completed launch of each role on the top body.
    let mut latest: BTreeMap<&str, &Launch> = BTreeMap::new();
    for l in found.iter().filter(|l| l.sha == top) {
        latest.insert(l.role.as_str(), l);
    }
    let known: Vec<String> = found.iter().map(|l| l.role.clone()).collect();
    let rows = match read_rows(&store.join("outcomes.jsonl")) {
        Ok(r) => r,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(format!("cannot read the ledger: {e}")),
    };
    let settled = Settled::of(&rows);
    // A finding settled when its review row was written carries its
    // disposition there; a later disposition row wins.
    let mut prior_of: BTreeMap<(String, String, u64), String> = BTreeMap::new();
    for row in &rows {
        let field = |k: &str| row.get(k).and_then(|v| v.as_str());
        if !field("schema").is_some_and(is_outcome_schema) {
            continue;
        }
        let (Some(id), Some(sha)) = (field("agent_id"), field("body_sha")) else {
            continue;
        };
        let listed = row.get("findings").and_then(|f| f.as_array());
        for finding in listed.into_iter().flatten() {
            if let (Some(n), Some(disposition)) = (
                finding.get("n").and_then(|n| n.as_u64()),
                finding.get("disposition").and_then(|d| d.as_str()),
            ) {
                prior_of.insert(
                    (id.to_string(), sha.to_string(), n),
                    disposition.to_string(),
                );
            }
        }
    }
    for ((id, sha, n), disposition) in &settled.dispositions {
        prior_of.insert(
            (id.to_string(), sha.to_string(), *n),
            disposition.to_string(),
        );
    }
    // (role, n) → (severity, agent id)
    let mut available: BTreeMap<(String, u32), Avail> = BTreeMap::new();
    for (role, l) in &latest {
        for (n, sev) in findings_listed(&l.done.result) {
            available.insert(((*role).to_string(), n), (sev, l.done.agent_id.as_deref()));
        }
    }
    let mut chosen: BTreeMap<(String, u32), (&str, Option<&String>, &String)> = BTreeMap::new();
    for (tok, (role, n, disposition, _)) in &flags.given {
        let role = plan_review::resolve_role(role, &known).map_err(|e| format!("{tok}: {e}"))?;
        let key = (role, u32::try_from(*n).unwrap_or(u32::MAX));
        if !available.contains_key(&key) {
            let valid: Vec<String> = available.keys().map(|(r, n)| format!("{r}#{n}")).collect();
            return Ok(Flagged::Usage(format!(
                "{tok} names no finding; reviewers gave: {}",
                valid.join(", ")
            )));
        }
        if matches!(available.get(&key), Some((None, _))) {
            return Ok(Flagged::Usage(format!(
                "{tok} has no readable severity in the reviewer's output; fix it by hand"
            )));
        }
        let key_text = format!("{}#{}", key.0, key.1);
        if let Some((_, _, first)) = chosen.insert(key, (disposition, flags.notes.get(tok), tok)) {
            return Ok(Flagged::Usage(format!(
                "{first} and {tok} name the same finding ({key_text})"
            )));
        }
    }
    for tok in flags.notes.keys() {
        if !flags.given.contains_key(tok) {
            return Ok(Flagged::Usage(format!("--note {tok}: no flag names {tok}")));
        }
    }
    // Open: not chosen, and no disposition row of the reviewer's yet.
    let mut open = String::new();
    let mut n_open = 0;
    let mut all_same = true;
    for ((role, n), (sev, id)) in &available {
        let row = latest.get(role.as_str());
        let sha = row.map_or("", |l| l.sha.as_str());
        let prior =
            id.and_then(|id| prior_of.get(&(id.to_string(), sha.to_string(), u64::from(*n))));
        match (chosen.get(&(role.clone(), *n)), prior) {
            (Some((disposition, _, _)), Some(prior)) if prior == disposition => {}
            (Some(_), _) => all_same = false,
            (None, Some(_)) => {}
            (None, None) => {
                n_open += 1;
                let line = serde_json::json!({
                    "open": format!("{role}#{n}"),
                    "severity": sev.map(Severity::as_str),
                });
                open.push_str(&format!("{line}\n"));
            }
        }
    }
    if n_open > 0 {
        let said = format!(
            "{BIN}: {n_open} findings open: add each to --accept, --reject or --decision, then rerun: {BIN} plan-review record <plan> --accept ...\n"
        );
        return Ok(Flagged::Open(open, said));
    }
    if all_same {
        return Ok(Flagged::Done(
            format!("unchanged: all {} rows already recorded\n", chosen.len()),
            1,
        ));
    }
    let findings: Vec<serde_json::Value> = chosen
        .iter()
        .map(|((role, n), (disposition, note, _))| {
            let sev = available
                .get(&(role.clone(), *n))
                .and_then(|(s, _)| s.map(Severity::as_str));
            let mut f = serde_json::json!({
                "role": role, "n": n, "severity": sev, "disposition": disposition,
            });
            if let Some(note) = note {
                f["note"] = (*note).clone().into();
            }
            f
        })
        .collect();
    let (said, code) = record_locked(&store, plan, Some(transcript.clone()), &findings)?;
    Ok(Flagged::Done(
        format!("{said}transcript: {}\n", transcript.display()),
        code,
    ))
}

/// The findings on stdin, checked: an unknown severity would poison every
/// later aggregate, so it is refused here rather than stored.
fn parse_findings(text: &str) -> Result<Vec<serde_json::Value>, String> {
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }
    let v: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("stdin is not JSON: {e}"))?;
    let Some(list) = v.as_array() else {
        return Err("stdin must be a JSON array of findings".into());
    };
    // A reason typed after the word (`rejected: duplicate of x#2`) is the
    // finding's note, not its disposition: read the first word exactly.
    let mut list = list.clone();
    for f in &mut list {
        let Some(d) = f.get("disposition").and_then(|d| d.as_str()) else {
            continue;
        };
        if DISPOSITIONS.contains(&d) {
            continue;
        }
        let word = d.split([' ', ':']).next().unwrap_or("");
        // `accepted with changes` is a different verdict, not a reason.
        let reason = d[word.len()..].trim_start_matches([':', ' ']);
        if DISPOSITIONS.contains(&word) && !reason.is_empty() && !reason.starts_with("with ") {
            let note = reason.to_string();
            eprintln!("{BIN}: read disposition \"{d}\" as {word}; the rest is kept as its note");
            f["disposition"] = word.into();
            f["note"] = note.into();
        }
    }
    for (i, f) in list.iter().enumerate() {
        let s = |k: &str| f.get(k).and_then(|v| v.as_str());
        if s("role").is_none() {
            return Err(format!("finding {i}: `role` must be a string"));
        }
        for (key, allowed) in [
            ("severity", &SEVERITIES[..]),
            ("disposition", &DISPOSITIONS[..]),
        ] {
            match s(key) {
                Some(v) if allowed.contains(&v) => {}
                other => {
                    let hint = if key == "disposition" {
                        " (the finding is named by its number in \"n\", not by text; or pass --accept/--reject/--decision role#n)"
                    } else {
                        ""
                    };
                    return Err(format!(
                        "finding {i}: unknown {key} {}; one of {}{hint}",
                        other.unwrap_or("(missing)"),
                        allowed.join("|")
                    ));
                }
            }
        }
        if f.get("n").is_some_and(|v| v.as_u64().is_none()) {
            return Err(format!("finding {i}: `n` must be a number"));
        }
        for key in ["section", "area"] {
            if f.get(key).is_some_and(|v| !v.is_string() && !v.is_null()) {
                return Err(format!("finding {i}: `{key}` must be a string"));
            }
        }
    }
    Ok(list)
}

/// One completed reviewer of the plan, with the body it reviewed.
pub(crate) struct Launch {
    pub(crate) role: String,
    pub(crate) sha: String,
    pub(crate) done: Completed,
}

/// The completed launches of `transcript` that reviewed `plan`, in launch
/// order: a launch whose prompt carries several blocks for the plan is one
/// reviewer. The rounds a reviewer was resumed for by `SendMessage` count as
/// launches of their own: `plan-apply` reads a round-2 reviewer's patches
/// from its resume, and `record` writes a row per (agent, body).
pub(crate) fn launches_resumable(transcript: &Path, plan: &str) -> std::io::Result<Vec<Launch>> {
    collect(transcript, plan, |r, p| {
        plan_review::completed_agents_resumable(r, p)
    })
}

type Reader = fn(BufReader<std::fs::File>, &str) -> Vec<Completed>;

/// The bytes every transcript that reviewed `plan` holds: a review block
/// reads `<<<PLAN path=<plan> sha=…`, and `plan_review::parse_blocks` takes
/// the path as the text between `path=` and the last ` sha=`. `None` when
/// the path is not plain printable ASCII, or holds `"`, `\`, `<`, `>` or
/// `&`: such a path may be written escaped (`\uXXXX`, twice in a nested
/// JSON string, or by an HTML-safe encoder), so no byte string stands for
/// it and every file is parsed. Assumed of the transcript writer (Claude
/// Code's `JSON.stringify`): `/` is written as itself, never `\/`.
fn needle(plan: &str) -> Option<Vec<u8>> {
    plan.bytes()
        .all(|b| (b' '..=b'~').contains(&b) && !b"\"\\<>&".contains(&b))
        .then(|| format!("path={plan} sha=").into_bytes())
}

/// The most [`holds`] reads at a time: one buffer per file, so memory
/// stays bounded whatever the transcript's size.
const CHUNK: usize = 1 << 20;

/// Whether `src` contains `needle`, which is not empty. One buffer of
/// `size` (the file's length, clamped to 4 KiB..[`CHUNK`]) plus
/// `needle.len() - 1` bytes: after each read the last `needle.len() - 1`
/// bytes are carried to the front, so a match across two reads of any size
/// is found. `Interrupted` is retried; any other read error is returned.
fn holds(mut src: impl Read, needle: &[u8], size: u64) -> std::io::Result<bool> {
    debug_assert!(!needle.is_empty());
    let keep = needle.len().saturating_sub(1);
    let room = usize::try_from(size).unwrap_or(CHUNK).clamp(4096, CHUNK);
    let mut buf = vec![0u8; room + keep];
    let mut len = 0;
    loop {
        let n = match src.read(&mut buf[len..]) {
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        len += n;
        if find(&buf[..len], needle) {
            return Ok(true);
        }
        if n == 0 {
            return Ok(false);
        }
        let tail = len.saturating_sub(keep);
        buf.copy_within(tail..len, 0);
        len -= tail;
    }
}

/// Whether `hay` contains `needle`: jump to each occurrence of the needle's
/// first byte, then compare the rest.
fn find(hay: &[u8], needle: &[u8]) -> bool {
    let Some((&first, rest)) = needle.split_first() else {
        return true;
    };
    let mut at = 0;
    while hay.len() - at >= needle.len() {
        let Some(i) = hay[at..=hay.len() - needle.len()]
            .iter()
            .position(|&b| b == first)
        else {
            return false;
        };
        let start = at + i + 1;
        if &hay[start..start + rest.len()] == rest {
            return true;
        }
        at = start;
    }
    false
}

fn collect(transcript: &Path, plan: &str, completed: Reader) -> std::io::Result<Vec<Launch>> {
    // Parsing every line is the cost of a no-match scan (follow-ups f172):
    // a file that cannot hold a review block of `plan` is skipped unparsed.
    // One open: the search and the parse read the same file, rewound. Only
    // a regular file is searched; a FIFO or other stream cannot be rewound
    // and is parsed as before. A read error during the search parses the
    // file as before too, so the search adds no way to fail.
    let mut file = std::fs::File::open(transcript)?;
    if let Some(needle) = needle(plan) {
        if let Some(size) = file
            .metadata()
            .ok()
            .filter(|m| m.is_file())
            .map(|m| m.len())
        {
            if let Ok(false) = holds(&file, &needle, size) {
                return Ok(Vec::new());
            }
            std::io::Seek::rewind(&mut file)?;
        }
    }
    let reader = BufReader::new(file);
    let mut out = Vec::new();
    for done in completed(reader, AGENT_PREFIX) {
        let found = plan_review::parse_blocks(&done.agent, &done.prompt)
            .into_iter()
            .find(|b| b.path == plan);
        if let Some(b) = found {
            out.push(Launch {
                role: b.role,
                sha: b.sha,
                done,
            });
        }
    }
    Ok(out)
}

/// The sentence both `record` and `plan-apply` print when no transcript
/// reviewed `plan`: where it looked (the resolved projects directory, not a
/// literal `~/.claude`), the side layout it also reads, and the next flag.
pub(crate) fn no_transcript_message(plan: &str) -> String {
    let dir = projects_dir().map_or_else(
        || "the Claude config dir (none found)".to_string(),
        |d| d.display().to_string(),
    );
    format!(
        "no transcript under {dir} (sessions and their <session>/subagents/) from the last 7 days has a completed plan-review of {plan}; name one with --transcript"
    )
}

fn projects_dir() -> Option<PathBuf> {
    Some(greenbelay_guard::settings::config_dir()?.join("projects"))
}

/// Whether `path` names a transcript file.
fn is_jsonl(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "jsonl")
}

/// The transcripts of one project directory that may hold a review: its own
/// `*.jsonl` files and, for each session directory in it, the side
/// transcripts `<session>/subagents/*.jsonl` where a programme ticket
/// agent's own panel ran. A missing `subagents/` is silent; any other read
/// error is named on stderr and skipped, as the rest of `discover` does.
/// Session entries are told apart with `DirEntry::file_type`, which does not
/// follow a symlink.
fn candidates(dir: &Path) -> Vec<PathBuf> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) => {
            eprintln!("{BIN}: skipped {}: {e}", dir.display());
            return Vec::new();
        }
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if is_jsonl(&path) {
            out.push(path);
            continue;
        }
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => {}
            Ok(_) => continue,
            Err(e) => {
                eprintln!("{BIN}: skipped {}: {e}", path.display());
                continue;
            }
        }
        let side = path.join("subagents");
        match std::fs::read_dir(&side) {
            Ok(sides) => out.extend(sides.flatten().map(|s| s.path()).filter(|p| is_jsonl(p))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => eprintln!("{BIN}: skipped {}: {e}", side.display()),
        }
    }
    out
}

/// The transcript to read when none is named: of those touched in the last
/// week that reviewed this plan, the one that reviewed its CURRENT body,
/// then the most recently written. The body comes first because a
/// long-lived session still being appended to can have reviewed an older
/// body days ago; its mtime says nothing about when the review ran. The
/// candidates are the project directories' own transcripts and their
/// sessions' side transcripts (`<session>/subagents/*.jsonl`): a programme
/// ticket agent's panel lives only in the latter.
pub(crate) fn discover(
    plan: &str,
    current: &str,
    load: fn(&Path, &str) -> std::io::Result<Vec<Launch>>,
) -> Option<(PathBuf, Vec<Launch>)> {
    let projects = projects_dir()?;
    let now = std::time::SystemTime::now();
    let mut best: Option<((bool, std::time::SystemTime), PathBuf, Vec<Launch>)> = None;
    let dirs = match std::fs::read_dir(&projects) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{BIN}: cannot read {}: {e}", projects.display());
            return None;
        }
    };
    // With no current-body review every file is read, but `collect` parses
    // only those whose bytes name the plan in a review block (f172). Measured
    // 2026-12-13 on 6,752 files (3.1 GB): 9-10 s user+sys against 26 s
    // parsing all, and against 10 s for the 1,166 top-level files alone.
    // Newest first: a plan reviewed by the session that is still running is
    // found at the top, and once a current-body review is in hand every older
    // file is skipped unread (the side layout makes thousands of them).
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = dirs
        .flatten()
        .flat_map(|dir| candidates(&dir.path()))
        .filter_map(|path| {
            let modified = std::fs::symlink_metadata(&path).ok()?.modified().ok()?;
            let age = now.duration_since(modified).map_or(0, |d| d.as_secs());
            (age <= WEEK).then_some((modified, path))
        })
        .collect();
    // Newest first; the path breaks a tie so the winner never depends on
    // directory order.
    files.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    for (modified, path) in files {
        // Nothing can outrank a best that reviewed the current body and
        // is newer: skip the read.
        if best
            .as_ref()
            .is_some_and(|(k, _, _)| *k >= (true, modified))
        {
            continue;
        }
        let found = match load(&path, plan) {
            Ok(f) => Ok(f),
            Err(e) => {
                eprintln!("{BIN}: skipped {}: {e}", path.display());
                Err(e)
            }
        };
        if let Ok(found) = found {
            let key = (found.iter().any(|l| l.sha == current), modified);
            if !found.is_empty() && best.as_ref().is_none_or(|(k, _, _)| key > *k) {
                best = Some((key, path, found));
            }
        }
    }
    best.map(|(_, p, l)| (p, l))
}

/// The verdict a reviewer closed with: the first of the three words after
/// `Verdict`. `approve-with-changes` is tried before `approve`, which it
/// starts with.
fn verdict(result: &str) -> Option<&'static str> {
    let lower = result.to_lowercase();
    let after = &lower[lower.find("verdict")? + "verdict".len()..];
    (0..after.len())
        .filter(|&i| after.is_char_boundary(i))
        .find_map(|i| {
            ["rework", "approve-with-changes", "approve"]
                .into_iter()
                .find(|w| after[i..].starts_with(w))
        })
}

pub(crate) fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// How serious a reviewer called a finding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Severity {
    Blocking,
    High,
    Medium,
    Low,
}

impl Severity {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Severity::Blocking => "blocking",
            Severity::High => "high",
            Severity::Medium => "medium",
            Severity::Low => "low",
        }
    }
}

/// The numbered findings of a reviewer's result: each `N. [severity]` line
/// between `Findings:` and `What I would measure:` / `Patches:` (or the end),
/// a leading `**` or spaces tolerated, with the count of numbered lines that
/// did not match. A line is skipped, never guessed.
pub(crate) fn findings_of(result: &str) -> (Vec<(u32, Severity)>, usize) {
    let listed = findings_listed(result);
    let unparsed = listed.iter().filter(|(_, sev)| sev.is_none()).count();
    let found = listed
        .into_iter()
        .filter_map(|(n, sev)| Some((n, sev?)))
        .collect();
    (found, unparsed)
}

/// Every numbered finding line of a reviewer's result with its number and,
/// when it reads, its severity: a line whose severity does not read is kept
/// with `None`, so a flag run can list it as open instead of losing it.
pub(crate) fn findings_listed(result: &str) -> Vec<(u32, Option<Severity>)> {
    let heading = |l: &str| l.trim().trim_matches('*').trim().to_string();
    let mut found = Vec::new();
    let mut inside = false;
    for line in result.lines() {
        let h = heading(line);
        if !inside {
            inside = h.starts_with("Findings:");
            continue;
        }
        if h.starts_with("What I would measure:") || h.starts_with("Patches:") {
            break;
        }
        let body = line.trim_start().trim_start_matches('*').trim_start();
        let digits = body.chars().take_while(char::is_ascii_digit).count();
        if digits == 0 || !body[digits..].starts_with('.') {
            continue;
        }
        let Ok(number) = body[..digits].parse::<u32>() else {
            continue;
        };
        let severity = body[digits + 1..]
            .trim_start()
            // `1. **[high]** …`: bold after the number, as reviewers write it.
            .trim_start_matches('*')
            .strip_prefix('[')
            .and_then(|r| r.split_once(']'))
            .and_then(|(word, _)| match word.trim().to_lowercase().as_str() {
                "blocking" => Some(Severity::Blocking),
                "high" => Some(Severity::High),
                "medium" => Some(Severity::Medium),
                "low" => Some(Severity::Low),
                _ => None,
            });
        found.push((number, severity));
    }
    found
}

fn json_list<'a>(items: impl IntoIterator<Item = &'a String>) -> serde_json::Value {
    serde_json::Value::Array(items.into_iter().map(|s| s.as_str().into()).collect())
}

/// The longest the PostToolUse hook waits for the ledger lock: the lock
/// budget (2 s unless overridden, see [`hook_lock_budget`]).
const HOOK_LOCK_BUDGET: std::time::Duration = std::time::Duration::from_secs(2);

/// The hook's lock budget: [`HOOK_LOCK_BUDGET`], or
/// `GREENBELAY_HOOK_LOCK_BUDGET_MS` for tests, which pin it short so a loaded
/// host's process start does not eat the slack of a timed test.
fn hook_lock_budget() -> std::time::Duration {
    parse_hook_lock_budget(
        std::env::var(greenbelay_guard::env_var!("HOOK_LOCK_BUDGET_MS"))
            .ok()
            .as_deref(),
    )
}

/// Whole milliseconds; unset or unparsable keeps [`HOOK_LOCK_BUDGET`], silently.
/// The override only shortens the wait: a larger value is clamped to the
/// shipped budget, so a stray export can neither hang the hook nor overflow
/// its deadline. `0` tries the lock once.
fn parse_hook_lock_budget(raw: Option<&str>) -> std::time::Duration {
    raw.and_then(|millis| millis.parse::<u64>().ok())
        .map_or(HOOK_LOCK_BUDGET, std::time::Duration::from_millis)
        .min(HOOK_LOCK_BUDGET)
}

/// Names the process holding [`LOCK_FILE`], written by [`lock_ledger`] once it
/// has the lock; the hook does not write it, so it may be stale or absent.
const HOLDER_FILE: &str = "outcomes.jsonl.lock.holder";

/// The longest `plan-review record`, `plan-apply` and `implementation-review
/// record` wait for the ledger lock.
const RECORD_LOCK_BUDGET: std::time::Duration = std::time::Duration::from_secs(30);

/// [`RECORD_LOCK_BUDGET`], or a shorter `GREENBELAY_RECORD_LOCK_BUDGET_MS`
/// (whole milliseconds; unset, unparsable or larger keeps the shipped one).
fn record_lock_budget() -> std::time::Duration {
    parse_record_lock_budget(
        std::env::var(greenbelay_guard::env_var!("RECORD_LOCK_BUDGET_MS"))
            .ok()
            .as_deref(),
    )
}

fn parse_record_lock_budget(raw: Option<&str>) -> std::time::Duration {
    raw.and_then(|m| m.parse::<u64>().ok())
        .map_or(RECORD_LOCK_BUDGET, std::time::Duration::from_millis)
        .min(RECORD_LOCK_BUDGET)
}

const HOOK_RULE: &str = "plan-review-record";

fn hook_note(outcome: &str, session: &str, excerpt: &str) {
    greenbelay_guard::journal::record(&greenbelay_guard::journal::Entry {
        rule: HOOK_RULE,
        stance: "-",
        outcome,
        session,
        repo: "-",
        mode: "-",
        excerpt,
    });
}

/// PostToolUse on `ExitPlanMode`, approved or rejected: record the plan's
/// reviewers. It never fails the call: an error is journalled (`error`), and
/// a ledger lock still held after the lock budget (2 s unless overridden) is
/// journalled as one `skipped`, with
/// the body sha and path `plan-review stats` lists until a row for that body
/// exists (a manual `plan-review record` catches up).
pub fn on_plan_answered(ev: &greenbelay_guard::payload::PlanAnswered) {
    let Some(plan) = &ev.plan_file else { return };
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // An approval retires the plan's id, so the next plan written to this
        // file gets its own. It is written first, to its own file and without
        // the ledger lock, so the lock's `skipped` path below never loses it.
        // A failure is reported on stderr only: the hook's exit and stdout
        // stay as they were.
        if ev.approved {
            record_approval(plan);
        }
        let store = prepare_store()?;
        let held =
            match greenbelay_guard::lock::lock_within(&store.join(LOCK_FILE), hook_lock_budget()) {
                Ok(Some(l)) => l,
                Ok(None) => {
                    let sha = std::fs::read_to_string(plan)
                        .map(|t| crate::plan_text::body_sha(&t))
                        .unwrap_or_default();
                    let real = plan_review::real(plan);
                    hook_note(
                        "skipped",
                        &ev.session,
                        &format!("{} {}", sha.get(..12).unwrap_or("-"), real.display()),
                    );
                    return Ok(());
                }
                Err(e) => return Err(format!("cannot lock the ledger: {e}")),
            };
        let done = record_locked(&store, plan, ev.transcript.clone(), &[]).map(|_| ());
        drop(held);
        done
    }));
    match outcome {
        Ok(Ok(())) => {}
        Ok(Err(why)) => hook_note("error", &ev.session, &why),
        Err(_) => hook_note("error", &ev.session, "record panicked"),
    }
}

/// Records the person's approval of the plan file's id (see
/// [`crate::plan_id`]). Failures go to stderr, never to the hook's result.
fn record_approval(plan: &Path) {
    use std::io::Write as _;
    let said = |what: String| {
        let _ = writeln!(std::io::stderr(), "{BIN}: plan-review: {what}");
    };
    let text = match std::fs::read_to_string(plan) {
        Ok(text) => text,
        Err(e) => {
            said(format!(
                "could not record approval: cannot read {}: {e}",
                plan.display()
            ));
            return;
        }
    };
    let Some(id) = crate::plan_id::read(&text) else {
        return;
    };
    if let Err(e) = crate::plan_id::approve(&id, &crate::plan_text::body_sha(&text)) {
        said(format!(
            "could not record approval of {id}: {e}. The next plan in this file will reuse the id; delete the plan-id: line to start a new one."
        ));
    }
}

/// Options for a file only its owner reads: the ledger and the bodies hold
/// what reviewers said about private plans.
pub(crate) fn private_options() -> std::fs::OpenOptions {
    let o = std::fs::OpenOptions::new();
    #[cfg(unix)]
    let o = {
        use std::os::unix::fs::OpenOptionsExt;
        let mut o = o;
        o.mode(0o600);
        o
    };
    o
}

/// The ledger, opened for appending; created when missing.
pub(crate) fn open_ledger(path: &Path) -> std::io::Result<std::fs::File> {
    let f = private_options().append(true).create(true).open(path)?;
    greenbelay_guard::journal::private(path, 0o600);
    Ok(f)
}

/// A saved body, created once: `AlreadyExists` when an earlier call wrote it.
fn create_body(path: &Path) -> std::io::Result<std::fs::File> {
    private_options().write(true).create_new(true).open(path)
}

/// The rows of a ledger, in file order; a missing file is no rows. A torn
/// line (a crash mid-append) is skipped, not fatal. The one reader of every
/// outcomes ledger.
pub fn read_rows(path: &Path) -> std::io::Result<Vec<serde_json::Value>> {
    let text = match std::fs::read(path) {
        Ok(b) => String::from_utf8_lossy(&b).into_owned(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    Ok(text
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect())
}

/// What the ledger already holds, for [`record_locked`].
struct Recorded {
    /// The (review agent id, body sha) pairs on record.
    reviewed: BTreeSet<(String, String)>,
    /// The round-1 body an earlier call recorded for the plan path, among
    /// the rows of a plan with no `plan_id`.
    first_on_path: Option<String>,
    /// Per `plan_id`, the bodies on record in ledger order (round 1 first).
    by_id: BTreeMap<PlanId, Vec<String>>,
}

/// What the ledger already holds: the (review agent id, body sha) pairs on
/// record, and the round-1 body an earlier call recorded for `plan`, if any.
/// A torn line (a crash mid-append) is skipped, not fatal.
fn recorded(path: &Path, plan: &str) -> std::io::Result<Recorded> {
    let rows = read_rows(path)?;
    let is_review = |v: &&serde_json::Value| {
        v.get("schema")
            .and_then(|s| s.as_str())
            .is_some_and(is_outcome_schema)
    };
    // Only review rows: a merge row (`plan-apply`) has an `agent_id` too, and
    // must not make a reviewer look recorded.
    let reviewed = rows
        .iter()
        .filter(is_review)
        .filter_map(|v| {
            Some((
                v.get("agent_id")?.as_str()?.to_string(),
                v.get("body_sha")?.as_str()?.to_string(),
            ))
        })
        .collect();
    let first_on_path = rows
        .iter()
        .filter(|v| v.get("plan_path").and_then(|p| p.as_str()) == Some(plan))
        .filter(|v| v.get("plan_id").is_none_or(|p| p.is_null()))
        .find_map(|v| v.get("first_round_sha")?.as_str().map(str::to_string));
    let mut by_id: BTreeMap<PlanId, Vec<String>> = BTreeMap::new();
    for v in rows.iter().filter(is_review) {
        let (Some(id), Some(sha)) = (
            v.get("plan_id")
                .and_then(|p| p.as_str())
                .and_then(|p| PlanId::try_from(p).ok()),
            v.get("body_sha").and_then(|b| b.as_str()),
        ) else {
            continue;
        };
        let list = by_id.entry(id).or_default();
        if !list.iter().any(|b| b == sha) {
            list.push(sha.to_string());
        }
    }
    Ok(Recorded {
        reviewed,
        first_on_path,
        by_id,
    })
}

/// Where a body sits: its plan, its round within it, and that plan's
/// round-1 body.
#[derive(Clone)]
struct Placement {
    plan_id: Option<PlanId>,
    round: usize,
    first: String,
}

/// What a body at position `round` of its plan is called on stderr. Only two
/// rounds exist, so a later body is named as one that follows them; the
/// ledger keeps the position.
fn round_label(round: usize) -> String {
    match round {
        0..=2 => format!("round {round}"),
        _ => format!("body {round} after round 2"),
    }
}

/// The saved body of `plan_id`'s round 1, when the ledger has one.
pub(crate) fn round1_body(plan_id: &PlanId) -> Option<String> {
    let store = greenbelay_guard::journal::dir()?.join("plan-review");
    let rows = read_rows(&store.join("outcomes.jsonl")).ok()?;
    let sha = rows
        .iter()
        .filter(|v| {
            v.get("schema")
                .and_then(|s| s.as_str())
                .is_some_and(is_outcome_schema)
        })
        .find(|v| v.get("plan_id").and_then(|p| p.as_str()) == Some(plan_id.as_str()))?
        .get("first_round_sha")?
        .as_str()?
        .to_string();
    std::fs::read_to_string(store.join("bodies").join(format!("{sha}.md"))).ok()
}

/// The plan-review store under the journal directory, with its `bodies`
/// directory, created private.
fn prepare_store() -> Result<PathBuf, String> {
    let store = greenbelay_guard::journal::dir()
        .ok_or("no home directory, so the ledger cannot be located")?
        .join("plan-review");
    let bodies = store.join("bodies");
    plan_review::private_dir(&store)
        .and_then(|()| plan_review::private_dir(&bodies))
        .ok_or_else(|| format!("cannot create {}", bodies.display()))?;
    Ok(store)
}

/// The held ledger lock. Dropping it removes the holder file, then releases
/// the lock (fields drop after `drop`).
pub(crate) struct LedgerLock {
    _file: std::fs::File,
    holder: PathBuf,
}

impl Drop for LedgerLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.holder); // best effort: a stale file is labelled as such in the timeout message
    }
}

/// Take the ledger lock in `store` within [`record_lock_budget`]. A held
/// ledger is an error naming the lock and the last recorded holder, with
/// nothing recorded; the callers of `plan-review record`, `plan-apply` and
/// `implementation-review record` share it.
pub(crate) fn lock_ledger(store: &Path) -> Result<LedgerLock, String> {
    let lock_path = store.join(LOCK_FILE);
    let budget = record_lock_budget();
    match greenbelay_guard::lock::lock_within(&lock_path, budget) {
        Ok(Some(file)) => {
            // Only while the lock is held. A panic leaves the file behind,
            // which the timeout message already calls possibly stale.
            let holder = store.join(HOLDER_FILE);
            let _ = std::fs::write(&holder, format!("{}\n", std::process::id())); // best effort: a failed write only loses the holder's name
            Ok(LedgerLock {
                _file: file,
                holder,
            })
        }
        Ok(None) => {
            let who = std::fs::read_to_string(store.join(HOLDER_FILE))
                .ok()
                .and_then(|t| t.trim().parse::<u32>().ok())
                .map_or_else(
                    || "no holder recorded".to_string(),
                    |pid| {
                        format!("last recorded holder pid {pid}, may be stale: check `ps -p {pid}`")
                    },
                );
            Err(format!(
                "ledger lock {} still held after {} ms ({who}); nothing was recorded; retry the same command",
                lock_path.display(),
                budget.as_millis()
            ))
        }
        Err(e) => Err(format!(
            "cannot lock the ledger {}: {e}",
            lock_path.display()
        )),
    }
}

fn record(
    plan: &Path,
    transcript: Option<PathBuf>,
    findings: &[serde_json::Value],
) -> Result<(String, u8), String> {
    let store = prepare_store()?;
    let _held = lock_ledger(&store)?;
    record_locked(&store, plan, transcript, findings)
}

/// `record` with the ledger lock already held by the caller.
fn record_locked(
    store: &Path,
    plan: &Path,
    transcript: Option<PathBuf>,
    findings: &[serde_json::Value],
) -> Result<(String, u8), String> {
    let text = std::fs::read_to_string(plan)
        .map_err(|e| format!("cannot read {}: {e}", plan.display()))?;
    let real = plan_review::real(plan);
    let real = real.to_string_lossy().into_owned();
    let plan_sha = crate::plan_text::body_sha(&text);
    let (transcript, found) = match transcript {
        Some(t) => {
            let l = launches_resumable(&t, &real)
                .map_err(|e| format!("cannot read transcript {}: {e}", t.display()))?;
            (t, l)
        }
        None => discover(&real, &plan_sha, launches_resumable)
            .ok_or_else(|| no_transcript_message(&real))?,
    };
    if found.is_empty() {
        return Err(format!(
            "{} has no completed plan-review of {real}",
            transcript.display()
        ));
    }
    // The agent's name stands for its role: resolve every stdin role before
    // any ledger line is written, and store the resolved one.
    let known: Vec<String> = found.iter().map(|l| l.role.clone()).collect();
    let mut resolved: Vec<serde_json::Value> = Vec::with_capacity(findings.len());
    for (i, finding) in findings.iter().enumerate() {
        // Cloned because `findings` is shared with the caller; `role` was a
        // string field, so `finding` is a JSON object and the write below holds.
        let mut finding = finding.clone();
        if let Some(given) = finding.get("role").and_then(|r| r.as_str()) {
            let role = plan_review::resolve_role(given, &known)
                .map_err(|why| format!("finding {i}: {why}"))?;
            finding["role"] = role.into();
        }
        resolved.push(finding);
    }
    let findings = &resolved[..];
    // A round is a body: numbered in the order bodies first appear.
    let mut shas: Vec<&str> = Vec::new();
    for l in &found {
        if !shas.contains(&l.sha.as_str()) {
            shas.push(&l.sha);
        }
    }
    let round_of = |sha: &str| shas.iter().position(|s| *s == sha).map_or(0, |i| i + 1);
    let top = shas.len();

    let io = |what: &str| {
        let what = what.to_string();
        move |e: std::io::Error| format!("{what}: {e}")
    };
    let bodies = store.join("bodies");
    let ledger = store.join("outcomes.jsonl");
    let Recorded {
        reviewed: mut seen,
        first_on_path,
        mut by_id,
    } = recorded(&ledger, &real).map_err(io(&format!("cannot read {}", ledger.display())))?;
    let before = seen.clone();
    // A body with no plan id (written before 4.3.0) keeps the per-path rule:
    // round 1 is the first body the LEDGER saw for this path, so a review
    // that spans sessions keeps one round-1 body to diff against.
    // holds-until: for these rows `round` is still counted within this
    // transcript; such a plan reviewed across sessions gets a second round 1.
    // A body with an id is placed within its plan, below.
    let first_round_sha = first_on_path.unwrap_or_else(|| shas[0].to_string());
    // A body's plan: the id `plan-panel` mapped it to; on a map miss, the
    // file's own live `plan-id:`, only when the file still holds that body.
    let file_id = crate::plan_id::live(&text);
    let id_of = |sha: &str| {
        crate::plan_id::id_for_body(sha)
            .or_else(|| (sha == plan_sha).then(|| file_id.clone()).flatten())
    };
    // Per body: its plan id, and its round and round-1 body within that plan
    // (the ledger's bodies of the id first, then this transcript's, in order).
    let mut placed: BTreeMap<String, Placement> = BTreeMap::new();
    for sha in &shas {
        let placement = match id_of(sha) {
            Some(id) => {
                let list = by_id.entry(id.clone()).or_default();
                if !list.iter().any(|b| b == sha) {
                    list.push(sha.to_string());
                }
                Placement {
                    round: list.iter().position(|b| b == sha).map_or(1, |i| i + 1),
                    first: list[0].clone(),
                    plan_id: Some(id),
                }
            }
            None => Placement {
                plan_id: None,
                round: round_of(sha),
                first: first_round_sha.clone(),
            },
        };
        placed.insert(sha.to_string(), placement);
    }
    let place = |sha: &str| {
        placed.get(sha).cloned().unwrap_or(Placement {
            plan_id: None,
            round: round_of(sha),
            first: first_round_sha.clone(),
        })
    };

    // A row describes the body its reviewer read: the current file when it
    // is that body, else the copy an earlier call saved. A body that was
    // never saved records null, not a guess from another body.
    let features = |sha: &str| {
        let saved = (plan_sha != sha)
            .then(|| {
                let file = bodies.join(format!("{sha}.md"));
                std::fs::read_to_string(&file)
                    .map_err(|e| {
                        if e.kind() != std::io::ErrorKind::NotFound {
                            eprintln!("{BIN}: cannot read {}: {e}", file.display());
                        }
                    })
                    .ok()
            })
            .flatten();
        let body = match &saved {
            Some(s) => s.as_str(),
            None if plan_sha == sha => text.as_str(),
            None => return serde_json::Value::Null,
        };
        let meta = plan_review::meta(body);
        // One read of the trees for both: `areas` stays the repositories'
        // areas, `seat_source` and `seat_classes` say what seated the panel.
        // A body whose machine comment does not parse records `repos: []`
        // and null seats, as before: the hook refused that plan at
        // ExitPlanMode, so there is no panel to describe.
        let seated = meta.as_ref().ok().and_then(|m| {
            plan_review::seating(m, body)
                .map_err(|why| eprintln!("{BIN}: the panel's seats cannot be recorded: {why}"))
                .ok()
        });
        serde_json::json!({
            "areas": seated.as_ref().map(|s| json_list(&s.areas)).unwrap_or_else(|| serde_json::json!([])),
            "seat_source": seated.as_ref().map(|s| s.source.as_str()),
            "seat_classes": seated.as_ref().map(|s| json_list(&s.classes)),
            "repos": meta.as_ref().map(|m| json_list(&m.repos)).unwrap_or_else(|_| serde_json::json!([])),
            "body_lines": crate::plan_text::canonical(body).lines().count(),
            // The `plan-panel` counts of this body, without its round-1
            // words (a row's own body is what it describes).
            "counts": meta.as_ref().ok().map(|m| plan_review::counts(body, &m.repos, None).to_json()),
        })
    };

    let at = now();
    let mut buffer = String::new();
    // (round, body) of every row this call writes: a round counts within
    // its plan id, so it no longer indexes the transcript's bodies.
    let mut written: BTreeSet<(usize, String)> = BTreeSet::new();
    // The row written last: `said` names a body of its plan.
    let mut last_written: Option<(usize, String)> = None;
    let mut written_roles: BTreeSet<&str> = BTreeSet::new();
    let mut count = 0;
    // Rows appended per round, for `said`, summed across plan ids.
    let mut rows_per_round: BTreeMap<usize, usize> = BTreeMap::new();
    // The findings on stdin are this call's merge: they belong to the
    // highest round it writes, which is not always the transcript's top.
    let attach_round = found
        .iter()
        .filter(|l| {
            l.done
                .agent_id
                .as_ref()
                .is_some_and(|id| !seen.contains(&(id.clone(), l.sha.clone())))
        })
        .map(|l| place(&l.sha).round)
        .max();
    for l in &found {
        let Some(id) = l.done.agent_id.as_ref() else {
            continue;
        };
        if !seen.insert((id.clone(), l.sha.clone())) {
            continue;
        }
        let Placement {
            plan_id,
            round,
            first,
        } = place(&l.sha);
        let attach = Some(round) == attach_round;
        let mine: Vec<&serde_json::Value> = findings
            .iter()
            .filter(|f| attach && f.get("role").and_then(|r| r.as_str()) == Some(&l.role))
            .collect();
        // Stdin wins for a role it names; else what the reviewer wrote.
        let (listed, unparsed) = if mine.is_empty() {
            let (parsed, unparsed) = findings_of(&l.done.result);
            let rows: Vec<serde_json::Value> = parsed
                .iter()
                .map(|(n, sev)| serde_json::json!({"n": n, "severity": sev.as_str()}))
                .collect();
            (rows, Some(unparsed))
        } else {
            (mine.iter().map(|f| (*f).clone()).collect(), None)
        };
        let row = serde_json::json!({
            "schema": SCHEMA,
            "recorded_at": at,
            "role": l.role,
            "agent_id": id,
            "model": l.done.model,
            "tokens": l.done.tokens,
            "seconds": l.done.duration_ms.map(|ms| ms as f64 / 1000.0),
            "round": round,
            "body_sha": l.sha,
            "first_round_sha": first,
            "plan_id": plan_id.as_ref().map(|id| id.as_str()),
            "plan_path": real,
            "plan": features(&l.sha),
            "verdict": verdict(&l.done.result),
            "remit": json_list(&plan_review::remit(&l.role)),
            "findings": listed,
        });
        let mut row = row;
        if let Some(u) = unparsed {
            row["findings_unparsed"] = u.into();
        }
        buffer.push_str(&row.to_string());
        buffer.push('\n');
        written.insert((round, l.sha.clone()));
        last_written = Some((round, l.sha.clone()));
        if attach {
            written_roles.insert(l.role.as_str());
        }
        count += 1;
        *rows_per_round.entry(round).or_default() += 1;
    }
    if count > 0 {
        let mut f =
            open_ledger(&ledger).map_err(io(&format!("cannot open {}", ledger.display())))?;
        f.write_all(buffer.as_bytes())
            .and_then(|()| f.flush())
            .map_err(io(&format!("cannot write {}", ledger.display())))?;
    }

    // A stdin finding no new row took is a disposition for a reviewer already
    // on record: appended, never deduped.
    let mut dispositions = 0;
    if !findings.is_empty() {
        let mut buffer = String::new();
        for f in findings {
            let Some(role) = f.get("role").and_then(|r| r.as_str()) else {
                continue;
            };
            let taken = written_roles.contains(role);
            let target = found
                .iter()
                .filter(|l| l.role == role && l.done.agent_id.is_some())
                .filter(|l| {
                    let id = l.done.agent_id.clone().unwrap_or_default();
                    before.contains(&(id, l.sha.clone()))
                })
                .max_by_key(|l| round_of(&l.sha));
            let (false, Some(l)) = (taken, target) else {
                continue;
            };
            let mut row = serde_json::json!({
                "schema": DISPOSITION_SCHEMA,
                "recorded_at": at,
                "agent_id": l.done.agent_id,
                "body_sha": l.sha,
                "role": role,
                "n": f.get("n").cloned().unwrap_or(serde_json::Value::Null),
                "disposition": f.get("disposition"),
            });
            if let Some(note) = f.get("note").filter(|n| n.is_string()) {
                row["note"] = note.clone();
            }
            buffer.push_str(&row.to_string());
            buffer.push('\n');
            dispositions += 1;
        }
        if dispositions > 0 {
            let mut f =
                open_ledger(&ledger).map_err(io(&format!("cannot open {}", ledger.display())))?;
            f.write_all(buffer.as_bytes())
                .and_then(|()| f.flush())
                .map_err(io(&format!("cannot write {}", ledger.display())))?;
        }
    }

    for (round, sha) in &written {
        let (round, sha) = (*round, sha.as_str());
        if plan_sha != sha {
            eprintln!(
                "plan text of {} not saved: the plan changed since it was reviewed",
                round_label(round)
            );
            continue;
        }
        match create_body(&bodies.join(format!("{sha}.md"))) {
            Ok(mut f) => {
                f.write_all(text.as_bytes())
                    .map_err(io("cannot save the plan body"))?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("cannot save the plan body: {e}")),
        }
    }
    prune(&bodies);

    // Reported after the write: the rows that resolved are already safe.
    let mut missing = false;
    for l in found.iter().filter(|l| l.done.agent_id.is_none()) {
        eprintln!(
            concat!(greenbelay_guard::bin!(), ": no agent id for {} in {}"),
            l.role,
            transcript.display()
        );
        missing = true;
    }

    // Round numbers of different plan ids are not comparable, so the body
    // named is the highest one written for the last written row's plan.
    let (round, sha) = match &last_written {
        Some((r, s)) => {
            let plan_id = place(s).plan_id;
            written
                .iter()
                .rev()
                .find(|(_, other)| place(other).plan_id == plan_id)
                .map_or((*r, s.as_str()), |(r, s)| (*r, s.as_str()))
        }
        None => (place(shas[top - 1]).round, shas[top - 1]),
    };
    let label = round_label(round);
    let mut said = if rows_per_round.len() > 1 {
        let listed: String = rows_per_round
            .iter()
            .map(|(round, rows)| format!("{}: {rows}; ", round_label(*round)))
            .collect();
        format!("wrote {count} rows ({listed}last plan {})\n", &sha[..12])
    } else if count > 0 {
        format!("wrote {count} rows ({label}, plan {})\n", &sha[..12])
    } else if missing {
        format!("no rows written for {label} of {}\n", &sha[..12])
    } else {
        format!(
            "already recorded {label} of {}; nothing written\n",
            &sha[..12]
        )
    };
    if dispositions > 0 {
        said.push_str(&format!("wrote {dispositions} disposition rows\n"));
    }
    Ok((said, u8::from(missing)))
}

/// Saved bodies are for looking back at a recent review, not an archive.
/// A failure is said on stderr and never fails the call: the rows are
/// already written, and a body left over is harmless.
fn prune(dir: &Path) {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("{BIN}: bodies in {} not pruned: {e}", dir.display());
            return;
        }
    };
    let now = std::time::SystemTime::now();
    for e in entries.flatten() {
        let old = e
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| now.duration_since(t).ok())
            .is_some_and(|d| d.as_secs() > BODY_TTL);
        if old {
            if let Err(why) = std::fs::remove_file(e.path()) {
                eprintln!("{BIN}: body {} not pruned: {why}", e.path().display());
            }
        }
    }
}

pub(crate) const IMPL_SCHEMA: &str = names::IMPL_REVIEW_OUTCOME_SCHEMA;
const IMPL_ROLE: &str = "implementation-review";
const RETIRE_MIN_REVIEWS: u64 = 20;
const RETIRE_BELOW: f64 = 0.05;
/// The severity indexes that count as serious: blocking and high.
const SERIOUS: std::ops::Range<usize> = 0..2;

/// One (role, model) line of `plan-review stats`.
#[derive(Default, Debug, PartialEq)]
pub struct Stat {
    pub reviews: u64,
    pub found: [u64; 4],
    pub accepted: [u64; 4],
    /// Parsed findings no disposition row and no merge row settled.
    pub unresolved: [u64; 4],
    /// Reviews recorded before findings were parsed: `findings` empty and no
    /// `findings_unparsed`.
    pub predating: u64,
    /// Reviews that closed approve-with-changes or rework with no parsed
    /// finding, though the parser ran.
    pub verdict_without_findings: u64,
    /// Sum of `tokens` over the reviews that carry it.
    pub tokens: u64,
    /// Sum of `seconds` over the reviews that carry it, whether or not they
    /// carry `tokens`: `s/review` divides by [`Stat::seconds_rows`].
    pub seconds: f64,
    /// Reviews with no `tokens`: in neither the token sum nor its denominators.
    pub cost_missing: u64,
    /// Reviews that carry `seconds`.
    pub seconds_rows: u64,
    /// Accepted plus unresolved blocking and high findings of the reviews
    /// that carry `tokens`.
    pub serious_in_cost_rows: u64,
    /// Implementation reviews of a tree the hook matched as a copy of a
    /// registered block (`copy` on the row, or `profiles-copy-matched` in the
    /// journal for its tree).
    pub copies: u64,
    /// Blocking and high findings fixed in those reviews: code defects found
    /// in a copy.
    pub copy_defects: u64,
}

impl Stat {
    /// Accepted blocking and high findings per review.
    pub fn accepted_per_review(&self) -> f64 {
        if self.reviews == 0 {
            return 0.0;
        }
        (self.accepted[0] + self.accepted[1]) as f64 / self.reviews as f64
    }

    /// Accepted plus unresolved blocking and high findings per review: an
    /// unresolved finding is not evidence that the seat caught nothing.
    pub fn serious_per_review(&self) -> f64 {
        if self.reviews == 0 {
            return 0.0;
        }
        let serious: u64 = SERIOUS.map(|i| self.accepted[i] + self.unresolved[i]).sum();
        serious as f64 / self.reviews as f64
    }

    /// Reviews that carry `tokens`.
    fn cost_rows(&self) -> u64 {
        self.reviews - self.cost_missing
    }

    /// Thousands of tokens per review, over the reviews that carry `tokens`.
    pub fn ktok_per_review(&self) -> Option<u64> {
        (self.cost_rows() > 0).then(|| self.tokens / (1000 * self.cost_rows()))
    }

    /// Seconds per review, over the reviews that carry `seconds`.
    pub fn seconds_per_review(&self) -> Option<u64> {
        (self.seconds_rows > 0).then(|| (self.seconds / self.seconds_rows as f64) as u64)
    }

    /// Thousands of tokens per serious finding of the reviews that carry `tokens`.
    pub fn ktok_per_serious(&self) -> Option<u64> {
        (self.serious_in_cost_rows > 0).then(|| self.tokens / (1000 * self.serious_in_cost_rows))
    }

    /// Tokens per serious finding of the reviews that carry `tokens`.
    pub fn tokens_per_serious(&self) -> Option<f64> {
        (self.serious_in_cost_rows > 0)
            .then(|| self.tokens as f64 / self.serious_in_cost_rows as f64)
    }

    pub fn retire_candidate(&self) -> bool {
        self.reviews >= RETIRE_MIN_REVIEWS && self.serious_per_review() < RETIRE_BELOW
    }
}

/// What settles a parsed finding, read from the whole ledger so a merge row
/// or a disposition row appended after the review rows still counts.
struct Settled<'a> {
    /// The latest disposition row per (agent id, body sha, n).
    dispositions: std::collections::BTreeMap<(&'a str, &'a str, u64), &'a str>,
    /// The `role#n` labels merged into each body sha, over every merge row.
    applied: std::collections::BTreeMap<&'a str, BTreeSet<&'a str>>,
}

impl<'a> Settled<'a> {
    fn of(rows: &'a [serde_json::Value]) -> Settled<'a> {
        let mut out = Settled {
            dispositions: Default::default(),
            applied: Default::default(),
        };
        for r in rows {
            let text = |k: &str| r.get(k).and_then(|v| v.as_str());
            match text("schema") {
                Some(schema) if is_disposition_schema(schema) => {
                    if let (Some(id), Some(sha), Some(n), Some(d)) = (
                        text("agent_id"),
                        text("body_sha"),
                        r.get("n").and_then(|n| n.as_u64()),
                        text("disposition"),
                    ) {
                        out.dispositions.insert((id, sha, n), d);
                    }
                }
                Some(schema) if is_merge_schema(schema) => {
                    if let Some(sha) = text("body_sha_before") {
                        let labels = r
                            .get("applied_labels")
                            .and_then(|l| l.as_array())
                            .into_iter()
                            .flatten()
                            .filter_map(|l| l.as_str());
                        out.applied.entry(sha).or_default().extend(labels);
                    }
                }
                _ => {}
            }
        }
        out
    }

    /// The disposition of finding `f` of review row `r`: the one it was
    /// given (stdin), else the latest disposition row, else `accepted` when a
    /// merge of this row's body applied `role#n`, else `unresolved`.
    fn of_finding<'b>(&self, r: &'b serde_json::Value, f: &'b serde_json::Value) -> &'b str
    where
        'a: 'b,
    {
        if let Some(given) = f.get("disposition").and_then(|d| d.as_str()) {
            return given;
        }
        let text = |k: &str| r.get(k).and_then(|v| v.as_str()).unwrap_or("");
        let Some(n) = f.get("n").and_then(|n| n.as_u64()) else {
            return "unresolved";
        };
        if let Some(d) = self
            .dispositions
            .get(&(text("agent_id"), text("body_sha"), n))
        {
            return d;
        }
        let label = format!("{}#{n}", text("role"));
        if self
            .applied
            .get(text("body_sha"))
            .is_some_and(|l| l.contains(label.as_str()))
        {
            "accepted"
        } else {
            "unresolved"
        }
    }
}

/// The rows of both ledgers folded to one [`Stat`] per (role, model), in key
/// order. Rows of another schema (merge rows) are not reviews.
pub fn tally(rows: &[serde_json::Value]) -> std::collections::BTreeMap<(String, String), Stat> {
    tally_with(rows, &[])
}

/// The tree prefixes (12 hex digits) of the pushes the hook journalled as
/// `profiles-copy-matched`, in `journal` text.
pub fn copy_trees_in(journal: &str) -> Vec<String> {
    journal
        .lines()
        .filter_map(|line| {
            let mut fields = line.strip_prefix("F ")?.splitn(10, ' ');
            let (_ts, rule, _stance, outcome) = (
                fields.next()?,
                fields.next()?,
                fields.next()?,
                fields.next()?,
            );
            if rule != crate::implementation_review::RULE_ID || outcome != COPY_MATCHED {
                return None;
            }
            let excerpt = fields.nth(4)?;
            let short = excerpt.split_whitespace().next()?.strip_prefix("tree=")?;
            (!short.is_empty()).then(|| short.to_string())
        })
        .collect()
}

/// The journal outcome of a push the hook matched as a copy.
pub(crate) const COPY_MATCHED: &str = "profiles-copy-matched";

/// Whether the hook journalled a copy match for `tree` (a full content id):
/// the journal's prefix is the start of it.
pub(crate) fn tree_is_copy(copy_trees: &[String], tree: &str) -> bool {
    copy_trees
        .iter()
        .any(|short| tree.starts_with(short.as_str()))
}

/// [`tally`] with the trees the journal says were copies. A row is a copy
/// when it carries `"copy": true` or its tree is in `copy_trees`; a row
/// without the key is not a copy by its own word.
pub fn tally_with(
    rows: &[serde_json::Value],
    copy_trees: &[String],
) -> std::collections::BTreeMap<(String, String), Stat> {
    let settled = Settled::of(rows);
    let mut out: std::collections::BTreeMap<(String, String), Stat> = Default::default();
    for r in rows {
        let text = |k: &str| r.get(k).and_then(|v| v.as_str()).unwrap_or("");
        let (role, accepted_word, plan_review) = match text("schema") {
            schema if is_outcome_schema(schema) => (text("role").to_string(), "accepted", true),
            schema if is_impl_schema(schema) => (IMPL_ROLE.to_string(), "fixed", false),
            _ => continue,
        };
        let is_copy = !plan_review
            && (r.get("copy").and_then(|c| c.as_bool()) == Some(true)
                || tree_is_copy(copy_trees, text("tree")));
        let stat = out.entry((role, text("model").to_string())).or_default();
        stat.reviews += 1;
        stat.copies += u64::from(is_copy);
        let mut row_serious = 0;
        let list = r.get("findings").and_then(|f| f.as_array());
        if plan_review && list.is_none_or(|l| l.is_empty()) {
            if r.get("findings_unparsed").is_none() {
                stat.predating += 1;
            } else if ["approve-with-changes", "rework"].contains(&text("verdict")) {
                stat.verdict_without_findings += 1;
            }
        }
        for f in list.into_iter().flatten() {
            let Some(i) = f
                .get("severity")
                .and_then(|s| s.as_str())
                .and_then(|s| SEVERITIES.iter().position(|x| *x == s))
            else {
                continue;
            };
            stat.found[i] += 1;
            let disposition = if plan_review {
                settled.of_finding(r, f)
            } else {
                f.get("disposition").and_then(|d| d.as_str()).unwrap_or("")
            };
            if disposition == accepted_word {
                stat.accepted[i] += 1;
                row_serious += u64::from(SERIOUS.contains(&i));
                stat.copy_defects += u64::from(is_copy && SERIOUS.contains(&i));
            } else if disposition == "unresolved" {
                stat.unresolved[i] += 1;
                row_serious += u64::from(SERIOUS.contains(&i));
            }
        }
        match r.get("tokens").and_then(|t| t.as_u64()) {
            Some(tokens) => {
                stat.tokens += tokens;
                stat.serious_in_cost_rows += row_serious;
            }
            None => stat.cost_missing += 1,
        }
        if let Some(seconds) = r.get("seconds").and_then(|t| t.as_f64()) {
            stat.seconds += seconds;
            stat.seconds_rows += 1;
        }
    }
    out
}

/// A plan whose `PostToolUse` record was skipped (ledger lock busy), read
/// from the journal.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Skip {
    pub ts: u64,
    /// The first 12 hex digits of the plan's body sha when it was skipped.
    pub sha: String,
    pub plan: String,
}

/// The journalled skips in `journal` text (`F ts rule stance outcome session
/// repo mode arm excerpt`), in file order.
pub fn skips_in(journal: &str) -> Vec<Skip> {
    journal
        .lines()
        .filter_map(|line| {
            let mut f = line.strip_prefix("F ")?.splitn(9, ' ');
            let ts = f.next()?.parse::<u64>().ok()?;
            let (rule, _stance, outcome) = (f.next()?, f.next()?, f.next()?);
            if rule != HOOK_RULE || outcome != "skipped" {
                return None;
            }
            let (_session, _repo, _mode, _arm) = (f.next()?, f.next()?, f.next()?, f.next()?);
            // The excerpt is `<sha12> <plan path>`.
            let (sha, plan) = f.next()?.split_once(' ')?;
            Some(Skip {
                ts,
                sha: sha.to_string(),
                plan: plan.trim().to_string(),
            })
        })
        .collect()
}

/// The skips no later `record` made up for: no review row for the plan holds
/// that body, and none was recorded for the plan since the skip. One per
/// (plan, body), the latest.
pub fn unrecorded_skips(rows: &[serde_json::Value], skips: &[Skip]) -> Vec<Skip> {
    let mut out: std::collections::BTreeMap<(String, String), Skip> = Default::default();
    for s in skips {
        let caught_up = rows.iter().any(|r| {
            let text = |k: &str| r.get(k).and_then(|v| v.as_str()).unwrap_or("");
            is_outcome_schema(text("schema"))
                && text("plan_path") == s.plan
                && (text("body_sha").starts_with(&s.sha)
                    || r.get("recorded_at").and_then(|t| t.as_u64()).unwrap_or(0) >= s.ts)
        });
        if !caught_up {
            out.insert((s.plan.clone(), s.sha.clone()), s.clone());
        }
    }
    out.into_values().collect()
}

/// How `plan-review stats` prints.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Text,
    Json,
}

/// `plan-review stats`: what the panel's seats caught, per role and model.
pub fn stats_report(rows: &[serde_json::Value], model: Option<&str>, format: Format) -> String {
    stats_report_with(rows, &[], &[], model, format)
}

/// [`stats_report`] with the journalled skips, for the plans a record missed.
pub fn stats_report_with(
    rows: &[serde_json::Value],
    skips: &[Skip],
    copy_trees: &[String],
    model: Option<&str>,
    format: Format,
) -> String {
    let tallied = tally_with(rows, copy_trees);
    let shown: Vec<_> = tallied
        .iter()
        .filter(|((_, m), _)| model.is_none_or(|want| want == m))
        .collect();
    let missed = unrecorded_skips(rows, skips);
    if format == Format::Json {
        let mut list: Vec<serde_json::Value> = shown
            .iter()
            .map(|((role, model), s)| {
                let by = |a: &[u64; 4]| {
                    serde_json::json!({
                        "blocking": a[0], "high": a[1], "medium": a[2], "low": a[3]
                    })
                };
                serde_json::json!({
                    "role": role,
                    "model": model,
                    "reviews": s.reviews,
                    "findings": by(&s.found),
                    "accepted": by(&s.accepted),
                    "unresolved": by(&s.unresolved),
                    "accepted_high_or_blocking_per_review": s.accepted_per_review(),
                    "serious_per_review": s.serious_per_review(),
                    "tokens": s.tokens,
                    "seconds": s.seconds,
                    "seconds_rows": s.seconds_rows,
                    "cost_missing": s.cost_missing,
                    "tokens_per_serious": s.tokens_per_serious(),
                    "copies": s.copies,
                    "copy_defects": s.copy_defects,
                    "predate_change": s.predating,
                    "verdict_without_findings": s.verdict_without_findings,
                    "retire_candidate": s.retire_candidate(),
                })
            })
            .collect();
        list.extend(missed.iter().map(|s| {
            serde_json::json!({"record_skipped": s.plan, "body_sha": s.sha, "skipped_at": s.ts})
        }));
        return format!("{}\n", serde_json::Value::Array(list));
    }
    let mut out = String::new();
    let sev = |a: &[u64; 4]| format!("{}/{}/{}/{}", a[0], a[1], a[2], a[3]);
    for ((role, model), s) in &shown {
        let model = if model.is_empty() { "-" } else { model };
        out.push_str(&format!(
            "{role}\t{model}\treviews={}\tfound={}\taccepted={}",
            s.reviews,
            sev(&s.found),
            sev(&s.accepted),
        ));
        if s.unresolved != [0; 4] {
            out.push_str(&format!("\tunresolved={}", sev(&s.unresolved)));
        }
        out.push_str(&format!("\tserious/review={:.2}", s.serious_per_review()));
        let whole = |n: Option<u64>| n.map_or_else(|| "-".to_string(), |n| n.to_string());
        out.push_str(&format!(
            "\tktok/review={}\ts/review={}\tktok/serious={}",
            whole(s.ktok_per_review()),
            whole(s.seconds_per_review()),
            whole(s.ktok_per_serious()),
        ));
        if s.copies > 0 {
            out.push_str(&format!(
                "\tcopies={}\tcopy-defects={}",
                s.copies, s.copy_defects
            ));
        }
        if s.predating > 0 {
            out.push_str(&format!("\tpredate-change={}", s.predating));
        }
        if s.cost_missing > 0 {
            out.push_str(&format!("\tcost-missing={}", s.cost_missing));
        }
        if s.retire_candidate() {
            out.push_str("\tretire-candidate");
        }
        out.push('\n');
    }
    for ((role, model), s) in &shown {
        if s.verdict_without_findings > 0 {
            let model = if model.is_empty() { "-" } else { model };
            out.push_str(&format!(
                "no-parsed-findings\t{role}\t{model}\t{} reviews closed approve-with-changes or rework with 0 parsed findings\n",
                s.verdict_without_findings
            ));
        }
    }
    for s in &missed {
        out.push_str(&format!(
            concat!(
                "record-skipped\t{}\tbody={}\tcatch up: ",
                greenbelay_guard::bin!(),
                " plan-review record {}\n"
            ),
            s.plan, s.sha, s.plan
        ));
    }
    out
}

/// The ledgers' path under the journal directory, for `store`.
fn ledger_path(store: &str) -> Result<PathBuf, String> {
    Ok(greenbelay_guard::journal::dir()
        .ok_or("no home directory, so the ledger cannot be located")?
        .join(store)
        .join("outcomes.jsonl"))
}

fn run_stats(args: &[String]) -> (String, ExitCode) {
    let usage = |why: &str| {
        eprint!("{BIN}: {why}\n\n{USAGE}");
        (String::new(), ExitCode::from(2))
    };
    if args.iter().any(|a| a == "--time") {
        return crate::plan_time::run(args);
    }
    if args
        .iter()
        .any(|a| a == "--since" || a.starts_with("--since="))
    {
        return usage("--since applies only with --time");
    }
    let (mut json, mut model) = (false, None::<String>);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--json" {
            json = true;
        } else if a == "--model" {
            let Some(v) = it.next() else {
                return usage("--model needs a model id");
            };
            model = Some(v.clone());
        } else if let Some(v) = a.strip_prefix("--model=") {
            model = Some(v.to_string());
        } else {
            return usage(&format!("unexpected argument `{a}`"));
        }
    }
    let mut rows = Vec::new();
    for store in ["plan-review", crate::impl_review_outcomes::STORE] {
        let read = ledger_path(store)
            .and_then(|p| read_rows(&p).map_err(|e| format!("cannot read {}: {e}", p.display())));
        match read {
            Ok(mut r) => rows.append(&mut r),
            Err(why) => {
                eprintln!("{BIN}: {why}");
                return (String::new(), ExitCode::from(1));
            }
        }
    }
    let journal: String = greenbelay_guard::journal::paths()
        .iter()
        .filter_map(|p| std::fs::read_to_string(p).ok()) // an absent or unreadable journal file holds no copy match; the row is then untagged
        .collect();
    (
        stats_report_with(
            &rows,
            &skips_in(&journal),
            &copy_trees_in(&journal),
            model.as_deref(),
            if json { Format::Json } else { Format::Text },
        ),
        ExitCode::SUCCESS,
    )
}

/// What a ledger row says seated its panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordedSeats {
    Paths,
    Areas,
}

/// What seated the panel a row's reviewer sat on. A row written before
/// 3.22.0 has no `seat_source` key, and its panel was seated from areas.
/// `None` when the row recorded no plan, or a `seat_source` that is null
/// (the repositories could not be read) or not one of the two names: never
/// counted on either side of the budget measure.
pub fn seat_source(row: &serde_json::Value) -> Option<RecordedSeats> {
    let plan = row.get("plan").filter(|p| p.is_object())?;
    match plan.get("seat_source") {
        None => Some(RecordedSeats::Areas),
        Some(value) => match value.as_str()? {
            "paths" => Some(RecordedSeats::Paths),
            "areas" => Some(RecordedSeats::Areas),
            _ => None,
        },
    }
}

#[cfg(test)]
mod tests {
    /// f172: a file without `path=<plan> sha=` is never handed to the
    /// parser; one with it is. The result alone is empty either way (no
    /// launch is completed in these files), so the stub's flag is the check.
    #[test]
    fn a_file_that_never_names_the_plan_is_not_parsed() {
        use std::sync::atomic::{AtomicBool, Ordering};
        static PARSED: AtomicBool = AtomicBool::new(false);
        fn spy(
            _: std::io::BufReader<std::fs::File>,
            _: &str,
        ) -> Vec<crate::plan_review::Completed> {
            PARSED.store(true, Ordering::SeqCst);
            Vec::new()
        }
        let dir = std::env::temp_dir().join(format!("gb-f172-spy-{}", std::process::id()));
        // A stale directory from an earlier failed run; absent on a fresh one.
        if let Err(e) = std::fs::remove_dir_all(&dir) {
            assert_eq!(e.kind(), std::io::ErrorKind::NotFound, "{e}");
        }
        std::fs::create_dir_all(&dir).unwrap();
        let plan = "/p/docs/plans/x.md";
        let other = dir.join("other.jsonl");
        // Names the plan, but not as a review block's path.
        std::fs::write(
            &other,
            format!("{{\"text\":\"see {plan} and path=/p/docs/plans/x.md.bak sha=\"}}\n"),
        )
        .unwrap();
        assert!(super::collect(&other, plan, spy).unwrap().is_empty());
        assert!(
            !PARSED.load(Ordering::SeqCst),
            "a file without the needle was parsed"
        );
        let hit = dir.join("hit.jsonl");
        std::fs::write(
            &hit,
            format!(
                "{{\"prompt\":\"<<<PLAN path={plan} sha={}>>>\"}}\n",
                "a".repeat(64)
            ),
        )
        .unwrap();
        assert!(super::collect(&hit, plan, spy).unwrap().is_empty());
        assert!(
            PARSED.load(Ordering::SeqCst),
            "a file with the needle was not parsed"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_needle_is_built_only_for_a_path_written_as_itself() {
        use super::needle;
        assert_eq!(
            needle("/a/docs/plans/2026-x.md").as_deref(),
            Some(&b"path=/a/docs/plans/2026-x.md sha="[..])
        );
        assert_eq!(
            needle("/a b/x.md").as_deref(),
            Some(&b"path=/a b/x.md sha="[..])
        );
        for escaped in [
            "/a<b.md",
            "/a>b.md",
            "/a&b.md",
            "/a\"b.md",
            "/a\\b.md",
            "/a\tb.md",
            "/a\u{7f}.md",
            "/caf\u{e9}/x.md",
        ] {
            assert_eq!(needle(escaped), None, "{escaped:?}");
        }
    }

    /// Reads at most `step` bytes per call, interrupting every other call.
    struct Dribble<'a> {
        remaining: &'a [u8],
        step: usize,
        interrupt: bool,
    }

    impl std::io::Read for Dribble<'_> {
        fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
            self.interrupt = !self.interrupt;
            if self.interrupt {
                return Err(std::io::ErrorKind::Interrupted.into());
            }
            let n = self.step.min(out.len()).min(self.remaining.len());
            out[..n].copy_from_slice(&self.remaining[..n]);
            self.remaining = &self.remaining[n..];
            Ok(n)
        }
    }

    #[test]
    fn the_needle_is_found_across_reads_of_any_size() {
        use super::{holds, CHUNK};
        let needle = b"path=/p/x.md sha=";
        // Straddles the first chunk's end.
        let mut transcript_bytes = vec![b'.'; CHUNK - 5];
        transcript_bytes.extend_from_slice(needle);
        transcript_bytes.extend_from_slice(&[b'.'; 100]);
        let size = transcript_bytes.len() as u64;
        for step in [1, 7, CHUNK, 2 * CHUNK] {
            let r = Dribble {
                remaining: &transcript_bytes,
                step,
                interrupt: false,
            };
            assert!(holds(r, needle, size).unwrap(), "step {step}");
        }
        // A near miss at the boundary, and a file shorter than the needle.
        let mut miss = vec![b'.'; CHUNK - 5];
        miss.extend_from_slice(&needle[..needle.len() - 1]);
        miss.push(b'!');
        for haystack in [&miss[..], &needle[..3]] {
            for step in [1, CHUNK] {
                let r = Dribble {
                    remaining: haystack,
                    step,
                    interrupt: false,
                };
                assert!(
                    !holds(r, needle, haystack.len() as u64).unwrap(),
                    "step {step}"
                );
            }
        }
    }

    /// f172 Escapes: a plan path with no needle turns the filter off, so a
    /// file without its block is still parsed.
    #[test]
    fn a_plan_path_without_a_needle_parses_every_file() {
        use std::sync::atomic::{AtomicBool, Ordering};
        static PARSED: AtomicBool = AtomicBool::new(false);
        fn spy(
            _: std::io::BufReader<std::fs::File>,
            _: &str,
        ) -> Vec<crate::plan_review::Completed> {
            PARSED.store(true, Ordering::SeqCst);
            Vec::new()
        }
        let dir = std::env::temp_dir().join(format!("gb-f172-esc-{}", std::process::id()));
        // A stale directory from an earlier failed run; absent on a fresh one.
        if let Err(e) = std::fs::remove_dir_all(&dir) {
            assert_eq!(e.kind(), std::io::ErrorKind::NotFound, "{e}");
        }
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("t.jsonl");
        std::fs::write(&file, "{\"text\":\"nothing here\"}\n").unwrap();
        for plan in ["/p/caf\u{e9}.md", "/p/a\"b.md"] {
            PARSED.store(false, Ordering::SeqCst);
            assert!(super::collect(&file, plan, spy).unwrap().is_empty());
            assert!(PARSED.load(Ordering::SeqCst), "{plan:?} was not parsed");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A read error during the search is returned to the caller, not taken
    /// for "no match".
    #[test]
    fn a_failing_read_is_returned_by_the_search() {
        struct Broken;
        impl std::io::Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                Err(std::io::ErrorKind::Other.into())
            }
        }
        assert!(super::holds(Broken, b"path=", 10).is_err());
    }

    #[test]
    fn find_jumps_between_first_bytes() {
        use super::find;
        assert!(find(b"ppppath=", b"path="));
        assert!(find(b"path=", b"path="));
        assert!(!find(b"path", b"path="));
        assert!(!find(b"", b"p"));
        assert!(find(b"x", b""));
    }

    #[test]
    fn a_row_of_either_schema_name_is_read() {
        use super::old;
        use greenbelay_guard::names;
        assert!(super::is_outcome_schema(names::REVIEW_OUTCOME_SCHEMA));
        assert!(super::is_outcome_schema(old::REVIEW_OUTCOME_SCHEMA));
        assert!(super::is_merge_schema(names::REVIEW_MERGE_SCHEMA));
        assert!(super::is_merge_schema(old::REVIEW_MERGE_SCHEMA));
        assert!(super::is_disposition_schema(
            names::REVIEW_DISPOSITION_SCHEMA
        ));
        assert!(super::is_disposition_schema(old::REVIEW_DISPOSITION_SCHEMA));
        assert!(super::is_impl_schema(names::IMPL_REVIEW_OUTCOME_SCHEMA));
        assert!(super::is_impl_schema(old::IMPL_REVIEW_OUTCOME_SCHEMA));
        assert!(!super::is_outcome_schema(names::REVIEW_MERGE_SCHEMA));
    }

    #[test]
    fn a_row_before_seat_sources_reads_as_areas() {
        use super::{seat_source, RecordedSeats};
        let old = serde_json::json!({"plan": {"areas": ["cli"], "repos": ["a"], "body_lines": 3}});
        assert_eq!(seat_source(&old), Some(RecordedSeats::Areas));
        let new = serde_json::json!({"plan": {"seat_source": "paths"}});
        assert_eq!(seat_source(&new), Some(RecordedSeats::Paths));
        for unknown in [
            serde_json::json!({"plan": null}),
            serde_json::json!({"plan": {"seat_source": null}}),
            serde_json::json!({"plan": {"seat_source": "pathz"}}),
            serde_json::json!({"plan": {"seat_source": 1}}),
        ] {
            assert_eq!(seat_source(&unknown), None, "{unknown}");
        }
    }

    use super::*;

    fn plan_row(
        tokens: Option<u64>,
        seconds: Option<f64>,
        severities: &[&str],
    ) -> serde_json::Value {
        let findings: Vec<_> = severities
            .iter()
            .enumerate()
            .map(|(n, s)| serde_json::json!({"n": n + 1, "severity": s, "disposition": "accepted"}))
            .collect();
        serde_json::json!({
            "schema": SCHEMA, "role": "architect", "model": "opus",
            "findings": findings, "tokens": tokens, "seconds": seconds,
        })
    }

    #[test]
    fn the_record_lock_budget_is_shortened_by_the_variable_and_never_exceeds_30_s() {
        use std::time::Duration;
        assert_eq!(parse_record_lock_budget(None), Duration::from_secs(30));
        assert_eq!(
            parse_record_lock_budget(Some("100")),
            Duration::from_millis(100)
        );
        assert_eq!(
            parse_record_lock_budget(Some("999999")),
            Duration::from_secs(30)
        );
        assert_eq!(
            parse_record_lock_budget(Some("abc")),
            Duration::from_secs(30)
        );
    }

    #[test]
    fn the_hook_lock_budget_parses_whole_milliseconds_and_never_exceeds_2_s() {
        use std::time::Duration;
        assert_eq!(parse_hook_lock_budget(None), Duration::from_secs(2));
        assert_eq!(parse_hook_lock_budget(Some("abc")), Duration::from_secs(2));
        assert_eq!(
            parse_hook_lock_budget(Some("150")),
            Duration::from_millis(150)
        );
        assert_eq!(parse_hook_lock_budget(Some("0")), Duration::ZERO);
        assert_eq!(
            parse_hook_lock_budget(Some("99999")),
            Duration::from_secs(2)
        );
        assert_eq!(
            parse_hook_lock_budget(Some("18446744073709551615")),
            Duration::from_secs(2)
        );
    }

    /// One push the hook matched as a copy and one ordinary push: stats count
    /// one copy with no defect, and the ordinary review stays untagged.
    #[test]
    fn a_copy_matched_push_is_counted_and_an_ordinary_one_is_not() {
        let copy_tree = "aaaaaaaaaaaa".to_string() + &"1".repeat(52);
        let plain_tree = "bbbbbbbbbbbb".to_string() + &"2".repeat(52);
        let journal = format!(
            "F 2026-11-10T00:00:00Z {rule} deny profiles-copy-matched sess1234 repo default x tree=aaaaaaaaaaaa fp:0123456789ab\n\
             F 2026-11-10T00:00:01Z {rule} deny profiles-copy-missed sess1234 repo default x tree=bbbbbbbbbbbb no entry\n",
            rule = crate::implementation_review::RULE_ID,
        );
        let copy_trees = copy_trees_in(&journal);
        assert_eq!(copy_trees, vec!["aaaaaaaaaaaa".to_string()]);
        assert!(tree_is_copy(&copy_trees, &copy_tree));
        assert!(!tree_is_copy(&copy_trees, &plain_tree));
        let row = |tree: &str| {
            serde_json::json!({
                "schema": IMPL_SCHEMA, "model": "opus", "tree": tree, "findings": [], "tokens": 1000, "seconds": 10.0,
            })
        };
        let tallied = tally_with(&[row(&copy_tree), row(&plain_tree)], &copy_trees);
        let copies: u64 = tallied.values().map(|s| s.copies).sum();
        let defects: u64 = tallied.values().map(|s| s.copy_defects).sum();
        assert_eq!((copies, defects), (1, 0), "{tallied:?}");
    }

    #[test]
    fn a_seats_cost_sums_only_the_rows_that_carry_it() {
        let rows = [
            plan_row(Some(30_000), Some(100.0), &["blocking", "high"]),
            plan_row(Some(50_000), None, &["low"]),
            plan_row(None, Some(51.5), &["blocking"]),
            plan_row(None, Some(48.5), &["low"]),
        ];
        let text = stats_report(&rows, None, Format::Text);
        assert_eq!(
            text,
            "architect\topus\treviews=4\tfound=2/1/0/2\taccepted=2/1/0/2\tserious/review=0.75\tktok/review=40\ts/review=66\tktok/serious=40\tcost-missing=2\n"
        );
        let json: serde_json::Value =
            serde_json::from_str(&stats_report(&rows, None, Format::Json)).unwrap();
        assert_eq!(json[0]["tokens"], 80_000);
        assert_eq!(json[0]["seconds"], 200.0);
        assert_eq!(json[0]["seconds_rows"], 3);
        assert_eq!(json[0]["cost_missing"], 2);
        assert_eq!(json[0]["tokens_per_serious"], 40_000.0);
    }

    #[test]
    fn no_serious_finding_prints_a_dash_and_null() {
        let rows = [plan_row(Some(12_000), Some(10.0), &["low"])];
        let text = stats_report(&rows, None, Format::Text);
        assert!(
            text.contains("\tktok/review=12\ts/review=10\tktok/serious=-\n"),
            "{text}"
        );
        let json: serde_json::Value =
            serde_json::from_str(&stats_report(&rows, None, Format::Json)).unwrap();
        assert!(json[0]["tokens_per_serious"].is_null());
    }

    #[test]
    fn an_implementation_review_row_has_no_cost() {
        let rows = [serde_json::json!({"schema": IMPL_SCHEMA, "model": "opus", "findings": []})];
        let text = stats_report(&rows, None, Format::Text);
        assert_eq!(
            text,
            "implementation-review\topus\treviews=1\tfound=0/0/0/0\taccepted=0/0/0/0\tserious/review=0.00\tktok/review=-\ts/review=-\tktok/serious=-\tcost-missing=1\n"
        );
    }

    #[test]
    fn the_output_contract_example_parses() {
        let r = "Verdict: approve-with-changes\n\n**Findings:**\n1. [blocking] Section A: x. Edit: y.\n   evidence 2. [low] not a finding\n**2. [high]** B\n3. [low] C\n\n**Patches:**\n````json\n[]\n````\n4. [high] after\n";
        assert_eq!(
            findings_of(r),
            (
                vec![
                    (1, Severity::Blocking),
                    (2, Severity::High),
                    (3, Severity::Low)
                ],
                0
            )
        );
    }

    #[test]
    fn a_malformed_numbered_line_is_counted_not_parsed() {
        let r = "Findings:\n1. [high] ok\n2. [severe] bad\n3. no severity\n";
        assert_eq!(findings_of(r), (vec![(1, Severity::High)], 2));
    }

    /// A reviewer on 2026-10-22 wrote its findings as `1. **[high] text**`:
    /// bold after the number. The live ledger counted both as unparsed.
    #[test]
    fn bold_after_the_number_parses() {
        let r = "Verdict: approve-with-changes\n\n**Findings:**\n\n\
                 1. **[high] A delta round that resumes the reviewer is never recorded.**\n\
                 2. **[high] The disposition is fixed at write time.**\n\n\
                 **What I would measure:**\n";
        assert_eq!(
            findings_of(r),
            (vec![(1, Severity::High), (2, Severity::High)], 0)
        );
    }

    #[test]
    fn none_gives_no_findings() {
        assert_eq!(
            findings_of("Verdict: approve\nFindings:\nNone.\n"),
            (vec![], 0)
        );
        assert_eq!(findings_of("no list at all"), (vec![], 0));
    }

    #[test]
    fn a_numbered_line_after_the_measure_heading_is_ignored() {
        let r = "Findings:\n1. [medium] a\nWhat I would measure:\n2. [high] b\n3. junk\n";
        assert_eq!(findings_of(r), (vec![(1, Severity::Medium)], 0));
    }

    #[test]
    fn a_reason_after_the_word_is_the_note_and_only_an_exact_word_counts() {
        let ok = super::parse_findings(
            r#"[{"role":"unix","severity":"low","disposition":"rejected: duplicate of tui#2"}]"#,
        )
        .unwrap();
        assert_eq!(ok[0]["disposition"], "rejected");
        assert_eq!(ok[0]["note"], "duplicate of tui#2");
        for bad in [
            "accepted-with-changes",
            "accepted with changes",
            "Accepted",
            "maybe: accepted",
        ] {
            let json = format!(r#"[{{"role":"unix","severity":"low","disposition":"{bad}"}}]"#);
            assert!(super::parse_findings(&json).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_bad_disposition_says_the_finding_is_named_by_n() {
        let err =
            super::parse_findings(r#"[{"role":"unix","severity":"low","disposition":"fixed it"}]"#)
                .unwrap_err();
        assert_eq!(
            err,
            "finding 0: unknown disposition fixed it; one of accepted|rejected|decision (the finding is named by its number in \"n\", not by text; or pass --accept/--reject/--decision role#n)"
        );
        let sev =
            super::parse_findings(r#"[{"role":"unix","severity":"x","disposition":"accepted"}]"#)
                .unwrap_err();
        assert!(!sev.contains("\"n\""), "{sev}");
    }
}
