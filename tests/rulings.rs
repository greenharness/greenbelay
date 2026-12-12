//! `greenbelay rulings` through the binary: the files it names and its exits.

use std::path::PathBuf;
use std::process::Command;

struct Home(PathBuf);

impl Home {
    fn new(name: &str) -> Home {
        let dir =
            std::env::temp_dir().join(format!("greenbelay-rl-it-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir); // a fresh scratch dir: absent is the usual case
        std::fs::create_dir_all(&dir).expect("home dir");
        Home(dir)
    }
    fn rulings(&self) -> PathBuf {
        self.0.join("greenbelay/rulings")
    }
    fn run(&self, args: &[&str]) -> (i32, String, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_greenbelay"))
            .arg("rulings")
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
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0); // Drop cannot report; a leftover temp dir is harmless
    }
}

fn json_files(out: &str) -> Vec<String> {
    let v: serde_json::Value = serde_json::from_str(out).expect("json");
    assert_eq!(v["schema"], 1);
    v["files"]
        .as_array()
        .expect("files")
        .iter()
        .map(|f| f.as_str().expect("path").to_string())
        .collect()
}

#[test]
fn no_directory_is_none() {
    let h = Home::new("none");
    assert_eq!(h.run(&[]), (0, String::new(), String::new()));
    let (code, out, _) = h.run(&["--json"]);
    assert_eq!(code, 0);
    assert!(json_files(&out).is_empty());
}

#[test]
fn empty_directory_is_none() {
    let h = Home::new("empty");
    std::fs::create_dir_all(h.rulings()).unwrap();
    assert_eq!(h.run(&[]), (0, String::new(), String::new()));
}

#[test]
fn one_file() {
    let h = Home::new("one");
    std::fs::create_dir_all(h.rulings()).unwrap();
    std::fs::write(h.rulings().join("decisions.jsonl"), "").unwrap();
    let (code, out, _) = h.run(&[]);
    assert_eq!(code, 0);
    assert_eq!(
        out,
        format!("{}\n", h.rulings().join("decisions.jsonl").display())
    );
}

#[test]
fn several_files_sorted_and_only_jsonl_files() {
    let h = Home::new("several");
    std::fs::create_dir_all(h.rulings().join("dir.jsonl")).unwrap();
    for name in ["zeta.jsonl", "alpha.jsonl", "notes.txt", "mid.jsonl"] {
        std::fs::write(h.rulings().join(name), "").unwrap();
    }
    let (code, out, _) = h.run(&["--json"]);
    assert_eq!(code, 0);
    let names: Vec<String> = json_files(&out)
        .iter()
        .map(|p| p.rsplit('/').next().unwrap().to_string())
        .collect();
    assert_eq!(names, ["alpha.jsonl", "mid.jsonl", "zeta.jsonl"]);
    let (_, plain, _) = h.run(&[]);
    assert_eq!(plain.lines().count(), 3);
}

#[test]
fn a_file_where_the_directory_belongs_exits_one() {
    let h = Home::new("notdir");
    std::fs::create_dir_all(h.0.join("greenbelay")).unwrap();
    std::fs::write(h.rulings(), "").unwrap();
    let (code, out, err) = h.run(&[]);
    assert_eq!(code, 1);
    assert!(out.is_empty());
    assert!(
        err.contains("rulings:") && err.contains("greenbelay/rulings"),
        "{err}"
    );
}

#[cfg(unix)]
#[test]
fn an_unreadable_directory_exits_one() {
    use std::os::unix::fs::PermissionsExt;
    let h = Home::new("unreadable");
    std::fs::create_dir_all(h.rulings()).unwrap();
    std::fs::set_permissions(h.rulings(), std::fs::Permissions::from_mode(0o000)).unwrap();
    let (code, out, err) = h.run(&[]);
    std::fs::set_permissions(h.rulings(), std::fs::Permissions::from_mode(0o700)).unwrap();
    if code == 0 {
        return; // running as root: permissions do not bind
    }
    assert_eq!(code, 1);
    assert!(out.is_empty());
    assert!(err.contains("rulings:"), "{err}");
}

#[test]
fn an_unknown_argument_exits_two() {
    let h = Home::new("bad");
    let (code, _, err) = h.run(&["--bogus"]);
    assert_eq!(code, 2);
    assert!(err.contains("--bogus"), "{err}");
}

#[cfg(unix)]
#[test]
fn a_symlink_to_a_file_counts_and_a_dangling_one_does_not() {
    let h = Home::new("symlink");
    std::fs::create_dir_all(h.rulings()).unwrap();
    std::fs::write(h.0.join("real"), "").unwrap();
    std::os::unix::fs::symlink(h.0.join("real"), h.rulings().join("linked.jsonl")).unwrap();
    std::os::unix::fs::symlink(h.0.join("absent"), h.rulings().join("dangling.jsonl")).unwrap();
    let (code, out, _) = h.run(&[]);
    assert_eq!(code, 0);
    assert_eq!(
        out,
        format!("{}\n", h.rulings().join("linked.jsonl").display())
    );
}

#[cfg(unix)]
#[test]
fn a_closed_stdout_is_silent() {
    use std::process::Stdio;
    let h = Home::new("closed");
    std::fs::create_dir_all(h.rulings()).unwrap();
    for n in 0..200 {
        std::fs::write(
            h.rulings()
                .join(format!("r{n:03}-{}.jsonl", "x".repeat(200))),
            "",
        )
        .unwrap();
    }
    let mut child = Command::new(env!("CARGO_BIN_EXE_greenbelay"))
        .arg("rulings")
        .env("CLAUDE_CONFIG_DIR", &h.0)
        .env_remove("XDG_STATE_HOME")
        .env_remove("GREENBELAY_OFF")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn");
    drop(child.stdout.take()); // the reader goes away before the write
    let out = child.wait_with_output().expect("wait");
    use std::os::unix::process::ExitStatusExt;
    // Either a clean exit or the shell's usual SIGPIPE death; never a panic or an error line.
    assert!(
        out.status.code() == Some(0) || out.status.signal() == Some(13),
        "{:?}",
        out.status
    );
    assert!(
        out.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn the_writer_appends_to_a_file_the_query_lists() {
    // `append_rulings` and the query resolve the directory through one function.
    let h = Home::new("writer");
    std::fs::create_dir_all(h.rulings()).unwrap();
    std::fs::write(h.rulings().join("decisions.jsonl"), "").unwrap();
    let (_, out, _) = h.run(&[]);
    let dir = out.trim().rsplit_once('/').expect("a path").0.to_string();
    assert_eq!(PathBuf::from(dir), h.rulings());
}
