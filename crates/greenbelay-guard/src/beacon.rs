//! Beacons: a separate, redacted stream of what the guard did, spooled to a
//! local file for a sender to read later (ADR-0090).
//!
//! The journal stays on the machine and holds command excerpts. A beacon holds
//! none: a rule id, a verdict, the arm, the session id, the tool call's id
//! (fire only), the release and a hashed repository name. Nothing is written until the operator opts in, and
//! nothing here may change a verdict or fail the hook: every failure is a
//! dropped beacon, and this module writes to neither stdout nor stderr.
//!
//! ## Consent
//!
//! All of these hold, or no beacon is written and no spool I/O happens:
//! `GREENBELAY_BEACONS_ENDPOINT` is non-empty (Claude Code strips every
//! `OTEL_*` variable from a hook's environment, so the OTLP variables cannot
//! carry it), `GREENBELAY_BEACONS` is `on`, and nothing tightens it:
//! `OTEL_SDK_DISABLED=true`, an off value of `GREENBELAY_BEACONS`, or git
//! config `greenbelay.beacons` set to an off value. Any off value wins; no
//! file enables. The endpoint value is never written to the spool.
//!
//! ## The spool and the handoff to the sender
//!
//! `beacons.jsonl` sits beside `journal.log`: one JSON object per line, each
//! written whole with one `write_all` on an `O_APPEND` descriptor. A reader
//! skips a malformed or unterminated line.
//!
//! One advisory lock file, `beacons.lock`, serialises every writer: it is
//! taken without waiting (contention drops that beacon) before sizes are
//! checked, the file rotated, opened and appended, and the spool descriptor is
//! closed before the lock is released.
//!
//! The spool is a ring of generations that greenbelay alone prunes (blue-factory
//! t42, t43). Past 1 MiB the active file is renamed to `beacons.jsonl.1`, the
//! older `.1` to `.2`, and so on; the generation past [`GENERATIONS`] is
//! deleted. The bound is by size (1 MiB each, so at most 33 MiB on disk, about
//! three days of a busy machine), not by
//! age: a quiet machine keeps its beacons for as long as it stays quiet, and a
//! bound by age is a setting the operator asks for. A beacon is never dropped
//! for want of room, and nothing else reads or deletes a generation: a sender
//! (the collector's filelog receiver) only reads, `beacons.jsonl*`.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::journal::{self, Bucket};
use crate::{json, sha256};

/// The collector's OTLP endpoint. Non-empty is the first condition of consent.
pub const ENV_ENDPOINT: &str = crate::env_var!("BEACONS_ENDPOINT");
/// `on` is the operator's opt-in; an off value switches beacons off.
pub const ENV_OPT_IN: &str = crate::env_var!("BEACONS");
/// The OpenTelemetry switch; `true` tightens consent.
pub const ENV_OTEL_DISABLED: &str = "OTEL_SDK_DISABLED";
/// The git config key whose off value tightens consent.
pub const KEY_OFF: &str = crate::config_key!("beacons");

/// The active spool, beside `journal.log`.
pub const SPOOL_FILE: &str = "beacons.jsonl";
/// The lock every writer takes, around rotation and append.
pub const LOCK_FILE: &str = "beacons.lock";
/// How long a writer waits for the lock before it drops the beacon. A holder
/// keeps it for one rotate-and-append, so a wait turns a same-second collision
/// (t39: 15 of 9,318 firings) into a write; a stuck holder still drops it.
#[cfg(unix)]
pub(crate) const LOCK_WAIT: std::time::Duration = std::time::Duration::from_millis(200);
/// The newest rotated generation; older ones are `.2`, `.3`, ...
pub const ROTATED_FILE: &str = "beacons.jsonl.1";

const ROTATE_AT_BYTES: u64 = 1024 * 1024;
/// How many rotated generations the ring keeps beside the live file.
pub const GENERATIONS: usize = 32;
const MAX_FIRE_LINE_BYTES: usize = 4 * 1024;
const MAX_LOAD_LINE_BYTES: usize = 64 * 1024;

/// A lookup of one environment variable. Consent takes it as a parameter so a
/// unit test never mutates the process environment.
pub type Env<'a> = &'a dyn Fn(&str) -> Option<String>;

/// The process's own environment, for the hook.
pub fn process_env(key: &str) -> Option<String> {
    std::env::var(key).ok()
}

/// Whether beacons may be written, and if not, which condition says no.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Consent {
    NoEndpoint,
    NotOptedIn,
    /// An off switch: the variable or the git key that says so.
    OffBy(&'static str),
    /// `GREENBELAY_BEACONS` holds a value that is neither on nor off.
    Unrecognised(String),
    /// Everything holds. `endpoint_host` is what `doctor` may print of the
    /// endpoint: never the path, never credentials.
    On {
        endpoint_host: String,
    },
}

fn is_off_word(value: &str) -> bool {
    matches!(value, "0" | "off" | "false" | "no")
}

