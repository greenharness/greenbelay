//! The programme-ticket pass of the preview gate (ADR-0098): whether the
//! branch's first landed plan, as the pushed commit holds it, names an open
//! ticket of an approved or standing programme map.
//!
//! The front matter of a map and of a ticket is read with a deliberate TOML
//! subset: bare keys; basic strings without escapes; single- or multi-line
//! arrays of basic strings; trailing `#` comments outside strings. What the
//! subset rejects (escaped quotes, a `]` or `,` inside a string in an array,
//! inline tables read as values, multi-line strings) fails closed: the value
//! reads as absent or invalid, and the map or ticket authorises nothing.
//!
//! Trust: `ticket:` is front matter outside the approved plan hash, so it is
//! a workflow aid. What authorises the pass is the map's status on the map
//! repository's default branch; every pass is journalled `programme`.

use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use crate::repo_read::{checkout_names, first_plan, git};
use greenbelay_guard::plan_root::{directory_names, same_repository};

/// Why a programme ticket does not cover a push, and what to do about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Cause {
    pub(crate) cause: String,
    pub(crate) fix: String,
    /// The fix a drive can follow, for a `prog/<slug>/<id>` branch: the
    /// person-approval remedy in `fix` is not one it can (t35).
    pub(crate) drive: Option<DriveFix>,
}

/// The fix a drive can follow, and the journal's cause word for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DriveFix {
    /// `closed`, `map-unapproved` or `repos-omits`.
    pub(crate) tag: &'static str,
    pub(crate) fix: String,
}

fn programme_cause(cause: impl Into<String>) -> Cause {
    Cause {
        cause: cause.into(),
        drive: None,
        fix: "name an open ticket of an approved or standing programme map whose `repos` lists this repository in the plan's `ticket:` front matter, or ask the person to approve the preview".to_string(),
    }
}

/// A rejection a drive can follow: the cause, and the fix naming the file to
/// change on the map repository's default branch.
fn drive_cause(tag: &'static str, cause: impl Into<String>, drive_fix: impl Into<String>) -> Cause {
    Cause {
        drive: Some(DriveFix {
            tag,
            fix: drive_fix.into(),
        }),
        ..programme_cause(cause)
    }
}

/// A programme ticket that covers the push.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Pass {
    key: String,
    status: String,
    map: String,
}

impl Pass {
    pub(crate) fn detail(&self) -> String {
        format!("{} status={} map={}", self.key, self.status, self.map)
    }
}

/// How long all the git reads of one `programme_of` call may take together.
const MAP_READ_BUDGET: Duration = Duration::from_secs(10);

/// The variables that would aim git at the session's own repository.
const GIT_REPO_VARS: [&str; 7] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_NAMESPACE",
];

/// Kills and reaps its child however the reader leaves.
struct Reaped(std::process::Child);

impl Drop for Reaped {
    fn drop(&mut self) {
        let _ = self.0.kill(); // already exited is fine; killing is for the early exits
        let _ = self.0.wait(); // reaping only
    }
}

/// `git -C dir <args>` for a read of another repository: the variables that
/// would aim git at the session's own repository are removed, nothing
/// prompts, and the wait ends at `deadline`. A timeout, like any failure, is
/// a miss.
fn map_git(dir: &Path, args: &[&str], deadline: Instant) -> Option<String> {
    map_git_with(dir, args, deadline, Command::spawn)
}

/// `map_git` with the process start passed in, so a test can observe it.
fn map_git_with(
    dir: &Path,
    args: &[&str],
    deadline: Instant,
    spawn: impl FnOnce(&mut Command) -> std::io::Result<Child>,
) -> Option<String> {
    use std::io::Read;
    if Instant::now() >= deadline {
        return None; // nothing to spawn for a read that has no time left
    }
    let mut command = Command::new("git");
    command.arg("-C").arg(dir).args(args);
    for variable in GIT_REPO_VARS {
        command.env_remove(variable);
    }
    command
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null());
    let mut child = Reaped(spawn(&mut command).ok()?);
    let mut stdout = child.0.stdout.take()?;
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let read = stdout.read_to_end(&mut bytes).map(|_| bytes);
        let _ = sender.send(read); // the receiver is gone after the deadline; nobody wants the bytes
    });
    let bytes = receiver
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .ok()?
        .ok()?;
    let status = wait_by(&mut child.0, deadline)?;
    status
        .success()
        .then(|| String::from_utf8_lossy(&bytes).into_owned())
}

