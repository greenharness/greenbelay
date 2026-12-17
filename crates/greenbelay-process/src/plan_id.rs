//! One id per plan (`plan-id:` in the front matter), so the plan-review
//! ledger, the panel/hook baseline and `stats --time` key on the plan, not
//! on the plan-mode file, which plan mode reuses for the next plan.
//!
//! - `plan-panel` assigns the id when the front matter has none
//!   ([`ensure`]), and replaces it once the person approved that id with
//!   another body.
//! - The PostToolUse `on_plan_answered` hook records an approval
//!   ([`approve`]), before it takes the ledger lock.
//! - A file's id is *live* ([`live`]) until it was approved with another
//!   body: the hook and `record` read the id through it, so a plan edited
//!   into a new plan never inherits the old one, whether or not `plan-panel`
//!   ran in between.
//! - `plan-panel` maps each body it sees to its id under `ids/`
//!   ([`id_for_body`]), and `record` reads a row's id from that map.
//!
//! The front matter is outside `body_sha`, so writing the id never makes a
//! review stale.

use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use greenbelay_guard::sha256::sha256;

/// The approval record's format.
pub const APPROVAL_SCHEMA: &str = "greenbelay-plan-approval-v1";
/// The body → id map's format.
pub const ID_SCHEMA: &str = "greenbelay-plan-id-v1";

/// How long `plan-panel` waits for the ledger lock before it gives up.
const LOCK_BUDGET: Duration = Duration::from_secs(5);

const CROCKFORD: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// A plan's id: `p-` and 26 Crockford base32 characters.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlanId(String);

impl PlanId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PlanId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<&str> for PlanId {
    type Error = PlanIdError;

    fn try_from(text: &str) -> Result<Self, PlanIdError> {
        let ok = text.strip_prefix("p-").is_some_and(|rest| {
            rest.len() == 26
                && rest
                    .bytes()
                    .all(|b| CROCKFORD.contains(&b.to_ascii_uppercase()))
        });
        if ok {
            Ok(PlanId(text.to_string()))
        } else {
            Err(PlanIdError::Malformed(text.to_string()))
        }
    }
}

/// Why a plan id could not be read, written or recorded. Each message says
/// what to do next.
#[derive(Debug)]
pub enum PlanIdError {
    Malformed(String),
    NoHome {
        plan: Option<PathBuf>,
    },
    Read {
        plan: PathBuf,
        source: std::io::Error,
    },
    Write {
        plan: PathBuf,
        source: std::io::Error,
    },
    Store {
        dir: PathBuf,
        plan: Option<PathBuf>,
    },
    Lock {
        source: std::io::Error,
    },
    Busy {
        plan: PathBuf,
    },
    Changed {
        plan: PathBuf,
    },
    Approval {
        path: PathBuf,
        source: std::io::Error,
    },
}

impl fmt::Display for PlanIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlanIdError::Malformed(text) => write!(f, "{text:?} is not a plan id"),
            PlanIdError::NoHome { plan: Some(plan) } => write!(
                f,
                "no home directory, so the plan-review store cannot be located. Set HOME, then run: greenbelay plan-panel {}",
                plan.display()
            ),
            PlanIdError::NoHome { plan: None } => write!(
                f,
                "no home directory, so the plan-review store cannot be located. Set HOME"
            ),
            PlanIdError::Read { plan, source } => write!(
                f,
                "cannot read plan to add plan-id: {}: {source}",
                plan.display()
            ),
            PlanIdError::Write { plan, source } => write!(
                f,
                "cannot write plan-id: {}: {source}; make it writable, then run: greenbelay plan-panel {}",
                plan.display(),
                plan.display()
            ),
            PlanIdError::Store {
                dir,
                plan: Some(plan),
            } => write!(
                f,
                "cannot create {}; fix its permissions, then run: greenbelay plan-panel {}",
                dir.display(),
                plan.display()
            ),
            PlanIdError::Store { dir, plan: None } => {
                write!(f, "cannot create {}", dir.display())
            }
            PlanIdError::Lock { source } => write!(f, "cannot lock the ledger: {source}"),
            PlanIdError::Busy { plan } => write!(
                f,
                "ledger busy; nothing written. Run again: greenbelay plan-panel {}",
                plan.display()
            ),
            PlanIdError::Changed { plan } => write!(
                f,
                "plan changed under plan-panel; nothing written. Re-read {0}, then run: greenbelay plan-panel {0}",
                plan.display()
            ),
            PlanIdError::Approval { path, source } => {
                write!(f, "cannot write {}: {source}", path.display())
            }
        }
    }
}

