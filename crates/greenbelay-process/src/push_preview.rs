//! `push-preview` — a push that would publish interface changes no approved
//! preview covers (ADR-0028, `work.preview-unless-planned-evidence`).
//!
//! ```sh
//! git push -u origin feat/settings-toggle   # app/routes/settings.tsx changed
//! ```
//!
//! Interface regressions kept reaching pull requests and deployed sites after
//! the agent had checked its own screen in a browser. The person's eyes are
//! the check that does not share the agent's blind spots, and localhost is
//! where rejecting a screen costs one sentence instead of a fix pull request
//! and a release. So a UI-changing commit is published only after the person
//! approved THAT commit — registered with `amont-agent preview register` and
//! answered on a marked question (see `crate::preview`).
//!
//! ## Where it speaks
//!
//! `examine` fires on the shape of a push. `confirm` resolves what the push
//! would publish (`greenbelay_guard::push_target`, a documented subset), and fires only
//! when all hold: the repository has a user interface (a `dev` script, or
//! `git config greenbelay.push-preview.ui true`), a pushed branch carries a
//! file under `app/`, `src/`, `web/` or a `.tsx/.jsx/.css/.html` whose
//! nearest `package.json` looks like an interface and whose diff is not
//! comments only (`crate::preview`; tests and test-tool configs never
//! count: `*.test.*`, `*.spec.*`, `__tests__/`, `__fixtures__/`, `*.fixture.*`, and an unrendered file
//! under `e2e/`, `tests/`, `test/` or named `vitest.*`, `jest.*`,
//! `playwright.*`, `cypress.*`; nor do design documents: `*.dc.html` and
//! `docs/mockups/`, a fixed path, not the `greenbelay.preview.mockups` key), the plan the branch landed does not
//! declare the preview's evidence (an approved `## Preview` section whose
//! first line is `evidence:`; never for a picked mockup), and that commit
//! has no approval. A push this guard cannot read is journalled with
//! its shape and passes — except under `deny`, where it is held so that
//! `--all` is not the way around the gate.
//!
//! The rule runs BEFORE the command, so it speaks of what the push would do.
//! Whether a push actually published anything is `push-published`'s record.

use crate::preview::Needs;
use greenbelay_guard::rules::{
    Confirmed, Context, Evidence, Examine, Finding, Rule, Stance, Trend,
};
use greenbelay_guard::shell::Parsed;

pub const RULE: Rule = Rule {
    id: "push-preview",
    prevents: "A push that publishes interface changes no approved preview covers",
    irreversible: false,
    // Advises from the start, `confirm`-backed like `push-preflight`, and
    // under review: the soak decides between deny, advise, or retiring the
    // gate while keeping the verification loop (ADR-0023, carried forward
    // by ADR-0028).
    default_stance: Stance::Advise,
    max_stance: Stance::Deny,
    evidence: Evidence {
        per_1000: 0.0,
        measured: "2026-09-28",
        trend: Trend::Rare,
    },
    examine: Examine::Legacy(examine),
    confirm: Some(confirm),
    rewrite: greenbelay_guard::rules::Rewrite::None,
};

fn examine(parsed: &Parsed) -> Option<Finding> {
    let cmd = greenbelay_guard::push_target::find(parsed)?;
    if cmd.is_dry_run() || cmd.has_short('n') {
        return None;
    }
    // A push to the default branch is amont's `branch-protect` refusal
    // before any preview could matter, and an ordinary shape this rule must
    // stay silent on.
    if cmd
        .operands()
        .iter()
        .skip(2)
        .any(|w| to_default_branch(&w.text))
    {
        return None;
    }
    Some(Finding {
        reason: "This push would publish interface changes that no approved preview covers."
            .to_string(),
        remedy: concat!("Verify the final commit in a real browser, serve the clean worktree, then run \
                 `", greenbelay_guard::bin!(), " preview register --url <url> --guide <guide.md outside the worktree>` \
                 in the foreground as the last command of its line (see `", greenbelay_guard::bin!(), " preview --help` for the guide's \
                 sections), open the app at the first step's state and the rendered page, and, in the same turn, ask \
                 the marked question starting with its `question_prefix` (`[preview <id>] <label>`, options exactly \
                 Approve / Request changes / Hold). \
                 Push after the person approves. A push shape this guard cannot read is held under deny: \
                 push the branch explicitly (`git push <remote> <branch>`).")
            .to_string(),
        span: cmd.at..cmd.end,
    })
}

fn to_default_branch(refspec: &str) -> bool {
    let dst = refspec.rsplit(':').next().unwrap_or(refspec);
    let dst = dst.strip_prefix('+').unwrap_or(dst);
    let dst = dst.strip_prefix("refs/heads/").unwrap_or(dst);
    matches!(dst, "main" | "master")
}

/// How many trailing characters of a cause the journal keeps.
const CAUSE_TAIL: usize = 150;

/// The journal's cause excerpt: `cause` with its whitespace collapsed to one
/// line, and when longer than [`CAUSE_TAIL`] characters, its last
/// `CAUSE_TAIL` behind `…`. The tail keeps the words that tell a map-read miss
/// apart (`or git timed out`), which the journal's 200-character cap would cut
/// from the end (t49). Characters, never bytes: a cut never splits one.
fn journal_tail(cause: &str) -> String {
    let collapsed = cause.split_whitespace().collect::<Vec<_>>().join(" ");
    let length = collapsed.chars().count();
    if length <= CAUSE_TAIL {
        collapsed
    } else {
        let tail: String = collapsed.chars().skip(length - CAUSE_TAIL).collect();
        format!("…{tail}")
    }
}

