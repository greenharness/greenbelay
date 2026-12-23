//! `amont-agent` — a guard that inspects a shell command before Claude Code
//! runs it.
//!
//! Amont gates `git commit` and `git push`. Neither can see the command string
//! itself, and some defects live only there: `git push … | tail -5` reports the
//! pipe's exit status, so a rejected push reads as success and no git hook is
//! ever in a position to notice.
//!
//! This binary is not on the commit path and takes dependencies. It is a
//! sibling of `amont-fleet` in that respect: opt-in, installed separately, and
//! free to buy features with crates.
//!
//! ## argv
//!
//! The parse follows `crates/amont/src/main.rs` exactly, including its
//! hardest-won rule: **only position 0 is ever tested against the subcommand
//! table.** Everything after it is data. In `amont` that rule exists because a
//! git remote named `install` once ran the installer mid-push; the same class
//! of accident is available to anything that scans argv for a verb.

use greenbelay_guard::activity;
use greenbelay_guard::analysis;
use greenbelay_guard::assertions;
use greenbelay_guard::backtest;
use greenbelay_guard::civil;
use greenbelay_guard::compliance;
use greenbelay_guard::corpus;
use greenbelay_guard::decision;
use greenbelay_guard::doctor;
use greenbelay_guard::git;
use greenbelay_guard::graduate;
use greenbelay_guard::guidance;
use greenbelay_guard::harness_review;
use greenbelay_guard::migrate_plugin;
use greenbelay_guard::names::BIN;
use greenbelay_process::attestations;
use greenbelay_process::block_fingerprint;
use greenbelay_process::block_registry;
use greenbelay_process::change_cause;
use greenbelay_process::content_id;
mod hook;
mod open;
mod plugin_install;
use greenbelay_guard::journal;
use greenbelay_guard::json;
use greenbelay_guard::lsp;
use greenbelay_guard::mine;
use greenbelay_guard::payload;
use greenbelay_guard::push_target;
#[cfg(unix)]
use greenbelay_guard::quiet;
use greenbelay_process::clear_boundary;
use greenbelay_process::code_review;
use greenbelay_process::impl_review_outcomes;
use greenbelay_process::implementation_review;
use greenbelay_process::implementation_review_rule;
use greenbelay_process::plan_apply;
use greenbelay_process::plan_phases;
use greenbelay_process::plan_review;
use greenbelay_process::plan_seats;
use greenbelay_process::plan_text;
use greenbelay_process::plans;
use greenbelay_process::preview;
use greenbelay_process::push_preview;
use greenbelay_process::review_brief;
use greenbelay_process::review_outcomes;
mod rule_table;
mod rulings;
mod suppressions;
use greenbelay_guard::rules;
use greenbelay_guard::session_state;
use greenbelay_guard::settings;
use greenbelay_guard::shape;
use greenbelay_guard::shell;
use greenbelay_guard::shim;
use greenbelay_guard::stale;
use greenbelay_guard::stance;
use greenbelay_guard::transcript;
use greenbelay_guard::ui;
use greenbelay_process::board;
use greenbelay_process::shipped;
use greenbelay_process::worktree;

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = concat!(
    "\
usage: ",
    greenbelay_guard::bin!(),
    " <command>

  hook                  read a Claude Code payload on stdin, decide
  install [--write]     add the hook to settings.json (prints it by default), and
                        place and enable the clear-relay plugin
  uninstall [--write]   remove exactly what install added, the plugin included
  migrate [--reverse] [--dry-run]
                        move this machine's state, git config keys and plugin
                        registration to the current names (or back); --dry-run
                        says what would change and writes nothing
  status                every rule, its stance, and what it has seen
  doctor [--json]       is the guard installed, runnable, and actually firing?
                        --json prints the findings and, apart from health, the
                        hook integration: present, absent, partial or unknown
  corpus check          replay every reviewed judgement through the rules
  graduate <rule> --to advise|deny
  demote <rule>         back to observing, no questions asked
  mine [flags]          shapes the model got wrong that no rule names yet
  output-audit --since <UTC> --until <UTC> [--json]
                        [--fingerprint FILE [--rebaseline]]
                        where tool output went in a window, by kind of call
  size-evidence [--days <n>] [--relay-dir <dir>]
                        clear-at-boundary size decisions of the last n days
                        (default 7) and the clear-relay submissions after each
                        handoff request; unreadable relay logs counted apart
  size-replay [--transcripts <dir>] [--since <YYYY-MM-DD>]
                        replay the size kind over recorded transcripts, Stop
                        by Stop: coverage, fires per week, the release bar
  backtest [flags]      replay your transcripts through the rules
  rollup [--weeks <n>] [--json] [--transcripts <dir>] [-q]
                        firings per week and rule, past the journal's rotation,
                        with each rule's tool calls and the rate per 1,000
  flagged-sessions [--days <1..35>] [--json] [--transcripts <dir>]
                        the sessions of the last n UTC days (default 7) by the
                        deny and advise firings they were shown, with their
                        transcript; counts outlive the journal's rotation
  harness-review [--json] [--check] [--model <id>] [--out <dir>]
                        one row per rule and assertion: firings, compliance
                        per model, shadow-arm share, replay count; writes
                        <out dir>/<date>.json, --out defaulting to
                        <journal dir>/harness-review. --model is the model
                        the review is for (default: the model with the most
                        Bash calls in your transcripts, named in the output).
                        --check prints one line and exits 1 when that default
                        model is not the one the last review was made for
  harness-review --reviewed [--json] [--out <dir>]
                        the past reviews and the models they covered, read only
  change-cause --title <t> (--base <ref> | --path <p>...) [--body-file <f>|-]
                        [--plan-file <f>]... [--json] [--quiet]
                        a fix to a harness part names Cause: and Target: (or
                        Exempt: <reason>) in the body or a changed plan; exit
                        1 refused, 2 usage, 3 I/O or git failure (ADR-0079)
  explain <rule>        every match for one rule, for review
  check '<command>'     run the rules over one command, no stdin
                        [--dialect bash|zsh|unknown, default unknown]
                        [--cwd <dir>, default this directory] [--explain]
                        decide as the hook would in <dir>; --explain also
                        lists rules that matched but were not confirmed
  analyze '<command>'   the shell analysis of one command, as JSON — the
                        interface tools/shell-oracle compares against real
                        shells [--dialect, as for check]
  rules [--json]        every rule, its stance and its evidence; --json is
                        one array, the interface the homebrew tap reads
  preview register --url <url> --guide <file.md> [--repo <dir>] [--open]
                        validate a localhost preview of HEAD for approval
                        and render its guide to a page
  suppressions --staged judge the staged change: a lint suppression it adds
                        without a reason blocks (exit 1); the pre-commit gate
  rulings [--json]      the ruling files the reviewers' rulings are kept in, one
                        path per line; --json is {\"schema\": 1, \"files\": [...]}
  open <url|path>       open a page for the person, through the opener in
                        `git config --global greenbelay.opener`
  plan-sha [--short] [--block [--lang <l>]] [--legacy] [--] <file|->
                        the sha256 of a plan's canonical body, as reviewed
  plan-panel <plan.md>  the review agents a plan still needs, as the
                        plan-review-panel hook will judge it
  plan-review record <plan.md> [--transcript <path>]
                        keep what each reviewer of a plan did, as outcome rows
  plan-review stats [--json] [--model <id>]
                        per (role, model): reviews, findings, accepted ones;
                        marks a seat that is a retire-candidate
  plan-review stats --time [--since <YYYY-MM-DD>] [--json]
                        per landed plan: time to done, blocked and person
                        hours, stops, word growth since round 1
  implementation-review record <plan.md> --verdict <v>
                        keep the implementation review's findings (JSON on
                        stdin) as one outcome row
  plan-apply [--dry-run|--check|--record-fallback] <plan.md>
                        apply the reviewers' Patches to a plan with no model
                        (accepted findings on stdin; exit 3 = some unmatched)
  attestations [--apply]
                        what ~/.claude/greenbelay/attestations keeps and
                        why; --apply moves the rest to a 7-day trash
  tree-sha [--block] [-C <dir>] [--] [<rev>]
                        the content id an implementation review and a
                        preview approval bind to: HEAD's tree without
                        docs/plans/ (not attest's canonical tree)
  block sha [-C <dir>] [--base <ref>]
                        the fingerprint of the branch's change, as a copy of
                        a reviewed block is recognised by
  rules-sha [-C <dir>]  the sha256 of the code rules `greentopo` reports, as an
                        implementation-review brief binds them
  review-brief [-C <dir>] [--plan <path>] [--base <ref>]
                        the implementation-review brief: tree and rules
                        lines, plan, diff, full code rules, decisions
  shipped <plan.md> [--json]
                        what shipped under a plan, derived from git: per
                        repository its merge commits, PRs, releases, and
                        signed provenance
  worktree start|finish ...
                        start a per-task worktree (fetch, board overlap
                        check, add from origin, bootstrap) or finish one
                        (remove only merged work, never --force); see
                        `worktree --help`
  board [--repo <name>...] [--since <dur>] [--fetch] [--json]
                        the work in flight per repository (worktrees, live
                        unmerged branches, their active plan, the sessions
                        working there) and what landed recently, from git
                        and the session activity files
  owner claim|release|show
                        which session owns a worktree or a programme ticket;
                        `owner --help` documents the exit codes (0 done, 1 none
                        recorded or failed, 2 usage, 3 held by a live session)
  who-pushed <branch|sha> [--repo <r>] [--json]
                        which session published a branch or commit, newest
                        first (exit 1 when none is recorded)
  quiet [--max-bytes N[k]] -- <cmd…>
                        run a command with its output in a log file: one line
                        on a pass, the failure on a fail, the real exit code.
                        N is 1 to 48k bytes of excerpt (default 16k); exits
                        1 wrapper failure, 2 usage, 126 cannot execute,
                        127 not found, the command's own code, or
                        128+signal

install/uninstall flags:
  --write               actually edit the file
  --reformat            accept a normalised file when we cannot match its style
  --project             .claude/settings.json instead of ~/.claude
  --local               .claude/settings.local.json

backtest/explain/mine flags:
  --transcripts <dir>   where the .jsonl transcripts live
  --since <YYYY-MM-DD>  ignore entries before this day
  --rule <id>           restrict to one rule (repeatable)
  --sample <n>          sample matches to print per rule
  --format cases        emit matches as reviewable case lines (explain, mine)
  --json                machine-readable output

mine flags:
  --window <n>          tool calls a correction may arrive within (default 3)
  --min-support <n>     calls a shape needs before it is proposed (default 5)
  --min-rate <0..1>     share of them that must have gone wrong (default 0.3)

explain flags:
  --rank novelty        label the matches least like the ones already reviewed
  --out <dir>           explain clear-at-boundary --format cases: write the Stop
                        fixtures there (default: the checkout's
                        tests/corpus/stop/clear-at-boundary/); --sample <n>
                        keeps the n most recent Stops
  --cases <file>        explain clear-at-boundary --format cases: the .cases
                        file whose Stop lines are not printed again (default:
                        the checkout's tests/corpus/clear-at-boundary.cases)

backtest flags:
  --compliance          per model, per week: what the model did NEXT after a
                        rule fired — did the advice change anything?
"
);

enum Sub {
    Hook,
    Install,
    Uninstall,
    Status,
    Doctor,
    Corpus,
    Graduate,
    Demote,
    Backtest,
    Rollup,
    FlaggedSessions,
    HarnessReview,
    ChangeCause,
    Explain,
    Mine,
    OutputAudit,
    SizeEvidence,
    SizeReplay,
    Check,
    Analyze,
    Rules,
    Preview,
    PlanSha,
    PlanPanel,
    PlanReview,
    ImplementationReview,
    PlanApply,
    TreeSha,
    Block,
    RulesSha,
    ReviewBrief,
    Attestations,
    Quiet,
    Shipped,
    Board,
    Worktree,
    Owner,
    WhoPushed,
    Open,
    Suppressions,
    Rulings,
    Migrate,
}

const SUBCOMMANDS: [(&str, Sub); 42] = [
    ("hook", Sub::Hook),
    ("install", Sub::Install),
    ("uninstall", Sub::Uninstall),
    ("status", Sub::Status),
    ("doctor", Sub::Doctor),
    ("corpus", Sub::Corpus),
    ("graduate", Sub::Graduate),
    ("demote", Sub::Demote),
    ("backtest", Sub::Backtest),
    ("rollup", Sub::Rollup),
    ("flagged-sessions", Sub::FlaggedSessions),
    ("harness-review", Sub::HarnessReview),
    ("change-cause", Sub::ChangeCause),
    ("explain", Sub::Explain),
    ("mine", Sub::Mine),
    ("output-audit", Sub::OutputAudit),
    ("size-evidence", Sub::SizeEvidence),
    ("size-replay", Sub::SizeReplay),
    ("check", Sub::Check),
    ("analyze", Sub::Analyze),
    ("rules", Sub::Rules),
    ("preview", Sub::Preview),
    ("plan-sha", Sub::PlanSha),
    ("plan-panel", Sub::PlanPanel),
    ("plan-review", Sub::PlanReview),
    ("implementation-review", Sub::ImplementationReview),
    ("plan-apply", Sub::PlanApply),
    ("tree-sha", Sub::TreeSha),
    ("block", Sub::Block),
    ("rules-sha", Sub::RulesSha),
    ("review-brief", Sub::ReviewBrief),
    ("attestations", Sub::Attestations),
    ("quiet", Sub::Quiet),
    ("shipped", Sub::Shipped),
    ("board", Sub::Board),
    ("worktree", Sub::Worktree),
    ("owner", Sub::Owner),
    ("who-pushed", Sub::WhoPushed),
    ("open", Sub::Open),
    ("suppressions", Sub::Suppressions),
    ("rulings", Sub::Rulings),
    ("migrate", Sub::Migrate),
];

enum Invocation {
    Sub { name: Sub, args: Vec<OsString> },
    Help,
    Version,
    Usage(String),
}

fn parse(argv: Vec<OsString>) -> Invocation {
    let Some(first) = argv.first() else {
        return Invocation::Usage("no command given".into());
    };
    let head = first.to_string_lossy().into_owned();
    if head == "--help" || head == "-h" || head == "help" {
        return Invocation::Help;
    }
    if head == "--version" || head == "-V" {
        return Invocation::Version;
    }
    for (name, sub) in SUBCOMMANDS {
        if head == name {
            return Invocation::Sub {
                name: sub,
                args: argv[1..].to_vec(),
            };
        }
    }
    // Help wins over a word we do not know (cli.help.help-and-version):
    // `amont-agent --bogus --help` is someone asking how to use us.
    if argv.iter().any(|a| a == "--help" || a == "-h") {
        return Invocation::Help;
    }
    Invocation::Usage(format!("unknown command `{head}`"))
}

/// Die quietly when the reader hangs up, like every other Unix filter.
///
/// Rust ignores SIGPIPE at startup, so `amont-agent rules | head` panicked
/// with a backtrace the moment `head` closed the pipe — `println!` hit EPIPE
/// and EPIPE is a panic. Restoring SIGPIPE's default disposition makes the
/// exit what a shell user expects (killed by the signal, status 141).
///
/// It matters more here than in an ordinary filter. This binary's entire
/// claim is that it is composed and predictable in front of somebody's
/// shell; a stack trace out of `rules | head` reads as a crash in exactly
/// the tool you were deciding whether to trust with your commands. It is
/// also the one thing this crate did NOT inherit when it left the amont
/// workspace: amont's `main` has carried this since `list | head` panicked,
/// and the split copied the modules the crate imported rather than the ones
/// it should have.
///
/// `extern "C"` rather than a crate: std already links libc, and a signal
/// disposition is not worth a dependency. Windows has no SIGPIPE; there the
/// pipe-closed write fails an `Err` path instead of raising a signal, and
/// this is a no-op.
#[cfg(unix)]
fn die_on_sigpipe() {
    extern "C" {
        fn signal(signum: i32, handler: usize) -> usize;
    }
    const SIGPIPE: i32 = 13;
    const SIG_DFL: usize = 0;
    unsafe {
        signal(SIGPIPE, SIG_DFL);
    }
}

#[cfg(not(unix))]
fn die_on_sigpipe() {}

/// What a command does about the one-time migration before it runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MigrationMode {
    /// Reads or reports only: no migration.
    Skip,
    /// Try once without waiting; never fail or block the command.
    Zero,
    /// Wait up to the cap for the lock; refuse to run when the migration
    /// cannot finish.
    Capped(std::time::Duration),
}

const MIGRATE_WAIT_CAP: std::time::Duration = std::time::Duration::from_secs(30);

/// A test seam: how long `install` waits for the migration lock, in
/// milliseconds.
const ENV_MIGRATE_WAIT_MS: &str = greenbelay_guard::env_var!("TEST_MIGRATE_WAIT_MS");

/// The migration mode of a subcommand. `migrate` and `doctor` report on the
/// migration themselves; a command asked for help or the version, or asked
/// only to preview or check (`--dry-run`, `--check`), changes nothing; a hook
/// never waits, since its stdout is a decision; `install` waits and refuses.
fn migration_mode(name: &Sub, args: &[OsString]) -> MigrationMode {
    let reads_only = args.iter().any(|arg| {
        arg == "--help"
            || arg == "-h"
            || arg == "--version"
            || arg == "--dry-run"
            || arg == "--check"
    });
    if matches!(name, Sub::Migrate | Sub::Doctor) || reads_only {
        return MigrationMode::Skip;
    }
    match name {
        Sub::Install => MigrationMode::Capped(
            std::env::var(ENV_MIGRATE_WAIT_MS)
                .ok()
                .and_then(|text| text.parse().ok())
                .map_or(MIGRATE_WAIT_CAP, std::time::Duration::from_millis),
        ),
        _ => MigrationMode::Zero,
    }
}

/// Write to stderr without panicking. `eprintln!` panics when stderr is
/// closed, which a command that keeps SIGPIPE ignored (see `main`) can meet.
fn stderr_quietly(message: std::fmt::Arguments<'_>) {
    use std::io::Write as _;
    let _ = std::io::stderr().lock().write_fmt(message); // stderr is the last channel: nowhere left to report
}

/// `eprintln!` that ignores a closed stderr (`stderr_quietly`).
macro_rules! say_err {
    ($($arg:tt)*) => {
        stderr_quietly(format_args!("{}\n", format_args!($($arg)*)))
    };
}

/// `eprint!` that ignores a closed stderr (`stderr_quietly`).
macro_rules! say_err_raw {
    ($($arg:tt)*) => {
        stderr_quietly(format_args!($($arg)*))
    };
}

/// Run the one-time migration before a command. Only a `Capped` command can
/// be refused; for every other mode the command goes on whatever happens,
/// and a command that may talk says once that the migration failed.
fn preflight_migration(name: &Sub, args: &[OsString]) -> Result<(), String> {
    match migration_mode(name, args) {
        MigrationMode::Skip => Ok(()),
        MigrationMode::Zero => {
            let failed = greenbelay_guard::migrate::preflight();
            if failed && !matches!(name, Sub::Hook) {
                say_err!("{BIN}: migration failed (see {BIN} doctor); run {BIN} migrate");
            }
            Ok(())
        }
        MigrationMode::Capped(wait) => greenbelay_guard::migrate::settle(wait).map_err(|error| {
            format!(
                "{error}\nnothing was installed; fix what it names, then run `{BIN} install` again"
            )
        }),
    }
}

/// What `greenbelay migrate` was asked to do.
struct MigrateRequest {
    direction: greenbelay_guard::migrate::Direction,
    dry_run: bool,
}

/// The request in `args`, or the exit code of `--help` or a usage error.
fn parse_migrate(args: &[OsString]) -> Result<MigrateRequest, ExitCode> {
    use greenbelay_guard::migrate::Direction;
    let mut request = MigrateRequest {
        direction: Direction::Forward,
        dry_run: false,
    };
    for arg in args {
        match arg.to_string_lossy().as_ref() {
            "--reverse" => request.direction = Direction::Reverse,
            "--dry-run" => request.dry_run = true,
            "--help" | "-h" => {
                println!(concat!(
                    "usage: ",
                    greenbelay_guard::bin!(),
                    " migrate [--reverse] [--dry-run]"
                ));
                println!();
                println!("Move this machine's state directories, git config keys and plugin");
                println!("registration to the current names; --reverse moves them back.");
                println!("  --dry-run  print what would change; write nothing, take no lock");
                return Err(ExitCode::SUCCESS);
            }
            other => {
                eprintln!("{BIN}: migrate takes --reverse and --dry-run, not {other}");
                return Err(ExitCode::from(2));
            }
        }
    }
    Ok(request)
}

fn run_migrate(args: &[OsString]) -> ExitCode {
    use greenbelay_guard::migrate::{self, MigrateError};
    let request = match parse_migrate(args) {
        Ok(request) => request,
        Err(code) => return code,
    };
    let direction = request.direction;
    let Some(env) = migrate::Env::from_process() else {
        eprintln!("{BIN}: {}", MigrateError::NoHome);
        return ExitCode::FAILURE;
    };
    if request.dry_run {
        return match migrate::machine_plan(&env, direction) {
            Ok(lines) => {
                let registry = migrate_plugin::registry_state_after(&env, direction);
                if lines.is_empty() {
                    // "nothing to do" only when Claude Code's registry needs
                    // nothing either: a script reading it must not be told so
                    // while the plugin stays off.
                    match registry.report() {
                        None => println!("nothing to do: {}", already(direction)),
                        Some(_) => println!("nothing to move: {}", already(direction)),
                    }
                }
                let mut refused = false;
                for line in lines {
                    match line {
                        migrate::PlanLine::Action(text) => println!("would: {text}"),
                        migrate::PlanLine::Refusal { step, reason } => {
                            refused = true;
                            println!("would refuse: {step}: {reason}");
                        }
                    }
                }
                print_registry(&registry, RegistryVoice::WouldThenNeed);
                if refused {
                    eprintln!("migrate would stop: fix what is named above first");
                    return ExitCode::FAILURE;
                }
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{BIN}: {error}");
                ExitCode::FAILURE
            }
        };
    }
    // Say once that another process holds the lock before waiting for it; a
    // lock the probe gets is released at once.
    let probe = greenbelay_guard::lock::lock_within(
        &env.config_dir
            .join(greenbelay_guard::names::MIGRATE_LOCK_FILE),
        std::time::Duration::ZERO,
    );
    if matches!(probe, Ok(None)) {
        eprintln!("{BIN}: waiting for another migration to finish");
    }
    drop(probe);
    let outcome = migrate::machine_in(&env, direction, migrate::Wait::Capped(MIGRATE_WAIT_CAP));
    let verdict = match settled_verdict(&env, direction, outcome) {
        Ok(verdict) => verdict,
        Err(code) => return code,
    };
    if let Err(error) = migrate_local_repository(&env, direction) {
        eprintln!("{BIN}: {error}");
        return ExitCode::FAILURE;
    }
    eprintln!("{verdict}");
    print_registry(&migrate_plugin::registry_state(&env), RegistryVoice::Run);
    ExitCode::SUCCESS
}

/// How the registry diagnostics are phrased. Both go to stderr: they are
/// commands for the person to run, never something greenbelay does.
#[derive(Clone, Copy)]
enum RegistryVoice {
    /// An explicit run that settled: say what to run.
    Run,
    /// A dry run or an install preview: `would then need:` lines.
    WouldThenNeed,
}

/// Say what Claude Code's plugin registry needs, never doing it.
fn print_registry(state: &migrate_plugin::RegistryState, voice: RegistryVoice) {
    use greenbelay_guard::ui::sanitize;
    let Some(report) = state.report() else {
        return;
    };
    let what = sanitize(&report.what);
    if report.commands.is_empty() {
        eprintln!("{what}");
        if let Some(hint) = report.hint {
            eprintln!("  {hint}");
        }
        return;
    }
    match voice {
        RegistryVoice::Run => {
            eprintln!("{what}; run:");
            for command in &report.commands {
                eprintln!("  {}", sanitize(command));
            }
        }
        RegistryVoice::WouldThenNeed => {
            eprintln!("{what}; you would then need to run:");
            for command in &report.commands {
                eprintln!("would then need: {}", sanitize(command));
            }
        }
    }
}

/// What a finished state is called in a "nothing to do" line.
fn already(direction: greenbelay_guard::migrate::Direction) -> &'static str {
    match direction {
        greenbelay_guard::migrate::Direction::Forward => "already migrated",
        greenbelay_guard::migrate::Direction::Reverse => "already reversed",
    }
}

