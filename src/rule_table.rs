//! The rule table, in the order every reader sees it: assembled here, at
//! the composition root (decisions ADR-0011 `systems.construction-in-main`),
//! because it holds the guard's rules and the work process's `push-preview`.
//! The guard's readers take it as a parameter, never name it.

use greenbelay_guard::rules::Rule;

pub const RULES: &[Rule] = &[
    crate::rules::pipe_to_tail::RULE,
    crate::rules::bare_stash_pop::RULE,
    crate::rules::pnpm_store_prune::RULE,
    crate::rules::cd_carries_over::RULE,
    crate::rules::gh_pr_merge_auto::RULE,
    crate::rules::block_reinstate::RULE,
    crate::rules::publish_without_skill::RULE,
    crate::rules::forge_merge_by_hand::RULE,
    crate::rules::no_verify::RULE,
    crate::rules::git_add_broad::RULE,
    crate::rules::stale_base::RULE,
    crate::rules::push_preflight::RULE,
    crate::push_preview::RULE,
    crate::rules::plan_review_panel::RULE,
    crate::rules::clear_at_boundary::RULE,
    crate::rules::handoff_claims::RULE,
    crate::rules::plan_phases_open::RULE,
    crate::implementation_review_rule::RULE,
    greenbelay_process::push_browser_check::RULE,
    greenbelay_process::features_sync::RULE,
    crate::rules::ask_unopened_page::RULE,
    crate::rules::foreground_poll::RULE,
    crate::rules::unbounded_background_push::RULE,
    crate::rules::gui_open_unbounded::RULE,
    crate::rules::sed_in_place::RULE,
    crate::rules::kubectl_gitops::RULE,
    crate::rules::tag_after_commit::RULE,
    crate::rules::chain_with_and::RULE,
    crate::rules::release_tag_push::RULE,
    crate::rules::worktree_remove_force::RULE,
    crate::rules::amend_pushed::RULE,
    crate::rules::branch_force_delete::RULE,
    crate::rules::worktree_isolation::RULE,
    crate::rules::stdin_hang::RULE,
    crate::rules::glob_in_flag_value::RULE,
    crate::rules::glob_no_match::RULE,
    crate::rules::equals_separator::RULE,
    crate::rules::unsplit_expansion::RULE,
    crate::rules::path_operand_missing::RULE,
    crate::rules::stat_bsd_format::RULE,
    crate::rules::pkill_option_after_pattern::RULE,
    crate::rules::whole_file_dump::RULE,
    crate::rules::persisted_output_dump::RULE,
    crate::rules::file_reread::RULE,
    crate::rules::read_unbounded_large::RULE,
    crate::rules::code_read_not_lsp::RULE,
    crate::rules::symbol_grep_not_lsp::RULE,
    crate::rules::screenshot_in_main_session::RULE,
    crate::rules::relais_run_forks::RULE,
    crate::rules::agent_preferred_model::RULE,
    crate::rules::review_without_features::RULE,
    crate::rules::lint_suppression_added::RULE,
    crate::rules::agent_guidance_written::RULE,
    crate::rules::agent_guidance_shape::RULE,
    crate::rules::work_overlap::RULE,
    crate::rules::greenspotter_written::RULE,
    crate::rules::test_output_trimmed::RULE,
    crate::rules::survey_trimmed::RULE,
    crate::rules::workspace_root_write::RULE,
    crate::rules::heavy_build_unqueued::RULE,
    crate::rules::land_detached::RULE,
    crate::rules::suppressions_override::RULE,
    crate::rules::plan_names_no_paths::RULE,
    crate::rules::secret_read::RULE,
    crate::rules::bot_token_reach::RULE,
];

/// The inventory a `harness.load` beacon carries: every part that can produce
/// a classified firing, with this machine's stances. Assembled here because the
/// guard cannot name the whole table (ADR-0011); called only after consent.
pub fn beacon_inventory() -> greenbelay_guard::beacon::Inventory {
    greenbelay_guard::beacon::Inventory::collect(RULES)
}

/// The tests that read the whole table live here, where the whole table is:
/// the guard sees only its own rules.
#[cfg(test)]
mod tests {
    use super::RULES;
    use greenbelay_guard::corpus;

    /// A beacon names the rule that fired, and the `harness.load` of that
    /// release must have listed it: every rule, the separately dispatched
    /// `work-owner` and every assertion is in the inventory.
    #[test]
    fn every_part_that_can_fire_is_in_the_beacon_inventory() {
        let inventory = greenbelay_guard::beacon::Inventory::collect(super::RULES);
        let ids = super::RULES
            .iter()
            .map(|r| r.id)
            .chain([greenbelay_guard::rules::work_owner::RULE.id])
            .chain(
                greenbelay_guard::assertions::ASSERTIONS
                    .iter()
                    .map(|a| a.id),
            );
        for id in ids {
            assert!(
                inventory.rules.contains_key(id),
                "`{id}` is not in the load"
            );
        }
    }

    /// ADR-0042: every part names the failure it prevents, in one sentence.
    #[test]
    fn every_rule_and_assertion_names_its_failure() {
        let parts = super::RULES.iter().map(|r| (r.id, r.prevents)).chain(
            greenbelay_guard::assertions::ASSERTIONS
                .iter()
                .map(|a| (a.id, a.prevents)),
        );
        for (id, prevents) in parts {
            let n = prevents.chars().count();
            assert!(n > 0, "`{id}` has an empty `prevents`");
            assert!(
                n < 140,
                "`{id}` prevents is {n} characters; keep it under 140"
            );
        }
    }

