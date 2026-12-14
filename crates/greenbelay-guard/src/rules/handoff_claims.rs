//! `handoff-claims`: a turn ended with the handoff marker (`safe to /clear`)
//! while its `## Handoff` or its `next:` prompt names a path that does not
//! exist or a commit that does not resolve, so the next session would go
//! after something that is not there.
//!
//! It fires on `Stop`, not on a shell command, so `examine` never matches a
//! command; the judgement is `greenbelay_process::handoff_claims`, called
//! from the hook's `Stop` arm. The rule is declared here so its stance
//! resolves, graduates and reports like every other rule's.
//!
//! Default `advise` (a note to the person; the clear is not blocked),
//! ceiling `deny` (a Continue asking for the fix). `deny` waits on a dated
//! recount of its journal records: `advised` against `watched`.

use crate::rules::{Evidence, Examine, Finding, Rule, Stance, Trend};
use crate::shell::Parsed;

pub const RULE: Rule = Rule {
    id: "handoff-claims",
    prevents: "A handoff that names a path that does not exist or a commit that does not resolve",
    irreversible: false,
    default_stance: Stance::Advise,
    max_stance: Stance::Deny,
    evidence: Evidence {
        per_1000: 0.0,
        measured: "2026-12-12",
        trend: Trend::Rare,
    },
    examine: Examine::Legacy(examine),
    confirm: None,
    rewrite: crate::rules::Rewrite::None,
};

fn examine(_: &Parsed) -> Option<Finding> {
    None
}