impl std::error::Error for PlanIdError {}

fn store() -> Option<PathBuf> {
    Some(greenbelay_guard::journal::dir()?.join("plan-review"))
}

/// The `plan-id:` of a plan's YAML front matter, when it has a valid one.
pub fn read(text: &str) -> Option<PlanId> {
    let mut lines = text.lines();
    if lines.next()?.trim_end() != "---" {
        return None;
    }
    for line in lines {
        if line.trim_end() == "---" {
            return None;
        }
        if let Some(value) = line.strip_prefix("plan-id:") {
            return PlanId::try_from(value.trim()).ok();
        }
    }
    None
}

/// `text` with `plan-id: <id>` in its front matter: the line replaced when
/// there is one, added at the end of the block otherwise, and a block made
/// when the text has none.
pub fn with_id(text: &str, id: &PlanId) -> String {
    let line = format!("plan-id: {id}");
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let close = (lines.first().map(|l| l.trim_end()) == Some("---"))
        .then(|| {
            lines
                .iter()
                .skip(1)
                .position(|l| l.trim_end() == "---")
                .map(|i| i + 1)
        })
        .flatten();
    let Some(close) = close else {
        return format!("---\n{line}\n---\n{text}");
    };
    let mut out = String::new();
    let mut replaced = false;
    for (i, l) in lines.iter().enumerate() {
        if i > 0 && i < close && l.starts_with("plan-id:") {
            out.push_str(&line);
            out.push('\n');
            replaced = true;
            continue;
        }
        if i == close && !replaced {
            out.push_str(&line);
            out.push('\n');
        }
        out.push_str(l);
    }
    out
}

/// A new id: a ULID (48-bit milliseconds, 80 random bits) as `p-` and 26
/// Crockford base32 characters. The random bits come from `/dev/urandom`;
/// off unix, or when it cannot be read, from sha256 of the time, the pid
/// and `salt`.
pub(crate) fn generate(salt: &str) -> PlanId {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let ms = now.as_millis() & ((1u128 << 48) - 1);
    let bytes = urandom().unwrap_or_else(|| {
        let seed = format!("{}:{}:{salt}", now.as_nanos(), std::process::id());
        let mut bytes = [0u8; 10];
        bytes.copy_from_slice(&sha256(seed.as_bytes())[..10]);
        bytes
    });
    let mut ulid = ms << 80;
    for (i, b) in bytes.iter().enumerate() {
        ulid |= (*b as u128) << (72 - 8 * i);
    }
    let mut out = String::from("p-");
    for i in (0..26).rev() {
        out.push(CROCKFORD[((ulid >> (5 * i)) & 31) as usize] as char);
    }
    PlanId(out)
}

#[cfg(unix)]
fn urandom() -> Option<[u8; 10]> {
    use std::io::Read;
    let mut bytes = [0u8; 10];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut bytes))
        .ok()?;
    Some(bytes)
}

#[cfg(not(unix))]
fn urandom() -> Option<[u8; 10]> {
    None
}

/// What [`ensure`] did to the plan file, for `plan-panel`'s stderr.
#[derive(Debug, PartialEq)]
pub enum Assigned {
    /// The file already had a live id.
    Kept(PlanId),
    /// The file had none; it now has this one.
    New(PlanId),
    /// The old id was approved with another body; the file has a new one.
    Replaced { old: PlanId, new: PlanId },
}

impl Assigned {
    pub fn id(&self) -> &PlanId {
        match self {
            Assigned::Kept(id) | Assigned::New(id) => id,
            Assigned::Replaced { new, .. } => new,
        }
    }

