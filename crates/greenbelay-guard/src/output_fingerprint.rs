//! The recipe an `output-audit` count was made with, recorded in a sidecar
//! file so a recount refuses a changed recipe (ticket t87).
//!
//! The method and the sidecar shape are those of `tools/measure_fingerprint.py`:
//! sha256 of canonical JSON (keys sorted, compact, non-ASCII unescaped) and a
//! `{fingerprint, recipe, runs, rebaselines}` document. `script` differs (a
//! digest of the classifier's behaviour on a fixed probe table, not a git
//! blob), so the two tools' fingerprints are not interchangeable.
//!
//! Recipe values are strings, integers and string lists only: no floats.
//! `serde_json` runs with `preserve_order` here, hence the explicit sort.
//!
//! The file I/O stays in this crate, not in the binary: re-read, judge and
//! rename are one invariant of [`Plan::write`], and splitting them would let
//! a caller write a sidecar it never judged.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use crate::output_audit::{
    command_family, dump_class, Kind, DUMP_LARGE, DUMP_LONG_LINE, READ_LINE_CUT, SUMMARY_BYTES,
};
use crate::sha256::{hex, sha256};

/// Bumped when the recipe's layout changes, never for a release.
const LAYOUT: &str = "output-audit-recipe/1";

// holds-until: the classifier changes in a branch no probe reaches — the
// table is a sample of commands, so such a change goes unseen.
/// Commands the classifier is run on; the digest of its answers is the
/// recipe's `script`. A sample: it moves when a probe's class moves, and only
/// then. Every `Kind` the classifier answers and every `DumpClass` has a probe
/// (tested), so a new class needs one here.
pub(crate) const PROBES: &[(&str, &str)] = &[
    ("Bash", "gh run view 1 --log-failed"),
    ("Bash", "gh run view 1 --log"),
    ("Bash", "gh pr checks 5"),
    ("Bash", "greenbelay quiet -- cargo test"),
    ("Bash", "cargo test --workspace"),
    ("Bash", "git commit -m x"),
    ("Bash", "git -C r log"),
    ("Bash", "ls -la"),
    ("Bash", "kubectl get pods"),
    ("Bash", "cat a.rs"),
    ("Bash", "cat a.rs b.rs"),
    ("Bash", "sed -n 1,40p a.rs"),
    ("Bash", "sed -n 1,40p a.rs; sed -n 1,9p b.rs"),
    ("Bash", "cat a.rs; sed -n 1,9p b.rs"),
    ("Bash", "cat a.rs; ls"),
    ("Bash", "cat a.rs || echo no"),
    ("Bash", "cat a.rs b.rs; ls"),
    ("Bash", "sed -n 1,40p a.rs; ls"),
    ("Bash", "sed -n 1,40p a.rs; sed -n 1,9p b.rs; ls"),
    ("Bash", "cat a.rs; sed -n 1,9p b.rs; ls"),
    ("Bash", "head -n 20 a.rs | wc -l"),
    ("Bash", "cd x && cat a.rs"),
    ("Read", ""),
    ("Grep", ""),
    ("Edit", ""),
    ("Agent", ""),
    ("LSP", ""),
    ("WebFetch", ""),
    ("mcp__x__y", ""),
    ("Other", ""),
];

fn lines_of(table: &[(&str, &str)]) -> Vec<String> {
    table
        .iter()
        .map(|(tool, command)| {
            let family = if *tool == "Bash" {
                command_family(command)
            } else {
                String::new()
            };
            let dump = dump_class(command).map_or_else(|| "-".to_string(), |c| c.to_string());
            format!(
                "{tool}\t{command}\t{}\t{family}\t{dump}",
                Kind::of(tool, command).as_str()
            )
        })
        .collect()
}

/// The recipe of this build.
pub fn recipe() -> Value {
    recipe_from(PROBES)
}

fn recipe_from(table: &[(&str, &str)]) -> Value {
    let digest = hex(&sha256(lines_of(table).join("\n").as_bytes()));
    let mut kinds: Vec<&str> = Kind::ALL.iter().map(|k| k.as_str()).collect();
    kinds.sort_unstable();
    json!({
        "script": format!("classifier:sha256:{digest}"),
        "tool_version": LAYOUT,
        "source": "claude-code-transcripts",
        "schema": "message.content tool_use/tool_result",
        "filters": {
            "summary_bytes": SUMMARY_BYTES,
            "dump_large_bytes": DUMP_LARGE,
            "dump_long_line_bytes": DUMP_LONG_LINE,
            "read_line_cut_bytes": READ_LINE_CUT,
            "kinds": kinds,
        },
        "window": "UTC instants, since inclusive, until exclusive",
    })
}

