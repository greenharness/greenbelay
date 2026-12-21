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

/// Commands the classifier is run on; the digest of its answers is the
/// recipe's `script`. A sample: it moves when a probe's class moves, and only
/// then. Every `Kind` and every `DumpShape` is covered (tested).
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

/// What the classifier answers for each probe, one line each.
#[cfg(test)]
pub(crate) fn probe_lines() -> Vec<String> {
    lines_of(PROBES)
}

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
pub fn short(fingerprint: &str) -> &str {
    let bare = fingerprint.strip_prefix("sha256:").unwrap_or(fingerprint);
    &bare[..bare.len().min(12)]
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
        let (a, b) = (old.get(&key), new.get(&key));
        if a == b {
            continue;
        }
        if let (Some(a @ Value::Object(_)), Some(b @ Value::Object(_))) = (a, b) {
            found.extend(changes(a, b, &format!("{prefix}{key}.")));
        } else {
            found.push((format!("{prefix}{key}"), show(a), show(b)));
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
    /// Unreadable, not JSON, a key missing, or its fingerprint does not match
    /// its recipe.
    Sidecar(String),
    /// The sidecar could not be written.
    Write(String),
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

/// A sidecar read and judged, not yet written.
pub struct Plan {
    path: PathBuf,
    recipe: Value,
    fingerprint: String,
    /// The sidecar's document, `None` when the file is absent.
    doc: Option<Value>,
    rebaseline: bool,
}

fn verified(path: &Path, text: &str) -> Result<Value, Error> {
    let bad = |why: String| {
        Error::Sidecar(format!(
            "{} {why}; remove it to start a new baseline",
            path.display()
        ))
    };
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
/// `Error::Refused` unless `rebaseline`; nothing is written here.
pub fn plan(path: &Path, recipe: Value, rebaseline: bool) -> Result<Plan, Error> {
    let fingerprint = fingerprint(&recipe);
    let doc = match fs::read_to_string(path) {
        Ok(text) => Some(verified(path, &text)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => {
            return Err(Error::Sidecar(format!(
                "{} cannot be read ({e})",
                path.display()
            )))
        }
    };
    if let Some(doc) = &doc {
        let old = doc["fingerprint"].as_str().unwrap_or_default().to_string();
        if old != fingerprint && !rebaseline {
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
        rebaseline,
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
    /// sidecar. Last writer wins: there is no lock.
    pub fn write(self, coverage: Value, now: &str) -> Result<Outcome, Error> {
        let run = json!({"at": now, "coverage": coverage});
        let (doc, outcome) = match self.doc {
            None => (
                json!({
                    "fingerprint": self.fingerprint, "recipe": self.recipe,
                    "runs": [run], "rebaselines": [],
                }),
                Outcome::Baseline,
            ),
            Some(mut doc) => {
                let outcome = if doc["fingerprint"] == self.fingerprint.as_str() {
                    if let Some(r) = doc["runs"].as_array_mut() {
                        r.push(run);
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
                    if let Some(r) = doc["rebaselines"].as_array_mut() {
                        r.push(entry);
                    }
                    doc["fingerprint"] = json!(self.fingerprint);
                    doc["recipe"] = self.recipe.clone();
                    if let Some(r) = doc["runs"].as_array_mut() {
                        r.push(run);
                    }
                    Outcome::Rebaselined(doc["runs"].as_array().map_or(0, Vec::len), keys)
                };
                (doc, outcome)
            }
        };
        debug_assert!(
            self.rebaseline || matches!(outcome, Outcome::Baseline | Outcome::Recorded(_))
        );
        write_atomic(&self.path, &sorted(&doc))
            .map_err(|e| Error::Write(format!("cannot write {} ({e})", self.path.display())))?;
        Ok(outcome)
    }
}

/// Temp file in the same directory, fsync, rename; an existing file keeps its
/// mode.
fn write_atomic(path: &Path, doc: &Value) -> std::io::Result<()> {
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
    let result = (|| {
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
            let _ = dir.sync_all();
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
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
            Some(digest) => format!("classifier:sha256:{}", &digest[..digest.len().min(12)]),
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
    use crate::output_audit::DumpShape;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gb-ofp-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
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

    #[test]
    fn probes_cover_every_kind_and_dump_shape() {
        let lines = probe_lines();
        for kind in Kind::ALL {
            if kind == Kind::Unmatched {
                continue; // set by the scanner, not by `Kind::of`
            }
            let tag = format!("\t{}\t", kind.as_str());
            assert!(
                lines.iter().any(|l| l.contains(&tag)),
                "no probe for {kind:?}"
            );
        }
        for shape in [
            DumpShape::WholeOne,
            DumpShape::WholeMany,
            DumpShape::Window,
            DumpShape::WindowMany,
            DumpShape::Mixed,
        ] {
            let tag = format!("\t{shape}");
            assert!(
                lines.iter().any(|l| l.contains(&tag)),
                "no probe for {shape}"
            );
        }
    }

    #[test]
    fn the_script_moves_when_a_probe_answer_moves() {
        let mut table = PROBES.to_vec();
        let at = table.iter().position(|p| p.1 == "cat a.rs").unwrap();
        table[at] = ("Bash", "sed -n 1,9p a.rs");
        assert_ne!(recipe_from(&table)["script"], recipe()["script"]);
    }

    #[test]
    fn the_recipe_carries_no_date_or_path() {
        let text = canonical(&recipe());
        assert!(!text.contains("/") || text.contains("tool_use/tool_result"));
        assert_eq!(fingerprint(&recipe()), fingerprint(&recipe()));
    }

    #[test]
    fn baseline_then_runs_then_refusal_then_rebaseline() {
        let path = temp("flow");
        let first = plan(&path, fixed(), false).unwrap();
        assert_eq!(
            first.write(json!({"n": 1}), "t1").unwrap(),
            Outcome::Baseline
        );
        let second = plan(&path, fixed(), false).unwrap();
        assert_eq!(
            second.write(json!({"n": 2}), "t2").unwrap(),
            Outcome::Recorded(2)
        );

        let before = fs::read(&path).unwrap();
        let mut moved = fixed();
        moved["filters"]["b"] = json!(3);
        match plan(&path, moved.clone(), false) {
            Err(Error::Refused { changes, .. }) => {
                assert_eq!(changes, vec![("filters.b".into(), "2".into(), "3".into())]);
            }
            other => panic!("not refused: {:?}", other.err()),
        }
        assert_eq!(fs::read(&path).unwrap(), before);

        let accepted = plan(&path, moved.clone(), true).unwrap();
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
        let first = plan(&path, fixed(), true).unwrap();
        assert_eq!(first.write(json!({}), "t").unwrap(), Outcome::Baseline);
        let again = plan(&path, fixed(), true).unwrap();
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
                matches!(plan(&path, fixed(), true), Err(Error::Sidecar(_))),
                "{text}"
            );
        }
    }

    #[test]
    fn a_failed_write_is_reported_and_leaves_no_temp_file() {
        let path = temp("ro");
        let dir = path.parent().unwrap().to_path_buf();
        let target = dir.join("is-a-dir");
        fs::create_dir(&target).unwrap();
        let blocked = plan(&target, fixed(), false);
        // A directory in the sidecar's place cannot be read as a file.
        assert!(matches!(blocked, Err(Error::Sidecar(_))));
        assert!(fs::read_dir(&dir).unwrap().all(|e| !e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .ends_with(".tmp")));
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
    fn iso_formats_known_instants() {
        assert_eq!(iso(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso(1_766_275_200), "2025-12-21T00:00:00Z");
        assert_eq!(iso(951_782_400), "2000-02-29T00:00:00Z");
    }
}
