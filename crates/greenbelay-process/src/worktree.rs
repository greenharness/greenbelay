//! `greenbelay worktree start <repo> <slug> --branch B [--ticket K]
//! [--base origin/main] [--no-bootstrap] [--dry-run] [--json]` and
//! `greenbelay worktree finish <path> [--abandon] [--dry-run] [--json]`: the mechanical
//! steps of a per-task worktree (decisions mechanical-verbs t02, t03).
//!
//! `start` fetches, reads the board, stops on overlapping work, adds the
//! worktree with `--no-track` from the base, bootstraps and checks the tree.
//! `finish` removes a worktree only when its work is merged (or, with
//! `--abandon`, on a remote), never with `--force`. Judgements stay with the
//! caller: a stop prints the facts and exits 1.
//!
//! stdout: the bare path on exit 0 (empty on 1 to 3), or one JSON document
//! under `--json` on every exit. Messages go to stderr. Exit 0 done, 1 stopped
//! on a judgement, 2 refused, 3 fetch or board unavailable, 130 interrupted
//! (`start` removed what it made; a signal after its last check is not seen).

use crate::bounded_run::{run_spec, RunError, RunSpec};
use greenbelay_guard::names::BIN;
use serde_json::{json, Value};
use std::ffi::OsString;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

const USAGE: &str = "usage:
  worktree start <repo> <slug> --branch <name> [--ticket <key>]
                 [--base <ref>] [--no-bootstrap] [--dry-run] [--json]
  worktree finish <path> [--abandon] [--dry-run] [--json]

start: fetch, read the board, stop (exit 1) on work already in flight on the
  branch or ticket, add the worktree with --no-track from the base (default
  origin/main), bootstrap (the greenlift.toml setup argv, relais.toml when
  there is no greenlift.toml, else a lockfile table), check the tree and the
  pack. It names the worktree as `path`.
finish: remove the worktree only when its branch is merged and its tree is
  clean and unowned; --abandon instead needs a clean tree whose commits are
  all on a remote. Never --force. Run it from outside the worktree.

--dry-run: run every check the verb makes before it changes anything, then
  stop: exit 0 and status `dry-run` (`would start` / `would remove`) when the
  real call would go ahead, else the stop the real call makes. Nothing is
  created or removed and stdout carries one `would …` line, never a bare
  path; only the fetch runs, and it moves remote-tracking refs alone. The
  verdict is not a reservation: git may still refuse when the real command
  runs, start's bootstrap, tree and pack checks are not run, and
  `would_delete_branch` assumes the branch tip does not move first.

stdout: the path on exit 0, or one JSON document with --json. Exit 0 done,
1 stopped on a judgement, 2 refused, 3 fetch or board unavailable, 130
interrupted (SIGINT, SIGTERM or SIGHUP; start removed what it made).
";

/// A finished git or board call.
struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

/// How long a fetch may take before it counts as unavailable.
const FETCH_SECONDS: u64 = 60;
/// How long the board may take to answer.
const BOARD_SECONDS: u64 = 120;
/// How long one bootstrap argv may run.
const SETUP_SECONDS: u64 = 600;

/// Runs a command with stdin closed and both streams captured, in this
/// process's group, with no deadline.
fn run_in(dir: &Path, program: &str, args: &[&str]) -> Option<Out> {
    let mut child = Command::new(program)
        .current_dir(dir)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    // Both pipes drain on threads, so a chatty child cannot fill one and stall.
    let out = drain(child.stdout.take());
    let err = drain(child.stderr.take());
    let code = child.wait().ok()?.code().unwrap_or(-1);
    Some(Out {
        code,
        stdout: collected(out),
        stderr: collected(err),
    })
}

/// Runs a command in its own process group with stdin closed and both streams
/// captured, killing the whole group after `limit` (exit code 124, as
/// `timeout` does). The group kill closes the pipes a grandchild holds, and
/// the signal handler of `bounded_run` kills the live group on an interrupt.
fn run_grouped(dir: &Path, program: &str, args: &[&str], limit: Duration) -> Option<Out> {
    let mut envs = vec![("GIT_TERMINAL_PROMPT", "0")];
    if std::env::var_os("GIT_SSH_COMMAND").is_none() {
        envs.push((
            "GIT_SSH_COMMAND",
            "ssh -o BatchMode=yes -o ConnectTimeout=20",
        ));
    }
    let spec = RunSpec {
        program: program.as_ref(),
        name: program,
        dir,
        args,
        envs: &envs,
        stdin: None,
        own_group: true,
        stdout_cap: usize::MAX,
        stderr_cap: usize::MAX,
    };
    match run_spec(&spec, Instant::now() + limit, limit) {
        Ok(answer) => Some(Out {
            code: answer.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&answer.stdout)
                .trim_end()
                .to_string(),
            stderr: answer.stderr,
        }),
        Err(RunError::Timeout { .. }) => Some(Out {
            code: 124,
            stdout: String::new(),
            stderr: String::new(),
        }),
        Err(RunError::Spawn { .. } | RunError::Io { .. }) => None,
    }
}

fn drain<R: std::io::Read + Send + 'static>(pipe: Option<R>) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut pipe) = pipe {
            let _ = pipe.read_to_end(&mut bytes); // a broken pipe ends the read
        }
        bytes
    })
}

fn collected(handle: std::thread::JoinHandle<Vec<u8>>) -> String {
    String::from_utf8_lossy(&handle.join().unwrap_or_default())
        .trim_end()
        .to_string()
}