/// The pure decision. `git_says_off` runs only when every environment check
/// has passed, so a process that is off by the environment never reads git.
pub fn consent(env: Env, git_says_off: impl FnOnce() -> bool) -> Consent {
    let endpoint = env(ENV_ENDPOINT).unwrap_or_default();
    let endpoint = endpoint.trim();
    if endpoint.is_empty() {
        return Consent::NoEndpoint;
    }
    let lowered = |key: &str| env(key).map(|v| v.trim().to_ascii_lowercase());
    if lowered(ENV_OTEL_DISABLED).as_deref() == Some("true") {
        return Consent::OffBy(ENV_OTEL_DISABLED);
    }
    match lowered(ENV_OPT_IN).as_deref() {
        None | Some("") => return Consent::NotOptedIn,
        Some("on") => {}
        Some(value) if is_off_word(value) => return Consent::OffBy(ENV_OPT_IN),
        Some(_) => {
            return Consent::Unrecognised(env(ENV_OPT_IN).unwrap_or_default().trim().to_string())
        }
    }
    if git_says_off() {
        return Consent::OffBy(KEY_OFF);
    }
    Consent::On {
        endpoint_host: host_of(endpoint),
    }
}

/// The host (and port) of an endpoint URL, without scheme, credentials or path.
fn host_of(endpoint: &str) -> String {
    let rest = endpoint
        .split_once("://")
        .map_or(endpoint, |(_, rest)| rest);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    authority.rsplit('@').next().unwrap_or_default().to_string()
}

/// Whether git config tightens consent. `gitconfig` reads each scope once per
/// process, so this costs no more than the first call.
pub fn git_says_off() -> bool {
    crate::gitconfig::values(KEY_OFF)
        .iter()
        .any(|value| is_off_word(&value.trim().to_ascii_lowercase()))
}

/// [`consent`] against the process's environment and the machine's git config.
pub fn consent_now() -> Consent {
    consent(&process_env, git_says_off)
}

/// What a fire beacon says the rule decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    Warn,
    Block,
}

impl Verdict {
    /// The beacon verdict of a journal bucket.
    pub fn of(bucket: Bucket) -> Verdict {
        match bucket {
            Bucket::Denied => Verdict::Block,
            Bucket::Advised => Verdict::Warn,
            Bucket::Watched | Bucket::Unconfirmed => Verdict::Pass,
        }
    }

    /// The beacon verdict of a journal record: its bucket's, or `warn` for a
    /// correction that is a firing's only record (`fixed`, `fix-dropped`: the
    /// enum is the receiver's contract, so no new value). `None` for notes,
    /// `would-fix` and `fix-failed` included: each sits beside a record that
    /// emits on its own.
    pub fn of_record(stance: &str, outcome: &str) -> Option<Verdict> {
        match Bucket::of(stance, outcome) {
            Some(bucket) => Some(Verdict::of(bucket)),
            None => match journal::FixNote::of(outcome) {
                Some(journal::FixNote::Fixed | journal::FixNote::Dropped) => Some(Verdict::Warn),
                Some(journal::FixNote::WouldFix | journal::FixNote::Failed) | None => None,
            },
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Verdict::Pass => "pass",
            Verdict::Warn => "warn",
            Verdict::Block => "block",
        }
    }
}

/// Why a beacon was not written. Never shown to the hook: it only keeps the
/// writing steps honest about what failed.
#[derive(Debug, PartialEq, Eq)]
pub enum Dropped {
    /// Another writer held the lock.
    Contended,
    /// The line is over its size cap.
    TooLong,
    /// Not on this platform.
    Unsupported,
    Io(String),
}

impl Dropped {
    fn io(error: &std::io::Error) -> Dropped {
        Dropped::Io(error.to_string())
    }
}

/// The ring's two bounds, parameters so a unit test needs no megabytes.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub rotate_at_bytes: u64,
    pub generations: usize,
}

pub const LIMITS: Limits = Limits {
    rotate_at_bytes: ROTATE_AT_BYTES,
    generations: GENERATIONS,
};

/// The path of rotated generation `n` (1 is the newest).
pub fn generation_path(dir: &Path, n: usize) -> PathBuf {
    dir.join(format!("{SPOOL_FILE}.{n}"))
}

fn file_len(path: &Path) -> u64 {
    fs::symlink_metadata(path).map_or(0, |meta| meta.len())
}

/// Rotate the ring: delete the oldest generation, shift each one up, and move
/// the live file to `.1`. Oldest first, so no step replaces a file that is
/// still wanted; a failure part way leaves every beacon in some file, and the
/// next rotation retries (the disk ceiling holds only while rotation succeeds).
fn rotate(dir: &Path, generations: usize) -> std::io::Result<()> {
    let oldest = generation_path(dir, generations);
    if oldest.symlink_metadata().is_ok() {
        fs::remove_file(&oldest)?;
    }
    for n in (1..generations).rev() {
        let from = generation_path(dir, n);
        if from.symlink_metadata().is_ok() {
            fs::rename(&from, generation_path(dir, n + 1))?;
        }
    }
    fs::rename(dir.join(SPOOL_FILE), generation_path(dir, 1))
}

