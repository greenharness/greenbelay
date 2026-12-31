//! The weekly roll-up of what the journal saw: `rollup.log`, beside the
//! journal.
//!
//! `journal::rotate` folds the generation it is about to delete into this file
//! first, so firing counts outlive the journal's ten generations. Like the
//! journal it only counts: a wrong read here miscounts and never blocks.
//!
//! Format, one line each, the header first:
//!
//! ```text
//! greenbelay-rollup-v1
//! S <ts>                                       oldest record the first fold saw
//! W <ts>                                       watermark: newest record folded
//! R <week> <rule> <stance> <outcome> <arm> <n> firings; week is the Monday
//! C <week> <tool> <n>                          a closed week's calls, frozen
//! K <week> <rule> <check> <arm> <n>            advised firings of a rule, by `check=`
//! E <ts> <hex>...                              digests of the records folded at second
//!                                              `ts`; read only while `ts` is `W`
//! ```
//!
//! `K` rows count the `advised` firings of an `advise` stance that name a
//! `check=` in their excerpt; they add to the `R` rows and replace none. An
//! older binary carries them through a rewrite as unknown lines.
//!
//! Any other line kind (`L` rows of a later release) is
//! carried through a rewrite unchanged, so an older binary never drops them.
//! A header naming another version is skipped whole: nothing is counted from
//! it and nothing is overwritten.
//!
//! The file is rewritten whole under `rollup.log.lock` (temp file, fsync,
//! rename), never appended, so a crash leaves the old file or the new one.
//!
//! `W` is one second, so records of that second can sit on both sides of a
//! rotation. `E` names the ones already folded (an FNV-1a digest of each record
//! line), so a record at `W` is skipped only when `E` holds its digest. An older
//! binary carries `E` through and moves `W`, which leaves `E` stale and ignored.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::civil;
use crate::journal::{self, Arm, Bucket};

pub const FORMAT: &str = "greenbelay-rollup-v1";

/// Most digests the `E` line holds. A second with more records keeps the first
/// ones in journal order; the rest at that second may count twice.
/// holds-until: a real journal's busiest second passes 16 records (15 in
/// 17,800 on 2026-12-13, the cap is 17 times that).
const MAX_EDGE: usize = 256;

/// Which journal records a roll-up has already folded: every record below its
/// watermark, and at the watermark second those whose digest `E` names, each
/// entry once.
pub(crate) struct Floor {
    watermark: u64,
    pending: Vec<u64>,
}

impl Floor {
    /// Whether a record stamped `ts` with line digest `digest` is already folded.
    pub(crate) fn skips(&mut self, ts: u64, digest: u64) -> bool {
        if ts < self.watermark {
            return true;
        }
        if ts > self.watermark {
            return false;
        }
        match self.pending.iter().position(|d| *d == digest) {
            Some(at) => {
                self.pending.swap_remove(at);
                true
            }
            None => false,
        }
    }
}

/// Weeks of `R` rows kept, newest first.
pub const WEEKS_KEPT: i64 = 104;

const LOCK_STALE_SECS: u64 = 60;
const SECONDS_PER_DAY: u64 = 86_400;
const DAYS_PER_WEEK: i64 = 7;

/// The roll-up that sits beside the journal at `journal_path`.
pub fn path_beside(journal_path: &Path) -> PathBuf {
    journal_path.with_file_name("rollup.log")
}

fn lock_path(rollup: &Path) -> PathBuf {
    let mut name = rollup.as_os_str().to_os_string();
    name.push(".lock");
    PathBuf::from(name)
}

/// One counted bucket: a week's firings of one rule at one stance and outcome.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    /// The Monday of the UTC week.
    pub week: civil::Day,
    pub rule: String,
    pub stance: String,
    pub outcome: String,
    /// The arm stays in the key so a reader drops shadow.
    pub arm: Arm,
}

/// One `K` bucket: a week's advised firings of one rule that named one check.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct CheckKey {
    pub week: civil::Day,
    pub rule: String,
    pub check: String,
    pub arm: Arm,
}

/// One `D` bucket: (UTC day, eight-character session prefix, outcome).
pub type SessionKey = (civil::Day, String, String);

/// The `T` row: the first UTC day whose session counts are complete, and the
/// watermark the last session-counting fold reached. A roll-up watermark above
/// `counted_through` means a fold that does not count sessions (an older
/// binary) ran since.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionCover {
    pub first_day: civil::Day,
    pub counted_through: u64,
}

/// The journal outcome of a record that says a generation was deleted
/// before it was folded.
pub const FOLD_FAILED: &str = "rollup-failed";
/// The journal outcome of a fold that cut the `E` line at [`MAX_EDGE`]. Not a
/// failure and not a loss: the generation was folded and its counts written.
/// Its reason, `edge-capped-<n>`, says `n` digests were cut, so up to `n`
/// records at the watermark second may count twice if it splits again. No
/// action is needed, and no loss scan reads it.
pub const FOLD_CAPPED: &str = "rollup-capped";

/// `D` rows are kept this many days before the newest folded record's day.
pub const SESSION_DAYS_KEPT: i64 = 35;

/// The outcome of a `D` row for a refused command.
pub const DENIED: &str = "denied";
/// The outcome of a `D` row for an advised one.
pub const ADVISED: &str = "advised";

/// Whether a record is counted into a `D` row: a live firing the session was
/// shown (denied or advised), with a session prefix. The fold and the
/// `flagged-sessions` query both count by this, so a record counts the same
/// folded or not.
pub fn counts_for_session(row: &journal::Row) -> bool {
    // The journal writes an empty session as `-`.
    row.arm == Arm::Live
        && !row.session.is_empty()
        && row.session != "-"
        && matches!(
            Bucket::of(&row.stance, &row.outcome),
            Some(Bucket::Denied | Bucket::Advised)
        )
}

/// The UTC day of a Unix timestamp.
pub fn day_of_ts(ts: u64) -> civil::Day {
    civil::Day::try_from(ts / SECONDS_PER_DAY).unwrap_or(civil::Day::MAX)
}

/// The `check=` a record is counted under, if any.
fn check_of<'a>(stance: &str, outcome: &str, check: &'a Option<String>) -> Option<&'a str> {
    if stance == "advise" && outcome == "advised" {
        check.as_deref().filter(|c| !c.is_empty() && *c != "-")
    } else {
        None
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Rollup {
    /// `S`: the oldest record the first fold saw.
    pub covered_since: Option<u64>,
    /// `W`: the newest record timestamp folded so far.
    pub watermark: u64,
    /// `E`: the second the digests in [`Rollup::folded_at`] were folded at.
    folded_at_ts: u64,
    /// `E`: digests of the records folded at `folded_at_ts`, at most
    /// [`MAX_EDGE`]. Read only while `folded_at_ts == watermark`.
    folded_at: Vec<u64>,
    pub rows: BTreeMap<Key, u64>,
    /// `C` rows: calls of one tool in a closed week, frozen the first time the
    /// week is computed and never rescanned.
    pub calls: BTreeMap<(civil::Day, String), u64>,
    /// `K` rows: advised firings by `check=`, per week, rule and arm.
    pub checks: BTreeMap<CheckKey, u64>,
    /// `D` rows: live firings per UTC day, session prefix and outcome
    /// (`denied` or `advised`).
    pub sessions: BTreeMap<SessionKey, u64>,
    /// `T`: where the session counts are complete, and how far they reach.
    pub session_cover: Option<SessionCover>,
    /// Lines of a kind this version does not know, kept in order.
    pub carried: Vec<String>,
    /// Records the last [`Rollup::fold_text`] left out for a timestamp past its
    /// ceiling. Not written to the file.
    pub dropped_future: u64,
    /// Digests the last [`Rollup::fold_text`] cut at [`MAX_EDGE`]: records at
    /// the watermark second that may count twice if the second splits again.
    /// Not written to the file.
    pub edge_cut: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Loaded {
    Rollup(Rollup),
    /// The header named a version this build does not read.
    UnknownVersion(String),
}

/// Why a fold did not happen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FoldError {
    /// `rollup.log.lock` is held by someone else.
    Busy,
    /// An I/O failure; [`FoldError::why`] renders it as one whitespace-free token.
    Io(IoFailure),
}

/// An I/O failure: what kind, and on which file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IoFailure {
    pub kind: std::io::ErrorKind,
    pub path: PathBuf,
}

impl IoFailure {
    fn new(error: &std::io::Error, path: &Path) -> IoFailure {
        IoFailure {
            kind: error.kind(),
            path: path.to_path_buf(),
        }
    }

    /// The kind as one whitespace-free token, as the journal writes it.
    pub fn why(&self) -> String {
        self.kind.to_string().replace(char::is_whitespace, "-")
    }
}

impl FoldError {
    /// The reason as a journal field.
    pub fn why(&self) -> String {
        match self {
            FoldError::Busy => "lock-busy".to_string(),
            FoldError::Io(failure) => failure.why(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Folded {
    Counted,
    /// The roll-up has another format version; nothing was written.
    SkippedUnknownVersion,
    /// Counted, but this many records were stamped more than a day ahead of the
    /// clock and left out, so a skewed clock cannot move the watermark.
    DroppedFuture(u64),
    /// Counted, but the `E` line holds only its first 256 digests: this many
    /// records at the watermark second may count twice if it splits again.
    EdgeCapped(u64),
}

/// Read `path`. A missing or empty file is an empty roll-up; an unreadable one
/// is an `Err` carrying the [`IoFailure`] (kind and path).
pub fn read(path: &Path) -> Result<Loaded, IoFailure> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Loaded::Rollup(Rollup::default()));
        }
        Err(e) => return Err(IoFailure::new(&e, path)),
    };
    Ok(parse(&text))
}

pub fn parse(text: &str) -> Loaded {
    let mut lines = text.lines();
    let Some(header) = lines.next() else {
        return Loaded::Rollup(Rollup::default());
    };
    if header != FORMAT {
        return Loaded::UnknownVersion(header.to_string());
    }
    let mut rollup = Rollup::default();
    for line in lines.filter(|l| !l.trim().is_empty()) {
        if !rollup.take_known(line) {
            rollup.carried.push(line.to_string());
        }
    }
    Loaded::Rollup(rollup)
}

impl Rollup {
    /// The filter for records this roll-up has folded already.
    pub(crate) fn floor(&self) -> Floor {
        let pending = if self.folded_at_ts == self.watermark {
            self.folded_at.clone()
        } else {
            Vec::new()
        };
        Floor {
            watermark: self.watermark,
            pending,
        }
    }

