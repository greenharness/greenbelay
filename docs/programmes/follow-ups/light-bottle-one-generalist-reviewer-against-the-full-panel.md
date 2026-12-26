+++
type = "prototype"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# One generalist reviewer against the full panel

## Question

Filed 2026-12-26 by the person, from a review of the multi-agent design-pattern
article (MachineLearningMastery, 2026-12-24). Its first symptom, "cost and
latency grow without improving answer quality", has the fix "compare against a
single-agent baseline using your own tasks before introducing multiple agents".
Its conclusion says to keep a pattern "only if it improves" on that baseline. It
also says parallel agents "mainly improve how thoroughly a task is covered", and
the plan-review panel is that kind of fan-out.

ADR-0042 judges each seat alone (accepted high or blocking findings per review,
retire under 0.05 over 20 reviews). On 2026-12-26 `greenbelay plan-review stats`
puts every main seat on claude-sonnet-5-6 between about 0.4 and 1.1. None is a
retire candidate, but the stat cannot say what a seat adds beyond the others.
Each seat costs about 30 to 50 ktok a review. Plans still grow ×1.82 in words
through review (decisions time-to-done t10, 2026-12-19).

On saved panels, does one strong generalist reviewer find the accepted serious
findings the full panel found, and at what cost?

Do:

1. Draw at least 20 plans from `~/.claude/greenbelay/plan-review/bodies/`
   whose round-1 panel had 3 or more seats and recorded dispositions in
   `outcomes.jsonl`, across repositories and seat mixes (at least 5 with a UI
   seat and 5 with platform).
2. Run one reviewer on each round-1 body: the backend seat's brief widened to
   every concern, on Opus, then on Sonnet 5.6, with `RELAIS_SESSION_ROUTING=off`.
3. Match its findings to the panel's accepted high and blocking findings (same
   defect, any wording; a second model judges matches and a sample of 10 is
   checked by hand). Report per plan: recall of accepted serious findings,
   which seats' findings it missed, new serious findings the panel lacked,
   tokens and seconds against the panel's.
4. Recommend one of: keep the panel; a generalist plus the seats it misses
   most; or a generalist only below a plan size. A change to
   `work.plan-review-panel` or ADR-0063's seats is a decision for the person,
   filed as its own ticket.

## Look at

- `greenbelay plan-review stats` and `stats --json`, and the outcomes ledger
  and saved bodies it reads.
- ADR-0042 (`harness.retire-on-evidence`) and ADR-0063 (`work.review-seats`).
- blue-factory t14 and t18 (paired replay and floors): reuse their pairing and
  power notes. A paired test lacks power at N≈20, so report effect sizes, not
  significance.
- The `plan-review` skill's seat briefs.

## Answer looks like

A Resolution with the per-plan table, overall recall and cost ratios for each
model, the recommendation and the decision ticket it files, and the replay
script committed under `tools/`.
