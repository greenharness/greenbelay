+++
status = "standing"
+++
# greenbelay: follow-ups found while doing other work

## Destination

Every follow-up a session noticed outside its own task, and every measure a
plan scheduled for later, is either answered or closed as not worth doing.
Reached when no ticket here is open.

## Notes

- Filed from a session's inbox at its boundary (worktree-task Handoff), one
  task ticket per line, and from a plan's dated check (ADR-0077).

## Decisions so far

- [t07](t07-unqueued-on-greengate-only-hosts.md): a greengate-only host
  already confirmed; the unqueued advice names the gate found, says `--now`
  only from greengate 5.0, and marks an echoed command cut at eight words
  (#352).
- [t05](t05-clear-at-boundary-cap-test-flake.md): the cap test's clock was
  the Stop's 2-second deadline; the Stop tests pin
  `GREENBELAY_STOP_DEADLINE_MS` long, and the shipped deadline stays 2 s.
- [t02](t02-three-sessions-one-owner.md): owner records per worktree and
  ticket, read against Claude Code's session registry (an ADR-0039
  exception); the resume prompt is checked, and pushes are credited only on
  publication evidence (greenbelay 6.13.0).
- [t01](t01-push-browser-check-day-7.md): push-browser-check stays at
  advise on day 7 (57% passes, under 70%; 0 of 47 measured advices
  unreachable); day 14 is [t09](t09-push-browser-check-day-14.md), due
  2026-12-05.
- [t08](t08-changelog-keep-both-review-test.md): the CHANGELOG
  notes-moved key holds for a keep-both rebase and misses on a rule-file
  change or a heading put back; four tests (one a control), no production change.
- [t22](t22-programme-module-tidy.md): `repo_read` holds the three shared
  helpers (no `preview`/`programme` cycle); the map-read wait is bounded by
  the shared deadline (a late exit is now a miss); deadline tests added.