/// Why a git call the verbs depend on gave no answer.
#[derive(Debug, PartialEq, Eq)]
enum GitError {
    /// git ran and exited non-zero.
    Failed { args: String, stderr: String },
    /// git could not be started.
    Unrunnable { args: String },
    /// `git fetch` ran past its bound (seconds).
    FetchTimeout(u64),
    /// git exited non-zero; its stderr, or a fixed reason.
    Stderr(String),
    /// git could not be started (no command line to name).
    NotRun,
}

impl std::fmt::Display for GitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GitError::Failed { args, stderr } => write!(f, "git {args}: {stderr}"),
            GitError::Unrunnable { args } => write!(f, "git {args}: could not run"),
            GitError::FetchTimeout(seconds) => write!(f, "timed out after {seconds}s"),
            GitError::Stderr(stderr) => f.write_str(stderr),
            GitError::NotRun => f.write_str("git could not run"),
        }
    }
}

impl std::error::Error for GitError {}

/// A git call that must succeed: its stdout, or why it did not.
fn git_ok(dir: &Path, args: &[&str]) -> Result<String, GitError> {
    match git(dir, args) {
        Some(o) if o.code == 0 => Ok(o.stdout),
        Some(o) => Err(GitError::Failed {
            args: args.join(" "),
            stderr: o.stderr,
        }),
        None => Err(GitError::Unrunnable {
            args: args.join(" "),
        }),
    }
}

/// The fetch's bound in seconds: [`FETCH_SECONDS`], or
/// `GREENBELAY_WORKTREE_FETCH_SECONDS` above 0 for tests, which drive a
/// fetch that never ends without waiting a minute. The binary reads it, not
/// a test build, because the integration tests spawn the built binary. A
/// malformed or zero value falls back on purpose: it is not a setting.
fn fetch_seconds() -> u64 {
    parse_fetch_seconds(
        std::env::var(greenbelay_guard::env_var!("WORKTREE_FETCH_SECONDS"))
            .ok()
            .as_deref(),
    )
}

fn parse_fetch_seconds(raw_seconds: Option<&str>) -> u64 {
    raw_seconds
        .and_then(|seconds| seconds.parse::<u64>().ok())
        .filter(|&seconds| seconds > 0)
        .unwrap_or(FETCH_SECONDS)
}

/// `git fetch --prune origin`, bounded; the reason when it fails.
fn fetch(dir: &Path) -> Result<(), GitError> {
    let seconds = fetch_seconds();
    let limit = Duration::from_secs(seconds);
    match run_grouped(dir, "git", &["fetch", "--prune", "origin", "-q"], limit) {
        Some(o) if o.code == 0 => Ok(()),
        Some(o) if o.code == 124 => Err(GitError::FetchTimeout(seconds)),
        Some(o) => Err(GitError::Stderr(o.stderr)),
        None => Err(GitError::NotRun),
    }
}

fn git(dir: &Path, args: &[&str]) -> Option<Out> {
    run_in(dir, "git", args)
}

/// A signal during fetch or the board kills the live group and ends the verb
/// by that signal; `start`'s own handler replaces this one before its worktree
/// is added.
fn install_fetch_interrupt() {
    crate::bounded_run::install_interrupt_handler(
        concat!(
            greenbelay_guard::bin!(),
            " worktree: interrupted; stopped the running git or board\n"
        ),
        "",
    );
}

fn say(message: &str) {
    let _ = writeln!(std::io::stderr(), "{BIN}: worktree: {message}");
}

/// An interrupt during `start`: the handler only raises a flag, and the
/// verb's own loops read it, so the cleanup runs outside the handler.
#[cfg(unix)]
mod interrupt {
    use std::ffi::c_int;
    use std::sync::atomic::{AtomicU32, Ordering};

    static SEEN: AtomicU32 = AtomicU32::new(0);

    extern "C" {
        fn signal(signum: c_int, handler: usize) -> usize;
    }

    const SIG_IGN: usize = 1;
    const SIGHUP: c_int = 1;
    const SIGINT: c_int = 2;
    const SIGTERM: c_int = 15;

    extern "C" fn on_signal(_: c_int) {
        SEEN.fetch_add(1, Ordering::Relaxed); // an atomic add is async-signal-safe
    }

    /// SIGHUP, SIGINT and SIGTERM raise the flag from now on; a signal
    /// inherited as ignored (`nohup`, a background job) stays ignored.
    pub fn install() {
        let handler = on_signal as extern "C" fn(c_int) as *const () as usize;
        for signum in [SIGHUP, SIGINT, SIGTERM] {
            // SAFETY: `signal` takes two integers; the handler is an
            // `extern "C" fn(c_int)` that makes one atomic store.
            // Ignoring first leaves no moment where an ignored signal is caught.
            unsafe {
                if signal(signum, SIG_IGN) != SIG_IGN {
                    signal(signum, handler);
                }
            }
        }
    }

    /// How many signals have arrived.
    pub fn count() -> u32 {
        SEEN.load(Ordering::Relaxed)
    }

    pub fn seen() -> bool {
        count() > 0
    }
}

#[cfg(not(unix))]
mod interrupt {
    pub fn install() {}
    pub fn count() -> u32 {
        0
    }
    pub fn seen() -> bool {
        false
    }
}

/// What a verb returns: the exit code, the JSON document and the bare path.
struct Outcome {
    code: u8,
    json: Value,
    path: Option<String>,
}

impl Outcome {
    fn stop(code: u8, reason: &str, mut json: Value) -> Outcome {
        if let Value::Object(map) = &mut json {
            map.insert(
                "status".into(),
                json!(if code == 0 { "done" } else { "stopped" }),
            );
            map.insert("reason".into(), json!(reason));
        }
        Outcome {
            code,
            json,
            path: None,
        }
    }

