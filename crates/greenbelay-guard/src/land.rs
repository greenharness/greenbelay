//! `amont land` read as a push.
//!
//! A land runs `git push` as a child process, so the hook never sees that
//! push: without this, every guard keyed on `git push` (implementation
//! review, preview) would be walked around by typing `amont land` instead.
//! And a land's target is not on its command line: amont computes it at run
//! time from git config and HEAD. Re-implementing that here would drift, so
//! amont answers the question itself: `amont land --dry-run --json` (1.54.0)
//! says what a land would push, reading local git state only.
//!
//! Only one shape is read: `amont land [--detach] [--json] [--force]`, or
//! `amont land [--detach] --tag <name> [--json]` (amont 2.0, one existing tag), optionally
//! after one `cd <literal path> &&`, alone in the command, in the foreground.
//! Anything around it could change what the land does between this hook and
//! the push (a `git commit` before it moves HEAD, `git fetch --set-upstream`
//! moves its upstream), change what it runs against (`GIT_DIR=…`, `env`,
//! `sudo`), or separate the Bash result from the land's own result
//! (`amont land; true`, a pipe, `&`). Every such shape is unresolvable,
//! which a guard under deny holds, and the message names the one shape that
//! is read.
//!
//! What a land actually pushed is read afterwards from its receipt, not from
//! the tracking ref, which git itself moves from 2.56 on any accepted push to
//! a URL that matches a remote.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use crate::shell::{Connector, Parsed, Simple};

/// What the dry-run may cost inside a hook whose own budget is ~19 s.
const BUDGET: Duration = Duration::from_secs(3);

/// The one shape, named in every refusal.
pub const SHAPE: &str =
    "only `greengate land [--json] [--force]` (or `amont land [--json] [--force]`), its detached form `greengate land --detach [--json] [--force]`, or `greengate land --tag <name> [--json]`, alone in the command or after one `cd <dir> &&`, in the foreground, is read";

/// Is this clause an `amont land`?
pub fn is_land(cmd: &Simple) -> bool {
    cmd.program().is_some_and(crate::gate::is_gate_program) && cmd.subcommand() == Some("land")
}

/// Is this clause exactly `greengate land --wait <one plain path>` (or
/// `--wait=<path>`, or the `amont` spelling)? It waits on a detached land's
/// receipt and publishes nothing, so no guard keyed on a push has anything to
/// hold. Any other flag beside `--wait` makes it an ordinary land, which
/// [`shape`] reads.
pub fn is_wait_only(cmd: &Simple) -> bool {
    wait_path(cmd).is_some()
}

/// The receipt path a lone `land --wait` follows.
pub fn wait_path(cmd: &Simple) -> Option<&str> {
    if !is_land(cmd) {
        return None;
    }
    let words = &cmd.words;
    if words.iter().any(|w| w.expanded) || !cmd.redirects.is_empty() || cmd.heredoc {
        return None;
    }
    if words.iter().take(2).any(|w| w.quoted) {
        return None;
    }
    // Only the path may be quoted, never `--wait` itself: greengate prints the
    // wait with the path in single quotes, and a quoted word that nothing
    // expanded is one path. A backslash is refused: inside double quotes the
    // shell keeps most of them, so the path read here could name another file.
    let (path_word, path) = match words.as_slice() {
        [_, _, flag, path] if !flag.quoted && flag.text == "--wait" => (path, path.text.as_str()),
        [_, _, joined] if joined.raw.starts_with("--wait=") => {
            (joined, joined.text.strip_prefix("--wait=")?)
        }
        _ => return None,
    };
    (plain_name(path) && !path_word.raw.contains('\\')).then_some(path)
}

/// The tag an `amont land --tag <name>` (or `--tag=<name>`) pushes, if it
/// names one. A land without `--tag` pushes the branch.
pub fn tag_of(cmd: &Simple) -> Option<String> {
    let words = &cmd.words;
    words.iter().enumerate().find_map(|(i, w)| {
        if w.text == "--tag" {
            words.get(i + 1).map(|n| n.text.clone())
        } else {
            w.text.strip_prefix("--tag=").map(str::to_string)
        }
    })
}