/// Open the spool to append, creating it 0600. A symlink where the spool
/// should be is refused: the directory is the user's own 0700, so the only
/// one who could plant it is the user, and `O_NOFOLLOW` is a different value
/// on each platform (a constant per `target_os`, or a dependency, for no more).
#[cfg(unix)]
fn open_spool_for_append(path: &Path) -> std::io::Result<fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    if fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink()) {
        return Err(std::io::Error::other("the spool path is a symlink"));
    }
    fs::OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(path)
}

/// The spool lock, released by name when it goes out of scope: closing the
/// file would too, but a lock lives as long as any duplicate of the descriptor,
/// and a thread that forks meanwhile holds one until its exec.
#[cfg(unix)]
struct SpoolLock(fs::File);

#[cfg(unix)]
impl Drop for SpoolLock {
    fn drop(&mut self) {
        let _ = crate::lock::unlock(&self.0); // a failed unlock is still released by the close that follows
    }
}

/// Whether the spool is empty or its last line is complete. A short write
/// leaves an unterminated line, and the next beacon must not join it.
#[cfg(unix)]
fn ends_on_a_line_break(path: &Path) -> bool {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut file) = fs::File::open(path) else {
        return true;
    };
    if file.metadata().map_or(0, |meta| meta.len()) == 0 || file.seek(SeekFrom::End(-1)).is_err() {
        return true;
    }
    let mut last = [0u8; 1];
    file.read_exact(&mut last).is_ok_and(|()| last[0] == b'\n')
}

/// Append one line to the spool under the lock, rotating first when due.
#[cfg(unix)]
pub fn append_line(dir: &Path, line: &str, limits: Limits) -> Result<(), Dropped> {
    append_line_within(dir, line, limits, LOCK_WAIT)
}

/// [`append_line`] with the lock wait a parameter, so a test needs no 200 ms.
#[cfg(unix)]
fn append_line_within(
    dir: &Path,
    line: &str,
    limits: Limits,
    lock_wait: std::time::Duration,
) -> Result<(), Dropped> {
    fs::create_dir_all(dir).map_err(|e| Dropped::io(&e))?;
    journal::private(dir, 0o700);
    // The lock file is chmod-ed and opened by `lock::open`, which follows a
    // symlink: refuse one here, as for the spool.
    if fs::symlink_metadata(dir.join(LOCK_FILE)).is_ok_and(|meta| meta.file_type().is_symlink()) {
        return Err(Dropped::Io("the lock path is a symlink".to_string()));
    }
    let held =
        crate::lock::lock_within(&dir.join(LOCK_FILE), lock_wait).map_err(|e| Dropped::io(&e))?;
    let Some(held) = held else {
        return Err(Dropped::Contended);
    };
    let _lock = SpoolLock(held);
    let spool = dir.join(SPOOL_FILE);
    if file_len(&spool) > limits.rotate_at_bytes {
        rotate(dir, limits.generations).map_err(|e| Dropped::io(&e))?;
    }
    let text = if ends_on_a_line_break(&spool) {
        line.to_string()
    } else {
        format!("\n{line}")
    };
    let mut file = open_spool_for_append(&spool).map_err(|e| Dropped::io(&e))?;
    file.write_all(text.as_bytes()).map_err(|e| Dropped::io(&e))
}

#[cfg(not(unix))]
pub fn append_line(_dir: &Path, _line: &str, _limits: Limits) -> Result<(), Dropped> {
    Err(Dropped::Unsupported)
}

static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A UUID v4: 16 bytes from `/dev/urandom`, else a digest of the pid, the
/// nanosecond clock and a counter.
pub fn event_id() -> String {
    let mut bytes = [0u8; 16];
    let from_system = {
        use std::io::Read;
        fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut bytes))
    };
    if from_system.is_err() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let count = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let digest = sha256::sha256(format!("{}:{nanos}:{count}", std::process::id()).as_bytes());
        bytes.copy_from_slice(&digest[..16]);
    }
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex = sha256::hex(&bytes);
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