    /// A dry run that found nothing to stop it: exit 0, nothing written.
    /// `line` is what path mode prints (`would …`, never a bare path: no
    /// directory exists to `cd` into).
    fn dry(reason: &str, line: String, mut json: Value) -> Outcome {
        if let Value::Object(map) = &mut json {
            map.insert("status".into(), json!("dry-run"));
            map.insert("reason".into(), json!(reason));
        }
        Outcome {
            code: 0,
            json,
            path: Some(line),
        }
    }
}

/// The subcommand: `start` or `finish`.
#[derive(Clone, Copy, PartialEq)]
enum Verb {
    Start,
    Finish,
}

impl Verb {
    fn from_word(word: &str) -> Option<Verb> {
        match word {
            "start" => Some(Verb::Start),
            "finish" => Some(Verb::Finish),
            _ => None,
        }
    }
}

struct Options {
    verb: Verb,
    positional: Vec<String>,
    branch: Option<String>,
    ticket: Option<String>,
    base: String,
    bootstrap: bool,
    abandon: bool,
    dry_run: bool,
    json: bool,
}

enum Parsed {
    Help,
    Usage(String),
    Run(Options),
}

fn parse(args: &[String]) -> Parsed {
    let mut options = Options {
        verb: Verb::Start,
        positional: Vec::new(),
        branch: None,
        ticket: None,
        base: "origin/main".into(),
        bootstrap: true,
        abandon: false,
        dry_run: false,
        json: false,
    };
    // `--flag=value` is accepted for the value-taking flags only; anything
    // after a bare `--` is a word, never a flag.
    let mut split: Vec<String> = Vec::new();
    let mut literal = false;
    for arg in args {
        match arg.split_once('=') {
            Some((flag, value))
                if !literal && matches!(flag, "--branch" | "--ticket" | "--base") =>
            {
                split.push(flag.to_string());
                split.push(value.to_string());
            }
            _ => {
                literal |= arg == "--";
                split.push(arg.clone());
            }
        }
    }
    let mut verb_word = String::new();
    let mut iter = split.iter();
    let mut after_dashes = false;
    while let Some(arg) = iter.next() {
        let mut value = |flag: &str| iter.next().cloned().ok_or(format!("{flag} needs a value"));
        let result = match arg.as_str() {
            word if after_dashes => {
                if verb_word.is_empty() {
                    verb_word = word.to_string();
                } else {
                    options.positional.push(word.to_string());
                }
                Ok(())
            }
            "-h" | "--help" => return Parsed::Help,
            "--branch" => value("--branch").map(|v| options.branch = Some(v)),
            "--ticket" => value("--ticket").map(|v| options.ticket = Some(v)),
            "--base" => value("--base").map(|v| options.base = v),
            "--no-bootstrap" => {
                options.bootstrap = false;
                Ok(())
            }
            "--abandon" => {
                options.abandon = true;
                Ok(())
            }
            "--dry-run" => {
                options.dry_run = true;
                Ok(())
            }
            "--" => {
                after_dashes = true;
                Ok(())
            }
            "--json" => {
                options.json = true;
                Ok(())
            }
            flag if flag.starts_with('-') => Err(format!(
                "unknown flag `{flag}` (value flags take `--flag value` or `--flag=value`)"
            )),
            word if verb_word.is_empty() => {
                verb_word = word.to_string();
                Ok(())
            }
            word => {
                options.positional.push(word.to_string());
                Ok(())
            }
        };
        if let Err(why) = result {
            return Parsed::Usage(why);
        }
    }
    let Some(verb) = Verb::from_word(&verb_word) else {
        return Parsed::Usage("the verb is start or finish".into());
    };
    options.verb = verb;
    match verb {
        Verb::Start if options.positional.len() == 2 && options.branch.is_some() => {}
        Verb::Start => return Parsed::Usage("start needs <repo> <slug> and --branch".into()),
        Verb::Finish if options.positional.len() == 1 => {}
        Verb::Finish => return Parsed::Usage("finish needs <path>".into()),
    }
    Parsed::Run(options)
}

pub fn run(args: &[OsString]) -> ExitCode {
    let args: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let options = match parse(&args) {
        Parsed::Help => {
            let _ = write!(std::io::stdout(), "{USAGE}"); // a closed stdout has nobody left to read the help
            return ExitCode::SUCCESS;
        }
        Parsed::Usage(why) => {
            let outcome = Outcome::stop(2, &why, json!({}));
            eprint!("{BIN}: worktree: {why}\n\n{USAGE}");
            let format = if args.iter().any(|a| a == "--json") {
                Format::Json
            } else {
                Format::Path
            };
            return emit(&outcome, format);
        }
        Parsed::Run(options) => options,
    };
    let outcome = match options.verb {
        Verb::Start => start(&options),
        Verb::Finish => finish(&options),
    };
    let format = if options.json {
        Format::Json
    } else {
        Format::Path
    };
    emit(&outcome, format)
}

/// What stdout carries: the JSON document, or the bare path on success.
enum Format {
    Json,
    Path,
}

fn emit(outcome: &Outcome, format: Format) -> ExitCode {
    let text = match format {
        Format::Json => Some(outcome.json.to_string()),
        Format::Path if outcome.code == 0 => outcome.path.clone(),
        Format::Path => None,
    };
    if let Some(text) = text {
        match writeln!(std::io::stdout(), "{text}") {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => {}
            Err(e) => {
                eprintln!("{BIN}: worktree: cannot write output: {e}");
                return ExitCode::from(1);
            }
        }
    }
    ExitCode::from(outcome.code)
}

