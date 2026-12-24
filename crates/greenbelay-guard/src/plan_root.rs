//! Where the plan root and the repositories under it live: `repos=` names, the
//! `GREENBELAY_PLAN_ROOT` variable and the global `plan-review.root` key.
//! Moved here from `greenbelay-process` so the guard's rules (the
//! `pnpm-store-prune` advice) resolve a sibling checkout the way plan review
//! does; `plan_review` re-exports every public item.

use std::path::{Path, PathBuf};

// The two names, spelled once: `concat!` takes literals, not constants.
macro_rules! env_root {
    () => {
        crate::env_var!("PLAN_ROOT")
    };
}
macro_rules! git_key_root {
    () => {
        crate::config_key!("plan-review.root")
    };
}
/// Where `repos=` names resolve: `git config greenbelay.plan-review.<name>.path`
/// for a repository kept elsewhere (dotfiles under `~/.local/share/chezmoi`),
/// else `<plan root>/<name>`. The plan root is `$GREENBELAY_PLAN_ROOT`, else
/// `git config --global greenbelay.plan-review.root`. Name resolution
/// (plan review, `shipped`) then falls back to the working directory (see
/// [`fallback_root`]); the attestations sweep never does.
pub const ENV_ROOT: &str = env_root!();
/// The global git config key that sets the plan root.
pub const GIT_KEY_ROOT: &str = git_key_root!();
/// What to set, named wherever no plan root could be determined.
pub const ROOT_REMEDY: &str = concat!(
    "set ",
    env_root!(),
    " or `git config --global ",
    git_key_root!(),
    " <dir>`"
);

/// Where the plan root came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RootSource {
    Env,
    GitConfig,
    CwdFallback,
}

impl RootSource {
    pub fn label(self) -> &'static str {
        match self {
            RootSource::Env => "env",
            RootSource::GitConfig => "git-config",
            RootSource::CwdFallback => "cwd fallback",
        }
    }
}

/// Where one `repos=` name lives. The config key's subsection keeps the
/// name's case, so any valid name can be configured.
pub fn locate(root: &Path, name: &str) -> PathBuf {
    directory_names(name)
        .into_iter()
        .map(|candidate| place(root, candidate))
        .find(|dir| dir.join(".git").exists())
        .unwrap_or_else(|| place(root, name))
}

/// relais is being renamed to greenlift: the two names are one repository.
const RENAMED: [&str; 2] = ["greenlift", "relais"];

/// The names a repository may be checked out under, in the order they are
/// tried: `greenlift` first for the renamed pair.
pub fn directory_names(name: &str) -> Vec<&str> {
    if RENAMED.contains(&name) {
        RENAMED.to_vec()
    } else {
        vec![name]
    }
}

/// Whether two names are one repository's.
pub fn same_repository(a: &str, b: &str) -> bool {
    directory_names(a).contains(&b)
}

/// Where `name` is configured to be, or `name` under `root`.
fn place(root: &Path, name: &str) -> PathBuf {
    let key = format!("{}plan-review.{name}.path", crate::names::CONFIG_PREFIX);
    match crate::git::output(&["config", "--get", "--type=path", &key]) {
        Some(o) if o.code == 0 && !o.stdout.is_empty() => PathBuf::from(o.stdout),
        _ => root.join(name),
    }
}

/// The explicitly set plan root: `$GREENBELAY_PLAN_ROOT` when non-empty, else
/// the global git config key (a leading `~/` expanded by git). Nothing else.
pub fn explicit_root() -> Option<(PathBuf, RootSource)> {
    pick_explicit(std::env::var_os(ENV_ROOT), || {
        let key = GIT_KEY_ROOT;
        crate::git::output(&["config", "--global", "--get", "--type=path", key])
            .filter(|o| o.code == 0 && !o.stdout.is_empty())
            .map(|o| o.stdout)
    })
}

fn pick_explicit(
    env: Option<std::ffi::OsString>,
    git_config: impl FnOnce() -> Option<String>,
) -> Option<(PathBuf, RootSource)> {
    if let Some(r) = env.filter(|r| !r.is_empty()) {
        return Some((PathBuf::from(r), RootSource::Env));
    }
    git_config().map(|v| (PathBuf::from(v), RootSource::GitConfig))
}