/// `YYYY-MM-DDTHH:MM:SSZ` for epoch seconds.
pub fn rfc3339(epoch_seconds: u64) -> String {
    let days = i64::try_from(epoch_seconds / 86_400).unwrap_or(0);
    let (year, month, day) = crate::civil::civil_from_days(days);
    let rest = epoch_seconds % 86_400;
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

fn now_seconds() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// `sha256:<hex of the repository name>`.
pub fn repo_hash(repo: &str) -> String {
    format!("sha256:{}", sha256::hex(&sha256::sha256(repo.as_bytes())))
}

const MAX_TOOL_USE_ID_BYTES: usize = 128;

fn is_valid_tool_use_id(id: &str) -> bool {
    (1..=MAX_TOOL_USE_ID_BYTES).contains(&id.len())
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

thread_local! {
    static CURRENT_TOOL_USE_ID: std::cell::RefCell<Option<String>> =
        const { std::cell::RefCell::new(None) };
}

/// The tool call a hook is deciding, for the fire beacons recorded meanwhile.
/// Dropping it restores the previous call's id (none at the top level), on
/// every exit path including an unwinding panic.
#[must_use = "the scope ends when the guard drops; bind it to a named variable"]
pub struct CallScope {
    previous: Option<String>,
}

impl CallScope {
    /// Enter a call. An id that is not 1 to 128 bytes of `[A-Za-z0-9_-]`
    /// enters with no id, so the beacon carries `null`.
    pub fn enter(tool_use_id: Option<&str>) -> CallScope {
        let id = tool_use_id
            .filter(|id| is_valid_tool_use_id(id))
            .map(str::to_string);
        let previous = CURRENT_TOOL_USE_ID.with(|cell| cell.replace(id));
        CallScope { previous }
    }
}

impl Drop for CallScope {
    fn drop(&mut self) {
        let previous = self.previous.take();
        let _ = CURRENT_TOOL_USE_ID.try_with(|cell| cell.replace(previous)); // AccessError only in thread-local teardown, where a panic would abort the hook: skipping the restore is the safe outcome
    }
}

/// The id of the call being decided on this thread, when it has a valid one.
pub(crate) fn current_tool_use_id() -> Option<String> {
    CURRENT_TOOL_USE_ID.with(|cell| cell.borrow().clone())
}

/// What every beacon carries.
struct Common<'a> {
    event: &'static str,
    event_id: &'a str,
    occurred_at: &'a str,
    session: &'a str,
    tool_use_id: Option<&'a str>,
    arm: &'a str,
    repo: &'a str,
    dedup_key: &'a str,
}

fn common_fields(common: &Common) -> Vec<String> {
    // Validated here too, so `fire_line`'s public path cannot write an id the
    // scope would have refused.
    let tool_use_id = common
        .tool_use_id
        .filter(|id| is_valid_tool_use_id(id))
        .map_or_else(
            || "\"tool_use_id\":null".to_string(),
            |id| json::string_field("tool_use_id", id),
        );
    vec![
        json::string_field("event", common.event),
        json::string_field("event_id", common.event_id),
        json::string_field("occurred_at", common.occurred_at),
        json::string_field("session_id", common.session),
        tool_use_id,
        json::string_field("tool", crate::names::RECORD_TOOL),
        json::string_field("arm", common.arm),
        json::string_field("repo", &repo_hash(common.repo)),
        json::string_field("dedup_key", common.dedup_key),
    ]
}

/// One `harness.fire` line, newline included. Pure.
pub fn fire_line(
    entry: &journal::Entry,
    verdict: Verdict,
    arm: &str,
    event_id: &str,
    occurred_at: &str,
    tool_use_id: Option<&str>,
) -> String {
    let dedup_key = format!("{}:{}:{event_id}", entry.session, entry.rule);
    let mut fields = common_fields(&Common {
        event: "harness.fire",
        event_id,
        occurred_at,
        session: entry.session,
        tool_use_id,
        arm,
        repo: entry.repo,
        dedup_key: &dedup_key,
    });
    fields.push(json::string_field("rule", entry.rule));
    fields.push(json::string_field("verdict", verdict.as_str()));
    format!("{}\n", json::object(&fields))
}

/// Spool one `harness.fire` for a journal record, when the record is a firing
/// (`Verdict::of_record` is `Some`) and the operator consented. Notes emit nothing.
pub fn fire(dir: &Path, env: Env, entry: &journal::Entry) {
    let Some(verdict) = Verdict::of_record(entry.stance, entry.outcome) else {
        return;
    };
    if entry.session.is_empty() || entry.rule.is_empty() {
        return;
    }
    if !matches!(consent(env, git_says_off), Consent::On { .. }) {
        return;
    }
    let line = fire_line(
        entry,
        verdict,
        journal::Arm::of_part(entry.rule).name(),
        &event_id(),
        &rfc3339(now_seconds()),
        current_tool_use_id().as_deref(),
    );
    if line.len() > MAX_FIRE_LINE_BYTES {
        return;
    }
    let _ = append_line(dir, &line, LIMITS); // a dropped beacon never fails the hook
}

/// The release's identity and this machine's stances.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inventory {
    pub rules_sha: String,
    /// Rule id to this machine's resolved stance.
    pub rules: BTreeMap<String, String>,
}

/// Every part that can produce a classified firing, once, with its shipped
/// default stance: the table's rules, `work-owner` (dispatched on its own) and
/// the assertions.
fn shipped(table: &[crate::rules::Rule]) -> BTreeMap<&'static str, &'static str> {
    let mut parts = BTreeMap::new();
    for rule in table.iter().chain([&crate::rules::work_owner::RULE]) {
        parts.insert(rule.id, rule.default_stance.as_str());
    }
    for assertion in crate::assertions::ASSERTIONS {
        parts.insert(assertion.id, assertion.default_stance.as_str());
    }
    parts
}