/// Is `cmd`, an `amont land` clause of `parsed`, the one shape that is read?
/// `background` is the payload's `run_in_background`.
pub fn shape(parsed: &Parsed, cmd: &Simple, background: bool) -> Result<(), &'static str> {
    if background {
        return Err("a land run in the background: its result is not known when the call returns");
    }
    if !parsed.fully_read() {
        return Err("the command around the land could not be read");
    }
    let clauses = parsed.clauses();
    let Some(last) = clauses.last() else {
        return Err(SHAPE);
    };
    if last.at != cmd.at || cmd.next.is_some() || cmd.nested.is_some() {
        return Err(SHAPE);
    }
    match clauses {
        [_] => {}
        [cd, _] => {
            let literal_dir = cd.words.len() == 2
                && cd.words[0].text == "cd"
                && !cd.words[0].quoted
                && !cd.words[1].expanded
                && !cd.words[1].text.trim().is_empty()
                && cd.words[1].text != "-"
                && cd.redirects.is_empty()
                && !cd.heredoc
                && cd.nested.is_none();
            if !literal_dir || cd.next != Some(Connector::AndAnd) {
                return Err(SHAPE);
            }
        }
        _ => return Err(SHAPE),
    }
    // `amont` itself first: an assignment (`GIT_DIR=…`) or a wrapper (`env`,
    // `sudo`, `timeout`) would make the dry-run below answer for another
    // repository or identity than the land's.
    let words = &cmd.words;
    let head = words.len() >= 2
        && crate::gate::is_gate_program(&words[0].text)
        && words[1].text == "land"
        && words.iter().all(|w| !w.quoted && !w.expanded);
    if !head || !cmd.redirects.is_empty() || cmd.heredoc {
        return Err(SHAPE);
    }
    // Flags: `--json`, `--detach`, `--force`, and one `--tag <name>` / `--tag=<name>`
    // whose name is a plain word. A tag is never forced: amont refuses it.
    let rest = &words[2..];
    let mut tags = 0;
    let mut forced = false;
    let mut i = 0;
    while i < rest.len() {
        match rest[i].text.as_str() {
            "--json" | "--detach" => {}
            "--force" | "-f" => forced = true,
            "--tag" => {
                let Some(name) = rest.get(i + 1) else {
                    return Err(SHAPE);
                };
                if !plain_name(&name.text) {
                    return Err(SHAPE);
                }
                tags += 1;
                i += 1;
            }
            other => match other.strip_prefix("--tag=") {
                Some(name) if plain_name(name) => tags += 1,
                _ => return Err(SHAPE),
            },
        }
        i += 1;
    }
    if tags > 1 || (tags == 1 && forced) {
        return Err(SHAPE);
    }
    Ok(())
}

/// The force mode a land runs in, and so the mode its dry run is asked in:
/// a forced land can push what a plain one is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LandMode {
    Plain,
    /// `--force` or `-f`.
    Forced,
}

/// The mode of this land clause: the one predicate for `--force` and `-f`.
pub fn mode_of(cmd: &Simple) -> LandMode {
    if cmd.has_flag("--force") || cmd.has_flag("-f") {
        LandMode::Forced
    } else {
        LandMode::Plain
    }
}

/// A tag name the land can be judged by: not empty, not a flag, and nothing
/// the shell would still expand (`$TAG`, a backtick): a guard never judges a
/// name it cannot resolve.
fn plain_name(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('-') && !name.contains(['$', '`'])
}

/// What `amont land --dry-run --json` answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// The land would push `pushed` to `dst` on `remote`.
    Would(Landing),
    /// The gate refuses this land itself (main, a dirty tree, no branch…) and
    /// names no push: it publishes nothing, so no guard needs to hold it.
    Refused(String),
    /// The gate could not say, and why.
    Unknown(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Landing {
    pub branch: String,
    pub remote: String,
    pub pushed: String,
    pub dst: String,
    pub receipt_dir: PathBuf,
    /// The gate's refusal of this land, when its dry run refused it yet named
    /// a push: the refusal depends on remote state the real land re-reads, so
    /// the land may still publish `pushed`.
    pub refused: Option<Refusal>,
}

/// What the gate refused a land for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusalKind {
    /// `behind-base`.
    BehindBase,
    /// `foreign-tip`.
    ForeignTip,
    /// Any other reason: its wording, less any trailing `.`.
    Other(String),
}