/// The child's exit status, if it exits by `deadline`. `try_wait` runs first,
/// so a child that has already exited is never a miss; an error or a child
/// still running at the deadline is. The caller's `Reaped` guard kills and
/// reaps a child left running.
fn wait_by(child: &mut std::process::Child, deadline: Instant) -> Option<std::process::ExitStatus> {
    loop {
        if let Some(status) = child.try_wait().ok()? {
            return Some(status);
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return None;
        }
        std::thread::sleep(left.min(Duration::from_millis(5)));
    }
}

/// The map repository's default branch as a local ref: `origin`'s HEAD
/// symbolic ref, else `origin/main`, else `origin/master`.
fn map_default_base(dir: &Path, deadline: Instant) -> Option<String> {
    if let Some(head) = map_git(
        dir,
        &["symbolic-ref", "-q", "--short", "refs/remotes/origin/HEAD"],
        deadline,
    ) {
        let head = head.trim();
        if !head.is_empty() {
            return Some(head.to_string());
        }
    }
    ["origin/main", "origin/master"]
        .into_iter()
        .find_map(|name| {
            map_git(
                dir,
                &[
                    "rev-parse",
                    "-q",
                    "--verify",
                    &format!("refs/remotes/{name}"),
                ],
                deadline,
            )
            .map(|_| name.to_string())
        })
}

/// One part of a ticket key: `^[a-z0-9][a-z0-9._-]*$`, and not `.` or `..`.
fn valid_key_part(part: &str) -> bool {
    let mut chars = part.chars();
    let first_ok = chars
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    first_ok
        && chars
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '_' | '-'))
        && part != "."
        && part != ".."
}

/// `<map-repo>:<slug>/<id>`, each part valid.
fn parse_ticket_key(key: &str) -> Result<(&str, &str, &str), Cause> {
    let malformed = || {
        programme_cause(format!(
            "the plan's `ticket: {key}` is not `<map-repo>:<slug>/<id>` with each part matching ^[a-z0-9][a-z0-9._-]*$"
        ))
    };
    let (map_repo, rest) = key.split_once(':').ok_or_else(malformed)?;
    let (slug, id) = rest.split_once('/').ok_or_else(malformed)?;
    if [map_repo, slug, id].iter().all(|p| valid_key_part(p)) {
        Ok((map_repo, slug, id))
    } else {
        Err(malformed())
    }
}

/// A `+++` TOML front matter as `(key, raw value)` pairs, one per key.
type TomlPairs = Vec<(String, String)>;

/// `Ok(None)` when the file has no block: no first line `+++` (after a
/// leading BOM, with trailing `\r` and spaces ignored) and no first non-empty
/// line that looks like one. A block that looks intended but cannot be read
/// is an `Err`, never legacy.
fn toml_front(text: &str) -> Result<Option<TomlPairs>, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut lines = text.lines();
    let first = lines.next().unwrap_or("");
    if first.trim_end_matches(['\r', ' ']) != "+++" {
        let first_content = text.lines().map(str::trim).find(|l| !l.is_empty());
        return match first_content {
            Some(line) if line.starts_with("+++") => {
                Err("the `+++` front matter does not start on the file's first line".to_string())
            }
            _ => Ok(None),
        };
    }
    let mut pairs: TomlPairs = Vec::new();
    loop {
        let Some(line) = lines.next() else {
            return Err("the `+++` front matter is never closed".to_string());
        };
        let line = line.trim();
        if line == "+++" {
            return Ok(Some(pairs));
        }
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!("front matter line `{line}` is not `key = value`"))?;
        let key = key.trim();
        if key.is_empty()
            || !key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
        {
            return Err(format!("front matter key `{key}` is not a bare key"));
        }
        let mut value = strip_comment(value).trim().to_string();
        let close = match value.chars().next() {
            Some('[') => Some(']'),
            Some('{') => Some('}'),
            _ => None,
        };
        while let Some(close) = close.filter(|c| !value.contains(*c)) {
            let Some(more) = lines.next() else {
                return Err(format!(
                    "front matter value of `{key}` is never closed (no `{close}`)"
                ));
            };
            value.push(' ');
            value.push_str(strip_comment(more).trim());
        }
        if value.is_empty() {
            return Err(format!("front matter key `{key}` has no value"));
        }
        if pairs.iter().any(|(k, _)| k == key) {
            return Err(format!("front matter key `{key}` is given twice"));
        }
        pairs.push((key.to_string(), value));
    }
}