/// `sha256:` of the shipped inventory sorted by id, each `id=default-stance\n`.
/// The release's identity: local stances do not move it.
pub fn rules_sha(table: &[crate::rules::Rule]) -> String {
    let parts: Vec<(&str, &str)> = shipped(table).into_iter().collect();
    rules_sha_of(&parts)
}

/// The text `rules_sha` hashes: the pairs ordered bytewise by id, each
/// `id=default-stance\n`. Pure.
pub fn rules_sha_text(parts: &[(&str, &str)]) -> String {
    let mut ordered = parts.to_vec();
    ordered.sort_by(|left, right| left.0.as_bytes().cmp(right.0.as_bytes()));
    ordered
        .iter()
        .map(|(id, stance)| format!("{id}={stance}\n"))
        .collect()
}

/// `sha256:` of `rules_sha_text` over (id, default stance) pairs. Pure.
pub fn rules_sha_of(parts: &[(&str, &str)]) -> String {
    let text = rules_sha_text(parts);
    format!("sha256:{}", sha256::hex(&sha256::sha256(text.as_bytes())))
}

impl Inventory {
    /// Resolve every part's stance on this machine. Reads git config, so the
    /// caller runs it only after consent.
    pub fn collect(table: &[crate::rules::Rule]) -> Inventory {
        let mut rules = BTreeMap::new();
        for rule in table.iter().chain([&crate::rules::work_owner::RULE]) {
            rules.insert(
                rule.id.to_string(),
                crate::stance::resolve(rule).as_str().to_string(),
            );
        }
        for assertion in crate::assertions::ASSERTIONS {
            rules.insert(
                assertion.id.to_string(),
                crate::stance::resolve_assertion(assertion)
                    .as_str()
                    .to_string(),
            );
        }
        Inventory {
            rules_sha: rules_sha(table),
            rules,
        }
    }
}

/// What a `harness.load` is about.
pub struct LoadFacts<'a> {
    pub session: &'a str,
    pub repo: &'a str,
    pub version: &'a str,
}

/// The salt that names this install, beside the spool.
pub const SALT_FILE: &str = "machine.salt";
const SALT_BYTES: usize = 32;

/// `sha256:` of the install's salt (ADR-0090, governance-contract
/// `SEMANTICS.md#machine`). The salt is 32 random bytes made once, on first
/// use after consent, and kept in `dir`; deleting it makes a new identity.
/// Never derived from a hostname, a username or a hardware id. `None` when
/// the salt cannot be read or made (a symlink, a wrong size, no randomness,
/// no write access): the load is then spooled without `machine`, and a salt
/// that is in the way is never overwritten.
#[cfg(unix)]
pub fn machine_id(dir: &Path) -> Option<String> {
    machine_id_from(dir, |bytes| {
        use std::io::Read;
        // Fails closed: no clock or pid fallback, unlike `event_id`.
        fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(bytes))
    })
}

/// [`machine_id`] with the byte source as a parameter, so a test can fail it.
#[cfg(unix)]
#[doc(hidden)]
pub fn machine_id_from(
    dir: &Path,
    random: impl FnOnce(&mut [u8]) -> std::io::Result<()>,
) -> Option<String> {
    use std::io::Read;
    use std::os::unix::fs::OpenOptionsExt;
    let path = dir.join(SALT_FILE);
    let read = || -> Option<Vec<u8>> {
        // A regular file only: a symlink is never followed, and a FIFO or a
        // device would block the hook on open.
        if !fs::symlink_metadata(&path).ok()?.file_type().is_file() {
            return None;
        }
        let mut bytes = Vec::new();
        fs::File::open(&path)
            .ok()?
            .take(SALT_BYTES as u64 + 1)
            .read_to_end(&mut bytes)
            .ok()?;
        (bytes.len() == SALT_BYTES).then_some(bytes)
    };
    if fs::symlink_metadata(&path).is_err() {
        let mut fresh = [0u8; SALT_BYTES];
        random(&mut fresh).ok()?;
        fs::create_dir_all(dir).ok()?;
        journal::private(dir, 0o700);
        // Written whole to a private temp file, then linked into place: a
        // reader, a racing session or a crash never sees a partial salt, and
        // the loser of a race (EEXIST) reads the winner's file.
        let temp = dir.join(format!("{SALT_FILE}.{}.tmp", event_id()));
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&temp)
            .ok()?;
        let written = file.write_all(&fresh).and_then(|()| file.sync_all());
        drop(file);
        let linked = written.and_then(|()| fs::hard_link(&temp, &path));
        let _ = fs::remove_file(&temp); // best effort: the link, if made, stands alone
        match linked {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(_) => return None,
        }
    }
    Some(format!("sha256:{}", sha256::hex(&sha256::sha256(&read()?))))
}

/// Always `None` off unix: there is no private state file to rely on.
#[cfg(not(unix))]
pub fn machine_id(_dir: &Path) -> Option<String> {
    None
}