    /// Absorb a line of a kind this version knows; `false` for anything else.
    fn take_known(&mut self, line: &str) -> bool {
        let fields: Vec<&str> = line.split_whitespace().collect();
        match fields.as_slice() {
            ["S", ts] => ts.parse().map(|ts| self.covered_since = Some(ts)).is_ok(),
            ["W", ts] => ts.parse().map(|ts| self.watermark = ts).is_ok(),
            ["E", ts, digests @ ..] => {
                // A malformed `E` is dropped, never carried: a carried copy would
                // be written beside the fresh one.
                let parsed: Option<Vec<u64>> = digests
                    .iter()
                    .map(|d| {
                        d.bytes()
                            .all(|b| b.is_ascii_hexdigit())
                            .then(|| u64::from_str_radix(d, 16).ok())
                            .flatten()
                    })
                    .collect();
                if let (Ok(ts), Some(digests)) = (ts.parse::<u64>(), parsed) {
                    self.folded_at_ts = ts;
                    self.folded_at = digests;
                    self.folded_at.truncate(MAX_EDGE);
                }
                true
            }
            ["R", week, rule, stance, outcome, arm, count] => {
                let (Some(week), Ok(count)) = (civil::day_of(week), count.parse::<u64>()) else {
                    return false;
                };
                let Some(arm) = Arm::from_name(arm) else {
                    return false;
                };
                let key = Key {
                    week,
                    rule: (*rule).to_string(),
                    stance: (*stance).to_string(),
                    outcome: (*outcome).to_string(),
                    arm,
                };
                *self.rows.entry(key).or_default() += count;
                true
            }
            ["K", week, rule, check, arm, count] => {
                let (Some(week), Ok(count), Some(arm)) = (
                    civil::day_of(week),
                    count.parse::<u64>(),
                    Arm::from_name(arm),
                ) else {
                    return false;
                };
                let key = CheckKey {
                    week,
                    rule: (*rule).to_string(),
                    check: (*check).to_string(),
                    arm,
                };
                *self.checks.entry(key).or_default() += count;
                true
            }
            ["D", day, session, outcome, count] => {
                let (Some(day), Ok(count)) = (civil::day_of(day), count.parse::<u64>()) else {
                    return false;
                };
                if *outcome != DENIED && *outcome != ADVISED {
                    return false;
                }
                let key = (day, (*session).to_string(), (*outcome).to_string());
                let total = self.sessions.entry(key).or_default();
                *total = total.saturating_add(count);
                true
            }
            ["T", first_day, counted_through] => {
                let (Some(first_day), Ok(counted_through)) =
                    (civil::day_of(first_day), counted_through.parse::<u64>())
                else {
                    return false;
                };
                self.session_cover = Some(SessionCover {
                    first_day,
                    counted_through,
                });
                true
            }
            ["C", week, tool, count] => {
                let (Some(week), Ok(count)) = (civil::day_of(week), count.parse::<u64>()) else {
                    return false;
                };
                *self.calls.entry((week, (*tool).to_string())).or_default() += count;
                true
            }
            _ => false,
        }
    }

    pub fn render(&self) -> String {
        let mut out = format!("{FORMAT}\n");
        if let Some(ts) = self.covered_since {
            out.push_str(&format!("S {ts}\n"));
        }
        out.push_str(&format!("W {}\n", self.watermark));
        if self.folded_at_ts == self.watermark && !self.folded_at.is_empty() {
            out.push_str(&format!("E {}", self.watermark));
            for digest in self.folded_at.iter().take(MAX_EDGE) {
                out.push_str(&format!(" {digest:x}"));
            }
            out.push('\n');
        }
        for (key, count) in &self.rows {
            out.push_str(&format!(
                "R {} {} {} {} {} {count}\n",
                civil::iso(key.week),
                key.rule,
                key.stance,
                key.outcome,
                key.arm.name()
            ));
        }
        for (key, count) in &self.checks {
            out.push_str(&format!(
                "K {} {} {} {} {count}\n",
                civil::iso(key.week),
                key.rule,
                key.check,
                key.arm.name()
            ));
        }
        for ((week, tool), count) in &self.calls {
            out.push_str(&format!("C {} {tool} {count}\n", civil::iso(*week)));
        }
        if let Some(cover) = self.session_cover {
            out.push_str(&format!(
                "T {} {}\n",
                civil::iso(cover.first_day),
                cover.counted_through
            ));
        }
        for ((day, session, outcome), count) in &self.sessions {
            out.push_str(&format!(
                "D {} {session} {outcome} {count}\n",
                civil::iso(*day)
            ));
        }
        for line in &self.carried {
            out.push_str(line);
            out.push('\n');
        }
        out
    }

    /// Count the journal records in `text` that are newer than the watermark
    /// this roll-up held when the fold began. Returns whether any record was
    /// seen at all. A record stamped after `ceiling` is a skewed clock's: it is
    /// counted in [`Rollup::dropped_future`] and moves neither the watermark nor
    /// the prune cutoff.
    pub fn fold_text(&mut self, text: &str, ceiling: u64) -> bool {
        let floor = self.watermark;
        let mut skip = self.floor();
        let mut counted_at = Vec::<(u64, u64)>::new();
        let mut newest = None::<u64>;
        let mut oldest = None::<u64>;
        let mut oldest_above = None::<u64>;
        let mut newest_loss = None::<u64>;
        self.dropped_future = 0;
        self.edge_cut = 0;
        for row in text.lines().filter_map(journal::fixed_fields) {
            if row.ts > ceiling {
                self.dropped_future += 1;
                continue;
            }
            newest = newest.max(Some(row.ts));
            oldest = Some(oldest.map_or(row.ts, |o| o.min(row.ts)));
            if skip.skips(row.ts, row.digest) {
                continue;
            }
            counted_at.push((row.ts, row.digest));
            oldest_above = Some(oldest_above.map_or(row.ts, |o: u64| o.min(row.ts)));
            if row.outcome == FOLD_FAILED {
                newest_loss = newest_loss.max(Some(row.ts));
            }
            if counts_for_session(&row) {
                let key = (day_of_ts(row.ts), row.session.clone(), row.outcome.clone());
                *self.sessions.entry(key).or_default() += 1;
            }
            // A correction record is no bucket, but `status` counts it, so the
            // fold keeps it; every bucket reader still skips it.
            if Bucket::of(&row.stance, &row.outcome).is_none()
                && journal::FixNote::of(&row.outcome).is_none()
            {
                continue;
            }
            let check = check_of(&row.stance, &row.outcome, &row.check).map(str::to_string);
            let key = Key {
                week: civil::week_start(i64::try_from(row.ts / SECONDS_PER_DAY).unwrap_or(0)),
                rule: row.rule,
                stance: row.stance,
                outcome: row.outcome,
                arm: row.arm,
            };
            if let Some(check) = check {
                let key = CheckKey {
                    week: key.week,
                    rule: key.rule.clone(),
                    check,
                    arm: key.arm,
                };
                *self.checks.entry(key).or_default() += 1;
            }
            *self.rows.entry(key).or_default() += 1;
        }
        let (Some(newest), Some(oldest)) = (newest, oldest) else {
            return false;
        };
        if newest > floor {
            self.folded_at_ts = newest;
            self.folded_at.clear();
        } else if self.folded_at_ts != floor {
            self.folded_at_ts = floor;
            self.folded_at.clear();
        }
        let at = self.folded_at_ts;
        self.folded_at.extend(
            counted_at
                .iter()
                .filter(|(ts, _)| *ts == at)
                .map(|(_, digest)| *digest),
        );
        self.edge_cut = self.folded_at.len().saturating_sub(MAX_EDGE) as u64;
        self.folded_at.truncate(MAX_EDGE);
        self.watermark = self.watermark.max(newest);
        self.covered_since.get_or_insert(oldest);
        self.cover_sessions(floor, oldest_above.unwrap_or(oldest), newest_loss);
        self.prune();
        self.prune_sessions();
        true
    }

    /// Update `T` after a fold that counted sessions above `floor`, the
    /// watermark the fold began from. The first such fold starts the counts
    /// the day after `floor`'s day (that day was folded without sessions), or
    /// at the oldest counted record's day when nothing was folded before. A
    /// fold that finds the watermark past `counted_through` (a fold that did
    /// not count sessions ran in between) restarts them the same way.
    ///
    /// A `rollup-failed` record at `loss` (a generation deleted unfolded)
    /// moves the first day to at least the day after it.
    fn cover_sessions(&mut self, floor: u64, oldest_counted: u64, loss: Option<u64>) {
        let restart = || {
            if floor == 0 {
                day_of_ts(oldest_counted)
            } else {
                day_of_ts(floor).saturating_add(1)
            }
        };
        let first_day = match self.session_cover {
            Some(cover) if cover.counted_through >= floor => cover.first_day,
            _ => restart(),
        };
        let first_day = loss.map_or(first_day, |ts| {
            first_day.max(day_of_ts(ts).saturating_add(1))
        });
        self.session_cover = Some(SessionCover {
            first_day,
            counted_through: self.watermark,
        });
    }

    /// Drop `D` rows older than [`SESSION_DAYS_KEPT`] days before the
    /// watermark's day: the newest record folded, which a fold reaches on the
    /// day it runs.
    fn prune_sessions(&mut self) {
        let cutoff = day_of_ts(self.watermark).saturating_sub(SESSION_DAYS_KEPT);
        self.sessions.retain(|(day, _, _), _| *day >= cutoff);
    }

    /// Drop `R` rows older than [`WEEKS_KEPT`] weeks before the newest one.
    fn prune(&mut self) {
        let newest = self
            .rows
            .keys()
            .map(|k| k.week)
            .chain(self.checks.keys().map(|k| k.week))
            .chain(self.calls.keys().map(|(week, _)| *week))
            .max();
        let Some(newest) = newest else {
            return;
        };
        let cutoff = newest - DAYS_PER_WEEK * (WEEKS_KEPT - 1);
        self.rows.retain(|key, _| key.week >= cutoff);
        self.checks.retain(|key, _| key.week >= cutoff);
        self.calls.retain(|(week, _), _| *week >= cutoff);
    }
}

/// The calls a report divides by: tool name counts per week.
pub type Calls = BTreeMap<civil::Day, BTreeMap<String, u64>>;

/// The tool whose call count is a rule's denominator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Bash,
    Named(&'static str),
    /// The rule fires on several tools: the sum of every tool's calls.
    AnyTool,
    /// No honest tool (a SessionStart or Stop event, an assertion): calls and
    /// rate are unknown, never a division by an unrelated count.
    None,
}

