//! The record of what the guard saw.
//!
//! Modelled on amont's `bypass` store, including its central rule: **this
//! module only counts. Nothing in it may participate in a decision.** The
//! stance gates a command; the journal informs a human. A wrong read here
//! miscounts, and it must never be able to do worse than that.
//!
//! ## Not in `.git/`
//!
//! `bypass` lives in the common git dir because "how often does this repository
//! dodge its gate" is a question about a repository. This hook fires wherever
//! Claude Code is working, including outside any repository at all, and the
//! question it answers — "does this rule misfire?" — is about the *rule*. So
//! one file per machine, next to the settings that installed it.
//!
//! ## One write per record
//!
//! Several sessions and their subagents run at once. Each record is built
//! whole and written with a single `write_all` to an append-mode handle, and
//! capped so that write stays small enough to interleave atomically in
//! practice. A torn line is dropped on read, exactly as `bypass::event` does —
//! the failure mode is a lost record, never a corrupt count.
//!
//! ## Commands carry secrets
//!
//! Measured across the real corpus: 283 `TOKEN|SECRET|KEY=` assignments, 17
//! `https://user:pass@` URLs, and literal `ghp_`/`--password` values. This file
//! persists command text, so redaction is not optional, and the byte cap is a
//! second line of defence for the shapes nobody anticipated.
//!
//! Never pushed, never transmitted: the journal stays on the machine. A
//! separate, redacted beacon stream (`beacon.rs`) exists, off until opted in.

use std::fs;
use std::io::Write;
use std::path::PathBuf;

use crate::ui;

/// First line of the journal. A future format bumps this, and an older reader
/// sees an empty journal rather than misreading one.
pub const FORMAT: &str = crate::names::JOURNAL_HEADER;

/// A record must fit in one small write. The excerpt is what gives, because
/// commands do not fit anyway: measured p50 240 bytes, p95 1,777, max 13 KB.
const MAX_RECORD: usize = 512;
const MAX_EXCERPT: usize = 200;

/// Rotate past this. Roughly the same budget `bypass` uses.
const MAX_BYTES: u64 = 256 * 1024;

/// How many rotated generations are kept (`journal.log.1` … `.10`).
const GENERATIONS: u32 = 10;

pub fn dir() -> Option<PathBuf> {
    crate::settings::data_dir()
}

/// Open an existing journal file for appending; never creates one. Creating
/// it is [`create_with_header`]'s job, so a writer that raced a rotation finds
/// no file and goes back through the header path instead of creating one
/// without a header. [`private`] is what widens nothing and narrows an old
/// journal in place.
fn open_private(path: &std::path::Path) -> Option<fs::File> {
    let f = fs::OpenOptions::new().append(true).open(path).ok()?;
    // An older amont-agent created this file at 0644 under the default
    // umask, and it is still holding the command text it wrote then. Narrow
    // it once, here, rather than leaving the upgrade to a release note
    // nobody reads.
    private(path, 0o600);
    Some(f)
}

/// Narrow `path` to `mode` when it is wider than that. Never widens, and
/// never complains: a journal that could not be chmod'ed is still a journal,
/// and this module may not fail the hook.
#[cfg(unix)]
pub fn private(path: &std::path::Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    let Ok(meta) = fs::metadata(path) else { return };
    let now = meta.permissions().mode() & 0o777;
    if now & !mode != 0 {
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(now & mode));
        // best effort: a mode already stricter than wanted is kept
    }
}

/// Windows has no mode bits to narrow; the file inherits the ACL of
/// `%USERPROFILE%\.claude`, which is where its settings already live.
#[cfg(not(unix))]
pub fn private(_path: &std::path::Path, _mode: u32) {}

pub fn path() -> Option<PathBuf> {
    Some(dir()?.join("journal.log"))
}

/// `journal.log.N` next to `base`.
fn generation(base: &std::path::Path, n: u32) -> PathBuf {
    let mut s = base.as_os_str().to_os_string();
    s.push(format!(".{n}"));
    PathBuf::from(s)
}

/// The generations that exist for `base`, oldest first: `.10` … `.1`, then
/// the live file.
fn paths_of(base: &std::path::Path) -> Vec<PathBuf> {
    (1..=GENERATIONS)
        .rev()
        .map(|n| generation(base, n))
        .chain(std::iter::once(base.to_path_buf()))
        .filter(|p| p.exists())
        .collect()
}

/// Every journal file that exists, oldest first.
pub fn paths() -> Vec<PathBuf> {
    path().map(|p| paths_of(&p)).unwrap_or_default()
}

/// Timestamp of the oldest record in the journal, if any.
pub fn oldest_record() -> Option<u64> {
    paths().iter().find_map(|p| {
        fs::read_to_string(p)
            .ok()?
            .lines()
            .find_map(|l| fixed_fields(l).map(|r| r.ts))
    })
}

/// What one rule has seen, read back out of the journal.
///
/// This is the other half of the loop the crate is built around. A rule ships
/// `observe`, and the question that decides whether it may advise is not how
/// often its `examine` fires — the backtester answers that — but how often its
/// `confirm` agreed. The backtester cannot answer that: it replays commands
/// against a world that has moved, so it never runs `confirm`. The journal is
/// the only record of what `confirm` actually said, and until this reader
/// existed the only way to ask was `awk` on the file.
///
/// Still under the module rule: this counts, and nothing reads it to decide.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Seen {
    pub denied: u64,
    pub advised: u64,
    pub watched: u64,
    /// `examine` fired and `confirm` said no. For an assertion, the claim
    /// could not be checked.
    pub unconfirmed: u64,
    /// Why `confirm` said no, by reason, so the leading one can be shown. A
    /// reason is one whitespace-free token as [`field`] wrote it.
    pub reasons: std::collections::BTreeMap<String, u64>,
    /// The rule corrected the call (stance `fix`): the firing's only record.
    pub fixed: u64,
    /// The rule could have corrected the call it refused, advised or watched.
    /// Written BESIDE that call's own record, so never a firing of its own.
    pub would_fix: u64,
    /// A correction made but dropped because another rule refused the call:
    /// the firing's only record.
    pub fix_dropped: u64,
    /// The rule held `fix` but its rewrite could not be made, so the call was
    /// refused. Written BESIDE that refusal's `denied` record.
    pub fix_failed: u64,
}

/// The outcome words of correction records: the hook writes them, and
/// [`FixNote::of`] reads them back.
pub mod outcome {
    pub const FIXED: &str = "fixed";
    pub const WOULD_FIX: &str = "would-fix";
    pub const FIX_DROPPED: &str = "fix-dropped";
    pub const FIX_FAILED: &str = "fix-failed";
}

/// What a correction record says, by outcome; `None` for any other record.
/// Outside [`Bucket`] on purpose: `would-fix` and `fix-failed` sit beside the
/// firing's own record, and the beacon and the report count buckets as
/// firings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FixNote {
    /// `fixed`: the call was corrected.
    Fixed,
    /// `would-fix`: a correction was possible below stance `fix`.
    WouldFix,
    /// `fix-dropped`: corrected, then refused by another rule.
    Dropped,
    /// `fix-failed`: at `fix`, but the rewrite could not be made.
    Failed,
}

impl FixNote {
    pub(crate) fn of(outcome_word: &str) -> Option<FixNote> {
        match outcome_word {
            outcome::FIXED => Some(FixNote::Fixed),
            outcome::WOULD_FIX => Some(FixNote::WouldFix),
            outcome::FIX_DROPPED => Some(FixNote::Dropped),
            outcome::FIX_FAILED => Some(FixNote::Failed),
            _ => None,
        }
    }
}

/// The bucket a record's stance and outcome fall in. The one classifier the
/// journal's reader and the roll-up share.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bucket {
    Denied,
    Advised,
    Watched,
    /// `examine` fired and `confirm` declined, or an assertion could not check
    /// its claim; the outcome field carries the reason.
    Unconfirmed,
}

