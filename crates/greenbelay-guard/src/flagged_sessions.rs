//! `greenbelay flagged-sessions`: the sessions of the last days ranked by the
//! deny and advise firings they were shown.
//!
//! A published query (decisions ADR-0088): the weekly retro reads this instead
//! of the journal. The counts are the roll-up's `D` rows plus the journal
//! records no fold has counted yet, the split [`rollup::load`] makes, so a
//! rotation between two runs changes nothing. It only reads: no fold, no
//! freeze, no file written.
//!
//! Unknown is not zero: `complete` says whether the session counts reach back
//! to the window's first day. A roll-up from before session rows existed, or
//! one an older binary folded without them, reports a partial window.

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::civil::{self, Day};
use crate::journal::{Arm, Bucket};
use crate::rollup::{self, Counted};

/// The JSON `schema` of this query's output.
pub const SCHEMA: u64 = 1;
/// The default window, in days.
pub const DEFAULT_DAYS: i64 = 7;
/// The widest window: the `D` rows' retention.
pub const MAX_DAYS: i64 = rollup::SESSION_DAYS_KEPT;

const SECONDS_PER_DAY: u64 = 86_400;
/// A session id prefix as the journal writes it.
const PREFIX_LEN: usize = 8;

/// One session's firings in the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub session: String,
    pub deny: u64,
    pub advise: u64,
    pub transcript: Option<PathBuf>,
}

impl Session {
    pub fn total(&self) -> u64 {
        self.deny.saturating_add(self.advise)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub days: i64,
    pub from: Day,
    pub to: Day,
    pub covered_since: Option<Day>,
    pub sessions: Vec<Session>,
}

impl Report {
    /// Whether the session counts reach back to the window's first day.
    pub fn complete(&self) -> bool {
        self.covered_since.is_some_and(|day| day <= self.from)
    }

    pub fn to_json(&self) -> String {
        use serde_json::json;
        let sessions: Vec<_> = self
            .sessions
            .iter()
            .map(|s| {
                json!({
                    "session": s.session,
                    "deny": s.deny,
                    "advise": s.advise,
                    "total": s.total(),
                    "transcript": s.transcript.as_ref().map(|p| p.display().to_string()),
                })
            })
            .collect();
        json!({
            "schema": SCHEMA,
            "days": self.days,
            "from": civil::iso(self.from),
            "to": civil::iso(self.to),
            "covered_since": self.covered_since.map(civil::iso),
            "complete": self.complete(),
            "sessions": sessions,
        })
        .to_string()
    }

    /// The rows for stdout: tab-separated, `-` for no transcript, the path last.
    pub fn rows(&self) -> String {
        let mut out = String::new();
        for s in &self.sessions {
            let transcript = s
                .transcript
                .as_ref()
                .map_or_else(|| "-".to_string(), |p| p.display().to_string());
            out.push_str(&format!(
                "{}\t{}\t{}\t{}\t{transcript}\n",
                s.session,
                s.deny,
                s.advise,
                s.total()
            ));
        }
        out
    }