    /// The stderr line, when the file changed.
    pub fn note(&self) -> Option<String> {
        match self {
            Assigned::Kept(_) => None,
            Assigned::New(id) => Some(format!("assigned plan-id {id}")),
            Assigned::Replaced { old, new } => {
                Some(format!("replaced plan-id {old} (approved) with {new}"))
            }
        }
    }
}

/// The body `id` was approved at, when the person approved it.
fn approved_body(store: &Path, id: &PlanId) -> Option<String> {
    let file = store.join("approved").join(format!("{id}.json"));
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()?;
    (v.get("schema")?.as_str()? == APPROVAL_SCHEMA)
        .then(|| v.get("body_sha")?.as_str().map(str::to_string))
        .flatten()
}

/// The file's id when it is still live: not approved with another body.
/// A plan approved and then edited into a new plan keeps its `plan-id:`
/// line in the file, but that id is retired, so the answer is `None`.
fn live_in(store: &Path, text: &str) -> Option<PlanId> {
    let id = read(text)?;
    match approved_body(store, &id) {
        Some(body) if body != crate::plan_text::body_sha(text) => None,
        _ => Some(id),
    }
}

/// [`live_in`] over the plan-review store. With no store to ask (no home
/// directory), the file's id stands.
pub fn live(text: &str) -> Option<PlanId> {
    match store() {
        Some(store) => live_in(&store, text),
        None => read(text),
    }
}

/// Gives `plan_file` a live `plan-id:` and maps its body to it.
///
/// The file is written only when its id is absent or retired, so a second
/// run leaves it byte-identical. The write follows `plan-apply`'s protocol:
/// the ledger lock (5 s), a re-read that refuses a file changed since it was
/// read, then an atomic rename. A symlinked plan file is resolved first, so
/// the rename replaces the file, not the link. Errors name what to do next.
pub fn ensure(plan_file: &Path, text: &str) -> Result<Assigned, PlanIdError> {
    let store = store().ok_or_else(|| PlanIdError::NoHome {
        plan: Some(plan_file.to_path_buf()),
    })?;
    ensure_in(&store, plan_file, text, &|| {})
}

/// [`ensure`] over `store`; `after_lock` runs once the lock is held and
/// before the file is re-read (a test changes the file there).
pub(crate) fn ensure_in(
    store: &Path,
    plan_file: &Path,
    text: &str,
    after_lock: &dyn Fn(),
) -> Result<Assigned, PlanIdError> {
    ensure_with_in(store, plan_file, text, text, after_lock)
}

/// [`ensure`] for a caller that also changes the text: the file holds
/// `on_disk`, and `new_text` is what it should hold, plus a live `plan-id:`.
/// The id and the new text land in one atomic write, under the ledger lock,
/// and a file that differs from `on_disk` once the lock is held is refused.
/// Unlike [`ensure`] it writes even when the id is kept, and it skips the
/// lock and the write only when `new_text` equals `on_disk` and the id stays.
/// The id is mapped to the body of `new_text`.
pub fn ensure_with(
    plan_file: &Path,
    on_disk: &str,
    new_text: &str,
) -> Result<Assigned, PlanIdError> {
    let store = store().ok_or_else(|| PlanIdError::NoHome {
        plan: Some(plan_file.to_path_buf()),
    })?;
    ensure_with_in(&store, plan_file, on_disk, new_text, &|| {})
}

