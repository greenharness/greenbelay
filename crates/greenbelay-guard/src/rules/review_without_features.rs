//! `review-without-features` — an implementation review of a repository with a
//! feature map, sent without the features block.
//!
//! Like `agent-preferred-model`, `examine` never fires (the backtester sees
//! only Bash): the hook's `PreToolUse` path for `Agent`, `Task` and
//! `SendMessage` judges the message (`greenbelay_process::features_launch`).

use crate::rules::{Evidence, Examine, Finding, Rule, Stance, Trend};
use crate::shell::Parsed;

pub const RULE: Rule = Rule {
    id: "review-without-features",
    prevents: "An implementation review of a repository with a feature map that never reads the features block",
    irreversible: false,
    default_stance: Stance::Deny,
    max_stance: Stance::Deny,
    evidence: Evidence {
        per_1000: 0.0,
        measured: "2026-12-31",
        trend: Trend::Rare,
    },
    examine: Examine::Legacy(examine),
    confirm: None,
    rewrite: crate::rules::Rewrite::None,
};

fn examine(_parsed: &Parsed) -> Option<Finding> {
    None
}