/// The board's entries for the repository `dir` is in, read through this
/// binary so the merged verdict is the one `board` prints.
fn board_entries(dir: &Path) -> Option<Vec<Value>> {
    let exe = std::env::current_exe().ok()?;
    let out = run_grouped(
        dir,
        exe.to_str()?,
        &["board", "--json"],
        Duration::from_secs(BOARD_SECONDS),
    )?;
    if out.code != 0 {
        say(&format!("board failed: {}", out.stderr));
        return None;
    }
    let reports: Vec<Value> = serde_json::from_str(&out.stdout).ok()?;
    let report = reports.into_iter().next()?;
    report.get("worktrees")?.as_array().cloned()
}

/// The main checkout of the repository `dir` is in.
fn main_checkout(dir: &Path) -> Option<PathBuf> {
    let common = git(
        dir,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?;
    if common.code != 0 {
        return None;
    }
    let common = PathBuf::from(common.stdout);
    if common.file_name().is_some_and(|n| n == ".git") {
        common.parent().map(Path::to_path_buf)
    } else {
        Some(common)
    }
}

fn real(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn locate_repo(name: &str) -> Option<PathBuf> {
    let direct = PathBuf::from(name);
    if direct.is_dir() && main_checkout(&direct).is_some() {
        return main_checkout(&direct);
    }
    let root = crate::plan_review::root()?;
    let dir = crate::plan_review::locate(&root, name);
    dir.is_dir().then_some(dir)
}

fn start(options: &Options) -> Outcome {
    let (name, slug) = (&options.positional[0], &options.positional[1]);
    let branch = options.branch.clone().unwrap_or_default();
    let slug_ok = !slug.is_empty()
        && !slug.starts_with('.')
        && slug
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if !slug_ok || options.base.starts_with('-') || branch.starts_with('-') || branch.is_empty() {
        say("the slug is letters, digits, `.`, `_` and `-` only; the branch and base never start with `-`");
        return Outcome::stop(2, "bad name", json!({"repo": name, "slug": slug}));
    }
    let Some(repo) = locate_repo(name).and_then(|d| main_checkout(&d)) else {
        say(&format!(
            "unknown repository `{name}`: pass a checkout path, or set {}",
            crate::plan_review::ROOT_REMEDY
        ));
        return Outcome::stop(2, "unknown repository", json!({"repo": name}));
    };
    install_fetch_interrupt();
    say("fetching origin");
    if let Err(why) = fetch(&repo) {
        say(&format!(
            "fetch failed ({why}): the board is a gap; retry when origin answers"
        ));
        return Outcome::stop(
            3,
            "fetch unavailable",
            json!({"repo": name, "detail": why.to_string()}),
        );
    }
    say("checking board");
    let Some(entries) = board_entries(&repo) else {
        say("board unavailable; retry `greenbelay board --json` to see why");
        return Outcome::stop(3, "board unavailable", json!({"repo": name}));
    };
    let overlaps: Vec<Value> = entries
        .iter()
        .filter(|e| e.get("merged").and_then(Value::as_bool) != Some(true))
        .filter(|e| {
            let same_branch = e.get("branch").and_then(Value::as_str) == Some(branch.as_str());
            let same_ticket = options.ticket.as_deref().is_some_and(|key| {
                e.get("tickets")
                    .and_then(Value::as_array)
                    .is_some_and(|ts| {
                        ts.iter()
                            .any(|t| t.get("key").and_then(Value::as_str) == Some(key))
                    })
            });
            same_branch || same_ticket
        })
        .cloned()
        .collect();
    if !overlaps.is_empty() {
        say(&format!(
            "work in flight overlaps `{branch}`: {} entr{}; decide whether to join it or pick another branch, then rerun start",
            overlaps.len(),
            if overlaps.len() == 1 { "y" } else { "ies" }
        ));
        return Outcome::stop(
            1,
            "overlap",
            json!({"repo": name, "open_decision": "overlap", "overlaps": overlaps, "board": entries}),
        );
    }
    if git(&repo, &["check-ref-format", "--branch", &branch]).is_none_or(|o| o.code != 0) {
        say(&format!("`{branch}` is not a valid branch name"));
        return Outcome::stop(2, "bad name", json!({"repo": name, "branch": branch}));
    }
    let local = format!("refs/heads/{branch}");
    if git(&repo, &["rev-parse", "--verify", "-q", &local]).is_some_and(|o| o.code == 0) {
        say(&format!(
            "branch `{branch}` already exists; pick another name"
        ));
        return Outcome::stop(2, "branch exists", json!({"repo": name, "branch": branch}));
    }
    let repo_dir = repo
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let path = repo
        .parent()
        .unwrap_or(Path::new("."))
        .join(format!("{repo_dir}-wt-{slug}"));
    if path.exists() {
        say(&format!("{} already exists", path.display()));
        return Outcome::stop(
            2,
            "path exists",
            json!({"repo": name, "path": path.display().to_string()}),
        );
    }
    let path_text = path.display().to_string();
    if options.dry_run {
        // `git worktree add` would refuse an unknown base; say so now.
        let base_ref = format!("{}^{{commit}}", options.base);
        if git(&repo, &["rev-parse", "--verify", "-q", &base_ref]).is_none_or(|o| o.code != 0) {
            say(&format!(
                "git worktree add would refuse: no commit `{}`",
                options.base
            ));
            return Outcome::stop(
                2,
                "worktree add refused",
                json!({"repo": name, "detail": format!("no commit `{}`", options.base)}),
            );
        }
        return Outcome::dry(
            "would start",
            format!("would start {path_text}"),
            json!({
                "repo": name,
                "path": path_text,
                "branch": branch,
                "base": options.base,
                "bootstrap": if options.bootstrap { "would run" } else { "skipped" },
                "board": entries,
            }),
        );
    }
    interrupt::install();
    let added = git(
        &repo,
        &[
            "worktree",
            "add",
            "--no-track",
            &path_text,
            "-b",
            &branch,
            &options.base,
        ],
    );
    match added {
        Some(o) if o.code == 0 => {}
        _ if interrupt::seen() => {
            return interrupted(&repo, &real(&path), &branch, &options.base, name)
        }
        other => {
            let why = other.map(|o| o.stderr).unwrap_or_default();
            say(&format!("git worktree add refused: {why}"));
            return Outcome::stop(
                2,
                "worktree add refused",
                json!({"repo": name, "detail": why.to_string()}),
            );
        }
    }
    let path = real(&path);
    if interrupt::seen() {
        return interrupted(&repo, &path, &branch, &options.base, name);
    }
    let mut facts = json!({
        "repo": name,
        "path": path.display().to_string(),
        "branch": branch,
        "base": options.base,
        "board": entries,
    });
    let mut stopped: Option<&str> = None;
    if options.bootstrap {
        let (steps, how) = match bootstrap_steps(&path) {
            Bootstrap::Run(steps, how) => (steps, how),
            Bootstrap::Unreadable(why) => {
                say(&format!("{why}; run it by hand, or fix the table"));
                stopped = Some("setup unreadable");
                (Vec::new(), "declared but unreadable")
            }
        };
        facts["bootstrap"] = json!(how);
        for argv in steps {
            say(&format!("bootstrap: {}", argv.join(" ")));
            let ok = run_setup(&path, &argv);
            if interrupt::seen() {
                return interrupted(&repo, &path, &branch, &options.base, name);
            }
            if !ok {
                facts["failed_argv"] = json!(argv);
                say(&format!(
                    "bootstrap failed; the worktree is kept: cd {} and run `{}`",
                    path.display(),
                    argv.join(" ")
                ));
                stopped = Some("bootstrap failed");
                break;
            }
        }
    }
    if interrupt::seen() {
        return interrupted(&repo, &path, &branch, &options.base, name);
    }
    if stopped.is_none() {
        let status = match git_ok(&path, &["status", "--short"]) {
            Ok(status) => status,
            Err(why) => {
                facts["detail"] = json!(why.to_string());
                stopped = Some("cannot read the tree status");
                String::new()
            }
        };
        if !status.is_empty() {
            facts["dirty_after_bootstrap"] = json!(status.lines().collect::<Vec<_>>());
            say("the tree is not clean after bootstrap; inspect `git status`");
            stopped = Some("tree dirty after bootstrap");
        }
    }
    if interrupt::seen() {
        return interrupted(&repo, &path, &branch, &options.base, name);
    }
    facts["pack"] = json!(pack_probe(&path));
    if interrupt::seen() {
        return interrupted(&repo, &path, &branch, &options.base, name);
    }
    if stopped.is_none() && facts["pack"] == "behind" {
        say("the pack is behind: run `greentopo add <src>`, read the diff, commit it");
        stopped = Some("pack behind");
    }
    match stopped {
        Some(reason) => Outcome::stop(1, reason, facts),
        None => {
            say(&format!("started {}", path.display()));
            let mut outcome = Outcome::stop(0, "started", facts);
            outcome.path = Some(path.display().to_string());
            outcome
        }
    }
}

/// How long one cleanup git call may take after an interrupt.
const CLEANUP_SECONDS: u64 = 10;
/// How long the removal of the filled tree may take.
const REMOVE_SECONDS: u64 = 120;

/// A git call of the interrupt cleanup: bounded, and in its own group so a
/// second Ctrl-C cannot kill it half-way through a removal.
fn cleanup_git(dir: &Path, args: &[&str]) -> Option<Out> {
    cleanup_git_for(dir, args, CLEANUP_SECONDS)
}

/// `cleanup_git` with its own limit: a removal of a filled tree takes longer.
fn cleanup_git_for(dir: &Path, args: &[&str], seconds: u64) -> Option<Out> {
    run_grouped(dir, "git", args, Duration::from_secs(seconds))
}

/// An interrupt from `git worktree add` on: removes the half-made worktree and
/// its branch (exit 130), so nothing is left for `finish --abandon`. Each
/// step is reported on its own; what git refuses is kept and named.
fn interrupted(repo: &Path, path: &Path, branch: &str, base: &str, name: &str) -> Outcome {
    let path_text = path.display().to_string();
    say(&format!(
        "interrupted; removing {path_text} (a second Ctrl-C skips the steps after this one)"
    ));
    // A signal after the first one stops the cleanup between its steps.
    let first = interrupt::count();
    let skipped = || interrupt::count() > first;
    // Only a registered worktree is removed: a directory git did not register
    // is not one this start made.
    let registered = !skipped()
        && cleanup_git(repo, &["worktree", "list", "--porcelain"]).is_some_and(|o| {
            o.stdout
                .lines()
                .any(|l| l.strip_prefix("worktree ") == Some(&path_text))
        });
    let tree_gone = !path.exists()
        || (registered
            && !skipped()
            && cleanup_git_for(
                repo,
                &["worktree", "remove", "--force", &path_text],
                REMOVE_SECONDS,
            )
            .is_some_and(|o| o.code == 0));
    // The branch goes only while it still sits on the base this start cut it
    // from: a branch someone else made meanwhile is theirs.
    let tip = |reference: &str| {
        cleanup_git(
            repo,
            &[
                "rev-parse",
                "--verify",
                "-q",
                &format!("{reference}^{{commit}}"),
            ],
        )
        .filter(|o| o.code == 0)
        .map(|o| o.stdout)
    };
    let branch_gone = if skipped() {
        false
    } else {
        match tip(&format!("refs/heads/{branch}")) {
            None => true, // never made, or already gone
            Some(own) if tree_gone && Some(&own) == tip(base).as_ref() => {
                !skipped()
                    && cleanup_git(repo, &["branch", "-D", branch]).is_some_and(|o| o.code == 0)
            }
            Some(_) => false,
        }
    };
    if tree_gone && branch_gone {
        say(&format!(
            "interrupted; removed worktree {path_text} and branch {branch}"
        ));
    } else if tree_gone {
        say(&format!(
            "interrupted; worktree removed, branch {branch} kept: git branch -D {branch}"
        ));
    } else {
        say(&format!(
            "interrupted; could not remove the worktree: run `greenbelay worktree finish '{}' --abandon`",
            path_text.replace('\'', "'\\''")
        ));
    }
    Outcome::stop(
        130,
        "interrupted",
        json!({
            "repo": name,
            "path": path_text,
            "branch": branch,
            "worktree_removed": tree_gone,
            "branch_removed": branch_gone,
        }),
    )
}

/// Where the bootstrap came from, or why the declared one cannot be run.
enum Bootstrap {
    Run(Vec<Vec<String>>, &'static str),
    /// A toml file that is there and cannot be run as declared.
    Unreadable(String),
}

/// The bootstrap argv list: the default profile setup of `greenlift.toml`, or
/// of `relais.toml` when there is no `greenlift.toml`; else the lockfiles
/// present (`detected`), else nothing. Only an absent file moves on.
fn bootstrap_steps(path: &Path) -> Bootstrap {
    for file in ["greenlift.toml", "relais.toml"] {
        let text = match std::fs::read_to_string(path.join(file)) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Bootstrap::Unreadable(format!("cannot read {file}: {error}")),
        };
        let (declared, unreadable) = declared_setup(&text);
        if unreadable {
            return Bootstrap::Unreadable(format!(
                "{file} declares a setup this verb cannot read (one-line `argv = [\"...\"]` only)"
            ));
        }
        if !declared.is_empty() {
            return Bootstrap::Run(declared, "declared");
        }
        break;
    }
    const TABLE: [(&str, &[&str]); 6] = [
        ("pnpm-lock.yaml", &["pnpm", "install", "--frozen-lockfile"]),
        ("package-lock.json", &["npm", "ci"]),
        ("yarn.lock", &["yarn", "install", "--immutable"]),
        ("uv.lock", &["uv", "sync", "--frozen"]),
        ("go.mod", &["go", "mod", "download"]),
        ("Cargo.lock", &["cargo", "fetch"]),
    ];
    let steps: Vec<Vec<String>> = TABLE
        .iter()
        .filter(|(lock, _)| path.join(lock).is_file())
        .map(|(_, argv)| argv.iter().map(|s| (*s).to_string()).collect())
        .collect();
    let how = if steps.is_empty() { "none" } else { "detected" };
    Bootstrap::Run(steps, how)
}

/// The `argv` of each `[[verification.profiles.default.setup]]` table, and
/// whether a table was found whose argv this reader could not parse (the
/// caller stops rather than run a different bootstrap than the declared one).
fn declared_setup(text: &str) -> (Vec<Vec<String>>, bool) {
    let mut inside = false;
    let mut table_has_argv = true;
    let mut unreadable = false;
    let mut found = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            unreadable |= inside && !table_has_argv;
            inside = line == "[[verification.profiles.default.setup]]";
            table_has_argv = !inside;
        } else if inside && line.starts_with("argv") {
            let parsed = line
                .split_once('=')
                .and_then(|(_, list)| serde_json::from_str::<Value>(list.trim()).ok());
            match parsed {
                Some(Value::Array(items)) if !items.is_empty() => {
                    found.push(
                        items
                            .iter()
                            .filter_map(|v| v.as_str().map(str::to_string))
                            .collect(),
                    );
                    table_has_argv = true;
                }
                _ => unreadable = true,
            }
        }
    }
    unreadable |= inside && !table_has_argv;
    (found, unreadable)
}