fn sorted(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            Value::Object(
                keys.into_iter()
                    .map(|k| (k.clone(), sorted(&map[k])))
                    .collect::<Map<_, _>>(),
            )
        }
        Value::Array(items) => Value::Array(items.iter().map(sorted).collect()),
        other => other.clone(),
    }
}

/// Keys sorted at every level, compact, non-ASCII as is.
pub fn canonical(value: &Value) -> String {
    sorted(value).to_string()
}

/// `sha256:<hex>` of the canonical recipe.
pub fn fingerprint(recipe: &Value) -> String {
    format!("sha256:{}", hex(&sha256(canonical(recipe).as_bytes())))
}

/// The first twelve hex digits, for a message.
pub fn short(fingerprint: &str) -> String {
    let bare = fingerprint.strip_prefix("sha256:").unwrap_or(fingerprint);
    bare.chars().take(12).collect()
}

/// One changed key: dotted name, old value, new value (as text).
pub type Change = (String, String, String);

const RECIPE_KEYS: [&str; 6] = [
    "script",
    "tool_version",
    "source",
    "schema",
    "filters",
    "window",
];

fn show(value: Option<&Value>) -> String {
    match value {
        None => "(absent)".to_string(),
        Some(Value::String(text)) => text.clone(),
        Some(other) => canonical(other),
    }
}

/// The keys that differ, a changed key inside `filters` named `filters.x`.
pub fn changes(old: &Value, new: &Value, prefix: &str) -> Vec<Change> {
    let (Some(old), Some(new)) = (old.as_object(), new.as_object()) else {
        return Vec::new();
    };
    let mut keys: Vec<String> = RECIPE_KEYS
        .iter()
        .filter(|k| old.contains_key(**k) || new.contains_key(**k))
        .map(|k| (*k).to_string())
        .collect();
    let mut rest: Vec<String> = old
        .keys()
        .chain(new.keys())
        .filter(|k| !RECIPE_KEYS.contains(&k.as_str()))
        .cloned()
        .collect();
    rest.sort();
    rest.dedup();
    keys.extend(rest);
    let mut found = Vec::new();
    for key in keys {
        let (was, now) = (old.get(&key), new.get(&key));
        if was == now {
            continue;
        }
        if let (Some(was @ Value::Object(_)), Some(now @ Value::Object(_))) = (was, now) {
            found.extend(changes(was, now, &format!("{prefix}{key}.")));
        } else {
            found.push((format!("{prefix}{key}"), show(was), show(now)));
        }
    }
    found
}

/// Why a sidecar was not used.
#[derive(Debug)]
pub enum Error {
    /// The sidecar records another recipe; nothing was written.
    Refused {
        changes: Vec<Change>,
        old: String,
        new: String,
    },
    /// Not JSON, a key missing, or its fingerprint does not match its
    /// recipe: removing it starts a new baseline.
    Damaged(String),
    /// The sidecar exists but could not be read (permissions, a directory).
    Unreadable(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Refused { old, new, .. } => {
                write!(out, "recipe differs ({} -> {})", short(old), short(new))
            }
            Error::Damaged(why) | Error::Unreadable(why) => out.write_str(why),
        }
    }
}

impl std::error::Error for Error {}

/// Why a run was not recorded. The sidecar is left as it was.
#[derive(Debug)]
pub enum WriteError {
    /// Another recipe landed, or the sidecar was removed, since [`plan`].
    Changed(PathBuf),
    /// The sidecar read again no longer passes the checks.
    Damaged(String),
    /// The sidecar could not be read again.
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    /// The new sidecar could not be written.
    Write {
        path: PathBuf,
        source: std::io::Error,
    },
}

impl std::fmt::Display for WriteError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WriteError::Changed(path) => {
                write!(out, "{} changed during the run; run again", path.display())
            }
            WriteError::Damaged(why) => out.write_str(why),
            WriteError::Read { path, source } => {
                write!(out, "cannot read {} ({source})", path.display())
            }
            WriteError::Write { path, source } => {
                write!(out, "cannot write {} ({source})", path.display())
            }
        }
    }
}

