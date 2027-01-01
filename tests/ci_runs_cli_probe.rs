//! The pre-push `greenspotter-cli-probe` gate defers to CI on a busy host
//! (greengate's deferral message), so a CI step must run it (f570).

use std::path::Path;

fn read(name: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(root.join(name)).unwrap()
}

/// The lines of the `rust` job: from `  rust:` to the next two-space job key.
fn rust_job(ci: &str) -> Vec<&str> {
    let mut in_job = false;
    let mut out = Vec::new();
    for line in ci.lines() {
        let is_key = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim_start().starts_with('#');
        if is_key {
            in_job = line.trim() == "rust:";
            continue;
        }
        if in_job {
            out.push(line);
        }
    }
    out
}

#[test]
fn ci_rust_job_runs_the_cli_probe_the_gate_defers() {
    assert!(
        read("greengate.conf")
            .lines()
            .any(|line| !line.trim_start().starts_with('#')
                && line.contains("greenspotter-cli-probe")),
        "greengate.conf no longer declares the probe: drop this test with it"
    );
    // Without a program the probe exits 0 having checked nothing.
    assert!(
        read("greenspotter.toml")
            .lines()
            .any(|line| line.trim() == "[[cli.programs]]"),
        "greenspotter.toml declares no [[cli.programs]]: the probe would check nothing"
    );
    let ci = read(".github/workflows/ci.yaml");
    let job = rust_job(&ci);
    assert!(!job.is_empty(), "no `rust:` job found in ci.yaml");
    let runs: Vec<&&str> = job
        .iter()
        .filter(|line| !line.trim_start().starts_with('#'))
        .filter(|line| line.trim_end().ends_with("/greenspotter\" cli-probe"))
        .collect();
    assert_eq!(
        runs.len(),
        1,
        "the `rust` job must run `greenspotter cli-probe` on exactly one line: {runs:?}"
    );
    let note = ci
        .lines()
        .find(|line| line.trim_start().starts_with("DEFERRED_TO_MAIN:"))
        .expect("DEFERRED_TO_MAIN note");
    assert!(
        note.contains("greenspotter cli-probe"),
        "DEFERRED_TO_MAIN does not name the probe: {note}"
    );
}