/// Runs one setup argv with no shell, stdin closed, its output on stderr.
fn run_setup(dir: &Path, argv: &[String]) -> bool {
    let Some((program, rest)) = argv.split_first() else {
        return true;
    };
    let mut command = Command::new(program);
    command.current_dir(dir).args(rest).stdin(Stdio::null());
    #[cfg(unix)]
    {
        // Its own group, so an interrupt reaches grandchildren through
        // `kill_process_group` and the terminal's signal is not doubled.
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        use std::os::fd::AsFd as _;
        match std::io::stderr().as_fd().try_clone_to_owned() {
            Ok(fd) => command.stdout(Stdio::from(fd)),
            Err(_) => command.stdout(Stdio::null()),
        };
    }
    #[cfg(not(unix))]
    command.stdout(Stdio::null());
    let Ok(mut child) = command.spawn() else {
        return false;
    };
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None)
                if interrupt::seen() || started.elapsed() > Duration::from_secs(SETUP_SECONDS) =>
            {
                greenbelay_guard::git::kill_process_group(child.id());
                let _ = child.kill(); // already gone is fine
                                      // A member forked while the first kill walked the group joined
                                      // it after the walk. The leader is killed but not yet reaped, so
                                      // it still holds the group id: sweep again before `wait`.
                greenbelay_guard::git::kill_process_group(child.id());
                let _ = child.wait();
                return false;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(_) => return false,
        }
    }
}