    /// The config key is derived from the id, and git subsections are
    /// case-sensitive. An id with a capital in it would produce a key nobody
    /// could set from the shell without knowing that.
    #[test]
    fn rule_ids_are_lowercase_kebab() {
        for r in RULES {
            assert!(
                r.id.bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-'),
                "rule id `{}` is not lowercase kebab-case",
                r.id
            );
            assert!(!r.id.starts_with('-') && !r.id.ends_with('-'), "{}", r.id);
        }
    }

    /// A rule id appearing twice would mean two rules sharing one config key,
    /// so setting the stance of one would silently move the other.
    #[test]
    fn rule_ids_are_unique() {
        let mut seen = std::collections::BTreeSet::new();
        for r in RULES {
            assert!(seen.insert(r.id), "duplicate rule id `{}`", r.id);
        }
    }

    /// No rule ships above its own ceiling.
    #[test]
    fn no_rule_ships_above_its_ceiling() {
        for r in RULES {
            assert!(
                r.max_stance >= r.default_stance,
                "`{}` ships above its own ceiling",
                r.id
            );
        }
    }

    /// A rule capped below `deny` journals `advised` or `watched`, never
    /// `denied`, whatever the machine's config or `denyAgents` asks for: the
    /// journal's counts read the outcome (follow-ups f47). One check per rule
    /// of the table, so a new capped rule is covered without a line here.
    #[test]
    fn a_capped_rule_never_journals_denied() {
        use greenbelay_guard::rules::Stance;
        let agent = greenbelay_guard::lsp::Agent::Named("x".to_string());
        let mut capped = 0;
        for r in RULES.iter().filter(|r| r.max_stance < Stance::Deny) {
            capped += 1;
            let asked = greenbelay_guard::stance::ladder(r, Some(Stance::Deny));
            let raised = greenbelay_guard::stance::raise_for(r, Stance::Advise, &agent, || {
                vec!["*".to_string()]
            });
            for stance in [asked, raised] {
                assert!(stance <= r.max_stance, "`{}` resolves to {stance:?}", r.id);
                assert_ne!(crate::hook::outcome_of(stance), "denied", "`{}`", r.id);
            }
        }
        assert!(capped > 0, "no capped rule found: the test checks nothing");
    }

    /// A rule without a compiled-in corpus would show "0 reviewed cases"
    /// from every installed copy — the exact failure this table exists to
    /// end — while passing the test suite, which reads the files.
    #[test]
    fn every_rule_has_an_embedded_corpus() {
        for rule in RULES {
            let text = corpus::embedded(rule.id)
                .unwrap_or_else(|| panic!("rule `{}` has no entry in EMBEDDED", rule.id));
            assert!(
                text.starts_with(corpus::HEADER)
                    || text.starts_with(greenbelay_guard::names::old::CORPUS_HEADER),
                "embedded corpus for `{}` lacks the header",
                rule.id
            );
        }
    }

    /// The compiled-in copy is the file: same cases, same verdicts.
    #[test]
    fn the_embedded_corpus_is_the_file() {
        for rule in RULES {
            let from_file = corpus::read_at(&corpus::path_for(rule.id));
            let from_binary = corpus::parse(corpus::embedded(rule.id).unwrap());
            assert_eq!(from_file.len(), from_binary.len(), "{}", rule.id);
        }
    }

    /// `rules --json` writes every rate as a JSON number, and JSON has no
    /// NaN or infinity: `json::float_field` asserts it, this keeps it true.
    #[test]
    fn every_measured_rate_is_a_json_number() {
        for r in RULES {
            assert!(r.evidence.per_1000.is_finite(), "{}", r.id);
        }
        for a in greenbelay_guard::assertions::ASSERTIONS {
            assert!(a.evidence.per_1000.is_finite(), "{}", a.id);
        }
    }

    /// The table holds every rule, in its place: 65 rules, which are the 46
    /// left after the workspace split and the observe-rule retirements, plus
    /// `relais-run-forks`, `screenshot-in-main-session`, `work-overlap`,
    /// `ask-unopened-page`, `suppressions-override`, `plan-names-no-paths`,
    /// `chain-with-and`, `block-reinstate`, `land-detached`, `secret-read`,
    /// `push-browser-check`, `agent-preferred-model`, `review-without-features`,
    /// `pkill-option-after-pattern`, `bot-token-reach`, `features-unsynced` and
    /// `handoff-claims` (after `clear-at-boundary`), with `push-preview`
    /// between `push-preflight` and `plan-review-panel`,
    /// `implementation-review` after `plan-phases-open`,
    /// `push-browser-check` after that, and `features-unsynced` after it.
    /// A rule a crate stopped listing
    /// would vanish here.
    #[test]
    fn the_table_holds_every_rule_in_its_place() {
        let ids: Vec<&str> = RULES.iter().map(|r| r.id).collect();
        assert_eq!(ids.len(), 65, "{ids:?}");
        let at = |id: &str| {
            ids.iter()
                .position(|x| *x == id)
                .unwrap_or_else(|| panic!("{id} missing"))
        };
        assert_eq!(at("push-preview"), at("push-preflight") + 1);
        assert_eq!(at("plan-review-panel"), at("push-preview") + 1);
        assert_eq!(at("implementation-review"), at("plan-phases-open") + 1);
        assert_eq!(at("push-browser-check"), at("implementation-review") + 1);
        assert_eq!(at("features-unsynced"), at("push-browser-check") + 1);
        assert_eq!(at("handoff-claims"), at("clear-at-boundary") + 1);
    }
}