/// The closing line of a run, after its step lines are printed; or the exit
/// code of a run that did not finish, after its error is printed.
fn settled_verdict(
    env: &greenbelay_guard::migrate::Env,
    direction: greenbelay_guard::migrate::Direction,
    outcome: Result<greenbelay_guard::migrate::Outcome, greenbelay_guard::migrate::MigrateError>,
) -> Result<String, ExitCode> {
    use greenbelay_guard::migrate::{self, Direction, MigrateError, Outcome};
    match outcome {
        Ok(Outcome::Migrated { steps, elapsed }) => {
            for step in &steps {
                eprintln!("{step}");
            }
            Ok(if steps.is_empty() {
                "nothing to move".to_string()
            } else {
                format!(
                    "migrated {} steps in {:.1}s",
                    steps.len(),
                    elapsed.as_secs_f64()
                )
            })
        }
        Ok(Outcome::AlreadyDone) => Ok(format!("nothing to do: {}", already(Direction::Forward))),
        Ok(Outcome::ReversedAlready) => {
            Ok(format!("nothing to do: {}", already(Direction::Reverse)))
        }
        Ok(Outcome::Reversed) => Ok("reversed".to_string()),
        Ok(Outcome::Busy) => {
            eprintln!(
                "{BIN}: another process holds the migration lock {}; retry when it finishes",
                env.config_dir
                    .join(greenbelay_guard::names::MIGRATE_LOCK_FILE)
                    .display()
            );
            Err(ExitCode::FAILURE)
        }
        Ok(Outcome::FailedBefore) => {
            let note = migrate::failure_note(env).unwrap_or_default();
            eprintln!(
                "{BIN}: an earlier migration failed: {}; run {BIN} migrate to try again",
                note.trim().replace('\n', ": ")
            );
            Err(ExitCode::FAILURE)
        }
        Err(error) => {
            eprintln!("{BIN}: {error}");
            match (&error, direction) {
                (MigrateError::Locked { .. } | MigrateError::Step { .. }, _) => {}
                (_, Direction::Forward) => eprintln!(
                    "fix what it names, then run {BIN} migrate again (or \
                     run {BIN} migrate --reverse to put everything back)"
                ),
                (_, Direction::Reverse) => {
                    eprintln!("fix what it names, then run {BIN} migrate --reverse again");
                }
            }
            Err(ExitCode::FAILURE)
        }
    }
}

/// An explicit run inside a git repository also renames that repository's own
/// config keys; never a hook's job.
fn migrate_local_repository(
    env: &greenbelay_guard::migrate::Env,
    direction: greenbelay_guard::migrate::Direction,
) -> Result<(), String> {
    let Ok(here) = std::env::current_dir() else {
        return Ok(());
    };
    let inside = std::process::Command::new("git")
        .current_dir(&here)
        .args(["rev-parse", "--is-inside-work-tree"])
        .output()
        .is_ok_and(|output| output.status.success());
    if !inside {
        return Ok(());
    }
    greenbelay_guard::migrate_config::migrate_local(env, &here, direction)
        .map(drop)
        .map_err(|error| error.to_string())
}

fn main() -> ExitCode {
    // `suppressions --staged` must see the index git handed the hook (a
    // temporary one on `commit -a` and `commit <path>`), so it is read here,
    // before the scrub below removes it.
    let hook_index = std::env::var_os("GIT_INDEX_FILE");
    // amont hands a declared pre-commit check the absolute commit index and
    // its owner's per-worktree git-dir; only `suppressions` reads the pair,
    // and the index wins over `GIT_INDEX_FILE` only for a matching owner.
    let index_handoff = suppressions::IndexHandoff::from_env();
    // Claude Code does not spawn us from git, but a session started inside a
    // git hook still carries GIT_DIR / GIT_WORK_TREE, and those beat
    // `current_dir` for every git command we run. `crate::git` builds
    // its own Commands and has no seam to pass an environment through, so the
    // scrub has to happen here. This is the same failure the test harness's
    // `strip_git_env` exists to prevent; it committed to the wrong repository
    // once.
    //
    // NAMED, not a `GIT_` prefix sweep. The sweep took `GIT_CONFIG_GLOBAL`
    // and `GIT_CONFIG_SYSTEM` with it, and those two say where config LIVES
    // rather than which repository this is — so a person who keeps their git
    // config somewhere other than `~/.gitconfig` had every stance they set
    // silently ignored, and this crate's own tests could not point the
    // reader at a fixture. amont's `rehearsal::strip_repo_env` draws the
    // line in the same place and for the same reason.
    for key in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_COMMON_DIR",
        "GIT_PREFIX",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_NAMESPACE",
        "GIT_REFLOG_ACTION",
        "GIT_EXEC_PATH",
    ] {
        std::env::remove_var(key);
    }

    let invocation = parse(std::env::args_os().skip(1).collect());
    // `hook` and `board` feed git children on stdin (`git patch-id`). A
    // child that exits before reading all of it, or is killed at its
    // deadline, would raise SIGPIPE in the feeder and kill the whole
    // process: the hook then exits 141 and its decision is lost. Both keep
    // SIGPIPE ignored, so the write fails as an error the caller handles;
    // `board` already treats EPIPE on its own output as a quiet exit.
    // `suppressions` feeds `git cat-file` the same way. `plan-review` keeps
    // it ignored so that `plan-review stats … | head` ends on EPIPE with the
    // command's own exit code, not by the signal (141). `rollup` keeps it
    // ignored so that `rollup | head` ends on EPIPE after its state writes.
    // `output-audit` keeps it ignored because it records the fingerprint
    // sidecar before it prints: death by the signal would report a recorded
    // run as failed (141), and a retry would record it twice.
    if !matches!(
        invocation,
        Invocation::Sub {
            name: Sub::Hook
                | Sub::Board
                | Sub::Suppressions
                | Sub::PlanReview
                | Sub::Rollup
                | Sub::OutputAudit,
            ..
        }
    ) {
        die_on_sigpipe();
    }
    if let Invocation::Sub { name, args } = &invocation {
        if let Err(why) = preflight_migration(name, args) {
            eprintln!("{BIN}: {why}");
            return ExitCode::FAILURE;
        }
    }
    match invocation {
        Invocation::Help => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        Invocation::Version => {
            println!(
                concat!(greenbelay_guard::bin!(), " {}"),
                env!("CARGO_PKG_VERSION")
            );
            ExitCode::SUCCESS
        }
        Invocation::Usage(why) => {
            eprintln!("{BIN}: {why}\n");
            eprint!("{USAGE}");
            ExitCode::from(2)
        }
        Invocation::Sub { name, args } => match name {
            // `hook` takes no flags: everything it needs arrives on stdin.
            // Claude Code may pass `--event <name>` for readability, and it is
            // accepted and ignored — the payload names its own event, and
            // trusting argv over the payload would let the two disagree.
            Sub::Hook => {
                let _ = args;
                hook::run()
            }
            Sub::Install => run_install(&args, true),
            Sub::Uninstall => run_install(&args, false),
            Sub::Status => run_status(),
            Sub::Doctor => {
                // Non-zero when the guard is not doing anything, so this is
                // usable from a cron job or a SessionStart check without
                // anybody having to read the text.
                if args.iter().any(|a| a == "--help" || a == "-h") {
                    println!(concat!(
                        "usage: ",
                        greenbelay_guard::bin!(),
                        " doctor [--json]"
                    ));
                    println!();
                    println!("Check that the guard is installed and alive; exit 0 when it is.");
                    println!("  --json  print one JSON document: healthy, findings, integration");
                    return ExitCode::SUCCESS;
                }
                if let Some(bad) = args.iter().find(|a| *a != "--json") {
                    eprintln!(
                        concat!(
                            greenbelay_guard::bin!(),
                            ": doctor takes only --json, not {}"
                        ),
                        bad.to_string_lossy()
                    );
                    return ExitCode::from(2);
                }
                let scanned = doctor::scan();
                let mut findings =
                    doctor::run(rule_table::RULES, attestations::doctor_finding(), &scanned);
                findings.push(plan_root_finding());
                findings.push(open::opener_finding());
                if let Ok(project) = std::env::current_dir() {
                    findings.extend(greenbelay_process::agents::review_gaps(&project));
                }
                let healthy = if args.iter().any(|a| a == "--json") {
                    println!(
                        "{}",
                        doctor::json(&findings, &doctor::integration(&scanned))
                    );
                    doctor::healthy(&findings)
                } else {
                    doctor::report(&findings)
                };
                if healthy {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                }
            }
            Sub::Migrate => run_migrate(&args),
            Sub::Corpus => run_corpus(&args),
            Sub::Graduate => run_graduate(&args, true),
            Sub::Demote => run_graduate(&args, false),
            Sub::Backtest => run_backtest(&args, false),
            Sub::Rollup => run_rollup(&args),
            Sub::FlaggedSessions => run_flagged_sessions(&args),
            Sub::HarnessReview => run_harness_review(&args),
            Sub::Explain => run_backtest(&args, true),
            Sub::Mine => run_mine(&args),
            Sub::OutputAudit => run_output_audit(&args),
            Sub::SizeEvidence => run_size_evidence(&args),
            Sub::SizeReplay => run_size_replay(&args),
            Sub::Check => run_check(&args),
            Sub::Analyze => run_analyze(&args),
            Sub::Rules => run_rules(&args),
            Sub::Preview => run_preview(&args),
            Sub::PlanSha => run_plan_sha(&args),
            Sub::ChangeCause => change_cause::run(&args),
            Sub::Shipped => shipped::run(&args),
            Sub::Board => board::run(&args),
            Sub::Worktree => worktree::run(&args),
            Sub::Rulings => rulings::run(&args),
            Sub::Owner => {
                let words: Vec<String> = args
                    .iter()
                    .map(|arg| arg.to_string_lossy().into_owned())
                    .collect();
                ExitCode::from(greenbelay_guard::owner::command::run(&words))
            }
            Sub::WhoPushed => {
                let words: Vec<String> = args
                    .iter()
                    .map(|arg| arg.to_string_lossy().into_owned())
                    .collect();
                ExitCode::from(greenbelay_guard::owner::command::who_pushed(&words))
            }
            Sub::Open => open::run(&args),
            Sub::Suppressions => suppressions::run(&args, index_handoff, hook_index),
            Sub::PlanPanel => run_plan_panel(&args),
            Sub::PlanReview => {
                let (said, code) = review_outcomes::run(&args);
                // `print!` panics on a closed pipe (exit 101); a reader that
                // stops early (`| head`) is not a failure of its own, so the
                // command keeps its own exit code, success or failure.
                use std::io::Write as _;
                let mut out = std::io::stdout().lock();
                match out.write_all(said.as_bytes()).and_then(|()| out.flush()) {
                    Ok(()) => code,
                    Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => code,
                    Err(e) => {
                        eprintln!(
                            "{}: plan-review: cannot write output: {e}",
                            greenbelay_guard::names::BIN
                        );
                        ExitCode::from(1)
                    }
                }
            }
            Sub::ImplementationReview => {
                let (said, code) = impl_review_outcomes::run(&args);
                print!("{said}");
                code
            }
            Sub::PlanApply => {
                let (said, code) = plan_apply::run(&args);
                print!("{said}");
                code
            }
            Sub::TreeSha => run_tree_sha(&args),
            Sub::Block => run_block(&args),
            Sub::RulesSha => run_rules_sha(&args),
            Sub::ReviewBrief => run_review_brief(&args),
            Sub::Attestations => attestations::run_cli(&args),
            #[cfg(unix)]
            Sub::Quiet => quiet::run(&args),
            #[cfg(not(unix))]
            Sub::Quiet => {
                eprintln!(concat!(
                    greenbelay_guard::bin!(),
                    ": quiet is not supported on this platform"
                ));
                ExitCode::from(2)
            }
        },
    }
}

#[derive(Default)]
struct Flags {
    write: bool,
    reformat: bool,
    project: bool,
    local: bool,
    transcripts: Vec<PathBuf>,
    since: Option<civil::Day>,
    only: Vec<String>,
    sample: Option<usize>,
    json: bool,
    format: Option<String>,
    to: Option<String>,
    force: bool,
    window: Option<usize>,
    min_support: Option<u32>,
    min_rate: Option<f64>,
    rank: Option<String>,
    compliance: bool,
    check: bool,
    out: Option<PathBuf>,
    cases: Option<PathBuf>,
    model: Option<String>,
    dialect: Option<rules::Dialect>,
    cwd: Option<PathBuf>,
    explain: bool,
    rest: Vec<String>,
}

fn flags(args: &[OsString]) -> Result<Flags, String> {
    let mut f = Flags::default();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].to_string_lossy().into_owned();
        let value = |i: &mut usize, what: &str| -> Result<String, String> {
            *i += 1;
            args.get(*i)
                .map(|v| v.to_string_lossy().into_owned())
                .ok_or_else(|| format!("{what} needs a value"))
        };
        match a.as_str() {
            "--out" => f.out = Some(PathBuf::from(value(&mut i, &a)?)),
            "--cases" => f.cases = Some(PathBuf::from(value(&mut i, &a)?)),
            "--model" => f.model = Some(value(&mut i, &a)?),
            "--transcripts" => f.transcripts.push(PathBuf::from(value(&mut i, &a)?)),
            "--since" => {
                let v = value(&mut i, &a)?;
                f.since =
                    Some(civil::day_of(&v).ok_or_else(|| format!("--since: `{v}` is not a date"))?);
            }
            "--rule" => f.only.push(value(&mut i, &a)?),
            "--sample" => {
                let v = value(&mut i, &a)?;
                let count: usize = v
                    .parse()
                    .map_err(|_| format!("--sample: `{v}` is not a number"))?;
                if count == 0 {
                    return Err("--sample: takes 1 or more".to_string());
                }
                f.sample = Some(count);
            }
            "--window" => {
                let v = value(&mut i, &a)?;
                f.window = Some(
                    v.parse()
                        .map_err(|_| format!("--window: `{v}` is not a number"))?,
                );
            }
            "--min-support" => {
                let v = value(&mut i, &a)?;
                f.min_support = Some(
                    v.parse()
                        .map_err(|_| format!("--min-support: `{v}` is not a number"))?,
                );
            }
            "--min-rate" => {
                let v = value(&mut i, &a)?;
                let rate: f64 = v
                    .parse()
                    .map_err(|_| format!("--min-rate: `{v}` is not a number"))?;
                if !(0.0..=1.0).contains(&rate) {
                    return Err(format!("--min-rate: `{v}` is not a share between 0 and 1"));
                }
                f.min_rate = Some(rate);
            }
            "--rank" => f.rank = Some(value(&mut i, &a)?),
            "--dialect" => {
                let v = value(&mut i, &a)?;
                f.dialect = Some(
                    rules::Dialect::parse(&v)
                        .ok_or_else(|| format!("--dialect: `{v}` is not bash, zsh or unknown"))?,
                );
            }
            "--cwd" => f.cwd = Some(PathBuf::from(value(&mut i, &a)?)),
            "--explain" => f.explain = true,
            "--compliance" => f.compliance = true,
            "--check" => f.check = true,
            "--json" => f.json = true,
            "--format" => f.format = Some(value(&mut i, &a)?),
            "--to" => f.to = Some(value(&mut i, &a)?),
            "--force" => f.force = true,
            "--write" => f.write = true,
            "--reformat" => f.reformat = true,
            "--project" => f.project = true,
            "--local" => f.local = true,
            other if other.starts_with('-') => return Err(format!("unknown flag `{other}`")),
            other => f.rest.push(other.to_string()),
        }
        i += 1;
    }
    Ok(f)
}

/// Which rules and assertions a backtest replays.
///
/// Both kinds answer to an id, and somebody asking "how often would this have
/// fired" does not care which list it came from.
fn selected(only: &[String]) -> Result<Vec<backtest::Subject>, String> {
    let everything = || {
        rule_table::RULES
            .iter()
            .map(backtest::Subject::Rule)
            .chain(
                assertions::ASSERTIONS
                    .iter()
                    .map(backtest::Subject::Assertion),
            )
            .collect::<Vec<_>>()
    };
    if only.is_empty() {
        return Ok(everything());
    }
    only.iter()
        .map(|id| {
            rules::by_id(rule_table::RULES, id)
                .map(backtest::Subject::Rule)
                .or_else(|| assertions::by_id(id).map(backtest::Subject::Assertion))
                .ok_or_else(|| {
                    let known: Vec<&str> = everything().iter().map(|s| s.id()).collect();
                    format!("no rule `{id}` — known rules: {}", known.join(", "))
                })
        })
        .collect()
}

fn run_backtest(args: &[OsString], explain: bool) -> ExitCode {
    let mut f = match flags(args) {
        Ok(f) => f,
        Err(why) => {
            eprintln!("{BIN}: {why}");
            return ExitCode::from(2);
        }
    };
    if explain {
        match f.rest.len() {
            1 => f.only.push(f.rest[0].clone()),
            _ => {
                eprintln!(concat!(
                    greenbelay_guard::bin!(),
                    ": explain needs exactly one rule"
                ));
                return ExitCode::from(2);
            }
        }
    }
    let chosen = match selected(&f.only) {
        Ok(c) => c,
        Err(why) => {
            eprintln!("{BIN}: {why}");
            return ExitCode::from(2);
        }
    };
    let as_cases = explain && f.format.as_deref() == Some("cases");
    if let Some(other) = f.format.as_deref() {
        if other != "cases" {
            eprintln!("{BIN}: --format takes `cases`, not `{other}`");
            return ExitCode::from(2);
        }
    }
    let exporting = as_cases && f.only == [greenbelay_guard::rules::clear_at_boundary::RULE.id];
    let unused: &[(bool, &str)] = if exporting {
        &[
            (f.since.is_some(), "--since"),
            (f.json, "--json"),
            (f.rank.is_some(), "--rank"),
        ]
    } else if explain {
        &[(f.out.is_some(), "--out"), (f.cases.is_some(), "--cases")]
    } else {
        &[(f.cases.is_some(), "--cases")]
    };
    if let Some((_, name)) = unused.iter().find(|(given, _)| *given) {
        let scope = if exporting {
            "the Stop export does not use"
        } else {
            "only `explain clear-at-boundary --format cases` takes"
        };
        eprintln!("{BIN}: {name}: {scope} it");
        return ExitCode::from(2);
    }
    if exporting {
        return run_export_stops(&f);
    }
    let roots = match transcript::roots(&f.transcripts) {
        Ok(r) => r,
        Err(e) => {
            eprintln!(concat!(greenbelay_guard::bin!(), ": {}"), e.explain());
            return ExitCode::from(2);
        }
    };
    let scan = transcript::Scan {
        roots: &roots,
        tool: "Bash",
        since: f.since,
    };
    let novelty = match f.rank.as_deref() {
        None => false,
        Some("novelty") if explain => true,
        Some("novelty") => {
            eprintln!(concat!(
                greenbelay_guard::bin!(),
                ": --rank novelty is for `explain`, which prints the matches"
            ));
            return ExitCode::from(2);
        }
        Some(other) => {
            eprintln!("{BIN}: --rank takes `novelty`, not `{other}`");
            return ExitCode::from(2);
        }
    };
    if f.compliance {
        return run_compliance(&f, &roots, &scan, &chosen);
    }
    // A review dump wants everything, not a sample: the point is to look at
    // each match once and decide. Novelty ranking is the exception — it
    // answers "which twenty are worth an hour", and ordering every match by
    // novelty is quadratic in a number that runs to thousands.
    let samples = if novelty {
        usize::MAX
    } else {
        f.sample.unwrap_or(if as_cases {
            usize::MAX
        } else if explain {
            40
        } else {
            2
        })
    };
    match backtest::run(&scan, &chosen, samples) {
        Ok(mut report) => {
            if novelty {
                rank_by_novelty(&mut report, f.sample.unwrap_or(20));
            }
            if as_cases {
                // Every line starts unreviewed. The file this is appended to is
                // the same format the reviewer edits in place — one format, so
                // the review is a single pass with no export step to forget.
                println!("{}", corpus::HEADER);
                let mut seen = std::collections::BTreeSet::new();
                for group in &report.samples {
                    for sample in group {
                        if seen.insert(sample.command.clone()) {
                            print!(
                                "{}",
                                corpus::line_for(corpus::Verdict::Unreviewed, &sample.command)
                            );
                        }
                    }
                }
            } else if f.json {
                println!("{}", report.to_json(&roots));
            } else {
                print!("{}", report.render(&roots));
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!(concat!(greenbelay_guard::bin!(), ": {}"), e.explain());
            ExitCode::from(2)
        }
    }
}

/// `explain clear-at-boundary --format cases`: freeze the Stops the rule's
/// journal lines record as fixtures, and print one `?` case line for each.
/// Stdout carries only case lines; the notes and the summary go to stderr.
fn run_export_stops(flags: &Flags) -> ExitCode {
    let rule = greenbelay_guard::rules::clear_at_boundary::RULE.id;
    let out = match &flags.out {
        Some(dir) => dir.clone(),
        None if corpus::checkout_present() => corpus::stop_dir_for(rule),
        None => {
            eprintln!(
                concat!(
                    "{}: this build has no checkout to write fixtures into; ",
                    "pass --out <dir>, or run `cargo run -- explain {} --format cases` ",
                    "from a checkout of ",
                    greenbelay_guard::bin!()
                ),
                BIN, rule
            );
            return ExitCode::from(2);
        }
    };
    let roots = match transcript::roots(&flags.transcripts) {
        Ok(r) => r,
        Err(e) => {
            eprintln!(concat!(greenbelay_guard::bin!(), ": {}"), e.explain());
            return ExitCode::from(2);
        }
    };
    let Some(journal_dir) = journal::dir() else {
        eprintln!("{BIN}: no journal directory: neither CLAUDE_CONFIG_DIR nor HOME is set");
        return ExitCode::from(2);
    };
    let journal_files = match greenbelay_process::clear_boundary_export::journal_files(&journal_dir)
    {
        Ok(files) => files,
        Err(error) => {
            eprintln!("{BIN}: {}: {error}", journal_dir.display());
            return ExitCode::from(2);
        }
    };
    let cases_path = flags
        .cases
        .clone()
        .unwrap_or_else(|| corpus::path_for(rule));
    let cases_text = match std::fs::read_to_string(&cases_path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => {
            eprintln!("{BIN}: {}: {error}", cases_path.display());
            return ExitCode::from(2);
        }
    };
    let mut options = greenbelay_process::clear_boundary_export::Options::new(out);
    options.journal = journal_files;
    options.transcripts = transcript::files(&roots);
    options.transcript_roots = roots.dirs.clone();
    options.cases_text = cases_text;
    options.sample = flags.sample;
    options.home = std::env::var("HOME").ok();
    let report = greenbelay_process::clear_boundary_export::export(&options);
    for note in &report.notes {
        eprintln!("{BIN}: {note}");
    }
    if report.found_nothing() {
        eprintln!(
            "{BIN}: no clear-at-boundary lines in {}",
            journal_dir.display()
        );
        return ExitCode::FAILURE;
    }
    eprintln!("{}", report.summary());
    for line in &report.stdout {
        println!("{line}");
    }
    if report.failed() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Keep the `n` matches least like the cases already reviewed, and least like
/// each other.
///
/// The default sample is the first `n` matches the walk met, which is the
/// oldest project, the oldest session, and — because a habit repeats — very
/// often twenty spellings of one command. Labelling those costs the same
/// hour and moves the precision estimate by almost nothing. This picks the
/// hour's worth that moves it most.
fn rank_by_novelty(report: &mut backtest::Report, n: usize) {
    for (i, subject) in report.rules.iter().enumerate() {
        // Already-labelled cases are seeds: they are the neighbourhoods the
        // corpus already covers, and a second review pass should not hand
        // back the first pass's cases.
        let seeds: Vec<shape::Shape> = corpus::read(subject.id())
            .iter()
            .map(|c| shape::Shape::of_command(&c.command))
            .collect();
        let candidates: Vec<shape::Shape> = report.samples[i]
            .iter()
            .map(|s| shape::Shape::of_command(&s.command))
            .collect();
        let picked = shape::pick_novel(&candidates, &seeds, n);
        // In the greedy order, which is "most novel first": a reviewer who
        // stops halfway has still labelled the half that was worth most.
        let mut held: Vec<Option<backtest::Sample>> =
            report.samples[i].drain(..).map(Some).collect();
        report.samples[i] = picked.iter().filter_map(|&j| held[j].take()).collect();
    }
}

/// `harness-review`: the ADR-0042 review table, or with `--check` the one line
/// that says a model has not been reviewed yet.
fn run_harness_review(args: &[OsString]) -> ExitCode {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(concat!("usage: ", greenbelay_guard::bin!(), " harness-review [--json] [--check] [--model <id>] [--transcripts <dir>] [--since <date>] [--out <dir>]"));
        println!(concat!(
            "       ",
            greenbelay_guard::bin!(),
            " harness-review --reviewed [--json] [--out <dir>]"
        ));
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--reviewed") {
        let rest: Vec<OsString> = args
            .iter()
            .filter(|a| *a != "--reviewed")
            .cloned()
            .collect();
        return run_harness_reviewed(&rest);
    }
    let f = match flags(args) {
        Ok(f) => f,
        Err(why) => {
            eprintln!("{BIN}: {why}");
            return ExitCode::from(2);
        }
    };
    if let Some(operand) = f.rest.first() {
        eprintln!("{BIN}: harness-review takes no operand, got `{operand}`");
        return ExitCode::from(2);
    }
    let Some(journal_dir) = journal::dir() else {
        eprintln!(concat!(
            greenbelay_guard::bin!(),
            ": no home directory, so no journal directory"
        ));
        return ExitCode::from(2);
    };
    let roots = match transcript::roots(&f.transcripts) {
        Ok(r) => r,
        Err(e) => {
            eprintln!(concat!(greenbelay_guard::bin!(), ": {}"), e.explain());
            return ExitCode::from(2);
        }
    };
    let scan = transcript::Scan {
        roots: &roots,
        tool: "Bash",
        since: f.since,
    };
    let out = f
        .out
        .clone()
        .unwrap_or_else(|| harness_review::reviews_dir(&journal_dir));
    if f.check {
        return match harness_review::check(&out, &scan) {
            Ok(None) => ExitCode::SUCCESS,
            Ok(Some(line)) => {
                println!("{line}");
                ExitCode::FAILURE
            }
            Err(e) => {
                eprintln!(concat!(greenbelay_guard::bin!(), ": {}"), e.explain());
                ExitCode::from(2)
            }
        };
    }
    let today = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => day_of_seconds(d.as_secs()),
        Err(e) => {
            eprintln!("{BIN}: cannot read the clock: {e}");
            return ExitCode::from(2);
        }
    };
    let table: Vec<&'static rules::Rule> = rule_table::RULES.iter().collect();
    let review = match harness_review::review(
        &scan,
        &table,
        stance_of_part,
        &journal::paths(),
        today,
        f.model.as_deref(),
    ) {
        Ok(r) => r,
        Err(e) => {
            eprintln!(concat!(greenbelay_guard::bin!(), ": {}"), e.explain());
            return ExitCode::from(2);
        }
    };
    if let Err(e) = harness_review::write(&out, &review) {
        eprintln!("{BIN}: could not write the review file: {e}");
        return ExitCode::from(2);
    }
    if f.json {
        println!("{}", review.to_json());
    } else {
        print!("{}", review.render());
    }
    ExitCode::SUCCESS
}