/// `current`, `behind` (the probe's exit 1) or `unavailable`.
fn pack_probe(path: &Path) -> &'static str {
    if !path.join("greentopo.pack").is_file() {
        return "none";
    }
    match run_in(
        path,
        "greentopo",
        &["add", "--check", "--quiet", "--budget", "20"],
    ) {
        Some(o) if o.code == 0 => "current",
        Some(o) if o.code == 1 => "behind",
        _ => "unavailable",
    }
}

fn finish(options: &Options) -> Outcome {
    let given = PathBuf::from(&options.positional[0]);
    let facts_path = given.display().to_string();
    if !given.is_dir() {
        say(&format!("{facts_path} is not a directory"));
        return Outcome::stop(2, "unknown path", json!({"path": facts_path}));
    }
    let path = real(&given);
    if let Ok(cwd) = std::env::current_dir() {
        if real(&cwd).starts_with(&path) {
            say("run finish from outside the worktree: `cd` out, then rerun");
            return Outcome::stop(
                2,
                "cwd inside the worktree",
                json!({"path": path.display().to_string()}),
            );
        }
    }
    let Some(main) = main_checkout(&path) else {
        say(&format!("{} is not in a git repository", path.display()));
        return Outcome::stop(
            2,
            "not a repository",
            json!({"path": path.display().to_string()}),
        );
    };
    let main = real(&main);
    if main == path {
        say("that is the main checkout, not a linked worktree");
        return Outcome::stop(
            2,
            "main checkout",
            json!({"path": path.display().to_string()}),
        );
    }
    let shown = path.display().to_string();
    let branch = git(&path, &["symbolic-ref", "--short", "-q", "HEAD"])
        .filter(|o| o.code == 0)
        .map(|o| o.stdout);
    let Some(branch) = branch else {
        say("the worktree has a detached HEAD: nothing names its work; inspect it");
        return Outcome::stop(1, "detached head", json!({"path": shown}));
    };
    install_fetch_interrupt();
    say("fetching origin");
    if let Err(why) = fetch(&main) {
        say(&format!(
            "fetch failed ({why}): the merged check would read stale refs; retry when origin answers"
        ));
        return Outcome::stop(
            3,
            "fetch unavailable",
            json!({"path": shown, "branch": branch, "detail": why.to_string()}),
        );
    }
    let mut stops: Vec<String> = Vec::new();
    let mut facts = json!({"path": shown, "branch": branch});
    // Every probe that decides a removal must answer: a failed call never
    // reads as a clean tree, pushed commits or a known tip.
    let unreadable = |what: &str, why: GitError, facts: &Value| {
        say(&format!("cannot read {what} ({why}); nothing was removed"));
        let mut facts = facts.clone();
        facts["detail"] = json!(why.to_string());
        Outcome::stop(1, &format!("cannot read {what}"), facts)
    };
    let tip = match git_ok(&path, &["rev-parse", "HEAD"]) {
        Ok(tip) if !tip.is_empty() => tip,
        Ok(_) => return unreadable("the tip", GitError::Stderr("empty".into()), &facts),
        Err(why) => return unreadable("the tip", why, &facts),
    };
    facts["tip"] = json!(tip);
    match git_ok(&path, &["status", "--porcelain"]) {
        Ok(status) if !status.is_empty() => {
            facts["dirty"] = json!(status.lines().collect::<Vec<_>>());
            stops.push("the tree has changes or untracked files".into());
        }
        Ok(_) => {}
        Err(why) => return unreadable("the tree status", why, &facts),
    }
    say("checking board");
    let Some(entries) = board_entries(&main) else {
        say("board unavailable; retry `greenbelay board --json` to see why");
        return Outcome::stop(3, "board unavailable", facts);
    };
    let entry = entries.iter().find(|e| {
        e.get("path")
            .and_then(Value::as_str)
            .is_some_and(|p| real(Path::new(p)) == path)
    });
    if entry.is_none() {
        facts["board_entry"] = json!("missing");
        say("the board has no entry for this worktree, so its owner cannot be read; nothing was removed");
        return Outcome::stop(1, "board has no entry", facts);
    }
    if let Some(owner) = entry.and_then(|e| e.get("owner")).filter(|o| !o.is_null()) {
        facts["owner"] = owner.clone();
        stops.push("a session owns this worktree".into());
    }
    if options.abandon {
        match git_ok(&path, &["rev-list", &branch, "--not", "--remotes"]) {
            Ok(unpushed) if !unpushed.is_empty() => {
                facts["unpushed"] = json!(unpushed.lines().collect::<Vec<_>>());
                say("commits exist only here; push them or drop them yourself before --abandon");
                return Outcome::stop(2, "unpushed commits", facts);
            }
            Ok(_) => {}
            Err(why) => return unreadable("the unpushed commits", why, &facts),
        }
    } else {
        // The board's `merged` is a squash-merge verdict (same change, other
        // commits); a branch that is plainly an ancestor of the default
        // branch is merged too, and the board leaves it out of its list.
        let default = git(
            &main,
            &["symbolic-ref", "--short", "-q", "refs/remotes/origin/HEAD"],
        )
        .filter(|o| o.code == 0)
        .map_or_else(|| "origin/main".to_string(), |o| o.stdout);
        let ancestor = match git(&main, &["merge-base", "--is-ancestor", &tip, &default]) {
            Some(o) if o.code == 0 => true,
            Some(o) if o.code == 1 => false,
            Some(o) => return unreadable("the default branch", GitError::Stderr(o.stderr), &facts),
            None => return unreadable("the default branch", GitError::NotRun, &facts),
        };
        let merged =
            ancestor || entry.and_then(|e| e.get("merged")).and_then(Value::as_bool) == Some(true);
        if !merged {
            stops.push("the branch is not merged into origin's default branch".into());
        }
    }
    if !stops.is_empty() {
        let next = if options.abandon {
            String::new()
        } else {
            format!(" To drop the work instead: greenbelay worktree finish {shown} --abandon")
        };
        say(&format!("kept {shown}: {}.{next}", stops.join("; ")));
        facts["kept"] = json!(stops);
        return Outcome::stop(1, "kept", facts);
    }
    if options.dry_run {
        facts["would_delete_branch"] = json!(true);
        return Outcome::dry("would remove", format!("would remove {shown}"), facts);
    }
    let removed = git(&main, &["worktree", "remove", &shown]);
    if removed.as_ref().is_none_or(|o| o.code != 0) {
        let why = removed.map(|o| o.stderr).unwrap_or_default();
        say(&format!("git refused to remove the worktree: {why}"));
        facts["detail"] = json!(why);
        return Outcome::stop(1, "git refused removal", facts);
    }
    // `branch -d` refuses a squash-merged branch, so the ref goes by
    // `update-ref -d` guarded on the tip that was judged.
    let deleted = git(
        &main,
        &["update-ref", "-d", &format!("refs/heads/{branch}"), &tip],
    )
    .is_some_and(|o| o.code == 0);
    facts["branch_kept"] = json!(!deleted);
    say(&format!(
        "removed {shown}{}",
        if deleted {
            format!(", deleted {branch}")
        } else {
            format!("; kept {branch}: its tip moved")
        }
    ));
    Outcome::stop(0, "removed", facts)
}