    /// The lines for stderr, for a person: the window, then whether it is
    /// partial or empty. A script reads `--json` and its `complete`.
    pub fn notes(&self) -> Vec<String> {
        let mut out = vec![format!(
            "window {}..{} ({} days)",
            civil::iso(self.from),
            civil::iso(self.to),
            self.days
        )];
        if !self.complete() {
            out.push(match self.covered_since {
                Some(day) => format!("partial: counts start {}", civil::iso(day)),
                None => "partial: no session counts yet".to_string(),
            });
        }
        if self.sessions.is_empty() {
            out.push("no firings in window".to_string());
        }
        out
    }
}

fn day_of_ts(ts: u64) -> Day {
    Day::try_from(ts / SECONDS_PER_DAY).unwrap_or(Day::MAX)
}

/// The first day whose session counts are complete, or `None` when nothing
/// says so (no `T`, nothing folded and an empty journal).
pub fn covered_since(counted: &Counted) -> Option<Day> {
    let watermark = counted.rollup.watermark;
    // A generation deleted unfolded, not yet folded into `T`.
    let loss = counted
        .journal
        .iter()
        .filter(|row| row.outcome == rollup::FOLD_FAILED)
        .map(|row| day_of_ts(row.ts).saturating_add(1))
        .max();
    let since = match counted.rollup.session_cover {
        Some(cover) if cover.counted_through >= watermark => Some(cover.first_day),
        // A fold that does not count sessions ran after the last one that did.
        Some(_) => Some(day_of_ts(watermark).saturating_add(1)),
        None if watermark == 0 => counted.journal.iter().map(|row| day_of_ts(row.ts)).min(),
        None => Some(day_of_ts(watermark).saturating_add(1)),
    };
    match (since, loss) {
        (Some(since), Some(loss)) => Some(since.max(loss)),
        (since, _) => since,
    }
}

/// Firings per session in `from..=to`: the `D` rows plus the live journal
/// records newer than the watermark (`counted.journal` holds only those).
pub fn counts(counted: &Counted, from: Day, to: Day) -> BTreeMap<String, (u64, u64)> {
    let mut out: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    let mut add = |session: &str, outcome: &str, n: u64| {
        let entry = out.entry(session.to_string()).or_default();
        match outcome {
            "denied" => entry.0 = entry.0.saturating_add(n),
            "advised" => entry.1 = entry.1.saturating_add(n),
            _ => {}
        }
    };
    for ((day, session, outcome), n) in &counted.rollup.sessions {
        if (from..=to).contains(day) {
            add(session, outcome, *n);
        }
    }
    for row in &counted.journal {
        let day = day_of_ts(row.ts);
        let shown = matches!(
            Bucket::of(&row.stance, &row.outcome),
            Some(Bucket::Denied | Bucket::Advised)
        );
        if row.arm == Arm::Live
            && shown
            && !row.session.is_empty()
            && row.session != "-"
            && (from..=to).contains(&day)
        {
            add(&row.session, &row.outcome, 1);
        }
    }
    out
}

/// Transcripts directly under each project directory of `roots`, by the first
/// eight characters of their name. Subagent transcripts sit deeper and are not
/// matched.
pub fn transcript_index(roots: &[PathBuf]) -> BTreeMap<String, Vec<PathBuf>> {
    let mut out: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for root in roots {
        let Ok(projects) = std::fs::read_dir(root) else {
            continue;
        };
        for project in projects.flatten() {
            if !project.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            let Ok(files) = std::fs::read_dir(project.path()) else {
                continue;
            };
            for file in files.flatten() {
                let path = file.path();
                let is_transcript = file.file_type().is_ok_and(|t| t.is_file())
                    && path.extension().is_some_and(|x| x == "jsonl");
                let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                if is_transcript && name.len() > PREFIX_LEN && name.is_char_boundary(PREFIX_LEN) {
                    let prefix = name[..PREFIX_LEN].to_string();
                    out.entry(prefix).or_default().push(path);
                }
            }
        }
    }
    out
}

/// The one transcript whose name starts with `session`; `None` for none or
/// several.
fn transcript_of(index: &BTreeMap<String, Vec<PathBuf>>, session: &str) -> Option<PathBuf> {
    match index.get(session).map(Vec::as_slice) {
        Some([only]) => Some(only.clone()),
        _ => None,
    }
}

/// Build the report for the `days` UTC days ending `today`.
pub fn query(
    counted: &Counted,
    today: Day,
    days: i64,
    index: &BTreeMap<String, Vec<PathBuf>>,
) -> Report {
    let from = today.saturating_sub(days.saturating_sub(1));
    let mut sessions: Vec<Session> = counts(counted, from, today)
        .into_iter()
        .filter(|(_, (deny, advise))| deny.saturating_add(*advise) > 0)
        .map(|(session, (deny, advise))| Session {
            transcript: transcript_of(index, &session),
            session,
            deny,
            advise,
        })
        .collect();
    sessions.sort_by(|a, b| b.total().cmp(&a.total()).then(a.session.cmp(&b.session)));
    Report {
        days,
        from,
        to: today,
        covered_since: covered_since(counted),
        sessions,
    }
}

/// Parse `--days`: an integer in `1..=MAX_DAYS`.
pub fn parse_days(value: &str) -> Result<i64, String> {
    match value.parse::<i64>() {
        Ok(n) if (1..=MAX_DAYS).contains(&n) => Ok(n),
        _ => Err(format!("--days must be 1..{MAX_DAYS}, got {value}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::Row;
    use crate::rollup::{Rollup, SessionCover};

    const DAY: u64 = SECONDS_PER_DAY;

    fn row(ts: u64, session: &str, stance: &str, outcome: &str, arm: Arm) -> Row {
        Row {
            ts,
            rule: "r".into(),
            stance: stance.into(),
            outcome: outcome.into(),
            session: session.into(),
            arm,
            check: None,
        }
    }

    fn day(n: u64) -> Day {
        day_of_ts(n * DAY)
    }

    #[test]
    fn counts_join_d_rows_and_unfolded_live_records() {
        let mut rollup = Rollup::default();
        rollup
            .sessions
            .insert((day(100), "aaaa1111".into(), "denied".into()), 2);
        rollup
            .sessions
            .insert((day(90), "aaaa1111".into(), "advised".into()), 5);
        rollup.watermark = 101 * DAY;
        let counted = Counted {
            rollup,
            problem: None,
            journal: vec![
                row(102 * DAY, "aaaa1111", "advise", "advised", Arm::Live),
                row(102 * DAY, "bbbb2222", "deny", "denied", Arm::Live),
                row(102 * DAY, "bbbb2222", "deny", "denied", Arm::Shadow),
                row(102 * DAY, "cccc3333", "advise", "rules-checked", Arm::Live),
                row(102 * DAY, "-", "deny", "denied", Arm::Live),
            ],
        };
        let got = counts(&counted, day(96), day(102));
        assert_eq!(got.get("aaaa1111"), Some(&(2, 1)));
        assert_eq!(got.get("bbbb2222"), Some(&(1, 0)));
        assert_eq!(got.len(), 2);
    }

    #[test]
    fn coverage_follows_t_and_reports_a_gap() {
        let mut counted = Counted::default();
        assert_eq!(covered_since(&counted), None);
        counted.journal = vec![row(50 * DAY + 7, "a", "deny", "denied", Arm::Live)];
        assert_eq!(covered_since(&counted), Some(day(50)));
        counted.rollup.watermark = 60 * DAY + 5;
        assert_eq!(
            covered_since(&counted),
            Some(day(61)),
            "no T: the day after W"
        );
        counted.rollup.session_cover = Some(SessionCover {
            first_day: day(55),
            counted_through: 60 * DAY + 5,
        });
        assert_eq!(covered_since(&counted), Some(day(55)));
        counted.rollup.watermark = 63 * DAY;
        assert_eq!(
            covered_since(&counted),
            Some(day(64)),
            "a gap: the day after W"
        );
    }

    #[test]
    fn report_orders_by_total_then_session_and_names_its_window() {
        let mut rollup = Rollup::default();
        for (s, n) in [("bbbb", 3), ("aaaa", 3), ("cccc", 9)] {
            rollup
                .sessions
                .insert((day(10), s.into(), "advised".into()), n);
        }
        rollup.session_cover = Some(SessionCover {
            first_day: day(1),
            counted_through: 0,
        });
        let counted = Counted {
            rollup,
            ..Counted::default()
        };
        let report = query(&counted, day(10), 7, &BTreeMap::new());
        let order: Vec<_> = report.sessions.iter().map(|s| s.session.as_str()).collect();
        assert_eq!(order, ["cccc", "aaaa", "bbbb"]);
        assert!(report.complete());
        assert_eq!(report.from, day(4));
        assert_eq!(report.rows().lines().next(), Some("cccc\t0\t9\t9\t-"));
        assert_eq!(
            report.notes(),
            vec![format!(
                "window {}..{} (7 days)",
                civil::iso(day(4)),
                civil::iso(day(10))
            )]
        );
    }

    #[test]
    fn an_empty_partial_window_says_both() {
        let report = query(&Counted::default(), day(10), 7, &BTreeMap::new());
        let notes = report.notes();
        assert_eq!(notes[1], "partial: no session counts yet");
        assert_eq!(notes[2], "no firings in window");
        assert_eq!(report.rows(), "");
    }

    #[test]
    fn days_are_bounded() {
        assert_eq!(parse_days("7"), Ok(7));
        assert_eq!(parse_days("35"), Ok(35));
        for bad in ["0", "36", "x", "-1"] {
            assert_eq!(
                parse_days(bad),
                Err(format!("--days must be 1..35, got {bad}"))
            );
        }
    }
}