impl Bucket {
    /// The bucket of one record; `None` for notes beside a push that passed
    /// (`rules-checked` and `candidates-checked`, ADR-0044) and any outcome
    /// this reader does not know, which are no decision.
    pub fn of(stance: &str, outcome: &str) -> Option<Bucket> {
        if matches!(stance, "unconfirmed" | "unverified") {
            return Some(Bucket::Unconfirmed);
        }
        match outcome {
            "denied" => Some(Bucket::Denied),
            "advised" => Some(Bucket::Advised),
            "watched" => Some(Bucket::Watched),
            _ => None,
        }
    }
}

impl Seen {
    pub fn total(&self) -> u64 {
        self.denied
            .saturating_add(self.advised)
            .saturating_add(self.watched)
            .saturating_add(self.unconfirmed)
            .saturating_add(self.fixed)
            .saturating_add(self.fix_dropped)
    }

    /// Count `records` records of one stance and outcome.
    pub fn count(&mut self, stance: &str, outcome: &str, records: u64) {
        match Bucket::of(stance, outcome) {
            // The outcome field of an unconfirmed record carries the reason;
            // older records wrote the literal `skipped` there, which counts as
            // a reason nobody stated.
            Some(Bucket::Unconfirmed) => {
                self.unconfirmed = self.unconfirmed.saturating_add(records);
                let reason = self.reasons.entry(outcome.to_string()).or_default();
                *reason = reason.saturating_add(records);
            }
            Some(Bucket::Denied) => self.denied = self.denied.saturating_add(records),
            Some(Bucket::Advised) => self.advised = self.advised.saturating_add(records),
            Some(Bucket::Watched) => self.watched = self.watched.saturating_add(records),
            None => match FixNote::of(outcome) {
                Some(FixNote::Fixed) => self.fixed = self.fixed.saturating_add(records),
                Some(FixNote::WouldFix) => self.would_fix = self.would_fix.saturating_add(records),
                Some(FixNote::Dropped) => {
                    self.fix_dropped = self.fix_dropped.saturating_add(records)
                }
                Some(FixNote::Failed) => self.fix_failed = self.fix_failed.saturating_add(records),
                None => {}
            },
        }
    }

    /// The most frequent reason `confirm` declined, if any.
    pub fn top_reason(&self) -> Option<(&str, u64)> {
        self.reasons
            .iter()
            .max_by_key(|(_, n)| **n)
            .map(|(r, n)| (r.as_str(), *n))
    }
}

/// Every rule's [`Seen`] for records no older than `since` seconds: the
/// roll-up's weeks that reach into the window, plus the journal's records the
/// roll-up has not folded yet.
pub fn tally(since: u64) -> std::collections::BTreeMap<String, Seen> {
    let Some(path) = path() else {
        return Default::default();
    };
    tally_in(
        &paths_of(&path),
        &crate::rollup::path_beside(&path),
        since,
        now(),
    )
}

/// [`tally`] against named files and a fixed clock, so it can be tested
/// without touching the machine's journal.
///
/// A line that does not carry its fixed fields is a torn write and is
/// dropped, never counted wrong. Journal records at or below the roll-up's
/// watermark are in the roll-up already and are skipped, so a crash before
/// the journal's delete, or a read racing a fold, never counts twice. Shadow
/// rows are dropped on both sides. A roll-up week is a whole unit: it counts
/// when its last day falls inside the window.
pub(crate) fn tally_in(
    journal_paths: &[std::path::PathBuf],
    rollup_path: &std::path::Path,
    since: u64,
    now: u64,
) -> std::collections::BTreeMap<String, Seen> {
    let mut out: std::collections::BTreeMap<String, Seen> = Default::default();
    let floor = now.saturating_sub(since);
    let counted = crate::rollup::load(journal_paths, rollup_path);
    for (key, count) in &counted.rollup.rows {
        let week_end = u64::try_from(key.week + 7).unwrap_or(0) * 86_400;
        if key.arm == Arm::Live && week_end > floor {
            out.entry(key.rule.clone())
                .or_default()
                .count(&key.stance, &key.outcome, *count);
        }
    }
    for row in &counted.journal {
        // Shadow rows are the part dropped to observe on purpose: counting
        // them would read the experiment as the part's own behaviour.
        if row.ts >= floor && row.arm == Arm::Live {
            out.entry(row.rule.clone())
                .or_default()
                .count(&row.stance, &row.outcome, 1);
        }
    }
    out
}

#[cfg(test)]
pub fn tally_at(
    path: &std::path::Path,
    since: u64,
    now: u64,
) -> std::collections::BTreeMap<String, Seen> {
    tally_in(
        &[path.to_path_buf()],
        &path.with_file_name("no-such-rollup.log"),
        since,
        now,
    )
}

/// Which arm of the ADR-0042 shadow a record belongs to. `Live` is every
/// record that carries no `arm=` field, so an old journal reads as live.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Arm {
    Live,
    Shadow,
}

impl Arm {
    /// The fixed field as written, one token, placed before the excerpt.
    pub fn token(self) -> &'static str {
        match self {
            Arm::Live => "arm=live",
            Arm::Shadow => "arm=shadow",
        }
    }

    /// The arm as the roll-up's `R` rows write it.
    pub fn name(self) -> &'static str {
        match self {
            Arm::Live => "live",
            Arm::Shadow => "shadow",
        }
    }

    /// The arm an `R` row names, if it names one this build knows.
    pub fn from_name(name: &str) -> Option<Arm> {
        match name {
            "live" => Some(Arm::Live),
            "shadow" => Some(Arm::Shadow),
            _ => None,
        }
    }

    /// The arm a record's fields name, given the field after `mode`, if any.
    pub fn parse(field: Option<&str>) -> Arm {
        match field {
            Some("arm=shadow") => Arm::Shadow,
            _ => Arm::Live,
        }
    }

    /// The arm a part is in for this process's session.
    pub(crate) fn of_part(id: &str) -> Arm {
        if crate::shadow::is_marked(id) {
            Arm::Shadow
        } else {
            Arm::Live
        }
    }
}

/// The arm of one `F ` record line, reading the fixed fields only.
pub fn arm_of_line(line: &str) -> Arm {
    // F ts rule stance outcome session repo mode [arm=..] excerpt
    Arm::parse(line.split_whitespace().nth(8))
}

/// One journal record, fixed fields only: what `harness-review` reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub ts: u64,
    pub rule: String,
    pub stance: String,
    pub outcome: String,
    /// The first eight characters of the session id, as written.
    pub session: String,
    pub arm: Arm,
    /// The `check=` token of the excerpt, when it has one.
    pub check: Option<String>,
    /// FNV-1a 64 of the record line as read, minus its newline. The roll-up's
    /// `E` line names the records already folded at its watermark second by it.
    pub digest: u64,
}

/// The fixed fields of one `F ` record line, or `None` for any other line and
/// for a torn write that lacks them. The session may be absent (a record
/// cut after the outcome still counts); the excerpt is read only for its `check=` token.
pub fn fixed_fields(line: &str) -> Option<Row> {
    // F ts rule stance outcome session repo mode [arm=..] excerpt
    let mut f = line.strip_prefix("F ")?.split_whitespace();
    let ts = f.next()?.parse::<u64>().ok()?;
    let rule = f.next()?;
    let stance = f.next()?;
    let outcome = f.next()?;
    let session = f.next().unwrap_or_default();
    let arm = Arm::parse(f.nth(2));
    let check = f
        .find_map(|token| token.strip_prefix("check="))
        .map(str::to_string);
    Some(Row {
        ts,
        rule: rule.to_string(),
        stance: stance.to_string(),
        outcome: outcome.to_string(),
        session: session.to_string(),
        arm,
        check,
        digest: crate::owner::fnv1a64(line.as_bytes()),
    })
}

/// Every `F ` record in `paths`, in file order, torn lines dropped. Unlike
/// [`tally`] it keeps shadow rows and says which arm each belongs to.
pub fn rows_in(paths: &[std::path::PathBuf]) -> Vec<Row> {
    let mut out = Vec::new();
    for p in paths {
        let Ok(text) = fs::read_to_string(p) else {
            continue;
        };
        out.extend(text.lines().filter_map(fixed_fields));
    }
    out
}