#[cfg(test)]
mod typed_error_tests {
    use super::*;

    #[test]
    fn a_fetch_bound_that_is_not_a_positive_number_is_the_default() {
        assert_eq!(parse_fetch_seconds(None), FETCH_SECONDS);
        assert_eq!(parse_fetch_seconds(Some("0")), FETCH_SECONDS);
        assert_eq!(parse_fetch_seconds(Some("abc")), FETCH_SECONDS);
        assert_eq!(parse_fetch_seconds(Some("-1")), FETCH_SECONDS);
        assert_eq!(parse_fetch_seconds(Some("1")), 1);
    }

    #[test]
    fn git_error_text_is_the_old_string() {
        let failed = GitError::Failed {
            args: "status --short".into(),
            stderr: "boom\nmore\n".into(),
        };
        assert_eq!(failed.to_string(), "git status --short: boom\nmore\n");
        let unrunnable = GitError::Unrunnable {
            args: "rev-parse HEAD".into(),
        };
        assert_eq!(unrunnable.to_string(), "git rev-parse HEAD: could not run");
        assert_eq!(
            GitError::FetchTimeout(30).to_string(),
            "timed out after 30s"
        );
        assert_eq!(GitError::Stderr("x\n".into()).to_string(), "x\n");
        assert_eq!(GitError::NotRun.to_string(), "git could not run");
    }

