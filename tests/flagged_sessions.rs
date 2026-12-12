//! `greenbelay flagged-sessions` through the binary: the 7-day answer survives
//! the journal's rotation, its JSON shape, its text split, and what it refuses
//! (scheduled-retro t03, decisions ADR-0088).

use std::path::{Path, PathBuf};
use std::process::Command;

use greenbelay_guard::rollup;

const DAY: u64 = 86_400;

struct Home(PathBuf);

impl Home {
    fn new(name: &str) -> Home {
        let dir =
            std::env::temp_dir().join(format!("greenbelay-fs-it-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir); // a fresh scratch dir: absent is the usual case
        std::fs::create_dir_all(dir.join("projects/p")).expect("projects dir");
        std::fs::create_dir_all(dir.join("greenbelay")).expect("state dir");
        Home(dir)
    }
    fn state(&self) -> PathBuf {
        self.0.join("greenbelay")
    }
    fn generation(&self, n: u32) -> PathBuf {
        match n {
            0 => self.state().join("journal.log"),
            n => self.state().join(format!("journal.log.{n}")),
        }
    }
    fn write_generation(&self, n: u32, lines: &[String]) {
        let mut text = format!("{}\n", greenbelay_guard::journal::FORMAT);
        for line in lines {
            text.push_str(line);
        }
        std::fs::write(self.generation(n), text).expect("a generation");
    }
    /// Fold generation `n` into the roll-up and delete it, as a rotation does.
    fn rotate_away(&self, n: u32) {
        let generation = self.generation(n);
        rollup::fold_generation(&generation, &self.state().join("rollup.log")).expect("a fold");
        std::fs::remove_file(&generation).expect("the generation is deleted");
    }
    fn run(&self, args: &[&str]) -> (i32, String, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_greenbelay"))
            .arg("flagged-sessions")
            .args(args)
            .env("CLAUDE_CONFIG_DIR", &self.0)
            .env_remove("XDG_STATE_HOME")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env_remove("GREENBELAY_OFF")
            .output()
            .expect("the binary runs");
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }
    fn json(&self, args: &[&str]) -> serde_json::Value {
        let mut all = vec!["--json"];
        all.extend_from_slice(args);
        let (code, out, err) = self.run(&all);
        assert_eq!(code, 0, "{err}");
        serde_json::from_str(&out).expect("one JSON object")
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0); // Drop cannot report; a leftover temp dir is harmless
    }
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("a clock after the epoch")
        .as_secs()
}

fn line(ts: u64, session: &str, stance: &str, outcome: &str, arm: &str) -> String {
    format!("F {ts} some-rule {stance} {outcome} {session} repo default {arm} x\n")
}

/// Ten days of records: one 9 days back (outside a 7-day window, so the counts
/// reach back far enough), then firings over the last 3 days.
fn week(base: u64) -> (Vec<String>, Vec<String>) {
    let older = vec![
        line(base - 9 * DAY, "zzzz9999", "deny", "denied", "arm=live"),
        line(base - 3 * DAY, "aaaa1111", "deny", "denied", "arm=live"),
        line(
            base - 3 * DAY + 5,
            "aaaa1111",
            "advise",
            "advised",
            "arm=live",
        ),
        line(
            base - 3 * DAY + 6,
            "bbbb2222",
            "deny",
            "denied",
            "arm=shadow",
        ),
        line(base - 2 * DAY, "bbbb2222", "advise", "advised", "arm=live"),
    ];
    let newer = vec![
        line(base - DAY, "aaaa1111", "deny", "denied", "arm=live"),
        line(
            base - DAY + 1,
            "cccc3333",
            "advise",
            "rules-checked",
            "arm=live",
        ),
        line(base - 60, "bbbb2222", "advise", "advised", "arm=live"),
    ];
    (older, newer)
}

fn sessions(v: &serde_json::Value) -> Vec<(String, u64, u64)> {
    v["sessions"]
        .as_array()
        .expect("sessions")
        .iter()
        .map(|s| {
            (
                s["session"].as_str().unwrap().to_string(),
                s["deny"].as_u64().unwrap(),
                s["advise"].as_u64().unwrap(),
            )
        })
        .collect()
}

#[test]
fn the_week_survives_rotation_whole_or_half_folded() {
    let base = now();
    let (older, newer) = week(base);
    let expected = vec![
        ("aaaa1111".to_string(), 2, 1),
        ("bbbb2222".to_string(), 0, 2),
    ];

    // Everything still in the journal: nothing folded yet.
    let h = Home::new("rotation");
    h.write_generation(2, &older);
    h.write_generation(1, &newer);
    let before = h.json(&[]);
    assert_eq!(sessions(&before), expected);
    assert_eq!(before["complete"], true, "{before}");

    // The older generation rotated away: half folded, half in the journal.
    h.rotate_away(2);
    let half = h.json(&[]);
    assert_eq!(sessions(&half), expected);
    assert_eq!(half["complete"], true, "{half}");

    // Both rotated away: the journal holds nothing of the week.
    h.rotate_away(1);
    let after = h.json(&[]);
    assert_eq!(sessions(&after), expected);
    assert_eq!(after["complete"], true, "{after}");
    let rollup_text = std::fs::read_to_string(h.state().join("rollup.log")).unwrap();
    assert!(
        rollup_text.starts_with("greenbelay-rollup-v1\n"),
        "{rollup_text}"
    );
    assert!(rollup_text.contains("\nT "), "{rollup_text}");
}

#[test]
fn the_json_has_its_schema_and_every_field() {
    let h = Home::new("shape");
    let base = now();
    let (older, newer) = week(base);
    h.write_generation(1, &[older, newer].concat());
    let v = h.json(&["--days", "7"]);
    assert_eq!(v["schema"], 1);
    assert_eq!(v["days"], 7);
    for key in ["from", "to", "covered_since"] {
        assert!(v[key].is_string(), "{key}: {v}");
    }
    assert!(v["complete"].is_boolean());
    let first = &v["sessions"][0];
    for key in ["session", "deny", "advise", "total", "transcript"] {
        assert!(first.get(key).is_some(), "{key}: {first}");
    }
    assert_eq!(first["total"], 3);
}

#[test]
fn a_pre_release_rollup_reports_a_partial_window() {
    let h = Home::new("partial");
    let base = now();
    let watermark = base - 2 * DAY;
    std::fs::write(
        h.state().join("rollup.log"),
        format!(
            "greenbelay-rollup-v1\nS {}\nW {watermark}\n",
            base - 30 * DAY
        ),
    )
    .unwrap();
    h.write_generation(
        1,
        &[line(base - 60, "aaaa1111", "deny", "denied", "arm=live")],
    );
    let v = h.json(&[]);
    assert_eq!(v["complete"], false, "{v}");
    let (code, out, err) = h.run(&[]);
    assert_eq!(code, 0);
    assert_eq!(out.lines().count(), 1, "{out}");
    let mut notes = err.lines();
    assert!(notes.next().unwrap().starts_with("window "), "{err}");
    assert!(
        notes.next().unwrap().starts_with("partial: counts start "),
        "{err}"
    );
}

#[test]
fn transcripts_are_named_when_one_matches() {
    let h = Home::new("transcripts");
    let base = now();
    h.write_generation(
        1,
        &[
            line(base - 60, "aaaa1111", "deny", "denied", "arm=live"),
            line(base - 50, "bbbb2222", "deny", "denied", "arm=live"),
        ],
    );
    let roots = h.0.join("roots");
    let project = roots.join("-Users-me-repo");
    std::fs::create_dir_all(project.join("aaaa1111-0000/subagents")).unwrap();
    let one = project.join("aaaa1111-0000-0000.jsonl");
    std::fs::write(&one, "{}\n").unwrap();
    std::fs::write(
        project.join("aaaa1111-0000/subagents/agent-1.jsonl"),
        "{}\n",
    )
    .unwrap();
    std::fs::write(project.join("bbbb2222-0000-0001.jsonl"), "{}\n").unwrap();
    std::fs::write(project.join("bbbb2222-0000-0002.jsonl"), "{}\n").unwrap();
    let roots_arg = roots.to_string_lossy().into_owned();
    let v = h.json(&["--transcripts", &roots_arg]);
    let by: std::collections::BTreeMap<_, _> = v["sessions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            (
                s["session"].as_str().unwrap().to_string(),
                s["transcript"].clone(),
            )
        })
        .collect();
    assert_eq!(by["aaaa1111"], one.to_string_lossy().as_ref());
    assert!(by["bbbb2222"].is_null(), "two matches: {v}");

    let (code, out, _) = h.run(&["--transcripts", &roots_arg]);
    assert_eq!(code, 0);
    let rows: Vec<&str> = out.lines().collect();
    assert_eq!(rows.len(), 2, "{out}");
    assert!(
        rows.iter()
            .any(|r| *r == format!("aaaa1111\t1\t0\t1\t{}", one.display())),
        "{out}"
    );
    assert!(rows.contains(&"bbbb2222\t1\t0\t1\t-"), "{out}");
    assert!(!out.contains('\x1b'), "no colour");
}