/// One thing that happened.
pub struct Entry<'a> {
    pub rule: &'a str,
    pub stance: &'a str,
    /// What actually happened to the command: `denied`, `advised`, `watched`.
    pub outcome: &'a str,
    pub session: &'a str,
    pub repo: &'a str,
    /// The permission mode the call arrived in. Recorded, never acted on —
    /// it is how you would notice if a rule ever stopped applying in one.
    pub mode: &'a str,
    pub excerpt: &'a str,
}

/// Append one record. Every failure is swallowed: the journal must never be
/// able to fail the hook, and `the_journal_never_fails_the_hook` pins that.
/// Set by `doctor`'s own probe on the child it spawns. See [`record`].
pub const ENV_PROBE: &str = crate::env_var!("PROBE");

pub fn record(entry: &Entry) {
    // `doctor` proves the guard works by feeding the real binary a command it
    // must refuse. That firing is synthetic — nobody typed it, and no model
    // was going to run it — so recording it would put a `pipe-to-tail` denial
    // in the journal every time somebody asks whether the guard is healthy.
    //
    // That matters beyond tidiness. The journal is the measurement: `status`
    // counts it, and the per-1000 evidence that gates `graduate` comes from
    // the same data. A health check that inflates a rule's firing rate makes
    // the rule look more necessary the more often you check on it — the
    // observer changing what it observes, which is the exact distinction
    // `observe` and `advise` exist to keep clean.
    // `record_in` honours ENV_PROBE.
    let Some(dir) = dir() else { return };
    record_in(&dir, entry);
}

/// [`record`] into the journal of `dir`, for a caller that was handed its data
/// directory (the attestations sweep's `Env`) and must not write the process's
/// own: its tests then write into their scratch tree, never the real journal.
pub fn record_in(dir: &std::path::Path, entry: &Entry) {
    record_in_with(dir, entry, &crate::beacon::process_env);
}

/// [`record_in`] with the environment as a parameter, so a test decides what
/// consents a beacon without touching the process's own.
///
/// The journal line is written first and decides nothing: a `harness.fire`
/// beacon follows it for a record `Bucket::of` calls a firing, and the beacon's
/// own failures are swallowed. The probe return comes before both.
pub fn record_in_with(dir: &std::path::Path, entry: &Entry, env: crate::beacon::Env) {
    if env(ENV_PROBE).is_some() {
        return;
    }
    let _ = try_record(&dir.join("journal.log"), entry); // a journal that cannot be written never fails the caller
    crate::beacon::fire(dir, env, entry);
}

fn try_record(path: &std::path::Path, entry: &Entry) -> Option<()> {
    let dir = path.parent()?;
    fs::create_dir_all(dir).ok()?;
    private(dir, 0o700);
    append(path, MAX_BYTES, &line_for(entry))
}

/// Rotate if needed, then append one record. Split from [`try_record`] so a
/// test can use a scratch path and a small threshold.
fn append(path: &std::path::Path, max: u64, line: &str) -> Option<()> {
    // Rotation happens BEFORE the write, so `journal.log` always exists
    // afterwards and doctor's liveness mtime stays correct.
    let mut stuck = None;
    let mut fold_failed = None;
    let mut edge_capped = None;
    if fs::metadata(path).map(|m| m.len() > max).unwrap_or(false) {
        let rotation = rotate(path, max);
        stuck = rotation.moved.err();
        fold_failed = rotation.fold_failed;
        edge_capped = rotation.edge_capped;
    }
    // The file appears with its header already in it: of several writers
    // that find no file, exactly one creates it, and nobody can append to an
    // empty file the header would then overwrite.
    // A rotation can move the file between the two steps; then the open finds
    // nothing, and the header path runs again.
    let mut f = (0..3).find_map(|_| {
        create_with_header(path)?;
        open_private(path)
    })?;
    if let Some(why) = stuck {
        // The journal kept growing past its cap: said once per write, in the
        // journal itself, where `doctor` and a reader of the file see it.
        let _ = f.write_all(format!("F {} - - rotate-failed - - - {why}\n", now()).as_bytes());
        // the note is itself best effort
    }
    if let Some(cut) = edge_capped {
        // Informational: the generation was folded and its counts written. A
        // different outcome from `rollup-failed`, so no loss scan reads it.
        let note = format!(
            "F {} - - {} - - - edge-capped-{cut}\n",
            now(),
            crate::rollup::FOLD_CAPPED
        );
        let _ = f.write_all(note.as_bytes()); // the note is itself best effort
    }
    if let Some(why) = fold_failed {
        // The generation that was deleted never reached the roll-up.
        let note = format!("F {} - - rollup-failed - - - {why}\n", now());
        let _ = f.write_all(note.as_bytes()); // the note is itself best effort
    }
    f.write_all(line.as_bytes()).ok()?;
    Some(())
}

/// Create `path` holding just the header, if it does not exist. The header is
/// written to a file of this process's own, then hard-linked into place: a
/// link fails when the name exists, so the creation is atomic and carries its
/// content. (A `create_new` then `write_all` was not: another writer appended
/// a record to the empty file, and the header overwrote it at offset 0.)
///
/// `None` only when the header could not be written at all: the record is
/// then dropped rather than left in a file without one.
///
/// The mode, 0600 rather than 0644, is set AT CREATION, not afterwards: a
/// file that exists world-readable for the instant between `open` and
/// `set_permissions` is a file somebody's backup agent can have read, and the
/// link carries the staged file's mode. An existing journal keeps whatever
/// mode it has — the same rule `atomic::carry_mode` follows for
/// `settings.json`, and for the same reason: our writes never change who can
/// read a file that already existed.
fn create_with_header(path: &std::path::Path) -> Option<()> {
    if path.exists() {
        return Some(());
    }
    let staged = {
        let mut s = path.as_os_str().to_os_string();
        // Per call, not per process: two threads must not share it.
        static CALLS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        s.push(format!(".new.{}.{n}", std::process::id()));
        PathBuf::from(s)
    };
    let mut opts = fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let wrote = opts
        .open(&staged)
        .and_then(|mut f| f.write_all(format!("{FORMAT}\n").as_bytes()));
    // AlreadyExists is another writer's header: ours is not needed.
    let linked = wrote.and_then(|()| match fs::hard_link(&staged, path) {
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        // A file system without hard links: an append-mode `create_new`.
        // A racing record may then come before the header, never under it.
        Err(_) => {
            let mut opts = fs::OpenOptions::new();
            opts.append(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                opts.mode(0o600);
            }
            match opts.open(path) {
                Ok(mut f) => f.write_all(format!("{FORMAT}\n").as_bytes()),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
                Err(e) => Err(e),
            }
        }
        Ok(()) => Ok(()),
    });
    let _ = fs::remove_file(&staged); // the staged name is scratch; the link result is what counts
    linked.ok()
}

/// What one rotation did: whether the live file moved, and why the roll-up
/// fold of the generation about to be deleted failed, if it did.
struct Rotation {
    moved: Result<(), String>,
    fold_failed: Option<String>,
    /// Digests the fold cut from the roll-up's `E` line: counted, not lost.
    edge_capped: Option<u64>,
}