pub(crate) fn ensure_with_in(
    store: &Path,
    plan_file: &Path,
    on_disk: &str,
    new_text: &str,
    after_lock: &dyn Fn(),
) -> Result<Assigned, PlanIdError> {
    let plan = crate::plan_review::real(plan_file);
    let body = crate::plan_text::body_sha(new_text);
    let salt = plan.display().to_string();
    let assigned = match read(on_disk) {
        Some(id) => match approved_body(store, &id) {
            Some(approved) if approved != body => Assigned::Replaced {
                old: id,
                new: generate(&salt),
            },
            _ => Assigned::Kept(id),
        },
        None => Assigned::New(generate(&salt)),
    };
    if !matches!(assigned, Assigned::Kept(_)) || new_text != on_disk {
        crate::plan_review::private_dir(store).ok_or_else(|| PlanIdError::Store {
            dir: store.to_path_buf(),
            plan: Some(plan.clone()),
        })?;
        let _lock = match greenbelay_guard::lock::lock_within(
            &store.join("outcomes.jsonl.lock"),
            LOCK_BUDGET,
        ) {
            Ok(Some(lock)) => lock,
            Ok(None) => return Err(PlanIdError::Busy { plan: plan.clone() }),
            Err(source) => return Err(PlanIdError::Lock { source }),
        };
        after_lock();
        let again = std::fs::read_to_string(&plan).map_err(|source| PlanIdError::Read {
            plan: plan.clone(),
            source,
        })?;
        if again != on_disk {
            return Err(PlanIdError::Changed { plan });
        }
        greenbelay_guard::atomic::write_atomic(&plan, &with_id(new_text, assigned.id())).map_err(
            |source| PlanIdError::Write {
                plan: plan.clone(),
                source,
            },
        )?;
    }
    remember(store, &body, assigned.id());
    Ok(assigned)
}

/// Maps `body_sha` to `id` under `ids/`. A failure costs only the map
/// entry (a row then reads the file's id when the body matches), so it is
/// reported on stderr, not fatal.
fn remember(store: &Path, body_sha: &str, id: &PlanId) {
    let bin = greenbelay_guard::names::BIN;
    let dir = store.join("ids");
    if crate::plan_review::private_dir(&dir).is_none() {
        eprintln!(
            "{bin}: cannot create {}; rows of this plan may record no plan_id until it is writable",
            dir.display()
        );
        return;
    }
    let record =
        serde_json::json!({"schema": ID_SCHEMA, "body_sha": body_sha, "plan_id": id.as_str()})
            .to_string();
    let file = dir.join(format!("{body_sha}.json"));
    if let Err(e) = greenbelay_guard::atomic::write_atomic(&file, &record) {
        eprintln!(
            "{bin}: cannot record the plan-id of body {}: {}: {e}",
            &body_sha[..12.min(body_sha.len())],
            file.display()
        );
    }
}

/// Maps the body of `text` to its live `plan-id:`, as [`ensure`] does, for a
/// caller that only reads the plan (`plan-sha`). Nothing is written when the
/// text has no live id; a missing store warns on stderr and is not fatal.
pub fn remember_live(text: &str) {
    let Some(store) = store() else {
        if read(text).is_some() {
            eprintln!(
                "{}: no home directory, so the plan-id of this body is not recorded",
                greenbelay_guard::names::BIN
            );
        }
        return;
    };
    remember_live_in(&store, text);
}

fn remember_live_in(store: &Path, text: &str) {
    if let Some(id) = live_in(store, text) {
        remember(store, &crate::plan_text::body_sha(text), &id);
    }
}

/// The id `plan-panel` mapped `body_sha` to.
pub fn id_for_body(body_sha: &str) -> Option<PlanId> {
    let file = store()?.join("ids").join(format!("{body_sha}.json"));
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()?;
    if v.get("schema")?.as_str()? != ID_SCHEMA {
        return None;
    }
    PlanId::try_from(v.get("plan_id")?.as_str()?).ok()
}