/// What an unapproved push is confirmed as. `floor` is the hold a picked
/// mockup carries. Without a programme cause the push is held at `floor` or
/// advised. With one, the journal excerpt says why; the stance, reason and
/// remedy are the same as without it, the reason being the finding's own and
/// `remedy: None` keeping the finding's (t49).
fn unapproved(floor: Option<Stance>, cause: Option<&str>, reason: &str) -> Confirmed {
    match (floor, cause) {
        (Some(floor), None) => Confirmed::YesAt(floor),
        (None, None) => Confirmed::Yes,
        (floor, Some(cause)) => Confirmed::YesSaying {
            floor,
            ceiling: None,
            reason: reason.to_string(),
            excerpt: format!("cause: {}", journal_tail(cause)),
            remedy: None,
        },
    }
}

fn confirm(ctx: &Context, finding: &Finding) -> Confirmed {
    let Some(cmd) = greenbelay_guard::push_target::find(ctx.parsed) else {
        return Confirmed::No("the push could not be read a second time");
    };
    let stance = greenbelay_guard::stance::resolve(&RULE);
    let refused = greenbelay_guard::push_target::refusal_of(ctx, cmd);
    let confirmed = confirm_needs(ctx, cmd, stance, finding);
    greenbelay_guard::push_target::lead_with_refusal(confirmed, refused.as_ref(), &finding.reason)
}

fn confirm_needs(
    context: &Context,
    cmd: &greenbelay_guard::shell::Simple,
    stance: Stance,
    finding: &Finding,
) -> Confirmed {
    match crate::preview::needs_preview(context, cmd, stance) {
        // A commit that carries a picked mockup is held, not advised: in PR
        // #302 the advice was read and the push went out anyway (decided
        // 2026-09-29, plan mockup-fidelity-checks).
        Ok(Needs::Unapproved { mockup, cause }) => unapproved(
            mockup.then_some(Stance::Deny),
            cause.as_deref(),
            &finding.reason,
        ),
        // A drive's branch with no ticket plan: the plan is the fix, and the
        // person-approval remedy, which a drive cannot follow, is not printed
        // (t33: greenrack f22 held on it).
        Ok(Needs::TicketPlan {
            mockup,
            excerpt,
            reason,
            fix,
        }) => Confirmed::YesSaying {
            floor: mockup.then_some(Stance::Deny),
            ceiling: None,
            reason,
            excerpt,
            remedy: Some(fix),
        },
        // Held for not being read, and said so: "no approved preview
        // covers" sent a session after an approval it did not need.
        Ok(Needs::Unreadable(shape)) => Confirmed::YesSaying {
            floor: None,
            ceiling: None,
            reason: format!("This push cannot be read, so under deny it is held: {shape}."),
            excerpt: format!("unreadable: {shape}"),
            // Not the preview steps: nothing here is known to need one.
            remedy: Some(
                "Push a branch or an existing tag by name, in its own command \
                 (`git push <remote> <ref>`); this guard then reads what it publishes. \
                 A tag needs no preview."
                    .to_string(),
            ),
        },
        Err(why) => Confirmed::No(why),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use greenbelay_guard::shell::lex;

    fn fires(command: &str) -> bool {
        examine(&lex(command)).is_some()
    }

    #[test]
    fn a_cause_is_journalled_on_one_line_keeping_its_tail() {
        assert_eq!(
            journal_tail("a  cause\n on  two lines"),
            "a cause on two lines"
        );
        let long = format!("{} or git timed out", "x ".repeat(200));
        let tail = journal_tail(&long);
        assert!(tail.starts_with('…'), "{tail}");
        assert!(tail.ends_with("or git timed out"), "{tail}");
        assert_eq!(tail.chars().count(), CAUSE_TAIL + 1);
        // Multi-byte text is cut on a character boundary, never inside one.
        let accents = "é".repeat(300);
        assert_eq!(journal_tail(&accents).chars().count(), CAUSE_TAIL + 1);
    }

    #[test]
    fn an_unapproved_push_keeps_its_stance_with_or_without_a_cause() {
        assert!(matches!(
            unapproved(Some(Stance::Deny), None, "r"),
            Confirmed::YesAt(Stance::Deny)
        ));
        assert!(matches!(unapproved(None, None, "r"), Confirmed::Yes));
        match unapproved(Some(Stance::Deny), Some("ticket closed"), "the finding") {
            Confirmed::YesSaying {
                floor,
                ceiling,
                reason,
                excerpt,
                remedy,
            } => {
                assert!(matches!(floor, Some(Stance::Deny)));
                assert!(ceiling.is_none());
                assert_eq!(reason, "the finding");
                assert_eq!(excerpt, "cause: ticket closed");
                assert!(remedy.is_none());
            }
            _ => panic!("a cause is journalled through YesSaying"),
        }
        assert!(matches!(
            unapproved(None, Some("c"), "r"),
            Confirmed::YesSaying { floor: None, .. }
        ));
    }

    #[test]
    fn a_push_is_examined() {
        assert!(fires("git push -u origin feat/x"));
        assert!(fires("cd ../wt && git push origin HEAD:feat/x"));
        assert!(fires("git -C ../wt push origin feat/x"));
    }

    #[test]
    fn a_dry_run_and_other_commands_are_not() {
        assert!(!fires("git push --dry-run origin feat/x"));
        assert!(!fires("git push -n origin feat/x"));
        assert!(!fires("git pull"));
        assert!(!fires("echo git push"));
        assert!(!fires("git push origin main"));
        assert!(!fires("git push origin HEAD:refs/heads/master"));
    }

    #[test]
    fn the_span_is_the_push_clause() {
        let command = "npm test && git push -u origin feat/x";
        let f = examine(&lex(command)).expect("fires");
        assert_eq!(command[f.span].trim(), "git push -u origin feat/x");
    }
}