    #[test]
    fn verbs_parse_by_word() {
        assert!(Verb::from_word("start") == Some(Verb::Start));
        assert!(Verb::from_word("finish") == Some(Verb::Finish));
        assert!(Verb::from_word("stop").is_none());
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    extern "C" {
        fn kill(pid: i32, signal: i32) -> i32;
    }

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gb-wt-grouped-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir); // a missing directory is the normal first run
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// The pid the script wrote, once it is there.
    fn written_pid(dir: &Path) -> i32 {
        for _ in 0..100 {
            if let Some(pid) = std::fs::read_to_string(dir.join("pid"))
                .ok()
                .and_then(|text| text.trim().parse().ok())
            {
                return pid;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        panic!("the grandchild never wrote its pid");
    }

    /// `kill(pid, 0)` until the process is gone (a zombie answers 0 briefly).
    fn gone_within_five_seconds(pid: i32) -> bool {
        let until = Instant::now() + Duration::from_secs(5);
        while Instant::now() < until {
            // SAFETY: `kill` takes two integers; signal 0 only probes.
            if unsafe { kill(pid, 0) } != 0 {
                return true;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        false
    }

    #[test]
    fn a_timeout_kills_the_grandchild_and_answers_124() {
        let dir = scratch("wait");
        let script = "sleep 60 & echo $! > pid; wait";
        let out = run_grouped(&dir, "sh", &["-c", script], Duration::from_secs(3)).unwrap();
        assert_eq!(out.code, 124);
        assert!(gone_within_five_seconds(written_pid(&dir)));
        let _ = std::fs::remove_dir_all(&dir); // best-effort scratch cleanup
    }

    #[test]
    fn cleanup_stops_waiting_on_a_grandchild_after_the_leader_exits() {
        let dir = scratch("leader");
        let started = Instant::now();
        // `cleanup_git_for` runs git; `sh` stands in through the same helper.
        let script = "sleep 60 & echo $! > pid; exit 0";
        let out = run_grouped(&dir, "sh", &["-c", script], Duration::from_secs(3)).unwrap();
        assert_eq!(out.code, 124);
        assert!(started.elapsed() < Duration::from_secs(8));
        assert!(gone_within_five_seconds(written_pid(&dir)));
        let _ = std::fs::remove_dir_all(&dir); // best-effort scratch cleanup
    }

    #[test]
    fn a_finished_command_keeps_its_code_and_output() {
        let dir = scratch("plain");
        let out = run_grouped(
            &dir,
            "sh",
            &["-c", "echo said; echo oops >&2; exit 3"],
            Duration::from_secs(5),
        )
        .unwrap();
        assert_eq!((out.code, out.stdout.as_str()), (3, "said"));
        assert_eq!(out.stderr, "oops");
        let _ = std::fs::remove_dir_all(&dir); // best-effort scratch cleanup
    }
}