impl RefusalKind {
    fn parse(reason: &str) -> Self {
        match reason.trim_end_matches('.') {
            "behind-base" => Self::BehindBase,
            "foreign-tip" => Self::ForeignTip,
            other => Self::Other(other.to_string()),
        }
    }

    /// The reason as a denial words it.
    pub(crate) fn wording(&self) -> &str {
        match self {
            Self::BehindBase => "behind-base",
            Self::ForeignTip => "foreign-tip",
            Self::Other(wording) => wording,
        }
    }

    /// The closed set of values the journal holds: free text never gets there.
    pub(crate) fn tag(&self) -> &'static str {
        match self {
            Self::BehindBase => "behind-base",
            Self::ForeignTip => "foreign-tip",
            Self::Other(_) => "other",
        }
    }
}

/// Why the gate's dry run refused a land that still names a push.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// Parsed from the JSON `reason`, else the gate's stderr line.
    pub kind: RefusalKind,
    /// The base the branch is behind (`origin/main`), when the gate names it.
    pub base: Option<String>,
}

/// The dry-run for a land that runs in `dir`, of `tag` when it names one.
/// Asked once per directory, tag and mode per hook process: the
/// implementation review, the preview and the pre-push record all resolve the
/// same land. `program` is the gate the clause names (`amont` or
/// `greengate`): the dry-run asks that binary, the one that will push, never
/// the other name. A tag land is never forced, so its mode is read as plain
/// and a tag has one memo entry.
pub fn dry_run(program: &str, dir: &Path, tag: Option<&str>, mode: LandMode) -> Answer {
    type Key = (String, PathBuf, Option<String>, LandMode);
    static MEMO: OnceLock<Mutex<HashMap<Key, Answer>>> = OnceLock::new();
    let memo = MEMO.get_or_init(Default::default);
    let mode = if tag.is_some() { LandMode::Plain } else { mode };
    let key = (
        program.to_string(),
        dir.to_path_buf(),
        tag.map(str::to_string),
        mode,
    );
    if let Some(a) = memo.lock().unwrap_or_else(|p| p.into_inner()).get(&key) {
        return a.clone();
    }
    let answer = ask(program, dir, tag, mode);
    memo.lock()
        .unwrap_or_else(|p| p.into_inner())
        .insert(key, answer.clone());
    answer
}

fn ask(program: &str, dir: &Path, tag: Option<&str>, mode: LandMode) -> Answer {
    if !dir.is_dir() {
        return Answer::Unknown("the land's directory does not exist");
    }
    let mut args = vec!["land", "--dry-run", "--json"];
    if let Some(name) = tag {
        args.push("--tag");
        args.push(name);
    }
    if mode == LandMode::Forced {
        args.push("--force");
    }
    let Ok(mut child) = Command::new(program)
        .args(&args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    else {
        return Answer::Unknown(
            "the gate (amont or greengate) is not installed, so what a land would push cannot be read",
        );
    };
    // Both pipes drained while the child runs, as `guidance::ask` does: a
    // child blocked on a full pipe would otherwise be killed at the budget.
    let drain = |pipe: Option<Box<dyn std::io::Read + Send>>| {
        std::thread::spawn(move || {
            let mut buf = String::new();
            if let Some(mut p) = pipe {
                let _ = p.read_to_string(&mut buf);
            }
            buf
        })
    };
    let out = drain(
        child
            .stdout
            .take()
            .map(|p| Box::new(p) as Box<dyn std::io::Read + Send>),
    );
    let err = drain(
        child
            .stderr
            .take()
            .map(|p| Box::new(p) as Box<dyn std::io::Read + Send>),
    );
    let deadline = std::time::Instant::now() + BUDGET;
    let code = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.code(),
            Ok(None) if std::time::Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(25));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Answer::Unknown("the gate's `land --dry-run` did not answer within 3 s");
            }
            Err(_) => {
                return Answer::Unknown("the gate's `land --dry-run` could not be waited for")
            }
        }
    };
    let stdout = out.join().unwrap_or_default();
    let stderr = err.join().unwrap_or_default();
    read_answer(code, &stdout, &stderr)
}