impl Tool {
    /// The JSON `tool` field; `None` is null.
    pub fn label(self) -> Option<&'static str> {
        match self {
            Tool::Bash => Some("Bash"),
            Tool::Named(name) => Some(name),
            Tool::AnyTool => Some("any"),
            Tool::None => None,
        }
    }

    fn calls_in(self, week: &BTreeMap<String, u64>) -> Option<u64> {
        match self {
            Tool::Bash => Some(week.get("Bash").copied().unwrap_or(0)),
            Tool::Named(name) => Some(week.get(name).copied().unwrap_or(0)),
            Tool::AnyTool => Some(week.values().sum()),
            Tool::None => None,
        }
    }
}

/// Every rule and assertion id with the tool its rate divides by. A rule of
/// replay `exact`, `confirm` or `live` is a Bash rule; the ones the backtest
/// calls `not-shell` are named one by one. A test fails for an id of the rule
/// table that has no entry here, so a new rule cannot ship unmapped.
const RULE_TOOLS: &[(&str, Tool)] = &[
    ("pipe-to-tail", Tool::Bash),
    ("bare-stash-pop", Tool::Bash),
    ("pnpm-store-prune", Tool::Bash),
    ("cd-carries-over", Tool::Bash),
    ("gh-pr-merge-auto", Tool::Bash),
    ("block-reinstate", Tool::Bash),
    ("publish-without-skill", Tool::Bash),
    ("forge-merge-by-hand", Tool::Bash),
    ("no-verify", Tool::Bash),
    ("git-add-broad", Tool::Bash),
    ("stale-base", Tool::Bash),
    ("push-preflight", Tool::Bash),
    ("push-preview", Tool::Bash),
    ("plan-review-panel", Tool::Named("ExitPlanMode")),
    ("clear-at-boundary", Tool::None),
    ("plan-phases-open", Tool::None),
    ("handoff-claims", Tool::None),
    ("implementation-review", Tool::Bash),
    ("push-browser-check", Tool::Bash),
    ("features-unsynced", Tool::Bash),
    ("ask-unopened-page", Tool::Named("AskUserQuestion")),
    ("foreground-poll", Tool::Bash),
    ("unbounded-background-push", Tool::Bash),
    ("gui-open-unbounded", Tool::Bash),
    ("sed-in-place", Tool::Bash),
    ("kubectl-gitops", Tool::Bash),
    ("tag-after-commit", Tool::Bash),
    ("chain-with-and", Tool::Bash),
    ("release-tag-push", Tool::Bash),
    ("worktree-remove-force", Tool::Bash),
    ("amend-pushed", Tool::Bash),
    ("branch-force-delete", Tool::Bash),
    ("worktree-isolation", Tool::Bash),
    ("stdin-hang", Tool::Bash),
    ("glob-in-flag-value", Tool::Bash),
    ("glob-no-match", Tool::Bash),
    ("equals-separator", Tool::Bash),
    ("unsplit-expansion", Tool::Bash),
    ("path-operand-missing", Tool::Bash),
    ("stat-bsd-format", Tool::Bash),
    ("pkill-option-after-pattern", Tool::Bash),
    ("whole-file-dump", Tool::Bash),
    ("persisted-output-dump", Tool::AnyTool),
    ("file-reread", Tool::AnyTool),
    ("read-unbounded-large", Tool::Named("Read")),
    ("code-read-not-lsp", Tool::Named("Read")),
    ("symbol-grep-not-lsp", Tool::Bash),
    ("screenshot-in-main-session", Tool::AnyTool),
    ("relais-run-forks", Tool::AnyTool),
    ("agent-preferred-model", Tool::Named("Agent")),
    ("review-without-features", Tool::AnyTool),
    ("lint-suppression-added", Tool::AnyTool),
    ("agent-guidance-written", Tool::AnyTool),
    ("agent-guidance-shape", Tool::AnyTool),
    ("work-overlap", Tool::AnyTool),
    ("greenspotter-written", Tool::AnyTool),
    ("test-output-trimmed", Tool::Bash),
    ("survey-trimmed", Tool::Bash),
    ("workspace-root-write", Tool::Bash),
    ("heavy-build-unqueued", Tool::Bash),
    ("land-detached", Tool::Bash),
    ("suppressions-override", Tool::Bash),
    ("plan-names-no-paths", Tool::Named("ExitPlanMode")),
    ("secret-read", Tool::Bash),
    ("bot-token-reach", Tool::Bash),
    ("push-published", Tool::None),
    ("home-fingerprint-drift", Tool::None),
    ("push-landed", Tool::None),
    ("bug-nudge", Tool::None),
    ("land-retry", Tool::None),
];

/// The tool of a rule or assertion id, `None` for an id with no entry.
pub fn rule_tool(id: &str) -> Option<Tool> {
    RULE_TOOLS
        .iter()
        .find(|(known, _)| *known == id)
        .map(|(_, tool)| *tool)
}

/// Every id [`rule_tool`] knows.
pub fn mapped_ids() -> impl Iterator<Item = &'static str> {
    RULE_TOOLS.iter().map(|(id, _)| *id)
}

/// A held `rollup.log.lock`, released on drop.
struct Lock(PathBuf);

impl Lock {
    /// Try once. A lock older than a minute belongs to a crashed holder and is
    /// removed.
    fn try_take(path: &Path) -> Option<Lock> {
        let mut opts = fs::OpenOptions::new();
        opts.write(true).create_new(true);
        if opts.open(path).is_err() {
            let stale = fs::metadata(path)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|age| age.as_secs() > LOCK_STALE_SECS);
            if !stale || fs::remove_file(path).is_err() || opts.open(path).is_err() {
                return None;
            }
        }
        Some(Lock(path.to_path_buf()))
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0); // a lock file that is already gone is the goal
    }
}

/// Fold the journal generation at `generation` into the roll-up at `rollup`.
/// Tries the lock once and never waits. Counting each record once is the
/// watermark's job, so folding the same generation twice is a no-op.
pub fn fold_generation(generation: &Path, rollup: &Path) -> Result<Folded, FoldError> {
    let _lock = Lock::try_take(&lock_path(rollup)).ok_or(FoldError::Busy)?;
    let text = match fs::read_to_string(generation) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Folded::Counted),
        Err(e) => return Err(FoldError::Io(IoFailure::new(&e, generation))),
    };
    let mut current = match read(rollup).map_err(FoldError::Io)? {
        Loaded::Rollup(current) => current,
        Loaded::UnknownVersion(_) => return Ok(Folded::SkippedUnknownVersion),
    };
    let ceiling = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(u64::MAX, |elapsed| {
            elapsed.as_secs().saturating_add(SECONDS_PER_DAY)
        }); // a clock before the epoch drops nothing
    if current.fold_text(&text, ceiling) {
        write_atomic(rollup, &current.render())
            .map_err(|err| FoldError::Io(IoFailure::new(&err, rollup)))?;
    }
    Ok(match (current.dropped_future, current.edge_cut) {
        (0, 0) => Folded::Counted,
        (0, cut) => Folded::EdgeCapped(cut),
        (rows, _) => Folded::DroppedFuture(rows),
    })
}

/// Write `contents` to a temp file beside `target`, fsync it, rename it over.
/// Leftover temps older than the lock's staleness are removed first; the
/// caller holds the lock.
fn write_atomic(target: &Path, contents: &str) -> std::io::Result<()> {
    static CALLS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    remove_stale_temps(target, &name);
    let temp_sequence = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let temp = target.with_file_name(format!("{name}.new.{}.{temp_sequence}", std::process::id()));
    let written = (|| {
        let mut opts = fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut file = opts.open(&temp)?;
        file.write_all(contents.as_bytes())?;
        file.sync_all()?;
        fs::rename(&temp, target)?;
        // The rename is durable only once its directory entry is.
        // Best effort: the file is in place either way, so a failed sync is
        // not a failed write.
        if let Some(parent) = target.parent().filter(|dir| !dir.as_os_str().is_empty()) {
            let _synced = fs::File::open(parent).and_then(|dir| dir.sync_all());
        }
        Ok(())
    })();
    if written.is_err() {
        let _ = fs::remove_file(&temp); // the write error is what is reported
    }
    written
}

fn remove_stale_temps(target: &Path, name: &str) {
    let Some(dir) = target.parent() else { return };
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let prefix = format!("{name}.new.");
    for entry in entries.flatten() {
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age.as_secs() > LOCK_STALE_SECS);
        if old && entry.file_name().to_string_lossy().starts_with(&prefix) {
            let _ = fs::remove_file(entry.path()); // a temp already gone is the goal
        }
    }
}

/// Why the roll-up could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// The header named a version this build does not read.
    UnknownVersion(String),
    /// An I/O failure; the journal gets its kind as one token.
    Unreadable(IoFailure),
}

/// What the roll-up and the journal hold together.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Counted {
    pub rollup: Rollup,
    pub problem: Option<Problem>,
    /// Journal records newer than the roll-up's watermark: the ones no fold has
    /// counted yet. Both arms; a reader drops shadow.
    pub journal: Vec<journal::Row>,
}

/// Read the journal files, then the roll-up. In that order: a fold that lands
/// between the two reads has its rows in the roll-up and, because the roll-up
/// is read last, its new watermark filters them out of the journal rows, so
/// nothing is counted twice. An unreadable or foreign roll-up counts nothing
/// and filters nothing.
pub fn load(journal_paths: &[PathBuf], rollup_path: &Path) -> Counted {
    let rows = journal::rows_in(journal_paths);
    let (rollup, problem) = match read(rollup_path) {
        Ok(Loaded::Rollup(rollup)) => (rollup, None),
        Ok(Loaded::UnknownVersion(version)) => {
            (Rollup::default(), Some(Problem::UnknownVersion(version)))
        }
        Err(failure) => (Rollup::default(), Some(Problem::Unreadable(failure))),
    };
    let mut floor = rollup.floor();
    Counted {
        journal: rows
            .into_iter()
            .filter(|row| !floor.skips(row.ts, row.digest))
            .collect(),
        rollup,
        problem,
    }
}

/// The first UTC day whose session counts are complete, or `None` when nothing
/// says so (no `T`, nothing folded and an empty journal). The read side of
/// [`Rollup::cover_sessions`]: a watermark past `counted_through` is a fold
/// that did not count sessions, and a `rollup-failed` record not yet folded
/// moves the start past it, as the fold that folds it will.
pub fn session_counts_start(counted: &Counted) -> Option<civil::Day> {
    let watermark = counted.rollup.watermark;
    let loss = counted
        .journal
        .iter()
        .filter(|row| row.outcome == FOLD_FAILED)
        .map(|row| day_of_ts(row.ts).saturating_add(1))
        .max();
    let since = match counted.rollup.session_cover {
        Some(cover) if cover.counted_through >= watermark => Some(cover.first_day),
        Some(_) => Some(day_of_ts(watermark).saturating_add(1)),
        None if watermark == 0 => counted.journal.iter().map(|row| day_of_ts(row.ts)).min(),
        None => Some(day_of_ts(watermark).saturating_add(1)),
    };
    match (since, loss) {
        (Some(since), Some(loss)) => Some(since.max(loss)),
        (since, _) => since,
    }
}