/// Records that the person approved `id` at `body_sha`: one file, written
/// atomically and without the ledger lock, so a busy ledger never loses it.
pub fn approve(id: &PlanId, body_sha: &str) -> Result<(), PlanIdError> {
    let store = store().ok_or(PlanIdError::NoHome { plan: None })?;
    let dir = store.join("approved");
    crate::plan_review::private_dir(&dir).ok_or_else(|| PlanIdError::Store {
        dir: dir.clone(),
        plan: None,
    })?;
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let record = serde_json::json!({
        "schema": APPROVAL_SCHEMA, "plan_id": id.as_str(), "body_sha": body_sha, "approved_at": at,
    })
    .to_string();
    let path = dir.join(format!("{id}.json"));
    greenbelay_guard::atomic::write_atomic(&path, &record)
        .map_err(|source| PlanIdError::Approval { path, source })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh empty directory under the system temp dir.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "greenbelay-plan-id-{name}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir); // absent on a first run
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn generate_is_valid_and_distinct() {
        let a = generate("x");
        let b = generate("x");
        assert!(PlanId::try_from(a.as_str()).is_ok(), "{a}");
        assert_ne!(a, b);
        assert!(PlanId::try_from("p-short").is_err());
        assert!(PlanId::try_from("x-01M7FVXGP6XFZ6EEK02527AQE2").is_err());
    }

    #[test]
    fn read_and_write_the_front_matter() {
        assert_eq!(read("# T\n"), None);
        let id = generate("t");
        let made = with_id("# T\nbody\n", &id);
        assert_eq!(made, format!("---\nplan-id: {id}\n---\n# T\nbody\n"));
        assert_eq!(read(&made), Some(id.clone()));
        let fm = "---\nstatus: active\nbranch: feat/x\n---\n# T\n";
        let added = with_id(fm, &id);
        assert_eq!(
            added,
            format!("---\nstatus: active\nbranch: feat/x\nplan-id: {id}\n---\n# T\n")
        );
        let other = generate("u");
        let replaced = with_id(&added, &other);
        assert_eq!(read(&replaced), Some(other));
        assert_eq!(replaced.matches("plan-id:").count(), 1);
        // A `plan-id:` after the front matter is body text, not the id.
        assert_eq!(read("---\nstatus: x\n---\nplan-id: p-0000\n"), None);
    }

    #[test]
    fn the_id_is_outside_the_body_sha() {
        let text = "---\nstatus: active\n---\n# T\n\n## Goal\nG.\n";
        let with = with_id(text, &generate("s"));
        assert_eq!(
            crate::plan_text::body_sha(text),
            crate::plan_text::body_sha(&with)
        );
    }

    #[test]
    fn a_file_changed_between_the_read_and_the_lock_is_refused_untouched() {
        let dir = scratch("changed");
        let store = dir.join("plan-review");
        let plan = dir.join("plan.md");
        let text = "# T\n\n## Goal\nG.\n";
        std::fs::write(&plan, text).unwrap();
        // The agent's own Edit lands once plan-panel holds the lock.
        let edited = format!("{text}\nEdited meanwhile.\n");
        let err = ensure_in(&store, &plan, text, &|| {
            std::fs::write(&plan, &edited).unwrap();
        })
        .unwrap_err();
        assert!(matches!(err, PlanIdError::Changed { .. }), "{err}");
        let said = err.to_string();
        assert!(
            said.starts_with("plan changed under plan-panel; nothing written. Re-read "),
            "{said}"
        );
        assert!(said.contains("then run: greenbelay plan-panel "), "{said}");
        assert_eq!(std::fs::read_to_string(&plan).unwrap(), edited);
    }

    #[test]
    fn ensure_with_writes_the_id_and_the_text_once_and_skips_a_current_file() {
        let dir = scratch("with");
        let store = dir.join("plan-review");
        let plan = dir.join("plan.md");
        let text = "# T\n\n## Goal\nG.\n";
        std::fs::write(&plan, text).unwrap();
        let new = format!("{text}\n<!-- panel: repos=r -->\n");
        let first = ensure_with_in(&store, &plan, text, &new, &|| {}).unwrap();
        assert!(matches!(first, Assigned::New(_)), "{first:?}");
        let written = std::fs::read_to_string(&plan).unwrap();
        assert!(written.contains("plan-id: p-") && written.ends_with("-->\n"));
        // The id is kept and the text changes: still written, still once.
        let newer = written.replace("repos=r", "repos=s");
        let again = ensure_with_in(&store, &plan, &written, &newer, &|| {}).unwrap();
        assert_eq!(again.id(), first.id());
        assert!(matches!(again, Assigned::Kept(_)), "{again:?}");
        assert_eq!(std::fs::read_to_string(&plan).unwrap(), newer);
        // Nothing to change: no lock, no write.
        let held = store.join("outcomes.jsonl.lock");
        let _ = std::fs::remove_file(&held); // absent when never made; the assert below catches a failed removal
        ensure_with_in(&store, &plan, &newer, &newer, &|| {}).unwrap();
        assert!(!held.exists(), "a current file takes no lock");
    }

    #[test]
    fn ensure_with_replaces_an_approved_id_whose_body_moved_in_the_same_write() {
        let dir = scratch("with-approved");
        let store = dir.join("plan-review");
        let plan = dir.join("plan.md");
        let id = generate("a");
        let text = with_id("# T\n\n## Goal\nG.\n", &id);
        std::fs::write(&plan, &text).unwrap();
        std::fs::create_dir_all(store.join("approved")).unwrap();
        let record = serde_json::json!({
            "schema": APPROVAL_SCHEMA, "plan_id": id.as_str(),
            "body_sha": crate::plan_text::body_sha(&text), "approved_at": 1,
        });
        std::fs::write(
            store.join("approved").join(format!("{id}.json")),
            record.to_string(),
        )
        .unwrap();
        let edited = text.replace("G.", "G, edited.");
        let said = ensure_with_in(&store, &plan, &text, &edited, &|| {}).unwrap();
        assert!(matches!(said, Assigned::Replaced { .. }), "{said:?}");
        let now = std::fs::read_to_string(&plan).unwrap();
        assert!(
            now.contains("G, edited.") && !now.contains(id.as_str()),
            "{now}"
        );
        assert_eq!(read(&now).as_ref(), Some(said.id()));
    }

    #[test]
    fn ensure_with_refuses_a_file_changed_after_the_read_even_when_the_id_is_kept() {
        let dir = scratch("with-changed");
        let store = dir.join("plan-review");
        let plan = dir.join("plan.md");
        let text = with_id("# T\n\n## Goal\nG.\n", &generate("w"));
        std::fs::write(&plan, &text).unwrap();
        let edited = format!("{text}\nEdited meanwhile.\n");
        let err = ensure_with_in(&store, &plan, &text, &format!("{text}\nc\n"), &|| {
            std::fs::write(&plan, &edited).unwrap();
        })
        .unwrap_err();
        assert!(matches!(err, PlanIdError::Changed { .. }), "{err}");
        assert_eq!(std::fs::read_to_string(&plan).unwrap(), edited);
    }

    #[test]
    fn remember_live_maps_the_body_only_when_the_id_is_live() {
        let dir = scratch("remember-live");
        let store = dir.join("plan-review");
        let id = generate("r");
        let with = with_id("# A\n\n## Goal\nA.\n", &id);
        let without = "# B\n\n## Goal\nB.\n";
        remember_live_in(&store, without);
        assert!(!store.join("ids").exists(), "no plan-id, no entry");
        remember_live_in(&store, &with);
        let file = store
            .join("ids")
            .join(format!("{}.json", crate::plan_text::body_sha(&with)));
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        assert_eq!(v["plan_id"], id.as_str());
        assert_eq!(v["schema"], ID_SCHEMA);
    }

    #[test]
    fn a_retired_id_is_not_live_and_an_untouched_one_is() {
        let dir = scratch("live");
        let store = dir.join("plan-review");
        let id = generate("l");
        let a = with_id("# A\n\n## Goal\nA.\n", &id);
        let b = with_id("# B\n\n## Goal\nB, another plan.\n", &id);
        assert_eq!(live_in(&store, &a), Some(id.clone()), "no approval yet");
        std::fs::create_dir_all(store.join("approved")).unwrap();
        let record = serde_json::json!({
            "schema": APPROVAL_SCHEMA, "plan_id": id.as_str(),
            "body_sha": crate::plan_text::body_sha(&a), "approved_at": 1,
        });
        std::fs::write(
            store.join("approved").join(format!("{id}.json")),
            record.to_string(),
        )
        .unwrap();
        assert_eq!(live_in(&store, &a), Some(id), "the approved body itself");
        assert_eq!(live_in(&store, &b), None, "an edit into another plan");
    }
}
