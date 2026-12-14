//! `migrate::run` resets the process's cached "is the migration done?" answer
//! around its marker writes (`gitconfig::marker_changed`). This file is its own
//! test process and holds one test, so it may set the process environment and
//! nothing else reads the cache.
//!
//! The config snapshot is left stale on purpose (nothing calls `forget`), so
//! the only thing that can change a read is the re-asked marker answer.
//! Deleting both calls of a pair fails this test. One call of a pair alone is
//! not observable here: nothing reads between them, and only a concurrent
//! reader in that window could cache a stale answer.

use greenbelay_guard::migrate::{machine_in, Direction, Env, Outcome, Wait};
use greenbelay_guard::{gitconfig, names};
use std::fs;
use std::time::Duration;

#[test]
fn a_migration_run_resets_the_cached_marker_answer() {
    let root = std::env::temp_dir().join(format!("gp-marker-cache-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root); // a leftover of a crashed run
    let home = root.join("home");
    let config_dir = root.join("claude");
    fs::create_dir_all(&home).unwrap();
    fs::create_dir_all(&config_dir).unwrap();
    let global = home.join(".gitconfig");
    let new_key = format!("{}probe", names::CONFIG_PREFIX);
    fs::write(&global, "[amont \"agent\"]\n\tprobe = legacy\n").unwrap();

    std::env::set_var("HOME", &home);
    std::env::set_var("CLAUDE_CONFIG_DIR", &config_dir);
    std::env::set_var("GIT_CONFIG_GLOBAL", &global);
    std::env::set_var("GIT_CONFIG_SYSTEM", root.join("system.gitconfig"));
    std::env::set_var("GIT_CONFIG_NOSYSTEM", "1");
    std::env::set_var("XDG_CONFIG_HOME", root.join("xdg"));
    std::env::remove_var("GIT_CONFIG_PARAMETERS");
    std::env::remove_var("GIT_CONFIG_COUNT");
    let env = Env {
        config_dir: config_dir.clone(),
        state_root: root.join("state").join(names::DATA_DIR),
        git_env: None,
    };

    // Not migrated: the new key falls back to the old one. This caches "not done".
    assert_eq!(gitconfig::values(&new_key), ["legacy"]);

    // Forward: the marker appears. The stale snapshot still lacks the new key,
    // so a re-asked "done" answer reads the new key, and finds nothing.
    let outcome = machine_in(
        &env,
        Direction::Forward,
        Wait::Capped(Duration::from_secs(5)),
    )
    .expect("forward migration");
    assert!(matches!(outcome, Outcome::Migrated { .. }));
    assert!(config_dir.join(names::MIGRATE_DONE_MARKER).exists());
    assert!(
        gitconfig::values(&new_key).is_empty(),
        "the forward run left a cached \"not done\" answer behind"
    );

    // That read cached "done". Reverse: the marker goes. A re-asked "not done"
    // answer falls back to the old key in the same stale snapshot.
    let outcome = machine_in(
        &env,
        Direction::Reverse,
        Wait::Capped(Duration::from_secs(5)),
    )
    .expect("reverse migration");
    assert!(matches!(outcome, Outcome::Reversed));
    assert!(!config_dir.join(names::MIGRATE_DONE_MARKER).exists());
    assert_eq!(
        gitconfig::values(&new_key),
        ["legacy"],
        "the reverse run left a cached \"done\" answer behind"
    );

    let _ = fs::remove_dir_all(&root); // best-effort cleanup of a temp dir
}