/// One `harness.load` line, newline included. Pure.
pub fn load_line(
    facts: &LoadFacts,
    machine: Option<&str>,
    inventory: &Inventory,
    event_id: &str,
    occurred_at: &str,
) -> String {
    let dedup_key = format!("{}:{}:load", facts.session, crate::names::RECORD_TOOL);
    let mut fields = common_fields(&Common {
        event: "harness.load",
        event_id,
        occurred_at,
        session: facts.session,
        tool_use_id: None,
        arm: journal::Arm::Live.name(),
        repo: facts.repo,
        dedup_key: &dedup_key,
    });
    fields.push(json::string_array_field(
        "parts",
        &[crate::names::RECORD_TOOL.to_string()],
    ));
    fields.push(json::string_field("version", facts.version));
    fields.push(json::string_field("rules_sha", &inventory.rules_sha));
    if let Some(machine) = machine {
        fields.push(json::string_field("machine", machine));
    }
    let rules: Vec<String> = inventory
        .rules
        .iter()
        .map(|(id, stance)| json::string_field(id, stance))
        .collect();
    fields.push(format!("\"rules\":{}", json::object(&rules)));
    format!("{}\n", json::object(&fields))
}

/// Spool one `harness.load`. `inventory` runs only after consent holds, so a
/// session without consent resolves no stance for it.
pub fn load(dir: &Path, env: Env, facts: &LoadFacts, inventory: impl FnOnce() -> Inventory) {
    if env(journal::ENV_PROBE).is_some() || facts.session.is_empty() {
        return;
    }
    if !matches!(consent(env, git_says_off), Consent::On { .. }) {
        return;
    }
    let machine = machine_id(dir);
    let line = load_line(
        facts,
        machine.as_deref(),
        &inventory(),
        &event_id(),
        &rfc3339(now_seconds()),
    );
    if line.len() > MAX_LOAD_LINE_BYTES {
        return;
    }
    let _ = append_line(dir, &line, LIMITS); // a dropped beacon never fails the hook
}

/// What `doctor` can say about the spool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpoolState {
    Writable {
        path: PathBuf,
        lines: usize,
        last_write: Option<u64>,
        /// Rotated generations present, and the seconds since the oldest was
        /// last written (it was closed at its rotation).
        generations: usize,
        oldest_age: Option<u64>,
    },
    Unwritable {
        path: PathBuf,
        reason: String,
    },
}