/// Shift the generations by renames only. A short-lived lock file makes one
/// writer do it: the others append to the file as it is. A stale lock (a
/// crashed writer) is ignored after a minute.
///
/// Before the shift, `journal.log.10`, the generation the shift deletes, is
/// folded into `rollup.log` under the rotation lock. The fold is best effort:
/// a busy roll-up lock skips this rotation (the next append retries), unless
/// the journal is over twice its cap, when it rotates anyway; an I/O failure
/// rotates anyway. A failed or future-dropping fold is journalled as a
/// `rollup-failed` record; one that cut the roll-up's `E` line as `rollup-capped`
/// (informational, nothing lost).
///
/// `moved` is `Err` only when the live file could not be moved: older
/// generations that fail to shift cost history, never the cap.
fn rotate(path: &std::path::Path, max: u64) -> Rotation {
    let lock = generation(path, 0);
    let mut opts = fs::OpenOptions::new();
    opts.write(true).create_new(true);
    if opts.open(&lock).is_err() {
        let stale = fs::metadata(&lock)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age.as_secs() > 60);
        if !stale || fs::remove_file(&lock).is_err() || opts.open(&lock).is_err() {
            return Rotation {
                moved: Ok(()),
                fold_failed: None,
                edge_capped: None,
            };
        }
    }
    let mut moved = Ok(());
    let mut fold_failed = None;
    let mut edge_capped = None;
    // Re-check under the lock: another writer may have rotated already.
    let size = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    if size > max {
        let oldest = generation(path, GENERATIONS);
        let mut shift = true;
        if oldest.exists() {
            match crate::rollup::fold_generation(&oldest, &crate::rollup::path_beside(path)) {
                Ok(crate::rollup::Folded::Counted) => {}
                Ok(crate::rollup::Folded::SkippedUnknownVersion) => {
                    // The roll-up is another format's: its counts are not ours to
                    // rewrite, and this generation is about to be deleted.
                    fold_failed = Some("rollup-format-unknown".to_string());
                }
                Ok(crate::rollup::Folded::DroppedFuture(rows)) => {
                    fold_failed = Some(format!("future-ts-{rows}"));
                }
                Ok(crate::rollup::Folded::EdgeCapped(cut)) => {
                    edge_capped = Some(cut);
                }
                Err(crate::rollup::FoldError::Busy) if size <= max.saturating_mul(2) => {
                    shift = false;
                }
                Err(failure) => fold_failed = Some(failure.why()),
            }
        }
        if shift {
            let _ = fs::remove_file(&oldest); // the oldest generation may not exist yet
            for n in (1..GENERATIONS).rev() {
                let older = generation(path, n);
                let newer = generation(path, n + 1);
                let _ = fs::rename(older, newer); // a missing generation is a gap, not a failure
            }
            moved = fs::rename(path, generation(path, 1)).map_err(|e| e.kind().to_string());
        }
    }
    let _ = fs::remove_file(&lock); // a lock file that is already gone is the goal
    Rotation {
        moved: moved.map_err(|why| why.replace(char::is_whitespace, "-")),
        fold_failed,
        edge_capped,
    }
}

/// Build the whole record as one line. Separated from the write so it can be
/// tested without a filesystem, and so `a_record_is_one_write` can assert the
/// shape rather than race on it.
pub fn line_for(entry: &Entry) -> String {
    let excerpt = redact_and_trim(entry.excerpt);
    let mut line = format!(
        "F {} {} {} {} {} {} {} {} {}\n",
        now(),
        field(entry.rule),
        field(entry.stance),
        field(entry.outcome),
        field(&entry.session.chars().take(8).collect::<String>()),
        field(entry.repo),
        field(entry.mode),
        Arm::of_part(entry.rule).token(),
        excerpt
    );
    if line.len() > MAX_RECORD {
        let keep = MAX_RECORD - 2;
        let cut = (0..=keep)
            .rev()
            .find(|i| line.is_char_boundary(*i))
            .unwrap_or(0);
        line.truncate(cut);
        line.push('\n');
    }
    line
}

/// A single space-free token. Everything in a record but the excerpt is one,
/// which is what lets the reader split on whitespace.
fn field(s: &str) -> String {
    let cleaned: String = ui::sanitize(s)
        .chars()
        .map(|c| if c.is_whitespace() { '_' } else { c })
        .collect();
    if cleaned.is_empty() {
        "-".to_string()
    } else {
        cleaned
    }
}

/// Secrets out, control bytes out, newlines out, then a hard length cap.
pub fn redact_and_trim(text: &str) -> String {
    let mut s = redact(text);
    s = ui::sanitize(&s);
    s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() > MAX_EXCERPT {
        s = s.chars().take(MAX_EXCERPT).collect::<String>() + "…";
    }
    s
}

/// The shapes that actually appear in the corpus, plus the obvious token
/// prefixes. Deliberately blunt: this is a redactor, not a parser, and a
/// false redaction costs a less readable sample while a missed one costs a
/// secret on disk.
pub fn redact(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    // Whether the PREVIOUS word said that this one is a credential.
    // `--password=x` is one word and `redact_word` handles it alone;
    // `--password x` and `Authorization: Bearer <jwt>` are two, and a
    // word-at-a-time redactor could not see the second half of either.
    let mut announced = false;
    for word in text.split_inclusive(char::is_whitespace) {
        let trimmed = word.trim_end();
        if announced && !trimmed.is_empty() && !trimmed.starts_with('-') {
            // Keep whatever CLOSES the word — a quote, a comma — attached
            // rather than swallowed, exactly as `redact_query` does. A
            // redactor that turns `-H "Authorization: Bearer x"` into
            // unbalanced quotes makes its own output unreadable, which is
            // the bug the corpus already caught once.
            let closing: String = trimmed
                .chars()
                .rev()
                .take_while(|c| !c.is_alphanumeric() && !matches!(c, '-' | '_' | '.'))
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            out.push_str("***");
            out.push_str(&closing);
            out.push_str(&word[trimmed.len()..]);
            announced = false;
            continue;
        }
        announced = announces_a_secret(trimmed);
        out.push_str(&redact_word(word));
    }
    out
}

/// Does this word say "the NEXT one is a credential"?
///
/// A flag whose name reads like a secret and carries no `=` of its own, or
/// an HTTP authentication scheme. Blunt in the same direction as the rest of
/// this module: `--api-key-file config.json` loses the filename, which costs
/// a less readable sample, and the alternative costs a token on disk.
///
/// `-p` is deliberately absent. It is `--password` to mysql and `--patch` to
/// git, and `git add -p .` is far commoner here than the other one.
fn announces_a_secret(word: &str) -> bool {
    if word.eq_ignore_ascii_case("bearer") || word.eq_ignore_ascii_case("basic") {
        return true;
    }
    let Some(name) = word.strip_prefix('-') else {
        return false;
    };
    if word.contains('=') {
        return false; // `--password=x` — one word, already handled
    }
    let name = name.strip_prefix('-').unwrap_or(name);
    !name.is_empty() && secret_named(name)
}

fn redact_word(word: &str) -> String {
    let trimmed = word.trim_end();
    let tail = &word[trimmed.len()..];

    // A URL is handled as a URL, because the `NAME=value` rule below cannot see
    // the difference between an assignment and a query string. It used to try,
    // with `API` among its needles — so `/api/v1/repos/…?limit=5"` matched,
    // everything after the `=` was replaced including the closing quote, and a
    // perfectly ordinary curl became unparseable shell. The corpus caught it.
    if let Some(scheme) = trimmed.find("://") {
        let mut out = String::from(&trimmed[..scheme + 3]);
        let rest = &trimmed[scheme + 3..];
        // `https://user:pass@host`
        let rest = match rest.find('@') {
            Some(at) if !rest[..at].contains('/') => {
                out.push_str("***:***");
                &rest[at..]
            }
            _ => rest,
        };
        out.push_str(&redact_query(rest));
        return out + tail;
    }
    // `--password=x`, `GITHUB_TOKEN=x`. Only where the name reads like a flag
    // or an identifier: a name carrying a path separator is not an assignment.
    if let Some(eq) = trimmed.find('=') {
        let (name, _) = trimmed.split_at(eq);
        if !name.contains('/') && !name.contains(':') && secret_named(name) {
            return format!("{name}=***") + tail;
        }
    }
    // Bare credential shapes.
    for prefix in [
        "ghp_",
        "gho_",
        "ghu_",
        "ghs_",
        "ghr_",
        "github_pat_",
        "sk-",
        "AKIA",
    ] {
        if trimmed.starts_with(prefix) && trimmed.len() > prefix.len() + 8 {
            return format!("{prefix}***{tail}");
        }
    }
    word.to_string()
}

/// Does this name say "the thing after the `=` is a credential"?
///
/// `API` is deliberately absent: on its own it matches every `/api/` in every
/// URL. `API_KEY` and `APIKEY` are still caught, by `KEY`.
fn secret_named(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    ["TOKEN", "SECRET", "PASSWORD", "PASSWD", "KEY", "CREDENTIAL"]
        .iter()
        .any(|needle| upper.contains(needle))
}

