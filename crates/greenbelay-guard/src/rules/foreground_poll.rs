//! `foreground-poll` — a wait that the tool's own clock will cut short.
//!
//! The Bash tool kills a foreground command at its timeout — ten minutes by
//! default — and reports nothing but the kill. A polling loop (`until … do
//! sleep 30; done`, `gh run watch`) written to outlast a CI run is exactly
//! the shape that runs into it: the loop pays the whole wait, is killed one
//! poll short of the answer, and the model starts another. Measured over
//! forty-two sessions: 552 polling loops, 265 of them in the foreground, 96
//! commands killed at the ten-minute cap — sixteen hours of waiting for a
//! kill.
//!
//! The remedy reads the loop's target from its text and names the verb that
//! owns that wait (`greengate ci wait`, `relais wait run`, …); a loop over a
//! Claude task's output file is told the completion notice arrives on its own,
//! and an ownerless wait keeps the background advice. It names; it does not
//! rewrite the command.
//!
//! The failure is quiet in the sense that matters: nothing in the kill says
//! "this should have run in the background", so no correcting loop forms.
//! For a wait no verb owns, the remedy costs nothing — the same loop with
//! `run_in_background: true` delivers one notification when it exits, and the
//! tool's clock stops applying.
//!
//! ## `confirm` reads the flag, not the world
//!
//! `examine` sees only the command text; whether the call runs in the
//! background is a sibling field of the payload. `confirm` reads it from the
//! [`Context`] and stays silent for a loop that is already detached. The
//! backtester never runs `confirm`, so a replayed rate counts background
//! loops too — an overcount, documented here rather than hidden.

use crate::rules::{Confirmed, Context, Evidence, Examine, Finding, Rule, Stance, Trend};
use crate::shell::{Parsed, Simple};

pub const RULE: Rule = Rule {
    id: "foreground-poll",
    prevents:
        "A wait outlasting the tool's own timeout, which kills it and reports nothing but the kill",
    irreversible: false,
    // Advises from the start: it refuses nothing, and the failure it names
    // is a ten-minute wait that ends in a kill nobody explains.
    default_stance: Stance::Advise,
    max_stance: Stance::Deny,
    evidence: Evidence {
        per_1000: 13.6,
        measured: "2026-09-05",
        trend: Trend::Flat(8),
    },
    examine: Examine::Legacy(examine),
    confirm: Some(confirm),
    rewrite: crate::rules::Rewrite::None,
};

/// Shell loop keywords that open a polling loop.
const LOOPS: &[&str] = &["until", "while", "for"];

fn is_sleep(cmd: &Simple) -> bool {
    // `do sleep 30` lexes as a clause whose first word is `do`; a bare
    // `sleep 30` is its own clause.
    let mut words = cmd
        .words
        .iter()
        .filter(|w| !w.quoted)
        .map(|w| w.text.as_str());
    match words.next() {
        Some("sleep") => true,
        Some("do") => words.next() == Some("sleep"),
        _ => false,
    }
}

fn examine(parsed: &Parsed) -> Option<Finding> {
    // Indexed over ALL clauses so `head` and the `skip`s below stay true to
    // what ran; an unreadable clause is simply never the head of a loop we
    // claim to have understood.
    let clauses = parsed.clauses();
    // `gh run watch` polls on its own, for as long as the run takes.
    for cmd in parsed.judgeable() {
        if cmd.program() == Some("gh")
            && cmd.subcommand() == Some("run")
            && cmd.operands().get(1).is_some_and(|w| w.text == "watch")
        {
            let raw = cmd
                .words
                .iter()
                .map(|w| w.raw.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            return Some(finding(cmd.at, cmd.end, target(&raw)));
        }
    }
    let head = clauses
        .iter()
        .position(|c| c.opaque.is_none() && c.program().is_some_and(|p| LOOPS.contains(&p)))?;
    // The loop body must actually sleep: `for f in *; do echo $f; done` is
    // not a wait, it is a loop.
    let sleep = clauses.iter().skip(head + 1).find(|c| is_sleep(c))?;
    let end = clauses
        .iter()
        .skip(head + 1)
        .find(|c| {
            c.words
                .first()
                .is_some_and(|w| !w.quoted && w.text == "done")
        })
        .map(|c| c.end)
        .unwrap_or(sleep.end);
    // The target is read from the loop alone, not from commands around it.
    let raw = clauses[head..]
        .iter()
        .take_while(|c| c.at < end)
        .flat_map(|c| c.words.iter().map(|w| w.raw.as_str()))
        .collect::<Vec<_>>()
        .join(" ");
    let mut found = target(&raw);
    // t01: a task's output path is often a variable set before the loop
    // (`F=…/tasks/x.output; for …`), so that one target reads the whole command.
    if found == Target::Other && assigns_task_output(clauses, &raw) {
        found = Target::TaskOutput;
    }
    Some(finding(clauses[head].at, end, found))
}

/// The name the command gave the run tool, which its remedy repeats.
#[derive(Debug, Clone, Copy, PartialEq)]
enum RunCli {
    Greenlift,
    Relais,
}

impl RunCli {
    fn name(self) -> &'static str {
        match self {
            RunCli::Greenlift => "greenlift",
            RunCli::Relais => "relais",
        }
    }

    /// The first name, greenlift before relais, whose `<name> <verb>` appears
    /// in `raw` for one of `verbs`.
    fn calling(raw: &str, verbs: &[&str]) -> Option<RunCli> {
        [RunCli::Greenlift, RunCli::Relais].into_iter().find(|cli| {
            verbs
                .iter()
                .any(|verb| raw.contains(&format!("{} {verb}", cli.name())))
        })
    }
}