/// The Monday of the UTC week `ts` falls in.
pub fn week_of(ts: u64) -> civil::Day {
    civil::week_start(i64::try_from(ts / SECONDS_PER_DAY).unwrap_or(0))
}

/// The oldest moment the counts reach back to: the roll-up's `S` or the
/// oldest journal record, whichever is older.
pub fn covered_since(counted: &Counted) -> Option<u64> {
    let oldest_journal = counted.journal.iter().map(|row| row.ts).min();
    [counted.rollup.covered_since, oldest_journal]
        .into_iter()
        .flatten()
        .min()
}

/// Closed weeks in `shown` whose calls can be frozen now: no `C` row yet, not
/// before the week of `covered_since`, and within a week of closing, because
/// Claude Code prunes old transcripts.
pub fn freezable_weeks(
    rollup: &Rollup,
    shown: &[civil::Day],
    today: civil::Day,
    covered_since: Option<u64>,
) -> Vec<civil::Day> {
    let Some(first) = covered_since.map(week_of) else {
        return Vec::new();
    };
    shown
        .iter()
        .copied()
        .filter(|&week| {
            let closed = week + DAYS_PER_WEEK <= today;
            let fresh = today < week + 2 * DAYS_PER_WEEK;
            closed
                && fresh
                && week >= first
                && !rollup.calls.keys().any(|(frozen, _)| *frozen == week)
        })
        .collect()
}

/// Freeze `weeks` from `scanned` into the roll-up at `path`. Takes only
/// `rollup.log.lock`, once, and re-reads the file under it so a fold that ran
/// during the scan keeps its rows. A week that gained `C` rows meanwhile is
/// left as it is. Returns the weeks written.
pub fn freeze_calls(
    path: &Path,
    scanned: &Calls,
    weeks: &[civil::Day],
) -> Result<Vec<civil::Day>, FoldError> {
    let _lock = Lock::try_take(&lock_path(path)).ok_or(FoldError::Busy)?;
    let mut current = match read(path).map_err(FoldError::Io)? {
        Loaded::Rollup(current) => current,
        Loaded::UnknownVersion(_) => return Ok(Vec::new()),
    };
    let mut written = Vec::new();
    for &week in weeks {
        let Some(tools) = scanned.get(&week) else {
            continue;
        };
        if current.calls.keys().any(|(frozen, _)| *frozen == week) {
            continue;
        }
        for (tool, count) in tools {
            current.calls.insert((week, tool.clone()), *count);
        }
        written.push(week);
    }
    if !written.is_empty() {
        write_atomic(path, &current.render())
            .map_err(|err| FoldError::Io(IoFailure::new(&err, path)))?;
    }
    Ok(written)
}

/// The calls a report reads: the frozen `C` rows, with `live` filling in any
/// week that has none (the current week, never stored).
pub fn merged_calls(rollup: &Rollup, live: &Calls) -> Calls {
    let mut merged = Calls::new();
    for ((week, tool), count) in &rollup.calls {
        merged
            .entry(*week)
            .or_default()
            .insert(tool.clone(), *count);
    }
    for (week, tools) in live {
        merged.entry(*week).or_insert_with(|| tools.clone());
    }
    merged
}

/// A rule the report covers, and the label `backtest` gives its replay.
#[derive(Debug, Clone, Copy)]
pub struct Known<'a> {
    pub id: &'a str,
    pub replay: &'a str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RuleReport {
    pub rule: String,
    pub denied: u64,
    pub advised: u64,
    pub watched: u64,
    pub unconfirmed: u64,
    /// Correction records (stance `fix`, ADR-0108 notes): `fixed` and
    /// `fix_dropped` are a firing's only record; `would_fix` and `fix_failed`
    /// sit beside another record and are not firings of their own.
    pub fixed: u64,
    pub would_fix: u64,
    pub fix_dropped: u64,
    pub fix_failed: u64,
    pub tool: Tool,
    pub calls: Option<u64>,
    pub replay: String,
    /// Advised firings by `check=`, for the `advise` stance; empty otherwise.
    pub checks: BTreeMap<String, u64>,
}

impl RuleReport {
    pub fn firings(&self) -> u64 {
        self.denied + self.advised + self.watched + self.unconfirmed + self.fixed + self.fix_dropped
    }