impl std::error::Error for WriteError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            WriteError::Read { source, .. } | WriteError::Write { source, .. } => Some(source),
            WriteError::Changed(_) | WriteError::Damaged(_) => None,
        }
    }
}

/// What recording did.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Baseline,
    Recorded(usize),
    Rebaselined(usize, Vec<String>),
}

impl Outcome {
    pub fn status(&self) -> &'static str {
        match self {
            Outcome::Baseline => "baseline",
            Outcome::Recorded(_) => "recorded",
            Outcome::Rebaselined(..) => "rebaselined",
        }
    }
}

/// What a changed recipe does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnChange {
    Refuse,
    Rebaseline,
}

/// A sidecar read and judged, not yet written.
pub struct Plan {
    path: PathBuf,
    recipe: Value,
    fingerprint: String,
    /// The sidecar's document, `None` when the file is absent.
    doc: Option<Value>,
}

/// The document, or why it is damaged.
fn verified(path: &Path, text: &str) -> Result<Value, String> {
    let bad = |why: String| format!("{} {why}", path.display());
    let doc: Value = serde_json::from_str(text).map_err(|e| bad(format!("is not JSON ({e})")))?;
    let Some(object) = doc.as_object() else {
        return Err(bad("is not a JSON object".to_string()));
    };
    for key in ["fingerprint", "recipe", "runs", "rebaselines"] {
        if !object.contains_key(key) {
            return Err(bad(format!("is missing the key `{key}`")));
        }
    }
    if !object["recipe"].is_object() {
        return Err(bad("`recipe` is not an object".to_string()));
    }
    if !object["runs"].is_array() || !object["rebaselines"].is_array() {
        return Err(bad("`runs` and `rebaselines` must be lists".to_string()));
    }
    if object["fingerprint"].as_str() != Some(fingerprint(&object["recipe"]).as_str()) {
        return Err(bad(
            "stored fingerprint does not match its recipe".to_string()
        ));
    }
    Ok(doc)
}