/// A line without its trailing TOML comment: everything from a `#` that is
/// not inside a `"…"` string. Real tickets carry them
/// (`repos = ["grh", "amont"]   # amont: greengate's checkout`).
fn strip_comment(line: &str) -> &str {
    let mut quoted = false;
    for (i, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            '#' if !quoted => return &line[..i],
            _ => {}
        }
    }
    line
}

/// A TOML basic string value: `"text"`, with no escape and no inner quote.
fn toml_string(raw: &str) -> Option<&str> {
    let inner = raw.strip_prefix('"')?.strip_suffix('"')?;
    (!inner.contains(['"', '\\'])).then_some(inner)
}

/// An array of basic strings; an item holding `]` or `,` is rejected, since
/// the reader does not split on quotes.
fn toml_strings(raw: &str) -> Option<Vec<&str>> {
    let inner = raw.strip_prefix('[')?.strip_suffix(']')?.trim();
    if inner.is_empty() {
        return Some(Vec::new());
    }
    inner
        .trim_end_matches(',')
        .split(',')
        .map(|item| toml_string(item.trim()).filter(|s| !s.contains([']', '[', ','])))
        .collect()
}

fn pair<'a>(pairs: &'a TomlPairs, key: &str) -> Option<&'a str> {
    pairs
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

fn is_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 10
        && bytes.iter().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        })
}

/// The status a map's front matter gives, or `legacy` for no block.
///
/// A `pause` key on an approved or standing map does not revoke the pass:
/// pause stops new starts, not an approval, and its value is not read here.
fn map_status(text: &str, at: &str) -> Result<String, Cause> {
    let pairs = match toml_front(text) {
        Ok(None) => return Ok("legacy".to_string()),
        Ok(Some(pairs)) => pairs,
        Err(why) => {
            return Err(programme_cause(format!(
                "{at} front matter does not parse: {why}"
            )))
        }
    };
    if let Some((unknown, _)) = pairs
        .iter()
        .find(|(k, _)| !matches!(k.as_str(), "status" | "approved" | "pause"))
    {
        return Err(programme_cause(format!(
            "{at} front matter has an unknown key `{unknown}`, so it authorises nothing"
        )));
    }
    let status = pair(&pairs, "status")
        .and_then(toml_string)
        .ok_or_else(|| programme_cause(format!("{at} front matter has no valid `status`")))?;
    match status {
        "standing" => Ok(status.to_string()),
        "approved" => {
            let dated = pair(&pairs, "approved")
                .and_then(toml_string)
                .is_some_and(is_date);
            if dated {
                Ok(status.to_string())
            } else {
                Err(programme_cause(format!(
                    "{at} is `approved` without a quoted `approved = \"YYYY-MM-DD\"` date"
                )))
            }
        }
        other => Err(drive_cause(
            "map-unapproved",
            format!("the programme map {at} has status `{other}`, not approved or standing"),
            format!(
                "HELD map not approved: push nothing. Only the person approves it, by setting \
                 `status = \"approved\"` and `approved = \"YYYY-MM-DD\"` in {at} on the map \
                 repository's default branch."
            ),
        )),
    }
}

/// `prog/<slug>/<id>` from a pushed ref, each part a valid key part.
pub(crate) fn programme_branch(dst: &str) -> Option<(&str, &str)> {
    let branch = dst.strip_prefix("refs/heads/").unwrap_or(dst);
    let rest = branch.strip_prefix("prog/")?;
    let (slug, id) = rest.split_once('/')?;
    (valid_key_part(slug) && valid_key_part(id)).then_some((slug, id))
}