/// Redact only the values of secret-named query parameters, leaving the rest of
/// the URL — and, critically, any trailing quote — intact.
///
/// The user's own standing rule is that a secret riding in a URL is still a
/// secret, so `?token=…` must go; `?limit=5` must not.
fn redact_query(rest: &str) -> String {
    let Some(q) = rest.find('?') else {
        return rest.to_string();
    };
    let (base, query) = rest.split_at(q + 1);
    let mut out = String::from(base);
    // Keep whatever closes the word (a quote, a comma) attached to the last
    // parameter rather than swallowed by it.
    for (i, param) in query.split('&').enumerate() {
        if i > 0 {
            out.push('&');
        }
        match param.split_once('=') {
            Some((name, value)) if secret_named(name) => {
                let keep: String = value
                    .chars()
                    .rev()
                    .take_while(|c| !c.is_alphanumeric() && *c != '-' && *c != '_')
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect();
                out.push_str(name);
                out.push_str("=***");
                out.push_str(&keep);
            }
            _ => out.push_str(param),
        }
    }
    out
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry<'a>(excerpt: &'a str) -> Entry<'a> {
        Entry {
            rule: "pipe-to-tail",
            stance: "deny",
            outcome: "denied",
            session: "0123456789abcdef",
            repo: "amont",
            mode: "default",
            excerpt,
        }
    }

    /// The reader counts what the writer wrote, drops what it cannot read,
    /// and never invents a reason for a record that stated none.
    #[test]
    fn the_tally_reads_what_was_written_and_nothing_else() {
        let dir = std::env::temp_dir().join(format!("greenbelay-tally-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
        fs::create_dir_all(&dir).expect("scratch dir");
        let path = dir.join("journal.log");
        let now = 2_000_000u64;
        let text = format!(
            "{FORMAT}\n\
             F {} pipe-to-tail deny denied sess repo default git push | tail -1\n\
             F {} stale-base advise advised sess repo default git checkout -b x\n\
             F {} stale-base unconfirmed the_start_point_is_not_behind_origin sess repo default git checkout -b y\n\
             F {} stale-base unconfirmed the_start_point_is_not_behind_origin sess repo default git checkout -b z\n\
             F {} stale-base unconfirmed skipped sess repo default git checkout -b w\n\
             F {} branch-force-delete observe watched sess repo default git branch -D q\n\
             F {} branch-force-delete observe watched sess repo default git branch -D old\n\
             F {} pipe-to-tail deny denied\n\
             F notatime pipe-to-tail deny denied sess repo default x\n\
             this line is torn and has no F\n",
            now - 10,
            now - 20,
            now - 30,
            now - 40,
            now - 50,
            now - 60,
            now - 400_000, // outside a 100_000-second window
            now - 5,       // fixed fields present, no excerpt: still a record
        );
        fs::write(&path, text).expect("write journal");

        let seen = tally_at(&path, 100_000, now);

        let pipe = &seen["pipe-to-tail"];
        assert_eq!((pipe.denied, pipe.total()), (2, 2), "{pipe:?}");

        let stale = &seen["stale-base"];
        assert_eq!(stale.advised, 1);
        assert_eq!(stale.unconfirmed, 3);
        assert_eq!(
            stale.top_reason(),
            Some(("the_start_point_is_not_behind_origin", 2)),
            "the leading reason, not the legacy `skipped`"
        );

        let bfd = &seen["branch-force-delete"];
        assert_eq!(bfd.watched, 1, "the old record is outside the window");

        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    /// An `unresolved <shape> <what>` row of clear-at-boundary is read by its
    /// outcome field alone, so it counts as one `watched` row, beside the
    /// Stop's own row.
    #[test]
    fn an_unresolved_row_counts_as_one_watched_row() {
        let dir =
            std::env::temp_dir().join(format!("greenbelay-unresolved-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir); // a missing scratch dir is the normal case
        fs::create_dir_all(&dir).expect("scratch dir");
        let path = dir.join("journal.log");
        let now = 2_000_000u64;
        let text = format!(
            "{FORMAT}\n\
             F {} clear-at-boundary deny watched sess repo default arm=live unresolved subshell worktree remove\n",
            now - 1
        );
        fs::write(&path, text).expect("write journal");
        let seen = tally_at(&path, 100_000, now);
        let rule = &seen["clear-at-boundary"];
        assert_eq!((rule.watched, rule.total()), (1, 1), "{rule:?}");
        let _ = fs::remove_dir_all(&dir); // scratch cleanup; a leftover temp dir is harmless
    }

    /// A journal written before the rename keeps its old header and is read
    /// as well as one with the new header.
    #[test]
    fn a_journal_under_either_header_is_read() {
        let dir = std::env::temp_dir().join(format!("greenbelay-headers-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir); // a missing scratch dir is the normal case
        fs::create_dir_all(&dir).expect("scratch dir");
        let now = 2_000_000u64;
        for header in [
            crate::names::JOURNAL_HEADER,
            crate::names::old::JOURNAL_HEADER,
        ] {
            let path = dir.join(format!("{header}.log"));
            let row = format!(
                "F {} pipe-to-tail deny denied sess repo default x\n",
                now - 1
            );
            fs::write(&path, format!("{header}\n{row}{row}")).expect("write journal");
            let seen = tally_at(&path, 100_000, now);
            assert_eq!(seen["pipe-to-tail"].denied, 2, "{header}");
        }
        let _ = fs::remove_dir_all(&dir); // scratch cleanup; a leftover temp dir is harmless
    }

    /// The implementation review's lines count under the buckets the soak
    /// reads: declined pushes by reason, spoken ones by stance.
    #[test]
    fn the_tally_keeps_the_implementation_reviews_reasons_apart() {
        let dir = std::env::temp_dir().join(format!("greenbelay-tally-ir-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
        fs::create_dir_all(&dir).expect("scratch dir");
        let path = dir.join("journal.log");
        let now = 2_000_000u64;
        let t = now - 10;
        let text = format!(
            "{FORMAT}\n\
             F {t} implementation-review unconfirmed reviewed s1 app default git push -u origin feat/x\n\
             F {t} implementation-review unconfirmed reviewed s1 app default git push -u origin feat/x\n\
             F {t} implementation-review unconfirmed no-plan s1 app default git push -u origin chore/b\n\
             F {t} implementation-review unconfirmed overruled s1 app default git push -u origin feat/x\n\
             F {t} implementation-review advise advised s1 app default tree=5085edae1d66 review=missing verdict=-\n\
             F {t} implementation-review advise advised s1 app default tree=5085edae1d66 review=stale verdict=-\n\
             F {t} implementation-review deny denied s1 app default tree=5085edae1d66 review=missing verdict=-\n\
             F {t} implementation-review observe watched s1 app default tree=5085edae1d66 review=missing verdict=-\n\
             F {t} implementation-review - overruled s1 app - tree=5085edae1d66 review=overruled verdict=rework\n"
        );
        fs::write(&path, text).expect("write journal");
        let seen = tally_at(&path, 100_000, now);
        let ir = &seen["implementation-review"];
        assert_eq!((ir.advised, ir.denied, ir.watched), (2, 1, 1), "{ir:?}");
        assert_eq!(ir.unconfirmed, 4);
        assert_eq!(ir.reasons.get("reviewed"), Some(&2));
        assert_eq!(ir.reasons.get("no-plan"), Some(&1));
        assert_eq!(ir.reasons.get("overruled"), Some(&1));
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    /// A `rules-checked` note sits beside a push that passed: it moves none
    /// of the four counters a soak reads.
    #[test]
    fn a_rules_checked_note_counts_in_no_bucket() {
        let dir =
            std::env::temp_dir().join(format!("greenbelay-tally-rules-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir); // a scratch dir that is absent is the normal case
        fs::create_dir_all(&dir).expect("scratch dir");
        let path = dir.join("journal.log");
        let now = 2_000_000u64;
        let t = now - 10;
        let text = format!(
            "{FORMAT}\n\
             F {t} implementation-review - rules-checked - app - tree=5085edae1d66 review=rules-missing\n\
             F {t} implementation-review - rules-checked - app - tree=5085edae1d66 review=rules-stale\n\
             F {t} implementation-review - rules-checked - app - tree=5085edae1d66 review=rules-unknown\n"
        );
        fs::write(&path, text).expect("write journal");
        let seen = tally_at(&path, 100_000, now);
        let ir = &seen["implementation-review"];
        assert_eq!(
            (ir.advised, ir.denied, ir.watched, ir.unconfirmed),
            (0, 0, 0, 0),
            "{ir:?}"
        );
        let _ = fs::remove_dir_all(&dir); // cleanup only: a leftover scratch dir fails nothing
    }

    /// A `candidates-checked` note is a note too: it moves no counter.
    #[test]
    fn a_candidates_checked_note_counts_in_no_bucket() {
        let dir = std::env::temp_dir().join(format!(
            "greenbelay-tally-candidates-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir); // a scratch dir that is absent is the normal case
        fs::create_dir_all(&dir).expect("scratch dir");
        let path = dir.join("journal.log");
        let now = 2_000_000u64;
        let t = now - 10;
        let text = format!(
            "{FORMAT}\n\
             F {t} implementation-review - candidates-checked - app - tree=5085edae1d66 review=candidates-ruled n=2\n\
             F {t} implementation-review - candidates-checked - app - tree=5085edae1d66 review=candidates-undisposed n=1/2\n\
             F {t} implementation-review - candidates-checked - app - tree=5085edae1d66 review=candidates-unlisted\n\
             F {t} implementation-review - candidates-checked - app - tree=5085edae1d66 review=candidates-unavailable\n"
        );
        fs::write(&path, text).expect("write journal");
        let seen = tally_at(&path, 100_000, now);
        let ir = &seen["implementation-review"];
        assert_eq!(
            (ir.advised, ir.denied, ir.watched, ir.unconfirmed),
            (0, 0, 0, 0),
            "{ir:?}"
        );
        let _ = fs::remove_dir_all(&dir); // cleanup only: a leftover scratch dir fails nothing
    }

    /// A row written before `arm` existed reads as live and is counted; a
    /// shadow row is not, so the per-1000 on a fixed journal does not move.
    #[test]
    fn old_rows_are_live_and_shadow_rows_do_not_count() {
        assert_eq!(
            arm_of_line("F 1 pipe-to-tail deny denied sess repo default git push | tail"),
            Arm::Live
        );
        assert_eq!(
            arm_of_line("F 1 r deny denied sess repo default arm=live x"),
            Arm::Live
        );
        assert_eq!(
            arm_of_line("F 1 r observe watched sess repo default arm=shadow x"),
            Arm::Shadow
        );
        let dir = std::env::temp_dir().join(format!("greenbelay-arm-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
        fs::create_dir_all(&dir).expect("scratch dir");
        let path = dir.join("journal.log");
        let now = 2_000_000u64;
        let t = now - 10;
        let fixed = format!(
            "{FORMAT}\n\
             F {t} r deny denied s repo default git push | tail\n\
             F {t} r deny denied s repo default arm=live git push | tail\n"
        );
        fs::write(&path, &fixed).expect("write");
        let before = tally_at(&path, 100_000, now);
        let more = format!(
            "{fixed}F {t} r observe watched s repo default arm=shadow git push | tail\n\
             F {t} r observe watched s repo default arm=shadow git push | tail\n"
        );
        fs::write(&path, more).expect("write");
        let after = tally_at(&path, 100_000, now);
        assert_eq!(before, after);
        assert_eq!(after["r"].total(), 2);
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    /// Interleaving is only safe if a record is one line with no interior
    /// newline. Cheaper and far less flaky to assert on the builder than to
    /// race real processes.
    #[test]
    fn a_record_is_exactly_one_line() {
        let line = line_for(&entry("git push \n\n origin main | tail -1"));
        assert_eq!(line.matches('\n').count(), 1);
        assert!(line.ends_with('\n'));
        assert!(line.len() <= MAX_RECORD);
    }

    /// A 13 KB command must not produce a 13 KB write.
    #[test]
    fn an_enormous_command_still_fits_one_write() {
        let line = line_for(&entry(&"x".repeat(20_000)));
        assert!(line.len() <= MAX_RECORD, "{} bytes", line.len());
        assert_eq!(line.matches('\n').count(), 1);
    }

    /// This file persists command text, and command text carries credentials.
    #[test]
    fn a_credential_never_reaches_the_journal() {
        for (raw, must_not_contain) in [
            ("git push https://fred:hunter2@github.com/x", "hunter2"),
            (
                "GITHUB_TOKEN=ghp_abcdefghijklmnop1234 git push",
                "ghp_abcdefghijklmnop1234",
            ),
            ("curl -H x --password=s3cr3t https://x", "s3cr3t"),
            (
                "gh auth login --with-token ghp_zzzzzzzzzzzzzzzzzzzz",
                "ghp_zzzzzzzzzzzzzzzzzzzz",
            ),
        ] {
            let got = redact_and_trim(raw);
            assert!(
                !got.contains(must_not_contain),
                "leaked {must_not_contain:?} from {raw:?} → {got}"
            );
        }

        // The AWS shape is assembled at run time rather than written out.
        // amont's own `pre-commit-secrets` refused this file when the literal
        // was here — correctly, because it matches on shape and cannot know
        // that this particular one is Amazon's published example. A test fixture
        // is not worth teaching a secret scanner to make exceptions.
        let key = format!("AKIA{}", "IOSFODNN7EXAMPLE");
        let got = redact_and_trim(&format!("aws --key {key} s3 ls"));
        assert!(!got.contains(&key), "leaked an access key id → {got}");
    }

    /// Redaction must not eat the part a reviewer needs.
    #[test]
    fn redaction_leaves_the_command_readable() {
        let got = redact_and_trim("GITHUB_TOKEN=ghp_abcdefghijklmnop1234 git push | tail -1");
        assert!(got.contains("git push"), "{got}");
        assert!(got.contains("tail"), "{got}");
    }

    /// A control byte in a command must not reach a file a terminal will later
    /// print — the same reason `ui::sanitize` exists for the trust prompt.
    #[test]
    fn control_bytes_are_escaped_not_stored_raw() {
        let got = redact_and_trim("git push \u{1b}[8m hidden");
        assert!(!got.contains('\u{1b}'), "{got}");
    }

    /// The bug the corpus found. `API` was a secret-name needle, so `/api/v1/`
    /// in any URL matched, everything after the first `=` was replaced — the
    /// closing quote included — and an ordinary curl became unparseable shell.
    /// A redactor that mangles benign commands makes its own output useless.
    #[test]
    fn an_api_path_is_not_a_secret_assignment() {
        let raw = r#"curl -sS "http://localhost:3000/api/v1/repos/x/actions/tasks?limit=5" | jq"#;
        assert_eq!(redact(raw), raw, "a benign URL was rewritten");
    }

    /// But a secret riding in a URL is still a secret.
    #[test]
    fn a_secret_query_parameter_is_still_redacted() {
        let got = redact("curl \"https://hooks.example.com/x?token=abc123def456&limit=5\"");
        assert!(!got.contains("abc123def456"), "{got}");
        assert!(
            got.contains("limit=5"),
            "the benign parameter survived: {got}"
        );
        assert!(got.ends_with('"'), "the closing quote survived: {got}");
    }

    /// Redaction must not turn a readable command into one the lexer refuses,
    /// or every redacted sample becomes useless for review.
    #[test]
    fn redaction_leaves_a_command_the_lexer_can_still_read() {
        for raw in [
            r#"curl -sS "http://x/api/v1/tasks?limit=5" | jq '.total'"#,
            r#"GITHUB_TOKEN=ghp_aaaaaaaaaaaaaaaaaaaa git push origin main"#,
            r#"git commit -m "msg" --no-verify && git push"#,
        ] {
            let redacted = redact(raw);
            assert!(
                !matches!(
                    crate::shell::lex(&redacted),
                    crate::shell::Parsed::Opaque(_)
                ),
                "redaction made this unreadable: {redacted}"
            );
        }
    }

    #[test]
    fn a_field_never_contains_a_space() {
        assert!(!field("two words").contains(' '));
        assert_eq!(field(""), "-");
    }

    /// The half a word-at-a-time redactor could not see: the credential is
    /// the NEXT word, not the one carrying the `=`.
    #[test]
    fn a_credential_in_the_following_word_is_redacted_too() {
        for (raw, secret) in [
            ("curl --password s3cr3t https://x", "s3cr3t"),
            (
                "gh auth login --with-token gitlab-abcdefghij",
                "gitlab-abcdefghij",
            ),
            (
                r#"curl -H "Authorization: Bearer eyJhbGciOiJIUzI1NiJ9.body.sig" https://x"#,
                "eyJhbGciOiJIUzI1NiJ9.body.sig",
            ),
            (
                "vault write secret/x api_key=zzz --token hvs.CAESIJx",
                "hvs.CAESIJx",
            ),
        ] {
            let got = redact(raw);
            assert!(
                !got.contains(secret),
                "leaked {secret:?} from {raw:?} → {got}"
            );
        }
    }

    /// …and it must not eat the quote that closes the word, or the sample
    /// stops being a command anybody can read. Same rule `redact_query`
    /// already follows for a secret query parameter.
    #[test]
    fn the_following_word_keeps_what_closes_it() {
        let got = redact(r#"curl -H "Authorization: Bearer abcdefghij" https://x"#);
        assert!(
            got.contains(r#"***""#),
            "the closing quote was swallowed: {got}"
        );
        assert!(
            !matches!(crate::shell::lex(&got), crate::shell::Parsed::Opaque(_)),
            "redaction made this unreadable: {got}"
        );
    }

    /// A flag is not a value. `--token --verbose` must not redact the second
    /// flag and then let the real value through unredacted behind it.
    #[test]
    fn a_flag_after_an_announcement_is_not_the_value() {
        let got = redact("curl --token --verbose https://x");
        assert!(got.contains("--verbose"), "{got}");
    }

    /// The file holds command text. It is created 0600, not 0644 — and an
    /// older one, written before this was true, is narrowed in place.
    #[cfg(unix)]
    #[test]
    fn the_journal_is_not_world_readable() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("greenbelay-mode-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
        fs::create_dir_all(&dir).unwrap();

        let fresh = dir.join("journal.log");
        create_with_header(&fresh).expect("create");
        open_private(&fresh).expect("open");
        let mode = fs::metadata(&fresh).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "a journal we create is ours alone");

        let old = dir.join("legacy.log");
        fs::write(&old, "F 1 x\n").unwrap();
        fs::set_permissions(&old, fs::Permissions::from_mode(0o644)).unwrap();
        open_private(&old).expect("open");
        let mode = fs::metadata(&old).unwrap().permissions().mode() & 0o777;
        assert_eq!(
            mode, 0o600,
            "an existing 0644 journal is narrowed, not left"
        );

        // …but never WIDENED: 0400 is stricter than we ask for and stays.
        let strict = dir.join("strict.log");
        fs::write(&strict, "F 1 x\n").unwrap();
        fs::set_permissions(&strict, fs::Permissions::from_mode(0o400)).unwrap();
        private(&strict, 0o600);
        let mode = fs::metadata(&strict).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o400, "narrowing must never widen");

        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("greenbelay-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
        fs::create_dir_all(&dir).expect("scratch dir");
        dir
    }

    fn rec(ts: u64, tag: &str) -> String {
        format!("F {ts} r deny denied sess repo default {tag}\n")
    }

    #[test]
    fn rotation_keeps_ten_generations_and_every_file_has_a_header() {
        let dir = scratch("rotate");
        let path = dir.join("journal.log");
        let big = "x".repeat(300);
        // ~350 bytes a record, threshold 1000: about 3 records a generation.
        for i in 0..60 {
            append(&path, 1000, &rec(1, &format!("late{i} {big}"))).expect("append");
        }
        let all = paths_of(&path);
        assert_eq!(all.len(), 11, "journal.log + .1..=.10: {all:?}");
        assert!(!generation(&path, 11).exists(), "the oldest was dropped");
        for p in &all {
            let text = fs::read_to_string(p).unwrap();
            assert_eq!(text.lines().next(), Some(FORMAT), "{p:?}");
        }
        // Oldest first: the last path is the live file.
        assert_eq!(all.last(), Some(&path));
        assert!(all[0].ends_with("journal.log.10"));
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    /// A live file that cannot be moved keeps growing: the journal says so
    /// rather than keeping quiet about a broken cap.
    #[test]
    fn a_rotation_that_cannot_move_the_live_file_is_journalled() {
        let dir = scratch("stuck");
        let path = dir.join("journal.log");
        append(&path, 100, &rec(1, &"z".repeat(200))).expect("first");
        // Every generation is a non-empty directory: no rename can land, so
        // the live file stays where it is, past its cap.
        for n in 1..=GENERATIONS {
            fs::create_dir(generation(&path, n)).unwrap();
            fs::write(generation(&path, n).join("x"), "x").unwrap();
        }
        append(&path, 100, &rec(2, "late")).expect("still appends");
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains(" rotate-failed "), "{text}");
        assert!(text.contains(" late"), "{text}");
        assert!(!generation(&path, 0).exists(), "the lock is released");
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn the_tally_reads_every_generation_with_the_floor() {
        let dir = scratch("gens");
        let path = dir.join("journal.log");
        let now = 2_000_000u64;
        let w = |p: &std::path::Path, ts: u64, rule: &str| {
            fs::write(
                p,
                format!("{FORMAT}\nF {ts} {rule} deny denied s r default x\n"),
            )
            .unwrap();
        };
        w(&generation(&path, 3), now - 100, "in-three");
        w(&generation(&path, 9), now - 500_000, "old-nine");
        w(&path, now - 5, "live");
        let seen = tally_in(
            &paths_of(&path),
            &path.with_file_name("rollup.log"),
            100_000,
            now,
        );
        assert_eq!(seen["in-three"].denied, 1);
        assert_eq!(seen["live"].denied, 1);
        assert!(!seen.contains_key("old-nine"), "outside the window");
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    fn gen_with(path: &std::path::Path, n: u32, rows: &[(u64, &str)]) {
        let mut text = format!("{FORMAT}\n");
        for (ts, rule) in rows {
            text.push_str(&format!("F {ts} {rule} deny denied s r default x\n"));
        }
        fs::write(generation(path, n), text).unwrap();
    }

    #[test]
    fn a_rotation_folds_the_oldest_generation_into_the_rollup() {
        let dir = scratch("fold");
        let path = dir.join("journal.log");
        gen_with(&path, GENERATIONS, &[(1_700_000_000, "folded")]);
        append(&path, 100, &rec(1, &"z".repeat(200))).expect("first");
        append(&path, 100, &rec(2, "second")).expect("rotates");
        assert!(!generation(&path, GENERATIONS).exists());
        assert!(generation(&path, 1).exists());
        let rollup = fs::read_to_string(crate::rollup::path_beside(&path)).unwrap();
        assert!(
            rollup.contains("R 2023-11-13 folded deny denied live 1"),
            "{rollup}"
        );
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn a_failed_fold_still_rotates_and_says_so() {
        let dir = scratch("foldfail");
        let path = dir.join("journal.log");
        fs::create_dir(crate::rollup::path_beside(&path)).unwrap();
        gen_with(&path, GENERATIONS, &[(1_700_000_000, "folded")]);
        append(&path, 100, &rec(1, &"z".repeat(200))).expect("first");
        append(&path, 100, &rec(2, "second")).expect("rotates");
        assert!(generation(&path, 1).exists(), "rotated anyway");
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains(" rollup-failed "), "{text}");
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn a_busy_rollup_lock_skips_the_rotation_until_the_next_append() {
        let dir = scratch("foldbusy");
        let path = dir.join("journal.log");
        let lock = dir.join("rollup.log.lock");
        gen_with(&path, GENERATIONS, &[(1_700_000_000, "folded")]);
        append(&path, 250, &rec(1, &"z".repeat(200))).expect("first");
        fs::write(&lock, "").unwrap();
        append(&path, 250, &rec(2, "second")).expect("busy");
        assert!(!generation(&path, 1).exists(), "generations stay unshifted");
        assert!(generation(&path, GENERATIONS).exists());
        fs::remove_file(&lock).unwrap();
        append(&path, 250, &rec(3, "third")).expect("folds and rotates");
        assert!(generation(&path, 1).exists());
        assert!(!generation(&path, GENERATIONS).exists());
        let rollup = fs::read_to_string(crate::rollup::path_beside(&path)).unwrap();
        assert!(rollup.contains(" folded "), "{rollup}");
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn a_rollup_of_another_version_is_reported_and_not_rewritten() {
        let dir = scratch("foldversion");
        let path = dir.join("journal.log");
        let rollup = crate::rollup::path_beside(&path);
        fs::write(&rollup, "greenbelay-rollup-v9\nX future\n").unwrap();
        gen_with(&path, GENERATIONS, &[(1_700_000_000, "folded")]);
        append(&path, 100, &rec(1, &"z".repeat(200))).expect("first");
        append(&path, 100, &rec(2, "second")).expect("rotates");
        let text = fs::read_to_string(&path).unwrap();
        assert!(
            text.contains(" rollup-failed - - - rollup-format-unknown"),
            "{text}"
        );
        assert_eq!(
            fs::read_to_string(&rollup).unwrap(),
            "greenbelay-rollup-v9\nX future\n"
        );
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn a_cut_edge_line_is_reported_at_rotation() {
        let dir = scratch("foldcap");
        let path = dir.join("journal.log");
        let stamps: Vec<(u64, String)> =
            (0..300).map(|i| (1_700_000_000, format!("t{i}"))).collect();
        let rows: Vec<(u64, &str)> = stamps.iter().map(|(ts, tag)| (*ts, tag.as_str())).collect();
        gen_with(&path, GENERATIONS, &rows);
        append(&path, 100, &rec(1, &"z".repeat(200))).expect("first");
        append(&path, 100, &rec(2, "second")).expect("rotates");
        let text = fs::read_to_string(&path).unwrap();
        assert!(
            text.contains(" rollup-capped - - - edge-capped-44"),
            "{text}"
        );
        assert!(!text.contains("rollup-failed"), "{text}");
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn a_future_stamped_record_is_dropped_and_reported() {
        let dir = scratch("foldfuture");
        let path = dir.join("journal.log");
        let ahead = now() + 2 * 86_400;
        gen_with(
            &path,
            GENERATIONS,
            &[(1_700_000_000, "folded"), (ahead, "skewed")],
        );
        append(&path, 100, &rec(1, &"z".repeat(200))).expect("first");
        append(&path, 100, &rec(2, "second")).expect("rotates");
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains(" rollup-failed - - - future-ts-1"), "{text}");
        let rollup = fs::read_to_string(crate::rollup::path_beside(&path)).unwrap();
        assert!(
            rollup.contains(" folded ") && !rollup.contains(" skewed "),
            "{rollup}"
        );
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn a_journal_over_twice_its_cap_rotates_despite_a_busy_lock() {
        let dir = scratch("foldbusy2");
        let path = dir.join("journal.log");
        gen_with(&path, GENERATIONS, &[(1_700_000_000, "folded")]);
        append(&path, 100, &rec(1, &"z".repeat(400))).expect("first");
        fs::write(dir.join("rollup.log.lock"), "").unwrap();
        append(&path, 100, &rec(2, "second")).expect("rotates");
        assert!(generation(&path, 1).exists());
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains(" rollup-failed - - - lock-busy"), "{text}");
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    /// Entry point for the child processes of the test below; a no-op unless
    /// the parent set the environment.
    #[test]
    #[ignore = "a helper: spawned by eight_processes_lose_no_record_and_tear_no_line"]
    fn child_writer() {
        let (Some(p), Some(id)) = (
            std::env::var_os("AMONT_JOURNAL_TEST_PATH"),
            std::env::var("AMONT_JOURNAL_TEST_ID").ok(),
        ) else {
            return;
        };
        for i in 0..120 {
            append(
                std::path::Path::new(&p),
                20_000,
                &rec(1, &format!("w{id}-{i} {}", "y".repeat(100))),
            );
        }
    }

    #[test]
    fn eight_processes_lose_no_record_and_tear_no_line() {
        let dir = scratch("procs");
        let path = dir.join("journal.log");
        let exe = std::env::current_exe().unwrap();
        let kids: Vec<_> = (0..8)
            .map(|id| {
                std::process::Command::new(&exe)
                    .args([
                        "--exact",
                        "--ignored",
                        "journal::tests::child_writer",
                        "--test-threads=1",
                    ])
                    .env("AMONT_JOURNAL_TEST_PATH", &path)
                    .env("AMONT_JOURNAL_TEST_ID", id.to_string())
                    .stdout(std::process::Stdio::null())
                    .spawn()
                    .expect("spawn")
            })
            .collect();
        for mut k in kids {
            assert!(k.wait().unwrap().success());
        }
        let mut found = std::collections::BTreeSet::new();
        for p in paths_of(&path) {
            let text = fs::read_to_string(&p).unwrap();
            // Concurrent too: a file appears with its header already in it.
            assert_eq!(text.lines().next(), Some(FORMAT), "{p:?}");
            for line in text.lines() {
                if line.starts_with("F ") {
                    let f: Vec<&str> = line.split_whitespace().collect();
                    assert!(f.len() >= 9, "torn line {line:?} in {p:?}");
                    found.insert(f[8].to_string());
                }
            }
        }
        assert!(
            paths_of(&path).len() > 2,
            "the threshold was crossed several times"
        );
        for id in 0..8 {
            for i in 0..120 {
                assert!(found.contains(&format!("w{id}-{i}")), "lost w{id}-{i}");
            }
        }
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn tally_counts_rollup_plus_journal_without_shadow_or_double_counting() {
        let dir = std::env::temp_dir().join(format!("greenbelay-tally-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir); // a missing scratch dir is the normal case
        fs::create_dir_all(&dir).unwrap();
        let journal_file = dir.join("journal.log");
        let rollup_file = dir.join("rollup.log");
        // 2023-11-14 is in the week of Monday 2023-11-13.
        let (folded, unfolded) = (1_700_000_000u64, 1_700_000_100u64);
        fs::write(
            &rollup_file,
            format!(
                "{}\nW {folded}\nR 2023-11-13 r deny denied live 3\n\
                 R 2023-11-13 r deny denied shadow 5\n",
                crate::rollup::FORMAT
            ),
        )
        .unwrap();
        let row = |ts: u64, arm: &str| format!("F {ts} r deny denied sess repo default {arm} x\n");
        fs::write(
            &journal_file,
            format!(
                "{}\n{}{}{}",
                FORMAT,
                row(folded - 10, "arm=live"),
                row(unfolded, "arm=live"),
                row(unfolded + 1, "arm=shadow"),
            ),
        )
        .unwrap();
        let seen = tally_in(&[journal_file], &rollup_file, 30 * 86_400, folded + 86_400);
        assert_eq!(
            seen["r"].denied, 4,
            "3 rolled up + 1 unfolded; the row at or below W and both shadows stay out"
        );
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn correction_records_are_counted_apart_and_would_fix_is_no_firing() {
        let mut seen = Seen::default();
        seen.count("deny", "denied", 2);
        seen.count("deny", "would-fix", 2);
        seen.count("fix", "fixed", 3);
        seen.count("fix", "fix-dropped", 1);
        seen.count("fix", "fix-failed", 1);
        assert_eq!(
            (
                seen.denied,
                seen.would_fix,
                seen.fixed,
                seen.fix_dropped,
                seen.fix_failed
            ),
            (2, 2, 3, 1, 1)
        );
        assert_eq!(
            seen.total(),
            6,
            "would-fix and fix-failed sit beside a denied record"
        );
    }
}