/// Read the sidecar and judge `recipe` against it. A changed recipe is
/// `Error::Refused` unless `on_change` is `Rebaseline`; nothing is written
/// here.
pub fn plan(path: &Path, recipe: Value, on_change: OnChange) -> Result<Plan, Error> {
    let fingerprint = fingerprint(&recipe);
    let doc = match fs::read_to_string(path) {
        Ok(text) => Some(verified(path, &text).map_err(Error::Damaged)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => {
            return Err(Error::Unreadable(format!(
                "{} cannot be read ({e})",
                path.display()
            )))
        }
    };
    if let Some(doc) = &doc {
        let old = doc["fingerprint"].as_str().unwrap_or_default().to_string();
        if old != fingerprint && on_change == OnChange::Refuse {
            return Err(Error::Refused {
                changes: changes(&doc["recipe"], &recipe, ""),
                old,
                new: fingerprint,
            });
        }
    }
    Ok(Plan {
        path: path.to_path_buf(),
        recipe,
        fingerprint,
        doc,
    })
}

impl Plan {
    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Record one run (`coverage` is the run's own facts) and write the
    /// sidecar. The sidecar is read again first, and a write that finds it
    /// changed to another recipe since `plan` is refused, so a rebaseline made during a long
    /// scan is never overwritten from a stale read.
    // holds-until: two runs finish within the same instant — there is no lock
    // (MSRV 1.85 has no std file lock), so the later rename wins and may lose
    // the other's run entry; a weekly recount does not meet it.
    pub fn write(self, coverage: Value, now: &str) -> Result<Outcome, WriteError> {
        let current = match fs::read_to_string(&self.path) {
            Ok(text) => Some(verified(&self.path, &text).map_err(WriteError::Damaged)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(source) => {
                return Err(WriteError::Read {
                    path: self.path,
                    source,
                })
            }
        };
        let fingerprint_of = |doc: &Option<Value>| {
            doc.as_ref()
                .and_then(|d| d["fingerprint"].as_str().map(str::to_string))
        };
        // Expected: what `plan` saw, or what this run records (another run of
        // the same build got there first). Anything else changed the recipe.
        let found = fingerprint_of(&current);
        if found != fingerprint_of(&self.doc) && found.as_deref() != Some(self.fingerprint.as_str())
        {
            return Err(WriteError::Changed(self.path));
        }
        let run = json!({"at": now, "coverage": coverage});
        let (doc, outcome) = match current {
            None => (
                json!({
                    "fingerprint": self.fingerprint, "recipe": self.recipe,
                    "runs": [run], "rebaselines": [],
                }),
                Outcome::Baseline,
            ),
            Some(mut doc) => {
                let outcome = if doc["fingerprint"] == self.fingerprint.as_str() {
                    if let Some(runs) = doc["runs"].as_array_mut() {
                        runs.push(run);
                    }
                    Outcome::Recorded(doc["runs"].as_array().map_or(0, Vec::len))
                } else {
                    let keys = changes(&doc["recipe"], &self.recipe, "")
                        .into_iter()
                        .map(|(k, _, _)| k)
                        .collect();
                    let entry = json!({
                        "at": now,
                        "from": {"fingerprint": doc["fingerprint"], "recipe": doc["recipe"]},
                        "to": {"fingerprint": self.fingerprint, "recipe": self.recipe},
                    });
                    if let Some(rebaselines) = doc["rebaselines"].as_array_mut() {
                        rebaselines.push(entry);
                    }
                    doc["fingerprint"] = json!(self.fingerprint);
                    doc["recipe"] = self.recipe;
                    if let Some(runs) = doc["runs"].as_array_mut() {
                        runs.push(run);
                    }
                    Outcome::Rebaselined(doc["runs"].as_array().map_or(0, Vec::len), keys)
                };
                (doc, outcome)
            }
        };
        match write_atomic(&self.path, &sorted(&doc)) {
            Ok(()) => Ok(outcome),
            Err(source) => Err(WriteError::Write {
                path: self.path,
                source,
            }),
        }
    }
}

/// Temp file in the same directory, fsync, rename; an existing file keeps its
/// mode.
fn write_atomic(path: &Path, doc: &Value) -> std::io::Result<()> {
    // A sidecar that is a symlink is written through, not replaced. A
    // dangling one has no target to resolve: the rename replaces the link
    // with a regular file, and nothing is created where it pointed.
    let resolved = match fs::canonicalize(path) {
        Ok(target) => target,
        // A sidecar not written yet, or a dangling symlink: its own path.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => path.to_path_buf(),
        Err(e) => return Err(e),
    };
    let path = &resolved;
    let directory = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(directory)?;
    let name = path.file_name().map_or_else(
        || "sidecar".to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    let temp = directory.join(format!("{name}.{}.tmp", std::process::id()));
    let written = (|| {
        let mut text = serde_json::to_string_pretty(doc).map_err(std::io::Error::other)?;
        text.push('\n');
        let mut file = fs::File::create(&temp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        if let Ok(meta) = fs::metadata(path) {
            fs::set_permissions(&temp, meta.permissions())?;
        }
        fs::rename(&temp, path)?;
        if let Ok(dir) = fs::File::open(directory) {
            let _ = dir.sync_all(); // best effort: the rename already happened
        }
        Ok(())
    })();
    if written.is_err() {
        let _ = fs::remove_file(&temp); // cleanup; the write error is returned
    }
    written
}

/// One argument quoted for a POSIX shell: bare when it is safe, else in
/// single quotes with `'` written `'\''`.
pub fn shell_quote(argument: &str) -> String {
    let safe = !argument.is_empty()
        && argument
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_./:=@%+,".contains(&b));
    if safe {
        argument.to_string()
    } else {
        format!("'{}'", argument.replace('\'', "'\\''"))
    }
}

/// The remedy for a damaged sidecar, found before the run or at write time:
/// remove it, then run again. `rerun` is the person's own command.
pub fn damaged_remedy(path: &Path, rerun: &str) -> String {
    format!(
        "to start a new baseline (this discards the recorded runs): rm {} && {rerun}",
        shell_quote(&path.to_string_lossy())
    )
}

/// The notice with its "the audit above is complete" claim removed, for a run
/// whose audit did not reach stdout; a remedy after the claim is kept.
pub fn without_complete_claim(notice: &str) -> String {
    notice.replace(COMPLETE_CLAIM, "")
}

const COMPLETE_CLAIM: &str = "; the audit above is complete";

/// The note for a run that could not be recorded; a damaged sidecar gets the
/// same remedy as one found damaged before the run.
pub fn write_failure_note(failure: &WriteError, path: &Path, rerun: &str) -> String {
    let mut note = format!("not recorded ({failure}){COMPLETE_CLAIM}");
    if matches!(failure, WriteError::Damaged(_)) {
        note.push_str("; ");
        note.push_str(&damaged_remedy(path, rerun));
    }
    note
}

/// The refusal for stderr: what changed, what `--rebaseline` does, and the
/// command to paste. `rerun` is the person's own words, `--rebaseline` added.
pub fn refusal_text(path: &Path, changes: &[Change], old: &str, new: &str, rerun: &str) -> String {
    let mut out = format!(
        "recipe differs from {} ({} -> {}): runs under different recipes are not \
         comparable; rerun with --rebaseline to keep both\n",
        path.display(),
        short(old),
        short(new)
    );
    for (key, was, now) in changes {
        let shown = |v: &str| match v.strip_prefix("classifier:sha256:") {
            Some(digest) => format!(
                "classifier:sha256:{}",
                digest.chars().take(12).collect::<String>()
            ),
            None => v.to_string(),
        };
        out.push_str(&format!("  {key}: {} -> {}\n", shown(was), shown(now)));
    }
    out.push_str("to accept the new recipe, run:\n  ");
    out.push_str(rerun);
    out.push('\n');
    out
}

/// `YYYY-MM-DDTHH:MM:SSZ` for a Unix time.
pub fn iso(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let rest = seconds % 86_400;
    // Civil date from days since 1970-01-01 (Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::output_audit::{DumpClass, DumpOutput, DumpShape};

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gb-ofp-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir); // a fresh directory; absent is fine
        fs::create_dir_all(&dir).unwrap();
        dir.join("fp.json")
    }

    fn fixed() -> Value {
        json!({"script": "s", "tool_version": "v", "source": "é",
               "schema": "x", "filters": {"b": 2, "a": ["z", "y"]}, "window": "w"})
    }

    #[test]
    fn canonical_json_sorts_keys_and_keeps_non_ascii() {
        assert_eq!(
            canonical(&fixed()),
            r#"{"filters":{"a":["z","y"],"b":2},"schema":"x","script":"s","source":"é","tool_version":"v","window":"w"}"#
        );
    }

    /// Computed by `tools/measure_fingerprint.py`: `fingerprint(recipe)` on
    /// the recipe of `fixed()` (non-ASCII value included).
    #[test]
    fn fingerprint_matches_the_python_helper() {
        assert_eq!(
            fingerprint(&fixed()),
            "sha256:2f42ab655d7a3e2c16f4f0fee22a500299f778acaf1fdde2c6ad6cc91ae2aab1"
        );
    }

    /// Every class the audit reports. `Kind::Unmatched` is left out: the
    /// scanner sets it, `Kind::of` never does.
    fn reported() -> Vec<String> {
        let kinds = Kind::ALL
            .into_iter()
            .filter(|kind| *kind != Kind::Unmatched)
            .map(|kind| format!("kind {}", kind.as_str()));
        let dumps = DumpShape::ALL.into_iter().flat_map(|shape| {
            DumpOutput::ALL.map(|output| format!("dump {}", DumpClass { shape, output }))
        });
        kinds.chain(dumps).collect()
    }

    /// The reported classes a probe is in: its kind, and its dump class.
    fn classes((tool, command): (&str, &str)) -> Vec<String> {
        let kind = format!("kind {}", Kind::of(tool, command).as_str());
        let dump = dump_class(command).map(|class| format!("dump {class}"));
        std::iter::once(kind).chain(dump).collect()
    }

    /// The reported classes no probe of `table` is in.
    fn unprobed(table: &[(&str, &str)]) -> Vec<String> {
        let probed: Vec<String> = table.iter().copied().flat_map(classes).collect();
        let mut names = reported();
        names.retain(|name| !probed.contains(name));
        names
    }

    #[test]
    fn every_reported_class_has_a_probe() {
        assert_eq!(unprobed(PROBES), Vec::<String>::new(), "add a probe");
    }

    #[test]
    fn a_class_without_a_probe_is_named() {
        for name in reported() {
            let mut table = PROBES.to_vec();
            table.retain(|probe| !classes(*probe).contains(&name));
            assert!(unprobed(&table).contains(&name), "{name} not named");
        }
    }

    /// The digest is taken over the answers, not the commands alone: a
    /// changed answer moves it while the table stays the same.
    #[test]
    fn the_script_digests_each_answer_of_the_classifier() {
        let table = [("Bash", "cat a.rs; ls"), ("Read", "")];
        let answers = "Bash\tcat a.rs; ls\tshell\tcat\twhole-one (mixed output)\n\
                       Read\t\tread\t\t-";
        assert_eq!(lines_of(&table).join("\n"), answers);
        assert_eq!(
            recipe_from(&table)["script"],
            format!("classifier:sha256:{}", hex(&sha256(answers.as_bytes())))
        );
    }

    #[test]
    fn the_script_moves_when_a_probe_answer_moves() {
        let mut table = PROBES.to_vec();
        let at = table.iter().position(|p| p.1 == "cat a.rs").unwrap();
        table[at] = ("Bash", "sed -n 1,9p a.rs");
        assert_ne!(recipe_from(&table)["script"], recipe()["script"]);
    }

    #[test]
    fn the_recipe_holds_no_path_date_or_session() {
        let text = canonical(&recipe());
        for forbidden in ["/Users", "/home", "2026", "T00:", "since\":"] {
            assert!(!text.contains(forbidden), "{forbidden} in {text}");
        }
    }

    #[test]
    fn baseline_then_runs_then_refusal_then_rebaseline() {
        let path = temp("flow");
        let first = plan(&path, fixed(), OnChange::Refuse).unwrap();
        assert_eq!(
            first.write(json!({"n": 1}), "t1").unwrap(),
            Outcome::Baseline
        );
        let second = plan(&path, fixed(), OnChange::Refuse).unwrap();
        assert_eq!(
            second.write(json!({"n": 2}), "t2").unwrap(),
            Outcome::Recorded(2)
        );

        let before = fs::read(&path).unwrap();
        let mut moved = fixed();
        moved["filters"]["b"] = json!(3);
        match plan(&path, moved.clone(), OnChange::Refuse) {
            Err(Error::Refused { changes, .. }) => {
                assert_eq!(changes, vec![("filters.b".into(), "2".into(), "3".into())]);
            }
            other => panic!("not refused: {:?}", other.err()),
        }
        assert_eq!(fs::read(&path).unwrap(), before);

        let accepted = plan(&path, moved.clone(), OnChange::Rebaseline).unwrap();
        assert_eq!(
            accepted.write(json!({}), "t3").unwrap(),
            Outcome::Rebaselined(3, vec!["filters.b".into()])
        );
        let doc: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(doc["rebaselines"].as_array().unwrap().len(), 1);
        assert_eq!(doc["fingerprint"], json!(fingerprint(&moved)));
    }

    #[test]
    fn rebaseline_on_an_absent_or_identical_sidecar_is_a_plain_run() {
        let path = temp("plain");
        let first = plan(&path, fixed(), OnChange::Rebaseline).unwrap();
        assert_eq!(first.write(json!({}), "t").unwrap(), Outcome::Baseline);
        let again = plan(&path, fixed(), OnChange::Rebaseline).unwrap();
        assert_eq!(again.write(json!({}), "t").unwrap(), Outcome::Recorded(2));
    }

    #[test]
    fn a_damaged_sidecar_is_an_error_even_with_rebaseline() {
        let path = temp("bad");
        for text in [
            "not json",
            "[]",
            r#"{"fingerprint":"x","recipe":{}}"#,
            r#"{"fingerprint":"x","recipe":{},"runs":{},"rebaselines":[]}"#,
            r#"{"fingerprint":"sha256:0","recipe":{},"runs":[],"rebaselines":[]}"#,
        ] {
            fs::write(&path, text).unwrap();
            assert!(
                matches!(
                    plan(&path, fixed(), OnChange::Rebaseline),
                    Err(Error::Damaged(_))
                ),
                "{text}"
            );
        }
    }

    fn leftovers(dir: &Path) -> usize {
        fs::read_dir(dir)
            .unwrap()
            .filter(|e| {
                let name = e.as_ref().unwrap().file_name();
                name.to_string_lossy().ends_with(".tmp")
            })
            .count()
    }

    #[test]
    fn a_failed_write_is_reported_and_leaves_no_temp_file() {
        let path = temp("failed");
        let dir = path.parent().unwrap().to_path_buf();
        let planned = plan(&path, fixed(), OnChange::Refuse).unwrap();
        // A directory sits where the temp file goes: creating it fails, for
        // any user.
        let blocker = dir.join(format!("fp.json.{}.tmp", std::process::id()));
        fs::create_dir(&blocker).unwrap();
        let failure = planned.write(json!({}), "t").unwrap_err();
        let WriteError::Write { source, .. } = &failure else {
            panic!("not a write failure: {failure:?}");
        };
        assert_eq!(
            failure.to_string(),
            format!("cannot write {} ({source})", path.display())
        );
        assert!(std::error::Error::source(&failure).is_some());
        assert!(!path.exists());
        fs::remove_dir(&blocker).unwrap();
        assert_eq!(leftovers(&dir), 0);
    }

    #[cfg(unix)]
    #[test]
    fn a_symlinked_sidecar_is_written_through() {
        let path = temp("link");
        let target = path.parent().unwrap().join("real.json");
        plan(&target, fixed(), OnChange::Refuse)
            .unwrap()
            .write(json!({}), "t1")
            .unwrap();
        std::os::unix::fs::symlink(&target, &path).unwrap();
        plan(&path, fixed(), OnChange::Refuse)
            .unwrap()
            .write(json!({}), "t2")
            .unwrap();
        assert!(fs::symlink_metadata(&path)
            .unwrap()
            .file_type()
            .is_symlink());
        let doc: Value = serde_json::from_slice(&fs::read(&target).unwrap()).unwrap();
        assert_eq!(doc["runs"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn two_first_runs_of_one_build_both_record() {
        let path = temp("race");
        let slow = plan(&path, fixed(), OnChange::Refuse).unwrap();
        let fast = plan(&path, fixed(), OnChange::Refuse).unwrap();
        fast.write(json!({}), "t1").unwrap();
        assert_eq!(slow.write(json!({}), "t2").unwrap(), Outcome::Recorded(2));
    }

    #[test]
    fn a_sidecar_changed_during_the_run_is_not_overwritten() {
        let path = temp("stale");
        plan(&path, fixed(), OnChange::Refuse)
            .unwrap()
            .write(json!({}), "t0")
            .unwrap();
        let slow = plan(&path, fixed(), OnChange::Refuse).unwrap();
        let mut moved = fixed();
        moved["window"] = json!("another rule");
        plan(&path, moved, OnChange::Rebaseline)
            .unwrap()
            .write(json!({}), "t1")
            .unwrap();
        let failure = slow.write(json!({}), "t2").unwrap_err();
        assert!(matches!(failure, WriteError::Changed(_)), "{failure:?}");
        assert_eq!(
            failure.to_string(),
            format!("{} changed during the run; run again", path.display())
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&fs::read(&path).unwrap()).unwrap()["runs"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn a_sidecar_removed_during_the_run_is_not_written_again() {
        let path = temp("removed");
        plan(&path, fixed(), OnChange::Refuse)
            .unwrap()
            .write(json!({}), "t0")
            .unwrap();
        let planned = plan(&path, fixed(), OnChange::Refuse).unwrap();
        fs::remove_file(&path).unwrap();
        let failure = planned.write(json!({}), "t1").unwrap_err();
        assert!(matches!(failure, WriteError::Changed(_)), "{failure:?}");
        assert!(!path.exists());
    }

    #[test]
    fn a_sidecar_damaged_during_the_run_is_left_alone() {
        let path = temp("damaged-late");
        let planned = plan(&path, fixed(), OnChange::Refuse).unwrap();
        fs::write(&path, "[]").unwrap();
        let failure = planned.write(json!({}), "t").unwrap_err();
        assert!(matches!(failure, WriteError::Damaged(_)), "{failure:?}");
        assert_eq!(
            failure.to_string(),
            format!("{} is not a JSON object", path.display())
        );
        assert!(std::error::Error::source(&failure).is_none());
        assert_eq!(fs::read_to_string(&path).unwrap(), "[]");
    }

    #[test]
    fn a_sidecar_unreadable_at_write_time_is_a_read_failure() {
        let path = temp("unreadable-late");
        let planned = plan(&path, fixed(), OnChange::Refuse).unwrap();
        fs::create_dir(&path).unwrap();
        let failure = planned.write(json!({}), "t").unwrap_err();
        let WriteError::Read { source, .. } = &failure else {
            panic!("not a read failure: {failure:?}");
        };
        assert_eq!(
            failure.to_string(),
            format!("cannot read {} ({source})", path.display())
        );
        assert!(std::error::Error::source(&failure).is_some());
    }

    #[cfg(unix)]
    #[test]
    fn a_dangling_symlink_is_replaced_and_its_target_not_created() {
        let path = temp("dangling");
        let target = path.parent().unwrap().join("gone.json");
        std::os::unix::fs::symlink(&target, &path).unwrap();
        let outcome = plan(&path, fixed(), OnChange::Refuse)
            .unwrap()
            .write(json!({}), "t")
            .unwrap();
        assert_eq!(outcome, Outcome::Baseline);
        assert!(fs::symlink_metadata(&path).unwrap().file_type().is_file());
        assert!(fs::symlink_metadata(&target).is_err());
    }

    #[test]
    fn a_unreadable_sidecar_is_not_called_damaged() {
        let path = temp("dir");
        fs::create_dir(&path).unwrap();
        assert!(matches!(
            plan(&path, fixed(), OnChange::Refuse),
            Err(Error::Unreadable(_))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn an_existing_sidecar_keeps_its_mode() {
        use std::os::unix::fs::PermissionsExt;
        let path = temp("mode");
        plan(&path, fixed(), OnChange::Refuse)
            .unwrap()
            .write(json!({}), "t1")
            .unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        plan(&path, fixed(), OnChange::Refuse)
            .unwrap()
            .write(json!({}), "t2")
            .unwrap();
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }

    #[test]
    fn a_non_ascii_script_value_is_cut_on_a_character_boundary() {
        let text = refusal_text(
            Path::new("fp.json"),
            &[(
                "script".into(),
                "classifier:sha256:éééééééééééééé".into(),
                "x".into(),
            )],
            "sha256:é",
            "sha256:ééééééééééééééé",
            "cmd",
        );
        assert!(
            text.contains("classifier:sha256:éééééééééééé -> x"),
            "{text}"
        );
    }

    #[test]
    fn shell_quote_keeps_a_space_and_an_apostrophe_in_one_word() {
        assert_eq!(shell_quote("plain-1.json"), "plain-1.json");
        assert_eq!(shell_quote("a b"), "'a b'");
        assert_eq!(shell_quote("it's a"), "'it'\\''s a'");
        assert_eq!(shell_quote(""), "''");
    }

    #[test]
    fn a_refusal_names_the_keys_and_the_rerun_command() {
        let text = refusal_text(
            Path::new("fp.json"),
            &[(
                "script".into(),
                "classifier:sha256:0123456789abcdef".into(),
                "x".into(),
            )],
            "sha256:aaaaaaaaaaaaaaaa",
            "sha256:bbbbbbbbbbbbbbbb",
            "greenbelay output-audit --rebaseline",
        );
        assert!(text.contains("--rebaseline to keep both"));
        assert!(text.contains("script: classifier:sha256:0123456789ab -> x"));
        assert!(text.ends_with("  greenbelay output-audit --rebaseline\n"));
    }

    #[test]
    fn the_damaged_remedy_removes_the_quoted_sidecar_then_reruns() {
        assert_eq!(
            damaged_remedy(Path::new("it's here.json"), "greenbelay output-audit"),
            "to start a new baseline (this discards the recorded runs): \
             rm 'it'\\''s here.json' && greenbelay output-audit"
        );
    }

    #[test]
    fn a_write_time_damage_gets_the_same_remedy_as_a_pre_run_one() {
        let path = temp("damaged-note");
        let planned = plan(&path, fixed(), OnChange::Refuse).unwrap();
        fs::write(&path, "[]").unwrap();
        let failure = planned.write(json!({}), "t").unwrap_err();
        let note = write_failure_note(&failure, &path, "greenbelay output-audit");
        assert!(note.starts_with("not recorded ("), "{note}");
        assert!(
            note.ends_with(&damaged_remedy(&path, "greenbelay output-audit")),
            "{note}"
        );
        // With the "complete" claim removed (stdout failed), the remedy stays.
        let without = without_complete_claim(&note);
        assert!(!without.contains("audit above"), "{without}");
        assert!(without.contains("rm "), "{without}");
        let changed = WriteError::Changed(path.clone());
        assert!(!write_failure_note(&changed, &path, "x").contains("rm "));
    }

    #[test]
    fn iso_formats_known_instants() {
        assert_eq!(iso(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso(1_766_275_200), "2025-12-21T00:00:00Z");
        assert_eq!(iso(951_782_400), "2000-02-29T00:00:00Z");
    }
}