/// `harness-review --reviewed`: the past reviews and the models they covered,
/// read only (a published query, decisions ADR-0088).
fn run_harness_reviewed(args: &[OsString]) -> ExitCode {
    // Only `--json` and `--out` mean anything here; `flags()` would accept
    // and ignore the rest.
    let mut words = args.iter().map(|a| a.to_string_lossy());
    while let Some(word) = words.next() {
        let name = word.split_once('=').map_or(word.as_ref(), |(name, _)| name);
        match name {
            "--json" => {}
            "--out" => {
                if !word.contains('=') {
                    words.next(); // its value
                }
            }
            other if other.starts_with('-') => {
                eprintln!("{BIN}: --reviewed cannot be combined with {other}");
                return ExitCode::from(2);
            }
            _ => {}
        }
    }
    let given = match flags(args) {
        Ok(given) => given,
        Err(why) => {
            eprintln!("{BIN}: {why}");
            return ExitCode::from(2);
        }
    };
    if let Some(operand) = given.rest.first() {
        eprintln!("{BIN}: harness-review takes no operand, got `{operand}`");
        return ExitCode::from(2);
    }
    let out = match given.out.clone() {
        Some(out) => out,
        None => {
            let Some(journal_dir) = journal::dir() else {
                eprintln!(concat!(
                    greenbelay_guard::bin!(),
                    ": no home directory, so no journal directory"
                ));
                return ExitCode::from(2);
            };
            harness_review::reviews_dir(&journal_dir)
        }
    };
    let list = match harness_review::reviewed(&out) {
        Ok(list) => list,
        Err(err) => {
            eprintln!(
                "{BIN}: harness-review --reviewed: cannot list {}: {err}; check its permissions",
                out.display()
            );
            return ExitCode::FAILURE;
        }
    };
    let text = if given.json {
        format!("{}\n", list.to_json())
    } else {
        for name in &list.unreadable {
            eprintln!("unreadable: {name}");
        }
        list.rows()
    };
    write_stdout_quietly(&text)
}

/// Write `text` to stdout; a closed pipe ends quietly, any other failure is
/// one stderr line and exit 1.
fn write_stdout_quietly(text: &str) -> ExitCode {
    use std::io::Write as _;
    match std::io::stdout().lock().write_all(text.as_bytes()) {
        Err(err) if err.kind() != std::io::ErrorKind::BrokenPipe => {
            eprintln!("{BIN}: cannot write the report: {err}");
            ExitCode::FAILURE
        }
        _ => ExitCode::SUCCESS,
    }
}

const FLAGGED_SESSIONS_USAGE: &str =
    "usage: greenbelay flagged-sessions [--days <1..35>] [--json] [--transcripts <dir>]";

/// `greenbelay flagged-sessions`: the sessions of the last days by the deny
/// and advise firings they were shown (a published query, decisions ADR-0088).
/// Reads only: the journal first, then the roll-up.
fn run_flagged_sessions(args: &[OsString]) -> ExitCode {
    use greenbelay_guard::{flagged_sessions, rollup};
    let mut days = flagged_sessions::DEFAULT_DAYS;
    let mut json = false;
    let mut transcripts: Vec<PathBuf> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let word = args[i].to_string_lossy().into_owned();
        // `--name=value` or `--name value`; a separate value stays an OsString,
        // so a non-UTF-8 path survives.
        let (flag_name, inline): (String, Option<OsString>) =
            match args[i].to_str().and_then(|w| w.split_once('=')) {
                Some((name, value)) if name.starts_with("--") => {
                    (name.to_string(), Some(OsString::from(value)))
                }
                _ => (word.clone(), None),
            };
        match flag_name.as_str() {
            "--help" | "-h" => {
                println!("{FLAGGED_SESSIONS_USAGE}");
                return ExitCode::SUCCESS;
            }
            "--json" if inline.is_none() => json = true,
            "--days" | "--transcripts" => {
                let flag_value = inline.or_else(|| {
                    i += 1;
                    args.get(i).cloned()
                });
                let Some(flag_value) = flag_value else {
                    eprintln!("{BIN}: {flag_name} needs a value\n{FLAGGED_SESSIONS_USAGE}");
                    return ExitCode::from(2);
                };
                if flag_name == "--days" {
                    match flagged_sessions::parse_days(&flag_value.to_string_lossy()) {
                        Ok(n) => days = n,
                        Err(why) => {
                            eprintln!("{BIN}: {why}\n{FLAGGED_SESSIONS_USAGE}");
                            return ExitCode::from(2);
                        }
                    }
                } else {
                    transcripts.push(PathBuf::from(flag_value));
                }
            }
            other => {
                eprintln!(
                    "{BIN}: flagged-sessions: unknown argument `{other}`\n{FLAGGED_SESSIONS_USAGE}"
                );
                return ExitCode::from(2);
            }
        }
        i += 1;
    }
    let Some(journal_path) = journal::path() else {
        eprintln!("{BIN}: cannot find the state directory (is HOME set?)");
        return ExitCode::FAILURE;
    };
    // Explicit roots must exist; the default ones may not, which only means no
    // transcript paths.
    let roots = match transcript::roots(&transcripts) {
        Ok(roots) => roots.dirs,
        Err(e) if !transcripts.is_empty() => {
            eprintln!(concat!(greenbelay_guard::bin!(), ": {}"), e.explain());
            return ExitCode::from(2);
        }
        Err(_) => Vec::new(),
    };
    let journal_paths = journal::paths();
    // `rollup::load` skips a file it cannot read, so a generation that exists
    // and cannot be opened is refused here. A read that fails after this open
    // succeeded is not caught; a generation a fold deletes in between is
    // already in the roll-up, which is read last.
    for path in &journal_paths {
        if let Err(err) = std::fs::File::open(path) {
            if err.kind() != std::io::ErrorKind::NotFound {
                eprintln!(
                    "{BIN}: flagged-sessions: cannot read the journal {}: {err}; check its permissions",
                    path.display()
                );
                return ExitCode::FAILURE;
            }
        }
    }
    let rollup_path = rollup::path_beside(&journal_path);
    let counted = rollup::load(&journal_paths, &rollup_path);
    if let Some(problem) = &counted.problem {
        let why = match problem {
            rollup::Problem::UnknownVersion(version) => format!(
                "it is `{version}`, this build reads `{}`; a newer greenbelay wrote it, so upgrade this one",
                rollup::FORMAT
            ),
            rollup::Problem::Unreadable(failure) => {
                format!("cannot read it: {}; check its permissions", failure.why())
            }
        };
        eprintln!(
            "{BIN}: flagged-sessions: {}: {why}; no counts printed",
            rollup_path.display()
        );
        return ExitCode::FAILURE;
    }
    let today = day_of_seconds(unix_now());
    let index = flagged_sessions::transcript_index(&roots);
    let report = flagged_sessions::query(&counted, today, days, &index);
    let text = if json {
        format!("{}\n", report.to_json())
    } else {
        for note in report.notes() {
            eprintln!("{note}");
        }
        report.rows()
    };
    write_stdout_quietly(&text)
}

fn stance_of_part(part: &backtest::Subject) -> rules::Stance {
    match part {
        backtest::Subject::Rule(r) => stance::resolve(r),
        backtest::Subject::Assertion(a) => stance::resolve_assertion(a),
    }
}

fn run_compliance(
    f: &Flags,
    roots: &transcript::Roots,
    scan: &transcript::Scan,
    chosen: &[backtest::Subject],
) -> ExitCode {
    // Assertions check what a command that already ran actually did, so
    // "what did the model do next" is a different question with a different
    // answer. Named rather than silently dropped.
    let rules: Vec<&'static rules::Rule> = chosen
        .iter()
        .filter_map(|s| match s {
            backtest::Subject::Rule(r) => Some(*r),
            backtest::Subject::Assertion(_) => None,
        })
        .collect();
    if rules.is_empty() {
        eprintln!(concat!(
            greenbelay_guard::bin!(),
            ": --compliance is about rules, and none were selected"
        ));
        return ExitCode::from(2);
    }
    let options = compliance::Options {
        window: f.window.unwrap_or(compliance::Options::default().window),
    };
    match compliance::run(scan, &rules, options) {
        Ok(report) => {
            if f.json {
                println!("{}", report.to_json(roots));
            } else {
                print!("{}", report.render(roots));
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!(concat!(greenbelay_guard::bin!(), ": {}"), e.explain());
            ExitCode::from(2)
        }
    }
}

const OUTPUT_AUDIT_USAGE: &str = concat!(
    "\
usage: ",
    greenbelay_guard::bin!(),
    " output-audit --since <UTC> --until <UTC>
                                [--transcripts <dir>]... [--json]
                                [--fingerprint FILE [--rebaseline]]

Where tool output went: the bytes tool results put into session context in
the window [since, until), by kind of call (ci-log-failed, ci-log,
ci-status, check, check-quiet, check-git-hook, git, shell, read, search,
edit, agent, lsp, web, mcp, other-tool, unmatched), apart from subagents,
beside the token usage the transcripts report, by model. Bash results are
also broken down by command family (the program, plus the subcommand for
git, gh, kubectl, cargo, npm, pnpm, docker, brew, greenbelay, greengate,
relais and amont), for the main conversation and for subagents. Bash file
dumps (`cat`, `sed -n`, `head`, `tail`, read as `whole-file-dump` reads
them) are broken down by class: one or many whole files, one or many
windows, or mixed, marked `(mixed output)` when another clause also prints,
with the results over 8 KiB, those with long lines (average over 400 B),
those the Read tool would have cut (over 2,000 B) and the hook refusals.
(`long`, `cuts` and `refus` head the text table; `persisted`, the results too
large to return, is reported in --json only.)

Each result, each agent launch and each message counts once, however many
times a resumed session copies it. `over 200 B` is the share of passing
results beyond 200 bytes each: what a one-line quiet summary would not
carry, a proxy, not a measure. Usage is what the transcripts report: not
billing and not quota. The output carries counts only, no command or
result text beyond program names.

  --since, --until  UTC instants, YYYY-MM-DDTHH:MM:SS[.fff]Z
  --transcripts     a transcript root (repeatable; default: the Claude
                    config directory's projects/)
  --json            the aggregate as JSON, exact integers
  --fingerprint FILE
                    record the counting recipe (the classifier's answers,
                    the thresholds, the window rule) in FILE and refuse a
                    run whose recipe differs: weeks counted by different
                    builds are not comparable. One line on stderr says
                    what was recorded; the JSON gains a `fingerprint` key
  --rebaseline      with --fingerprint: accept a changed recipe, keeping
                    both on record

Exit 0, also when some files could not be read (the coverage line and the
JSON `coverage.complete` say so); 1 when the transcripts cannot be found,
FILE is damaged or cannot be written (the audit is still printed in the
last case); 2 on a usage error; 3 when the recipe differs from FILE's
(nothing printed on stdout, nothing written).
"
);

const SIZE_EVIDENCE_USAGE: &str = "usage: greenbelay size-evidence [--days <n>] [--relay-dir <dir>]

The size kind of clear-at-boundary (ADR-0083): its decisions past the size,
read from <data dir>/size-evidence/ (kept 30 days, apart from the journal),
with each handoff request paired to a clear-relay `submit` of the same
session within 2 h.

  --days <n>         the window, in days back from now (default 7)
  --relay-dir <dir>  the clear-relay logs (default: the plugin's default
                     stateDir, <state dir>/greenbelay/clear-relay)

A request is unheeded when no submit followed, also when the relay never
armed and wrote no log; evidence is missing only when the relay directory
or a session's log cannot be read. Exit 0; 1 when there is no data
directory; 2 on a usage error.
";

/// `size-evidence [--days <n>] [--relay-dir <dir>]`: the size kind's
/// decisions, read from its own day files, with each handoff request paired
/// to a clear-relay submit.
fn run_size_evidence(args: &[OsString]) -> ExitCode {
    use greenbelay_process::size_evidence;
    let args: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{SIZE_EVIDENCE_USAGE}");
        return ExitCode::SUCCESS;
    }
    let usage = |why: &str| {
        eprintln!("{BIN}: size-evidence: {why}; try `{BIN} size-evidence --help`");
        ExitCode::from(2)
    };
    let mut days = 7;
    let mut relay_dir = size_evidence::relay_dir();
    let mut words = args.iter();
    while let Some(word) = words.next() {
        let (flag, attached) = match word.split_once('=') {
            Some((flag, value)) if flag.starts_with("--") => (flag, Some(value.to_string())),
            Some(_) | None => (word.as_str(), None),
        };
        if !matches!(flag, "--days" | "--relay-dir") {
            return usage(&format!("unexpected argument `{word}`"));
        }
        let Some(setting) = attached.or_else(|| words.next().cloned()) else {
            return usage(&format!("{flag} needs a value"));
        };
        if flag == "--relay-dir" {
            relay_dir = Some(std::path::PathBuf::from(setting));
            continue;
        }
        match setting.parse::<u64>() {
            Ok(n) if n > 0 => days = n,
            _ => return usage("--days needs a whole number of days above 0"),
        }
    }
    let (Some(evidence_dir), Some(relay_dir)) = (size_evidence::dir(), relay_dir) else {
        eprintln!(
            "{BIN}: size-evidence: no data or state directory (set HOME, or pass --relay-dir)"
        );
        return ExitCode::from(1);
    };
    let since = size_evidence::since(size_evidence::now_ms(), days);
    let report = size_evidence::report_in(&evidence_dir, &relay_dir, since);
    print!("{}", report.render(days));
    ExitCode::SUCCESS
}

const SIZE_REPLAY_USAGE: &str =
    "usage: greenbelay size-replay [--transcripts <dir>] [--since <YYYY-MM-DD>]

Replays the size kind of clear-at-boundary (ADR-0083) at deny over the
transcripts under <dir> (default: <Claude config dir>/projects), from the
day given (default: all), and prints whether its bar is met: at least one
fire a day, at most 10% of fires held wrongly (a background task launched
before the fire was still running).

Exit 0 whether or not the bar is met (the first line says); 1 when the
transcripts directory is missing; 2 on a usage error.
";

/// `size-replay [--transcripts <dir>] [--since <YYYY-MM-DD>]`.
fn run_size_replay(args: &[OsString]) -> ExitCode {
    let args: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{SIZE_REPLAY_USAGE}");
        return ExitCode::SUCCESS;
    }
    let usage = |why: &str| {
        eprintln!("{BIN}: size-replay: {why}; try `{BIN} size-replay --help`");
        ExitCode::from(2)
    };
    let mut root = greenbelay_guard::settings::config_dir().map(|dir| dir.join("projects"));
    let mut since = String::from("0000-00-00");
    let mut words = args.iter();
    while let Some(word) = words.next() {
        let (flag, attached) = match word.split_once('=') {
            Some((flag, value)) if flag.starts_with("--") => (flag, Some(value.to_string())),
            Some(_) | None => (word.as_str(), None),
        };
        if !matches!(flag, "--transcripts" | "--since") {
            return usage(&format!("unexpected argument `{word}`"));
        }
        let Some(setting) = attached.or_else(|| words.next().cloned()) else {
            return usage(&format!("{flag} needs a value"));
        };
        if flag == "--transcripts" {
            root = Some(std::path::PathBuf::from(setting));
        } else if greenbelay_guard::civil::day_of(&format!("{setting}T00:00:00Z")).is_some() {
            since = setting;
        } else {
            return usage(&format!(
                "--since needs a day as YYYY-MM-DD, not `{setting}`"
            ));
        }
    }
    let Some(root) = root else {
        eprintln!("{BIN}: size-replay: no Claude config directory; pass --transcripts <dir>");
        return ExitCode::from(1);
    };
    if !root.is_dir() {
        eprintln!(
            "{BIN}: size-replay: no transcripts directory at {}; pass --transcripts <dir>",
            root.display()
        );
        return ExitCode::from(1);
    }
    print!(
        "{}",
        greenbelay_process::size_replay::replay(&root, &since).render()
    );
    ExitCode::SUCCESS
}