/// With nothing set: `cwd` itself when it is outside a git repository, else
/// the parent of the repository's main worktree, so a linked worktree
/// resolves to its main checkout's parent.
pub fn fallback_root(cwd: &Path) -> Option<PathBuf> {
    use crate::git;
    let Some(common) = git::stdout_in(
        cwd,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    ) else {
        return Some(cwd.to_path_buf()).filter(|c| !c.as_os_str().is_empty());
    };
    let common = PathBuf::from(common);
    let top = if common.file_name().is_some_and(|n| n == ".git") {
        common.parent()?.to_path_buf()
    } else {
        common
    };
    top.parent().map(Path::to_path_buf)
}

/// The directory `repos=` names resolve under, and where it came from: the
/// explicit setting, else the working-directory fallback.
pub fn resolved_root() -> Option<(PathBuf, RootSource)> {
    explicit_root().or_else(|| {
        let cwd = std::env::current_dir().ok()?;
        fallback_root(&cwd).map(|r| (r, RootSource::CwdFallback))
    })
}

/// The directory `repos=` names resolve under.
pub fn root() -> Option<PathBuf> {
    resolved_root().map(|(path, _)| path)
}

#[cfg(test)]
mod renamed_tests {
    use super::*;

    #[test]
    fn a_renamed_checkout_is_found_under_either_name() {
        let root = std::env::temp_dir().join(format!("gb-renamed-{}", std::process::id()));
        std::fs::create_dir_all(root.join("greenlift/.git")).expect("mkdir");
        assert_eq!(locate(&root, "relais"), root.join("greenlift"));
        // A plain leftover directory does not shadow the checkout.
        std::fs::create_dir_all(root.join("relais")).expect("mkdir");
        assert_eq!(locate(&root, "relais"), root.join("greenlift"));
        // With both checked out, greenlift wins for either name.
        std::fs::create_dir_all(root.join("relais/.git")).expect("mkdir");
        assert_eq!(locate(&root, "relais"), root.join("greenlift"));
        assert_eq!(locate(&root, "grh"), root.join("grh"));
        assert!(same_repository("relais", "greenlift"));
        assert!(!same_repository("relais", "grh"));
        let _ = std::fs::remove_dir_all(&root); // temp-dir cleanup: a leftover only costs disk
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn env_outranks_git_config_and_empty_env_is_unset() {
        use super::{pick_explicit, RootSource};
        let git = || Some("/from/git".to_string());
        assert_eq!(
            pick_explicit(Some("/from/env".into()), git),
            Some(("/from/env".into(), RootSource::Env))
        );
        assert_eq!(
            pick_explicit(Some("".into()), git),
            Some(("/from/git".into(), RootSource::GitConfig))
        );
        assert_eq!(
            pick_explicit(None, git),
            Some(("/from/git".into(), RootSource::GitConfig))
        );
        assert_eq!(pick_explicit(None, || None), None);
    }

    #[test]
    fn fallback_is_cwd_outside_a_repository_and_the_main_checkouts_parent_inside() {
        use super::fallback_root;
        use std::process::Command;
        let top = std::env::temp_dir().join(format!("greenbelay-fallback-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&top); // a leftover of an earlier run, or none
        let plain = top.join("plain");
        let main = top.join("ws").join("main");
        std::fs::create_dir_all(&plain).unwrap();
        std::fs::create_dir_all(&main).unwrap();
        let git = |dir: &std::path::Path, args: &[&str]| {
            let out = Command::new("git")
                .arg("-C")
                .arg(dir)
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "commit.gpgsign=false",
                ])
                .args(args)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .output()
                .unwrap();
            assert!(out.status.success(), "{args:?}: {out:?}");
        };
        git(&main, &["init", "-q"]);
        git(&main, &["commit", "-q", "--allow-empty", "-m", "x"]);
        let linked = top.join("elsewhere").join("linked");
        git(
            &main,
            &["worktree", "add", "-q", "-b", "b", linked.to_str().unwrap()],
        );
        let real = |p: &std::path::Path| std::fs::canonicalize(p).unwrap();
        // A scratch directory under the system temp dir is outside any repository.
        assert_eq!(fallback_root(&plain).map(|p| real(&p)), Some(real(&plain)));
        assert_eq!(
            fallback_root(&main).map(|p| real(&p)),
            Some(real(&top.join("ws")))
        );
        assert_eq!(
            fallback_root(&linked).map(|p| real(&p)),
            Some(real(&top.join("ws")))
        );
        let _ = std::fs::remove_dir_all(&top); // scratch under the temp dir: the OS reclaims it
    }
}