/// A drive's branch, `prog/<slug>/<id>`, whose first plan, as the pushed
/// commit holds it, names no `ticket:` or is not there (t33): the cause and
/// the plan remedy, never the person-approval one, which a drive cannot
/// follow. Call it only when [`programme_of`] gave `Ok(None)`. `None` for any
/// other branch, and whenever the base, the merge-base or the plan's presence
/// cannot be read: the generic remedy then stays.
pub(crate) fn missing_ticket_plan(repo: &Path, dst: &str, commit: &str) -> Option<Cause> {
    let (slug, id) = programme_branch(dst)?;
    let base = greenbelay_guard::stale::remote_of(repo)
        .and_then(|r| greenbelay_guard::stale::default_base(repo, &r))?;
    let from = git(repo, &["merge-base", &base, commit])?;
    let has_map = greenbelay_guard::git::stdout_in(
        repo,
        &[
            "cat-file",
            "-e",
            &format!("{base}:docs/programmes/{slug}/map.md"),
        ],
    )
    .is_some();
    let repo_name = if has_map { key_repo_name(repo) } else { None };
    let (key, where_map) = match repo_name {
        Some(name) => (format!("{name}:{slug}/{id}"), String::new()),
        None => (
            format!("<repo-holding-the-map>:{slug}/{id}"),
            format!(
                "\n<repo-holding-the-map> is the repository holding docs/programmes/{slug}/map.md."
            ),
        ),
    };
    let branch = format!("prog/{slug}/{id}");
    let mut cause = format!(
        "No plan on {branch} names its ticket, so the programme pass cannot cover this push."
    );
    let land = format!("Then land again: amont land (or git push <remote> {branch}).{where_map}");
    let fix = match first_plan(repo, &from, commit) {
        None => format!(
            "Add docs/plans/<YYYY-MM-DD>-<plan-slug>.md as the branch's first plan, with \
             `ticket: {key}` in its front matter, and commit it.\n{land}"
        ),
        Some((added, path)) => {
            let word = shell_word(&path);
            let commit_plan = format!(
                "  git add {word}\n  git commit -m 'docs(plan): name the ticket' -- {word}"
            );
            match pushed_text(repo, commit, &path) {
                Some(text) => {
                    // `programme_of` answers `Err`, not `Ok(None)`, for a
                    // ticket it rejects: say nothing about a plan naming one.
                    if ticket_key(&text).is_some() {
                        return None;
                    }
                    format!(
                        "The programme pass reads {path} as the pushed commit holds it. Add \
                         `ticket: {key}` to its front matter, then commit it:\n{commit_plan}\n{land}"
                    )
                }
                None => {
                    // Absent only when the probe succeeds and lists nothing: a
                    // plan that is there but cannot be read gets no remedy.
                    let listed =
                        greenbelay_guard::git::stdout_in(repo, &["ls-tree", commit, "--", &path])?;
                    if !listed.is_empty() {
                        return None;
                    }
                    cause.push_str(&format!(
                        " The branch's first plan, {path}, is not in the pushed commit."
                    ));
                    let sha = short_sha(&added);
                    format!(
                        "Restore {path}: a new plan file would not be the branch's first one. This \
                         restores it as first added: carry over any later edits, and remove a \
                         renamed copy.\n  \
                         git checkout {sha} -- {word}\n\
                         Add `ticket: {key}` to its front matter if it is missing, then commit \
                         it:\n{commit_plan}\n{land}"
                    )
                }
            }
        }
    };
    Some(Cause {
        cause,
        fix,
        drive: None,
    })
}

/// The text of `path` in `commit`; `None` when it is not there or cannot be
/// read.
fn pushed_text(repo: &Path, commit: &str, path: &str) -> Option<String> {
    greenbelay_guard::git::stdout_in(repo, &["show", &format!("{commit}:{path}")])
}

/// The non-empty `ticket:` value of a plan's front matter.
fn ticket_key(plan: &str) -> Option<String> {
    let (front, _) = crate::plans::split_front_matter(plan);
    crate::plans::field(front, "ticket").filter(|k| !k.is_empty())
}

/// `s` as one POSIX shell word: as it is when it holds only safe bytes,
/// else single-quoted.
fn shell_word(s: &str) -> String {
    if !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/'))
    {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    }
}