- [t30](t30-bounded-run-review-leftovers.md): `run_bounded_for` moved into
  `bounded_run` and returns `RunError`; the holds-until applies to the Slot
  spawn window, and `features_block::Program` is `pub(crate)` (#431).

- [t33](t33-push-preview-names-missing-ticket-plan.md): a
  `prog/<slug>/<id>` push with no plan naming `ticket:` gets the plan remedy
  (add the plan, or fix the plan's adding commit), never the person-approval
  one (#451); a rejected ticket is [t35](t35-push-preview-rejected-ticket-plan.md).
- [t34](t34-cargo-test-locked-parity.md): `--locked` came off the
  `pre-commit cargo-test` declaration, not onto CI's step (greengate's built-in
  gate accepts only `--workspace` and `--all-features`; job `msrv` holds the
  lockfile); `greengate tree-parity` prints nothing (#454).
- [t35](t35-push-preview-rejected-ticket-plan.md): a `prog/` push whose plan
  names a ticket the pass rejects prints that cause's own fix (ticket closed,
  map not approved, or `repos` omits the repository), never the
  person-approval one; each journals `ticket-rejected` (#457).
- [t32](t32-ticket-only-owner-claim.md): the `relais programme claim`
  observer is deleted (relais 0.108.0 carries #785); `owner claim --ticket`
  from a main checkout claims the ticket alone, and claim and release name
  the session by `CLAUDE_CODE_SESSION_ID` (#452); a record read while the
  registry lags is [t38](t38-live-record-while-registry-lags.md).
- [t38](t38-live-record-while-registry-lags.md): `cleared` stays for a
  record whose registry file names another session (the lag looks the same as
  a real `/clear`); a test pins both reads (#462); the lag's length is
  [t42](t42-registry-lag-length.md).
- [t42](t42-registry-lag-length.md): no lag measured; on four `/clear`s
  the registry named the new session 44 to 642 ms before its first transcript
  event, so `cleared` stays and no guard is filed (#465). A guard would need
  `Recorded` to hold a write time and `liveness_in` to read the registry's
  `sessionSince`.
- [t39](t39-ruling-none-dash-paren-curly.md) (ruling none-dash, none-paren and
  curly quotes): `Ruling::contradicts_clause` drops a `violation` whose clause
  opens `none`/`n/a` followed by ` - …`, ` – …`, ` — …` or ` (…)`, and treats
  curly quotes like straight ones; `no` keeps its narrow form (#466).
- [t40](t40-ruling-does-not-read-stdin.md): a `fine` clause is dropped only
  for the reviewer's own non-reading (`not read` first, or `did not read`,
  `didn't read`, `have not read`, `haven't read`); `does not read stdin` is
  kept, and the local corpus holds no such `fine` record (#470).

- [t43](t43-rollup-same-second-watermark.md): the roll-up's `E <ts> <digests>`
  line names the records folded at the watermark second, so a record in a
  split second counts once across a rotation; the cap's silent truncation is
  [t44](t44-rollup-digest-cap-silent.md).

- [t46](t46-macos-runner-waits.md): 61 of 692 macOS jobs in 30 days waited
  over 5 min and 25 never got a runner (GitHub's arm64 capacity, not our load
  or timeouts); a longer allowance or a second label does not help, CI needs
  nothing, and a stalled release is [t47](t47-release-reruns-unacquired-macos.md) (#492).

- [t48](t48-fix-rewrite-in-dontask.md): a `fix` rewrite in `dontAsk` is a
  `deny` carrying the fix note and the corrected input, for Bash and Agent; a
  headless `-p` run cannot be told apart and keeps `ask`; what a live
  default-mode session shows for an Agent launch under `ask` + `updatedInput`
  is [t59](t59-agent-ask-updatedinput-live.md) (#509).

## Handoff
2026-12-26: sable-puzzle closed (#658): keep both ADR-0118 carries; records-moved held 15 pushes, rules-moved 0, over 3.3 live days. Filed dear-plains (a regenerated `HEADS.md` blocks the rules-moved carry, `afk`) and dulcet-book (recount rules-moved a week after that fix, blocked by dear-plains, `afk`). Nothing in Not yet specified or Out of scope changed.
2026-12-26: landed the stranded t57 fold (#529), rebased onto main; its unallocated t60 was renamed spare-marmot (afk: re-run two read-only greentopo checks). Nothing in Not yet specified or Out of scope changed beyond that fold.

2026-12-25: filed sienna-garnet (`worktree start` never probes a vendored pack: `pack_probe` looks for a root `greentopo.pack`, `afk`), found while closing #540, whose t63 to t66 were filed again on main and are closed there. Its t67 (should start refresh the pack) is not refiled: decisions' t02 audit already keeps the pack check a probe. Nothing in Not yet specified or Out of scope changed.

2026-12-25: filed mystic-rudder (afk, greenbelay: warn on an unbraced `$name:` followed by a letter in Bash commands), from homelab an-t200's Resolution (PR 1811): zsh read `$NS:flux-…` as modifiers. First filed as t58 on #511, an id since taken by another ticket, so it is refiled under a forge-held id. Nothing in Not yet specified or Out of scope changed.

2026-12-24: frozen-moon closed (#651): an integration test in `tests/output_audit_fingerprint.rs` (unix only) damages the sidecar while the binary runs, so the write-time remedy line equals the pre-run one; the unit test alone was not enough. Filed nothing: the session reported no leftovers. Nothing in Not yet specified or Out of scope changed.

2026-12-24: oaken-skiff closed (#652): the rules fingerprint takes a root rule file, `.adr/` and `.claude/` in any ASCII case, and `CLAUDE.local.md` and `AGENTS.override.md` too; `RuleFiles::covers` compares the ASCII-lowercased path, and `root_instruction_files_in_any_case_move_both_fingerprints` shows that a root `claude.md` or `CLAUDE.local.md` change moves both fingerprints. Filed nothing; its session reported no leftovers. Nothing in Not yet specified or Out of scope changed.

2026-12-23: epic-basin-match-agent-guidance-names-case-insensitively closed (#642): `implementation_review::instructions` compares the ASCII-lowercased path, so `docs/programmes/claude.md` and `docs/programmes/CLAUDE.local.md` give no records key, and every `claude*.md` and `AGENTS.override.md` counts; `RULE_FILES` keeps its exact-case match. Filed nothing: its Resolution names no follow-up and the session reported no leftovers. Nothing in Not yet specified or Out of scope changed.

2026-12-23: t103 closed (#636): a sidecar found damaged at write time (`WriteError::Damaged`) prints the same `rm <sidecar> && <rerun>` remedy as the pre-run case, through the shared `damaged_remedy` helper; `without_complete_claim` drops "the audit above is complete" on a stdout failure and keeps the remedy. Filed frozen-moon (drive the write-time damaged-sidecar path through the binary, the integration gap t103 left, `afk`). The local full `cargo test --workspace` gap is sunlit-pillar's, already open. Nothing in Not yet specified or Out of scope changed.

2026-12-23: t102 closed (#632): `output-audit --fingerprint` writes its notice to stderr after the audit reaches stdout, and a stdout failure other than a closed pipe still says the held notice, without "the audit above is complete"; stdout is byte-identical with and without the flag. Filed wet-onion (check the two order tests and the Linux `/dev/full` test fail on the pre-fix code, `afk`) and sunlit-pillar (run `cargo test --workspace` locally, which the stalled slot queue kept CI from confirming here, `afk`). Nothing in Not yet specified or Out of scope changed.

2026-12-23: t101 closed (#631): `pnpm-store-prune` reads the first operand after `-c` past option words and their values (`script_word`), so `bash -c -O extglob 'pnpm store prune'` fires, with the shells kept apart where they differ; the `holds-until:` comment is gone. Filed nothing: the session reported no leftovers. Nothing in Not yet specified or Out of scope changed.

2026-12-23: pliant-crow-inbox-hint-names-relais-new-ticket closed (#629): the inbox hint `WHERE_TO_FILE` names `relais programme new-ticket <slug> --name '<name>'`, and has the line copied into the ticket and committed before it is removed. Filed nothing: the session reported no leftovers. Nothing in Not yet specified or Out of scope changed.

2026-12-23: t100 closed (#622): `GEMINI.md` counts as guidance in `agent_guidance_written::is_guidance` and `agent_guidance_shape::kind`, and a root `GEMINI.md` is in `implementation_review::RULE_FILES`, with table-test cases. Filed t105 (`work_overlap_names_the_plan_of_a_peer_on_master_beside_main` drops the peer's plan under heavy load, `afk`). Nothing in Not yet specified or Out of scope changed.

2026-12-22: t91 closed (#608): `greenbelay change-cause` runs as CI job `change-cause` on every greenbelay PR from the released 6.37.0 binary, not as a push gate (a push carries no PR title or body); the monthly recount `change-cause-recount.yaml` reports refused, exempt and named verdicts. False positives on a fresh sample of 52 harness `fix` PRs: 1 (2%), under the one-fifth bar. Nothing in Not yet specified or Out of scope changed.

2026-12-22: t96 closed (#616): `Plan::write` returns a typed `WriteError` (`Changed`, `Damaged`, `Read`, `Write`), the sidecar I/O stays in `greenbelay-guard`, and a dangling-symlink sidecar is tested as replaced, not written through. Filed t102 (print the audit-complete notice after the audit output, `afk`) and t103 (give a write-time damaged sidecar the remedy command the pre-run case has, `afk`); added to t95 the note that its lock reports failures through `WriteError`. Nothing in Not yet specified or Out of scope changed.

2026-12-22: t90 closed (#606): `pnpm-store-prune` reads the script after the values of options in a `-c` cluster (`valued_letters`: `o`, and `O` outside zsh), so `bash -cO extglob 'pnpm store prune'` fires; corpus cases added. Filed t101 (read `pnpm store prune` after an option word that follows `-c`, `bash -c -O extglob '…'`, the known miss t90 left, `afk`). Nothing in Not yet specified or Out of scope changed.

2026-12-22: t92 closed (#600): the three harness-path matchers (`change_cause::is_harness_path`, `implementation_review::instructions`, `agent_guidance_written::is_guidance`) stay apart, since they answer different questions over different sets; no code changed. Filed t100 (count `GEMINI.md` as guidance in `is_guidance` and `agent_guidance_shape::kind`, and list it in `implementation_review::RULE_FILES`, with table-test cases, `afk`), the one open item from t92's review. Nothing in Not yet specified or Out of scope changed.

2026-12-22: t87 closed (#595): `greenbelay output-audit --fingerprint FILE [--rebaseline]` refuses a changed recipe (exit 3), and the second baseline week, 2026-12-14..21 (`2026-W51.json` with its `.fp.json` sidecar), is saved. Filed t94 (ignore SIGPIPE in `output-audit` and tighten the closed-reader test the implementation reviewer called weak, `afk`), t95 (lock the sidecar with `File::lock` once the MSRV reaches 1.89, `afk`), t96 (typed `Plan::write` errors, sidecar I/O placement, the dangling-symlink sidecar test, `afk`), t97 (a probe per audit class so a classifier change moves the fingerprint, `afk`) and t98 (note that `2026-W46.json` is compared by rows only on the first recount against a fingerprinted week, `afk`). Nothing in Not yet specified or Out of scope changed.

2026-12-21: t88 closed (#597): on Windows the `pnpm-store-prune` advice quotes the heal-script path in double quotes, with any `"` doubled; macOS and Linux keep the POSIX single-quote form. Filed nothing: the session reported no leftovers. Its Resolution notes that double quotes still let PowerShell expand `$` and backtick and cmd expand `%VAR%`; the plan puts that out of scope. Nothing in Not yet specified or Out of scope changed.

2026-12-21: t89 closed (#598): `Scratch::new` in `home_print.rs` names its directory from the pid and a process-wide counter, not a clock, so two parallel tests cannot share one scratch dir; no assertion changed. Not reproduced on this machine (31 of 31 `home_print` tests, 200 loop runs), so the macOS flake is unconfirmed as fixed. Its leftover, the four `tests/worktree.rs` signal tests that failed in the queued workspace run and passed in the foreground, is the open t99 (filed with t89's fold, `afk`). Nothing in Not yet specified or Out of scope changed.

2026-12-21: t86 closed (#594): `greenbelay change-cause` refuses a harness `fix` naming no `Cause:`/`Target:` and no `Exempt:`; over 112 fix PRs it refuses 31, 2 false positives (6%). Not wired into a gate yet. Filed t91 (confirm the false-positive share on a fresh sample, then wire the check into a gate or CI with a monthly recount, `afk`) and t92 (share one harness-path matcher with `implementation_review` and `agent_guidance_written`, `afk`). Nothing in Not yet specified or Out of scope changed.

2026-12-21: t85 closed (#591): `pnpm-store-prune` reads the string after `-c` or a short-option cluster holding `c` (`bash -lc`, `zsh -ic`); a cluster without `c` reads none, with four corpus cases. Filed t90 (read `bash -cO <value> '…'` strings, where a value-taking option inside the cluster makes the next word the script, `afk`), the known miss t85 pinned. Nothing in Not yet specified or Out of scope changed.

2026-12-21: t84 closed (#590): the beacon and lock wait tests release on a channel signal and wait up to a generous bound, with a per-test directory and an unlock by name before the retake; no test times the real 200 ms `LOCK_WAIT` any more, by plan. Filed t89 (steady the macOS flake in `home_print::tests::anything_else_in_a_git_config_is_unexplained`, seen on #590, `afk`). Nothing in Not yet specified or Out of scope changed.

2026-12-21: t82 closed (#585): the `pnpm-store-prune` advice names the heal script of greenrack by its absolute path (`node <greenrack>/scripts/pnpm-store-heal.mjs --check`, then the apply line), resolved as plan review resolves `repos=` names and quoted; when the script is missing it names where it looked and the `git config` line to set. Filed t88 (quote that advice path for Windows, `afk`). The flaky `lock.rs` test on the macOS runner is already t84, which names `lock.rs:116`, so nothing new was filed for it. Nothing in Not yet specified or Out of scope changed.

2026-12-21: t83 closed (#582): the `held: waits on blue-factory t98` lines are gone from the harness-change cause follow-ups, now t86 and t87, so the drive can pick them up. Filed nothing: the session reported no leftovers, and the id collisions it saw were fixed by the t81 fold (#584). Nothing in Not yet specified or Out of scope changed.

2026-12-21: t81 closed (#580): `pnpm-store-prune` reads pnpm's own command line (global options and their values skipped, `corepack pnpm@<v>`, `env`/`sudo` peeled, `bash -c` strings read), with a corpus case per listed form. Filed t84 (the macOS flakes in the beacon and lock wait tests, seen on #569, #580 and #584, `afk`) and t85 (read `bash -lc`/`-ic` strings in the rule, `afk`). Renumbered the colliding harness-change tickets t80 and t81 to t86 and t87, as `relais programme check` asked, and pointed t83 at the new names. Nothing in Not yet specified or Out of scope changed.

2026-12-21: t79 closed (#576): rule `pnpm-store-prune` (observe, max deny, irreversible) refuses a manual `pnpm store prune`. Filed t80 (graduate it to `deny` after its observe period, `afk`), t81 (matcher precision for the five low review findings left unfixed, `afk`), and t82 (the advice names greenrack's heal script by a path that resolves from any repository, `afk`). Nothing in Not yet specified or Out of scope changed.

2026-12-20: filed t79 (a rule that refuses `pnpm store prune`, `afk`), moved from greenrack f460, whose repos name only greenrack. Open and blocked by nothing.

2026-12-19: t74 closed (#565): `heavy-build-unqueued` advises `slot run --detach -- <cmd>` after exit 75 and beside the queued form on a heavy `slot run --now`, to a gate at 6.16 or newer. Filed t78 (the recount of `now` rows and ceiling-then-`now` pairs after the install). Not filed: the release and install t74 names (the release is a person's call), and the skills that teach `slot run`, which live outside this repository. Nothing in Not yet specified or Out of scope changed.

2026-12-19: t65 closed (#561): `worktree start|finish` kill the whole process group of the fetch, the board and the cleanup git calls on a timeout or an interrupt. Filed nothing: its Resolution names no follow-up. Nothing in Not yet specified or Out of scope changed.

2026-12-18: t68 closed (#554): `plan-panel --seats --brief` has one 30 s total deadline; later sources are `unavailable: <source>: total deadline exceeded`. Filed t73 (the hung-stub test relies on `run_bounded_for` to reap the stub's child `sleep`, not re-checked). The `&mut Gaps` out-parameter on `decisions` predates t68 and stays. Nothing in Not yet specified or Out of scope changed.

2026-12-17: filed t72 (a `SendMessage` to a name whose newest relais state record is `ended` is refused or warned about, and `work-overlap` and `greenbelay board` stop listing it as live), the follow-up of relais PR #1167 (ticket t54 of its fleet-orchestrator programme) that its Resolution left unfiled. Nothing in Not yet specified or Out of scope changed.

2026-12-17: t63 closed (#547): `worktree start` removes its half-made worktree and branch on SIGINT, SIGTERM or SIGHUP (exit 130), so `finish --abandon` is no longer the recovery. Filed nothing: its Resolution names no follow-up. Nothing in Not yet specified or Out of scope changed.

2026-12-16: t31 closed (#531): from 2026-12-09 to 2026-12-16, 434 drift advices carried 15 listed paths and 749 counted changes (529 plugin refresh, 220 branch or greengate keys); no write fell outside the cut keys, so a live plugin refresh and greengate change only the cut keys. Filed nothing: the Resolution names no follow-up, and its approximate counts are a caveat on the answer, not an open question. Nothing in Not yet specified or Out of scope changed.

2026-12-15: t58 closed (#528): `plan-apply` and `implementation-review record` take the ledger lock through `lock_ledger` within the same 30 s bound, and the lock holder writes its pid to `outcomes.jsonl.lock.holder`. Filed t61 (the held-lock tests hang rather than fail if the bound is reverted, the reviewer note #528 carried) and t62 (the `greensummit/push-gate` status never posted on #528; it merged on its 10 checks). Nothing in Not yet specified or Out of scope changed.

2026-12-15: t57 closed (#526): `review-brief` never embeds the body of `design-system.every-measure-is-a-token`, only its statement; the cut at "validated by" came from the hand-pasted `interface-review` prompt, not from greenbelay. Filed spare-marmot (afk: re-run the two greentopo checks the implementation review asked for). Recorded in Not yet specified: whether the cut recurs. Nothing in Out of scope changed.

2026-12-15: t53 closed (#520): `plan-review record` takes the ledger lock within a bound and exits 1 naming the holder. Filed t58 (the same bound for `plan_apply` and `implementation-review record`), the follow-up its Resolution left unfiled. Nothing in Not yet specified or Out of scope changed.

2026-12-14: t48 closed (#509): a `fix` rewrite in `dontAsk` goes out as a `deny` with the fix note and the full corrected input, not an `ask` nobody can answer; `allow` was rejected. Filed t59 (what a live default-mode session shows for an Agent launch under `ask` + `updatedInput`), the one item its Resolution left unobserved. Nothing in Not yet specified or Out of scope changed.

2026-12-14: t47 closed (#506): a `Release rerun` workflow reruns a Release run's failed jobs once when every failed job was never given a runner; a real failure is never rerun. Filed t54 (a `workflow_dispatch` dry run), t55 (a `concurrency` key on the run id) and t56 (check the workflow's first real stalled release), the three carried or unchecked items in its Resolution. Nothing in Not yet specified or Out of scope changed.

2026-12-14: filed t53 (`plan-review record` hung on a contended ledger and
left a review's findings unrecorded), from skills t10's closure (its session killed
the command). Nothing in Not yet specified or Out of scope changed.

2026-12-14: filed t51 (pipe-to-tail should exempt `--help`) and t52 (`fixed`
rows are counted only by `status`; the reports need them before any default
moves to `fix`), from greenbelay #503, PR (c) of the fix-stance plan.

2026-12-14: filed t50 (the `marker_changed()` calls in `migrate.rs` that
#497 added have no test) from blue-factory t89's closure.

2026-12-14: filed t57 (afk, greenbelay: `review-brief` may cut a rule's list short when it embeds it), from decisions f65's Resolution: the rule's exemption list is whole in the source, and the cut was not reproduced on a brief with no diff. Nothing in Not yet specified or Out of scope changed.

2026-12-14: t46 closed (#492): CI needs no change; a release whose macOS job
was never given a runner stalled 3 times in 67 attempts. Filed t47 (rerun it
once, automatically). Not filed: a Release `x86_64-apple-darwin` build on an
Intel macOS runner, whose queue is unmeasured and which t46 only names.

2026-12-13: t43 closed (#483): the roll-up's `E` line names the records folded
at `W`, so each record in a split second counts once. Filed t44 (the 256-digest
cap truncates silently, carried from the plan's review). Not filed: the
plan's readability nits, and the accepted residue (byte-identical lines in one
second, a second over 256 records), which the t43 Resolution already records.

2026-12-13: filed t43 (the roll-up watermark is one second, so records
from the same second split across a rotation miscount) from the inbox. Not
filed: the inbox line that CI's full-suite `cargo test` has no `--locked`.
t34 settled it, because job `msrv` runs `cargo check --workspace --locked`
on every PR and is never skipped.

2026-12-12: t39-ruling-none-dash-paren-curly closed (#466): no follow-up is
filed from its answer. Its known cost, a false hit on `none (or few) of the
paths…`, is counted as `contradicted=` in the journal excerpt.

2026-12-12: t39-registry-lag-length closed (#465) and was renumbered t42: its
id clashed with t39-ruling-none-dash-paren-curly, whose session is still open.

2026-12-12: t36 closed (#461): `Reviewed::disposed` drops a ruling whose
clause contradicts its verdict, so no record is written for it. Filed t39
(none-dash, none-paren and curly quotes), t40 (`does not read stdin`) and t41
(rescan the ruling files with the final rules). Not filed: greenpiste and
amont-agent write the "unruled" `fine` form too; their follow-ups maps are not
checked out on this machine, so their tickets wait for a session there.
Open tickets with dates: t21 and t24 are due 2026-12-14, t31 on 2026-12-16.

2026-12-12: t41 closed (#469): the final t36 rules drop 29 `violation` and 19 `fine`
records from the local ruling files since 2026-11-13, as the greenspotter
ticket counted. t36's scan line (31 and 22) was a first-rules count; its
Resolution needs that correction, recorded in t41's Resolution, not in the
closed t36 file. Nothing new filed: the `unruled` `fine` records of greenpiste
and amont-agent are still not filed here, as above.

2026-12-14: t24 closed (#498): 0 misses in the only 14 h the journal holds
(17 passes, 0 approval holds in `-wt-t…` worktrees); a miss leaves no journal
trace, so no visible-miss change is filed and the 0 is a floor. Filed t49
(the journal's approval deny carries no cause: 7 `-wt-f…` holds cannot be
told from a miss).

t13 is checked by cross-compiling only, never on a real Windows host.

2026-12-17: t66 closed (#551): `worktree start|finish` name the verb with an
enum and return a typed `GitError`; exit codes, stdout, stderr and JSON are
unchanged. Filed t71 (the fetch-timeout, add-refused and unreadable-probe
paths' `detail` is never checked against a failing git). Nothing in Not yet
specified or Out of scope changed.

2026-12-18: filed t74 (advise `greengate slot run --detach` after a `slot run`
exit 75 and on a heavy `now` run), from greengate host-slot-admission t41.

2026-12-21: filed t83 (lift the `held:` lines on the harness-change cause follow-ups, now that blue-factory t98 closed as option A, `afk`). Nothing in Not yet specified or Out of scope changed.

2026-12-23: filed t104 (afk, a `board` flag that skips the sibling plan scan, proposed `--no-siblings`), a leftover of greengate f93 (greengate#834): the scan takes most of the board's 50 to 64 s on a loaded host, and the worktree sweep never reads its rows. Nothing in Not yet specified or Out of scope changed.

2026-12-23: t97 closed (#625): the output-audit probe table has a probe for each dump class and every kind, and `every_reported_class_has_a_probe` fails naming a class that has none; the digest moved once, so the next recount over `2026-W51.fp.json` needs `--rebaseline`. Filed t106 (afk, give the worktree tests that are not about the timeout a longer fetch deadline, from t97's session: `a_refused_worktree_add_carries_git_stderr_in_detail` is flaky under load). Nothing in Not yet specified or Out of scope changed.

2026-12-23: ornery-bluff closed (#644): a land refusal's journal tag is parsed once into a `RefusalKind`, so it only says `behind-base`, `foreign-tip` or `other`. Its leftover, the four worktree signal tests failing when SIGINT is ignored, is the open t99; its fix (reset SIGINT to the default before exec, as `tests/review_brief.rs` does) is recorded there, not filed again. The second leftover, the `greengate slot run --detach` SIGINT check, is filed in greengate's follow-ups map. Nothing in Not yet specified or Out of scope changed.

## Not yet specified

- Whether the resume check should also read `implement <plan> in <repo>`
  prompts, and which record a plan maps to.
- Whether the `interface-review` cut of `design-system.every-measure-is-a-token`
  recurs. If it does, the exact text pasted into that agent's prompt is the
  evidence to capture: greenbelay does not produce that text (t57).

## Out of scope

- Nothing.