/// What a wait loop waits on, read from its text (t01's order: the first
/// match wins). `Other` keeps the background advice.
#[derive(Debug, PartialEq)]
enum Target {
    Programme(RunCli),
    Slot,
    Land,
    Pr(Option<String>),
    CiRun(Option<String>),
    CiSha,
    RelaisRun(RunCli, Option<String>),
    TaskOutput,
    Other,
}

/// The word after `after` in `raw`, when it is a plain number.
fn number_after(raw: &str, after: &[&str]) -> Option<String> {
    let mut it = raw.split_whitespace();
    while let Some(w) = it.next() {
        if after.contains(&w) {
            let n = it.next()?.trim_matches(['"', '\'']);
            return n.chars().all(|c| c.is_ascii_digit()).then(|| n.to_string());
        }
    }
    None
}

/// `$NAME` or `${NAME}` in `text`, not the prefix of a longer name.
fn uses_variable(text: &str, name: &str) -> bool {
    if text.contains(&format!("${{{name}}}")) {
        return true;
    }
    let needle = format!("${name}");
    text.match_indices(&needle).any(|(i, _)| {
        !text[i + needle.len()..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

/// True when the loop uses `$NAME` / `${NAME}` and the command assigns `NAME=`
/// a value holding `/tasks/…​.output` (`F=…/tasks/x.output; for … "$F"`).
fn assigns_task_output(clauses: &[Simple], loop_raw: &str) -> bool {
    let whole = parsed_raw(clauses);
    whole.split_whitespace().any(|w| {
        let Some((name, value)) = w.split_once('=') else {
            return false;
        };
        !name.is_empty()
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && value.contains("/tasks/")
            && value.contains(".output")
            && uses_variable(loop_raw, name)
    })
}

fn parsed_raw(clauses: &[Simple]) -> String {
    clauses
        .iter()
        .flat_map(|c| c.words.iter().map(|w| w.raw.as_str()))
        .collect::<Vec<_>>()
        .join(" ")
}

fn target(raw: &str) -> Target {
    let has = |s: &str| raw.contains(s);
    if let Some(cli) = RunCli::calling(raw, &["programme"]) {
        Target::Programme(cli)
    } else if has("greengate slot") || has("amont slot") {
        Target::Slot
    } else if has("greengate land") || has("amont land") {
        Target::Land
    } else if has("gh pr checks") || has("gh pr view") {
        Target::Pr(number_after(raw, &["checks", "view"]))
    } else if has("gh run") {
        Target::CiRun(number_after(raw, &["view", "watch"]))
    } else if let Some(i) = raw.find("/actions/runs/") {
        let id: String = raw[i + 14..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        Target::CiRun((!id.is_empty()).then_some(id))
    } else if has("/commits/") && (has("/status") || has("/statuses")) {
        Target::CiSha
    } else if let Some(cli) = RunCli::calling(raw, &["status", "events"]) {
        Target::RelaisRun(
            cli,
            raw.split_whitespace()
                .map(|w| w.trim_matches(['"', '\'', ';']))
                .find(|w| w.starts_with("run-"))
                .map(str::to_string),
        )
    } else if has("/tasks/") && has(".output") {
        Target::TaskOutput
    } else {
        Target::Other
    }
}

const BACKGROUND: &str = "Run the same wait with `run_in_background: true` (one notification when \
     it exits, no clock), or use the harness's own completion notice for work \
     it started. Keep a foreground command well inside the timeout.";

fn remedy(target: &Target) -> String {
    let arg = |o: &Option<String>, d: &str| o.clone().unwrap_or_else(|| d.to_string());
    // `exits` is the wait contract (ADR-0119), or the exception it states for land and slot.
    let verb = |v: String, what: &str, exits: &str| {
        format!(
            "Wait on {what} with its bounded verb, not a loop: `{v}` ({exits}). Set the Bash \
             `timeout` to 600000. For a wait this verb does not cover: {BACKGROUND}"
        )
    };
    const CONTRACT: &str =
        "cap 540 s; exit 0 ok, 10 red, 11 blocked, 75 still pending: run the `rerun:` line it prints";
    match target {
        Target::TaskOutput => "A Claude background task's completion notice arrives on its own: \
             end the turn or do other work, and read the output file after the notice. \
             Do not loop on its `.output` file."
            .to_string(),
        Target::Pr(n) => verb(
            format!("greengate ci wait --pr {}", arg(n, "<pr>")),
            "a pull request's checks",
            CONTRACT,
        ),
        Target::CiRun(n) => verb(
            format!("greengate ci wait --run {}", arg(n, "<run-id>")),
            "a CI run (greengate 6.22 or newer)",
            CONTRACT,
        ),
        Target::CiSha => verb(
            "greengate ci wait --sha <sha>".to_string(),
            "a commit's CI status (greengate 6.22 or newer)",
            CONTRACT,
        ),
        Target::RelaisRun(cli, id) => verb(
            format!("{} wait run {}", cli.name(), arg(id, "<run-id>")),
            match cli {
                RunCli::Greenlift => "a greenlift run",
                // Every greenlift has the verb; only relais needs a floor.
                RunCli::Relais => "a relais run (relais 0.115 or newer)",
            },
            CONTRACT,
        ),
        Target::Programme(cli) => verb(
            format!("{} programme wait <ticket>", cli.name()),
            "a programme ticket",
            CONTRACT,
        ),
        Target::Land => verb(
            "greengate land --wait <receipt>".to_string(),
            "a land receipt",
            "exit 75 at its cap: run the `rerun:` line it prints",
        ),
        Target::Slot => verb(
            "greengate slot run --wait S -- <cmd>".to_string(),
            "a host slot",
            "exit 75 when the queue cap passes: run the `rerun:` line it prints; otherwise the command's own exit",
        ),
        Target::Other => BACKGROUND.to_string(),
    }
}

fn finding(at: usize, end: usize, target: Target) -> Finding {
    Finding {
        reason: "the Bash tool kills a foreground command at its timeout (ten minutes by \
                 default) and reports only the kill; a polling loop or `gh run watch` \
                 written to outlast a CI run pays the whole wait and is cut off one poll \
                 short of the answer — measured: 96 commands killed at the cap."
            .to_string(),
        remedy: remedy(&target),
        span: at..end,
    }
}

/// Seconds a `sleep` word means: `30`, `0.5`, `2m`.
fn seconds(t: &str) -> Option<u64> {
    let (body, unit) = match t.chars().last() {
        Some(u @ ('s' | 'm' | 'h' | 'd')) => (&t[..t.len() - 1], u),
        _ => (t, 's'),
    };
    let n: f64 = body.parse().ok()?;
    let mult = match unit {
        'm' => 60.0,
        'h' => 3600.0,
        'd' => 86400.0,
        _ => 1.0,
    };
    Some((n * mult).ceil() as u64)
}

/// The longest the loop can run on its own terms, in seconds, or `None`
/// when nothing bounds it (`while true`, `until <condition>` with no
/// counter, `gh run watch`).
///
/// Read from the raw text: `$(seq 1 36)` is a substitution the lexer blanks
/// in `text`, and the count is exactly what is wanted here.
pub fn budget(parsed: &Parsed) -> Option<u64> {
    let clauses = parsed.clauses();
    let raw: String = clauses
        .iter()
        .flat_map(|c| c.words.iter().map(|w| w.raw.as_str()))
        .collect::<Vec<_>>()
        .join(" ");
    // A deadline in seconds beats a counter: `end=$((SECONDS+540))`.
    if let Some(i) = raw.find("SECONDS+") {
        let digits: String = raw[i + 8..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if let Ok(n) = digits.parse::<u64>() {
            return Some(n);
        }
    }
    if let Some(i) = raw.find("--timeout=") {
        let t: String = raw[i + 10..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '.')
            .collect();
        if let Some(n) = seconds(&t) {
            return Some(n);
        }
    }
    let sleep = clauses.iter().find(|c| is_sleep(c)).and_then(|c| {
        c.words
            .iter()
            .filter(|w| !w.quoted)
            .map(|w| w.text.as_str())
            .skip_while(|t| *t != "sleep")
            .nth(1)
            .and_then(seconds)
    })?;
    let iterations = count(&raw)?;
    Some(iterations.saturating_mul(sleep))
}

/// How many times the loop can go round: `seq 1 36`, `seq 40`, `{1..20}`,
/// `-lt 40`, `-ge 16`, `-le 30`.
fn count(raw: &str) -> Option<u64> {
    let mut words = raw.split_whitespace().peekable();
    while let Some(w) = words.next() {
        let number = |s: &str| s.trim_end_matches([')', ']', ';']).parse::<u64>().ok();
        match w.trim_start_matches("$(") {
            "seq" => {
                let a = words.next().and_then(number)?;
                return match words.peek().and_then(|b| number(b)) {
                    Some(b) => Some(b.saturating_sub(a) + 1),
                    None => Some(a),
                };
            }
            "-lt" | "-le" | "-ge" | "-gt" => {
                let n = words.next().and_then(number)?;
                return Some(if w == "-le" || w == "-gt" { n + 1 } else { n });
            }
            t if t.starts_with('{') && t.contains("..") => {
                let inner = t.trim_matches(['{', '}']);
                let (a, b) = inner.split_once("..")?;
                return Some(b.parse::<u64>().ok()?.saturating_sub(a.parse().ok()?) + 1);
            }
            _ => {}
        }
    }
    None
}

fn confirm(ctx: &Context, _f: &Finding) -> Confirmed {
    if ctx.background {
        return Confirmed::No("the call already runs in the background");
    }
    match budget(ctx.parsed) {
        Some(secs) if secs * 1000 <= ctx.timeout_ms() => {
            Confirmed::No("the loop's own budget fits inside the call's timeout")
        }
        _ => Confirmed::Yes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::lex;

    fn fires(command: &str) -> bool {
        examine(&lex(command)).is_some()
    }

    #[test]
    fn a_polling_loop_has_the_shape() {
        assert!(fires(
            "until [ \"$(gh pr checks 247 2>/dev/null | grep -c pending)\" = \"0\" ]; do sleep 30; done; echo done"
        ));
        assert!(fires("while true; do sleep 5; done"));
        assert!(fires(
            "for i in $(seq 1 18); do n=$(gh pr checks 247 | grep -c pending); if [ \"$n\" = \"0\" ]; then break; fi; sleep 30; done"
        ));
        assert!(fires(
            "cd /repo && until grep -q '^exit=' push.log; do sleep 10; done; tail -3 push.log"
        ));
    }

    #[test]
    fn gh_run_watch_is_a_poll_too() {
        assert!(fires("gh run watch 33107191361 --exit-status"));
        assert!(fires(
            "cd ~/x && gh run watch 1 > /dev/null 2>&1; gh run view 1 --json conclusion"
        ));
    }

    #[test]
    fn a_loop_that_does_not_sleep_is_a_loop() {
        assert!(!fires("for f in a b c; do echo $f; done"));
        assert!(!fires("for w in x y; do kubectl get workflow $w; done"));
    }

    #[test]
    fn a_single_sleep_is_not_a_poll() {
        assert!(!fires("sleep 2; gh pr checks 229"));
        assert!(!fires("sleep 20 && gh run list --limit 1"));
    }

    #[test]
    fn a_background_call_is_not_confirmed() {
        let parsed = lex("while true; do sleep 5; done");
        let f = examine(&parsed).expect("fires");
        let ctx = Context {
            platform: None,
            cwd: std::path::Path::new("/"),
            parsed: &parsed,
            background: true,
            timeout_ms: None,
            tool_use_id: "",
            transcript: None,
            agent_transcript: crate::rules::AgentTranscript::Main,
            command: "",
            output: None,
            session: "",
            failed: false,
        };
        assert!(matches!(confirm(&ctx, &f), Confirmed::No(_)));
        let ctx = Context {
            background: false,
            timeout_ms: None,
            ..ctx
        };
        assert!(matches!(confirm(&ctx, &f), Confirmed::Yes));
    }

    #[test]
    fn a_loop_that_fits_its_timeout_is_not_confirmed() {
        let src =
            "for i in $(seq 1 6); do gh pr checks 1 | grep -q pending || break; sleep 10; done";
        let parsed = lex(src);
        assert_eq!(budget(&parsed), Some(60));
        let f = examine(&parsed).expect("fires");
        let ctx = Context {
            platform: None,
            cwd: std::path::Path::new("/"),
            parsed: &parsed,
            background: false,
            timeout_ms: None,
            tool_use_id: "",
            transcript: None,
            agent_transcript: crate::rules::AgentTranscript::Main,
            command: "",
            output: None,
            session: "",
            failed: false,
        };
        assert!(matches!(confirm(&ctx, &f), Confirmed::No(_)));
        // Thirty-six rounds of fifteen seconds is nine minutes: over the
        // default two, under an explicit ten.
        let parsed = lex("for i in $(seq 1 36); do sleep 15; done");
        assert_eq!(budget(&parsed), Some(540));
        let f = examine(&parsed).unwrap();
        let ctx = Context {
            parsed: &parsed,
            ..ctx
        };
        assert!(matches!(confirm(&ctx, &f), Confirmed::Yes));
        let ctx = Context {
            timeout_ms: Some(600_000),
            ..ctx
        };
        assert!(matches!(confirm(&ctx, &f), Confirmed::No(_)));
    }

    #[test]
    fn the_budget_reads_counters_deadlines_and_nothing() {
        assert_eq!(
            budget(&lex(
                "i=0; until [ $i -ge 16 ]; do sleep 30; i=$((i+1)); done"
            )),
            Some(480)
        );
        assert_eq!(
            budget(&lex("while [ $i -lt 40 ]; do sleep 20; done")),
            Some(800)
        );
        // `{1..20}` is grouping to the lexer and never reaches a word; the
        // loop reads as unbounded, which errs toward speaking.
        assert_eq!(budget(&lex("for i in {1..20}; do sleep 5; done")), None);
        assert_eq!(
            budget(&lex("end=$((SECONDS+540)); until x; do sleep 5; done")),
            Some(540)
        );
        assert_eq!(
            budget(&lex(
                "kubectl wait --for=condition=Ready pod/x --timeout=180s"
            )),
            Some(180)
        );
        assert_eq!(budget(&lex("while true; do sleep 5; done")), None);
        assert_eq!(
            budget(&lex("until grep -q done f; do sleep 30; done")),
            None
        );
        assert_eq!(budget(&lex("gh run watch 1 --exit-status")), None);
    }

    fn remedy_of(command: &str) -> String {
        examine(&lex(command)).expect("fires").remedy
    }

    #[test]
    fn a_task_output_loop_is_answered_by_the_completion_notice() {
        let r = remedy_of(
            "F=/tmp/claude/tasks/b349chwg5.output; for i in $(seq 1 16); do grep -q 'rc=' \"$F\" && break; sleep 30; done; tail -c 1500 \"$F\"",
        );
        assert!(r.contains("completion notice arrives on its own"), "{r}");
        assert!(!r.contains("run_in_background"), "{r}");
    }

    #[test]
    fn each_run_and_programme_wait_names_the_spelling_the_command_used() {
        for (cmd, want) in [
            (
                "until greenlift status run-662cf913e8538-f761 | grep -q accepted; do sleep 60; done",
                "Wait on a greenlift run with its bounded verb, not a loop: `greenlift wait run run-662cf913e8538-f761`",
            ),
            (
                "until greenlift events run-1 | grep -q accepted; do sleep 60; done",
                "Wait on a greenlift run with its bounded verb, not a loop: `greenlift wait run run-1`",
            ),
            (
                "until relais events run-1 | grep -q accepted; do sleep 60; done",
                "Wait on a relais run (relais 0.115 or newer) with its bounded verb, not a loop: `relais wait run run-1`",
            ),
            (
                "until greenlift programme status x | grep -q done; do sleep 30; done",
                "`greenlift programme wait <ticket>`",
            ),
            (
                "until relais programme status x | grep -q done; do sleep 30; done",
                "`relais programme wait <ticket>`",
            ),
            (
                "until relais status run-1 || greenlift status run-1; do sleep 30; done",
                "`greenlift wait run run-1`",
            ),
        ] {
            let r = remedy_of(cmd);
            assert!(r.contains(want), "{cmd}: {r}");
        }
        let r = remedy_of("until greenlift status run-1 | grep -q ok; do sleep 60; done");
        assert!(!r.contains("0.115") && !r.contains("relais"), "{r}");
    }

    #[test]
    fn a_pr_checks_loop_names_ci_wait_with_the_number() {
        let r = remedy_of(
            "end=$((SECONDS+520)); until ! gh pr checks 1129 --repo fredericrous/relais | grep -qE 'pending|queued|in_progress' || [ $SECONDS -ge $end ]; do sleep 30; done",
        );
        assert!(r.contains("greengate ci wait --pr 1129"), "{r}");
    }

    #[test]
    fn each_target_names_its_verb() {
        let cases = [
            (
                "gh run watch 33107191361 --exit-status",
                "ci wait --run 33107191361",
            ),
            (
                "until curl -s https://git.example/api/v1/repos/o/r/commits/abc123/status | grep -q success; do sleep 30; done",
                "ci wait --sha",
            ),
            (
                "until relais status run-662cf913e8538-f761 | grep -q accepted; do sleep 60; done",
                "relais wait run run-662cf913e8538-f761",
            ),
            (
                "until relais programme status x | grep -q done; do sleep 30; done",
                "relais programme wait",
            ),
            (
                "until greengate land --status r1 | grep -q landed; do sleep 5; done",
                "greengate land --wait",
            ),
            (
                "until greengate slot status | grep -q free; do sleep 5; done",
                "greengate slot run --wait",
            ),
        ];
        for (cmd, want) in cases {
            let r = remedy_of(cmd);
            assert!(r.contains(want), "{cmd}: {r}");
        }
        // The shared contract, and the two exceptions the ADR states.
        let r = remedy_of("until relais status run-1 | grep -q accepted; do sleep 60; done");
        assert!(
            r.contains("75 still pending") && r.contains("11 blocked"),
            "{r}"
        );
        let r = remedy_of("until greengate land --status r1 | grep -q landed; do sleep 5; done");
        assert!(
            r.contains("exit 75 at its cap") && !r.contains("10 red"),
            "{r}"
        );
        let r = remedy_of("until greengate slot status | grep -q free; do sleep 5; done");
        assert!(
            r.contains("the command's own exit") && !r.contains("10 red"),
            "{r}"
        );
    }

    #[test]
    fn the_target_is_read_from_the_loop_alone() {
        let r = remedy_of(
            "gh pr checks 229; until curl -sf http://localhost:3000/health; do sleep 5; done",
        );
        assert!(r.starts_with("Run the same wait"), "{r}");
        let r = remedy_of(
            "until curl -s https://git.example/api/v1/repos/o/r/actions/runs/77/jobs | grep -q done; do sleep 30; done",
        );
        assert!(r.contains("ci wait --run 77"), "{r}");
    }

    #[test]
    fn a_task_path_elsewhere_in_the_command_is_not_the_loops_target() {
        let r = remedy_of("tail /tmp/claude/tasks/a.output; until curl -sf $URL; do sleep 5; done");
        assert!(r.starts_with("Run the same wait"), "{r}");
    }

    #[test]
    fn the_task_variable_must_be_the_one_the_loop_uses() {
        for loop_uses in ["$URL", "\"$FILE\""] {
            let r = remedy_of(&format!(
                "F=/tmp/claude/tasks/a.output; until curl -sf {loop_uses}; do sleep 5; done"
            ));
            assert!(r.starts_with("Run the same wait"), "{r}");
        }
        let r =
            remedy_of("F=/tmp/claude/tasks/a.output; until grep -q rc= \"${F}\"; do sleep 5; done");
        assert!(r.contains("completion notice"), "{r}");
    }

    #[test]
    fn an_ownerless_wait_keeps_the_background_advice() {
        let r = remedy_of("until curl -sf http://localhost:3000/health; do sleep 5; done");
        assert!(
            r.starts_with("Run the same wait with `run_in_background: true`"),
            "{r}"
        );
    }

    #[test]
    fn the_span_covers_the_loop() {
        let src = "git fetch -q; until [ -f done ]; do sleep 1; done; echo ok";
        let f = examine(&lex(src)).expect("fires");
        // A clause's end includes the separator that closes it.
        assert_eq!(
            src[f.span.clone()].trim().trim_end_matches(';'),
            "until [ -f done ]; do sleep 1; done"
        );
    }
}