/// Pure: the dry-run's exit code and output, as an [`Answer`].
pub fn read_answer(code: Option<i32>, stdout: &str, stderr: &str) -> Answer {
    if code == Some(2) {
        return Answer::Unknown(
            "this gate has no `land --dry-run` (amont 1.54.0 or later), so what a land would push cannot be read",
        );
    }
    let Ok(v) = serde_json::from_str::<serde_json::Value>(stdout.trim()) else {
        return Answer::Unknown("the gate's `land --dry-run --json` printed no JSON");
    };
    let field = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    match (code, field("status").as_str()) {
        (Some(0), "would-land") => {
            let landing = Landing {
                branch: field("branch"),
                remote: field("remote"),
                pushed: field("pushed"),
                dst: field("dst"),
                receipt_dir: PathBuf::from(field("receipt_dir")),
                refused: None,
            };
            // A branch land names `refs/heads/…`; a tag land (amont 2.0,
            // `--tag`) names `refs/tags/…` and no branch.
            let target =
                landing.dst.starts_with("refs/heads/") || landing.dst.starts_with("refs/tags/");
            if landing.pushed.is_empty() || !target {
                return Answer::Unknown("the gate's `land --dry-run` named no commit or branch");
            }
            Answer::Would(landing)
        }
        (Some(1), "refused") => {
            let reason = match field("reason") {
                from_json if !from_json.is_empty() => from_json,
                _ => stderr
                    .lines()
                    .find_map(|l| {
                        l.strip_prefix("greengate: land: ")
                            .or_else(|| l.strip_prefix("amont: land: "))
                    })
                    .unwrap_or("the gate refuses this land")
                    .to_string(),
            };
            // A refusal that names a push may not hold at the real land
            // (its base fetch can fail, `--force` lifts a foreign tip), so it
            // is judged; one that names none publishes nothing. The branch is
            // required too: the land-retry record is keyed on it.
            let (branch, remote, pushed, dst) = (
                field("branch"),
                field("remote"),
                field("pushed"),
                field("dst"),
            );
            if branch.is_empty()
                || remote.is_empty()
                || pushed.is_empty()
                || !dst.starts_with("refs/heads/")
            {
                return Answer::Refused(reason);
            }
            let base = Some(field("base")).filter(|b| !b.is_empty());
            Answer::Would(Landing {
                branch,
                remote,
                pushed,
                dst,
                receipt_dir: PathBuf::from(field("receipt_dir")),
                refused: Some(Refusal {
                    kind: RefusalKind::parse(&reason),
                    base,
                }),
            })
        }
        _ => {
            Answer::Unknown("the gate's `land --dry-run` gave an answer this version does not know")
        }
    }
}

/// One landing receipt, as amont writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub started: i128,
    pub branch: String,
    pub pushed: String,
    pub status: String,
    /// Written by a detached land (greengate 4.9.0); absent on older receipts.
    pub judged: Option<String>,
}

/// The receipts in `dir` for `branch` that started at or after `since`
/// (unix nanoseconds). Unreadable files are skipped.
pub fn receipts_since(dir: &Path, branch: &str, since: i128) -> Vec<Receipt> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for e in entries.flatten() {
        let path = e.path();
        if path.extension().is_none_or(|x| x != "json") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Some(r) = read_receipt(&text) else {
            continue;
        };
        if r.branch == branch && r.started >= since {
            found.push(r);
        }
    }
    found
}