fn short_sha(sha: &str) -> &str {
    sha.get(..12).unwrap_or(sha)
}

/// The name a `ticket:` key gives this repository: the first valid key part
/// of the primary checkout's directory, this checkout's directory and the
/// origin's basename, each a name [`programme_of`] accepts.
fn key_repo_name(repo: &Path) -> Option<String> {
    let names = checkout_names(repo);
    // `checkout_names` lists this checkout's directory first; a task
    // worktree (`app-wt-x`) is known by its primary checkout's (`app`).
    let primary = git(
        repo,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )
    .map(PathBuf::from)
    .filter(|c| c.file_name().is_some_and(|n| n == ".git"))
    .and_then(|c| {
        c.parent()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
    });
    primary.into_iter().chain(names).find(|n| valid_key_part(n))
}

/// Whether the branch's first landed plan, as the pushed `commit` holds it,
/// names an open ticket of an approved or standing programme map (ADR-0098).
///
/// `Ok(None)` when the plan names no `ticket:` (or there is no plan to read):
/// the other paths decide, silently. `Err` when it names one that does not
/// cover the push, with the reason. No fetch: the map is read at the map
/// repository's default branch as this checkout last saw it, resolved once to
/// a commit, and every read of it shares one deadline.
pub(crate) fn programme_of(repo: &Path, commit: &str) -> Result<Option<Pass>, Cause> {
    let deadline = Instant::now() + MAP_READ_BUDGET;
    let Some(base) = greenbelay_guard::stale::remote_of(repo)
        .and_then(|r| greenbelay_guard::stale::default_base(repo, &r))
    else {
        return Ok(None);
    };
    let Some(from) = git(repo, &["merge-base", &base, commit]) else {
        return Ok(None);
    };
    let Some((_, path)) = first_plan(repo, &from, commit) else {
        return Ok(None);
    };
    let Some(text) = pushed_text(repo, commit, &path) else {
        return Ok(None);
    };
    let Some(key) = ticket_key(&text) else {
        return Ok(None);
    };
    let (map_repo, slug, id) = parse_ticket_key(&key)?;
    let names = checkout_names(repo);
    let dir = if names.iter().any(|n| same_repository(n, map_repo)) {
        repo.to_path_buf()
    } else {
        // Beside this checkout, then beside its primary checkout: a ticket
        // worktree may live elsewhere (a temp directory) while the
        // repositories sit side by side.
        let primary_parent = git(
            repo,
            &["rev-parse", "--path-format=absolute", "--git-common-dir"],
        )
        .map(|common| PathBuf::from(common.trim()))
        .filter(|common| common.file_name().is_some_and(|n| n == ".git"))
        .and_then(|common| {
            common
                .parent()
                .and_then(Path::parent)
                .map(Path::to_path_buf)
        });
        let mut tried: Vec<PathBuf> = Vec::new();
        for name in directory_names(map_repo) {
            for parent in repo.parent().into_iter().chain(primary_parent.as_deref()) {
                let candidate = parent.join(name);
                if !tried.contains(&candidate) {
                    tried.push(candidate);
                }
            }
        }
        match tried.iter().find(|d| d.join(".git").exists()) {
            Some(d) => d.clone(),
            None => {
                let paths: Vec<String> = tried.iter().map(|d| d.display().to_string()).collect();
                return Err(programme_cause(format!(
                    "the map repository `{map_repo}` is not a checkout beside this one: tried {}",
                    paths.join(", ")
                )));
            }
        }
    };
    let map_base = map_default_base(&dir, deadline).ok_or_else(|| {
        programme_cause(format!(
            "{} has no default remote branch to read the map from",
            dir.display()
        ))
    })?;
    let map_sha = map_git(
        &dir,
        &[
            "rev-parse",
            "--verify",
            "-q",
            &format!("{map_base}^{{commit}}"),
        ],
        deadline,
    )
    .map(|s| s.trim().to_string())
    .filter(|s| s.len() >= 12 && s.bytes().all(|b| b.is_ascii_hexdigit()))
    .ok_or_else(|| {
        programme_cause(format!(
            "{map_base} of {} does not resolve to a commit (or git timed out)",
            dir.display()
        ))
    })?;
    let map_path = format!("docs/programmes/{slug}/map.md");
    let ticket_path = format!("docs/programmes/{slug}/{id}.md");
    let read = |file: &str| {
        map_git(&dir, &["show", &format!("{map_sha}:{file}")], deadline).ok_or_else(|| {
            programme_cause(format!(
                "{file} cannot be read at {map_base} of {} (missing, or git timed out)",
                dir.display()
            ))
        })
    };
    let map_text = read(&map_path)?;
    let status = map_status(&map_text, &map_path)?;
    let ticket_text = read(&ticket_path)?;
    ticket_covers(&ticket_text, &ticket_path, &names)?;
    let map = map_sha.chars().take(12).collect::<String>();
    Ok(Some(Pass { key, status, map }))
}