/// The state of the spool in `dir`. It creates nothing: a spool that does not
/// exist yet is writable with no lines, and only a path that is in the way, or
/// a spool that cannot be opened to append, is not.
pub fn spool_state(dir: &Path) -> SpoolState {
    let path = dir.join(SPOOL_FILE);
    let unwritable = |reason: String| SpoolState::Unwritable {
        path: path.clone(),
        reason,
    };
    if dir.exists() && !dir.is_dir() {
        return unwritable("the data directory path is not a directory".to_string());
    }
    if path
        .symlink_metadata()
        .is_ok_and(|meta| meta.file_type().is_symlink())
    {
        return unwritable("the spool path is a symlink".to_string());
    }
    if path.symlink_metadata().is_ok() {
        if let Err(error) = fs::OpenOptions::new().append(true).open(&path) {
            return unwritable(error.to_string());
        }
    }
    let lines = fs::read(&path).map_or(0, |bytes| bytes.iter().filter(|b| **b == b'\n').count());
    let last_write = fs::metadata(&path)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|elapsed| elapsed.as_secs());
    let present: Vec<usize> = (1..=LIMITS.generations)
        .filter(|n| generation_path(dir, *n).symlink_metadata().is_ok())
        .collect();
    let now = std::time::SystemTime::now();
    let oldest_age = present.last().and_then(|n| {
        fs::metadata(generation_path(dir, *n))
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|time| now.duration_since(time).ok())
            .map(|age| age.as_secs())
    });
    SpoolState::Writable {
        path,
        lines,
        last_write,
        generations: present.len(),
        oldest_age,
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn env_of<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |key| {
            pairs
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| (*v).to_string())
        }
    }

    fn scratch(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("greenbelay-beacon-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir); // scratch cleanup; absent is the normal case
        fs::create_dir_all(&dir).expect("scratch dir");
        dir
    }

    #[test]
    fn host_drops_scheme_credentials_and_path() {
        assert_eq!(
            host_of("https://u:p@collector.example:4318/v1/x"),
            "collector.example:4318"
        );
        assert_eq!(host_of("collector.example"), "collector.example");
    }

    #[test]
    fn a_thousand_event_ids_are_distinct_uuids() {
        let ids: std::collections::BTreeSet<String> = (0..1000).map(|_| event_id()).collect();
        assert_eq!(ids.len(), 1000);
        for id in &ids {
            assert_eq!(id.len(), 36, "{id}");
            assert_eq!(id.as_bytes()[14], b'4', "{id}");
            assert!(
                matches!(id.as_bytes()[19], b'8' | b'9' | b'a' | b'b'),
                "{id}"
            );
        }
    }

    #[test]
    fn rfc3339_formats_a_known_instant() {
        assert_eq!(rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339(1_700_000_000), "2023-11-14T22:13:20Z");
    }

    #[test]
    fn git_is_not_read_when_the_environment_already_says_no() {
        let none = env_of(&[]);
        let verdict = consent(&none, || panic!("git read without an endpoint"));
        assert_eq!(verdict, Consent::NoEndpoint);
        let env = env_of(&[(ENV_ENDPOINT, "http://x"), (ENV_OPT_IN, "off")]);
        assert_eq!(
            consent(&env, || panic!("git read after an off switch")),
            Consent::OffBy(ENV_OPT_IN)
        );
    }

    #[test]
    fn rotation_shifts_the_ring_and_deletes_only_past_the_last_generation() {
        let dir = scratch("rotate");
        let limits = Limits {
            rotate_at_bytes: 50,
            generations: 2,
        };
        let line = |c: char| format!("{}\n", c.to_string().repeat(30));
        // Two lines pass 50 bytes; the third append rotates first.
        for c in ['a', 'b', 'c'] {
            append_line(&dir, &line(c), limits).unwrap();
        }
        assert_eq!(
            fs::read_to_string(generation_path(&dir, 1)).unwrap(),
            line('a') + &line('b')
        );
        assert_eq!(fs::read_to_string(dir.join(SPOOL_FILE)).unwrap(), line('c'));
        for c in ['d', 'e', 'f'] {
            append_line(&dir, &line(c), limits).unwrap();
        }
        assert_eq!(
            fs::read_to_string(generation_path(&dir, 1)).unwrap(),
            line('c') + &line('d')
        );
        assert_eq!(
            fs::read_to_string(generation_path(&dir, 2)).unwrap(),
            line('a') + &line('b')
        );
        for c in ['g', 'h', 'i'] {
            append_line(&dir, &line(c), limits).unwrap();
        }
        assert_eq!(
            fs::read_to_string(generation_path(&dir, 2)).unwrap(),
            line('e') + &line('f')
        );
        assert!(!generation_path(&dir, 3).exists(), "the ring is bounded");
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn a_full_ring_never_drops_a_beacon() {
        let dir = scratch("never-full");
        let limits = Limits {
            rotate_at_bytes: 10,
            generations: 2,
        };
        for _ in 0..50 {
            assert_eq!(append_line(&dir, "0123456789ab\n", limits), Ok(()));
        }
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn doctor_counts_generations_and_the_age_of_the_oldest() {
        let dir = scratch("ring-state");
        assert!(matches!(
            spool_state(&dir),
            SpoolState::Writable {
                generations: 0,
                oldest_age: None,
                ..
            }
        ));
        fs::write(dir.join(SPOOL_FILE), "x\n").unwrap();
        fs::write(generation_path(&dir, 1), "x\n").unwrap();
        fs::write(generation_path(&dir, 2), "x\n").unwrap();
        match spool_state(&dir) {
            SpoolState::Writable {
                generations,
                oldest_age,
                ..
            } => {
                assert_eq!(generations, 2);
                assert!(oldest_age.is_some_and(|age| age < 60));
            }
            other => panic!("{other:?}"),
        }
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn a_held_lock_drops_the_beacon_and_a_released_one_does_not() {
        let dir = scratch("lock");
        // Calls `append_line_within`, not `append_line`: no test times the real
        // `LOCK_WAIT` any more (plan t84, a deliberate trade).
        let lock = crate::lock::lock_within(&dir.join(LOCK_FILE), std::time::Duration::ZERO)
            .unwrap()
            .expect("the lock is free");
        let short = std::time::Duration::from_millis(60);
        assert_eq!(
            append_line_within(&dir, "x\n", LIMITS, short),
            Err(Dropped::Contended)
        );
        assert!(!dir.join(SPOOL_FILE).exists());
        crate::lock::unlock(&lock).unwrap();
        drop(lock);
        let long = std::time::Duration::from_secs(30);
        assert_eq!(append_line_within(&dir, "x\n", LIMITS, long), Ok(()));
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn a_lock_released_within_the_wait_still_writes_the_beacon() {
        let dir = scratch("lock-wait");
        let lock = crate::lock::lock_within(&dir.join(LOCK_FILE), std::time::Duration::ZERO)
            .unwrap()
            .expect("the lock is free");
        // The holder releases on a signal, not after a timed sleep, and the
        // writer's wait is far longer than any scheduling delay: the test
        // does not depend on how the runner schedules sleeps.
        let (release, released) = std::sync::mpsc::channel::<()>();
        let holder = std::thread::spawn(move || {
            released.recv().unwrap();
            crate::lock::unlock(&lock).unwrap();
        });
        let writer = {
            let dir = dir.clone();
            std::thread::spawn(move || {
                append_line_within(&dir, "x\n", LIMITS, std::time::Duration::from_secs(30))
            })
        };
        // The writer is blocked on the held lock until the signal arrives.
        std::thread::sleep(std::time::Duration::from_millis(50));
        assert!(!writer.is_finished());
        release.send(()).unwrap();
        assert_eq!(writer.join().unwrap(), Ok(()));
        holder.join().unwrap();
        assert_eq!(fs::read_to_string(dir.join(SPOOL_FILE)).unwrap(), "x\n");
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn a_torn_last_line_is_closed_before_the_next_beacon() {
        let dir = scratch("torn");
        fs::write(dir.join(SPOOL_FILE), "{\"event\":\"cut").unwrap();
        append_line(&dir, "{\"event\":\"whole\"}\n", LIMITS).unwrap();
        let text = fs::read_to_string(dir.join(SPOOL_FILE)).unwrap();
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines, ["{\"event\":\"cut", "{\"event\":\"whole\"}"]);
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn the_spool_and_lock_are_private_and_refuse_a_symlink() {
        use std::os::unix::fs::PermissionsExt;
        let dir = scratch("mode");
        append_line(&dir, "x\n", LIMITS).unwrap();
        for name in [SPOOL_FILE, LOCK_FILE] {
            let mode = fs::metadata(dir.join(name)).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600, "{name}");
        }
        let elsewhere = dir.join("elsewhere");
        fs::write(&elsewhere, "").unwrap();
        fs::remove_file(dir.join(SPOOL_FILE)).unwrap();
        std::os::unix::fs::symlink(&elsewhere, dir.join(SPOOL_FILE)).unwrap();
        assert!(matches!(
            append_line(&dir, "x\n", LIMITS),
            Err(Dropped::Io(_))
        ));
        assert_eq!(fs::read_to_string(&elsewhere).unwrap(), "");
        assert!(matches!(spool_state(&dir), SpoolState::Unwritable { .. }));
        fs::remove_file(dir.join(SPOOL_FILE)).unwrap();
        fs::remove_file(dir.join(LOCK_FILE)).unwrap();
        std::os::unix::fs::symlink(&elsewhere, dir.join(LOCK_FILE)).unwrap();
        assert!(matches!(
            append_line(&dir, "x\n", LIMITS),
            Err(Dropped::Io(_))
        ));
        assert_eq!(
            fs::metadata(&elsewhere).unwrap().len(),
            0,
            "a symlinked lock is not written through"
        );
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn a_scope_carries_a_valid_id_and_restores_none_on_drop() {
        assert_eq!(current_tool_use_id(), None);
        {
            let _scope = CallScope::enter(Some("toolu_01-ab"));
            assert_eq!(current_tool_use_id().as_deref(), Some("toolu_01-ab"));
        }
        assert_eq!(current_tool_use_id(), None);
    }

    #[test]
    fn the_id_is_one_to_128_bytes_of_a_safe_charset() {
        let longest = "a".repeat(128);
        let too_long = "a".repeat(129);
        for (id, valid) in [
            (longest.as_str(), true),
            (too_long.as_str(), false),
            ("", false),
            ("has space", false),
            ("quote\"id", false),
            ("new\nline", false),
            ("snow\u{2603}", false),
        ] {
            let _scope = CallScope::enter(Some(id));
            assert_eq!(current_tool_use_id().is_some(), valid, "{id:?}");
        }
    }

    #[test]
    fn a_nested_scope_restores_the_outer_id_even_when_the_inner_one_is_invalid() {
        let _outer = CallScope::enter(Some("outer"));
        {
            let _inner = CallScope::enter(Some("bad id"));
            assert_eq!(current_tool_use_id(), None);
        }
        assert_eq!(current_tool_use_id().as_deref(), Some("outer"));
        {
            let _inner = CallScope::enter(Some("inner"));
            assert_eq!(current_tool_use_id().as_deref(), Some("inner"));
        }
        assert_eq!(current_tool_use_id().as_deref(), Some("outer"));
    }

    #[test]
    fn a_panic_clears_the_scope_when_it_unwinds() {
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _scope = CallScope::enter(Some("doomed"));
            panic!("the hook panicked");
        }));
        assert!(caught.is_err());
        assert_eq!(current_tool_use_id(), None);
    }

    #[test]
    fn fire_line_writes_null_for_an_id_the_scope_would_refuse() {
        let entry = journal::Entry {
            rule: "pipe-to-tail",
            stance: "deny",
            outcome: "denied",
            session: "s",
            repo: "r",
            mode: "default",
            excerpt: "",
        };
        let id = "x".repeat(129);
        for (given, written) in [
            (Some("toolu_1"), "\"tool_use_id\":\"toolu_1\""),
            (Some("bad\"id"), "\"tool_use_id\":null"),
            (Some(id.as_str()), "\"tool_use_id\":null"),
            (None, "\"tool_use_id\":null"),
        ] {
            let line = fire_line(&entry, Verdict::Block, "live", "e", "t", given);
            assert!(line.contains(written), "{given:?}: {line}");
        }
    }
}