fn run_output_audit(args: &[OsString]) -> ExitCode {
    use greenbelay_guard::output_audit::{self, Instant, Window};
    use greenbelay_guard::output_fingerprint;
    let args: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        // A closed reader is not an error: SIGPIPE is ignored for this
        // command, so the write fails instead of killing the process.
        use std::io::Write as _;
        let mut stdout = std::io::stdout().lock();
        return match stdout
            .write_all(OUTPUT_AUDIT_USAGE.as_bytes())
            .and_then(|()| stdout.flush())
        {
            Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => {
                say_err!("{BIN}: output-audit: cannot write the help: {e}");
                ExitCode::from(1)
            }
            _ => ExitCode::SUCCESS,
        };
    }
    let usage = |why: &str| {
        say_err!("{BIN}: output-audit: {why}; try `{BIN} output-audit --help`");
        ExitCode::from(2)
    };
    let (mut since, mut until, mut roots, mut as_json) = (None, None, Vec::new(), false);
    let (mut fingerprint, mut rebaseline) = (None::<std::path::PathBuf>, false);
    let mut words = args.iter();
    while let Some(word) = words.next() {
        if word == "--" {
            // No operands: anything after `--` is a usage error.
            if let Some(operand) = words.next() {
                return usage(&format!("unexpected operand `{operand}`"));
            }
            break;
        }
        let (flag, attached) = match word.split_once('=') {
            Some((flag, value)) if flag.starts_with("--") => (flag, Some(value.to_string())),
            Some(_) | None => (word.as_str(), None),
        };
        if flag == "--json" {
            if attached.is_some() {
                return usage("--json takes no value");
            }
            as_json = true;
            continue;
        }
        if flag == "--rebaseline" {
            if attached.is_some() {
                return usage("--rebaseline takes no value");
            }
            rebaseline = true;
            continue;
        }
        if !matches!(
            flag,
            "--since" | "--until" | "--transcripts" | "--fingerprint"
        ) {
            return usage(&format!("unknown argument `{word}`"));
        }
        let Some(value) = attached.or_else(|| words.next().cloned()) else {
            return usage(&format!("{flag} needs a value"));
        };
        if flag == "--transcripts" {
            roots.push(std::path::PathBuf::from(value));
            continue;
        }
        if flag == "--fingerprint" {
            if fingerprint.is_some() {
                // A recorder that writes a file never picks one silently.
                return usage("--fingerprint is given once");
            }
            fingerprint = Some(std::path::PathBuf::from(value));
            continue;
        }
        let Some(at) = Instant::parse(&value) else {
            return usage(&format!(
                "{flag} takes a UTC instant like 2026-11-06T10:03:38Z, not `{value}`"
            ));
        };
        if flag == "--since" {
            since = Some(at);
        } else {
            until = Some(at);
        }
    }
    let (Some(since), Some(until)) = (since, until) else {
        return usage("--since and --until are both required");
    };
    if since >= until {
        return usage("--since must be before --until");
    }
    if rebaseline && fingerprint.is_none() {
        return usage("--rebaseline needs --fingerprint FILE");
    }
    let roots = match transcript::roots(&roots) {
        Ok(r) => r,
        Err(e) => {
            say_err!(concat!(greenbelay_guard::bin!(), ": {}"), e.explain());
            return ExitCode::from(1);
        }
    };
    let window = Window { since, until };
    // The recipe is judged before the audit runs: a refusal prints nothing
    // on stdout and writes nothing.
    let rerun = |extra: &str| {
        let mut words = vec![format!("{BIN} output-audit")];
        words.extend(
            args.iter()
                .filter(|a| a.as_str() != "--rebaseline")
                .map(|a| output_fingerprint::shell_quote(a)),
        );
        if !extra.is_empty() {
            words.push(extra.to_string());
        }
        words.join(" ")
    };
    let on_change = if rebaseline {
        output_fingerprint::OnChange::Rebaseline
    } else {
        output_fingerprint::OnChange::Refuse
    };
    let planned = match &fingerprint {
        None => None,
        Some(path) => {
            match output_fingerprint::plan(path, output_fingerprint::recipe(), on_change) {
                Ok(plan) => Some(plan),
                Err(output_fingerprint::Error::Refused { changes, old, new }) => {
                    say_err_raw!(
                        "{BIN}: output-audit: {}",
                        output_fingerprint::refusal_text(
                            path,
                            &changes,
                            &old,
                            &new,
                            &rerun("--rebaseline")
                        )
                    );
                    return ExitCode::from(3);
                }
                Err(output_fingerprint::Error::Damaged(why)) => {
                    say_err!(
                        "{BIN}: output-audit: fingerprint {}: {why}; to start a new baseline \
                         (this discards the recorded runs): rm {} && {}",
                        path.display(),
                        output_fingerprint::shell_quote(&path.to_string_lossy()),
                        rerun("")
                    );
                    return ExitCode::from(1);
                }
                Err(output_fingerprint::Error::Unreadable(why)) => {
                    say_err!("{BIN}: output-audit: fingerprint {}: {why}", path.display());
                    return ExitCode::from(1);
                }
            }
        }
    };
    let audit = output_audit::audit(&roots, &window);
    // Recorded before printing, so the JSON can say what happened; the audit
    // itself is printed whatever the write did.
    let mut recorded = None;
    let mut notice: Option<String> = None;
    let mut failed = false;
    if let Some(plan) = planned {
        let path = plan.path().to_path_buf();
        let fp = plan.fingerprint().to_string();
        let coverage = serde_json::json!({
            "since": window.since.as_str(), "until": window.until.as_str(),
            "complete": audit.coverage.complete(),
            "files_scanned": audit.coverage.files_scanned,
            "sessions": audit.sessions,
        });
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let (status, note) = match plan.write(coverage, &output_fingerprint::iso(now)) {
            Ok(output_fingerprint::Outcome::Baseline) => {
                ("baseline", "baseline written".to_string())
            }
            Ok(output_fingerprint::Outcome::Recorded(n)) => {
                ("recorded", format!("recorded run {n}"))
            }
            Ok(output_fingerprint::Outcome::Rebaselined(n, keys)) => (
                "rebaselined",
                format!(
                    "rebaselined (run {n}; changed: {}); both recipes kept",
                    keys.join(", ")
                ),
            ),
            Err(why) => {
                failed = true;
                (
                    "write-failed",
                    format!("not recorded ({why}); the audit above is complete"),
                )
            }
        };
        // Said after the audit is written, so on a terminal the notice
        // reads below the audit it describes.
        notice = Some(format!(
            "{BIN}: output-audit: fingerprint {}: {note}",
            path.display()
        ));
        recorded = Some(serde_json::json!({
            "path": path.to_string_lossy(), "status": status, "fingerprint": fp,
        }));
    }
    let text = if as_json {
        let mut json = audit.to_json(&window);
        if let (Some(extra), Some(map)) = (recorded, json.as_object_mut()) {
            map.insert("fingerprint".to_string(), extra);
        }
        format!("{json}\n")
    } else {
        output_audit_text(&audit, &window)
    };
    use std::io::Write as _;
    let mut stdout = std::io::stdout().lock();
    // A closed reader (`| head`) is not an error; any other failure is.
    if let Err(e) = stdout
        .write_all(text.as_bytes())
        .and_then(|()| stdout.flush())
    {
        if e.kind() != std::io::ErrorKind::BrokenPipe {
            // The sidecar outcome was already decided: say it before failing.
            // The audit did not reach stdout, so "the audit above is
            // complete" would be false here.
            if let Some(line) = notice {
                say_err!("{}", line.trim_end_matches("; the audit above is complete"));
            }
            say_err!("{BIN}: output-audit: cannot write the audit: {e}");
            return ExitCode::from(1);
        }
    }
    drop(stdout);
    if let Some(line) = notice {
        say_err!("{line}");
    }
    if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

/// A count a person reads at a glance: 812, 4.5K, 27.4M, 12.3G.
fn scaled(count: u64) -> String {
    let units = [(1e9, "G"), (1e6, "M"), (1e3, "K")];
    let amount = count as f64;
    // The largest unit whose value rounds to 1.0 or more: 999,950 is 1.0M,
    // never 1000.0K.
    units
        .iter()
        .find(|(size, _)| (amount / size * 10.0).round() >= 10.0)
        .map_or_else(
            || count.to_string(),
            |(size, unit)| format!("{:.1}{unit}", amount / size),
        )
}

/// One context's Bash dumps by class: how many results passed 8 KiB, how
/// many of those had long lines, and how many Read would have cut.
fn dumps_text(
    title: &str,
    map: &std::collections::BTreeMap<
        greenbelay_guard::output_audit::DumpClass,
        greenbelay_guard::output_audit::DumpBucket,
    >,
) -> String {
    let mut out = format!("\n{title}, Bash file dumps by class\n");
    if map.is_empty() {
        out.push_str("  none\n");
        return out;
    }
    out.push_str(&format!(
        "  {:<26} {:>5} {:>6} {:>9} {:>9} {:>9} {:>5}\n",
        "class", "calls", "bytes", ">8KiB", "long", "cuts", "refus"
    ));
    let pair = |calls: u64, bytes: u64| format!("{calls}/{}", scaled(bytes));
    for (class, bucket) in map {
        out.push_str(&format!(
            "  {:<26} {:>5} {:>6} {:>9} {:>9} {:>9} {:>5}\n",
            class.to_string(),
            bucket.calls,
            scaled(bucket.result_bytes),
            pair(bucket.large, bucket.large_bytes),
            pair(bucket.long_lines, bucket.long_lines_bytes),
            pair(bucket.cut_by_read, bucket.cut_by_read_bytes),
            bucket.refused
        ));
    }
    out
}

/// The top families of one context by result bytes, then the rest summed.
fn families_text(
    title: &str,
    map: &std::collections::BTreeMap<String, greenbelay_guard::output_audit::Bucket>,
) -> String {
    const SHOWN: usize = 15;
    let total: u64 = map.values().map(|b| b.result_bytes).sum();
    let mut out = format!("\n{title}, Bash by command family\n");
    if map.is_empty() {
        out.push_str("  none\n");
        return out;
    }
    let share = |bytes: u64| {
        if total == 0 {
            0.0
        } else {
            100.0 * bytes as f64 / total as f64
        }
    };
    out.push_str(&format!(
        "  {:<26} {:>7} {:>8} {:>6}\n",
        "family", "calls", "bytes", "share"
    ));
    let mut rows: Vec<_> = map.iter().collect();
    rows.sort_by(|a, b| b.1.result_bytes.cmp(&a.1.result_bytes).then(a.0.cmp(b.0)));
    for (family, b) in rows.iter().take(SHOWN) {
        out.push_str(&format!(
            "  {:<26} {:>7} {:>8} {:>5.1}%\n",
            family,
            b.calls,
            scaled(b.result_bytes),
            share(b.result_bytes)
        ));
    }
    if rows.len() > SHOWN {
        let (calls, bytes) = rows[SHOWN..]
            .iter()
            .fold((0, 0), |(c, y), (_, b)| (c + b.calls, y + b.result_bytes));
        out.push_str(&format!(
            "  {:<26} {:>7} {:>8} {:>5.1}%\n",
            "other families",
            calls,
            scaled(bytes),
            share(bytes)
        ));
    }
    out
}

/// The aggregate as tables under 80 columns, largest result bytes first;
/// exact integers are in `--json`.
fn output_audit_text(
    audit: &greenbelay_guard::output_audit::Audit,
    window: &greenbelay_guard::output_audit::Window,
) -> String {
    let mut out = format!(
        "window {} .. {} (until excluded)\n{} sessions, {} agent launches\n",
        window.since.as_str(),
        window.until.as_str(),
        audit.sessions,
        audit.agent_launches
    );
    for (title, map) in [
        ("main conversation", &audit.main),
        ("subagents", &audit.sidechain),
    ] {
        let total: u64 = map.values().map(|b| b.result_bytes).sum();
        out.push_str(&format!("\n{title}: {}B of tool output\n", scaled(total)));
        if map.is_empty() {
            out.push_str("  none\n");
            continue;
        }
        out.push_str(&format!(
            "  {:<15} {:>7} {:>7} {:>8} {:>6} {:>10}\n",
            "kind", "calls", "failed", "bytes", "share", "over 200 B"
        ));
        let mut rows: Vec<_> = map.iter().collect();
        rows.sort_by(|a, b| b.1.result_bytes.cmp(&a.1.result_bytes));
        for (kind, b) in rows {
            let share = if total == 0 {
                0.0
            } else {
                100.0 * b.result_bytes as f64 / total as f64
            };
            out.push_str(&format!(
                "  {:<15} {:>7} {:>7} {:>8} {:>5.1}% {:>10}\n",
                kind.as_str(),
                b.calls,
                b.failed,
                scaled(b.result_bytes),
                share,
                scaled(b.over_summary)
            ));
        }
    }
    for (title, map) in [
        ("main conversation", &audit.main_families),
        ("subagents", &audit.sidechain_families),
    ] {
        out.push_str(&families_text(title, map));
    }
    for (title, map) in [
        ("main conversation", &audit.main_dumps),
        ("subagents", &audit.sidechain_dumps),
    ] {
        out.push_str(&dumps_text(title, map));
    }
    out.push_str("\nreported usage by model, tokens (not billing, not quota)\n");
    if audit.usage.is_empty() {
        out.push_str("  none\n");
    } else {
        out.push_str(&format!(
            "  {:<22} {:>8} {:>8} {:>9} {:>9} {:>8}\n",
            "model", "messages", "input", "cache wr", "cache rd", "output"
        ));
        for (model, u) in &audit.usage {
            out.push_str(&format!(
                "  {:<22} {:>8} {:>8} {:>9} {:>9} {:>8}\n",
                model.chars().take(22).collect::<String>(),
                u.messages,
                scaled(u.input),
                scaled(u.cache_creation),
                scaled(u.cache_read),
                scaled(u.output)
            ));
        }
    }
    let coverage = &audit.coverage;
    let mut lost = Vec::new();
    for (count, one, many) in [
        (
            coverage.files_unreadable,
            "unreadable file",
            "unreadable files",
        ),
        (
            coverage.files_truncated,
            "file cut short by a read error",
            "files cut short by a read error",
        ),
        (coverage.bad_lines, "unparsable line", "unparsable lines"),
        (
            coverage.oversized_lines,
            "oversized line",
            "oversized lines",
        ),
    ] {
        if count > 0 {
            lost.push(format!("{count} {}", if count == 1 { one } else { many }));
        }
    }
    out.push_str(&format!(
        "\ncoverage: {} {} read ({} older skipped)",
        coverage.files_scanned,
        if coverage.files_scanned == 1 {
            "file"
        } else {
            "files"
        },
        coverage.files_skipped
    ));
    if lost.is_empty() {
        out.push_str(", every line read\n");
    } else {
        out.push_str("; not counted:\n");
        for problem in lost {
            out.push_str(&format!("  {problem}\n"));
        }
    }
    out
}

