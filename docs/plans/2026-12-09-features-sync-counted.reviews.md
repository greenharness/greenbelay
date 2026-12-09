# Full reviews: Features sync is counted

All seats ran on sonnet (sonnet-5-5). Round 2 resumed each seat with the delta.

## Round 1

- architect, approve-with-changes (19k, 17 s): per-PR count undefined (high, accepted); `explain` does not read the journal (high, accepted); rollup outcomes (medium, rejected: rollup already tallies per rule and outcome, as for push-browser-check's `declared`); pushed commit vs working-tree map (medium, accepted: `unverifiable`); record greencrag version (low, accepted).
- backend, approve-with-changes (20k, 22 s): caption count (low, accepted); dedupe and denominator (medium, accepted); greencrag timeout (medium, accepted, 5 s); production check (medium, accepted); disable path (low, accepted: no stance below observe, retiring is a release).
- tui, approve-with-changes (17k, 19 s): advise wording (high, accepted); replay pollutes journal (high, accepted: GREENBELAY_PROBE); `explain` counts (medium, rejected: explain replays transcripts); unverifiable flood dedupe (medium, rejected: needs hook state, threshold catches it); env stance name (low, accepted: option dropped).
- lang:rust, approve-with-changes (23k, 26 s): check must not journal (high, accepted); explain unverified (high, accepted); redundant docs/plans filter (medium, accepted); dedupe recipe test (medium, accepted); replay base for merged PRs (medium, accepted); deny clamp test (low, accepted).
- unix, approve-with-changes (17k, 20 s): `cat-file -e` absent vs error (medium, accepted: `ls-tree -d`); stance precedence (medium, accepted); timeout and signals (medium, accepted); recipe on stdout (low, accepted).
- po, approve-with-changes (18k, 28 s): post-release thresholds (high, accepted); dedupe rule (high, accepted); probe lines in window (medium, accepted); redundant filter (low, accepted); non-goal vs advise (low, accepted).

## Round 2

- backend, approve-with-changes (26k, 11 s): all resolved; picture does not label the new degraded causes (low, carried).
- lang:rust, approve-with-changes (28k, 11 s): all resolved; `GREENBELAY_PROBE` "is new" (medium, rejected: it exists, `crates/greenbelay-guard/src/journal.rs:413` `ENV_PROBE = env_var!("PROBE")`, honoured by `record_in_with`; a grep for the literal misses the macro); post-release probe uses the installed binary (low, carried).
- architect, approve-with-changes (24k, 9 s): all resolved; `GREENBELAY_PROBE` missing (high, rejected: exists, as above).
- unix, approve (22k, 7 s): no partial journal line on a signal (low, carried: one append per line already); document GREENBELAY_PROBE on the doc page (low, carried).
- po, approve-with-changes (24k, 11 s): `GREENBELAY_PROBE` missing (medium, rejected: exists); latency measured on the replay only (low, carried).
- tui, approve (22k, 9 s): journal the timeout cause in the unverifiable line (low, carried); the awk recipe takes the journal path as an argument (low, carried).