#[test]
fn an_empty_window_says_so_on_stderr_and_prints_no_rows() {
    let h = Home::new("empty");
    let (code, out, err) = h.run(&[]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(out, "");
    assert!(err.lines().any(|l| l == "no firings in window"), "{err}");
}

#[test]
fn bad_days_and_flags_exit_2_naming_them() {
    let h = Home::new("flags");
    for bad in ["0", "36", "x"] {
        let (code, out, err) = h.run(&["--days", bad]);
        assert_eq!(code, 2, "--days {bad}");
        assert_eq!(out, "");
        assert!(
            err.contains(&format!("--days must be 1..35, got {bad}")),
            "{err}"
        );
    }
    let (code, _, err) = h.run(&["--bogus"]);
    assert_eq!(code, 2);
    assert!(err.contains("--bogus"), "{err}");
    let (code, _, _) = h.run(&["--days"]);
    assert_eq!(code, 2);
}

#[test]
fn a_foreign_rollup_or_unreadable_journal_exits_1_with_no_rows() {
    let h = Home::new("foreign");
    std::fs::write(h.state().join("rollup.log"), "greenbelay-rollup-v9\n").unwrap();
    let (code, out, err) = h.run(&["--json"]);
    assert_eq!(code, 1, "{err}");
    assert_eq!(out, "");
    assert!(
        err.contains("greenbelay-rollup-v9") && err.contains("rollup.log"),
        "{err}"
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let h = Home::new("unreadable");
        h.write_generation(1, &[line(now(), "aaaa1111", "deny", "denied", "arm=live")]);
        let gen = h.generation(1);
        std::fs::set_permissions(&gen, std::fs::Permissions::from_mode(0o000)).unwrap();
        if std::fs::File::open(&gen).is_err() {
            // not root: the mode is enforced
            let (code, out, err) = h.run(&[]);
            assert_eq!(code, 1, "{err}");
            assert_eq!(out, "");
            assert!(err.contains("journal.log.1"), "{err}");
        }
        std::fs::set_permissions(&gen, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
}

#[test]
fn the_query_writes_nothing() {
    let h = Home::new("readonly");
    let (older, newer) = week(now());
    h.write_generation(2, &older);
    h.rotate_away(2);
    h.write_generation(1, &newer);
    let snapshot = |dir: &Path| -> Vec<(PathBuf, Vec<u8>)> {
        let mut files: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .flatten()
            .map(|e| (e.path(), std::fs::read(e.path()).unwrap_or_default()))
            .collect();
        files.sort();
        files
    };
    let before = snapshot(&h.state());
    let _ = h.json(&[]);
    let (_, _, _) = h.run(&[]);
    assert_eq!(snapshot(&h.state()), before);
}

#[test]
fn days_takes_the_equals_form() {
    let h = Home::new("equals");
    h.write_generation(
        1,
        &[line(now() - 60, "aaaa1111", "deny", "denied", "arm=live")],
    );
    let v = h.json(&["--days=3"]);
    assert_eq!(v["days"], 3);
    assert_eq!(v["sessions"][0]["session"], "aaaa1111");
}