fn run_mine(args: &[OsString]) -> ExitCode {
    let f = match flags(args) {
        Ok(f) => f,
        Err(why) => {
            eprintln!("{BIN}: {why}");
            return ExitCode::from(2);
        }
    };
    if !f.only.is_empty() {
        eprintln!(concat!(
            greenbelay_guard::bin!(),
            ": mine looks for what no rule names yet, so --rule means nothing"
        ));
        return ExitCode::from(2);
    }
    let as_cases = f.format.as_deref() == Some("cases");
    if let Some(other) = f.format.as_deref() {
        if other != "cases" {
            eprintln!("{BIN}: --format takes `cases`, not `{other}`");
            return ExitCode::from(2);
        }
    }
    let roots = match transcript::roots(&f.transcripts) {
        Ok(r) => r,
        Err(e) => {
            eprintln!(concat!(greenbelay_guard::bin!(), ": {}"), e.explain());
            return ExitCode::from(2);
        }
    };
    let scan = transcript::Scan {
        roots: &roots,
        tool: "Bash",
        since: f.since,
    };
    let default = mine::Options::default();
    let options = mine::Options {
        window: f.window.unwrap_or(default.window),
        min_support: f.min_support.unwrap_or(default.min_support),
        min_rate: f.min_rate.unwrap_or(default.min_rate),
        samples: f.sample.unwrap_or(default.samples),
    };
    match mine::run(&scan, options, rule_table::RULES) {
        Ok(report) => {
            if as_cases {
                // The same file `explain --format cases` writes, and the same
                // one `corpus check` reads — so a shape mined today is a
                // reviewable case today, before anybody has written the rule
                // it might become.
                println!("{}", corpus::HEADER);
                let mut seen = std::collections::BTreeSet::new();
                for command in report.sample_commands() {
                    if seen.insert(command.to_string()) {
                        print!("{}", corpus::line_for(corpus::Verdict::Unreviewed, command));
                    }
                }
            } else if f.json {
                println!("{}", report.to_json(&roots));
            } else {
                print!("{}", report.render(&roots));
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!(concat!(greenbelay_guard::bin!(), ": {}"), e.explain());
            ExitCode::from(2)
        }
    }
}

/// The analysis of one command as JSON: what `tools/shell-oracle` checks
/// against bash and zsh actually running it. Counts are per contribution,
/// never aggregated — aggregation is policy.
fn run_analyze(args: &[OsString]) -> ExitCode {
    let f = match flags(args) {
        Ok(f) => f,
        Err(why) => {
            eprintln!("{BIN}: {why}");
            return ExitCode::from(2);
        }
    };
    if f.rest.len() != 1 {
        eprintln!(concat!(
            greenbelay_guard::bin!(),
            ": analyze needs exactly one command, quoted"
        ));
        return ExitCode::from(2);
    }
    let src = &f.rest[0];
    let dialect = f.dialect.unwrap_or(rules::Dialect::Unknown);
    let a = analysis::analyze(src, dialect);
    let upper = |u: analysis::domain::Upper| match u {
        analysis::domain::Upper::Finite(n) => serde_json::json!(n),
        analysis::domain::Upper::Saturated => serde_json::json!("saturated"),
        analysis::domain::Upper::Uncapped(_) => serde_json::json!("uncapped"),
        analysis::domain::Upper::Unknown => serde_json::json!("unknown"),
    };
    let contributions: Vec<serde_json::Value> = a
        .effects
        .contributions
        .iter()
        .map(|c| {
            serde_json::json!({
                "program": c.program,
                "span": [c.span.start, c.span.end],
                "hosts": c.targets.hosts,
                "unresolved": !c.targets.unresolved.is_empty(),
                "local": c.targets.local,
                "lower": c.transfers.lower,
                "upper": upper(c.transfers.upper),
                "paced": c.paced.map(|p| p.secs),
            })
        })
        .collect();
    let out = serde_json::json!({
        "dialect": dialect.as_str(),
        "parsed": analysis::frontend::parse(src).is_ok(),
        "incomplete": a.incomplete.as_ref().map(|i| i.why),
        "unknown": a.effects.unknown.len(),
        "contributions": contributions,
    });
    println!("{out}");
    ExitCode::SUCCESS
}

const PLAN_SHA_USAGE: &str = concat!(
    "\
usage: ",
    greenbelay_guard::bin!(),
    " plan-sha [--short] [--block [--lang <language>] [--slice <role>]] [--legacy] [--] <file|->

The sha256 of what a plan says, which its review binds to (ADR-0022,
work.plan-review-panel). The plan is read without its YAML front matter,
its `## Review panel` section, its `## Full reviews` section and its
machine comment (`<!-- panel: ... -->` on the last line), so writing review
results into it never changes the sha. The rest is read as CommonMark:

  counts         every word, number and operator; code blocks and code
                 spans exactly as written; link destinations; the kind of
                 each block (list item, quote, heading, table cell, an
                 ordered list's start)
  does not count blank lines, line wrapping, indentation outside code,
                 table padding, list-marker style (`*`/`-`), emphasis
                 style (`*x*`/`_x_`), escapes (`\\_`), CRLF

So a formatter such as prettier keeps the sha, unless it rewrites code.

  --short            the first 12 hex characters, for the machine comment
  --block            the review block a plan-review-* agent's prompt carries:
                     <<<PLAN path=<realpath> sha=<64 hex>>>>
  --lang <language>  with --block, for plan-review-language: adds lang=<l>
  --slice <role>     with --block, for a seat bound to its slice of the plan
                     (ADR-0061 work.review-slices): adds slice=<64 hex> and
                     prints a second line naming the phases of the slice.
                     A seat of a file type (lang:<x>, react, ui-design,
                     platform) on a plan whose every phase names a file has
                     a slice; on any other plan it gets the plain block, and
                     stderr says it binds the whole body. --slice lang:<x>
                     implies --lang <x>
                     (--lang=<l> and --slice=<role> work too)
  --legacy           the byte sha from before 2.25, to check a plan whose
                     machine comment was written then; temporary, removed
                     after the transition (not with --block)
  -                  read the plan from stdin (not with --block, which
                     needs the file's path)

Prints one line on stdout, or two with --slice. Exit 0, 1 when the file
cannot be read or its sha cannot be computed (the reason on stderr), 2 on a
usage error.
"
);

/// The `--slice <role>` checks that need no plan: a known role whose file
/// types the table knows, agreeing with `--lang`. Returns the `--lang` the
/// block carries: `--slice lang:<x>` implies `--lang <x>`.
fn slice_lang(role: &str, lang: Option<&str>) -> Result<Option<String>, String> {
    if plan_review::remit(role).is_empty() {
        return Err(format!(
            "unknown role {role}; roles: {}, lang:<language>",
            plan_review::NAMED_ROLES.join(", ")
        ));
    }
    if greenbelay_process::file_types::profile_reads(role).is_none() {
        return Err(format!("{role} binds the whole body; drop --slice"));
    }
    match (role.strip_prefix("lang:"), lang) {
        (Some(want), Some(have)) if have != want => Err(format!(
            "--slice {role} conflicts with --lang {have}; pass --lang {want} or drop --lang"
        )),
        (Some(want), None) => Ok(Some(want.to_string())),
        (_, have) => Ok(have.map(str::to_string)),
    }
}

fn run_plan_sha(args: &[OsString]) -> ExitCode {
    let args: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let (mut short, mut block, mut lang, mut file) = (false, false, None, None);
    let mut legacy = false;
    let mut slice: Option<String> = None;
    // Help wins over every other flag, as in plan-panel.
    if args
        .iter()
        .take_while(|a| a.as_str() != "--")
        .any(|a| a == "--help" || a == "-h")
    {
        print!("{PLAN_SHA_USAGE}");
        return ExitCode::SUCCESS;
    }
    let mut i = 0;
    let mut operands_only = false;
    while i < args.len() {
        let a = args[i].as_str();
        // `--lang=x` and `--slice=x` are the GNU spellings of the two-word ones.
        if let Some((flag, value)) = a
            .split_once('=')
            .filter(|(f, _)| !operands_only && (*f == "--lang" || *f == "--slice"))
        {
            if value.is_empty() {
                eprintln!("{BIN}: {flag} needs a value");
                return ExitCode::from(2);
            }
            if flag == "--lang" {
                lang = Some(value.to_string());
            } else {
                slice = Some(value.to_string());
            }
            i += 1;
            continue;
        }
        match a {
            _ if operands_only || a == "-" || !a.starts_with('-') => {
                if file.is_some() {
                    eprintln!(concat!(
                        greenbelay_guard::bin!(),
                        ": plan-sha takes one file; try `",
                        greenbelay_guard::bin!(),
                        " plan-sha --help`"
                    ));
                    return ExitCode::from(2);
                }
                file = Some(a.to_string());
            }
            "--" => operands_only = true,
            "--help" | "-h" => {
                print!("{PLAN_SHA_USAGE}");
                return ExitCode::SUCCESS;
            }
            "--short" => short = true,
            "--block" => block = true,
            "--legacy" => legacy = true,
            "--lang" => {
                i += 1;
                match args.get(i) {
                    Some(v) => lang = Some(v.clone()),
                    None => {
                        eprintln!(concat!(greenbelay_guard::bin!(), ": --lang needs a value"));
                        return ExitCode::from(2);
                    }
                }
            }
            "--slice" => {
                i += 1;
                match args.get(i) {
                    Some(v) if !v.starts_with('-') => slice = Some(v.clone()),
                    _ => {
                        eprintln!(concat!(greenbelay_guard::bin!(), ": --slice needs a value"));
                        return ExitCode::from(2);
                    }
                }
            }
            other => {
                eprintln!("{BIN}: unknown flag `{other}`; try `{BIN} plan-sha --help`");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }
    let Some(file) = file else {
        eprint!("{BIN}: plan-sha needs a file, or - for stdin\n\n{PLAN_SHA_USAGE}");
        return ExitCode::from(2);
    };
    let conflict = if short && block {
        Some("--short and --block exclude each other")
    } else if lang.is_some() && !block {
        Some("--lang only goes with --block")
    } else if block && file == "-" {
        Some("--block needs the plan's file, not stdin")
    } else if block && legacy {
        Some("--legacy only prints a sha; drop --block")
    } else if slice.is_some() && !block {
        Some(concat!(
            "--slice needs --block: ",
            greenbelay_guard::bin!(),
            " plan-sha --block --slice <role> <plan.md>"
        ))
    } else {
        None
    };
    if let Some(why) = conflict {
        eprintln!("{BIN}: {why}; try `{BIN} plan-sha --help`");
        return ExitCode::from(2);
    }
    if let Some(role) = slice.as_deref() {
        match slice_lang(role, lang.as_deref()) {
            Ok(l) => lang = l,
            Err(why) => {
                eprintln!("{BIN}: {why}; try `{BIN} plan-sha --help`");
                return ExitCode::from(2);
            }
        }
    }
    let text = if file == "-" {
        use std::io::Read;
        let mut t = String::new();
        if let Err(e) = std::io::stdin().read_to_string(&mut t) {
            eprintln!("{BIN}: cannot read stdin: {e}");
            return ExitCode::from(1);
        }
        t
    } else {
        match std::fs::read_to_string(&file) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("{BIN}: cannot read {file}: {e}");
                return ExitCode::from(1);
            }
        }
    };
    let sha = if legacy {
        eprintln!(concat!(
            greenbelay_guard::bin!(),
            ": --legacy is removed after the transition"
        ));
        plan_text::legacy_sha(&text)
    } else {
        match plan_text::shas(&text) {
            Ok(s) => s.sha,
            Err(why) => {
                eprintln!("{BIN}: {why}");
                return ExitCode::from(1);
            }
        }
    };
    greenbelay_process::plan_id::remember_live(&text);
    if block {
        let path = plan_review::real(std::path::Path::new(&file));
        let cut = match slice.as_deref() {
            None => None,
            Some(role) => match plan_review::slice_for(&text, role) {
                Ok(s) => Some((role, s)),
                Err(why) => {
                    eprintln!("{BIN}: {why}");
                    return ExitCode::from(1);
                }
            },
        };
        let slice_sha = match &cut {
            Some((_, plan_review::SliceFor::Slice(s))) => Some(s.sha.as_str()),
            _ => None,
        };
        println!(
            "{}",
            plan_review::block(&path, &sha, lang.as_deref(), slice_sha)
        );
        match &cut {
            Some((_, plan_review::SliceFor::Slice(s))) => {
                println!("{}", plan_review::slice_note(&s.kept))
            }
            Some((role, plan_review::SliceFor::WholeBody(why))) => {
                eprintln!("{BIN}: {role} binds the whole body ({})", why.as_str());
            }
            None => {}
        }
    } else if short {
        println!("{}", &sha[..12]);
    } else {
        println!("{sha}");
    }
    ExitCode::SUCCESS
}

const BLOCK_USAGE: &str = concat!(
    "\
usage: ",
    greenbelay_guard::bin!(),
    " block sha [-C <dir>] [--base <ref>]
       ",
    greenbelay_guard::bin!(),
    " block list [--json]
       ",
    greenbelay_guard::bin!(),
    " block revoke <fp> --because <text>
       ",
    greenbelay_guard::bin!(),
    " block reinstate <fp>

The fingerprint of a branch's change, which a copy of a reviewed block
shares with its source: the sha256 of the `+` and `-` lines of `git diff`
from the merge base to HEAD (docs/plans/ left out), without paths, line
numbers or context, the common indentation removed, and CR and trailing
blanks stripped. git runs with its own settings, not the person's.

  sha          print `<64 hex>` TAB `fp:<12 hex>` on stdout
  -C <dir>     the repository at <dir> (default: the current one)
  --base <ref> the ref to take the merge base with (default: the default
               branch of origin)

Exit codes of `sha`: 0; 1 when there is no fingerprint (a binary file in
the diff, which is never a copy, or git failing; the reason on stderr); 2 on
a usage error.

  list         one row per registered block, no header, on stdout:
               fp:<12 hex> TAB active|revoked TAB <roles, comma-separated>
               TAB <copy count> TAB <source repo, - when unknown>; --json
               adds the copies and `source_repo` (null when unknown)
  revoke       revoke a block until the person reinstates it: the pilot is
               printed as <source repo> TAB <branch> TAB - and every
               recorded copy as <repo> TAB <branch> TAB <commit> for a
               re-check; revoking again prints them again
  reinstate    lift a revocation, on stderr; the person runs it, not an agent
  <fp>         fp:<12 hex>, a unique prefix of it, or the 64 hex

Exit codes of `list`, `revoke` and `reinstate`: 0; 1 when the fingerprint
names no block or several (`give more hex`), the registry cannot be found or
written; 2 on a usage error.
"
);

/// How long finding the default branch, and then the diff, may each take.
const BLOCK_GIT_BUDGET: std::time::Duration = std::time::Duration::from_secs(20);

fn run_block(args: &[OsString]) -> ExitCode {
    let args: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    match args.first().map(String::as_str) {
        Some("--help" | "-h") => block_help(),
        Some("sha") => run_block_sha(&args[1..]),
        Some("list") => run_block_list(&args[1..]),
        Some("revoke") => run_block_revoke(&args[1..]),
        Some("reinstate") => run_block_reinstate(&args[1..]),
        Some(_) if args.iter().any(|word| is_help(word)) => block_help(),
        Some(other) => {
            eprintln!("{BIN}: block: unknown verb `{other}`; try `{BIN} block --help`");
            eprint!("{BLOCK_USAGE}");
            ExitCode::from(2)
        }
        None => {
            eprintln!(concat!(
                greenbelay_guard::bin!(),
                ": block: needs a verb; try `",
                greenbelay_guard::bin!(),
                " block --help`"
            ));
            eprint!("{BLOCK_USAGE}");
            ExitCode::from(2)
        }
    }
}

fn is_help(word: &str) -> bool {
    word == "--help" || word == "-h"
}

fn block_help() -> ExitCode {
    print!("{BLOCK_USAGE}");
    ExitCode::SUCCESS
}

/// The registry's base directory: the journal directory.
fn block_base() -> Option<std::path::PathBuf> {
    let base = journal::dir();
    if base.is_none() {
        eprintln!(concat!(
            greenbelay_guard::bin!(),
            ": block: no home or CLAUDE_CONFIG_DIR to find the registry in"
        ));
    }
    base
}

/// The one registered fingerprint `given` names (`fp:<hex>`, a hex prefix or
/// all 64 hex). Anything else is matched against the registry's own listing
/// and never joins a path.
fn resolve_block_fp(base: &std::path::Path, given: &str) -> Result<String, ExitCode> {
    let id = given.strip_prefix("fp:").unwrap_or(given);
    let mut hits: Vec<String> = Vec::new();
    if !id.is_empty() {
        hits = block_registry::fingerprints(base)
            .into_iter()
            .filter(|fingerprint| fingerprint.starts_with(id))
            .collect();
    }
    match hits.pop() {
        Some(only) if hits.is_empty() => Ok(only),
        Some(_) => {
            eprintln!(
                "{BIN}: block: fp:{id} matches {} blocks; give more hex",
                hits.len() + 1
            );
            Err(ExitCode::from(1))
        }
        None => {
            eprintln!("{BIN}: block: no entry fp:{id}; see {BIN} block list");
            Err(ExitCode::from(1))
        }
    }
}

fn block_usage_error(why: &str) -> ExitCode {
    eprintln!("{BIN}: block: {why}; try `{BIN} block --help`");
    ExitCode::from(2)
}

fn run_block_list(args: &[String]) -> ExitCode {
    let mut json = false;
    for word in args {
        match word.as_str() {
            help if is_help(help) => return block_help(),
            "--json" => json = true,
            other => return block_usage_error(&format!("unknown argument `{other}`")),
        }
    }
    let Some(base) = block_base() else {
        return ExitCode::from(1);
    };
    let mut rows = Vec::new();
    for fingerprint in block_registry::fingerprints(&base) {
        let mut roles: Vec<String> = block_registry::entries(&base, &fingerprint)
            .into_iter()
            .flat_map(|entry| entry.registered.roles)
            .collect();
        roles.sort();
        roles.dedup();
        let copies = block_registry::copies(&base, &fingerprint);
        let revoked = block_registry::revoked(&base, &fingerprint);
        let source = block_registry::source_entry(&base, &fingerprint)
            .and_then(|entry| entry.registered.source_repo);
        let short = format!("fp:{}", &fingerprint[..12]);
        if json {
            let listed: Vec<serde_json::Value> = copies
                .iter()
                .map(|copy| {
                    serde_json::json!({
                        "repo": copy.repo,
                        "branch": copy.branch,
                        "commit": copy.commit,
                    })
                })
                .collect();
            rows.push(serde_json::json!({
                "fingerprint": fingerprint,
                "short": short,
                "state": if revoked.is_some() { "revoked" } else { "active" },
                "because": revoked,
                "roles": roles,
                "copies": listed,
                "source_repo": source,
            }));
        } else {
            let state = if revoked.is_some() {
                "revoked"
            } else {
                "active"
            };
            println!(
                "{short}\t{state}\t{}\t{}\t{}",
                roles.join(","),
                copies.len(),
                source.as_deref().unwrap_or("-")
            );
        }
    }
    if json {
        println!("{}", serde_json::Value::Array(rows));
    }
    ExitCode::SUCCESS
}

fn run_block_revoke(args: &[String]) -> ExitCode {
    let (mut fingerprint, mut because) = (None, None);
    let mut i = 0;
    while i < args.len() {
        let word = args[i].as_str();
        i += 1;
        if is_help(word) {
            return block_help();
        } else if let Some(value) = word.strip_prefix("--because=") {
            because = Some(value.to_string());
        } else if word == "--because" {
            let Some(value) = args.get(i) else {
                return block_usage_error("--because needs a value");
            };
            i += 1;
            because = Some(value.clone());
        } else if word.starts_with('-') {
            return block_usage_error(&format!("unknown argument `{word}`"));
        } else if fingerprint.replace(word).is_some() {
            return block_usage_error("revoke takes one fingerprint");
        }
    }
    let Some(fingerprint) = fingerprint else {
        return block_usage_error("revoke needs a fingerprint");
    };
    let because = because.unwrap_or_default();
    if because.trim().is_empty() {
        return block_usage_error("revoke needs --because <text>");
    }
    let Some(base) = block_base() else {
        return ExitCode::from(1);
    };
    let fingerprint = match resolve_block_fp(&base, fingerprint) {
        Ok(fingerprint) => fingerprint,
        Err(code) => return code,
    };
    if let Err(why) = block_registry::revoke(&base, &fingerprint, &because) {
        eprintln!(
            "{BIN}: block: could not revoke fp:{}: {why}",
            &fingerprint[..12]
        );
        return ExitCode::from(1);
    }
    eprintln!(
        concat!(greenbelay_guard::bin!(), ": block: fp:{} is revoked"),
        &fingerprint[..12]
    );
    if let Some(pilot) = block_registry::source_entry(&base, &fingerprint).or_else(|| {
        block_registry::entries(&base, &fingerprint)
            .into_iter()
            .next()
    }) {
        let source = pilot.registered.source_repo.as_deref().unwrap_or("-");
        println!("{source}\t{}\t-", pilot.registered.source_branch);
    }
    for copy in block_registry::copies(&base, &fingerprint) {
        println!("{}\t{}\t{}", copy.repo, copy.branch, copy.commit);
    }
    ExitCode::SUCCESS
}

fn run_block_reinstate(args: &[String]) -> ExitCode {
    if args.iter().any(|word| is_help(word)) {
        return block_help();
    }
    let [given] = args else {
        return block_usage_error("reinstate takes one fingerprint");
    };
    if given.starts_with('-') {
        return block_usage_error(&format!("unknown argument `{given}`"));
    }
    let Some(base) = block_base() else {
        return ExitCode::from(1);
    };
    let fingerprint = match resolve_block_fp(&base, given) {
        Ok(fingerprint) => fingerprint,
        Err(code) => return code,
    };
    let short = &fingerprint[..12];
    if block_registry::revoked(&base, &fingerprint).is_none() {
        eprintln!("{BIN}: block: fp:{short} was not revoked");
        return ExitCode::SUCCESS;
    }
    if let Err(why) = block_registry::reinstate(&base, &fingerprint) {
        eprintln!("{BIN}: block: could not reinstate fp:{short}: {why}");
        return ExitCode::from(1);
    }
    eprintln!("{BIN}: block: fp:{short} reinstated");
    ExitCode::SUCCESS
}

fn run_block_sha(args: &[String]) -> ExitCode {
    let (mut dir, mut base) = (std::path::PathBuf::from("."), None);
    let mut i = 0;
    while i < args.len() {
        let word = args[i].as_str();
        i += 1;
        if is_help(word) {
            return block_help();
        }
        if word == "--" {
            if let Some(extra) = args.get(i) {
                return block_usage_error(&format!("unknown argument `{extra}`"));
            }
            break;
        }
        let (flag, attached) = match word.split_once('=') {
            Some((long, value)) if long.starts_with("--") => (long, Some(value.to_string())),
            _ => match (word.get(..2), word.get(2..)) {
                (Some("-C"), Some(rest)) if !rest.is_empty() => ("-C", Some(rest.to_string())),
                _ => (word, None),
            },
        };
        if flag != "-C" && flag != "--base" {
            eprintln!("{BIN}: block: unknown argument `{word}`; try `{BIN} block --help`");
            return ExitCode::from(2);
        }
        let value = match attached {
            Some(value) => value,
            None => {
                let Some(value) = args.get(i) else {
                    eprintln!("{BIN}: block: {flag} needs a value");
                    return ExitCode::from(2);
                };
                i += 1;
                value.clone()
            }
        };
        if value.is_empty() {
            return block_usage_error(&format!("{flag} needs a non-empty value"));
        }
        if flag == "-C" {
            dir = std::path::PathBuf::from(value);
        } else {
            base = Some(value);
        }
    }
    let Some(repo) = push_target::toplevel(&dir) else {
        eprintln!(
            concat!(
                greenbelay_guard::bin!(),
                ": block: {} is not inside a git repository"
            ),
            dir.display()
        );
        return ExitCode::from(1);
    };
    let deadline = std::time::Instant::now() + BLOCK_GIT_BUDGET;
    let known = base.or_else(|| {
        git::default_ref(&repo, std::time::Instant::now() + BLOCK_GIT_BUDGET)
            .map(|(reference, _)| reference)
    });
    let merge_base = match known {
        Some(base) => {
            let Some(merge_base) =
                git::stdout_bounded(&repo, &["merge-base", base.as_str(), "HEAD"], deadline)
            else {
                eprintln!("{BIN}: block: `git merge-base {base} HEAD` failed");
                return ExitCode::from(1);
            };
            merge_base
        }
        // No default branch is known locally: an origin that itself answers
        // that it holds no ref is the first push, and the base is the empty
        // tree (the same rule as the implementation-review hook).
        None => match implementation_review::empty_remote_base(&repo, "origin") {
            Some(empty_tree) => empty_tree,
            None => {
                eprintln!(concat!(
                    greenbelay_guard::bin!(),
                    ": block: no default branch of `origin` is known; pass --base <ref>"
                ));
                return ExitCode::from(1);
            }
        },
    };
    let diff = match block_fingerprint::diff_of(&repo, &merge_base, "HEAD", deadline) {
        Ok(diff) => diff,
        Err(why) => {
            eprintln!("{BIN}: block: {why}");
            return ExitCode::from(1);
        }
    };
    match block_fingerprint::fingerprint_of_diff(&diff) {
        Some(fingerprint) => {
            println!("{}\t{}", fingerprint.full(), fingerprint.short());
            ExitCode::SUCCESS
        }
        None => {
            let path = block_fingerprint::binary_path(&diff).unwrap_or_default();
            eprintln!(
                "{BIN}: block: the diff has a binary file ({path}); a binary change is never a copy"
            );
            ExitCode::from(1)
        }
    }
}

const TREE_SHA_USAGE: &str = concat!(
    "\
usage: ",
    greenbelay_guard::bin!(),
    " tree-sha [--block] [-C <dir>] [--] [<rev>]

The content id an implementation review and a preview approval bind to
(not attest's canonical tree): the sha256 of `git ls-tree -r -z` of <rev>
(default HEAD) with every entry under docs/plans/ left out, 64 hex in any
object format (attest SPEC, \"Content id\"). Recording the review in the
plan, or adding a plan, therefore never changes it; a code change does
(ADR-0022, ADR-0034, work.implementation-review).

  --block    the review block the implementation-review agent's prompt
             carries: <<<TREE repo=<name> sha=<64 hex>>>>, where <name>
             is the basename of the directory holding the common .git
  -C <dir>   answer for the repository at <dir> (default: the current one)

Prints one line on stdout. Exit 0; 1 outside a repository or for a rev
that names no tree (the reason on stderr); 2 on a usage error.
"
);

fn run_tree_sha(args: &[OsString]) -> ExitCode {
    let args: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let (mut block, mut dir, mut rev) = (false, None, None);
    let mut i = 0;
    let mut operands_only = false;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            _ if operands_only || !a.starts_with('-') => {
                if rev.is_some() {
                    eprintln!(concat!(
                        greenbelay_guard::bin!(),
                        ": tree-sha takes one rev; try `",
                        greenbelay_guard::bin!(),
                        " tree-sha --help`"
                    ));
                    return ExitCode::from(2);
                }
                rev = Some(a.to_string());
            }
            "--" => operands_only = true,
            "--help" | "-h" => {
                print!("{TREE_SHA_USAGE}");
                return ExitCode::SUCCESS;
            }
            "--block" => block = true,
            "-C" => {
                i += 1;
                match args.get(i) {
                    Some(v) => dir = Some(std::path::PathBuf::from(v)),
                    None => {
                        eprintln!(concat!(greenbelay_guard::bin!(), ": -C needs a directory"));
                        return ExitCode::from(2);
                    }
                }
            }
            other => {
                eprintln!("{BIN}: unknown flag `{other}`; try `{BIN} tree-sha --help`");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }
    let dir = dir.unwrap_or_else(|| {
        std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."))
    });
    let Some(repo) = push_target::toplevel(&dir) else {
        eprintln!(
            concat!(
                greenbelay_guard::bin!(),
                ": {} is not inside a git repository"
            ),
            dir.display()
        );
        return ExitCode::from(1);
    };
    let rev = rev.as_deref().unwrap_or("HEAD");
    let sha = match content_id::content_id(&repo, rev) {
        Ok(s) => s,
        Err(why) => {
            eprintln!("{BIN}: {why}");
            return ExitCode::from(1);
        }
    };
    if block {
        let Some(name) = implementation_review::repo_name(&repo) else {
            eprintln!(
                concat!(
                    greenbelay_guard::bin!(),
                    ": the repository at {} has no name (git rev-parse --git-common-dir failed)"
                ),
                repo.display()
            );
            return ExitCode::from(1);
        };
        println!("{}", implementation_review::block(&name, &sha));
    } else {
        println!("{sha}");
    }
    ExitCode::SUCCESS
}

const RULES_SHA_USAGE: &str = concat!(
    "\
usage: ",
    greenbelay_guard::bin!(),
    " rules-sha [-C <dir>]

The lowercase sha256 hex of the stdout of
`greentopo --json rules --level constraint --governs code --full`, run in <dir>
(default: the current directory). An implementation-review brief carries it
as <<<RULES sha=<64 hex>>>>; the push check compares it.

Prints one line on stdout. Exit 0; 3 when greentopo is missing or fails (the
command on stderr, nothing on stdout); 2 on a usage error.
"
);

const REVIEW_BRIEF_USAGE: &str = concat!("\
usage: ", greenbelay_guard::bin!(), " review-brief [-C <dir>] [--plan <path>] [--base <ref>] [--profile <role>]
                                [--interdiff <head>]

The markdown brief an implementation reviewer is launched with: the
<<<TREE ...>>> block, the <<<RULES sha=...>>> line and greenspotter's
<<<CANDIDATES ...>>> block (paste them verbatim into the reviewer prompt),
the plan's Verification section, the diff since the merge-base, the
candidates, the code rules in full (a --profile brief: its own judge rules
and an index of the rest, ADR-0065), the constraint rules, the decisions that
bear on the changed files, and the plan's Non-goals. A repository with no
.adr.yaml gets no rules line and a note that no decided code rules apply.
greenspotter is `greenspotter` from PATH, or $GREENBELAY_GREENSPOTTER; when it cannot
answer, the block is <<<CANDIDATES unavailable>>> and the brief goes on.

  -C <dir>        the repository (default: the current directory)
  --plan <path>   the plan (default: the one file under docs/plans/ changed
                  since the merge-base; the brief says when there is none
                  or several)
  --base <ref>    the base ref (default: the remote's default branch)
  --profile <role>
                  a code-review profile (backend, platform, unix, tui,
                  react, ui-design, architect or lang:<x>): adds a `Profile:
                  <role>` line, the judge rules
                  whose `Reviewed by:` names that role, and the plan's Goal
                  and Behaviour. lang:<x>, react, ui-design and platform get
                  only their file types' part of the diff (renames as a
                  deletion and an addition), the stat whole and the other
                  files under `## Not in this brief`; the count is on
                  stderr. Without it the plan section carries the plan's
                  declared code review.
  --interdiff <head>
                  a delta brief: the same headers, then only what changed
                  since <head> (7-64 hex digits: the head an earlier review
                  read, as the push check's stale line names it): the plain
                  diff when <head> is an ancestor of HEAD, else the diff
                  between the two branch patches. Refused (exit 1, naming
                  the brief to build) when <head> cannot be read, the rule
                  files changed since it, this role's last passed review of
                  the branch read another head, or what changed is 60 KB or more; it
                  is never cut.

Exit 0; 1 when the repository or its base cannot be read; 3 when greentopo is missing or fails (nothing on
stdout); 2 on a usage error. Interrupted by SIGINT, SIGTERM or SIGHUP, it
stops greencrag and dies by that signal.
");

/// The flags of `rules-sha` and `review-brief`.
struct BriefFlags {
    dir: std::path::PathBuf,
    plan: Option<std::path::PathBuf>,
    base: Option<String>,
    profile: Option<String>,
    interdiff: Option<String>,
}

/// One subcommand's name, usage and accepted flags, kept together.
struct BriefCommand {
    name: &'static str,
    usage: &'static str,
    flags: &'static [&'static str],
}

/// `rules-sha` takes `-C` alone.
const RULES_SHA_COMMAND: BriefCommand = BriefCommand {
    name: "rules-sha",
    usage: RULES_SHA_USAGE,
    flags: &["-C"],
};

const REVIEW_BRIEF_COMMAND: BriefCommand = BriefCommand {
    name: "review-brief",
    usage: REVIEW_BRIEF_USAGE,
    flags: &["-C", "--plan", "--base", "--profile", "--interdiff"],
};

fn brief_flags(command: &BriefCommand, args: &[OsString]) -> Result<BriefFlags, ExitCode> {
    let BriefCommand {
        name,
        usage,
        flags: accepted,
    } = command;
    let args: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{usage}");
        return Err(ExitCode::SUCCESS);
    }
    let mut flags = BriefFlags {
        dir: std::path::PathBuf::from("."),
        plan: None,
        base: None,
        profile: None,
        interdiff: None,
    };
    let mut i = 0;
    while i < args.len() {
        let word = args[i].as_str();
        i += 1;
        // Neither command takes an operand, so `--` only ends the flags.
        if word == "--" {
            if let Some(operand) = args.get(i) {
                eprintln!("{BIN}: {name}: unknown argument `{operand}`; try `{BIN} {name} --help`");
                return Err(ExitCode::from(2));
            }
            break;
        }
        // POSIX shapes: `--name=value`, and a short flag's value attached as `-C<dir>`.
        let (flag, attached) = match word.split_once('=') {
            Some((long, value)) if long.starts_with("--") => (long, Some(value.to_string())),
            // `get` keeps a word whose second byte is inside a character a usage error.
            _ => match (word.get(..2), word.get(2..)) {
                (Some(short), Some(rest))
                    if !rest.is_empty() && !word.starts_with("--") && accepted.contains(&short) =>
                {
                    (short, Some(rest.to_string()))
                }
                _ => (word, None),
            },
        };
        if !accepted.contains(&flag) {
            eprintln!("{BIN}: {name}: unknown argument `{word}`; try `{BIN} {name} --help`");
            return Err(ExitCode::from(2));
        }
        let value = match attached {
            Some(value) => value,
            None => {
                let Some(value) = args.get(i) else {
                    eprintln!("{BIN}: {name}: {flag} needs a value");
                    return Err(ExitCode::from(2));
                };
                i += 1;
                value.clone()
            }
        };
        match flag {
            "-C" => flags.dir = std::path::PathBuf::from(value),
            "--plan" => flags.plan = Some(std::path::PathBuf::from(value)),
            "--base" => flags.base = Some(value),
            "--interdiff" => {
                let hex = value.bytes().all(|b| b.is_ascii_hexdigit());
                if !hex || !(7..=64).contains(&value.len()) {
                    eprintln!(
                        "{BIN}: {name}: --interdiff takes a commit id (7 to 64 hex digits), not `{value}`"
                    );
                    return Err(ExitCode::from(2));
                }
                flags.interdiff = Some(value);
            }
            "--profile" => {
                if !code_review::valid_profile(&value) {
                    eprintln!(
                        "{BIN}: {name}: unknown profile `{value}`; try `{BIN} {name} --help`"
                    );
                    return Err(ExitCode::from(2));
                }
                flags.profile = Some(value);
            }
            _ => {
                unreachable!("`accepted` holds only -C, --plan, --base, --profile and --interdiff")
            }
        }
    }
    Ok(flags)
}

fn run_rules_sha(args: &[OsString]) -> ExitCode {
    let flags = match brief_flags(&RULES_SHA_COMMAND, args) {
        Ok(f) => f,
        Err(code) => return code,
    };
    match review_brief::rules_sha(&flags.dir) {
        Ok(sha) => {
            println!("{sha}");
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("{BIN}: {why}");
            ExitCode::from(3)
        }
    }
}

fn run_review_brief(args: &[OsString]) -> ExitCode {
    let flags = match brief_flags(&REVIEW_BRIEF_COMMAND, args) {
        Ok(f) => f,
        Err(code) => return code,
    };
    greenbelay_process::bounded_run::install_interrupt_handler(
        concat!(
            greenbelay_guard::bin!(),
            ": review-brief: interrupted; greencrag stopped\n"
        ),
        concat!(greenbelay_guard::bin!(), ": review-brief: interrupted\n"),
    );
    let request = review_brief::BriefRequest {
        dir: flags.dir,
        plan: flags.plan,
        base: flags.base,
        profile: flags.profile,
        interdiff: flags.interdiff,
    };
    match review_brief::build(&request) {
        Ok(brief) => {
            for notice in &brief.notices {
                eprintln!("{BIN}: review-brief: {notice}");
            }
            print!("{}", brief.text);
            ExitCode::SUCCESS
        }
        Err(review_brief::BriefError::Greentopo(why)) => {
            eprintln!("{BIN}: {why}");
            ExitCode::from(3)
        }
        Err(review_brief::BriefError::Repository(why)) => {
            eprintln!("{BIN}: {why}");
            ExitCode::from(1)
        }
        Err(review_brief::BriefError::DeltaRefused(why)) => {
            eprintln!("{BIN}: review-brief: {why}");
            ExitCode::from(1)
        }
    }
}

const PLAN_PANEL_USAGE: &str = concat!(
    "\
usage: ",
    greenbelay_guard::bin!(),
    " plan-panel [--code-review [--repos <a,b>] [-C <dir>]
                              [--base <ref>]] <plan.md>
       ",
    greenbelay_guard::bin!(),
    " plan-panel --seats --round <1|2> [--brief --terms <words>]
                         <plan.md>
       ",
    greenbelay_guard::bin!(),
    " plan-panel --write-comment [--repos <a,b>]
                              [--adds=<x,y>] <plan.md>

The review agents a plan still needs, computed as the plan-review-panel
hook will judge it at ExitPlanMode, and whether this is the whole panel or
a delta since the plan's last accepted body. The seats come from the file
types of the paths in backticks under the plan's `## Phases` (seats=paths),
each attributed to the repository of the machine comment
(`<!-- panel: repos=... adds=... -->`) that holds it; when the Phases name
no path, from every area of those repositories (seats=areas), with advice
on stderr to name the files. adds= declares what no path shows: cli, ui,
screen, ops, contract, lang:<language>.

First line: repos=<names> areas=<classes> body=<12 hex>
            panel=full|delta|current seats=paths|areas
(areas= lists the classes the seats came from, one line in the output).
Then one line per agent to launch: `plan-review-<role>`, and `--lang <l>`
for a language review (the flag its `plan-sha --block` call takes).

--code-review prints, instead, the code-review profiles proposed for each
repository of the machine comment, from the file types of the paths the
Phases name in it (from its areas when the seats come from areas): one
line `<repo>\t<profiles comma-separated>`, or `<repo>\tnone\t<reason>`
with the reason `markdown only`, `no reviewed file type`, `no file named`
or `no language area`; `cut -f2` reads `none`, and the line pastes as
`- <repo>: none — <reason>`. A plan's `## Code review` section
(`- <repo>: <profiles>` or `- <repo>: none — <reason>`, after Non-goals)
declares them; without the flag a plan with no such section is warned
about on stderr and the output above is unchanged.

  --repos <a,b> with --code-review: the plan's repositories, for a plan with no
                machine comment yet; a comment that differs wins (exit 2)
                (with --write-comment the flag wins instead, below)
  -C <dir>      with --code-review: also read the branch of the repository
                at <dir>; a registered, unrevoked, pin-checked copy of a
                reviewed block is proposed as `<repo>\tnone\tcopy of fp:<id>`
                while the implementation-review hook enforces; otherwise
                the profiles are proposed, with the cause on stderr
  --base <ref>  the branch starts at its merge base with <ref> (default:
                origin's default branch); needs --code-review, like -C
                (without it: exit 2)

--seats prints, per seat the panel needs, a section headed
`=== <agent> [--lang l] [--slice role] ===`: the review block as `plan-sha
--block` prints it for that seat, `Round N.`, and the fixed prompt tail
(round 2 adds the line naming the round-1 findings and the plan diff, which
stay yours). With --brief the shared brief is printed first, once, under
`=== shared brief ===` (the panel line, each repository's top level, the
decisions greentopo names for the plan title and --terms, the files the
Phases name with line counts), and each seat holds the literal line
`{shared brief}` where you paste it. A source that cannot be read is one
`unavailable: <source>: <why>` line, also on stderr. The round and the
terms are yours: without them one JSON line (`{\"open\":\"round\",
\"suggest\":1}` or `{\"open\":\"terms\"}`) is printed and the exit is 3.
A panel that needs no seat prints nothing on stdout and exits 0.

  --round <1|2>   the round the prompts are for (no round 3)
  --brief         print the shared brief too; needs --terms
  --terms <words> the plan's key terms, for the decisions lookup

--write-comment writes the machine comment as the plan's last line: the
existing one replaced in place, else appended after a blank line. You give
repos= and adds= (the plan's repositories, and what no path shows); it
computes reviewers= (every role of the full panel) and body-sha=. Run it
again after the body changes to refresh both. The plan's plan-id: and the
comment land in one atomic write; on any failure nothing is written.

  --repos <a,b> the repositories (default: the comment's own)
  --adds=<x,y>  cli, ui, screen, ops, contract, lang:<language>
                (default: the comment's own; `--adds=` clears them)

Stdout is the comment line alone, on every success; stderr says `wrote` or
`already current`. Exit 0, 1 when the plan cannot be read, its comment is wrong
or its Code review section does not parse, or --write-comment cannot compute
the panel or finds the plan changed (the reason on stderr; rerun the same
command), 2 on a usage error, 3 when --seats waits on a choice only you
can make.

`--` ends the options: what follows is a plan file, whatever it starts
with. `-` is a file name, never standard input. An unknown option is exit 2.
"
);

/// The proposal `lines`, with the branch's own repository proposed as a copy
/// when `-C` or `--base` named a branch that is a verified registered block.
/// Without either flag the lines are unchanged.
fn plan_panel_branch(lines: &str, dir: Option<&str>, base: Option<&str>) -> Result<String, String> {
    if dir.is_none() && base.is_none() {
        return Ok(lines.to_string());
    }
    let hook = greenbelay_guard::stance::resolve(&implementation_review_rule::RULE);
    let branch =
        code_review::branch_proposal(std::path::Path::new(dir.unwrap_or(".")), base, hook)?;
    for notice in &branch.notices {
        eprintln!("{notice}");
    }
    let Some(id) = branch.copy_of else {
        return Ok(lines.to_string());
    };
    let reason = code_review::NoReviewReason::CopyOf(id);
    let mut out = String::new();
    for line in lines.lines() {
        if line.split('\t').next() == Some(branch.repo.as_str()) {
            out.push_str(&format!("{}\tnone\t{reason}\n", branch.repo));
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    Ok(out)
}

/// Whether the plan's last non-blank line starts a machine comment.
fn has_panel_comment(text: &str) -> bool {
    text.lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .is_some_and(|l| l.trim_start().starts_with("<!-- panel:"))
}

/// The first line `plan-panel` prints for a panel.
fn panel_header(p: &plan_review::Panel) -> String {
    let areas = p.classes.iter().cloned().collect::<Vec<_>>().join(",");
    format!(
        "repos={} areas={} body={} panel={} seats={} {}",
        p.repos,
        if areas.is_empty() { "-" } else { &areas },
        &p.sha[..12],
        p.mode,
        p.source.as_str(),
        p.counts
    )
}

/// Writes `text` to stdout. A closed pipe ends the verb quietly
/// (`plan-panel --seats | head -1`); any other write error is exit 1.
fn write_stdout(text: &str) -> ExitCode {
    use std::io::Write;
    let mut stdout = std::io::stdout();
    match stdout
        .write_all(text.as_bytes())
        .and_then(|()| stdout.flush())
    {
        Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => write_failed(&e),
        _ => ExitCode::SUCCESS,
    }
}

/// The one message and exit status of a stdout write that failed.
fn write_failed(e: &std::io::Error) -> ExitCode {
    eprintln!("{BIN}: plan-panel: write: {e}");
    ExitCode::from(1)
}

/// The exit status of an open choice `--seats` printed.
const OPEN_CHOICE: u8 = 3;

/// Prints an open-choice JSON line for `--seats`. A closed pipe is not an
/// error: the choice stands and the exit is still [`OPEN_CHOICE`].
fn open_choice(out: &mut impl std::io::Write, json: &str) -> std::io::Result<()> {
    match writeln!(out, "{json}").and_then(|()| out.flush()) {
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => Ok(()),
        written => written,
    }
}

/// The round a `plan-panel --seats` run is for: the first is the whole panel,
/// the second a delta; there is no third.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Round {
    One,
    Two,
}

impl Round {
    fn parse(word: &str) -> Result<Round, String> {
        match word {
            "1" => Ok(Round::One),
            "2" => Ok(Round::Two),
            other => Err(format!(
                "--round {other}: only 1 or 2 (there is no round 3)"
            )),
        }
    }

    fn number(self) -> u8 {
        match self {
            Round::One => 1,
            Round::Two => 2,
        }
    }
}

/// What `plan-panel --seats` was given, read by [`run_plan_panel_seats`].
struct SeatsArgs {
    operands: Vec<String>,
    /// A bad `--round` value is kept as its message, so the mode checks that
    /// come before it in the run still speak first.
    round: Option<Result<Round, String>>,
    brief: bool,
    terms: Option<String>,
    /// A flag of another mode was given: `--seats` excludes it.
    other_mode: bool,
}

fn run_plan_panel_seats(args: SeatsArgs) -> ExitCode {
    let SeatsArgs {
        operands,
        round,
        brief,
        terms,
        other_mode,
    } = args;
    let usage = |why: &str| {
        eprint!("{BIN}: plan-panel: {why}\n\n{PLAN_PANEL_USAGE}");
        ExitCode::from(2)
    };
    if other_mode {
        return usage(
            "--seats excludes --code-review, --write-comment, --adds, --repos, -C and --base",
        );
    }
    if terms.is_some() && !brief {
        return usage("--terms needs --brief");
    }
    let round = match round {
        None => None,
        Some(Ok(round)) => Some(round),
        Some(Err(why)) => return usage(&why),
    };
    let [file] = operands.as_slice() else {
        return usage("plan-panel takes one plan file");
    };
    let path = std::path::Path::new(file.as_str());
    let text = match code_review::read_plan(path) {
        Ok(text) => text,
        Err(why) => {
            eprintln!("{BIN}: {why}");
            return ExitCode::from(1);
        }
    };
    let panel = match plan_review::panel(path) {
        Ok(p) => p,
        Err(why) => {
            eprintln!("{BIN}: {why}");
            return ExitCode::from(1);
        }
    };
    if let Some(note) = &panel.id_note {
        eprintln!("{BIN}: plan-panel: {note}");
    }
    if panel.needed.is_empty() {
        eprintln!(
            "{BIN}: plan-panel: panel={}: no seat needs a review",
            panel.mode
        );
        return ExitCode::SUCCESS;
    }
    let Some(round) = round else {
        let suggest = if panel.mode == "full" { 1 } else { 2 };
        return match open_choice(
            &mut std::io::stdout(),
            &format!("{{\"open\":\"round\",\"suggest\":{suggest}}}"),
        ) {
            Ok(()) => {
                eprintln!("{BIN}: plan-panel: the round is yours: rerun with `{BIN} plan-panel --seats --round {suggest} {file}`");
                ExitCode::from(OPEN_CHOICE)
            }
            Err(e) => write_failed(&e),
        };
    };
    if brief && terms.is_none() {
        return match open_choice(&mut std::io::stdout(), "{\"open\":\"terms\"}") {
            Ok(()) => {
                eprintln!("{BIN}: plan-panel: the plan's key terms are yours: rerun with `{BIN} plan-panel --seats --round {} --brief --terms \"<words>\" {file}`", round.number());
                ExitCode::from(OPEN_CHOICE)
            }
            Err(e) => write_failed(&e),
        };
    }
    let mut out = String::new();
    if brief {
        eprintln!("{BIN}: plan-panel: brief: gathering decisions");
        match plan_seats::brief(
            &text,
            &panel,
            &panel_header(&panel),
            terms.as_deref().unwrap_or(""),
        ) {
            Ok((b, gaps)) => {
                for gap in gaps {
                    eprintln!("{BIN}: plan-panel: {gap}");
                }
                out.push_str(&b);
            }
            Err(why) => {
                eprintln!("{BIN}: plan-panel: {why}");
                return ExitCode::from(1);
            }
        }
    }
    match plan_seats::seats(path, &text, &panel, round.number(), brief) {
        Ok(s) => out.push_str(&s),
        Err(why) => {
            eprintln!("{BIN}: plan-panel: {why}");
            return ExitCode::from(1);
        }
    }
    write_stdout(&out)
}

/// `plan-panel --write-comment`: the machine comment, written (see
/// [`greenbelay_process::plan_comment`]).
fn run_write_comment(file: &str, repos: Option<&str>, adds: Option<&str>) -> ExitCode {
    use greenbelay_process::plan_comment::{write, CommentError, Request};
    use std::io::Write;
    let list = |v: &str| -> Vec<String> {
        v.split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    };
    let req = Request {
        repos: repos.map(list),
        adds: adds.map(list),
    };
    match write(std::path::Path::new(file), &req) {
        Ok(done) => {
            // One line, whatever was done: stderr is talk, stdout the data.
            let said = match (&done.id_note, done.changed) {
                (Some(note), _) => format!("wrote {file} ({note})"),
                (None, true) => format!("wrote {file}"),
                (None, false) => format!("{file} already current"),
            };
            eprintln!("{BIN}: plan-panel: {said}");
            // The file is whole before stdout is touched; a closed pipe
            // kills the process first (`die_on_sigpipe`), any other write
            // error is told.
            if let Err(e) = writeln!(std::io::stdout(), "{}", done.line) {
                eprintln!("{BIN}: plan-panel: the comment was written but not printed: {e}; the plan is whole, rerun to print it");
                return ExitCode::from(1);
            }
            ExitCode::SUCCESS
        }
        Err(CommentError::Usage(why)) => {
            eprintln!("{BIN}: plan-panel: {why}");
            ExitCode::from(2)
        }
        Err(CommentError::Failed(why)) => {
            eprintln!("{BIN}: plan-panel: {why}");
            ExitCode::from(1)
        }
    }
}

/// A flag of `plan-panel` that stands alone.
#[derive(Clone, Copy)]
enum Switch {
    CodeReview,
    Seats,
    Brief,
    WriteComment,
}

/// A flag of `plan-panel` that takes a value.
#[derive(Clone, Copy)]
enum Valued {
    Dir,
    Base,
    Repos,
    Adds,
    Round,
    Terms,
}

#[derive(Clone, Copy)]
enum PlanPanelFlag {
    Switch(Switch),
    Valued(Valued),
}

/// Every flag of `plan-panel` by its spelling: the one list the parser reads,
/// so a flag is known, and swallows its value, in one place.
const PLAN_PANEL_FLAGS: &[(&str, PlanPanelFlag)] = &[
    ("--code-review", PlanPanelFlag::Switch(Switch::CodeReview)),
    ("--seats", PlanPanelFlag::Switch(Switch::Seats)),
    ("--brief", PlanPanelFlag::Switch(Switch::Brief)),
    (
        "--write-comment",
        PlanPanelFlag::Switch(Switch::WriteComment),
    ),
    ("-C", PlanPanelFlag::Valued(Valued::Dir)),
    ("--base", PlanPanelFlag::Valued(Valued::Base)),
    ("--repos", PlanPanelFlag::Valued(Valued::Repos)),
    ("--adds", PlanPanelFlag::Valued(Valued::Adds)),
    ("--round", PlanPanelFlag::Valued(Valued::Round)),
    ("--terms", PlanPanelFlag::Valued(Valued::Terms)),
];

/// What the command line of `plan-panel` said, before any mode reads it.
#[derive(Default)]
struct PlanPanelArgs {
    proposing: bool,
    seats: bool,
    brief: bool,
    writing: bool,
    /// Only `--seats` reads a bad value's message; elsewhere `--round` is refused first.
    round: Option<Result<Round, String>>,
    terms: Option<String>,
    adds: Option<String>,
    repos: Option<String>,
    dir: Option<String>,
    base: Option<String>,
    operands: Vec<String>,
}

enum Parsed {
    Help,
    Args(PlanPanelArgs),
    /// The first problem in the words; help later on the line still wins.
    Usage(String),
}

/// One pass over the words: `--` ends the options, a lone `-` and any word
/// not starting with `-` is an operand, a valued flag takes the next word
/// whatever it is (`--terms -h`), and `-h`/`--help` is help only where a flag
/// could stand.
fn parse_plan_panel(args: &[String]) -> Parsed {
    let mut parsed = PlanPanelArgs::default();
    let (mut help, mut problem) = (false, None::<String>);
    let mut i = 0;
    while i < args.len() {
        let word = args[i].as_str();
        i += 1;
        if word == "--" {
            parsed.operands.extend(args[i..].iter().cloned());
            break;
        }
        if word == "--help" || word == "-h" {
            help = true;
            continue;
        }
        if word.len() < 2 || !word.starts_with('-') {
            parsed.operands.push(word.to_string());
            continue;
        }
        let (flag, attached) = match word.split_once('=') {
            Some((long, value)) if long.starts_with("--") => (long, Some(value.to_string())),
            _ => match (word.get(..2), word.get(2..)) {
                (Some("-C"), Some(rest)) if !rest.is_empty() => ("-C", Some(rest.to_string())),
                _ => (word, None),
            },
        };
        let Some(&(_, known)) = PLAN_PANEL_FLAGS.iter().find(|(name, _)| *name == flag) else {
            problem.get_or_insert(format!("unknown option {word}"));
            continue;
        };
        let valued = match known {
            PlanPanelFlag::Switch(_) if attached.is_some() => {
                problem.get_or_insert(format!("unknown option {word}"));
                continue;
            }
            PlanPanelFlag::Switch(switch) => {
                match switch {
                    Switch::CodeReview => parsed.proposing = true,
                    Switch::Seats => parsed.seats = true,
                    Switch::Brief => parsed.brief = true,
                    Switch::WriteComment => parsed.writing = true,
                }
                continue;
            }
            PlanPanelFlag::Valued(valued) => valued,
        };
        let value = match attached {
            Some(value) => value,
            None => {
                let Some(value) = args.get(i) else {
                    problem.get_or_insert(format!("{flag} needs a value"));
                    break;
                };
                i += 1;
                value.clone()
            }
        };
        match valued {
            Valued::Dir => parsed.dir = Some(value),
            Valued::Repos => parsed.repos = Some(value),
            Valued::Adds => parsed.adds = Some(value),
            Valued::Round => parsed.round = Some(Round::parse(&value)),
            Valued::Terms => parsed.terms = Some(value),
            Valued::Base => parsed.base = Some(value),
        }
    }
    match (help, problem) {
        (true, _) => Parsed::Help,
        (false, Some(why)) => Parsed::Usage(why),
        (false, None) => Parsed::Args(parsed),
    }
}

fn run_plan_panel(args: &[OsString]) -> ExitCode {
    let args: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let PlanPanelArgs {
        proposing,
        seats,
        brief,
        writing,
        round: round_flag,
        terms: terms_flag,
        adds: adds_flag,
        repos: repos_flag,
        dir: branch_dir,
        base: branch_base,
        operands,
    } = match parse_plan_panel(&args) {
        Parsed::Help => {
            print!("{PLAN_PANEL_USAGE}");
            return ExitCode::SUCCESS;
        }
        Parsed::Usage(why) => {
            eprint!("{BIN}: plan-panel: {why}\n\n{PLAN_PANEL_USAGE}");
            return ExitCode::from(2);
        }
        Parsed::Args(parsed) => parsed,
    };
    if seats {
        let other_mode = proposing
            || branch_dir.is_some()
            || branch_base.is_some()
            || repos_flag.is_some()
            || adds_flag.is_some()
            || writing;
        return run_plan_panel_seats(SeatsArgs {
            operands,
            round: round_flag,
            brief,
            terms: terms_flag,
            other_mode,
        });
    }
    for (given, flag) in [
        (round_flag.is_some(), "--round"),
        (brief, "--brief"),
        (terms_flag.is_some(), "--terms"),
    ] {
        if given {
            eprint!("{BIN}: plan-panel: {flag} needs --seats\n\n{PLAN_PANEL_USAGE}");
            return ExitCode::from(2);
        }
    }
    if proposing && writing {
        eprint!("{BIN}: plan-panel: --code-review and --write-comment are two modes; give one\n\n{PLAN_PANEL_USAGE}");
        return ExitCode::from(2);
    }
    if !proposing && (branch_dir.is_some() || branch_base.is_some()) {
        eprint!("{BIN}: plan-panel: -C and --base need --code-review\n\n{PLAN_PANEL_USAGE}");
        return ExitCode::from(2);
    }
    if !proposing && !writing && repos_flag.is_some() {
        eprint!(
            "{BIN}: plan-panel: --repos needs --code-review or --write-comment\n\n{PLAN_PANEL_USAGE}"
        );
        return ExitCode::from(2);
    }
    if !writing && adds_flag.is_some() {
        eprint!("{BIN}: plan-panel: --adds needs --write-comment\n\n{PLAN_PANEL_USAGE}");
        return ExitCode::from(2);
    }
    let [file] = operands.as_slice() else {
        eprint!("{BIN}: plan-panel takes one plan file\n\n{PLAN_PANEL_USAGE}");
        return ExitCode::from(2);
    };
    if writing {
        return run_write_comment(file, repos_flag.as_deref(), adds_flag.as_deref());
    }
    let mut text = match code_review::read_plan(std::path::Path::new(file)) {
        Ok(text) => text,
        Err(why) => {
            eprintln!("{BIN}: {why}");
            return ExitCode::from(1);
        }
    };
    if let Some(repos) = &repos_flag {
        // `--repos` stands in for a machine comment the plan has not got yet;
        // the comment, once written, is the plan's own and wins.
        let given: Vec<String> = repos
            .split(',')
            .map(|r| r.trim().to_string())
            .filter(|r| !r.is_empty())
            .collect();
        match plan_review::meta(&text) {
            Ok(m) if m.repos != given => {
                eprintln!(
                    "{BIN}: plan-panel: --repos {} differs from the plan's machine comment repos={}; the comment wins, fix one",
                    given.join(","),
                    m.repos.join(",")
                );
                return ExitCode::from(2);
            }
            Ok(_) => {}
            Err(_) if given.is_empty() => {
                eprintln!("{BIN}: plan-panel: --repos names no repository");
                return ExitCode::from(2);
            }
            // A comment that is there but wrong is the plan's to fix, not
            // the flag's to hide behind a second one.
            Err(why) if has_panel_comment(&text) => {
                eprintln!("{BIN}: plan-panel: {why}");
                return ExitCode::from(2);
            }
            Err(_) => {
                text = format!(
                    "{}\n<!-- panel: repos={} -->\n",
                    text.trim_end(),
                    given.join(",")
                );
            }
        }
    }
    match code_review::parse(&text) {
        Err(why) => {
            eprintln!("{BIN}: plan-panel: ## Code review: {why}");
            return ExitCode::from(1);
        }
        Ok(None) if !proposing => eprintln!(
            concat!(greenbelay_guard::bin!(), ": plan-panel: no ## Code review section; run plan-panel --code-review and add it after ## Non-goals")
        ),
        Ok(_) => {}
    }
    if proposing {
        return match code_review::proposal(&text) {
            Ok(lines) => {
                let lines = match plan_panel_branch(
                    &lines,
                    branch_dir.as_deref(),
                    branch_base.as_deref(),
                ) {
                    Ok(lines) => lines,
                    Err(why) => {
                        eprintln!("{BIN}: plan-panel: {why}");
                        return ExitCode::from(1);
                    }
                };
                print!("{lines}");
                ExitCode::SUCCESS
            }
            Err(why) => {
                eprintln!("{BIN}: {why}");
                ExitCode::from(1)
            }
        };
    }
    match plan_review::panel(std::path::Path::new(file)) {
        Ok(p) => {
            if let Some(note) = &p.id_note {
                eprintln!("{BIN}: plan-panel: {note}");
            }
            for line in &p.misplaced_steps {
                eprintln!(
                    "{BIN}: plan-panel: {file}:{line}: steps block outside ## Phases; not counted. Move it under ## Phases."
                );
            }
            let areas = p.classes.iter().cloned().collect::<Vec<_>>().join(",");
            println!(
                "repos={} areas={} body={} panel={} seats={} {}",
                p.repos,
                if areas.is_empty() { "-" } else { &areas },
                &p.sha[..12],
                p.mode,
                p.source.as_str(),
                p.counts
            );
            if let Some(advice) = &p.advice {
                eprintln!("{BIN}: plan-panel: {advice}");
            }
            for role in &p.needed {
                let cut = if p.sliced.contains(role) {
                    format!(" --slice {role}")
                } else {
                    String::new()
                };
                match plan_review::agent_for(role) {
                    (agent, Some(lang)) => println!("{agent} --lang {lang}{cut}"),
                    (agent, None) => println!("{agent}{cut}"),
                }
            }
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("{BIN}: {why}");
            ExitCode::from(1)
        }
    }
}

const PREVIEW_USAGE: &str = concat!(
    "\
usage: ",
    greenbelay_guard::bin!(),
    " preview register --url <url> --guide <file.md> [--repo <dir>] [--open]

Validate a localhost preview of the repository's HEAD, for the person to
approve before a UI-changing push (ADR-0023), and render its guide to a
page (work.preview-is-guided). Run it in the foreground as the last
command of its line (`cd <wt> && npm run build && ",
    greenbelay_guard::bin!(),
    " preview
register …` is fine; nothing piped, redirected or after it): the Claude
Code hook binds its output to the session.

  --url <url>         where the clean worktree is served (http or https)
  --guide <file.md>   what the person needs to decide with. Must be OUTSIDE
                      the worktree (it and its page would dirty the commit
                      they describe) and carry these H2 sections, emoji
                      and case aside:
                        ## Where we are          project, branch, plan, why
                                                 they are asked
                        ## What you should see   in their words; \"nothing
                                                 new\" when that is the point
                        ## Try it                numbered steps (`1. ...`):
                                                 the URL, each click by its
                                                 label, what should appear
                        ## Reference             ![before](before.png)
                                                 ![after](after.png)
                        ## Already checked       what you verified, and what
                                                 to look at especially
                      A heading may carry a note: `## Try it (2 min)`.
                      Images are relative to the guide's directory; two
                      named *before* and *after* show side by side.

                      Mockup mode: when the branch (from its merge base
                      with the default branch) commits a picked mockup's
                      artboards (`*.dc.html` under docs/mockups/<screen>, or
                      `git config greenbelay.preview.mockups`), the guide
                      must also show, under ## Reference, the screen path,
                      `Viewport: <width>px · <theme>`, and the artboard
                      beside the built screen as files next to it
                      (artboard.png / after.png; also mockup / live, and
                      state pairs such as artboard-empty.png /
                      after-empty.png), plus a section
                        ## Differences from the mockup
                                                 `None`, or bullets
                                                 `- fixed: …` /
                                                 `- deliberate: <reason>`
                      Copy the images beside the guide as their own step,
                      before this command.
  --repo <dir>        the repository (default: the current directory)
  --open              open the rendered page with the platform opener; a
                      failure to open never fails the command
  --attestation <f>   DEPRECATED alias of --guide, for one release: read as
                      the guide, and refused unless it is one

Writes index.html beside the guide and prints one JSON object, on one
line, on stdout: id, repo, commit, url, guide, page, page_url, label,
aliases, question_prefix. Start the marked question with `question_prefix`
(`[preview <id>] <label>`), verbatim: the id is what approves. Exit 0 when
valid, 1 when refused (the reason on stderr), 2 on a usage error.

example:
  ",
    greenbelay_guard::bin!(),
    " preview register --url http://localhost:5173/settings \\
    --guide ~/.claude/greenbelay/attestations/abc1234/guide.md
"
);

fn run_preview(args: &[OsString]) -> ExitCode {
    let args: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    if args.is_empty() || args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{PREVIEW_USAGE}");
        return if args.is_empty() {
            ExitCode::from(2)
        } else {
            ExitCode::SUCCESS
        };
    }
    if args[0] != "register" {
        eprintln!(
            concat!(
                greenbelay_guard::bin!(),
                ": unknown preview command `{}`; try `",
                greenbelay_guard::bin!(),
                " preview --help`"
            ),
            args[0]
        );
        return ExitCode::from(2);
    }
    let (mut url, mut guide, mut attestation, mut repo) = (None, None, None, None);
    let mut open = false;
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--open" {
            open = true;
            i += 1;
            continue;
        }
        let (flag, inline) = match args[i].split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f.to_string(), Some(v.to_string())),
            _ => (args[i].clone(), None),
        };
        let value = match inline {
            Some(v) => v,
            None => {
                i += 1;
                match args.get(i) {
                    Some(v) => v.clone(),
                    None => {
                        eprintln!("{BIN}: {flag} needs a value");
                        return ExitCode::from(2);
                    }
                }
            }
        };
        match flag.as_str() {
            "--url" => url = Some(value),
            "--guide" => guide = Some(value),
            "--attestation" => attestation = Some(value),
            "--repo" => repo = Some(value),
            other => {
                eprintln!("{BIN}: unknown flag `{other}`; try `{BIN} preview --help`");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }
    let guide = match (guide, attestation) {
        (Some(g), None) => g,
        (Some(g), Some(_)) => {
            eprintln!(concat!(
                greenbelay_guard::bin!(),
                ": --attestation is deprecated and ignored beside --guide"
            ));
            g
        }
        (None, Some(a)) => {
            eprintln!(
                concat!(greenbelay_guard::bin!(), ": --attestation is deprecated; use --guide. It is read as the guide, and refused unless it is one (see `", greenbelay_guard::bin!(), " preview --help`)")
            );
            a
        }
        (None, None) => {
            eprintln!(
                concat!(greenbelay_guard::bin!(), ": preview register needs --guide <file.md>: the person is guided, not quizzed (see `", greenbelay_guard::bin!(), " preview --help`)")
            );
            return ExitCode::from(2);
        }
    };
    let Some(url) = url else {
        eprintln!(concat!(
            greenbelay_guard::bin!(),
            ": preview register needs --url"
        ));
        return ExitCode::from(2);
    };
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let dir = repo.map(PathBuf::from).unwrap_or_else(|| cwd.clone());
    let dir = if dir.is_absolute() {
        dir
    } else {
        cwd.join(dir)
    };
    match preview::register(&dir, &url, std::path::Path::new(&guide)) {
        Ok(mut r) => {
            if r.unchanged {
                eprintln!(concat!(greenbelay_guard::bin!(), ": before and after are byte-identical; the hook approves this preview as unchanged when it binds it, if they still are"));
            }
            if open {
                r.opened = Some(open_page(std::path::Path::new(&r.page)));
            }
            println!("{}", r.to_json());
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("{BIN}: preview not registered: {why}");
            ExitCode::from(1)
        }
    }
}

/// Open the registered page through the same opener as `amont-agent open`.
/// Whatever happens, the registration stands: the page is a convenience.
fn open_page(page: &std::path::Path) -> bool {
    match open::open_url(&greenbelay_process::guide::file_url(page)) {
        Ok(()) => true,
        Err(why) => {
            eprintln!("{BIN}: {why}");
            false
        }
    }
}

fn run_check(args: &[OsString]) -> ExitCode {
    let f = match flags(args) {
        Ok(f) => f,
        Err(why) => {
            eprintln!("{BIN}: {why}");
            return ExitCode::from(2);
        }
    };
    if f.rest.len() != 1 {
        eprintln!(concat!(
            greenbelay_guard::bin!(),
            ": check needs exactly one command, quoted"
        ));
        return ExitCode::from(2);
    }
    let src = &f.rest[0];
    let parsed = shell::lex(src);
    // The dialect is what the command would run in. `check` has no hook
    // payload and no business guessing from its own `SHELL`, so it is told,
    // or it says `unknown` — the same answer the backtester has to give.
    let input = rules::Input::new(src, f.dialect.unwrap_or(rules::Dialect::Unknown), &parsed);
    let found = rules::evaluate(rule_table::RULES, &input);
    if found.is_empty() {
        match &parsed {
            shell::Parsed::Opaque(why) => println!("no opinion: {}", why.why()),
            _ => println!("no rule fires"),
        }
        return ExitCode::SUCCESS;
    }
    let cwd = match f.cwd.clone().map(Ok).unwrap_or_else(std::env::current_dir) {
        Ok(dir) => dir,
        Err(e) => {
            eprintln!("{BIN}: check: the working directory cannot be read: {e}");
            return ExitCode::from(2);
        }
    };
    let mut printed = 0;
    for (rule, finding) in found {
        // The stance in force on THIS machine, which is what the hook would
        // do — with the shipped one beside it when they differ. Printing
        // only the default read `[advise]` for a rule long graduated to deny,
        // and the reader took it for the verdict.
        let mut now = stance::resolve(rule);
        let mut reason = finding.reason.clone();
        let mut remedy = finding.remedy.clone();
        if rule.confirm.is_some() {
            match hook::confirmed_for_check(rule, &finding, src, &cwd, &parsed) {
                Ok(checked) => {
                    now = checked.stance;
                    if let Some((said, said_remedy)) = checked.said {
                        reason = said;
                        if let Some(said_remedy) = said_remedy {
                            remedy = said_remedy;
                        }
                    }
                }
                Err(why) => {
                    if f.explain {
                        println!("{} not confirmed: {why}", rule.id);
                    }
                    continue;
                }
            }
        }
        printed += 1;
        if now == rule.default_stance {
            println!("{} [{}]", rule.id, now.as_str());
        } else {
            println!(
                "{} [{}, ships as {}]",
                rule.id,
                now.as_str(),
                rule.default_stance.as_str()
            );
        }
        println!("  {reason}");
        println!("  → {remedy}");
        println!(
            "  ▸ {}",
            backtest::excerpt(src, finding.span.start, finding.span.end)
        );
    }
    if printed == 0 {
        // A live rule's `examine` lets an unreadable command through to its
        // `confirm`; when nothing was confirmed, the verdict is the lexer's.
        match &parsed {
            shell::Parsed::Opaque(why) => println!("no opinion: {}", why.why()),
            _ => println!("no rule fires"),
        }
    }
    name_the_unread(src, &parsed);
    ExitCode::SUCCESS
}

/// Say which pipelines went unread, after the verdict.
///
/// The verdict stays on the first line so that "no rule fires" and "no
/// opinion" keep meaning what they meant. What follows is the difference
/// between having looked and having been able to look.
fn name_the_unread(src: &str, parsed: &shell::Parsed) {
    let clauses = parsed.clauses();
    for (i, cmd) in clauses.iter().enumerate() {
        let Some(why) = &cmd.opaque else { continue };
        // One line per unreadable PIPELINE: a clause whose predecessor pipes
        // into it is a later stage of a run already named.
        if cmd.prev.is_some_and(|c| c.is_pipe()) {
            continue;
        }
        let mut end = i;
        while clauses[end].next.is_some_and(|c| c.is_pipe()) && end + 1 < clauses.len() {
            end += 1;
        }
        println!("  ⋯ not read: {}", why.why());
        println!("    {}", backtest::excerpt(src, cmd.at, clauses[end].end));
    }
}

/// A stance as `rules` shows it: the one in force, and what the rule ships as
/// only when they differ — that difference is a decision somebody made on
/// this machine. Printing the shipped default alone listed a rule promoted to
/// `deny` as `observe`, so the one command you would run to ask whether a
/// rule is armed was the one that got it wrong.
fn stance_shown(now: rules::Stance, ships: rules::Stance) -> String {
    if now == ships {
        now.as_str().to_string()
    } else {
        format!("{} (ships as {})", now.as_str(), ships.as_str())
    }
}

const RULES_USAGE: &str = concat!("usage: ", greenbelay_guard::bin!(), " rules [--json]\n");

/// `rules` takes `--json` and nothing else. It matches its arguments itself:
/// `flags()` accepts every flag any subcommand knows and keeps bare words,
/// so `rules --force` or `rules foo` would pass through it silently, and
/// until 2.27 `rules` ignored its arguments altogether — `rules --json`
/// printed the text table and exited 0.
fn run_rules(args: &[OsString]) -> ExitCode {
    let args: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    // Help wins wherever it appears, as in the other subcommands.
    if args.iter().any(|a| a == "-h" || a == "--help") {
        print!("{RULES_USAGE}");
        return ExitCode::SUCCESS;
    }
    match args.as_slice() {
        [] => print_rules_text(),
        [a] if a == "--json" => print_rules_json(),
        [a, rest @ ..] if a == "--json" => {
            eprintln!(
                concat!(
                    greenbelay_guard::bin!(),
                    ": unexpected argument `{}`; `rules` takes only --json"
                ),
                rest[0]
            );
            ExitCode::from(2)
        }
        [a, ..] => {
            eprintln!("{BIN}: unknown argument `{a}`; `rules` takes only --json");
            ExitCode::from(2)
        }
    }
}

/// One object per rule, then per assertion, in the order the text prints
/// them. The keys are an interface — `scripts/bump-tap.py` and the tap's
/// formula read them — and `tests/rules_json.rs` pins the exact set.
/// `default_stance` is what ships; `stance` is what is in force here.
fn print_rules_json() -> ExitCode {
    let entry = |id: &str,
                 kind: &str,
                 ships: rules::Stance,
                 now: rules::Stance,
                 max: rules::Stance,
                 e: &rules::Evidence,
                 prevents: &str,
                 irreversible: bool| {
        json::object(&[
            json::string_field("id", id),
            json::string_field("kind", kind),
            json::string_field("default_stance", ships.as_str()),
            json::string_field("stance", now.as_str()),
            json::string_field("max_stance", max.as_str()),
            json::float_field("per_1000", e.per_1000),
            json::string_field("measured", e.measured),
            json::string_field("prevents", prevents),
            json::bool_field("irreversible", irreversible),
        ])
    };
    let mut items: Vec<String> = rule_table::RULES
        .iter()
        .map(|r| {
            entry(
                r.id,
                "rule",
                r.default_stance,
                stance::resolve(r),
                r.max_stance,
                &r.evidence,
                r.prevents,
                r.irreversible,
            )
        })
        .collect();
    // An assertion has no ceiling, so it reports `deny`: nothing caps it.
    items.extend(assertions::ASSERTIONS.iter().map(|a| {
        entry(
            a.id,
            "assertion",
            a.default_stance,
            stance::resolve_assertion(a),
            rules::Stance::Deny,
            &a.evidence,
            a.prevents,
            a.irreversible,
        )
    }));
    println!("{}", json::array(&items));
    ExitCode::SUCCESS
}

fn print_rules_text() -> ExitCode {
    let w = ui::id_column(rule_table::RULES);
    let rule_stances: Vec<String> = rule_table::RULES
        .iter()
        .map(|r| stance_shown(stance::resolve(r), r.default_stance))
        .collect();
    let assertion_stances: Vec<String> = assertions::ASSERTIONS
        .iter()
        .map(|a| stance_shown(stance::resolve_assertion(a), a.default_stance))
        .collect();
    // Wide enough for the longest entry, so a moved stance does not push its
    // row's evidence out of line with the others.
    let s = rule_stances
        .iter()
        .chain(&assertion_stances)
        .map(String::len)
        .max()
        .unwrap_or(0)
        .max(8);
    for (r, shown) in rule_table::RULES.iter().zip(&rule_stances) {
        // Named only when it bites: a rule capped below `deny` can never be
        // configured past it, and that is worth seeing next to its stance.
        let ceiling = if r.max_stance < rules::Stance::Deny {
            format!("  (max {})", r.max_stance.as_str())
        } else {
            String::new()
        };
        println!(
            "{:<w$}{:<s$} {:>6.1}/1000  measured {}{ceiling}",
            r.id, shown, r.evidence.per_1000, r.evidence.measured
        );
    }
    // Listed apart, because they answer a different question: a rule judges a
    // command before it runs, an assertion checks what a command that already
    // reported success actually did.
    for (a, shown) in assertions::ASSERTIONS.iter().zip(&assertion_stances) {
        println!(
            "{:<w$}{:<s$} {:>6.1}/1000  measured {}  (assertion)",
            a.id, shown, a.evidence.per_1000, a.evidence.measured
        );
    }
    ExitCode::SUCCESS
}

fn run_install(args: &[OsString], adding: bool) -> ExitCode {
    let f = match flags(args) {
        Ok(f) => f,
        Err(why) => {
            eprintln!("{BIN}: {why}");
            return ExitCode::from(2);
        }
    };
    let scope = if f.local {
        settings::Scope::ProjectLocal
    } else if f.project {
        settings::Scope::Project
    } else {
        settings::Scope::User
    };
    let project = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let Some(path) = scope.path(&project) else {
        eprintln!(concat!(
            greenbelay_guard::bin!(),
            ": cannot find your Claude Code settings directory"
        ));
        return ExitCode::from(2);
    };
    // The absolute path of THIS binary. A `PATH`-resolved command exits 127
    // into Claude Code's non-blocking bucket the moment PATH differs, which
    // disables the guard with nothing to notice it.
    let bin = match std::env::current_exe() {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{BIN}: cannot resolve my own path: {e}");
            return ExitCode::from(2);
        }
    };

    let plugin = plugin_install::placement();
    if plugin.is_none() {
        eprintln!(
            "{BIN}: no state directory resolves (XDG_STATE_HOME, CLAUDE_CONFIG_DIR, HOME), so the clear-relay plugin is left out"
        );
    }
    let planned = if adding {
        settings::plan_install(&path, &bin, f.reformat, plugin.as_ref())
    } else {
        settings::plan_uninstall(&path, f.reformat, plugin.as_ref())
    };
    let plan = match planned {
        Ok(p) => p,
        Err(e) => {
            eprintln!(concat!(greenbelay_guard::bin!(), ": {}"), e.explain());
            if adding {
                eprintln!("\n{}", settings::snippet(&bin));
            }
            return ExitCode::from(2);
        }
    };

    if !f.write {
        if matches!(plan.change, settings::Change::RemoveFile) {
            println!(
                "{} would be removed: nothing else is left in it.",
                plan.path.display()
            );
            if let Some(dir) = &plan.remove_dir {
                println!("would remove {}", dir.display());
            }
            println!("Nothing written. Re-run with --write to apply.");
            return ExitCode::SUCCESS;
        }
        println!("{}", plan.change.describe(&plan.path));
        for (dest, _) in &plan.files {
            println!("would write {}", dest.display());
        }
        if let Some(dir) = &plan.remove_dir {
            println!("would remove {}", dir.display());
        }
        println!("Nothing written. Re-run with --write to apply:\n");
        print!("{}", plan.after);
        if adding && plugin.is_some() {
            print_install_registry(RegistryVoice::WouldThenNeed);
        }
        return ExitCode::SUCCESS;
    }
    if matches!(plan.change, settings::Change::WouldReformat) {
        eprintln!("{}\n", plan.change.describe(&plan.path));
        eprint!("{}", settings::snippet(&bin));
        return ExitCode::from(2);
    }
    match settings::apply(&plan) {
        Ok(()) => {
            println!("{}", plan.change.describe(&plan.path));
            for (dest, _) in &plan.files {
                eprintln!("wrote {}", dest.display());
            }
            if adding && !plan.files.is_empty() {
                if let Some(placement) = &plugin {
                    eprintln!(
                        "enabled {}@{}: an answer ending \"safe to /clear; next: `<prompt>`\"",
                        placement.plugin, placement.marketplace
                    );
                    eprintln!(
                        "  clears the session after 10 s, then submits <prompt> (type or /stay to keep it); remove: {BIN} uninstall --write"
                    );
                }
            }
            // The same condition as the preview's, so a preview never names
            // commands its --write leaves unsaid (plugin files already placed).
            if adding && plugin.is_some() {
                print_install_registry(RegistryVoice::Run);
            }
            if let Some(dir) = &plan.remove_dir {
                eprintln!("removed {}", dir.display());
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!(
                "{BIN}: could not apply the change to {} and the clear-relay plugin: {e}",
                plan.path.display()
            );
            ExitCode::from(2)
        }
    }
}

/// The registry lines of an install: judged against the side the plugin is
/// installed under, from the Claude config directory whatever the scope.
fn print_install_registry(voice: RegistryVoice) {
    if let Some(env) = greenbelay_guard::migrate::Env::from_process() {
        print_registry(
            &migrate_plugin::registry_state_for(
                &env,
                greenbelay_guard::migrate::Direction::Forward,
            ),
            voice,
        );
    }
}

/// `rollup.log` could not be read: say so on stderr.
fn report_rollup_problem(problem: Option<&greenbelay_guard::rollup::Problem>) {
    use greenbelay_guard::rollup::Problem;
    match problem {
        Some(Problem::UnknownVersion(version)) => {
            eprintln!("{BIN}: rollup.log has format {version}, skipped; upgrade {BIN}");
        }
        Some(Problem::Unreadable(failure)) => {
            eprintln!("{BIN}: rollup.log unreadable: {}", failure.why());
        }
        None => {}
    }
}

/// One line naming the newest `rollup-failed` journal record the roll-up has
/// not got past (newer than its watermark), in the journal.
fn rollup_failed_line(unfolded: &[journal::Row]) -> Option<String> {
    let newest = unfolded
        .iter()
        .filter(|row| row.outcome == "rollup-failed")
        .max_by_key(|row| row.ts)?;
    Some(format!(
        "{BIN}: rollup: a fold failed: `rollup-failed` record at {} in the journal",
        civil::iso(day_of_seconds(newest.ts))
    ))
}

/// The plan root in use and where it came from.
fn plan_root_finding() -> doctor::Finding {
    use plan_review::{RootSource, ROOT_REMEDY};
    match plan_review::resolved_root() {
        Some((path, RootSource::CwdFallback)) => doctor::Finding::warn(
            format!("plan root: {} (cwd fallback)", path.display()),
            format!("plan review falls back to the working directory and the attestations sweep removes nothing; {ROOT_REMEDY}"),
        ),
        Some((path, source)) => doctor::Finding::good(format!(
            "plan root: {} ({})",
            path.display(),
            source.label()
        )),
        None => doctor::Finding::warn(
            "plan root: unset",
            format!("plan review cannot resolve repos= and the attestations sweep removes nothing; {ROOT_REMEDY}"),
        ),
    }
}

const ROLLUP_USAGE: &str =
    "usage: greenbelay rollup [--weeks <n>] [--json] [--transcripts <dir>] [-q]";

/// `greenbelay rollup [--weeks <n>] [--json] [--transcripts <dir>] [-q]`.
///
/// Every state write (the calls freeze) finishes, and its lock is released,
/// before the first byte goes to stdout.
fn run_rollup(args: &[OsString]) -> ExitCode {
    use greenbelay_guard::rollup;
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{ROLLUP_USAGE}");
        return ExitCode::SUCCESS;
    }
    let RollupArgs {
        progress,
        weeks,
        given,
    } = match parse_rollup_args(args) {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    let Some(journal_path) = journal::path() else {
        eprintln!("{BIN}: cannot find the state directory (is HOME set?)");
        return ExitCode::FAILURE;
    };
    let rollup_path = rollup::path_beside(&journal_path);
    let known: Vec<rollup::Known> = rule_table::RULES
        .iter()
        .map(backtest::Subject::Rule)
        .chain(
            assertions::ASSERTIONS
                .iter()
                .map(backtest::Subject::Assertion),
        )
        .map(|subject| rollup::Known {
            id: subject.id(),
            replay: subject.replay().as_str(),
        })
        .collect();
    let today = day_of_seconds(unix_now());
    let current = civil::week_start(today);

    let counted = rollup::load(&journal::paths(), &rollup_path);
    report_rollup_problem(counted.problem.as_ref());
    // An unreadable or unknown-format roll-up has no honest counts to print:
    // retro would read the zeros as real.
    if counted.problem.is_some() {
        return ExitCode::FAILURE;
    }
    let closed = weeks.or(if given.json { None } else { Some(1) });
    let shown = rollup::weeks_shown(
        &counted,
        &rollup::merged_calls(&counted.rollup, &Default::default()),
        today,
        closed,
    );
    let freezable = if counted.problem.is_none() {
        rollup::freezable_weeks(
            &counted.rollup,
            &shown,
            today,
            rollup::covered_since(&counted),
        )
    } else {
        Vec::new()
    };

    let live = scan_and_freeze(
        &rollup_path,
        &given.transcripts,
        &freezable,
        current,
        progress,
    );

    let counted = rollup::load(&journal::paths(), &rollup_path);
    let calls = rollup::merged_calls(&counted.rollup, &live);
    let report = rollup::build(&counted, &calls, &known, today, &shown);
    let text = if given.json {
        format!("{}\n", report.to_json())
    } else {
        report.to_text(ui::id_column(rule_table::RULES))
    };
    use std::io::Write as _;
    match std::io::stdout().lock().write_all(text.as_bytes()) {
        Err(err) if err.kind() != std::io::ErrorKind::BrokenPipe => {
            eprintln!("{BIN}: cannot write the report: {err}");
            ExitCode::FAILURE
        }
        _ => ExitCode::SUCCESS,
    }
}

/// Whether `rollup` draws its progress line on a terminal.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Progress {
    Shown,
    Hidden,
}

struct RollupArgs {
    progress: Progress,
    weeks: Option<usize>,
    given: Flags,
}

/// Parse `rollup`'s arguments; an `Err` is the exit code to leave with, after
/// the message is printed.
fn parse_rollup_args(args: &[OsString]) -> Result<RollupArgs, ExitCode> {
    use greenbelay_guard::rollup;
    let mut progress = Progress::Shown;
    let mut weeks: Option<usize> = None;
    let mut rest: Vec<OsString> = Vec::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let text = arg.to_string_lossy().into_owned();
        let (name, inline) = match text.split_once('=') {
            Some((name, inline_value)) if name.starts_with("--") => {
                (name, Some(inline_value.to_string()))
            }
            _ => (text.as_str(), None),
        };
        match name {
            "-q" | "--quiet" => progress = Progress::Hidden,
            "--weeks" => {
                let given = inline.or_else(|| {
                    iter.next()
                        .map(|arg_value| arg_value.to_string_lossy().into_owned())
                });
                match given.as_deref().map(str::parse::<usize>) {
                    Some(Ok(count)) if (1..=rollup::WEEKS_KEPT as usize).contains(&count) => {
                        weeks = Some(count);
                    }
                    Some(_) => {
                        eprintln!(
                            "{BIN}: --weeks takes a number from 1 to {}",
                            rollup::WEEKS_KEPT
                        );
                        return Err(ExitCode::from(2));
                    }
                    None => {
                        eprintln!("{BIN}: --weeks needs a value");
                        return Err(ExitCode::from(2));
                    }
                }
            }
            "--json" => rest.push(arg.clone()),
            "--transcripts" => {
                // The two-word form passes the path through untouched; only the
                // `=` form has been through text.
                let dir: Option<OsString> = match inline {
                    Some(inline_value) => Some(OsString::from(inline_value)),
                    None => iter.next().cloned(),
                };
                match dir {
                    Some(dir) if !dir.is_empty() => {
                        rest.push(OsString::from("--transcripts"));
                        rest.push(dir);
                    }
                    _ => {
                        eprintln!("{BIN}: --transcripts needs a directory");
                        return Err(ExitCode::from(2));
                    }
                }
            }
            other if other.starts_with('-') => {
                eprintln!("{BIN}: rollup has no flag `{other}`; try `{BIN} rollup --help`");
                return Err(ExitCode::from(2));
            }
            _ => rest.push(arg.clone()),
        }
    }
    let given = match flags(&rest) {
        Ok(parsed) => parsed,
        Err(why) => {
            eprintln!("{BIN}: {why}");
            return Err(ExitCode::from(2));
        }
    };
    if let Some(extra) = given.rest.first() {
        eprintln!("{BIN}: rollup takes no argument, not `{extra}`");
        return Err(ExitCode::from(2));
    }
    Ok(RollupArgs {
        progress,
        weeks,
        given,
    })
}

/// Scan the transcripts for tool calls and freeze the closed weeks that can be
/// frozen; the calls to report are returned.
fn scan_and_freeze(
    rollup_path: &std::path::Path,
    transcripts: &[PathBuf],
    freezable: &[civil::Day],
    current: civil::Day,
    progress: Progress,
) -> greenbelay_guard::rollup::Calls {
    use greenbelay_guard::rollup;
    // The scan holds no lock: it is the slow part.
    let mut live = rollup::Calls::new();
    let mut freeze = true;
    match transcript::roots(transcripts) {
        Ok(roots) => {
            use std::io::IsTerminal as _;
            if progress == Progress::Shown && std::io::stderr().is_terminal() {
                eprintln!("{BIN}: counting tool calls in the transcripts...");
            }
            let first = freezable
                .iter()
                .copied()
                .min()
                .map_or(current, |first_week| first_week.min(current));
            match transcript::calls_by_week(&roots, Some(first)) {
                Ok(scanned) => {
                    if scanned.unreadable > 0 {
                        // A file that would not read whole makes every count a
                        // lower bound: show them, store none.
                        eprintln!(
                            "{BIN}: warning: {} transcript file(s) unreadable; calls of closed weeks not stored",
                            scanned.unreadable
                        );
                        freeze = false;
                    }
                    live = scanned
                        .weeks
                        .into_iter()
                        .filter(|(week, _)| *week == current || freezable.contains(week))
                        .collect();
                }
                Err(err) => eprintln!("{BIN}: {}", err.explain()),
            }
        }
        Err(err) => eprintln!(
            "{BIN}: warning: {}; calls come from the frozen weeks only",
            err.explain()
        ),
    }
    if freeze && !freezable.is_empty() {
        if let Err(err) = rollup::freeze_calls(rollup_path, &live, freezable) {
            eprintln!(
                "{BIN}: warning: calls of closed weeks not stored: {}",
                err.why()
            );
        }
    }
    live
}

/// Closed weeks `status` counts, besides the current one.
const SEEN_WEEKS: i64 = 4;

/// Seconds since the Monday `SEEN_WEEKS` weeks before this week's.
fn seen_window(now: u64) -> u64 {
    let today = day_of_seconds(now);
    let start = civil::week_start(today) - 7 * SEEN_WEEKS;
    now.saturating_sub(start as u64 * 86_400)
}

/// The label over `status`'s seen column. The four-week form only when the
/// counts reach back to the start of the oldest of the four closed weeks;
/// otherwise it says where they really start.
fn seen_label(now: u64, covered_since: Option<u64>) -> String {
    let Some(since) = covered_since else {
        return "seen (journal empty)".to_string();
    };
    if since <= now.saturating_sub(seen_window(now)) {
        "seen, last 4 weeks + this week".to_string()
    } else {
        format!("seen since {}", civil::iso(day_of_seconds(since)))
    }
}

/// The civil day a count of Unix seconds falls in.
fn day_of_seconds(seconds: u64) -> civil::Day {
    civil::Day::try_from(seconds / 86_400).unwrap_or(civil::Day::MAX)
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

fn run_status() -> ExitCode {
    let w = ui::id_column(rule_table::RULES);
    let now = unix_now();
    let seen = journal::tally(seen_window(now));
    let counted = journal::path().map(|path| {
        greenbelay_guard::rollup::load(
            &journal::paths(),
            &greenbelay_guard::rollup::path_beside(&path),
        )
    });
    if let Some(counted) = &counted {
        report_rollup_problem(counted.problem.as_ref());
        if let Some(line) = rollup_failed_line(&counted.journal) {
            eprintln!("{line}");
        }
    }
    let since = seen_label(
        now,
        counted
            .as_ref()
            .and_then(greenbelay_guard::rollup::covered_since),
    );
    println!(
        "{:<w$}{:<10}{:<10}  {:<31}  {since}",
        "rule", "ships as", "now", "evidence"
    );
    for r in rule_table::RULES {
        let now = stance::resolve(r);
        println!(
            "{:<w$}{:<10}{:<10}  {:<31}  {}",
            r.id,
            r.default_stance.as_str(),
            now.as_str(),
            format!(
                "{:.1}/1000 measured {}",
                r.evidence.per_1000, r.evidence.measured
            ),
            describe_seen(seen.get(r.id))
        );
    }
    if let Some(p) = journal::path() {
        println!("\njournal: {}", p.display());
    }
    ExitCode::SUCCESS
}

/// One cell of the `seen` column.
///
/// The counts are what happened; the reason is why it did not. A rule whose
/// `confirm` declined a hundred times for `already in a linked worktree` is a
/// rule watching a convention being followed, and that is the sentence that
/// tells a reader whether the rule is precise or merely quiet.
fn describe_seen(seen: Option<&journal::Seen>) -> String {
    let Some(tally) = seen.filter(|t| t.total() > 0 || t.would_fix > 0 || t.fix_failed > 0) else {
        return "-".to_string();
    };
    let mut parts = Vec::new();
    for (n, what) in [
        (tally.fixed, "fixed"),
        (tally.denied, "denied"),
        (tally.advised, "advised"),
        (tally.watched, "watched"),
        (tally.fix_dropped, "fix-dropped"),
        (tally.fix_failed, "fix-failed"),
        (tally.would_fix, "would-fix"),
    ] {
        if n > 0 {
            parts.push(format!("{n} {what}"));
        }
    }
    if tally.unconfirmed > 0 {
        match tally.top_reason() {
            // Records written before the reason was carried say `skipped`,
            // which is not a reason. Show the count and nothing invented.
            Some((why, n)) if why != "skipped" => parts.push(format!(
                "{} unconfirmed ({} \u{d7}{n})",
                tally.unconfirmed,
                why.replace('_', " ")
            )),
            _ => parts.push(format!("{} unconfirmed", tally.unconfirmed)),
        }
    }
    parts.join(", ")
}

fn run_corpus(args: &[OsString]) -> ExitCode {
    let f = match flags(args) {
        Ok(f) => f,
        Err(why) => {
            eprintln!("{BIN}: {why}");
            return ExitCode::from(2);
        }
    };
    match f.rest.first().map(String::as_str) {
        Some("check") | None => {}
        Some(other) => {
            eprintln!("{BIN}: corpus takes `check`, not `{other}`");
            return ExitCode::from(2);
        }
    }
    let mut healthy = true;
    let w = ui::id_column(rule_table::RULES);
    for rule in rule_table::RULES {
        let score = corpus::score_with(rule, Some(greenbelay_process::clear_boundary::stop_judge));
        if score.reviewed == 0 && score.unreviewed == 0 {
            println!("{:<w$}no cases yet", rule.id);
            continue;
        }
        let precision = match score.precision() {
            Some(p) => format!("{:.0}%", p * 100.0),
            None => "unmeasured".to_string(),
        };
        println!(
            "{:<w$}{} reviewed ({} negative), {} unreviewed, precision {precision}",
            rule.id, score.reviewed, score.negatives, score.unreviewed
        );
        for d in &score.disagreements {
            healthy = false;
            // The checkout's file when there is one; outside a checkout the
            // path the binary was built from means nothing on this disk.
            let path = corpus::path_for(rule.id);
            let shown = if path.exists() {
                path.display().to_string()
            } else {
                format!("{}.cases", rule.id)
            };
            match &d.fixture {
                Some(fixture) => println!(
                    "  {}:{} expected {} — {} ({fixture}): {}",
                    shown,
                    d.line,
                    d.expected.as_str(),
                    corpus::escape(&d.command),
                    d.why
                ),
                None => println!(
                    "  {}:{} expected {} — {}: {}",
                    shown,
                    d.line,
                    d.expected.as_str(),
                    corpus::escape(&d.command),
                    d.why
                ),
            }
        }
    }
    if healthy {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn run_graduate(args: &[OsString], promoting: bool) -> ExitCode {
    let f = match flags(args) {
        Ok(f) => f,
        Err(why) => {
            eprintln!("{BIN}: {why}");
            return ExitCode::from(2);
        }
    };
    let Some(id) = f.rest.first() else {
        eprintln!(concat!(greenbelay_guard::bin!(), ": name a rule"));
        return ExitCode::from(2);
    };
    let Some(rule) = rules::by_id(rule_table::RULES, id) else {
        let known: Vec<&str> = rule_table::RULES.iter().map(|r| r.id).collect();
        eprintln!("{BIN}: no rule `{id}` — known: {}", known.join(", "));
        return ExitCode::from(2);
    };
    let to = if promoting {
        let Some(to) = f.to.as_deref().and_then(rules::Stance::parse) else {
            eprintln!(concat!(
                greenbelay_guard::bin!(),
                ": graduate needs --to advise|deny"
            ));
            return ExitCode::from(2);
        };
        to
    } else {
        rules::Stance::Observe
    };

    let verdict = graduate::assess_score(
        rule,
        to,
        &corpus::score_with(rule, Some(greenbelay_process::clear_boundary::stop_judge)),
    );
    for (ok, line) in &verdict.lines {
        println!(
            "  {} {line}",
            if *ok {
                crate::ui::valid_sign()
            } else {
                crate::ui::error_sign()
            }
        );
    }
    if !verdict.allowed && !f.force {
        // The file to append to is the checkout's. An installed copy has no
        // checkout, and naming the path of the machine that built it would
        // send the reader to a directory that exists nowhere near them.
        let where_ = if corpus::checkout_present() {
            corpus::path_for(rule.id).display().to_string()
        } else {
            format!(
                concat!(
                    "crates/greenbelay-guard/tests/corpus/{}.cases   # in a checkout of ",
                    greenbelay_guard::bin!()
                ),
                rule.id
            )
        };
        eprintln!(
            concat!(
                "\nrefusing to move {} to {}: not enough evidence.\n\
             Review its matches first:\n  \
             ",
                greenbelay_guard::bin!(),
                " explain {} --format cases >> {}\n\
             then label each line and re-run. `--force` overrides and is recorded as forced."
            ),
            rule.id,
            to.as_str(),
            rule.id,
            where_
        );
        return ExitCode::from(2);
    }
    match graduate::set(rule, to) {
        Ok(()) => {
            println!(
                "{} is now `{}`{}",
                rule.id,
                to.as_str(),
                if verdict.allowed { "" } else { " (forced)" }
            );
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("{BIN}: could not record the stance: {why}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod migration_mode_tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<OsString> {
        list.iter().map(OsString::from).collect()
    }

    #[test]
    fn each_command_gets_its_migration_mode() {
        assert_eq!(migration_mode(&Sub::Migrate, &[]), MigrationMode::Skip);
        assert_eq!(migration_mode(&Sub::Doctor, &[]), MigrationMode::Skip);
        assert_eq!(migration_mode(&Sub::Hook, &[]), MigrationMode::Zero);
        assert_eq!(migration_mode(&Sub::Status, &[]), MigrationMode::Zero);
        assert_eq!(migration_mode(&Sub::Uninstall, &[]), MigrationMode::Zero);
        for flag in ["--help", "-h", "--version", "--dry-run", "--check"] {
            assert_eq!(
                migration_mode(&Sub::PlanApply, &args(&[flag])),
                MigrationMode::Skip,
                "{flag}"
            );
            assert_eq!(
                migration_mode(&Sub::Install, &args(&["--write", flag])),
                MigrationMode::Skip,
                "{flag}"
            );
        }
    }

    #[test]
    fn install_waits_for_the_lock() {
        assert!(matches!(
            migration_mode(&Sub::Install, &args(&["--write"])),
            MigrationMode::Capped(_)
        ));
    }

    #[test]
    fn the_dumps_table_fits_80_columns() {
        use greenbelay_guard::output_audit::{DumpBucket, DumpClass, DumpOutput, DumpShape};
        let bucket = DumpBucket {
            calls: 12_345,
            result_bytes: 2_000_000_000,
            large: 234,
            large_bytes: 90_000_000,
            long_lines: 23,
            long_lines_bytes: 9_000_000,
            cut_by_read: 12,
            cut_by_read_bytes: 900_000,
            refused: 99,
            ..DumpBucket::default()
        };
        let map: std::collections::BTreeMap<DumpClass, DumpBucket> = DumpShape::ALL
            .into_iter()
            .map(|shape| {
                (
                    DumpClass {
                        shape,
                        output: DumpOutput::Mixed,
                    },
                    bucket.clone(),
                )
            })
            .collect();
        let table = dumps_text("main conversation", &map);
        for line in table.lines() {
            assert!(line.chars().count() <= 80, "{} wide: {line}", line.len());
        }
        assert!(table.contains("window-many (mixed output)"), "{table}");
    }
}

#[cfg(test)]
mod rollup_tests {
    use super::*;
    use greenbelay_guard::rollup;

    #[test]
    fn rule_tool_has_an_entry_for_every_rule_and_assertion() {
        let ids = rule_table::RULES
            .iter()
            .map(|r| r.id)
            .chain(assertions::ASSERTIONS.iter().map(|a| a.id));
        for id in ids {
            assert!(
                rollup::rule_tool(id).is_some(),
                "`{id}` has no entry in rollup::RULE_TOOLS"
            );
        }
        let known: Vec<&str> = rule_table::RULES
            .iter()
            .map(|r| r.id)
            .chain(assertions::ASSERTIONS.iter().map(|a| a.id))
            .collect();
        for id in rollup::mapped_ids() {
            assert!(known.contains(&id), "RULE_TOOLS names `{id}`, no such rule");
        }
    }

    #[test]
    fn a_rule_with_a_bash_replay_maps_to_bash() {
        for rule in rule_table::RULES {
            let replay = backtest::Subject::Rule(rule).replay();
            if replay.why() != "not-shell" {
                assert_eq!(
                    rollup::rule_tool(rule.id),
                    Some(rollup::Tool::Bash),
                    "`{}` replays on Bash",
                    rule.id
                );
            }
        }
    }

    #[test]
    fn a_rollup_row_fits_in_eighty_columns_with_the_real_rule_column() {
        let width = ui::id_column(rule_table::RULES);
        let rule = rollup::RuleReport {
            rule: "screenshot-in-main-session".to_string(),
            denied: 1_234_567,
            advised: 0,
            watched: 0,
            unconfirmed: 0,
            fixed: 0,
            would_fix: 0,
            fix_dropped: 0,
            fix_failed: 0,
            tool: rollup::Tool::Bash,
            calls: Some(12_345_678),
            replay: "exact".to_string(),
            checks: Default::default(),
        };
        let report = rollup::Report {
            covered_since: Some(0),
            weeks: vec![rollup::WeekReport {
                week: 19_674,
                partial: true,
                rules: vec![rule],
            }],
        };
        for line in report.to_text(width).lines() {
            assert!(line.chars().count() <= 80, "`{line}` is wider than 80");
        }
    }

    #[test]
    fn the_status_label_switches_only_when_coverage_allows() {
        // Wednesday 2023-11-15; the oldest closed week of four starts Monday
        // 2023-10-16.
        let now = 1_700_000_000 + 86_400;
        let window_start = 19_646u64 * 86_400;
        assert_eq!(
            seen_label(now, Some(window_start)),
            "seen, last 4 weeks + this week"
        );
        assert_eq!(
            seen_label(now, Some(window_start - 5)),
            "seen, last 4 weeks + this week"
        );
        assert_eq!(
            seen_label(now, Some(window_start + 1)),
            "seen since 2023-10-16"
        );
        assert_eq!(seen_label(now, None), "seen (journal empty)");
    }
}

#[cfg(test)]
mod open_choice_tests {
    use super::*;

    struct Failing(std::io::ErrorKind);

    impl std::io::Write for Failing {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(self.0.into())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Err(self.0.into())
        }
    }

    #[test]
    fn open_choice_stands_on_success_and_a_closed_pipe_and_fails_otherwise() {
        let mut written = Vec::new();
        let ok = open_choice(&mut written, "{\"open\":\"terms\"}");
        assert_eq!(written, b"{\"open\":\"terms\"}\n");
        let pipe = open_choice(&mut Failing(std::io::ErrorKind::BrokenPipe), "x");
        let other = open_choice(&mut Failing(std::io::ErrorKind::PermissionDenied), "x");
        assert!(ok.is_ok() && pipe.is_ok(), "{ok:?} {pipe:?}");
        assert_eq!(
            other.map_err(|e| e.kind()),
            Err(std::io::ErrorKind::PermissionDenied)
        );
    }
}