/// A ticket covers the push when its front matter parses, it is open, and its
/// `repos` names the pushed repository.
fn ticket_covers(text: &str, at: &str, names: &[String]) -> Result<(), Cause> {
    let pairs = match toml_front(text) {
        Ok(Some(pairs)) => pairs,
        Ok(None) => {
            return Err(programme_cause(format!("{at} has no `+++` front matter")));
        }
        Err(why) => {
            return Err(programme_cause(format!(
                "{at} front matter does not parse: {why}"
            )));
        }
    };
    if let Some(raw) = pair(&pairs, "status") {
        match toml_string(raw) {
            Some("open") => {}
            Some(other) => {
                return Err(drive_cause(
                    "closed",
                    format!("the ticket {at} has status `{other}`, not open"),
                    format!(
                        "HELD ticket closed: push nothing. Check the ticket's Resolution; only if \
                         the work is unfinished, set `status = \"open\"` in {at} on the map repository's \
                         default branch, then land again."
                    ),
                ));
            }
            None => {
                return Err(programme_cause(format!(
                    "the ticket {at} has a `status` that is not a quoted string"
                )));
            }
        }
    }
    let repos = pair(&pairs, "repos")
        .and_then(toml_strings)
        .ok_or_else(|| programme_cause(format!("the ticket {at} has no valid `repos` list")))?;
    if repos
        .iter()
        .any(|r| names.iter().any(|n| same_repository(n, r)))
    {
        Ok(())
    } else {
        let me = names.first().map(String::as_str).unwrap_or("?");
        Err(drive_cause(
            "repos-omits",
            format!("the ticket {at} lists repos {repos:?}, not this repository ({me})"),
            format!(
                "Add \"{me}\" to `repos` in {at} on the map repository's default branch, then \
                 land again."
            ),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_two_part_prog_branch_is_a_drive_branch() {
        assert_eq!(
            programme_branch("refs/heads/prog/p/t01"),
            Some(("p", "t01"))
        );
        assert_eq!(
            programme_branch("prog/follow-ups/t33-x"),
            Some(("follow-ups", "t33-x"))
        );
        assert_eq!(programme_branch("refs/heads/prog/a"), None);
        assert_eq!(programme_branch("refs/heads/prog/a/b/c"), None);
        assert_eq!(programme_branch("refs/heads/prog/A/t01"), None);
        assert_eq!(programme_branch("refs/heads/feat/x"), None);
        assert_eq!(programme_branch("refs/tags/prog/p/t01"), None);
    }

    #[test]
    fn relais_and_greenlift_are_one_repository_in_a_tickets_repos() {
        for listed in ["relais", "greenlift"] {
            let ticket = format!("+++\nstatus = \"open\"\nrepos = [\"{listed}\"]\n+++\n# T\n");
            for me in ["relais", "greenlift"] {
                assert!(
                    ticket_covers(&ticket, "t.md", &[me.to_string()]).is_ok(),
                    "{listed} {me}"
                );
            }
            assert!(ticket_covers(&ticket, "t.md", &["app".to_string()]).is_err());
        }
    }

    #[test]
    fn a_renamed_map_repository_is_looked_for_as_greenlift_first() {
        assert_eq!(directory_names("relais"), ["greenlift", "relais"]);
        assert_eq!(directory_names("greenlift"), ["greenlift", "relais"]);
        assert_eq!(directory_names("app"), ["app"]);
        assert!(!same_repository("app", "relais"));
    }

    #[test]
    fn a_path_is_quoted_only_when_the_shell_would_split_it() {
        assert_eq!(
            shell_word("docs/plans/2026-12-11-a.md"),
            "docs/plans/2026-12-11-a.md"
        );
        assert_eq!(shell_word("docs/plans/a b.md"), "'docs/plans/a b.md'");
        assert_eq!(shell_word("docs/plans/it's.md"), r"'docs/plans/it'\''s.md'");
    }

    fn spawn(program: &str, args: &[&str]) -> std::process::Child {
        std::process::Command::new(program)
            .args(args)
            .spawn()
            .expect("spawn")
    }

    #[cfg(unix)]
    #[test]
    fn a_child_still_running_at_the_deadline_is_a_miss() {
        let mut child = Reaped(spawn("sleep", &["5"]));
        let started = Instant::now();
        let deadline = started + Duration::from_millis(50);
        assert_eq!(wait_by(&mut child.0, deadline), None);
        assert!(started.elapsed() < Duration::from_secs(2));
    }

    #[cfg(unix)]
    #[test]
    fn a_child_that_already_exited_is_a_hit_even_past_the_deadline() {
        let mut child = Reaped(spawn("true", &[]));
        let patience = Instant::now() + Duration::from_secs(10);
        while child.0.try_wait().expect("try_wait").is_none() {
            assert!(Instant::now() < patience, "true did not exit");
            std::thread::sleep(Duration::from_millis(5));
        }
        let past = Instant::now()
            .checked_sub(Duration::from_secs(1))
            .unwrap_or_else(Instant::now);
        assert!(wait_by(&mut child.0, past).is_some_and(|s| s.success()));
    }

    /// A throwaway repository, removed on drop even when an assertion fails.
    struct TempRepo(std::path::PathBuf);

    impl Drop for TempRepo {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0); // test cleanup; the OS reclaims the temp dir
        }
    }

    fn temp_repo() -> TempRepo {
        let dir = std::env::temp_dir().join(format!(
            "greenbelay-map-git-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir); // absent on a first run
        std::fs::create_dir_all(&dir).unwrap();
        for args in [
            &["init", "-q"][..],
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "core.hooksPath=/dev/null",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "x",
            ][..],
        ] {
            let mut command = std::process::Command::new("git");
            // Under a git hook these aim git at the hooked repository.
            for variable in GIT_REPO_VARS {
                command.env_remove(variable);
            }
            let ok = command
                .arg("-C")
                .arg(&dir)
                .args(args)
                .status()
                .unwrap()
                .success();
            assert!(ok, "git required for the map_git test: {args:?}");
        }
        TempRepo(dir)
    }

    #[test]
    fn map_git_reads_with_time_left() {
        let repo = temp_repo();
        let dir = &repo.0;
        let live = Instant::now() + Duration::from_secs(10);
        let read = map_git(dir, &["rev-parse", "HEAD"], live);
        assert!(read.is_some_and(|s| s.trim().len() == 40 || s.trim().len() == 64));
    }

    #[test]
    fn map_git_spawns_only_with_time_left_and_scrubs_the_environment() {
        let calls = std::cell::Cell::new(0);
        let mut environment = std::collections::HashMap::new();
        let mut run = |deadline| {
            map_git_with(Path::new("."), &["rev-parse"], deadline, |command| {
                calls.set(calls.get() + 1);
                environment = command
                    .get_envs()
                    .map(|(name, value)| (name.to_owned(), value.map(|v| v.to_owned())))
                    .collect();
                Err(std::io::Error::other("recorded, never started"))
            })
        };
        let past = Instant::now()
            .checked_sub(Duration::from_secs(1))
            .unwrap_or_else(Instant::now);
        assert_eq!(run(past), None);
        assert_eq!(calls.get(), 0, "no spawn past the deadline");
        assert_eq!(run(Instant::now() + Duration::from_secs(10)), None);
        assert_eq!(calls.get(), 1, "one spawn with time left");
        // The two literals pin the list itself: dropping one from it fails here.
        for name in GIT_REPO_VARS
            .into_iter()
            .chain(["GIT_DIR", "GIT_WORK_TREE"])
        {
            assert_eq!(
                environment.get(std::ffi::OsStr::new(name)),
                Some(&None),
                "{name}"
            );
        }
        assert_eq!(
            environment.get(std::ffi::OsStr::new("GIT_TERMINAL_PROMPT")),
            Some(&Some("0".into()))
        );
    }

    const DATED: &str = "+++\nstatus = \"approved\"\napproved = \"2026-12-01\"\n+++\n# Map\n";

    fn status(text: &str) -> Result<String, String> {
        map_status(text, "map.md").map_err(|c| c.cause)
    }

    #[test]
    fn a_trailing_comment_is_not_part_of_a_ticket_value() {
        assert_eq!(strip_comment(r#"["a"]   # note"#), r#"["a"]   "#);
        assert_eq!(strip_comment(r#""a # b""#), r#""a # b""#);
        let ticket = "+++\nstatus = \"open\"  # still open\nrepos = [\"grh\", \"amont\"]   # amont: greengate's checkout\n+++\n# T\n";
        let names = vec!["amont".to_string()];
        assert_eq!(ticket_covers(ticket, "t.md", &names), Ok(()));
    }

    #[test]
    fn no_block_is_legacy() {
        assert_eq!(status("# Map\n"), Ok("legacy".to_string()));
        assert_eq!(status(""), Ok("legacy".to_string()));
    }

    #[test]
    fn standing_and_dated_approved_maps_read() {
        assert_eq!(
            status("+++\nstatus = \"standing\"\n+++\n"),
            Ok("standing".to_string())
        );
        assert_eq!(status(DATED), Ok("approved".to_string()));
    }

    #[test]
    fn an_approved_map_without_a_date_is_held() {
        let why = status("+++\nstatus = \"approved\"\n+++\n").unwrap_err();
        assert!(why.contains("date"), "{why}");
    }

    #[test]
    fn an_unknown_key_is_held() {
        let why = status("+++\nstatus = \"standing\"\nowner = \"x\"\n+++\n").unwrap_err();
        assert!(why.contains("unknown key `owner`"), "{why}");
    }

    #[test]
    fn an_unclosed_block_is_held() {
        let why = status("+++\nstatus = \"standing\"\n# Map\n").unwrap_err();
        assert!(why.contains("never closed"), "{why}");
    }

    #[test]
    fn a_crlf_block_reads() {
        let text = DATED.replace('\n', "\r\n");
        assert_eq!(status(&text), Ok("approved".to_string()));
        let proposed = "+++\r\nstatus = \"proposed\"\r\n+++\r\n";
        assert!(status(proposed).unwrap_err().contains("status `proposed`"));
    }

    #[test]
    fn a_bom_block_reads() {
        let text = format!("\u{feff}{DATED}");
        assert_eq!(status(&text), Ok("approved".to_string()));
    }

    #[test]
    fn a_block_that_does_not_start_on_the_first_line_is_held_not_legacy() {
        let why = status("\n+++\nstatus = \"proposed\"\n+++\n").unwrap_err();
        assert!(why.contains("first line"), "{why}");
    }

    #[test]
    fn a_pause_does_not_revoke_an_approval() {
        let text = "+++\nstatus = \"approved\"\napproved = \"2026-12-01\"\npause = { reason = \"r\", until = \"2026-12-31\" }\n+++\n";
        assert_eq!(status(text), Ok("approved".to_string()));
        let standing =
            "+++\nstatus = \"standing\"\npause = { reason = \"r\", until = \"p:s/t\" }\n+++\n";
        assert_eq!(status(standing), Ok("standing".to_string()));
    }

    #[test]
    fn array_items_the_subset_cannot_read_fail_closed() {
        assert_eq!(toml_strings(r#"["a]"]"#), None);
        assert_eq!(toml_strings(r#"["a,b"]"#), None);
        assert_eq!(toml_strings(r#"["a\"b"]"#), None);
        assert_eq!(toml_strings(r#"["a", "b"]"#), Some(vec!["a", "b"]));
    }

    #[test]
    fn a_multi_line_array_reads() {
        let ticket = "+++\nrepos = [\n  \"x\",  # first\n  \"app\",\n]\n+++\n";
        assert_eq!(ticket_covers(ticket, "t.md", &["app".to_string()]), Ok(()));
    }
}