    /// Firings per 1,000 calls; unknown when the calls are, and when there are
    /// none to divide by.
    pub fn rate(&self) -> Option<f64> {
        self.calls
            .filter(|calls| *calls > 0)
            .map(|calls| self.firings() as f64 * 1000.0 / calls as f64)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WeekReport {
    pub week: civil::Day,
    pub partial: bool,
    pub rules: Vec<RuleReport>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub covered_since: Option<civil::Day>,
    pub weeks: Vec<WeekReport>,
}

#[derive(Default, Clone, Copy)]
struct Buckets {
    denied: u64,
    advised: u64,
    watched: u64,
    unconfirmed: u64,
    fixed: u64,
    would_fix: u64,
    fix_dropped: u64,
    fix_failed: u64,
}

impl Buckets {
    fn add(&mut self, stance: &str, outcome: &str, count: u64) {
        match Bucket::of(stance, outcome) {
            Some(Bucket::Unconfirmed) => self.unconfirmed += count,
            Some(Bucket::Denied) => self.denied += count,
            Some(Bucket::Advised) => self.advised += count,
            Some(Bucket::Watched) => self.watched += count,
            None => match journal::FixNote::of(outcome) {
                Some(journal::FixNote::Fixed) => self.fixed += count,
                Some(journal::FixNote::WouldFix) => self.would_fix += count,
                Some(journal::FixNote::Dropped) => self.fix_dropped += count,
                Some(journal::FixNote::Failed) => self.fix_failed += count,
                None => {}
            },
        }
    }
}

/// Weeks to show, newest first: the current one, then `closed` closed weeks, or
/// with `None` every week back to the first one with any data.
pub fn weeks_shown(
    counted: &Counted,
    calls: &Calls,
    today: civil::Day,
    closed: Option<usize>,
) -> Vec<civil::Day> {
    let current = civil::week_start(today);
    let earliest = match closed {
        Some(count) => current - DAYS_PER_WEEK * i64::try_from(count).unwrap_or(0),
        None => counted
            .rollup
            .rows
            .keys()
            .map(|key| key.week)
            .chain(counted.journal.iter().map(|row| week_of(row.ts)))
            .chain(calls.keys().copied())
            .chain(covered_since(counted).map(week_of))
            .min()
            .unwrap_or(current)
            .min(current),
    };
    let mut weeks = Vec::new();
    let mut week = current;
    while week >= earliest {
        weeks.push(week);
        week -= DAYS_PER_WEEK;
    }
    weeks
}

/// The report for `weeks` (newest first): one row per week and known rule,
/// live arm only.
pub fn build(
    counted: &Counted,
    calls: &Calls,
    known: &[Known],
    today: civil::Day,
    weeks: &[civil::Day],
) -> Report {
    let mut firings: BTreeMap<(civil::Day, &str), Buckets> = BTreeMap::new();
    for (key, count) in &counted.rollup.rows {
        if key.arm == Arm::Live {
            firings
                .entry((key.week, key.rule.as_str()))
                .or_default()
                .add(&key.stance, &key.outcome, *count);
        }
    }
    for row in &counted.journal {
        if row.arm == Arm::Live
            && (Bucket::of(&row.stance, &row.outcome).is_some()
                || journal::FixNote::of(&row.outcome).is_some())
        {
            firings
                .entry((week_of(row.ts), row.rule.as_str()))
                .or_default()
                .add(&row.stance, &row.outcome, 1);
        }
    }
    let mut checks: BTreeMap<(civil::Day, &str), BTreeMap<String, u64>> = BTreeMap::new();
    for (key, count) in &counted.rollup.checks {
        if key.arm == Arm::Live {
            *checks
                .entry((key.week, key.rule.as_str()))
                .or_default()
                .entry(key.check.clone())
                .or_default() += count;
        }
    }
    for row in &counted.journal {
        if row.arm == Arm::Live {
            if let Some(check) = check_of(&row.stance, &row.outcome, &row.check) {
                *checks
                    .entry((week_of(row.ts), row.rule.as_str()))
                    .or_default()
                    .entry(check.to_string())
                    .or_default() += 1;
            }
        }
    }
    let since = covered_since(counted);
    let first_week = since.map(week_of);
    let current = civil::week_start(today);
    let weeks = weeks
        .iter()
        .map(|&week| {
            // Firings are counted from `S` on, so a week that starts before it
            // is divided by a whole week of calls only if its rate is left out.
            let starts_before_coverage = Some(week) == first_week
                && since.is_some_and(|ts| ts > u64::try_from(week).unwrap_or(0) * SECONDS_PER_DAY);
            let partial = week == current || starts_before_coverage;
            let rules = known
                .iter()
                .map(|rule| {
                    let tool = rule_tool(rule.id).unwrap_or(Tool::None);
                    let found = firings.get(&(week, rule.id)).copied().unwrap_or_default();
                    RuleReport {
                        rule: rule.id.to_string(),
                        denied: found.denied,
                        advised: found.advised,
                        watched: found.watched,
                        unconfirmed: found.unconfirmed,
                        fixed: found.fixed,
                        would_fix: found.would_fix,
                        fix_dropped: found.fix_dropped,
                        fix_failed: found.fix_failed,
                        tool,
                        calls: if starts_before_coverage {
                            None
                        } else {
                            calls.get(&week).and_then(|tools| tool.calls_in(tools))
                        },
                        replay: rule.replay.to_string(),
                        checks: checks.get(&(week, rule.id)).cloned().unwrap_or_default(),
                    }
                })
                .collect();
            WeekReport {
                week,
                partial,
                rules,
            }
        })
        .collect();
    Report {
        covered_since: since.map(|ts| i64::try_from(ts / SECONDS_PER_DAY).unwrap_or(0)),
        weeks,
    }
}

impl Report {
    /// The `--json` document; its field names are public interface.
    pub fn to_json(&self) -> String {
        use serde_json::json;
        let weeks: Vec<_> = self
            .weeks
            .iter()
            .map(|week| {
                let rules: Vec<_> = week
                    .rules
                    .iter()
                    .map(|rule| {
                        json!({
                            "rule": rule.rule,
                            "firings": rule.firings(),
                            "denied": rule.denied,
                            "advised": rule.advised,
                            "watched": rule.watched,
                            "unconfirmed": rule.unconfirmed,
                            "fixed": rule.fixed,
                            "would_fix": rule.would_fix,
                            "fix_dropped": rule.fix_dropped,
                            "fix_failed": rule.fix_failed,
                            "tool": rule.tool.label(),
                            "calls": rule.calls,
                            "rate": rule.rate().map(|rate| (rate * 10.0).round() / 10.0),
                            "replay": rule.replay,
                            "checks": rule.checks,
                        })
                    })
                    .collect();
                json!({
                    "week": civil::iso(week.week),
                    "partial": week.partial,
                    "rules": rules,
                })
            })
            .collect();
        json!({
            "format": FORMAT,
            "covered_since": self.covered_since.map(civil::iso),
            "weeks": weeks,
        })
        .to_string()
    }

    /// The text table: `week rule firings calls rate/1000`, a row fits in 80
    /// columns while `rule_width` is the rule table's `ui::id_column`.
    pub fn to_text(&self, rule_width: usize) -> String {
        let mut out = format!(
            "{:<22}{:<rule_width$}{:>8}{:>8}{:>10}\n",
            "week", "rule", "firings", "calls", "rate/1000"
        );
        for week in &self.weeks {
            let label = if week.partial {
                format!("{} (partial)", civil::iso(week.week))
            } else {
                civil::iso(week.week)
            };
            for rule in &week.rules {
                let calls = rule
                    .calls
                    .map_or("-".to_string(), |count| count.to_string());
                let rate = rule
                    .rate()
                    .map_or("-".to_string(), |rate| format!("{rate:.1}"));
                out.push_str(&format!(
                    "{label:<22}{:<rule_width$}{:>8}{calls:>8}{rate:>10}\n",
                    rule.rule,
                    rule.firings()
                ));
            }
        }
        if self
            .weeks
            .iter()
            .flat_map(|week| &week.rules)
            .any(|rule| rule.fixed + rule.would_fix + rule.fix_dropped + rule.fix_failed > 0)
        {
            out.push_str(
                "fix rows: firings count fixed and fix-dropped; split in greenbelay rollup --json\n",
            );
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("greenbelay-rollup-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir); // a missing scratch dir is the normal case
        fs::create_dir_all(&dir).expect("scratch dir");
        dir
    }

    /// 2023-11-14 22:13:20 UTC, a Tuesday; its week starts Monday 2023-11-13.
    const TUESDAY: u64 = 1_700_000_000;
    const MONDAY_DAY: civil::Day = 19_674;

    fn generation_text(rows: &[(u64, &str, &str)]) -> String {
        let mut text = format!("{}\n", journal::FORMAT);
        for (ts, rule, arm) in rows {
            text.push_str(&format!(
                "F {ts} {rule} deny denied sess repo default {arm} x\n"
            ));
        }
        text
    }

    fn live_count(rollup: &Rollup, rule: &str) -> u64 {
        rollup
            .rows
            .iter()
            .filter(|(k, _)| k.rule == rule && k.arm == Arm::Live)
            .map(|(_, n)| n)
            .sum()
    }

    fn load(path: &Path) -> Rollup {
        match read(path).expect("readable") {
            Loaded::Rollup(r) => r,
            Loaded::UnknownVersion(v) => panic!("unknown version {v}"),
        }
    }

    #[test]
    fn a_fold_counts_each_record_once_across_rotations_and_a_refold() {
        let dir = scratch("once");
        let rollup = dir.join("rollup.log");
        let first = dir.join("first");
        let second = dir.join("second");
        fs::write(
            &first,
            generation_text(&[(TUESDAY, "r", "arm=live"), (TUESDAY + 1, "r", "arm=live")]),
        )
        .unwrap();
        fs::write(&second, generation_text(&[(TUESDAY + 5, "r", "arm=live")])).unwrap();

        fold_generation(&first, &rollup).expect("first");
        assert_eq!(live_count(&load(&rollup), "r"), 2);
        fold_generation(&second, &rollup).expect("second");
        assert_eq!(live_count(&load(&rollup), "r"), 3);
        // A crash between the roll-up rename and the journal rename folds the
        // same generations again.
        fold_generation(&first, &rollup).expect("refold first");
        fold_generation(&second, &rollup).expect("refold second");
        let after = load(&rollup);
        assert_eq!(live_count(&after, "r"), 3);
        assert_eq!(after.watermark, TUESDAY + 5);
        assert_eq!(after.covered_since, Some(TUESDAY));
        assert!(after.rows.keys().all(|k| k.week == MONDAY_DAY));
        assert!(!lock_path(&rollup).exists(), "the lock is released");
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    fn check_text(rows: &[(u64, &str, &str, &str)]) -> String {
        let mut text = format!("{}\n", journal::FORMAT);
        for (ts, stance, outcome, excerpt) in rows {
            text.push_str(&format!(
                "F {ts} push-browser-check {stance} {outcome} sess repo default arm=live {excerpt}\n"
            ));
        }
        text
    }

    #[test]
    fn advised_rows_of_the_advise_stance_keep_their_check() {
        let dir = scratch("checks");
        let rollup = dir.join("rollup.log");
        let generation = dir.join("gen");
        fs::write(
            &generation,
            check_text(&[
                (TUESDAY, "advise", "advised", "tree=ab check=missing"),
                (TUESDAY + 1, "advise", "advised", "tree=cd check=missing"),
                (TUESDAY + 2, "advise", "advised", "tree=ef check=stale"),
                (TUESDAY + 3, "advise", "advised", "tree=- check=unknown"),
                (TUESDAY + 4, "deny", "denied", "tree=gh check=missing"),
                (TUESDAY + 5, "advise", "advised", "no-check-here"),
                (TUESDAY + 6, "advise", "advised", "tree=xy check="),
            ]),
        )
        .unwrap();
        fold_generation(&generation, &rollup).expect("fold");
        let loaded = load(&rollup);
        let count = |check: &str| {
            loaded
                .checks
                .iter()
                .filter(|(k, _)| k.check == check && k.week == MONDAY_DAY)
                .map(|(_, n)| n)
                .sum::<u64>()
        };
        assert_eq!(
            (count("missing"), count("stale"), count("unknown")),
            (2, 1, 1)
        );
        assert_eq!(loaded.checks.len(), 3, "deny and check-less rows add none");
        assert_eq!(
            live_count(&loaded, "push-browser-check"),
            7,
            "R rows are unchanged"
        );
        let before = fs::read_to_string(&rollup).unwrap();
        fold_generation(&generation, &rollup).expect("refold");
        assert_eq!(fs::read_to_string(&rollup).unwrap(), before);
        assert!(before.contains("K 2023-11-13 push-browser-check missing live 2\n"));
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn the_report_and_json_carry_checks_for_live_advise_rows() {
        let mut rollup = Rollup::default();
        rollup.fold_text(
            &check_text(&[
                (TUESDAY, "advise", "advised", "tree=ab check=missing"),
                (TUESDAY + 1, "advise", "advised", "tree=cd check=-"),
                (TUESDAY + 2, "advise", "advised", "tree=ef"),
            ]),
            TUESDAY + 100,
        );
        let unfolded = |arm: &str| {
            journal::fixed_fields(&format!(
                "F {} push-browser-check advise advised sess repo default {arm} tree=gh check=missing",
                TUESDAY + 50
            ))
            .expect("a record")
        };
        let counted = Counted {
            rollup,
            journal: vec![unfolded("arm=live"), unfolded("arm=shadow")],
            ..Default::default()
        };
        let known = [Known {
            id: "push-browser-check",
            replay: "none",
        }];
        let report = build(
            &counted,
            &Calls::new(),
            &known,
            MONDAY_DAY + 1,
            &[MONDAY_DAY],
        );
        let checks = &report.weeks[0].rules[0].checks;
        assert_eq!(checks.len(), 1);
        assert_eq!(
            checks["missing"], 2,
            "one folded, one unfolded; shadow dropped"
        );
        let json: serde_json::Value = serde_json::from_str(&report.to_json()).unwrap();
        assert_eq!(json["weeks"][0]["rules"][0]["checks"]["missing"], 2);
    }

    #[test]
    fn fix_rows_count_in_the_report_folded_and_raw() {
        let mut rollup = Rollup::default();
        rollup.fold_text(
            &check_text(&[
                (TUESDAY, "deny", "denied", "-"),
                (TUESDAY + 1, "fix", "fixed", "-"),
                (TUESDAY + 2, "advise", "would-fix", "-"),
                (TUESDAY + 3, "fix", "fix-dropped", "-"),
                (TUESDAY + 4, "deny", "fix-failed", "-"),
            ]),
            TUESDAY + 100,
        );
        let raw = |outcome: &str| {
            journal::fixed_fields(&format!(
                "F {} push-browser-check fix {outcome} sess repo default arm=live",
                TUESDAY + 50
            ))
            .expect("a record")
        };
        let counted = Counted {
            rollup,
            journal: vec![
                raw("fixed"),
                raw("would-fix"),
                raw("fix-dropped"),
                raw("fix-failed"),
            ],
            ..Default::default()
        };
        let known = [Known {
            id: "push-browser-check",
            replay: "none",
        }];
        let report = build(
            &counted,
            &Calls::new(),
            &known,
            MONDAY_DAY + 1,
            &[MONDAY_DAY],
        );
        let rule = &report.weeks[0].rules[0];
        assert_eq!(
            (
                rule.fixed,
                rule.would_fix,
                rule.fix_dropped,
                rule.fix_failed
            ),
            (2, 2, 2, 2)
        );
        assert_eq!(rule.firings(), 1 + 2 + 2, "denied + fixed + fix-dropped");
        let json: serde_json::Value = serde_json::from_str(&report.to_json()).unwrap();
        let row = &json["weeks"][0]["rules"][0];
        assert_eq!(row["fixed"], 2);
        assert_eq!(row["fix_failed"], 2);
        assert_eq!(row["firings"], 5);
        assert!(report.to_text(20).contains("greenbelay rollup --json"));
        assert!(!report.to_json().contains("greenbelay rollup --json"));
    }

    #[test]
    fn a_rollup_without_k_rows_still_reads_and_k_rows_survive_a_rewrite() {
        let old = format!("{FORMAT}\nW 5\nR 2023-11-13 r advise advised live 3\n");
        let Loaded::Rollup(parsed) = parse(&old) else {
            panic!("old rollup must parse");
        };
        assert!(parsed.checks.is_empty());
        assert_eq!(parsed.rows.len(), 1);
        assert_eq!(parsed.render(), old);
        let new = format!("{old}K 2023-11-13 r missing live 3\n");
        let Loaded::Rollup(parsed) = parse(&new) else {
            panic!("new rollup must parse");
        };
        assert_eq!(parsed.render(), new);
    }

    #[test]
    fn shadow_rows_do_not_reach_the_live_keys() {
        let dir = scratch("shadow");
        let rollup = dir.join("rollup.log");
        let gen = dir.join("gen");
        fs::write(
            &gen,
            generation_text(&[(TUESDAY, "r", "arm=live"), (TUESDAY + 1, "r", "arm=shadow")]),
        )
        .unwrap();
        fold_generation(&gen, &rollup).expect("fold");
        assert_eq!(live_count(&load(&rollup), "r"), 1);
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn unknown_line_kinds_survive_a_fold() {
        let dir = scratch("carry");
        let rollup = dir.join("rollup.log");
        let gen = dir.join("gen");
        fs::write(
            &rollup,
            format!("{FORMAT}\nW 5\nC 2023-11-13 Bash 41210\nL 9 lost\n"),
        )
        .unwrap();
        fs::write(&gen, generation_text(&[(TUESDAY, "r", "arm=live")])).unwrap();
        fold_generation(&gen, &rollup).expect("fold");
        let text = fs::read_to_string(&rollup).unwrap();
        assert!(text.contains("\nC 2023-11-13 Bash 41210\n"), "{text}");
        assert!(text.contains("\nL 9 lost\n"), "{text}");
        assert!(text.contains("R 2023-11-13 r deny denied live 1"), "{text}");
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn an_unknown_header_version_is_skipped_untouched() {
        let dir = scratch("version");
        let rollup = dir.join("rollup.log");
        let gen = dir.join("gen");
        let original = "greenbelay-rollup-v2\nR whatever\n";
        fs::write(&rollup, original).unwrap();
        fs::write(&gen, generation_text(&[(TUESDAY, "r", "arm=live")])).unwrap();
        assert_eq!(
            fold_generation(&gen, &rollup),
            Ok(Folded::SkippedUnknownVersion)
        );
        assert_eq!(fs::read_to_string(&rollup).unwrap(), original);
        assert_eq!(
            read(&rollup),
            Ok(Loaded::UnknownVersion("greenbelay-rollup-v2".to_string()))
        );
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn a_held_lock_is_busy() {
        let dir = scratch("lock");
        let rollup = dir.join("rollup.log");
        let gen = dir.join("gen");
        fs::write(&gen, generation_text(&[(TUESDAY, "r", "arm=live")])).unwrap();
        fs::write(lock_path(&rollup), "").unwrap();
        assert_eq!(fold_generation(&gen, &rollup), Err(FoldError::Busy));
        assert!(
            lock_path(&rollup).exists(),
            "a busy lock is not ours to remove"
        );
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn a_stale_lock_is_taken() {
        let dir = scratch("stale");
        let rollup = dir.join("rollup.log");
        let gen = dir.join("gen");
        fs::write(&gen, generation_text(&[(TUESDAY, "r", "arm=live")])).unwrap();
        let lock = fs::File::create(lock_path(&rollup)).unwrap();
        lock.set_modified(
            std::time::SystemTime::now() - std::time::Duration::from_secs(LOCK_STALE_SECS + 5),
        )
        .unwrap();
        assert_eq!(fold_generation(&gen, &rollup), Ok(Folded::Counted));
        assert_eq!(live_count(&load(&rollup), "r"), 1);
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn a_future_record_neither_counts_nor_moves_the_watermark() {
        let mut rollup = Rollup::default();
        let text = generation_text(&[(TUESDAY, "r", "arm=live"), (TUESDAY * 3, "r", "arm=live")]);
        assert!(rollup.fold_text(&text, TUESDAY + SECONDS_PER_DAY));
        assert_eq!(rollup.dropped_future, 1);
        assert_eq!(rollup.watermark, TUESDAY);
        assert_eq!(live_count(&rollup, "r"), 1);
    }

    #[test]
    fn an_unreadable_rollup_is_an_io_failure() {
        let dir = scratch("unreadable");
        let rollup = dir.join("rollup.log");
        fs::create_dir(&rollup).unwrap();
        let gen = dir.join("gen");
        fs::write(&gen, generation_text(&[(TUESDAY, "r", "arm=live")])).unwrap();
        assert!(matches!(
            fold_generation(&gen, &rollup),
            Err(FoldError::Io(_))
        ));
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn only_a_hundred_and_four_weeks_are_kept() {
        let mut rollup = Rollup::default();
        let week = 7 * SECONDS_PER_DAY;
        let start = TUESDAY - 110 * week;
        let mut text = format!("{}\n", journal::FORMAT);
        for i in 0..=110 {
            text.push_str(&format!(
                "F {} r deny denied s repo default x\n",
                start + i * week
            ));
        }
        rollup.fold_text(&text, u64::MAX);
        let weeks: std::collections::BTreeSet<_> = rollup.rows.keys().map(|k| k.week).collect();
        assert_eq!(weeks.len(), 104);
    }

    fn transcript_line(id: &str, tool: &str, day: &str, is_sidechain: &str) -> String {
        format!(
            "{{\"timestamp\":\"{day}T10:00:00.000Z\",\"sessionId\":\"s\",\"cwd\":\"/p\",\
             \"isSidechain\":{is_sidechain},\"message\":{{\"content\":[{{\"type\":\"tool_use\",\
             \"id\":\"{id}\",\"name\":\"{tool}\",\"input\":{{}}}}]}}}}\n"
        )
    }

    /// A tool call in the main conversation's transcript.
    fn call_line(id: &str, tool: &str, day: &str) -> String {
        transcript_line(id, tool, day, "false")
    }

    /// A tool call in a subagent's transcript.
    fn sidechain_call_line(id: &str, tool: &str, day: &str) -> String {
        transcript_line(id, tool, day, "true")
    }

    fn transcript_roots(dir: &Path) -> crate::transcript::Roots {
        crate::transcript::Roots {
            dirs: vec![dir.join("projects")],
            how: crate::transcript::Discovery::Explicit,
        }
    }

    #[test]
    fn a_subagent_transcripts_calls_are_counted() {
        let dir = scratch("subagent");
        let sub = dir.join("projects/p/s/subagents");
        fs::create_dir_all(&sub).unwrap();
        fs::write(
            dir.join("projects/p/s.jsonl"),
            call_line("t1", "Bash", "2023-11-14"),
        )
        .unwrap();
        fs::write(
            sub.join("agent-a.jsonl"),
            format!(
                "{}{}",
                sidechain_call_line("t2", "Bash", "2023-11-15"),
                sidechain_call_line("t3", "Read", "2023-11-15")
            ),
        )
        .unwrap();
        let calls = crate::transcript::calls_by_week(&transcript_roots(&dir), None)
            .unwrap()
            .weeks;
        let week = &calls[&MONDAY_DAY];
        assert_eq!(week["Bash"], 2, "the subagent's Bash call counts");
        assert_eq!(week["Read"], 1);
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn a_closed_weeks_calls_are_frozen_and_not_recomputed() {
        let dir = scratch("freeze");
        let rollup = dir.join("rollup.log");
        fs::create_dir_all(dir.join("projects/p")).unwrap();
        let transcript = dir.join("projects/p/s.jsonl");
        fs::write(&transcript, call_line("t1", "Bash", "2023-11-14")).unwrap();
        let today = MONDAY_DAY + 8;
        let roots = transcript_roots(&dir);

        let empty = Rollup::default();
        let shown = [MONDAY_DAY];
        let covered = Some(TUESDAY);
        assert_eq!(freezable_weeks(&empty, &shown, today, covered), shown);
        let scanned = crate::transcript::calls_by_week(&roots, None)
            .unwrap()
            .weeks;
        assert_eq!(
            freeze_calls(&rollup, &scanned, &shown),
            Ok(vec![MONDAY_DAY])
        );

        fs::write(
            &transcript,
            format!(
                "{}{}",
                call_line("t1", "Bash", "2023-11-14"),
                call_line("t2", "Bash", "2023-11-15")
            ),
        )
        .unwrap();
        let frozen = load(&rollup);
        assert!(
            freezable_weeks(&frozen, &shown, today, covered).is_empty(),
            "a week with C rows is never rescanned"
        );
        let rescanned = crate::transcript::calls_by_week(&roots, None)
            .unwrap()
            .weeks;
        assert_eq!(
            rescanned[&MONDAY_DAY]["Bash"], 2,
            "the transcript did change"
        );
        assert_eq!(freeze_calls(&rollup, &rescanned, &shown), Ok(Vec::new()));
        let merged = merged_calls(&load(&rollup), &rescanned);
        assert_eq!(merged[&MONDAY_DAY]["Bash"], 1, "the frozen count holds");
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn a_week_is_not_frozen_late_or_before_coverage() {
        let empty = Rollup::default();
        let shown = [MONDAY_DAY];
        // Computed two weeks after closing: the transcripts may be pruned.
        assert!(freezable_weeks(&empty, &shown, MONDAY_DAY + 14, Some(TUESDAY)).is_empty());
        // Before the week of the first fold's oldest record.
        let later = TUESDAY + 14 * SECONDS_PER_DAY;
        assert!(freezable_weeks(&empty, &shown, MONDAY_DAY + 8, Some(later)).is_empty());
        // The open week is never frozen.
        assert!(freezable_weeks(&empty, &shown, MONDAY_DAY + 3, Some(TUESDAY)).is_empty());
    }

    #[test]
    fn rule_tool_covers_the_ids_it_lists_once() {
        let mut ids: Vec<&str> = mapped_ids().collect();
        let total = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), total, "an id is mapped twice");
        assert_eq!(rule_tool("pipe-to-tail"), Some(Tool::Bash));
        assert_eq!(rule_tool("no-such-rule"), None);
    }

    fn report_for(rows: &[(&str, u64)], calls: Option<u64>) -> Report {
        let mut counted = Counted::default();
        for (rule, count) in rows {
            counted.rollup.rows.insert(
                Key {
                    week: MONDAY_DAY,
                    rule: (*rule).to_string(),
                    stance: "deny".to_string(),
                    outcome: "denied".to_string(),
                    arm: Arm::Live,
                },
                *count,
            );
        }
        let mut all = Calls::new();
        if let Some(count) = calls {
            all.entry(MONDAY_DAY)
                .or_default()
                .insert("Bash".to_string(), count);
        }
        let known = [
            Known {
                id: "pipe-to-tail",
                replay: "exact",
            },
            Known {
                id: "clear-at-boundary",
                replay: "none",
            },
        ];
        build(&counted, &all, &known, MONDAY_DAY + 8, &[MONDAY_DAY])
    }

    #[test]
    fn a_rate_is_unknown_when_calls_are_unknown_or_zero_and_json_has_no_nan() {
        let report = report_for(&[("pipe-to-tail", 3), ("clear-at-boundary", 2)], Some(1000));
        let rules = &report.weeks[0].rules;
        assert_eq!(rules[0].rate(), Some(3.0));
        assert_eq!(rules[1].calls, None, "a rule with no tool has no calls");
        assert_eq!(rules[1].rate(), None);
        let none = report_for(&[("pipe-to-tail", 3)], None);
        assert_eq!(none.weeks[0].rules[0].calls, None);
        let zero = report_for(&[("pipe-to-tail", 3)], Some(0));
        assert_eq!(zero.weeks[0].rules[0].rate(), None);
        let json = zero.to_json();
        assert!(
            json.contains("\"rate\":null") && json.contains("\"calls\":0"),
            "{json}"
        );
        assert!(!json.contains("NaN") && !json.contains("inf"), "{json}");
        assert!(
            json.contains("\"tool\":\"Bash\"") && json.contains("\"tool\":null"),
            "{json}"
        );
    }

    #[test]
    fn a_week_starting_before_coverage_prints_no_calls() {
        let mut counted = Counted::default();
        // Coverage starts on the Wednesday of the Monday's week.
        counted.rollup.covered_since =
            Some(MONDAY_DAY as u64 * SECONDS_PER_DAY + 2 * SECONDS_PER_DAY);
        let mut all = Calls::new();
        all.entry(MONDAY_DAY)
            .or_default()
            .insert("Bash".to_string(), 500);
        let known = [Known {
            id: "pipe-to-tail",
            replay: "exact",
        }];
        let report = build(&counted, &all, &known, MONDAY_DAY + 8, &[MONDAY_DAY]);
        assert!(report.weeks[0].partial);
        assert_eq!(report.weeks[0].rules[0].calls, None);
        assert!(report.to_json().contains("\"rate\":null"));
    }

    #[cfg(unix)]
    #[test]
    fn an_unreadable_transcript_is_counted_so_nothing_is_frozen() {
        use std::os::unix::fs::PermissionsExt;
        let dir = scratch("unreadable-transcript");
        fs::create_dir_all(dir.join("projects/p")).unwrap();
        let locked = dir.join("projects/p/locked.jsonl");
        fs::write(&locked, call_line("t1", "Bash", "2023-11-14")).unwrap();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
        let scanned = crate::transcript::calls_by_week(&transcript_roots(&dir), None).unwrap();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o600)).unwrap();
        // Running as root reads the file anyway: nothing to assert then.
        if scanned.weeks.is_empty() {
            assert_eq!(scanned.unreadable, 1);
        }
    }

    #[test]
    fn a_transcript_older_than_the_floor_is_not_read() {
        let dir = scratch("mtime-floor");
        fs::create_dir_all(dir.join("projects/p")).unwrap();
        let old = dir.join("projects/p/old.jsonl");
        fs::write(&old, call_line("t1", "Bash", "2023-11-14")).unwrap();
        let long_ago = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000);
        fs::File::options()
            .write(true)
            .open(&old)
            .unwrap()
            .set_modified(long_ago)
            .unwrap();
        let skipped =
            crate::transcript::calls_by_week(&transcript_roots(&dir), Some(MONDAY_DAY)).unwrap();
        assert!(skipped.weeks.is_empty(), "{:?}", skipped.weeks);
        let read = crate::transcript::calls_by_week(&transcript_roots(&dir), None).unwrap();
        assert_eq!(read.weeks[&MONDAY_DAY]["Bash"], 1);
    }

    #[test]
    fn a_text_row_fits_in_eighty_columns() {
        let width = mapped_ids().map(str::len).max().unwrap_or(0) + 2;
        let mut report = report_for(&[("pipe-to-tail", 3_116)], Some(41_210));
        report.weeks[0].partial = true;
        for line in report.to_text(width).lines() {
            assert!(line.chars().count() <= 80, "`{line}` is wider than 80");
        }
    }

    #[test]
    fn a_fold_during_a_freeze_keeps_both_sets_of_rows() {
        let dir = scratch("interleave");
        let rollup = dir.join("rollup.log");
        let gen = dir.join("gen");
        fs::write(&gen, generation_text(&[(TUESDAY, "r", "arm=live")])).unwrap();
        // The freeze reads the file only once it holds the lock, so a fold that
        // landed during the scan is in what it rewrites.
        fold_generation(&gen, &rollup).expect("fold");
        let mut scanned = Calls::new();
        scanned
            .entry(MONDAY_DAY)
            .or_default()
            .insert("Bash".to_string(), 7);
        freeze_calls(&rollup, &scanned, &[MONDAY_DAY]).expect("freeze");
        let after = load(&rollup);
        assert_eq!(live_count(&after, "r"), 1);
        assert_eq!(after.calls[&(MONDAY_DAY, "Bash".to_string())], 7);
        assert!(!lock_path(&rollup).exists(), "the lock is released");
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    const DAY: u64 = SECONDS_PER_DAY;

    fn session_line(ts: u64, session: &str, stance: &str, outcome: &str, arm: &str) -> String {
        format!("F {ts} r {stance} {outcome} {session} repo default {arm} x\n")
    }

    fn session_total(rollup: &Rollup, session: &str, outcome: &str) -> u64 {
        rollup
            .sessions
            .iter()
            .filter(|((_, s, o), _)| s == session && o == outcome)
            .map(|(_, n)| n)
            .sum()
    }

    #[test]
    fn a_fold_counts_live_shown_firings_per_session_day() {
        let mut text = format!("{}\n", journal::FORMAT);
        text.push_str(&session_line(
            TUESDAY, "aaaa1111", "deny", "denied", "arm=live",
        ));
        text.push_str(&session_line(
            TUESDAY + 60,
            "aaaa1111",
            "advise",
            "advised",
            "arm=live",
        ));
        text.push_str(&session_line(
            TUESDAY + DAY,
            "aaaa1111",
            "advise",
            "advised",
            "arm=live",
        ));
        text.push_str(&session_line(
            TUESDAY,
            "aaaa1111",
            "deny",
            "denied",
            "arm=shadow",
        ));
        text.push_str(&session_line(
            TUESDAY,
            "bbbb2222",
            "advise",
            "rules-checked",
            "arm=live",
        ));
        text.push_str(&session_line(TUESDAY, "-", "deny", "denied", "arm=live"));
        text.push_str(&session_line(
            TUESDAY, "cccc3333", "observe", "watched", "arm=live",
        ));
        let mut rollup = Rollup::default();
        assert!(rollup.fold_text(&text, u64::MAX));
        assert_eq!(session_total(&rollup, "aaaa1111", "denied"), 1);
        assert_eq!(session_total(&rollup, "aaaa1111", "advised"), 2);
        assert_eq!(rollup.sessions.len(), 3, "{:?}", rollup.sessions);
        let cover = rollup.session_cover.expect("T after the first fold");
        assert_eq!(
            cover.first_day,
            day_of_ts(TUESDAY),
            "nothing folded before: the oldest record's day"
        );
        assert_eq!(cover.counted_through, TUESDAY + DAY);
    }

    #[test]
    fn the_first_session_fold_after_older_folds_starts_the_day_after() {
        let mut rollup = Rollup {
            watermark: TUESDAY,
            ..Rollup::default()
        };
        let text = generation_text(&[(TUESDAY + 2 * DAY, "r", "arm=live")]);
        rollup.fold_text(&text, u64::MAX);
        let cover = rollup.session_cover.unwrap();
        assert_eq!(cover.first_day, day_of_ts(TUESDAY) + 1);
        assert_eq!(cover.counted_through, TUESDAY + 2 * DAY);
    }

    #[test]
    fn a_fold_that_did_not_count_sessions_restarts_the_first_day() {
        let mut rollup = Rollup::default();
        rollup.fold_text(&generation_text(&[(TUESDAY, "r", "arm=live")]), u64::MAX);
        assert_eq!(rollup.session_cover.unwrap().first_day, day_of_ts(TUESDAY));
        // An older binary folds a generation: W moves, T does not.
        rollup.watermark = TUESDAY + 3 * DAY;
        rollup.fold_text(
            &generation_text(&[(TUESDAY + 5 * DAY, "r", "arm=live")]),
            u64::MAX,
        );
        let cover = rollup.session_cover.unwrap();
        assert_eq!(cover.first_day, day_of_ts(TUESDAY) + 4);
        assert_eq!(cover.counted_through, TUESDAY + 5 * DAY);
    }

    #[test]
    fn a_rollup_failed_record_moves_the_first_day_past_it() {
        let mut rollup = Rollup::default();
        rollup.fold_text(&generation_text(&[(TUESDAY, "r", "arm=live")]), u64::MAX);
        let mut text = generation_text(&[(TUESDAY + 6 * DAY, "r", "arm=live")]);
        text.push_str(&format!(
            "F {} - - rollup-failed - - - lock-busy\n",
            TUESDAY + 2 * DAY
        ));
        rollup.fold_text(&text, u64::MAX);
        assert_eq!(
            rollup.session_cover.unwrap().first_day,
            day_of_ts(TUESDAY) + 3
        );
    }

    #[test]
    fn session_rows_round_trip_prune_and_carry_a_malformed_line_once() {
        let day = civil::iso(MONDAY_DAY);
        let text = format!(
            "{FORMAT}\nW {TUESDAY}\nT {day} {TUESDAY}\nD {day} aaaa1111 denied 3\nD {day} aaaa1111 bogus 1\n"
        );
        let Loaded::Rollup(mut rollup) = parse(&text) else {
            panic!("known version")
        };
        assert_eq!(rollup.sessions.len(), 1);
        assert_eq!(rollup.carried, vec![format!("D {day} aaaa1111 bogus 1")]);
        let rendered = rollup.render();
        assert_eq!(rendered.matches("bogus").count(), 1, "{rendered}");
        let Loaded::Rollup(again) = parse(&rendered) else {
            panic!("known version")
        };
        assert_eq!(again, rollup);
        // A fold 36 days on prunes the old D row.
        rollup.fold_text(
            &generation_text(&[(TUESDAY + 36 * DAY, "r", "arm=live")]),
            u64::MAX,
        );
        assert_eq!(rollup.sessions.len(), 1, "{:?}", rollup.sessions);
        assert!(rollup.sessions.keys().all(|(d, _, _)| *d > MONDAY_DAY));
    }

    #[test]
    fn folding_one_or_several_generations_gives_the_same_session_rows() {
        let lines: Vec<String> = (0..9)
            .map(|i| {
                session_line(
                    TUESDAY + i * 3_600 * 7,
                    &format!("s{}", i % 3),
                    "deny",
                    "denied",
                    "arm=live",
                )
            })
            .collect();
        let whole = format!("{}\n{}", journal::FORMAT, lines.concat());
        let mut one = Rollup::default();
        one.fold_text(&whole, u64::MAX);
        let mut three = Rollup::default();
        for chunk in lines.chunks(3) {
            three.fold_text(
                &format!("{}\n{}", journal::FORMAT, chunk.concat()),
                u64::MAX,
            );
        }
        assert_eq!(one.sessions, three.sessions);
        assert_eq!(one.session_cover, three.session_cover);
    }

    /// Records of one second told apart by their excerpt.
    fn same_second(ts: u64, tags: &[&str]) -> String {
        let mut text = format!("{}\n", journal::FORMAT);
        for tag in tags {
            text.push_str(&format!(
                "F {ts} r deny denied sess repo default arm=live {tag}\n"
            ));
        }
        text
    }

    #[test]
    fn a_second_split_across_a_rotation_counts_each_record_once() {
        let dir = scratch("split");
        let rollup = dir.join("rollup.log");
        let (older, newer) = (dir.join("journal.log.10"), dir.join("journal.log.9"));
        fs::write(&older, same_second(TUESDAY, &["a"])).unwrap();
        fs::write(&newer, same_second(TUESDAY, &["b"])).unwrap();

        fold_generation(&older, &rollup).expect("fold older");
        // The older generation is deleted by the rotation; the newer one is not
        // folded yet. Its record is at W and was never counted.
        let seen = crate::journal::tally_in(
            std::slice::from_ref(&newer),
            &rollup,
            30 * SECONDS_PER_DAY,
            TUESDAY + SECONDS_PER_DAY,
        );
        assert_eq!(
            seen["r"].denied, 2,
            "one rolled up, one still in the journal"
        );

        fold_generation(&newer, &rollup).expect("fold newer");
        assert_eq!(live_count(&load(&rollup), "r"), 2);
        // A crash re-folds both generations: nothing counts twice.
        fold_generation(&older, &rollup).expect("refold older");
        fold_generation(&newer, &rollup).expect("refold newer");
        let after = load(&rollup);
        assert_eq!(live_count(&after, "r"), 2);
        assert_eq!(after.folded_at.len(), 2, "a re-fold leaves E unchanged");
        let seen = crate::journal::tally_in(
            &[older, newer],
            &rollup,
            30 * SECONDS_PER_DAY,
            TUESDAY + SECONDS_PER_DAY,
        );
        assert_eq!(seen["r"].denied, 2, "both folded, none counted again");
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn correction_records_survive_the_fold() {
        let dir = scratch("fixes");
        let rollup = dir.join("rollup.log");
        let journal_file = dir.join("journal.log.1");
        let row = |ts: u64, stance: &str, outcome: &str| {
            format!("F {ts} r {stance} {outcome} sess repo default arm=live x\n")
        };
        fs::write(
            &journal_file,
            format!(
                "{}\n{}{}{}{}{}",
                journal::FORMAT,
                row(TUESDAY, "deny", "denied"),
                row(TUESDAY + 1, "deny", "would-fix"),
                row(TUESDAY + 2, "fix", "fixed"),
                row(TUESDAY + 3, "fix", "fix-dropped"),
                row(TUESDAY + 4, "fix", "fix-failed"),
            ),
        )
        .unwrap();
        fold_generation(&journal_file, &rollup).expect("fold");
        let seen = crate::journal::tally_in(
            &[],
            &rollup,
            30 * SECONDS_PER_DAY,
            TUESDAY + SECONDS_PER_DAY,
        );
        let r = &seen["r"];
        assert_eq!(
            (r.denied, r.would_fix, r.fixed, r.fix_dropped, r.fix_failed),
            (1, 1, 1, 1, 1),
            "{r:?}"
        );
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn two_identical_lines_at_the_watermark_count_once() {
        let dir = scratch("twins");
        let rollup = dir.join("rollup.log");
        let (a, b) = (dir.join("a"), dir.join("b"));
        fs::write(&a, same_second(TUESDAY, &["x"])).unwrap();
        fs::write(&b, same_second(TUESDAY, &["x"])).unwrap();
        fold_generation(&a, &rollup).expect("fold a");
        // E holds one digest of the line, so one of two identical lines is skipped.
        fold_generation(&b, &rollup).expect("fold b");
        assert_eq!(live_count(&load(&rollup), "r"), 1);
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn e_keeps_at_most_the_cap_and_the_rest_count() {
        let dir = scratch("cap");
        let rollup = dir.join("rollup.log");
        let gen = dir.join("gen");
        let tags: Vec<String> = (0..300).map(|i| format!("t{i}")).collect();
        let refs: Vec<&str> = tags.iter().map(String::as_str).collect();
        fs::write(&gen, same_second(TUESDAY, &refs)).unwrap();
        fold_generation(&gen, &rollup).expect("fold");
        let after = load(&rollup);
        assert_eq!(live_count(&after, "r"), 300);
        assert_eq!(after.folded_at.len(), MAX_EDGE);
        let line = |i: usize| format!("F {TUESDAY} r deny denied sess repo default arm=live t{i}");
        assert_eq!(
            after.folded_at[0],
            crate::owner::fnv1a64(line(0).as_bytes())
        );
        assert_eq!(
            after.folded_at[MAX_EDGE - 1],
            crate::owner::fnv1a64(line(MAX_EDGE - 1).as_bytes())
        );
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn a_fold_that_cuts_e_says_how_many_and_a_full_one_does_not() {
        let dir = scratch("capsignal");
        let rollup = dir.join("rollup.log");
        let gen = dir.join("gen");
        let tags = |n: usize| -> Vec<String> { (0..n).map(|i| format!("t{i}")).collect() };
        let over = tags(MAX_EDGE + 44);
        let refs: Vec<&str> = over.iter().map(String::as_str).collect();
        fs::write(&gen, same_second(TUESDAY, &refs)).unwrap();
        assert_eq!(
            fold_generation(&gen, &rollup),
            Ok(Folded::EdgeCapped(44)),
            "300 records at one second keep 256 digests"
        );
        assert_eq!(live_count(&load(&rollup), "r"), 300, "the counts are kept");
        // The residue the row warns of: a refold skips the 256 digests held and
        // counts the 44 beyond the cap a second time, and says so again.
        assert_eq!(fold_generation(&gen, &rollup), Ok(Folded::EdgeCapped(44)));
        assert_eq!(live_count(&load(&rollup), "r"), 344);
        let _ = fs::remove_file(&rollup); // start the exact-fit case clean
        let exact = tags(MAX_EDGE);
        let refs: Vec<&str> = exact.iter().map(String::as_str).collect();
        fs::write(&gen, same_second(TUESDAY, &refs)).unwrap();
        assert_eq!(fold_generation(&gen, &rollup), Ok(Folded::Counted));
        assert_eq!(
            fold_generation(&gen, &rollup),
            Ok(Folded::Counted),
            "refold"
        );
        let _ = fs::remove_file(&rollup); // start the 257 case clean
        let one_over = tags(MAX_EDGE + 1);
        let refs: Vec<&str> = one_over.iter().map(String::as_str).collect();
        fs::write(&gen, same_second(TUESDAY, &refs)).unwrap();
        assert_eq!(fold_generation(&gen, &rollup), Ok(Folded::EdgeCapped(1)));
        let _ = fs::remove_dir_all(&dir); // scratch cleanup
    }

    #[test]
    fn edge_cut_resets_per_fold_and_a_capped_row_moves_no_session_start() {
        let many = (0..MAX_EDGE + 3)
            .map(|i| format!("t{i}"))
            .collect::<Vec<_>>();
        let refs: Vec<&str> = many.iter().map(String::as_str).collect();
        let mut rollup = Rollup::default();
        rollup.fold_text(&same_second(TUESDAY, &refs), u64::MAX);
        assert_eq!(rollup.edge_cut, 3);
        // A fold that finds no row returns early, past the line that sets the
        // count: only the reset at the top of the fold clears it.
        rollup.fold_text("", u64::MAX);
        assert_eq!(rollup.edge_cut, 0, "an empty fold starts the count again");
        rollup.fold_text(&same_second(TUESDAY + 5, &["later"]), u64::MAX);
        assert_eq!(rollup.edge_cut, 0, "a later fold reports no cut");
        let row = |outcome: &str| {
            journal::fixed_fields(&format!("F {} - - {outcome} - - - x", TUESDAY + 9)).unwrap()
        };
        let counted = |outcome: &str| Counted {
            rollup: rollup.clone(),
            problem: None,
            journal: vec![row(outcome)],
        };
        let calm = Counted {
            rollup: rollup.clone(),
            problem: None,
            journal: Vec::new(),
        };
        assert_eq!(
            session_counts_start(&counted(FOLD_CAPPED)),
            session_counts_start(&calm)
        );
        assert_ne!(
            session_counts_start(&counted(FOLD_FAILED)),
            session_counts_start(&calm),
            "a rollup-failed row in the same place does move it"
        );
    }

    #[test]
    fn parsing_an_oversized_e_line_reports_no_cut() {
        let digests = (0..MAX_EDGE + 5)
            .map(|i| format!(" {i:x}"))
            .collect::<String>();
        let text = format!("{FORMAT}\nW {TUESDAY}\nE {TUESDAY}{digests}\n");
        let Loaded::Rollup(rollup) = parse(&text) else {
            panic!("rollup")
        };
        assert_eq!(rollup.folded_at.len(), MAX_EDGE);
        assert_eq!(rollup.edge_cut, 0, "only a fold reports a cut");
    }

    #[test]
    fn e_is_ignored_once_an_older_binary_moved_w_and_a_bad_e_is_dropped() {
        let stale = format!("{FORMAT}\nW {}\nE {TUESDAY} 1f\n", TUESDAY + 9);
        let Loaded::Rollup(rollup) = parse(&stale) else {
            panic!("rollup")
        };
        assert!(rollup.floor().pending.is_empty(), "E names another second");
        assert!(
            !rollup.render().contains("\nE "),
            "a stale E is not written back"
        );

        let Loaded::Rollup(bad) = parse(&format!("{FORMAT}\nW {TUESDAY}\nE {TUESDAY} zz\n")) else {
            panic!("rollup")
        };
        assert!(
            bad.carried.is_empty(),
            "a malformed E is dropped, not carried"
        );
        assert!(!bad.render().contains("\nE "));

        let Loaded::Rollup(good) = parse(&format!("{FORMAT}\nW {TUESDAY}\nE {TUESDAY} 1f a\n"))
        else {
            panic!("rollup")
        };
        assert_eq!(good.floor().pending, vec![0x1f, 0xa]);
        assert!(good.render().contains(&format!("\nE {TUESDAY} 1f a\n")));
    }
}