/// Pure: one receipt's JSON.
pub fn read_receipt(text: &str) -> Option<Receipt> {
    let v: serde_json::Value = serde_json::from_str(text.trim()).ok()?;
    let s = |k: &str| v.get(k).and_then(|x| x.as_str()).map(str::to_string);
    Some(Receipt {
        started: v.get("started").and_then(|x| x.as_i64())? as i128,
        branch: s("branch")?,
        pushed: s("pushed")?,
        status: s("status")?,
        judged: s("judged"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::lex;

    fn read(cmd: &str, background: bool) -> Result<(), &'static str> {
        let parsed = lex(cmd);
        let land = parsed
            .judgeable()
            .find(|c| is_land(c))
            .expect("a land clause");
        shape(&parsed, land, background)
    }

    #[test]
    fn the_dry_run_asks_the_binary_the_clause_names() {
        // A program that exists nowhere: were the dry-run to spawn whichever
        // gate is on PATH instead, this would answer from that binary.
        let program = "greenbelay-test-no-such-gate";
        let dir = std::env::temp_dir();
        assert_eq!(
            dry_run(program, &dir, None, LandMode::Plain),
            Answer::Unknown(
                "the gate (amont or greengate) is not installed, so what a land would push cannot be read"
            )
        );
    }

    #[test]
    fn the_supported_shapes_are_read() {
        assert_eq!(read("amont land", false), Ok(()));
        assert_eq!(read("amont land --json", false), Ok(()));
        assert_eq!(read("amont land --force --json", false), Ok(()));
        assert_eq!(read("cd /x/wt && amont land --json", false), Ok(()));
    }

    #[test]
    fn anything_around_the_land_is_not() {
        for cmd in [
            "git commit -m x && amont land",
            "git fetch --set-upstream origin x && amont land",
            "amont land; true",
            "amont land && false",
            "amont land || echo failed",
            "amont land | cat",
            "amont land > out",
            "amont land 2>&1",
            "GIT_DIR=/other/.git GIT_WORK_TREE=/other amont land",
            "env A=b amont land",
            "sudo amont land",
            "timeout 60 amont land",
            "nice amont land",
            "cd $(pwd) && amont land",
            "cd - && amont land",
            "cd a && cd b && amont land",
            "cd x; amont land",
            "amont land origin",
            "echo $(amont land)",
        ] {
            assert!(read(cmd, false).is_err(), "{cmd} must not be read");
        }
    }

    #[test]
    fn a_tag_land_is_read_and_names_its_tag() {
        for cmd in [
            "amont land --tag v1.2.3",
            "amont land --tag v1.2.3 --json",
            "amont land --json --tag=v1.2.3",
            "cd /x/wt && amont land --tag v1.2.3 --json",
        ] {
            assert_eq!(read(cmd, false), Ok(()), "{cmd}");
            let parsed = lex(cmd);
            let land = parsed.judgeable().find(|c| is_land(c)).unwrap();
            assert_eq!(tag_of(land).as_deref(), Some("v1.2.3"), "{cmd}");
        }
        for cmd in [
            "amont land --tag",
            "amont land --tag=",
            "amont land --tag --json",
            "amont land --tag v1 --tag v2",
            "amont land --tag v1 --force",
            "amont land --tag $TAG",
        ] {
            assert!(read(cmd, false).is_err(), "{cmd} must not be read");
        }
    }

    #[test]
    fn a_tag_answer_names_the_tag_ref() {
        let out = r#"{"branch":"","remote":"origin","push_url":"u","pushed":"abc123","dst":"refs/tags/v1.2.3","ref":"refs/tags/v1.2.3","retried":false,"status":"would-land","receipt_dir":"/r/.git/amont/land","lease":false}"#;
        match read_answer(Some(0), out, "") {
            Answer::Would(l) => assert_eq!(l.dst, "refs/tags/v1.2.3"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_land_in_the_background_is_not_read() {
        assert!(read("amont land", true).is_err());
        assert!(read("greengate land --detach --json", true).is_err());
    }

    #[test]
    fn a_detached_land_is_read_like_a_foreground_one() {
        for cmd in [
            "greengate land --detach",
            "greengate land --detach --json",
            "greengate land --json --detach --force",
            "greengate land --detach --tag v1.2.3 --json",
            "cd /x/wt && greengate land --detach --json",
        ] {
            assert_eq!(read(cmd, false), Ok(()), "{cmd}");
        }
        assert!(read("greengate land --detach --tag v1 --force", false).is_err());
        assert!(read("greengate land --detach; true", false).is_err());
    }

    #[test]
    fn a_lone_wait_publishes_nothing_and_a_mixed_one_is_refused() {
        let lone = |cmd: &str| {
            let parsed = lex(cmd);
            let land = parsed.judgeable().find(|c| is_land(c)).unwrap();
            is_wait_only(land)
        };
        assert!(lone("greengate land --wait /r/.git/greengate/land/1.json"));
        assert!(lone("amont land --wait /r/receipt.json"));
        assert!(lone("greengate land --wait=/r/receipt.json"));
        // The form greengate prints after a launch: the path single-quoted.
        let printed = "greengate land --wait '/r/.git/greengate/land/1-2.json'";
        assert!(lone(printed));
        assert!(lone("greengate land --wait \"/r/receipt.json\""));
        assert!(lone("greengate land --wait='/r/receipt.json'"));
        let spaced = lex("greengate land --wait '/r/a b.json'");
        let land = spaced.judgeable().find(|c| is_land(c)).unwrap();
        assert_eq!(wait_path(land), Some("/r/a b.json"));
        for cmd in [
            "greengate land \"--wait=/r/x\"",
            "greengate land --wait \"/r/\\a.json\"",
            "greengate land --wait /r/\\a.json",
            "greengate land --wait \"$RECEIPT\"",
            "greengate land --wait \"/r/$(id)/x\"",
            "greengate land '--wait' /r/x",
            "greengate land --wait '/r/x' --json",
            "greengate land --wait /r/x --force",
            "greengate land --wait /r/x --json",
            "greengate land --detach --wait /r/x",
            "greengate land --wait",
            "greengate land --wait --json",
            "greengate land --wait $RECEIPT",
            "greengate land --wait /a /b",
            "greengate land --wait= --json",
            "greengate land --wait=$RECEIPT",
        ] {
            assert!(!lone(cmd), "{cmd}");
            assert!(read(cmd, false).is_err(), "{cmd} must be refused by shape");
        }
    }

    #[test]
    fn a_detached_receipt_keeps_its_judged_sha_and_tolerates_unknown_fields() {
        let text = r#"{"started":5,"branch":"feat","pushed":"abc","status":"running","remote_after":"def","exit":0,"judged":"abc","worker_pid":4242,"future":[1]}"#;
        let receipt = read_receipt(text).unwrap();
        assert_eq!(receipt.status, "running");
        assert_eq!(receipt.judged.as_deref(), Some("abc"));
        let old =
            read_receipt(r#"{"started":5,"branch":"b","pushed":"p","status":"landed"}"#).unwrap();
        assert_eq!(old.judged, None);
        assert!(read_receipt(r#"{"started":5,"branch":"b","status":"landed"}"#).is_none());
    }

    #[test]
    fn a_would_land_answer_names_the_target() {
        let out = r#"{"branch":"feat","remote":"origin","push_url":"u","pushed":"abc123","dst":"refs/heads/feat","retried":false,"status":"would-land","receipt_dir":"/r/.git/amont/land","lease":false}"#;
        match read_answer(Some(0), out, "") {
            Answer::Would(l) => {
                assert_eq!(l.pushed, "abc123");
                assert_eq!(l.dst, "refs/heads/feat");
                assert_eq!(l.receipt_dir, PathBuf::from("/r/.git/amont/land"));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_refusal_carries_amonts_reason() {
        let out = r#"{"branch":"main","remote":"origin","push_url":"","pushed":"","dst":"refs/heads/main","retried":false,"status":"refused","receipt_dir":"/r","lease":false}"#;
        let err = "amont: land: main and master change by pull request, never by a push\n";
        assert_eq!(
            read_answer(Some(1), out, err),
            Answer::Refused("main and master change by pull request, never by a push".into())
        );
    }

    // greengate's dry-run shapes, field for field from its plan
    // `docs/plans/2026-12-18-land-refuses-branch-behind-base.md` (Behaviour:
    // "Behind", "Up to date", "The re-land"); greengate's own fixture lands
    // with its Phase 2, after this guard ships.
    const BEHIND: &str = r#"{"branch":"feat","remote":"origin","push_url":"u","pushed":"abc123","dst":"refs/heads/feat","ref":"refs/heads/feat","retried":false,"status":"refused","reason":"behind-base","base":"origin/main","behind":3,"conflicts":["docs/programmes/follow-ups/map.md"],"carry":"unknown","next":["git rebase origin/main","greengate land --force"],"receipt_dir":"/r/.git/greengate/land","lease":false}"#;
    const SKIPPED: &str = r#"{"branch":"feat","remote":"origin","push_url":"u","pushed":"abc123","dst":"refs/heads/feat","ref":"refs/heads/feat","retried":false,"status":"would-land","behind":null,"carry":"unknown","base_check":"skipped","base_check_reason":"no base","receipt_dir":"/r/.git/greengate/land","lease":false}"#;
    const REBASED: &str = r#"{"branch":"feat","remote":"origin","push_url":"u","pushed":"abc123","dst":"refs/heads/feat","ref":"refs/heads/feat","retried":false,"status":"would-land","base":"origin/main","behind":0,"conflicts":[],"carry":"yes","receipt_dir":"/r/.git/greengate/land","lease":true,"lease_reason":"rebased"}"#;

    fn refusal(answer: Answer) -> Refusal {
        match answer {
            Answer::Would(Landing {
                refused: Some(r), ..
            }) => r,
            other => panic!("a judged refusal, got {other:?}"),
        }
    }

    #[test]
    fn a_refusal_that_names_a_push_is_judged_with_its_reason() {
        match read_answer(Some(1), BEHIND, "") {
            Answer::Would(l) => {
                assert_eq!(
                    l.refused,
                    Some(Refusal {
                        kind: RefusalKind::BehindBase,
                        base: Some("origin/main".into())
                    })
                );
                assert_eq!(l.pushed, "abc123");
                assert_eq!(l.branch, "feat");
            }
            other => panic!("{other:?}"),
        }
        assert!(matches!(
            read_answer(Some(3), BEHIND, ""),
            Answer::Unknown(_)
        ));
    }

    #[test]
    fn a_refusal_without_a_push_remote_or_branch_stays_refused() {
        let no_pushed = BEHIND.replace(r#""pushed":"abc123""#, r#""pushed":"""#);
        let no_remote = BEHIND.replace(r#""remote":"origin""#, r#""remote":"""#);
        let no_branch = BEHIND.replace(r#""branch":"feat""#, r#""branch":"""#);
        let a_tag = BEHIND.replace(r#""dst":"refs/heads/feat""#, r#""dst":"refs/tags/v1""#);
        for out in [no_pushed, no_remote, no_branch, a_tag] {
            assert!(
                matches!(read_answer(Some(1), &out, ""), Answer::Refused(_)),
                "{out}"
            );
        }
        let protected = r#"{"branch":"main","remote":"origin","pushed":"","dst":"refs/heads/main","status":"refused"}"#;
        assert!(matches!(
            read_answer(Some(1), protected, ""),
            Answer::Refused(_)
        ));
    }

    #[test]
    fn the_reason_comes_from_json_then_either_stderr_prefix() {
        let bare = BEHIND.replace(r#""reason":"behind-base","#, "");
        let kind = |err: &str| refusal(read_answer(Some(1), &bare, err)).kind;
        let other = |wording: &str| RefusalKind::Other(wording.into());
        assert_eq!(kind("greengate: land: why one\n"), other("why one"));
        assert_eq!(kind("amont: land: why two..\n"), other("why two"));
        assert_eq!(kind(""), other("the gate refuses this land"));
        assert_eq!(kind("amont: land: foreign-tip.\n"), RefusalKind::ForeignTip);
        let from_json = refusal(read_answer(Some(1), BEHIND, "greengate: land: other\n"));
        assert_eq!(from_json.kind, RefusalKind::BehindBase);
    }

    #[test]
    fn greengates_skipped_and_rebased_shapes_and_unknown_fields_parse() {
        let future = BEHIND.replace(r#""behind":3"#, r#""behind":null,"future":{"a":1}"#);
        assert_eq!(
            refusal(read_answer(Some(1), &future, "")).kind,
            RefusalKind::BehindBase
        );
        for out in [SKIPPED, REBASED] {
            match read_answer(Some(0), out, "") {
                Answer::Would(l) => assert_eq!((l.pushed.as_str(), l.refused), ("abc123", None)),
                other => panic!("{out}: {other:?}"),
            }
        }
    }

    #[test]
    fn short_and_long_force_are_both_read() {
        let mode = |cmd: &str| {
            let parsed = lex(cmd);
            let land = parsed.judgeable().find(|c| is_land(c)).unwrap();
            mode_of(land)
        };
        for cmd in [
            "amont land -f",
            "amont land --force",
            "amont land -f --json",
        ] {
            assert_eq!(read(cmd, false), Ok(()), "{cmd}");
            assert_eq!(mode(cmd), LandMode::Forced, "{cmd}");
        }
        assert!(read("amont land --tag v1 -f", false).is_err());
        assert_eq!(mode("amont land"), LandMode::Plain);
    }

    #[cfg(unix)]
    #[test]
    fn each_mode_is_asked_and_memoised_apart() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("greenbelay-land-stub-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir); // a leftover of an earlier run, or none
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("calls");
        let stub = dir.join("stub-gate");
        std::fs::write(
            &stub,
            format!(
                "#!/bin/sh\n[ \"$FAKE_PRIME\" = 1 ] && exit 0\necho \"$*\" >> '{}'\nexit 2\n",
                log.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
        // A stub written and run at once can be refused with ETXTBSY (26)
        // while another test thread's fork still holds it open for writing
        // (tests.holds-under-load): run it once, retried, before the dry runs,
        // as tests/common's `write_fake` does. The priming run logs nothing.
        let give_up = std::time::Instant::now() + Duration::from_secs(10);
        loop {
            match Command::new(&stub).env("FAKE_PRIME", "1").output() {
                Err(e) if e.raw_os_error() == Some(26) && std::time::Instant::now() < give_up => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                other => {
                    other.expect("the stub runs");
                    break;
                }
            }
        }
        let program = stub.to_str().unwrap();
        use LandMode::{Forced, Plain};
        for mode in [Plain, Forced, Plain, Forced] {
            dry_run(program, &dir, None, mode);
        }
        dry_run(program, &dir, Some("v1"), Forced);
        dry_run(program, &dir, Some("v1"), Plain);
        let calls = std::fs::read_to_string(&log).unwrap();
        let lines: Vec<&str> = calls.lines().collect();
        assert_eq!(
            lines,
            [
                "land --dry-run --json",
                "land --dry-run --json --force",
                "land --dry-run --json --tag v1"
            ]
        );
        let _ = std::fs::remove_dir_all(&dir); // scratch; a failure above leaves it for the next run
    }

    #[test]
    fn an_old_amont_or_garbage_is_unknown() {
        assert!(matches!(
            read_answer(Some(2), "", "usage"),
            Answer::Unknown(_)
        ));
        assert!(matches!(
            read_answer(Some(0), "not json", ""),
            Answer::Unknown(_)
        ));
        assert!(matches!(
            read_answer(
                Some(0),
                r#"{"status":"would-land","pushed":"","dst":""}"#,
                ""
            ),
            Answer::Unknown(_)
        ));
    }

    #[test]
    fn a_receipt_is_read_and_filtered_by_branch_and_time() {
        let dir = std::env::temp_dir().join(format!("greenbelay-receipts-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let write = |name: &str, started: i64, branch: &str| {
            std::fs::write(
                dir.join(name),
                format!(r#"{{"started":{started},"ended":{started},"branch":"{branch}","remote":"origin","push_url":"u","dst":"refs/heads/{branch}","pushed":"sha-{started}","retried":false,"status":"landed"}}"#),
            )
            .unwrap();
        };
        write("1-1.json", 100, "feat");
        write("2-1.json", 300, "feat");
        write("3-1.json", 400, "other");
        std::fs::write(dir.join("junk.json"), "not json").unwrap();
        let found = receipts_since(&dir, "feat", 200);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].pushed, "sha-300");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn greengate_is_read_as_amont() {
        assert_eq!(read("greengate land", false), Ok(()));
        assert_eq!(read("cd /x/wt && greengate land --json", false), Ok(()));
        assert!(read("greengate land; true", false).is_err());
        assert!(read("sudo greengate land", false).is_err());
    }
}
