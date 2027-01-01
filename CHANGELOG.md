# Changelog

## Unreleased

patch: `push-browser-check` no longer counts a `browser-check` report that stopped at a login (`not checked: login required (<url>)`, or a `hand-off:` to `chrome-pilot`) as a check of the pushed tree; it journals `check=login` and asks for a check of the routes that render without a login, or the plan's `## Browser check` `none: <reason>` (follow-ups f511).

patch: `plan-panel` reads a `### Phase <n>` heading under `## Phases` as a phase, so such a plan is seated from the files it names, and a plan with no phase read is told the two accepted forms; a heading plan reviewed before the upgrade can be asked for a delta because its slice sha can move (follow-ups f442).

patch: a code-review refusal for a missing profile, or for a `rework` with no counted delta, ends by saying which lines the launch prompt must open with, so a brief kept in a file can count, and each `rework` line names its `--profile` role (follow-ups f453).

## v6.40.0

minor: new rule `review-without-features` (`deny`) refuses an `implementation-review` launch or `SendMessage` resume on a repository with `features/` when neither the message nor a file it names has the line `# Features for the changed paths`; `install` adds a `PreToolUse` block for `SendMessage`, so run it again. `review-brief --interdiff` writes a degraded features block where git cannot list the changed paths, and `unmapped:` (with `features-unsynced`) no longer counts `features/`, CI and tool directories, or build and repository configuration files.

minor: `push-preview` reads a plan's `ticket:` at the pushed commit, so a `ticket:` added in a later commit covers the push and one removed later no longer does; the plan is still the first one the branch adds, and its `## Preview` section is still read as first added. On a `prog/<slug>/<id>` branch the remedy is a new commit that adds the line, or restores a deleted or renamed plan, with no fixup, rebase or force push (follow-ups f426).

## v6.39.0

minor: clear-relay 0.5.0 runs a handoff prompt that is one slash command (`/loop …`) as that command after the clear, where the host refused it as text; it never runs `/clear`, `/reset`, `/new`, `/exit`, `/quit`, `/resume`, `/continue`, `/login` or `/logout`. Its log lines carry `v: 1`, and the `clear`, `submit` and post-clear `failure` lines name the `successor` session, so the relais watch no longer takes a live cleared session for gone; a failed relay's log is settled by the next turn or clear (`disarm` `moved-on`), and every failure also goes to the UI log (follow-ups late-buckle).

patch: an implementation-review pass no longer carries over a change to a root `CLAUDE.local.md` or `AGENTS.override.md`, and the root rule files, `.adr/` and `.claude/` now match in any ASCII case (`claude.md`); a repository tracking such a file is asked for a review again, once (follow-ups oaken-skiff).

## v6.38.0

minor: greenbelay reads the `greenlift` spelling beside the `relais` one of every name it reads from relais: the `mcp__greenlift__*` tools (`install` adds a second `PreToolUse` block for `mcp__greenlift__run`; run it again to get it), the plugin's messages, the `greenlift-reviewer-*` and `greenlift-review` agents, the `greenlift programme`, `status` and `events` commands, `greenlift.toml` (`relais.toml` is read only when there is none), and `greenlift` or `relais` as one repository name in a ticket key and a ticket's `repos`. Where both are present greenlift wins (follow the relais rename, relais-modularise pale-glen).
patch: the journal excerpt of a denied land the gate refused says `land-refused=behind-base`, `foreign-tip` or `other`, no longer the first word of a free-text reason (`land-refused=the`); the denial's wording is unchanged (follow-ups ornery-bluff).
patch: implementation review matches agent guidance names in any case, `AGENTS.override.md` counts, and every `claude*.md` counts (`claude-notes.md` too), so a branch listing one under `docs/programmes/` is asked for review again (follow-ups epic-basin).
patch: `push-preview` no longer counts `*.server.cts` and `*.server.cjs` as interface, like the other `.server.` modules; a plain `.cts` or `.cjs` file still counts (follow-ups f373).
patch: `push-preview` counts both paths of a renamed file, so moving a browser module to a path it does not judge as interface (`*.server.*`, a test path) is flagged, as deleting it is; a user's `log.follow` no longer hides a renamed file's addition (follow-ups f374).
patch: `pnpm-store-prune` reads past the option words that follow a `-c` cluster, so `bash -c -O extglob 'pnpm store prune'` fires (follow-ups t101).
patch: the session-start inbox notice says to file a line with `relais programme new-ticket <slug> --name '<name>'` (relais v0.117.0 or later), which allocates the ticket's id, and to copy the line's text into the ticket and commit it before removing the line; it no longer leaves the id to the session (follow-ups pliant-crow).
patch: `GEMINI.md` counts as agent guidance: `agent-guidance-written` advises on a write to it, `agent-guidance-shape` holds it to the 8,192-byte budget, and a changed root `GEMINI.md` is a changed rule file, so an implementation-review pass no longer carries over it. In a repository with a root `GEMINI.md`, a push that relied on a review pass carried over by patch is asked for a new review, once (follow-ups t100).
patch: clear-relay also says so when the handoff that ends an answer runs over several lines (a prompt that wraps, or a backticked prompt on the line after `next:`): one `near-miss` log entry and a toast, `not armed, the handoff runs over several lines`, and nothing armed. The line's grammar is unchanged. The plugin is 0.4.0, so `greenbelay install` refreshes a cached 0.3.0, which holds no near-miss code (follow-ups f364).
patch: the `output-audit --fingerprint` probe table has a probe for every class the audit reports, and a test fails when a class has none; no command is classified differently, but the recipe's digest moves once, so the next recount over an existing sidecar needs `--rebaseline` and its counts stay comparable (follow-ups t97).
patch: `output-audit` keeps SIGPIPE ignored, so a closed stdout before its first write ends with exit 0 after the `--fingerprint` sidecar is written, not a kill by the signal (141) that reported a recorded run as failed; its help, notes and errors no longer panic on a closed stream (follow-ups t94).
patch: `change-cause` runs on every greenbelay pull request from the released 6.37.0 binary and refuses a harness `fix` that names no cause, and a monthly workflow recounts the verdicts of the merged PRs (follow-ups t91).

## v6.37.0

patch: `pnpm-store-prune` reads the script after the value of an option in a `-c` cluster (`bash -cO extglob 'pnpm store prune'`), not the value itself (follow-ups t90).

minor: `greenbelay change-cause` checks that a `fix` to a harness part (a hook or guard rule, a skill, an agent, a gate, always-on text) names `Cause:` and `Target:`, or `Exempt: <reason>`, in the PR body or a changed plan (ADR-0079); exit 1 refused, 3 on an I/O or git failure. Over the 112 fix PRs of 2026-11-21 to 2026-12-21 it refuses 31, two of them false positives; it is not wired into any gate (follow-ups t86).
minor: `greenbelay output-audit --fingerprint FILE [--rebaseline]` records the counting recipe (a digest of the dump classifier's answers on a probe table, the thresholds, the window rule) in a sidecar and refuses a run whose recipe differs (exit 3, nothing on stdout, nothing written); `--rebaseline` keeps both recipes. `--json` gains a `fingerprint` key only with the flag. Exit codes: 0 ok, 1 transcripts or sidecar error (a write failure still prints the audit), 2 usage, 3 recipe differs. No lock: concurrent runs may lose a run entry (follow-ups t87).

patch: the `pnpm-store-prune` advice names the heal script by absolute path (`node <greenrack>/scripts/pnpm-store-heal.mjs --check`, then without `--check`), resolved as plan review resolves `repos=` names (`greenbelay.plan-review.greenrack.path`, else `<plan root>/greenrack`), shell-quoted, and only when the script exists; otherwise it says where it looked and the `git config --global greenbelay.plan-review.greenrack.path` line to set (follow-ups t82). The plan-root resolver moved into `greenbelay-guard::plan_root`; `plan_review` re-exports it.

patch: on Windows the `pnpm-store-prune` advice quotes the heal-script path in double quotes (`"` doubled), which cmd and PowerShell read; macOS and Linux keep the single-quote form (follow-ups t88).

patch: the session notice keeps five lines of `greenspotter size summary` (the shell line made it five) and ends with `… N more line(s) not shown` when it cut any (follow-ups f313).

patch: the push check takes a branch's code-review requirements from the plans whose front-matter `branch:` names it, not from every plan it edits, so a front-matter rename in an unrelated plan owes none of that plan's reviews (follow-ups f298); with no plan naming the branch, or a destination outside `refs/heads/`, every changed plan still counts. Skipped plans are journalled as `push-plans-narrowed`. A digest carried from before this change fails to match once.

patch: `greenbelay plan-apply` lists the completed roles in backticks, sorted once, when no completed review matches the plan body; `resolve_role` is crate-private.

patch: `greenbelay rulings` takes a bare `--`, writes a non-UTF-8 file name as raw bytes (`--json` exits 1 naming it instead of converting it), and prints absolute paths under a relative `CLAUDE_CONFIG_DIR`.

## v6.36.0

minor: a code-review profile pass also holds over a rule change that leaves the rules that seat judges in full, and every rule file outside `.adr/packs/`, unchanged (ADR-0118): journalled `reviewed-by-patch-rules-moved` with the role and `standing=carried-judged-rules-unchanged`; a pass filed before this change needs the exact rules, and the implementation review never carries over a rule change.

minor: a review pass also holds when only markdown under `docs/programmes/` changed (ADR-0118): a records-tolerant patch key filed under `by-records-patch/`, journalled `reviewed-by-patch-records-moved` or `overruled-by-patch-records-moved`, for implementation-review and each code-review profile; a non-100644 or type-changed entry under `docs/programmes/` gives no key.

## v6.35.0

minor: the guard judges a `greengate land` / `amont land` whose dry run is refused but names a push (branch, remote, pushed sha, `refs/heads/` destination), since a refusal such as `behind-base` depends on remote state the real land re-reads: the push gates (implementation review, preview, browser check) run on it as on a land that would push, `land --force` and `-f` are asked and memoised apart, and a denial leads with the gate's refusal and its fix (`git rebase <base>`, then land again). A refusal that names no push still reads as refused.

minor: `foreground-poll` names the verb for what the loop waits on, read from the loop's text: `greengate ci wait --pr N | --run ID | --sha S`, `relais wait run <id>`, `relais programme wait`, `greengate land --wait`, `greengate slot run --wait`; a loop over a Claude task's `.output` file is told the completion notice arrives on its own; any other wait keeps the background advice. It names, it does not rewrite (bounded-waits t07).

minor: `heavy-build-unqueued` advises `<gate> slot run --detach -- <cmd>` (queue as a background worker, log path printed, exit 0) after a ceiling (exit 75) and on a heavy `slot run --now` (follow-ups t74); `--detach` only to a gate at greengate 6.16 or newer.

## v6.34.0

patch: a `git push` whose every destination is under `refs/programmes/ids/` and whose source is a parentless empty-tree commit is a ticket-id reservation that needs no implementation review, preview or browser check; any other non-branch, non-tag destination stays unresolvable.

patch: `GREENBELAY_WORKTREE_FETCH_SECONDS` bounds the fetch of `greenbelay worktree start|finish` in tests (follow-ups t71), a test bound, not a supported setting: unset, zero or malformed keeps 60 s. Tests now drive a failing git through the fetch timeout, a refused `git worktree add` and an unreadable `git status --porcelain`, and pin each `detail` in the JSON and on stderr.

minor: `plan-panel` reads its command line in one pass over one flag table (follow-ups t69): `--` ends the options on every mode, a lone `-` is a file name (never stdin), `--round` is a typed value, and an unknown option now exits 2 with `unknown option <flag>` and the usage with or without `--seats` (outside `--seats` it was a read error, exit 1). Help still wins over every other flag and error; the seat output and the open-choice JSON are unchanged.

fix: `greenbelay worktree start` and `finish` kill the whole process group of a timed-out `git fetch` (60 s), board (120 s) and interrupt-cleanup git call (10 s, 120 s), not the direct child alone (follow-ups t65). Each runs in its own group, a grandchild holding the output pipes can no longer outlive the deadline or hang the cleanup, and a timeout still reads `timed out after 60s`. Both verbs install a signal handler before their first fetch: SIGINT, SIGTERM or SIGHUP during fetch or the board kills the running group, writes `greenbelay worktree: interrupted; stopped the running git or board` to stderr and ends the verb by that signal (with nothing running it writes nothing, as before).

minor: `plan-review section <plan>` fills the `📍` counts line and the `**Verdicts:**` line of a plan's `## Review panel` from `counts=`, the top recorded round's verdicts and the ledger (mechanical-verbs t13): counts in words, `Panel:` roles with their model, verdict counts, `carried` and `words A → B (×ratio)`. It never writes the Decide or Changed-by lines: a missing one is named in `{"open":[…]}` on stdout (exit still 0). `--next <action>` beats the line's own `next:`. The write is atomic and keeps the mode and line endings; the body sha does not move. The `remove`/`merge` clause is left to the agent (the ledger records no finding kind).

minor: `greenbelay worktree start` and `finish` take `--dry-run` (follow-ups t64): every check before the mutating git call runs and nothing is created or removed. A pass exits 0 with status `dry-run` and reason `would start` or `would remove` (`finish` adds `would_delete_branch`); path mode prints one `would …` line, never a bare path; a stop keeps its exit code and reason. `start` also checks the base commit (exit 2). Git's own refusal at `worktree add|remove` and `start`'s bootstrap, tree and pack stops are not predicted; the fetch still runs and moves remote-tracking refs only.

minor: `plan-panel --seats --round <1|2> [--brief --terms <words>] <plan.md>` prints the seat prompts of a panel round (mechanical-verbs t11): per seat a `=== <agent> [--lang l] [--slice role] ===` header, the review block as `plan-sha --block` prints it, `Round N.` and the fixed prompt tail (round 2 adds the line naming the round-1 findings and the plan diff, which stay the agent's). `--brief` prints the shared brief once first (panel line, each repository's top level, the decisions greentopo names for the plan title and `--terms`, the files the Phases name with line counts) and puts a `{shared brief}` slot in each seat; a source that cannot be read is an `unavailable: <source>: <why>` line, also on stderr. A missing `--round` or `--terms` is an open choice: one JSON line on stdout and exit 3. `GREENBELAY_BRIEF_DEADLINE_MS` shortens the 10 s per-command deadline (tests).

minor: `plan-panel --write-comment [--repos a,b] [--adds=x,y] <plan>` writes the machine comment as the plan's last line (mechanical-verbs t12): `repos=` and `adds=` are yours (a bare refresh keeps the comment's own, `adds=` unexpanded), `reviewers=` (every role of the full panel) and `body-sha=` are computed as `plan-panel` computes them, so the plan-review-panel hook accepts the plan as written. The plan's `plan-id:` and the comment land in one atomic write under the ledger lock (`plan_id::ensure_with`); on any failure nothing is written. Stdout is the comment line alone; exit 0 written or already current, 1 the panel cannot be computed or the plan changed, 2 usage.

minor: `worktree start` removes its half-made worktree and branch when SIGINT, SIGTERM or SIGHUP arrives after `git worktree add` (exit 130, `reason: interrupted`, `worktree_removed` and `branch_removed` in the JSON); the setup argv now runs in its own process group (a step that reads `/dev/tty` no longer shares the terminal's foreground group), killed whole on an interrupt or its 600 s timeout. Git refusing the removal keeps the tree and names `finish --abandon`; each cleanup step is bounded (10 s, 120 s for the worktree removal), and a second signal skips the steps left.

minor: `plan-review record` takes the dispositions as flags (mechanical-verbs t05): `--accept`, `--reject` and `--decision` list `role#n` (repeatable), `--note role#n=text` keeps a reason; severity and number come from the reviewers' own output in the transcript, stdin is not read. A finding no flag names is printed as `{"open":"role#n","severity":…}` on stdout, nothing is written and the exit is 3; a `role#n` that names no finding or sits under two flags is exit 2; exit 1 means every row was already recorded. The stdin form reads `rejected: why` as `rejected` plus a `note` on the row. `plan-apply --accept role#n,...` names the accepted findings by flag, and `plan-panel --code-review --repos a,b` reads the repositories before the plan has a machine comment (a comment that differs wins, exit 2).

## v6.33.0

minor: new `greenbelay worktree start|finish` (decisions mechanical-verbs t03). `start <repo> <slug> --branch B [--ticket K] [--base origin/main] [--no-bootstrap] [--json]` fetches, reads the board, stops with exit 1 and the overlapping entries when work is already in flight on the branch or ticket, adds the worktree with `--no-track`, bootstraps (the `relais.toml` default-profile setup argv, else a lockfile table flagged `detected`) and checks the tree and the pack. `finish <path> [--abandon] [--json]` removes a worktree only when its branch is merged (an ancestor of origin's default branch, or the board's squash-merge verdict), its tree is clean and no session owns it; `--abandon` needs a clean tree whose commits are all on a remote. It never passes `--force`, and deletes the branch by `update-ref -d` guarded on the judged tip. Exit 0 done, 1 stopped on a judgement, 2 refused, 3 fetch or board unavailable; stdout is the path, or one JSON document with `--json`.

minor: `plan-panel`'s `counts=` gains `custom-code:<phases|->` (phase numbers joined with `+`) and `stock-option:yes|no`, between `steps` and `merge-candidates` (follow-ups f245): the trigger of `change.custom-code-names-its-stock-option` (ADR-0106) for the backend seat. A phase counts when it names a `.sh`, `.py`, `.ts`, `.go` or `.rs` file outside test and fixture paths, or a Dockerfile; the seat decides whether the file is new. The `Counts` JSON gains `custom_code` and `stock_option`. Readers take keys by name.

minor: the weekly roll-up (`greenbelay rollup`) and the `harness.fire` beacon count the correction rows of a rule at stance `fix` (follow-ups t52): `firings` and `rate/1000` include `fixed` and `fix-dropped`, `--json` gains `fixed`, `would_fix`, `fix_dropped` and `fix_failed`, and `fixed` and `fix-dropped` beacon as `warn` (the verdict enum is unchanged); `would-fix` and `fix-failed` beacon nothing.

fix: `pipe-to-tail` no longer fires on the help of a mutating command: `amont land --help 2>&1 | head -40`, `git push -h | head`. Whole unquoted `--help` and `-h` tokens before `--` are exempt, like `--dry-run`; a quoted one, a cluster such as `-ah`, or one after `--` still fires. `-h` taken as a flag's value (`git commit -m --help`) is exempted too, a known miss.

minor: `pipe-to-tail` can hold stance `fix`: each pipeline it fires on runs as `( set -o pipefail; <pipeline> )`, so a failed push reports its failure, and the note says the exit status is now the pipeline's last non-zero one. A pipeline inside a substitution, one holding a `cd`, an `exec` or a bare assignment, or one whose sink can close the pipe early (`head`, `grep -q/-m/-l/-L`, which would turn a good push into a SIGPIPE 141) is refused as before. The rule stays at `deny` and journals `would-fix`. A rewrite that cannot be made at `fix` journals `fix-failed` beside its refusal. `greenbelay status` now counts `fixed`, `fix-dropped`, `fix-failed` and `would-fix` per rule, and the roll-up keeps those records when it folds the journal. `Rewrite::Command` now carries the rewriter as `run` and the note's `effect` clause. A sanitized replay of 374 real firings (`crates/greenbelay-guard/tests/fixtures/fix-backtest.jsonl`) checks that every rewrite of the three Bash rewriters stops the rule firing.

minor: the beacon spool ring keeps 32 rotated generations, not 4 (blue-factory t90): at most 33 MiB on disk, about 75 hours of a busy laptop (0.44 MB an hour) instead of 11, so a sender down over a weekend loses nothing. `greenbelay doctor` says `N rotated generations (keeps up to 32), oldest <age>`.

minor: `agent-preferred-model` can hold stance `fix`: an `Agent` or `Task` launch that would be advised sets the definition's `preferred-model` as `model` through `updatedInput` (`allow` only in `bypassPermissions`, `ask` otherwise), keeps every other field, and notes the model chosen and the `model-fallback:` way out. A preference the tool does not take (not `sonnet`, `opus`, `haiku` or `fable`) is refused instead. The rule stays at `advise` and journals `would-fix`. `Rule.rewrite` is now an enum (`None`, `Command`, `InHook`) and `Stance::refuses()` names the refusing stances.

minor: new stance `fix` (`observe < advise < fix < deny`): a rule with one known correction rewrites the command through `updatedInput` instead of refusing it (`allow` only in `bypassPermissions`, `ask` otherwise), journals `fixed` (or `would-fix` before a rule is set to `fix`), and falls back to a refusal when the rewrite fails. First rewriters: `glob-in-flag-value`, `equals-separator`, only under zsh or bash; any other shell (PowerShell included) gets neither rewrite nor refusal. An explicit `stance deny` stays a refusal; `git config --global greenbelay.<rule>.stance deny` restores the old behaviour, and every fix note now names that `--global` command (a plain `git config` in a repository writes a key the stance reader never reads).

patch: the roll-up says when its `E` line is cut at 256 digests: a rotation whose fold cut it writes `rollup-capped - - - edge-capped-<n>` to the journal (`n` digests cut, so up to `n` records in the watermark second may count twice if it splits again). It is informational: the counts are written, nothing is lost, session coverage does not restart, and there is no stderr output or exit-code change (follow-ups t44).

patch: `plan-review record` and `plan-apply` with no `--transcript` skip, unparsed, every transcript whose bytes do not name the plan in a review block (`path=<plan> sha=`), searched in 1 MiB chunks. A no-match lookup no longer parses every 7-day transcript and side transcript. A plan path that is not plain ASCII, or holds `"` or `\`, is parsed as before. Output and exit codes are unchanged (decisions follow-ups f172).

minor: a new rule, `handoff-claims`, checks a handoff before `/clear`. On a Stop whose last message carries `safe to /clear`, the `## Handoff` of each file the turn wrote and the `next:` prompt are read for claims (a backticked path, an absolute path, a commit); a path that does not exist or a commit that `git rev-parse --verify --quiet --end-of-options <sha>^{commit}` does not resolve (exit 1) is named in a note to the person, with the file to fix. It ships at `advise` (ceiling `deny`, capped at `advise` in a continued turn) and journals every checked handoff, so a dated count can decide `deny`. `BoundedFailure::Exited` in `greenbelay-guard` gains `code: Option<i32>`, git's exit code (`None` when git could not start or a signal ended it) (follow-ups f96).

## v6.32.0

patch: a push the `implementation-review` hook cannot read now gets a remedy that fits the refusal instead of "launch an implementation review": rerun the land alone in the foreground, use the detached land for a background one, the bare wait for a wrapped wait, and never a rebuilt command that would drop a flag. A missing code review names each profile's `review-brief --profile` command, and the main remedy names `review-brief` instead of `tree-sha --block`. What is refused is unchanged.

patch: clear-relay says so when an answer's last line opens `safe to /clear; next:` but does not arm (no backticks around the prompt, an empty prompt, or over 2000 characters): one `near-miss` log entry with the reason and a toast, and nothing armed. The line's grammar is unchanged (follow-ups f70).

minor: `greenbelay rulings [--json]` names the ruling files (`<config dir>/greenbelay/rulings/<repo>.jsonl`), one path per line, or `{"schema": 1, "files": [...]}`, sorted; read only (no file is opened), none and exit 0 when there are none, exit 1 when the directory cannot be listed. It is the published query the weekly retro reads instead of globbing the directory (decisions ADR-0088, follow-ups f220/f223). Documented in `docs/implementation-review.md`.

patch: `plan-apply` and `plan-review record` take the agent's name where it names one role (`plan-review-unix` for `unix`, `plan-review-language` or `language` for the one `lang:<x>` reviewer), and a role they cannot map is refused with the roles that completed; `record` resolves every role before writing a row. A bad `disposition` says the finding is named by its number in `n` (follow-ups f49).

minor: `push-preview` on a drive's `prog/<slug>/<id>` branch whose first plan names no `ticket:` now says so and gives the plan as the fix: add `docs/plans/<date>-<slug>.md` with `ticket: <repo>:<slug>/<id>`, or, when the branch already has a plan, add the line in the commit that added it (`git commit --fixup` and an editor-free `rebase --autosquash`, since the programme pass reads the plan as that commit wrote it), then land again. It no longer prints the person-approval remedy a drive cannot follow; the journal excerpt is `ticket-plan-missing <branch>`. `greenbelay-process`'s `preview::Needs` gains `TicketPlan` and is no longer `Copy` (follow-ups t33).

minor: two published queries replace the weekly retro's reads of greenbelay's stores (decisions ADR-0088, scheduled-retro t03). `greenbelay flagged-sessions [--days <n>] [--json]` ranks the sessions of the last days by the deny and advise firings they were shown, with their transcript. Each fold now also writes per-day session rows (`D`, and a `T` coverage row) into `rollup.log`, kept 35 days, so the answer outlives the journal's three days; `complete` says when the counts do not reach the window's start. `greenbelay harness-review --reviewed [--json]` lists the past reviews and the models they covered, read only. Both print `schema` 1.

minor: `greenbelay owner claim --ticket` (and `release --ticket`) run from a repository's main checkout act on the ticket alone and leave the checkout as it is, saying `main checkout left as it is (ticket only)` on stderr; from a linked worktree nothing changes. `owner claim` and `release` name the session by `CLAUDE_CODE_SESSION_ID` when it is set, so a claim made just after a `/clear` records the current session, not the one the registry still names. The PostToolUse observer of `relais programme claim` is gone: relais 0.108.0 and later run `owner claim --ticket` themselves; with an older relais, run `greenbelay owner claim --ticket <repo>/<prog>/<id>` from the owning session. A checkout record an earlier ticket claim took from the main checkout lapses when its session ends or goes stale (follow-ups t32).

## v6.31.0

minor: a `harness.load` beacon carries `machine`, `sha256:` of a random 32-byte salt that greenbelay makes once per install, after consent, in `machine.salt` beside the spool (never a hostname or a hardware id). Deleting the file makes a new identity; an unusable salt omits the field. The vendored beacon contract moves to governance-contract v0.3.0 (blue-factory t77).

## v6.30.0

minor: a new rule, `features-unsynced`, counts the pushed branches that change code a feature under `features/` owns and no file under `features/`. It ships at `observe` (ceiling `advise`) and prints nothing: each push of a branch in a repository with a feature map journals `watched`, `synced`, `unowned` or `unverifiable` per pushed branch, and `docs/features-unsynced.md` gives the per-branch count. This is the t06 sync count ADR-0093 decided, which was never built (feature-map t25).

## v6.29.0

minor: the features block now sits right after a review brief's header lines, before `## Plan`, where a windowed read reaches it; on relais #765 it was at line 1751. `review-brief --interdiff` delta briefs carry it too, built from the whole branch. In a repository whose pushed commit keeps `features/`, the `implementation-review` push check holds an approving review whose result has no `Drift: <n> findings, <k> root decisions` line, once per tree: a second approving review of the same tree without it passes. Each check is journalled `drift-checked tree=<short> drift=<n>/<k>|missing outcome=held|passed` (ADR-0099, feature-map t22).

## v6.28.1

patch: internal tidy of the bounded runner, no output change. `greenbelay-process` (published only for `greenbelay` to build against) narrows `features_block::Program` to crate-private and `features_block::program()` to module-private, and its generic `run_bounded_for` now lives in `bounded_run` with that module's own error (follow-ups t30).

patch: the features block in `review-brief` no longer lists test code as `unmapped:`. A changed path with a `tests` directory among its segments, or a file named `tests.rs`, now counts under `excluded`, beside `docs/`, `changes/` and `.adr/`: a feature map maps product code only (feature-map t23).


## v6.28.0

minor: `home-fingerprint-drift` counts a known writer's upkeep instead of listing it: a Claude Code plugin refresh of the two plugin JSON files, and `[branch]` tracking or greengate's `trusted` and `knownidentity` keys in `.git/config`. With nothing else changed it says `Nothing to restore.` and gives no remedy. The remedy now also sets `CLAUDE_CONFIG_DIR` for the rerun (follow-ups t10).

## v6.27.2

patch: a degraded features block in `review-brief` now gives advice for its own cause, not the install advice for all of them. An interrupted brief (SIGINT, SIGTERM or SIGHUP) now stops its greencrag child, says so on stderr and dies by that signal; before, greencrag ran on until its deadline (follow-ups t20).

patch: `plan-review record` no longer calls a plan body past the second a round: its stderr messages say `body N after round 2`, and a call that writes rows of several labels lists each with its row count. The `body of round N not saved` note now reads `plan text of <label> not saved`. The ledger rows are unchanged (follow-ups t29).

## v6.27.1

patch: `preview register` binding no longer accepts a page rendered before the call when its mtime fell in the first millisecond of a second: that was read as a whole-second filesystem and compared in seconds only. Seconds are now compared only when the mtime has no sub-second part at all (follow-ups t26).

## v6.27.0

minor: new rule `bot-token-reach`, at `deny`: a Bash command that reads a homelab merge-bot token from the Keychain, or runs `post-review.sh --override` direct or under a pty wrapper, is refused. It reads the whole source, heredocs fed to an interpreter included; commands that only read or print are text. A tripwire, not a control (homelab an-t71).

## v6.26.2

patch: the map read of the preview gate lists the repository-aiming `GIT_*` variables once, and a test now fails when it spawns `git` past its deadline or stops removing them. No behaviour change (follow-ups t23).

## v6.26.1

patch: the programme pass of the preview gate no longer imports `preview` back (the shared helpers moved to `repo_read`), and the wait on the map-read `git` child is bounded by the shared 10 s deadline: a child that exits after it is now a miss (follow-ups t22).

## v6.26.0

minor: the push-preview gate passes, without a question, a UI push whose branch's first landed plan names `ticket: <map-repo>:<slug>/<id>` for an open ticket (listing the pushed repository in `repos`) of a programme map that is approved, standing or legacy on the map repository's default branch (ADR-0098). The pass is journalled `programme <key> status=<s> map=<sha12>` and covers picked-mockup screens too. A named ticket that does not cover the push holds it with `cause:` and `fix:` lines on stderr. The map is read with `git show` at the default branch as last fetched, never fetched.

## v6.25.0

greenbelay 6.25.0: `review-brief` carries a features block from greencrag (feature-map t21).

- **`review-brief` carries a `# Features for the changed paths` block** (feature-map t21, ADR-0093), built from greencrag 0.1.0's `for --json` and `show --json` when the repository has a `features/` directory: matched features with their rules and scenario names, `unmapped:` product paths, and a lead that tells implementation-review how to class drift. A repository with no `features/` sees no change. A greencrag that is absent, fails or times out (10 s) degrades the block to one `unverifiable` line and a stderr notice; the brief still builds. `GREENBELAY_GREENCRAG` names the program. Changed paths are now read with `git diff --no-renames --name-only -z` for both blocks.

## v6.24.0

greenbelay 6.24.0: a release ships `beacon-expectations.toml` beside its manifest (blue-factory t50), and the beacon spool is a ring of generations.

- **The beacon spool is a ring of four rotated generations that greenbelay prunes itself** (blue-factory t42, t43).
  Past 1 MiB `beacons.jsonl` becomes `.1`, `.1` becomes `.2`, and the generation past `.4` is deleted. The 2 MiB drop rule and the "sender removes `.1`" contract are gone, so a collector's filelog receiver can ship the spool and delete nothing. `greenbelay doctor` no longer says `spool full`; it says how many generations exist and how old the oldest is.
- **The rollup keeps `check=` for `advise advised` rows** (follow-ups t19): `rollup.log` gains `K <week> <rule> <check> <arm> <n>` rows and `rollup --json` a per-rule `checks` object, so a recount of a rule at advise needs no journal extract. Counts start at the first fold after the upgrade; older rollups read as before.
- **Emitted beacons are validated against the pinned schema in CI** (ADR-0090, blue-factory t41).
  `tools/beacon-schema`, its own cargo workspace, runs the conformance battery
  and the real `harness.load` and `harness.fire` lines through a Draft 2020-12
  validator; `beacon::rules_sha_of` is the pure core of `rules_sha`, tested
  against the battery's `rules_sha_vectors`. No behaviour change.
- **A release ships `beacon-expectations.toml` beside its manifest** (blue-factory t50): `rules_sha` from `doctor --json`, one `[[expect]]` per rule the release adds over the previous one, and the release fails when the file's `rules_sha` differs from doctor's on a second binary. `scripts/release-expectations.py` writes and checks it.
- **`owner claim` and `owner release` off unix say the owner feature is unix only** (follow-ups t13), not that no Claude Code session was found.
- The plan-review-record hook's ledger-lock budget (2 s) can be overridden
  with `GREENBELAY_HOOK_LOCK_BUDGET_MS`, a test setting in whole milliseconds
  (unparsable keeps 2 s, silently; it only shortens the wait, and `0` tries
  once). The lock-budget test pins it at 200 ms,
  so a loaded host's process start no longer fails it (follow-ups t14).

## v6.23.2

greenbelay 6.23.2: the clear-relay plugin is 0.3.0, so `greenbelay install` refreshes a cached 0.2.0 that cannot read drive lines (relais drive-only t13).

- **The clear-relay plugin is 0.3.0** (relais drive-only t13). Its manifest stayed
  at 0.2.0 when v6.22.0 taught the relay to read drive lines, so a machine
  that installed 0.2.0 kept that cache and logged `named: null` for a drive
  prompt. The new version makes `greenbelay install` refresh it.

## v6.23.1

greenbelay 6.23.1: `review-brief` takes the empty tree as its base, so a first push to an empty origin gets a brief (#375).

## v6.23.0

greenbelay 6.23.0: `land-retry` reads greengate's `answer-needed` (exit 5) as nothing pushed (decisions project-modes t24).

- **`land-retry` reads greengate's `answer-needed`** (decisions project-modes
  t24). A land that exits 5, because a blocking `test-selected` asked which
  tests cover the change, pushed nothing: its receipt is now judged `Held`,
  as `refused` is, instead of `retry-check skipped: a receipt status this
  version does not know`.

## v6.22.0

greenbelay 6.22.0: the clear-relay logs a driver's drive line with its programme and ticket ids, and the clear-at-boundary nudge asks for that line (decisions ADR-0092, relais drive-only t08).

- **The clear-relay and the clear-at-boundary nudge speak drive** (decisions
  ADR-0092, relais drive-only t08). A driver's handoff names the programme to
  drive, never one ticket: `resume <repo> <slug> drive: <id>,<id>`. The relay's
  `submit` log line now records such a prompt as `named: {repo, programme,
  tickets: [...]}`; a list with anything but ticket stems (a trailing comma,
  prose) is `null`, and a one-ticket prompt still logs `ticket`. The nudge of
  `clear-at-boundary` at a command boundary adds that line to its text. See
  `docs/rules.md`.

## v6.21.0

greenbelay 6.21.0: a `harness.fire` beacon carries its call's `tool_use_id` (ADR-0090, blue-factory t40).

- **A fire beacon carries its call's `tool_use_id`** (ADR-0090, blue-factory
  t40). A `harness.fire` spooled from a tool-call hook now holds the payload's
  `tool_use_id`, so the collector joins it to Claude Code's events per call,
  not only per session. An id that is not 1 to 128 bytes of `[A-Za-z0-9_-]`,
  or none, is written as `null` with no message; `harness.load` stays `null`.
  The journal format and the beacon schema are unchanged. See
  `docs/configuration.md`.

## v6.20.0

greenbelay 6.20.0: the board reports a plan's ticket (`--ticket`, `tickets`, a count line), and the new rule `survey-trimmed` refuses a survey cut by `head` or `tail` (decisions ADR-0091).

- **The board reports a plan's ticket** (decisions ADR-0091, plan "A plan
  names its ticket"). A plan on an unmerged branch whose front matter has
  `ticket: <map-repo>:<slug>/<id>` (status `active` or `done`) shows
  `ticket <key>` under its entry, and `--json` gains `tickets: [{key,
  plan_id}]` (a pointer reports its `canonical-plan-id`) and `tip_age_secs`.
  New `board --ticket <key>` (repeatable) prints only the entries holding
  one of the keys; it exits 1, with nothing on stdout, when a requested
  repository or a plan cannot be read. Each repository's text section opens
  with a count line (`4 in flight (3 with a plan), 9 landed in 2d`). See
  `docs/board.md`.

- **New rule `survey-trimmed`, at `deny`.** `greenbelay board`,
  `relais programme frontier`/`list`/`next` and `greengate slots` piped into
  `head` or `tail` are refused: the cut hides rows another session is
  working, silently. Run them bare, or filter with `grep` or `jq`; `pipefail`
  exempts nothing. Demote with
  `git config --global greenbelay.survey-trimmed.stance advise`.

- **Owner tracking is unix only** (6.13.0): elsewhere no owner record is
  made.

## v6.19.0

greenbelay 6.19.0: an opt-in beacon spool (`harness.load` and `harness.fire`, blue-factory t09), and the session notice shows the size summary.

- **The session notice shows the size summary** (decisions code-size-signals
  t10, ADR-0089). In a repository whose `greenspotter.toml` has a `[size]`
  section, the session start adds up to four lines from
  `greenspotter size summary`, each cut at 200 characters; without that
  section no process starts. A missing, failing, empty or slow greenspotter
  (about a second) prints nothing and is journalled once per session as
  `greenspotter-unavailable` or `greenspotter-slow`. Needs greenspotter
  0.22.0 or later for the summary itself. See `docs/session-notice.md`.

- **New: an opt-in beacon spool** (blue-factory t09, ADR-0090). Off unless
  `GREENBELAY_BEACONS=on` and `GREENBELAY_BEACONS_ENDPOINT` are both set in the
  hook's environment (Claude Code strips `OTEL_*`, so the endpoint has its own
  name). Then greenbelay writes `harness.load` at SessionStart (release,
  `rules_sha`, each rule's stance) and one `harness.fire` per firing to
  `~/.claude/greenbelay/beacons.jsonl`, to the governance-contract schema. No
  command, path or excerpt; the repository is hashed. Nothing is sent: the
  sender is a later ticket. Verdicts do not change. `doctor` shows the state.
  Unix only. See [Beacons](docs/configuration.md#beacons).

## v6.18.5

greenbelay 6.18.5: a stale implementation review names the resumed round it dropped (f179), and push-browser-check and plan-apply read revived-only resumes (#356 follow-ups).

- **A stale implementation review names the resumed round it dropped**
  (follow-ups f179). When a `SendMessage` Delta on the pushed tree did not
  count, the `review=stale` reason now says so: `A resumed round was not
  counted: SendMessage <id> to <agent> (<why>).` and its next step (wait,
  or a fresh launch counts), before the delta command. The scanner also reads an answer that
  carries no field it recognises, so such a round is named rather than lost.
  push-browser-check and plan-apply gain `revivedAgentId`-only tests.

- **Fixed: a reviewer resumed with `SendMessage` counts when Claude Code
  answers `revivedAgentId`** (follow-ups f133). Claude Code 2.1.330 and
  later answer some subagents' resumes with `revivedAgentId` alone, no
  `resumedAgentId` (30 of 3,327 answers on this Mac, all in side
  transcripts). The scanner required `resumedAgentId`, so a ticket agent's
  resumed implementation-review Delta was dropped and its push read
  `review=stale` (t25). `revivedAgentId` = the agent now starts the round
  when `resumedAgentId` is absent or null; when present, `resumedAgentId`
  alone decides. The notification must still match. Every reader of the
  resumable scanner gets it: implementation review and its profiles, the
  plan-review panel, push-browser-check and the outcome ledgers.
- **Fixed: `plan-review record` and `plan-apply` find a ticket agent's
  reviewers** (follow-ups f132). Their lookup read only
  `projects/<project>/*.jsonl`; a programme ticket agent's panel runs in
  `<session>/subagents/*.jsonl`, so both exited 1 without `--transcript`.
  Both now read the side transcripts too, rank them as any file, and print one
  no-match line naming the directory searched.

## v6.18.4

greenbelay 6.18.4: `publish-without-skill` reads a subagent's own transcript (#353), and `heavy-build-unqueued` advice names the gate that is here (#352).

- **Fixed: `heavy-build-unqueued` advice names the gate that is here**
  (follow-ups t07). A host with only `greengate` already confirmed the rule;
  its bare-command advice still said `amont slot run`. It now names the gate
  found on `PATH`, mentions `--now` only when that gate is 5.0 or newer, and
  ends a command cut at eight words with `…`.
- **Fixed: `publish-without-skill` sees a subagent's own Skill call**
  (follow-ups f131). Inside a subagent, Claude Code sends `agent_id` and the
  parent's `transcript_path` on `PreToolUse`, never `agent_transcript_path`,
  so only the parent's transcript was read and ticket agents were refused
  even with `merge-when-green` called in the same turn. The hook now reads
  `<session>/subagents/agent-<agent_id>.jsonl`. A pass journals who called
  the skill (`…_by_this_agent` or `…_by_the_parent`). The refusal names the
  window ("this turn or the one human prompt before it") and every
  transcript it read, and says so when the agent's own file was not there.

## v6.18.3

greenbelay 6.18.3: `review-brief` no longer names the retired `GREENBELAY_AVAL` and `GREENBELAY_ADR_LINT` (#350).

- **Removed: the notices for `GREENBELAY_AVAL` and `GREENBELAY_ADR_LINT`**
  (programme topo-spotter-rename t28). `review-brief` no longer reads or
  names either variable; with one set, its output is the same as with it
  unset. A census on 2026-11-28 found nothing that sets them.

## v6.18.2

greenbelay 6.18.2: the old `pre-commit-adr-lint-check` row id is dropped (#343).

- **Removed: the old `pre-commit-adr-lint-check` row id** (programme
  topo-spotter-rename t22). The `greenspotter-written` gate opens only on
  `pre-commit-greenspotter-check`; a repository listing only the old id is
  left alone. A census on 2026-11-27 found none.

## v6.18.1

greenbelay 6.18.1: advice and help text name greentopo and greenspotter (#341).

- **Renamed: advice and help text say greentopo and greenspotter** (programme
  topo-spotter-rename t21). The `aval rule` and `aval relevant` lines the
  written-file rules print are now `greentopo rule` and `greentopo relevant`;
  `rules-sha`, `review-brief` and the `review-brief` errors name greentopo.
  The retired `GREENBELAY_ADR_LINT` and `GREENBELAY_AVAL` variables still print
  their notice and are not read. Repository config moves to greentopo 2.0.0,
  greenspotter 0.20.1 and `greenspotter.toml`.

## v6.18.0

greenbelay 6.18.0: `review-brief` runs `greentopo` (#339).

- **Breaking: `review-brief` runs `greentopo`** (programme topo-spotter-rename
  t16). `GREENBELAY_GREENTOPO` names another program; `GREENBELAY_AVAL` is no
  longer read (no alias) and prints a retired notice. The brief and its errors
  say greentopo (`greentopo_rule`, `greentopo rule <id>`, "greentopo is not
  installed").

## v6.17.0

greenbelay 6.17.0: the write-time hook runs `greenspotter` (`docs/plans/2026-11-25-write-hook-spawns-greenspotter.md`, #337).

- **Breaking: the write-time hook runs `greenspotter`** (programme
  topo-spotter-rename t15). The rule `adr-lint-written` is now
  `greenspotter-written`; it runs `greenspotter check --json -- <path>` and
  `GREENBELAY_GREENSPOTTER` names another program. `GREENBELAY_ADR_LINT` is no
  longer read (no alias). The gate opens on the row id greenspotter's pack
  declares, `pre-commit-greenspotter-check`, and still on
  `pre-commit-adr-lint-check` for a repository the fleet sweep has not reached.
  Journal keys follow the rename (`greenspotter-slow`, `greenspotter-unavailable`,
  `greenspotter-exit-*`, `greenspotter-unparsed`); old `adr-lint-written` rows
  stay as history, and a stance override keyed `adr-lint-written` must be
  renamed. The waiver hint reads `greenspotter: allow <rule-id> -- <reason>`.

## v6.16.0

greenbelay 6.16.0: `pkill-option-after-pattern` refuses an option after pkill's pattern (#335).

New rule `pkill-option-after-pattern` (`deny`): refuses `pkill`/`pgrep` with an option after the pattern (`pkill -f "x" -n`). BSD pkill stops reading options at the pattern, so the trailing `-n` became a second pattern that matched every `login … --noprofile` and closed every Ghostty tab but one on 2026-11-25. Silent where `pgrep -V` names procps (Linux), which permutes its arguments.

## v6.15.0

greenbelay 6.15.0: `heavy-build-unqueued` follows greengate 5.0 (`docs/plans/2026-11-25-now-is-unqueued.md`, #331).

`heavy-build-unqueued` counts `slot run --now` as an unqueued run, and its advice names `--now` as the deliberate way past a stalled line (greengate 5.0 ends a wait on a stall and refuses `--on-timeout run`). `--on-timeout=run` is still recognised for older versions but is never advised. Phase 6 of `docs/plans/2026-11-25-now-is-unqueued.md`.

## v6.14.0

greenbelay 6.14.0: `review-brief` reads the greenspotter names
(`docs/plans/2026-11-25-greenbelay-reads-greenspotter-names.md`, #330).

- **Breaking: `review-brief` spawns `greenspotter` in place of `adr-lint`**
  (programme topo-spotter-rename t13). `GREENBELAY_GREENSPOTTER` names another
  program; `review-brief` stops reading `GREENBELAY_ADR_LINT` (no alias; it prints a
  notice when that variable is set). The candidates reader accepts only `greenspotter.candidates/1`, and rulings are written as
  `greenspotter.ruling/1`; old `adr-lint.ruling/1` rows stay as history. CI pins
  greenspotter 0.20.0 from `greenharness/greenspotter`. The write-time
  `adr-lint-written` hook still runs `adr-lint check` and still reads
  `GREENBELAY_ADR_LINT` (a later ticket).

## v6.13.0

greenbelay 6.13.0: sessions on one task agree on who owns it, with owner
records per worktree and programme ticket, a resume-prompt check, and push
attribution (`docs/plans/2026-11-24-one-owner-per-worktree.md`, #328).

- Owner records under `<data dir>/owners/`: a session's first write in a
  worktree claims it (`git config greenbelay.work-owner.auto-claim false`
  turns that off), an observed `relais programme claim` claims the ticket,
  and `greenbelay owner claim|release|show` does either by hand (exit 3 when a
  live session holds it). Liveness comes from Claude Code's
  `~/.claude/sessions/<pid>.json`, read best-effort at `peerProtocol` 1: live,
  cleared (same process, new session), gone, stale (8 h) or unknown. Claims
  are race-free (`link()`, then `flock` and a re-read).
- `work-owner` (advise, new): a `resume <repo> <programme> <ticket>` prompt is
  told who owns the ticket, by name and UUID, and whether that owner is live
  (message it) or has cleared (do not credit it), with a `WARNING:` note for
  the person; the owner's own process after a `/clear` takes the ticket over.
  New `UserPromptSubmit` context output.
- `work-overlap` names the other session's owner name and ref, and says
  "cleared since, do not credit it" for a cleared owner.
- `greenbelay board`: each worktree shows its owner and state, each branch
  who pushed it last; `--json` gains `owner` and `pushed`.
- `greenbelay who-pushed <branch|sha>`: pushes are recorded in
  `<data dir>/pushes.log` only on publication evidence (a ref-update line, or
  a land receipt that says `landed`); a detached land credits its launcher,
  once.

## v6.12.0

greenbelay 6.12.0 adds `greenbelay rollup`: weekly firings and rates per rule
from the roll-up 6.10.0 started, with each rule's tool calls from the
transcripts; `status` says how far back its counts reach (#325).

- The `Stop` deadline (2 s) can be overridden with `GREENBELAY_STOP_DEADLINE_MS`
  for tests. The `Stop` tests pin it long, so a jammed host no longer turns
  the cap test's fourth boundary into `watched timeout` (follow-ups t05).
- New `greenbelay rollup [--weeks <n>] [--json] [--transcripts <dir>] [-q]`:
  firings per week and rule from `rollup.log` plus the unfolded journal, with
  each rule's tool calls (counted from the transcripts, subagents included,
  frozen for a closed week) and the rate per 1,000. `--json` is
  `greenbelay-rollup-v1`. A rule with no honest tool, a week not stored, or
  the first week when counts start after its Monday, prints `-` / `null`.
  `--weeks` takes 1 to 104 (`--weeks=<n>` too); any other flag is refused with
  exit 2. A roll-up of an unknown format version, or an unreadable one, exits
  1 with no report. A closed week's calls are stored only when every
  transcript file read whole.
- A `rollup-failed` record carries its reason: `lock-busy`,
  `rollup-format-unknown`, `future-ts-<n>` (records stamped a day or more ahead
  of the clock, `n` of them, left out of the roll-up), or an I/O error. The
  roll-up file's rename is now followed by a best-effort sync of its directory.
- `status` reads roll-up plus journal, and its column says `seen, last 4 weeks
  + this week` once the roll-up covers the four closed weeks, `seen since
  <date>` before; a `rollup-failed` record newer than the roll-up is named.
  Shadow rows stay out, and journal records at or below the roll-up's
  watermark are not counted twice.

## v6.11.0

greenbelay 6.11.0 gives `clear-at-boundary` a size kind (ADR-0083): past 400k
tokens a turn hands off mid-phase. It ships at `observe`, and `size-evidence`
keeps what it decides for the follow-up that may move it to `deny` (#321).

- `clear-at-boundary` gains a size kind (ADR-0083): past 400k tokens of
  context (`greenbelay.clear-at-boundary.size-tokens`, at least 200k), a
  `Stop` with no background task and no relais run in flight hands off
  mid-phase at the size stance (`greenbelay.clear-at-boundary.size-stance`),
  at any phase and in a continued turn. It ships at `observe`: the 30-day
  replay fired 2.71 times a day, but 15.5% of fires (the bar is 10%) came
  while a task launched outside the replayed transcript still ran. `deny`
  waits on the 7-day live evidence (follow-up t03). `plan-phases-open`
  stays silent for the rest of a turn the size Continue spoke in. A command
  boundary past 400k is answered at the stricter of the rule's stance and
  the size stance, so the size kind at `observe` never quiets it. Once per turn and per
  100k step, at most 3 per session. A `docs(plan): handoff …` commit is never
  a command boundary. To send the agent on:
  `git config --global greenbelay.clear-at-boundary.size-stance deny`.
- `size-replay [--transcripts <dir>] [--since <day>]`: the size kind replayed
  Stop by Stop over recorded transcripts; the first line says whether the
  bar is met, then the coverage behind it.
- `size-evidence [--days <n>] [--relay-dir <dir>]`: the size decisions, kept
  30 days in their own day files apart from the journal's rotation, each
  handoff request paired with the clear-relay's `submit`; only an unreadable
  relay log counts as missing evidence.
- The corpus case `8145b6c0-1794667260` (a teardown at 518k held on a dirty
  chezmoi checkout) now expects a fire: the size kind drops the
  clean-repository test.

## v6.10.0

greenbelay 6.10.0 keeps weekly firing counts past the journal's rotation, in
`rollup.log`, and makes `status` say where its counts start (#318).

- Journal rotation folds the generation it deletes into `rollup.log`, beside the
  journal: weekly firing counts per rule, kept 104 weeks. The fold is best
  effort: a busy roll-up lock skips that rotation (a journal over twice its cap
  rotates anyway), and a failed fold rotates anyway and writes a `rollup-failed`
  record; so does a roll-up of another format version, which is left untouched,
  and records stamped more than a day ahead of the clock are left out. Counts
  start at the first fold.
- `status`: the journal column reads `seen since <date>`, from the oldest
  record, instead of `seen, last 30 days`: the journal keeps about three days.

## v6.9.0

greenbelay 6.9.0 adds `agent-preferred-model`, which holds a subagent
launch to the model its definition prefers (#316).

- `agent-preferred-model` (advise, ceiling `deny`): an `Agent` or `Task` launch
  whose agent definition says `model: inherit` and `preferred-model: X`, with no
  `model` on the call and no `model-fallback:` first line in the prompt, is told
  to pass `model: "X"`. The definition is read from the repository's
  `.claude/agents`, then the config directory's; plugin-namespaced types pass.
  `greenbelay install` adds the `Agent|Task` PreToolUse matcher.

## v6.8.0

greenbelay 6.8.0 makes `whole-file-dump` judge every dump in a Bash command, so
small files that add up are refused together, and adds Bash dump classes to
`output-audit` (#314).

- `whole-file-dump` judges every whole dump in a Bash command, not only the
  first: the refusal fires when the regular, non-exempt files it dumps
  (`cat small && cat big`, `cat a b c`) add up to over 8 KiB. The right of
  `||` is not charged, and a missing operand, a FIFO or a plan, diff or
  persisted-output file is left out of the sum. The refusal is made once per
  set of paths, with one told key per path, so repeating the command or a
  subset of it passes; the journal has one outcome per command. The sentence
  that promises the repeat now reads "If you need this output in the result,
  repeat this same command unchanged".
  When the command's `||` structure cannot be read, the refusal is capped at
  advice and says so. The multi-file remedy names the largest file and says to
  read the files separately; the sizes and the total in the reason are rounded
  the same way. The text table of `output-audit` dumps now fits 80 columns
  (`persisted` stays in `--json` only).
- `greenbelay output-audit` also breaks Bash file dumps (the `cat`/`sed -n`/
  `head`/`tail` reads `whole-file-dump` judges, read with its own parser) down
  by class: `whole-one`, `whole-many`, `window`, `window-many`, `mixed`, each
  marked `(mixed output)` when another clause also prints. Per class it gives
  the results over 8 KiB, those with long lines, those the Read tool would
  have cut, and the hook refusals: `main_dumps` and `sidechain_dumps` in
  `--json`.

## v6.7.0

greenbelay 6.7.0 labels each rule's replay in `backtest --json` (#311) and
breaks `output-audit` down by command family (#310).

- `greenbelay output-audit` breaks Bash results down by command family (the
  program, plus the subcommand for git, gh, kubectl, cargo and the like), for
  the main conversation and subagents: `main_families` and `sidechain_families`
  in `--json`, the top 15 per context in the text. Only sanitized program names
  are emitted.
- `backtest --json` labels each rule with `replay` (`exact` or `none`) and
  `replay_why` (`not-shell`, `live`, `confirm`, `verify`), and names the
  `version` whose matchers counted. Only an `exact` row is the rule's weekly
  count; the others read 0 or count unconfirmed shape matches. See
  `docs/measuring.md`.
- The `implementation-review` push check also reads the session's side
  transcripts (`<session>/subagents/*.jsonl`), as `push-browser-check`
  already does: a review, a declared profile's review or a rework an agent of
  the session ran itself now counts for the tree it binds. A programme ticket
  agent can therefore review and push its own work (on 2026-11-15 such
  pushes were refused). Side transcripts are read before the main one, so a
  main-transcript verdict for the same tree wins; another session's agents
  never count; an unreadable main transcript is still an error.
- New `tools/measure_fingerprint.py` (Unix only), a stdlib helper that fingerprints the
  recipe of a dated measure (script blob, tool version, source, schema,
  filters, window) in a sidecar JSON file and refuses a run whose recipe
  differs unless `--rebaseline` keeps both. `tools/read-rate.py` gains
  `--fingerprint FILE` and `--rebaseline` (exit 3 on a refusal); without
  them its output is unchanged.

## v6.6.0

greenbelay 6.6.0 adds the `push-browser-check` gate (a UI push carries a
browser check of its own tree, #305), the `secret-read` advice (#304) and the
`home-fingerprint-drift` assertion (#306).

- New advise-only assertion `home-fingerprint-drift`: PreToolUse takes a
  fingerprint (hashes only) of `~/.gitconfig`, the XDG git config, `~/.netrc`,
  `~/.ssh` (but `known_hosts*`), `~/.claude/settings*.json`, the Claude plugin
  lists and the repository's shared `.git/config` before a test, lint or
  build run, or a binary run out of `target/`; the PostToolUse (or
  PostToolUseFailure) names each file that changed while it ran. It never
  refuses, and says that an edit of your own shows too. The watched set is
  the one relais warns about around a run (relais v0.73.0).
- New advise-only rule `secret-read` (max stance advise, so `graduate` cannot raise
  it): a `cat`, `grep`, `cp` and the like of a secret file (`~/.netrc`,
  `~/.ssh/id_*`, `.env`, cloud credentials, private keys), a Read of one, or a
  Grep that prints its lines, is advised once per path and agent, and still
  runs. `curl -n`, `ssh`, `ls`, quiet greps and public keys stay silent. The
  journal keeps the kind and the path, never the command.
  A flag's value is never read as the pattern or the path, a reader whose
  stdout goes to `/dev/null` is silent, and one redirected to a file is
  advised as a copy.
- New rule `push-browser-check` (advise, ceiling deny): a push of a branch
  that changes interface files, in a repository with a user interface, is
  advised unless this session's transcript or one of its side transcripts
  (`<session>/subagents/*.jsonl`) holds a completed `browser-check` agent
  whose prompt carries the pushed tree's `<<<TREE repo=… sha=…>>>` block and
  whose result has a `browser: ` line and a `url: ` line. A pass is remembered
  per tree in `push-browser-check/by-tree/`, a store only the hook writes (a
  write there is refused with its own remedy). A landed, approved plan whose
  `## Browser check` section starts `none: <reason>` passes. Without the
  `browser-check` agent installed it is a gap: said as advice at every
  stance, never held, and `greenbelay doctor` lists it.
  Behind it, `plan_review::side_transcripts` lists one session's side
  transcripts (`plan-time` reuses it), and `push-preview`'s plan-declared
  evidence reader is generalised over the section and prefix with its journal
  detail unchanged.

- The inbox notice at session start stays quiet when its only lines are in a
  take a live session is filing: it no longer prints `holds 0 lines unfiled`.
  The journal line still counts them (session-boundaries t17).
- `clear-at-boundary` now sees a boundary whose step starts with a reserved
  word (`if`, `then`, `else`, `elif`, `while`, `until`, `do`, `{`), such as
  `for w in …; do git -C "$H" worktree remove "$w"; done`. Before, such a
  call was never a boundary. Its `-C` words resolve as anywhere else, and a
  loop variable is journalled `unresolved loop-var` (session-boundaries t25).
- `command -v jq` and `builtin echo` no longer stop `clear-at-boundary` from
  resolving a later boundary's directory (`unresolved not-literal`).
  `command cd …`, `builtin source …` and a wrapped command it cannot read
  still do.
- Past the session's advice cap, a repeated Stop on the same boundary writes
  no second `cap` or `unresolved` journal row.

## v6.5.0

greenbelay 6.5.0 shows the inbox outside a repository (session-boundaries
t19, #296).

- A `startup` or `clear` session start outside any git repository now tells
  the unfiled inbox lines of the checkouts directly under its directory: up to
  three notices in name order, each after `in <name>: cd <path>`, and a line
  counting the rest (`N more repositories hold unfiled lines: a, b, c, …;
  start a session in one to see them`). A directory below any `.git` entry
  is not outside, and a child whose name is not valid UTF-8 or holds a
  control character is skipped. Inside a repository nothing changes.

## v6.4.1

greenbelay 6.4.1 fixes how `clear-at-boundary` resolves a boundary's
`git -C ~/…` directory (session-boundaries t21, #293).

- A `-C` word starting with an unquoted `~`, or with `$HOME`/`${HOME}`
  outside single quotes, resolves against `$HOME` and replaces the `-C`
  chain. Before, the rule joined it to the cwd, so it never checked that
  checkout and counted it clean. Quoted, escaped and `~user` words keep the
  old handling.
- A Stop fixture can freeze the repositories fact per directory
  (`{"per_directory": {…}}`), checked when it loads. Stop 8145b6c0 is now
  a reviewed `nomatch`: 20 reviewed cases, none left unreviewed.

## v6.4.0

greenbelay 6.4.0 adds reviewed corpus cases for rules answered at Stop
(session-boundaries t20, #291).

- A corpus line `Stop <name>` names a fixture compiled into the binary.
  `corpus check` and `graduate` replay it through `clear-at-boundary`'s own
  core at `deny`. A disagreement names the line, the fixture and the reason.
- `explain clear-at-boundary --format cases [--out DIR] [--cases FILE]
  [--sample N]` exports journalled Stops as redacted fixtures. It rebuilds the
  window the hook read, and it is idempotent.
- The journal records the Stop's own `uuid=` for `clear-at-boundary`.
- 16 Stop fixtures from live sessions. `clear-at-boundary` stays at `advise`:
  one reviewed advice missed uncommitted work outside the repositories it
  checks (t21).

## v6.3.2

greenbelay 6.3.2 points the `clear-at-boundary` texts at the agent's Handoff
step (session-boundaries t11).

- At `advise`, the note says the agent hands off by itself at a boundary, as
  the worktree-task skill's Handoff section says. Without that skill, the
  plan or ticket states the next action. Either way the turn ends with
  `safe to /clear; next: …`. The note then asks the person to reply "hand off
  now", where it used to say "write the handoff" (#289).
- At `deny`, the continuation points to that Handoff section and keeps the
  same definition for sessions without the skill.

## v6.3.1

greenbelay 6.3.1 records a plan id for every reviewed body.

- `plan-sha` (every mode, `--block` included) maps the body it reads to the
  file's live `plan-id:`, as `plan-panel` does. A delta round whose reviewer
  blocks were built with `plan-sha` alone, then recorded after the next edit,
  no longer writes `plan_id: null` onto the plan path's old round chain
  (#286). No live id, no entry; stdout and exit codes are unchanged.

## v6.3.0

greenbelay 6.3.0 tells a new session about inbox lines nobody filed.

- At a `startup` or `clear` session start, the session notice adds an inbox
  block. It reads `<git-common-dir>/greenharness/inbox.md` and abandoned
  `inbox.*.filing` takes, and moves nothing. It shows the orphans: lines two
  or more local days old, or lines in a take older than 24 h. It counts the
  fresh lines by session id, and the lines a live session is filing. It
  follows the `clear-at-boundary` stance (`observe` journals only). The read
  contract is `inbox-read/1` in docs/index.md: the filer touches a take after
  moving it.

## v6.2.0

greenbelay 6.2.0 reads greensummit attestations (ADR-0073).

- **Attestations are read under greensummit's names only** (ADR-0073):
  `shipped` reads the `gates` line from `refs/notes/greensummit`, header
  `greensummit-v2`, and no longer from `refs/notes/greengate-attest` or
  `refs/notes/amont-attest`. Provenance records and gate stamps keep their
  names. Install with greengate 4.11.0 or later, which writes them.
- CI verifies with the greensummit Action (`greenharness/greensummit`
  v2.0.0), and `.github/allowed_signers` names the `greensummit` namespace.
- The land guard reads the `greengate land --wait '<receipt>'` command that
  greengate prints, with its path quoted; 6.1.0 held it.

## v6.1.0

greenbelay 6.1.0 reads greengate's detached land (greengate 4.9.0 or later).

- The land guard reads `greengate land --detach` like a foreground land
  (same flags, same review and preview checks), and a lone
  `greengate land --wait <path>` as a wait that publishes nothing.
- The `land-retry` check defers a `running` receipt of a detached land
  instead of judging it half-way, judges a waited receipt on its own
  `judged` and `pushed`, and says when a detached land was launched on a
  commit the guards did not judge.
- New rule `land-detached` (advise): a foreground `greengate land` or
  `amont land` with a timeout of 540 s or more, on greengate 4.9.0 or later,
  is advised to run with `--detach` and follow `greengate land --wait` under
  Monitor.

## v6.0.0

greenpiste is now greenbelay (ADR-0071): one name for the product, the
repository (`greenharness/greenbelay`), the binary, the crates (greenbelay,
greenbelay-guard, greenbelay-process), the Homebrew formula, the environment
variables (`GREENBELAY_*`), the git config keys (`greenbelay.*`), the state
directories (`~/.claude/greenbelay`, `$XDG_STATE_HOME/greenbelay`), the row
headers and schemas (`greenbelay-v1`, `greenbelay-review-*-v1`) and the
plugin id (`clear-relay@greenbelay`). Hook messages read `greenbelay/<rule>`.

- **No alias.** No `greenpiste` or `amont-agent` binary is installed, by the
  formula, the installers or `make install`; the release ships no alias
  archive, and `scripts/release-manifest.py` refuses a manifest declaring
  `bin_aliases`. Hook entries calling `greenpiste` fail until their command
  is renamed: replace the `greenpiste` path in each command of
  `~/.claude/settings.json` with the `greenbelay` one (`grep -n greenpiste
  ~/.claude/settings.json` then prints nothing). `greenbelay install` does not
  recognise them as its own and would add a second handler beside each, and
  `greenbelay doctor` does not see them.
- **No migration from greenpiste names.** greenbelay reads only its own names
  (and, until the 2026-12-13 census, the amont-agent ones). The only machine
  that ran greenpiste is switched once by a script outside this repository.
- The tap records `greenpiste` → `greenbelay` in `formula_renames.json`, so
  `brew upgrade fredericrous/tap/greenpiste` moves an installed keg (after
  `brew trust --formula fredericrous/tap/greenbelay`).

## v5.1.0

greenpiste 5.1.0 counts the steps a person must take, so a plan shows them.

- A `### 🧑 Your steps` block under `## Phases` lists the actions only the person can run, one plain `- ` bullet each. It is neither a phase nor a decision, and it ends at the next heading or Phase or decision item.
- `plan-panel`'s `counts=` token gains `steps:N`, placed after `words` and before `merge-candidates`, and printed as `steps:0` when there are none. Readers take keys by name; `merge-candidates` stays the last field.
- A steps heading outside `## Phases` counts nothing, and `plan-panel` names its file and line on stderr.

## v5.0.1

greenpiste 5.0.1 tells you how to fix Claude Code's plugin registry after the
5.0.0 migration, which renamed the clear-relay plugin in `settings.json` but
left Claude Code's own registry on the old ids, so the plugin stayed off while
`doctor` was green. It prints the `claude plugin` commands and never runs them.

- Claude Code keeps its own plugin registry, which greenpiste does not change: `migrate`, `install` and `doctor` now read it and print the `claude plugin` commands to run when it does not match the clear-relay plugin registered in `settings.json`; `doctor` reports a stale registry as a failing finding.
- The unit tests of the attestation sweep wrote their journal rows into the journal of whoever ran `cargo test`; they now write into their scratch state directory. Two test helpers that set `CLAUDE_CONFIG_DIR` now put it back, so a later test no longer writes into an earlier one's scratch directory.
- `scripts/leak-hunt.sh` also runs each crate's unit tests (`lib:greenpiste-guard`, `lib:greenpiste-process`, `bin:greenpiste`) and reports `LEAK` when a test writes any file into the canary, not only when it migrates it; a canary that cannot be listed, or a test target that does not build, is never reported `ok`.

## v5.0.0

greenpiste 5.0.0 writes only its own data names. The first command after
upgrading (a hook, or any subcommand except `migrate` and `doctor`) moves a
machine's state directories, git config keys and plugin registration once, under
a lock and without ever blocking a hook; `greenpiste migrate --reverse` puts
everything back. See `docs/migrate.md`.

### Fixed

- **`greenpiste doctor` exits non-zero on a failed migration or a leftover,
  and says when it could not look.** A failed-marker, an old state directory,
  an old `amont.agent.*` git key and an old plugin registration are no longer
  advisory; when git or `settings.json` cannot be read it prints `could not
  read <what>: <why>` instead of calling the machine clean. Old
  `AMONT_AGENT_*` variables stay advisory.
- **A hook that cannot migrate keeps using the data directory that exists,
  and the migration merges colliding journals and ledgers rather than setting
  the old one aside.** A busy, failed or reversed machine no longer gets a
  second `~/.claude/greenpiste` beside the old root, and `journal.log` and
  `*.jsonl` files found in both roots are appended (old rows first) instead of
  the old history landing in an unread `.from-old-*` file.
- **The migration is all-or-nothing and conflict-safe for git config keys.**
  No file is written unless every file holding an old key is writable and
  none already holds the new key with a different value; the dry-run says
  `refuse:` for such a file. Row rewrites go through a synced temp file with
  the original mode, a leftover `*.migrate-tmp` is ignored, and `Busy` and
  earlier-failure outcomes of `migrate` exit 1 instead of claiming the work
  is done.

### Changed

- **`migrate --dry-run` exits 1 when the real run would refuse**, printing
  `would refuse: <step>: <reason>` for each; it exits 0 when nothing would stop it.
- **The migration's log merge appends and is safe to run again.** A journal or
  ledger that exists under both names gets the old rows appended to the new
  file in one write, so a row a hook writes at the same moment is never lost, and
  a second run (after a kill) adds nothing.
- **`greenpiste install` waits for the migration and refuses on a failed
  one.** It waits up to 30 seconds for the migration lock, and when the
  migration cannot finish it exits 1 saying what to fix and writes nothing.
- **`--dry-run` and `--check` never migrate.** A command asked only to
  preview or check leaves an old-style machine as it found it, as `doctor`,
  `migrate` and `--help` always did.
- **The migration's progress goes to standard error.** `greenpiste migrate`
  prints its step lines, its closing line (`migrated N steps in X.Xs`, or
  `nothing to move`) and the lock-wait line on stderr; the dry-run's `would:`
  and `nothing to do` lines stay on stdout. A git-config failure prints one
  error per line, and a migration that failed under a hook is announced as
  `migration failed (see greenpiste doctor); run greenpiste migrate`.

### Added

- **`greenpiste migrate --dry-run` says `nothing to do: already migrated`
  (`already reversed` with `--reverse`) when there is nothing to do**, instead
  of printing nothing.
- **The documentation and the CI install tests use the new names, and
  `docs/migrate.md` describes the migration.** The guides name the
  `GREENPISTE_*` variables, `greenpiste.*` keys and `~/.claude/greenpiste`;
  the release workflow's install tests set `GREENPISTE_BIN_DIR` and
  `GREENPISTE_VERSION`.
- **The installers read `GREENPISTE_BIN_DIR` and `GREENPISTE_VERSION`.** The
  old `AMONT_AGENT_BIN_DIR` and `AMONT_AGENT_VERSION` still work while the new
  name is unset, with one warning naming the new one.
- **The clear-relay plugin's default log directory follows greenpiste's state
  root** (`$XDG_STATE_HOME/greenpiste`, else a `state` directory beside a
  relocated Claude config, else `~/.local/state/greenpiste`), with tests that set
  the environment by name.
- **greenpiste 5.0.0 migrates this machine's state directories once, under a
  lock, and never blocks a hook.** The move is reversible with `greenpiste
  migrate --reverse` (the command arrives in a later change).
- **The migration also renames this machine's `amont.agent.*` git config keys
  to `greenpiste.*`**, in the files that hold them (global and system scope,
  following `include` and `includeIf` whether or not the condition holds).
  Each key is copied, read back, and only then removed, so an interrupted run
  loses nothing and a re-run adds nothing; `--reverse` puts the old keys back.
- **`doctor` reports what the migration left**, read-only: the markers (done
  with its wall time, reversed, failed with its text), old state directories,
  old `amont.agent.*` keys with their file, old environment variables (by
  name, never value) and an old plugin registration. Each line ends with the
  command that fixes it.
- **Until a machine is migrated, a hook still reads the old `amont.agent.*`
  keys** when the new `greenpiste.*` ones are absent, so a failed migration
  step does not lose stances or `denyAgents`. The new key wins when both
  exist, and once the done-marker exists the old keys are never read.
- **`greenpiste migrate [--reverse] [--dry-run]`** runs the migration by hand:
  it waits up to 30 seconds for the lock, prints a line per step and a last
  line (`migrated N steps in X.Xs`, `already migrated`, `reversed` or `already
  reversed`), and exits 1 with the repair when a step refuses. `--dry-run`
  prints `would: ...` for each change and writes nothing. Run inside a git
  repository, it also renames that repository's own config keys.
- **The migration has a plugin-registration step**: the `clear-relay` plugin's
  enabled-plugin key, known-marketplace entry and path, `stateDir` option and
  the placed `marketplace.json` name move to the new marketplace id (and back
  with `--reverse`). A disabled entry stays disabled, other settings are left
  as they are, and a `settings.json` holding both registrations is refused
  with nothing written.
- **Every command, hooks included, migrates this machine on its first run
  without ever blocking or refusing.** A hook never waits for the lock, tries a
  failed migration only once, and prints nothing extra; any other command
  says `migration pending: run greenpiste migrate` when a step failed. `--help`,
  `--version`, `doctor` and `migrate` never trigger it.

### Changed

- **The state directory, the `tool` record field, the journal and corpus
  headers, the review schemas, the temp-file prefix and the plugin
  marketplace id are now `greenpiste`.** Old journal rows, review rows and
  the committed `.cases` files are still read; 5.0.0 moves this machine's
  state.
- **Environment variables are `GREENPISTE_*` and git config keys
  `greenpiste.*`** (ADR-0068). `AMONT_AGENT_OFF`, `AMONT_AGENT_PLAN_ROOT`
  and the other `AMONT_AGENT_*` variables, and every `amont.agent.*` key, are
  no longer read; 5.0.0 moves this machine's keys once (`greenpiste migrate`).

## v4.3.0

### Added

- **Every plan gets an id.** `plan-panel` writes `plan-id: p-<ULID>` into
  the plan's front matter when it has none, so the next plan written to a
  reused `~/.claude/plans` file is a plan of its own. The front matter is
  outside `body_sha`, so no review goes stale. When the person approves
  ExitPlanMode (PostToolUse), the id is retired, and the next `plan-panel`
  on another body gives the file a new one; a rejection keeps it.
  - Ledger rows carry `plan_id`; `round` and `first_round_sha` count within
    it, in ledger order. Rows of a plan with no id keep the per-path rule.
  - The panel/hook baseline accepts an older body (by path or by title)
    only for the same `plan_id`, so a new plan in a reused file gets a full
    panel from both `plan-panel` and the ExitPlanMode hook.
  - `stats --time` keys a landed plan with `plan-id:` to its own rows.
  - New stores: `plan-review/approved/<id>.json`
    (`greenpiste-plan-approval-v1`, written before the ledger lock) and
    `plan-review/ids/<body_sha>.json` (`greenpiste-plan-id-v1`).
- **`plan-panel` counts the plan.** Its first line ends with one token,
  `counts=repos:…,phases:…,prs:…,releases:…,person:…,words:…,merge-candidates:…`;
  agent lines still start on line 2. Rows store it in `plan.counts`.

### Fixed

- `stats --time`: a span with `done` before `start` counts each interval
  once; stops, questions, PRs and releases count for a plan only inside
  its span; exclusion labels are separated by commas.
- `plan-review` output keeps the command's exit code on a closed pipe, and
  is flushed.

## v4.2.0

### Added

- `plan-review stats --time [--since <date>] [--json]`: each landed plan's
  time to done (ADR-0070). It reports elapsed hours from the first panel round
  to `status: done`, blocked hours (gates, tests, agents and relais calls the
  session waited on, counted once), hours waiting on the person, stops and word
  growth since round 1. Time is attributed by the worktree branch the
  transcript's `cwd` is on. `--json` carries `schema: 1` and each plan's
  sessions, for retro-weekly's join with relais run hours. Reads only the
  transcripts, the plan-review ledger and git.
  Unattributed time is split into time on no plan by design and attribution
  failures (`unmapped_share`).

### Fixed

- `plan-review` into a closed pipe (`… | head`) exits 0: it keeps SIGPIPE
  ignored, as `hook`, `board` and `suppressions` do, and ends quietly on
  EPIPE instead of by the signal (141) or a panic.

## v4.1.0

### Added

- `relais-run-forks` (advise, ceiling `deny`): a `mcp__relais__run` change
  run that would fork a worktree of its own (`cwd` is the primary checkout, or
  a linked worktree with `workspace` `fork` or `isolated`) is advised, every
  time, to start a `worktree-task` worktree and leave `workspace` unset in it.
  Inspection and verify runs, `in-place`, and a `cwd` the hook cannot place
  are left alone. `greenpiste install --write` adds one `PreToolUse` block
  for `mcp__relais__run`; an existing install gets the advice only after
  running it again.

### Fixed

- The Homebrew upgrade from `amont-agent` needs `brew trust --formula
  fredericrous/tap/greenpiste` first: Homebrew trusts only the formula you
  named, and the rename lands on greenpiste. `docs/install.md` says so, and the
  release's brew check runs the same step.

## v4.0.1

### Fixed

- The release's Homebrew step checks only the tarball it downloaded. In
  v4.0.0 it also checked the repository's own `greenharness.toml` against the
  published manifest's checksum, failed, and published no formula: v4.0.0 is
  on GitHub and crates.io, but `brew` never offered it. v4.0.1 is the first
  release with `fredericrous/tap/greenpiste`.

## v4.0.0

### Changed

- Every message, usage text, `--version` line, command hint and the hook
  decision prefix now says `greenpiste` (`greenpiste/<rule>: …`), built from
  one `names` module. Every rule that matches a command's program accepts
  `greenpiste` and `amont-agent`, so a Deny rule is not skipped through the
  alias, and `install --write` / `uninstall --write` recognise hook entries
  under either basename. The names the tool reads and writes are unchanged
  (plan 3b-2).
- **The binary is `greenpiste`**, built from the crates `greenpiste`,
  `greenpiste-guard` and `greenpiste-process` (the `amont-agent*` crates stay
  at 3.35.0). `install.sh`, `install.ps1` and `make install` also place
  `amont-agent` beside it as a copy (written to a temporary name and renamed
  into place; on Windows the running executable is first renamed aside), so
  hook entries baked to the old path keep working. After upgrading from
  `amont-agent`, run `greenpiste install --write` once: it replaces the old
  entries (it recognises both names) instead of adding a second set.

## v3.35.0

### Added

- `clear-at-boundary` (advise, ceiling `deny`): a turn that ends at a boundary
  (a `git worktree remove`, a `sweep.py --apply`, or a `docs(plan): ` commit
  that does not close a phase) with the main chain's context at 200,000 tokens
  or more and nothing in flight (no background task, no relais run waiting on
  the session as read from its transcript, clean repositories, nothing
  unpushed outside `docs/plans/`) gets one note to the person; at `deny` the
  agent is sent on once to write the handoff and end with
  ``safe to /clear; next: `<prompt>` ``. A boundary reached while work is in
  flight is kept as pending and advised at the first idle `Stop` after it,
  unless new work started. At most 3 advices per session. At a lone plan
  commit past 200k its Continue comes before `plan-phases-open`; at `advise`
  `plan-phases-open` carries the plan on. It ships at `advise` because its
  backtest missed two bars; to send the agent on:
  `git config --global amont.agent.clear-at-boundary.stance deny`.
- The `clear-relay` Claude Code plugin: when an answer ends with that line, it
  waits 10 s (typing or `/stay` stops it), runs `/clear` and submits the
  prompt in the new session. `amont-agent install --write` places it under
  `<state dir>/amont-agent/claude-marketplace/`, enables it in `settings.json`
  (`extraKnownMarketplaces`, `enabledPlugins`, `pluginConfigs`) and prints what
  it wrote; `uninstall --write` removes it, and a later run removes a plugin
  directory an interrupted uninstall left. Each relay step goes as a JSON line
  to `<state dir>/amont-agent/clear-relay/<session>.jsonl`.

## v3.34.0

### Changed

- The provenance record the review hook files now starts with
  `greengate-provenance-v1` (it was `amont-provenance-v1`), the header of the
  `greengate-provenance` ref and signing namespace (ADR-0068). A signer must
  file and sign it under the green names; the header of a record is never
  paired with the legacy ref or namespace. `amont-agent shipped` and the push
  preflight still read both names until the census. The signing key path is
  not read or changed here: greengate owns it.
- Install this with greengate's matching release (its Phase 4, which signs
  `greengate-provenance-v1` records): an older greengate refuses the new
  header, so a record written in between waits unsigned under
  `<config dir>/amont-agent/provenance/` and the push says it is not signed;
  installing the new greengate signs it at the next push.

## v3.33.0

### Changed

- `amont-agent shipped` reads the provenance and attestation notes under the
  `greengate-*` names first (`refs/notes/greengate-provenance`,
  `greengate-attest`, headers `greengate-provenance-v1`, `greengate-attest-v2`)
  and the `amont-*` ones only when the green ref has no note for the object. A
  note counts only under the header of its own ref, and a provenance record is
  checked under the namespace of its header. The human row prints
  `verified under <namespace>`; the JSON `status` stays `verified`. The fetch
  lists the notes refs origin carries in one `ls-remote` and fetches only those:
  an absent ref is skipped silently, and a failed listing or fetch is warned on
  stderr by name.
- The `push-preflight` rule's push-stamp check reads `refs/notes/greengate-gate`
  before `refs/notes/amont-gate`, and a stamp counts only under its own ref's
  header; a notes refspec of either name set is not judged. The writer of the
  provenance record is unchanged until greengate switches its writers (ADR-0068).
  The `amont-*` names are marked legacy in `notes_names.rs`, for removal at the
  census.

## v3.32.0

### Added

- `screenshot-in-main-session` (advise, ceiling `advise`): the first
  chrome-devtools `take_screenshot` from the main conversation without a
  `filePath` is advised, once per session, to go through the `browser-check`
  subagent. Subagents and saved screenshots are left alone. `amont-agent
  install --write` adds one PreToolUse block for the tool.

## v3.31.0

### Changed

- `heavy-build-unqueued` reads `GREENHARNESS_HOST_SLOT`, the variable greengate
  4.0 and relais export to a command that holds a host slot, and no longer
  reads greengate 3.x's `AMONT_HOST_SLOT`. The slot names switch once: install
  this with greengate 4.0 and relais, with no slot held. Until then a command
  under a slot the other side holds is advised to queue (advice only; it never
  blocks).

## v3.30.0

### Changed

- greenpiste reads greengate 4.0's names before the old ones, so either
  release order works: the `GREENGATE_INDEX_FILE` / `GREENGATE_INDEX_GIT_DIR`
  pair before `AMONT_INDEX_*` (always read as a pair; an empty new name falls
  back), the `<!-- greengate:start -->` marker beside `amont:start`, and a
  `greengate-list-v1` listing beside `amont-list-v1`. A loosened
  `greengate.severity.pre-commit-suppressions` is refused like the
  `amont.severity.…` key. A bad index hint names the variable that carried
  it.
- The adr-lint gate asks the gate binary on PATH (`greengate` first, else
  `amont`) for `list --json`, as the other gate calls already do.

## v3.29.0

### Added

- A copy of a reviewed block is recognised by the hook. `amont-agent block
  sha` prints a branch's block fingerprint (the sha256 of its `+`/`-` lines,
  context, paths and common indentation dropped, read under a pinned git
  config). The implementation-review hook registers a block once every
  declared profile approved its tree, and a plan line `none — copy of
  fp:<id>` is rechecked at the push: a hit needs implementation-review alone;
  a miss requires every profile and names its cause (no entry, revoked, role
  not covered, rules or agent changed, no passed pin check, binary diff, git
  failed). Journal outcomes `profiles-copy-matched` and
  `profiles-copy-missed`.
- `block list [--json]`, `block revoke <fp> --because <text>` and `block
  reinstate <fp>`; a new deny rule `block-reinstate` refuses an agent's call
  to `block reinstate`, which is the person's.
- `plan-panel --code-review -C <dir> [--base <ref>]` proposes `copy of
  fp:<id>` for a registered, pin-checked block while the hook enforces.
- `review-brief` runs a release-pin check for a registered block: the
  `# release-pin: <owner/repo> <tag-template> <asset-template> <ENV_KEY>`
  marker line, then `gh release view` (20 s, `AMONT_AGENT_GH` override); the
  brief gains a "Pin check" section and the hook reads its record.
- `implementation-review record` tags a row `copy: true` when the hook
  journalled `profiles-copy-matched` for the tree; older rows read as not a
  copy. `plan-review stats` shows `copies` and `copy-defects` per seat, so
  the copy rule can be revisited at the first defect found in a copy or at
  30 copies. `gh` joins the optional tools in the README.

## v3.28.0

### Added

- `amont.agent.<rule>.denyAgents`: a repeatable key (global or system git
  config only) that raises `advise` to `deny` for the subagent types it lists,
  by exact name or a prefix ending in `*`. Only `symbol-grep-not-lsp` reads it.
  The refusal is once per pattern and agent, so a parent session already told
  about a pattern does not stop its worker's refusal; it never raises
  `observe`, and it respects the rule's ceiling. See `docs/configuration.md`.

## v3.27.0

### Changed

- The guards treat `greengate` as `amont` (`amont land`, `amont run`,
  `amont slot run`, the push-preflight hook check, the command shapes), and
  spawn `greengate` when it is on PATH, else `amont`; a land's dry-run asks
  the binary the command names. The command shapes read `amont-fleet` and
  `greengate-fleet` leading operands as verbs.

## v3.26.0

### Changed

- `whole-file-dump` at `deny` refuses once, like `read-unbounded-large`: the
  first whole `cat` (or unbounded `sed -n`) of a regular file over 8 KB by an
  agent is refused with the file's size and the Read-window remedy, and the
  same command repeated passes, journalled `allowed-after-feedback`. `deny`
  no longer refuses a bounded read (`head -200`, `sed -n 1,400p`) or a whole
  dump of 4–8 KB: those are held at advise whatever the stance.

## v3.25.0

### Added

- A rule's corpus can hold Read calls (`Read <window> <bytes> <agent>
  <path>`), judged by the same decision the hook makes. Before, a rule
  answered from the Read payload could only collect negatives and so could
  never be graduated. `read-unbounded-large` now has 34 reviewed cases, 18 of
  them negatives, taken from the 2026-11-09 replay.

## v3.24.0

### Changed

- `review-brief --profile` carries the judge rules that profile owns in full,
  the decisions on the changed paths, and an id index of the other
  constraints (ADR-0065), not every code rule in full: a profile brief fell
  from about 150 KB to about 70 KB on a real branch. The implementation-review
  brief is unchanged and still carries every code rule in full.
- `read-unbounded-large` speaks past 8 KB instead of 16 KB: over two weeks,
  subagents' whole Reads over 8 KB were about 27% of every byte the tools
  returned. At `deny` it now refuses once per agent and file, saying
  that the same Read repeated will pass, and lets that retry through,
  journalled `allowed-after-feedback`. No prompt reaches the person. Reviewer
  agents are exempt.

### Added

- `amont-agent output-audit --since <UTC> --until <UTC> [--json]`: where tool
  output went over a window. Result bytes by kind of call (ci-log, check,
  shell, read, mcp, agent, ...), the main conversation apart from subagents,
  beside the token usage the transcripts report by model. Each result counts
  once per tool_use_id and each message's usage once per message id; the
  output carries counts only, no command or result text.

## v3.23.1

### Changed

- The repository moved to [greenharness/greenpiste](https://github.com/greenharness/greenpiste),
  the first step of its rename to greenpiste (Green Harness ADR-0064). Old
  `fredericrous/amont-agent` URLs redirect: git remotes, the web pages, the
  API, release downloads and the raw `install.sh`. The book moved to
  <https://greenharness.github.io/greenpiste/>; its old address does not
  redirect. The installers, the crate `repository` field, the README and the
  docs name the new home; the binary and crates keep the name `amont-agent`
  for now.
- The tap rewrite (`scripts/bump-tap.py`) writes the new owner into the
  formula's four `url` lines and its `homepage`, and accepts a formula still
  on the old owner; `scripts/test_bump_tap.py` covers both.

## v3.23.0

### Changed

- A review seat that a file type earned (`lang:<x>`, `react`, `ui-design`,
  `platform`) on a plan whose every phase names a file is bound to its
  slice of the plan (ADR-0061, `work.review-slices`): Goal, Non-goals,
  Behaviour, Code review, the Phases preamble and decisions, and the phases
  that name its files, with the reference definitions they use.
  `plan-sha --block --slice <role>` adds `slice=<64 hex>` to the block (the
  `sha=` stays the body's) and prints a second line naming the slice;
  `plan-panel` prints ` --slice <role>` on those seats' lines.
- In a delta, the plan-review hook also requires each sliced seat whose
  slice moved since the last pass, naming the span that moved and the
  command to re-run; before, a delta asked backend alone even when a seat's
  own phase was rewritten. A seat that gained or lost its slice is required
  too. Baselines keep each slice's sha and one sha per span; a baseline
  written before this release keeps the old rule (`slices=unknown`). The
  journal line carries `sliced=` and `slice-stale=`.
- `plan-sha` reads `--lang=<l>` and `--slice=<role>` as well as the two-word
  forms, and `--help` wins over every other flag.

## v3.22.0

### Changed

- The review panel is seated from the file types of the paths a plan's
  `## Phases` name (ADR-0061, `work.review-seats`), not from every area of
  its repositories: a Rust repository with a web front end no longer seats
  the four interface reviewers on a plan that touches only Rust. Each path is
  attributed to the repository whose default tree holds it, from the listing
  the areas were already read from. `ui` (`.tsx`, `.css`, stories, …) seats
  `react` and `ui-design`; the new `adds=screen` seats `ux-research` and
  `game-ux`; `adds=contract` (the new name of `large`) seats `po` and
  `architect`; any `.yaml` outside tool configuration seats `platform`.
  Paths seat the panel only when every phase names one; a plan with a phase
  that names no file keeps the area seats of before.
  `plan-panel`'s first line ends in `seats=paths|areas`.
- `plan-panel --code-review` proposes each repository's profiles from the
  files attributed to it, and a `none` line gains a third tab-separated
  field, the reason (`markdown only`, `no reviewed file type`, `no file named`,
  `no language area`).
- `review-brief --profile` gives `lang:<x>`, `react`, `ui-design` and
  `platform` only their file types' part of the diff, renames read as a
  deletion and an addition, in batches that fit one git call each; the stat
  stays whole, the rest is listed under `## Not in this brief`, and every
  profile brief carries the plan's Goal and Behaviour. The delta brief
  filters each patch it compares the same way.
- Outcome rows carry `plan.seat_source` and `plan.seat_classes`; a row
  without them reads as `areas`.

### Added

- `plan-names-no-paths` (`advise`, at most): at `ExitPlanMode`, a plan
  seated from areas because a phase names no file is told to name the files
  each phase touches, and which phases name none. It never refuses.

## v3.21.0

### Added

- `amont-agent plan-review stats` shows each seat's cost beside its findings:
  `ktok/review`, `s/review` and `ktok/serious` in text, and `tokens`,
  `seconds`, `seconds_rows`, `cost_missing` and `tokens_per_serious` in
  `--json`. A review without `tokens` (every implementation review) counts in
  `cost_missing` and is left out of the token sum and its denominators;
  `seconds` has its own denominator, `seconds_rows`. `tokens` reads 0 when
  `cost_missing` equals `reviews`.

## v3.20.0

### Added

- `amont-agent review-brief --interdiff <head>` prints a delta brief: the
  usual headers, then only what changed since the head an earlier review
  read (the plain diff for a fix on top, the diff between the two branch
  patches after a rebase), `docs/plans/` left out. A delta reviewer can be
  a small fresh launch instead of a resumed 50-80k-token context. It is
  refused, never cut, when the head cannot be read, the rule files changed,
  the branch's last pass read another head, or the change is 60 KB or more.
- A stale implementation review now names that head: each fresh pass
  records it under `by-branch/`, and the stale line ends with the
  `review-brief --interdiff <head>` to run.

## v3.19.0

### Fixed

- The push guards read `amont land --tag <name> [--json]` (also `--tag=<name>`) as a land, alongside `amont land [--json] [--force]` (#204). On amont 2.0 it is the only way to push a `v*` tag that owes release audits, and it was held as unreadable. The guard asks `amont land --tag <name> --dry-run --json` what it would push, and judges the `refs/tags/…` target as a tag push: no implementation review and no preview, as for `git push origin <tag>`. A forced tag land, two `--tag`s, or a name in a variable is still not read.

## v3.18.0

### Changed

- An implementation review, and each declared code-review profile, now
  survives a rebase that only moved the root `CHANGELOG.md`'s context or
  blank lines (ADR-0059). A release rewrites the lines around a branch's
  `## Unreleased` entry, so the exact branch patch changed on nearly every
  rebase over a release and every reviewer had to run again. A pass is now
  also filed, under `by-notes-patch/`, by a key made of the patch of every
  other file and the changelog's changed non-blank lines; such a push is
  journalled `reviewed-by-patch-notes-moved`. An edited or reordered entry,
  a change to any other file, a mode change or a rename still needs a new
  review.

## v3.17.0

### Added

- `amont-agent suppressions --staged` reads amont's temporary-index handoff
  as a bound pair: `AMONT_INDEX_FILE` and `AMONT_INDEX_GIT_DIR`, the absolute
  per-worktree `git rev-parse --absolute-git-dir` of the owner. A non-empty
  index hint beats `GIT_INDEX_FILE` only when the owner, canonicalized (symlink
  aliases included), equals this command's own canonical per-worktree git-dir;
  the common dir and the index location are never compared. An absent or empty
  index hint silently keeps the direct Git-hook fallback. A non-empty hint whose
  owner is absent, empty, relative, nonexistent or foreign is ignored with one
  stderr note, and `GIT_INDEX_FILE` (or the default index) is kept. A matching
  owner with a missing, relative or non-file index fails closed (exit 2), as
  does a failed identity query, unless a command-scoped
  `amont.agent.suppressions=allow` or the observe stance applies (exit 0). The
  selected index, an external alternate or an `index.lock` included, is only
  read. A wrapper that switches repositories clears and recomputes both hints.
  Only `suppressions` reads them. The handoff needs released amont 1.70.0 or
  later as the producer; this version is the minimum producer version.
- `amont-agent suppressions` accepts `--staged` more than once.
- `lint-suppression-added` scanner: a `Shell` file kind (`.sh`, `.bash`, `.zsh`,
  and extensionless files with a `sh`/`bash`/`zsh` shebang) with
  `# shellcheck disable=SCnnnn[,..]` markers, a pure `reasoned` check of each
  tool's own reason form, and `net_added`, which counts markers over a whole
  change (a moved marker cancels; removing a reasoned one never cancels an
  added bare one). `examine_change` is unchanged. `tools/suppression-rate.py`
  and the shared fixture follow.
- `amont-agent suppressions --staged`, the pre-commit gate: it judges the
  staged change (net of removals anywhere, reasoned markers kept, bare and
  blanket ones and loosened configs blocking), honours the temporary
  `GIT_INDEX_FILE` of `commit -a` and `commit <path>`, skips blobs over
  4 MiB, fails closed (exit 2) over a 64 MiB scan budget, and follows the
  `lint-suppression-added` stance. Only a command-scoped
  `git -c amont.agent.suppressions=allow` passes a blocking hit. `amont.pack`
  declares it as a `pre-commit` check.
- `suppressions-override`, a PreToolUse Bash rule that protects that override:
  it is default-deny (`default_stance: Deny`, `max_stance: Deny`) and the
  override stays the person's. An agent command that sets
  `amont.agent.suppressions`, skips the gate with `hook.skip`, lowers its
  `amont.severity`, or writes the `lint-suppression-added` stance is denied.

## v3.16.1

### Fixed

- The plan-review panel counts a reviewer resumed with `SendMessage`: a
  message that starts with a `<<<PLAN …>>>` block, followed by that agent's
  completed reply, binds the reviewer to that body, as the implementation
  review already did. A message without a block binds nothing. Before, the
  hook read launches only, so `ExitPlanMode` refused a resumed reviewer's
  final body as `stale (reviewed an older body)`.

## v3.16.0

### Added

- `amont-agent open <url|path>` opens a page for the person through the
  per-machine opener `amont.agent.opener` (a command template; `{}` is the
  page, split into words first so it stays one argument; default `open`,
  `xdg-open` or `rundll32 url.dll,FileProtocolHandler {}`). A path becomes a percent-encoded `file://`
  URL. Silent on success; one error line and exit 1 on failure; exit 2 for
  usage (ADR-0058).
- `doctor` reports the opener and warns when its program is not found.
- `ask-unopened-page`, a rule on `AskUserQuestion` that ships as `deny`
  (ADR-0058, `work.page-shown-before-asked`). A question naming a local page
  (a `localhost`, `127.0.0.1`, `[::1]` or `0.0.0.0` URL, a `file://` URL, or a
  path ending `.html`/`.htm`) is refused unless the session transcript shows a
  standalone `amont-agent open <page>` (or a `preview register --open` that
  reported `opened: true` for it) since the last answered question about that
  page. The refusal names each unopened page and gives one
  `amont-agent open '<page>'` command each. With no readable transcript, a
  truncated last line or a window past 16 MiB it advises. The question's
  option labels, descriptions and previews are read too.

### Changed

- `preview register --open` goes through the same opener, prints its JSON
  after the launch attempt, and adds `"opened": true|false`. An opener failure
  keeps exit 0.

## v3.15.2

### Fixed

- A preview approval is stored under an exclusive lock on `approvals.lock`,
  so two sessions approving at once no longer drop each other's line. A lock
  not taken within 2 s, or a write that fails, stores nothing and is
  journalled `approve-failed` with the reason; `approved` and `unchanged`
  are journalled only once the approval is on disk, and the push still asks.

## v3.15.1

### Fixed

- `push-preview` also ignores a stale remote-tracking ref that the pushed
  commit does not descend from: an old branch of the same name that was
  squash-merged, so its commit is in neither main nor the new branch.
  3.15.0 only covered a ref main contains, and duro-app's pack refresh
  stayed held. The ref is the base only for a branch whose remote commits
  are its own.

## v3.15.0

### Changed

- `push-preview` no longer diffs a branch push from a remote-tracking ref
  that the remote's default branch already contains (an old branch of the
  same name, deleted remotely but never pruned here). It diffs from the merge
  base with the remote's `HEAD` instead, journalled `base=merge-base`. On
  2026-11-02 such a ref held a one-file pack refresh in five repositories.
- A preview whose one before/after pair is byte-identical (two different
  files inside the guide's directory, no picked mockup) is approved
  `unchanged` when the hook binds it, with no question (ADR-0057).
  `preview register` prints `"unchanged": true` and says so on stderr; the
  hook compares the files again and never trusts the printed flag.

## v3.14.0

### Security

- pulldown-cmark 0.13.6 (RUSTSEC-2026-0433, quadratic parsing of nested image
  wikilinks; the feature is off here). Plan shas are unchanged: the pinned
  fixed-plan test passes.

### Changed

- A branch that changes nothing outside `docs/plans/` needs no code-review
  profile, only the implementation review of its plan record. The check is
  its own `git diff --quiet` (no relative paths, submodules included), run
  before the declaration is read; a diff git cannot answer keeps the profiles
  required. Journalled `profiles-plan-only`.
- A pointer plan with its own `## Code review` section declares through it, so
  the declaration is versioned with the branch and an approval from the
  session carries. The section must declare this repository; an empty one or
  one naming only other repositories is an error. A line that drifted from the
  canonical plan's is journalled `pointer-line-drift`. A pointer without the
  section reads its canonical plan as before.

### Fixed

- `amont-agent board --help` says the sibling scan is skipped only when the
  whole plan root is listed (no `--repo`, run outside any repository); run
  inside a repository with no `--repo`, the scan runs.

## v3.13.1

### Fixed

- `work-overlap` names the plan of a peer on `master` when the repository
  also has `main` and no `origin/HEAD`: `main` is the default there, as the
  git lookup already decided, so `master` is not taken as the default branch.

## v3.13.0

### Changed

- A code-review profile's `approve` carries to a fix commit from the
  session itself, with no push judged at the approved tree. The hook reads
  the session first: the profile's latest review of an earlier branch tree
  decides, so a later `rework` blocks even a filed pass. The declaration must
  match at every branch commit holding the reviewed tree. A pointer plan gets
  no session carry, because it records no revision of its canonical plan.
- The implementation review's `<<<TREE …>>>` block is read from the prompt's
  header only, as a profile's is since 3.11.1: a block inside an inlined
  brief or diff binds nothing.

## v3.12.0

### Changed

- `amont-agent board` reads a squash-merged branch as merged: a live branch
  whose whole change has the same `git patch-id --stable` as one non-merge
  commit on the default branch is left out, or, when a worktree holds it,
  listed with `(merged: git worktree remove <path>)`; every worktree entry in
  `--json` carries `"merged"`. Limits are in `docs/board.md`.
- `work-overlap` names the active plan that the peer's branch added (read in
  the peer's worktree, one 2 s budget for all named peers), and none for a peer
  on the default branch; it no longer reads the worktree's `docs/plans` from
  disk.
- `amont-agent board --fetch` runs `git fetch --prune origin -q` for up to 4
  repositories at once, finishes all fetches before reporting, and prints each
  failure as one stderr line starting `<repo>:` in repository order.
- The board's git lookups (default branch, added plans, merged-ness, fetch) run
  on a bounded runner in `amont-agent-guard`: deadline, null stdin and stderr,
  no prompts or optional locks, own process group killed at the deadline.
- The session activity record and `work-overlap` cost less per write:
  `work-overlap` checks its read-only told record before looking for peers,
  peers are chosen by file modification time without opening stale files, the
  last line is read from the final 4 KiB, and a file over 256 KiB is trimmed
  atomically (temp file and rename) to the newest lines within 128 KiB instead
  of by line count. A line another process appends during a trim may be lost.
  Percent-decoding of activity fields is one pass with the same result. A
  failed trim is journalled once per session.

### Fixed

- `amont-agent hook` and `amont-agent board` keep SIGPIPE ignored: a `git
  patch-id` that exits before reading its input (or is killed at its deadline)
  no longer kills the process. The hook used to exit 141 there, and its
  decision was lost.

## v3.11.1

### Fixed

- The implementation-review push hook counts a code-review profile's
  `Profile:` line only in the prompt's header: the lines before the first
  Markdown heading, code fence (backticks or tildes) or unfenced diff
  (`diff --git`, `@@`). An inlined brief, which carries its own `Profile:`
  line after its `# … brief` heading, or a diff holding a `Profile:` line, no
  longer voids the review or a resumed Delta. The launch's own line must come
  before them. The review block a profile review binds is read from the same
  header, so a `<<<TREE …>>>` block inside an inlined brief or diff no longer
  binds a tree the reviewer never read.

## v3.11.0

### Added

- The provenance payload records one line per declared code-review profile,
  after the `review` line and in declaration order:
  `code-review <role> <reviewed|by-patch|carried|overruled> <content id>`.
  A push with no declared profile writes none, so its payload is unchanged.
  `amont-agent doctor` reports a gap for each code-review agent file
  (`code-review-<role>`, `code-review-language`, `interface-review`) that is
  not installed (ADR-0052).
- A code-review profile that said `approve` keeps its pass on a later pushed
  tree of the same branch when the hook can check it: the same landed plan
  and `## Code review` declaration, the reviewed commit an ancestor of the
  pushed one strictly after the merge-base, and the implementation review
  passed the pushed tree. The hook journals `profile-carried` with
  `carried-from <12 hex>` and the shortstat since the reviewed commit. A
  pass written without the reviewed commit, plan and declaration digest, an
  `approve-with-changes`, and a rebased branch carry nothing (ADR-0052,
  `work.code-review-delta`).
- The implementation-review push hook also requires, for each code-review
  profile the branch's plan declares for the repository (`## Code review`,
  read from the plan changed under `docs/plans/`, or from the canonical plan
  of a pointer plan), a completed review of the pushed tree by that
  profile's agent (`code-review-<role>`, `code-review-language` for
  `lang:<x>`, `interface-review` for `ui-design`), bound by the prompt's one
  `Profile: <role>` line. Passes are kept under
  `implementation-review/by-profile/<slug>/`, by tree and by patch. A plan
  with no section keeps today's behaviour and journals
  `undeclared-profiles`. The Overrule marker takes
  `[implementation-review <repo>@<sha64> profile=<role>]` (ADR-0052).
- `amont-agent plan-panel --code-review <plan.md>` prints the code-review
  profiles proposed for each repository of the plan's machine comment, from
  its areas (`<repo>\t<profiles|none>`). Without the flag the output is
  unchanged; a plan with no `## Code review` section gets a warning on
  stderr, and a section that does not parse exits 1 (ADR-0052).
- `amont-agent review-brief --profile <role>` adds a `Profile: <role>` line
  and a `## Judge rules for <role>` section with the judge-only code rules
  whose `Reviewed by:` names the role. Without it the plan section carries
  a `Declared code review for <repo>: …` line.

### Fixed

- `amont-agent --bogus --help` prints the help and exits 0: help wins over a
  word it does not know (cli.help.help-and-version). An unknown flag alone
  still exits 2.

## v3.10.0

### Changed

- `amont-agent board` scans only primary checkouts as siblings (never a linked
  worktree directory, one scan per git common dir) and reads each sibling with
  one `git for-each-ref` call: a sibling with no live branch costs one git call.
- `amont-agent board` reads plans only for live branches (tip within
  `--since`, checked out, or named by a session), in the selected repository
  and in sibling plans; stale unmerged branches cost no git call beyond the
  listing, so a root of ~100 repositories is fast (see `docs/board.md`).

### Added

- `amont-agent board [--repo <name>...] [--since <dur>] [--fetch] [--json]`: a
  read-only list, per repository, of the worktrees and live unmerged branches
  in flight, their active plan, the sessions whose activity record names each
  worktree, and what landed recently, derived from git and the activity files
  (see `docs/board.md`).
- Each session's activity is recorded in
  `<journal dir>/sessions/<session>.activity` (repository, worktree, branch;
  see `docs/board.md`) on an Edit, Write, MultiEdit or NotebookEdit and on a
  Bash `git commit`, `push`, `tag`, `worktree add`, `checkout -b` or
  `switch -c`.
- Rule `work-overlap` (advise, ceiling advise): a session's first write in a
  repository is told once when another session was seen working there within
  `git config amont.agent.work-overlap.window` (default 2h). The advice
  names that session's worktree, branch and active plan; the telling is
  used up only once a live peer is found.

### Changed

- `amont-agent uninstall` deletes a `settings.json` that is exactly `{}` once
  its hooks are removed, and the `.claude/` directory when that leaves it
  empty, instead of writing `{}` back. A file with any other key left is
  rewritten as before; a symlinked file is unlinked, never its target. The
  dry run says the file would be removed.
- The plan root no longer defaults to `~/Developer/Perso`. It is
  `$AMONT_AGENT_PLAN_ROOT`, else `git config --global amont.agent.plan-review.root`
  (a leading `~/` is expanded). Name resolution (plan review, `shipped`)
  falls back to the session's working directory outside a git repository, else the
  parent of the repository's main worktree; with nothing determinable it names
  both settings. The attestations sweep uses only the explicit setting and
  removes nothing, saying the root is unset, when neither is set.
  Migration: `git config --global amont.agent.plan-review.root ~/Developer/Perso`
  keeps the old behaviour.
- `doctor` (text and `--json` findings) reports the plan root in use and its
  source: env, git-config, cwd fallback or unset.

## v3.9.0

### Added

- `amont-agent doctor --json` prints `healthy`, `findings` (`ok`, `advisory`,
  `line`, `detail`) and `integration` (`state` of `present`, `partial`,
  `absent` or `unknown`, plus `settings_file`, `binary` and `missing`).
  `doctor --help` and `-h` print the usage and exit 0; an unknown doctor flag
  exits 2.
- `heavy-build-unqueued` (advise, ceiling advise). A heavy build or test run
  (the `test-output-trimmed` runners, `cargo build`, `cargo check`,
  `xcodebuild`, `swift build`) outside the host slot queue is advised to run
  as `amont slot run -- <cmd>`. Silent inside a slot (`AMONT_HOST_SLOT` set)
  and when `amont --version` on PATH is older than 1.62.0 or missing.

### Changed

- The plan panel and the implementation review no longer hold a call when the
  reviewer agent they need is installed nowhere (Claude config `agents/`,
  `.claude/agents/`, installed plugins): they say once to run
  `grh install workflow`. A found or remembered review is honoured first, and
  an unreadable agents directory, plugin manifest or config directory keeps the
  hold.

## v3.8.0

### Changed

- `review-brief` runs without aval installed (ADR-0047). In a repository with
  `.adr.yaml` and no `aval` anywhere on PATH (and `AMONT_AGENT_AVAL` unset),
  the brief is printed with a `# Code rules` section saying the decided rules
  were not read, no RULES line, one stderr notice naming the fix, and exit 0.
  An installed aval that fails, a non-executable or dangling `aval` on PATH,
  or `AMONT_AGENT_AVAL` pointing nowhere still exits 3; `rules-sha` still
  exits 3. The README's "Runs alone" section says what each optional sibling's
  absence does.

## v3.7.2

### Fixed

- `cd-carries-over` fires in a live session. 3.7.0 and 3.7.1 read the batch
  from the transcript, but Claude Code writes a response's calls and results
  there only once the whole batch has run, so neither ever confirmed (3.7.1's
  "in flight" fix did not change that). The hook now keeps the batch itself:
  the first call's directory, keyed by the response's `api-request` line, and
  a later call whose directory differs was moved by a sibling. Checked live:
  advice on a carried `cd`, silence when the siblings ran concurrently and on
  the next response.
- A live rule's unconfirmed verdicts are no longer journalled: its `examine`
  passes nearly every command, so they are a line per Bash call, not a signal.

## v3.7.1

### Fixed

- `cd-carries-over` never confirmed in a live session: a `PreToolUse` hook
  fires before its own `tool_use` line is written, so the call was never
  found. The batch is now the response in flight: the last assistant message,
  provided no `api-request` line follows it.

## v3.7.0

### Added

- `Examine::Live`: a rule whose verdict is its `confirm`'s, from the live
  session. Only the hook and `check` run it; a replay (`backtest`, `mine`,
  `explain`, `corpus check`, compliance) never counts it.

### Fixed

- `pulldown-cmark` 0.13.5, for RUSTSEC-2026-0414. `plan-sha` is unchanged on
  782 real plans.

### Changed

- Guard rule `cd-carries-over` now fires on the Bash call at risk, at
  `advise`, instead of on the `cd` at `observe`: the call runs in a directory
  that differs from where its parallel batch started, and an earlier
  successful sibling of the same assistant message has a top-level `cd` or
  `pushd`. The old shape matched about 424 per 1,000 Bash calls; this one about
  7. The advice names both directories, the sibling's `cd`, and the remedy.

## v3.6.0

### Added

- Guard rule `cd-carries-over`, shipped at `observe`: a top-level `cd` or
  `pushd` (not inside `( … )`, `$( … )`, a function body or a `bash -c`
  string, and not into `/tmp`) is carried by Claude Code's Bash tool into the
  next call. The advice names the subshell `(cd X && …)`, `git -C X` and
  absolute paths as the replacements.

## v3.5.0

### Added

- `amont-agent check --cwd <dir>` (default the current directory) decides as
  the hook does: each rule a command fires has its `confirm` run in a
  context built the way the hook builds it, and a rule whose confirm declines
  is no longer printed as firing. `--explain` lists those as
  `not confirmed: <why>`. Before, `check` printed shape matches the hook would
  never confirm (for example `push-preview [deny]` in a repository with no
  interface).

### Changed

- The push guard reads a `git -C` or `cd` directory written as a variable
  that an earlier assignment-only clause of the same command line set to a
  literal (or a leading `$HOME`). A variable still unresolved is reported as
  a shell variable, not as `not a git repository`. The reading is
  conservative: `+=`, `unset`, `read`, `export`, `declare`, `local`,
  `typeset`, `for NAME` or any `NAME=` word clears that name, and a compound
  command (`if`, `then`, `do`, `{` …) clears every name, `$HOME` included.
- `push-preflight` asks the repository the push names: it followed `cd` but
  ignored `git -C`, so `git -C <repo> push` from elsewhere judged the wrong
  repository.

## v3.4.0

### Added

- **`adr-lint-written`** (advise, never deny): after a successful Edit, Write
  or MultiEdit of a `.rs`, `.ts`, `.tsx`, `.go` or `.py` file, runs
  `adr-lint check --json -- <path>` in the file's git root and gives the
  findings back as advice with their `aval rule <id>` lines. Quiet unless
  `amont list --json` shows that repository runs an `adr-lint check` row
  (asked once per session and repository). Findings are journalled; a kill at
  1 s is `adr-lint-slow`. Needs the new `PostToolUse` `Edit|Write|MultiEdit`
  hook entry: `amont-agent doctor` reports it missing, `install --write`
  adds it.

## v3.3.0

### Added

- **`review-brief` carries adr-lint's candidates.** It runs `adr-lint
  candidates --base <merge-base> --json --max 40` (`AMONT_AGENT_ADR_LINT`
  names the program) and prints a `<<<CANDIDATES sha=... n=...>>>` block
  after the RULES line, a `## Candidates` section, and the instruction for
  the reviewer's `Candidates:` rulings. A missing or failing adr-lint gives
  `<<<CANDIDATES unavailable>>>` and an exit 0.
- **The implementation-review push check reads the rulings.** A passing push
  journals one `candidates-checked` line (`candidates-ruled`,
  `candidates-undisposed`, `candidates-unlisted` or `candidates-unavailable`;
  it holds nothing and `status` counts it in no bucket) and appends each
  ruling as an `adr-lint.ruling/1` record to
  `~/.claude/amont-agent/rulings/<repo>.jsonl`, once per review and
  candidate.

### Fixed

- **`review-brief` in a repository with no `.adr.yaml`** exits 0 with a brief
  that says no decided code rules apply, instead of failing on `aval`.
- **A `keys` row of `aval relevant` without a string `key`** is an aval
  error (exit 3) naming the row, instead of being dropped.

## v3.2.0

### Added

- **`amont-agent rules-sha` and `amont-agent review-brief`.** `rules-sha`
  prints the sha256 of the code rules `aval` reports. `review-brief` prints
  the implementation-review brief: the tree and `<<<RULES sha=...>>>` lines,
  the plan's Verification and Non-goals, the diff, the code rules in full,
  the constraint index and the decisions that apply. A brief built this way
  no longer depends on a session copying the rules by hand (ADR-0043,
  ADR-0044).
- **The implementation-review push check journals the rules a review read.**
  Every passing push writes one `rules-checked` line, `review=rules-current`,
  `rules-missing`, `rules-stale` or `rules-unknown`, from the transcript,
  the tree memory or the patch memory. It never holds the push yet.
- **`AMONT_AGENT_AVAL`** names the `aval` program to run, as
  `AMONT_AGENT_GH` does for `gh` (#142).

## v3.1.1

### Fixed

- **`path-operand-missing` no longer reads a flag with a quoted value as a
  path.** In `cut -d'|' -f2` the word `-d'|'` is quoted because its value
  is, so the flag test skipped it and the rule named `-d|` as a missing
  file. A word whose raw text starts with an unquoted `-` is a flag (#140).

## v3.1.0

### Added

- **Plan-review rounds record themselves.** The PostToolUse hook on
  ExitPlanMode runs `plan-review record` for the plan once the person
  answers, approve or reject. It never fails the call: it waits at most 2 s
  for the ledger lock and journals a skip that `plan-review stats` lists.
- **`record` reads each reviewer's own findings.** It parses the numbered
  `N. [severity]` lines under `Findings:` and stores the count it could not
  parse as `findings_unparsed`. It also records rounds resumed by
  SendMessage, deduped on agent id and body sha. Findings passed on stdin
  still win; a manual `record` after the hook appends a disposition row
  (`amont-agent-review-disposition-v1`).
- **`plan-apply`'s merge row lists `applied_labels`** (`role#n`), beside the
  `applied` count, which keeps its type.
- **`plan-review stats` derives dispositions at read time:** a finding
  applied by a merge row on the same body is `accepted`, any other is
  `unresolved` (a new value). A seat is a retire candidate only when its
  accepted plus unresolved high-or-blocking findings per review stay under
  0.05 over 20 reviews. Rows recorded before this release are not
  backfilled, and `stats` shows how many reviews per seat predate it.

### Changed

- **`path-operand-missing` judges only reads that can hide a miss:** a
  grep-family read, a read naming several paths, or a read whose exit
  status is not the command's (followed by `;`, `|` or `&`). A lone read
  whose failure is the command's own exit status no longer fires (-15% of
  firings in a backtest over local transcripts).

## v3.0.0

From the first ADR-0042 harness review on Opus 5.5 (2026-10-22). MAJOR under
ADR-0012, because two changes can break a caller.

### Removed

- **Three rules are retired:** `request-fanout`, `forge-status-stale-row` and
  `poll-blank-verdict`. They fired 3, 1 and 4 times on claude-opus-5-5.
  `explain`, `demote` and `graduate` with these ids now fail as unknown rules,
  and they are gone from `rules --json` and `status`. A leftover
  `amont.agent.<id>.stance` for them is ignored without error.

### Changed

- **`harness-review` targets a model.** `--model <id>` names it. Without it,
  the target is the model with the most Bash calls, no longer the newest.
  `--check` compares against that same default, so it can now exit 1 when
  the most-called model differs from the reviewed one. On this machine the
  newest model was a proxied one, and every irreversible replay count read 0.
  Review files record `model`; files that carry only `newest_model` still
  read.
- **`push-preflight` and `unbounded-background-push`** no longer judge a push
  of bare tag names only (`git push origin v0.1.0`), their commonest false
  positive. A branch refspec beside a tag still counts.

## v2.47.0

### Added

- **Every rule and assertion names its failure** (ADR-0042). `prevents` is
  one sentence on each, and `irreversible` marks the 11 parts guarding an
  action that cannot be undone. `rules --json` gains both keys.
- **Shadow switch.** `git config --global amont.agent.<id>.shadow <rate>`
  drops a reversible part to observe for a hashed sample of sessions, so its
  journal shows what it would have caught. Irreversible parts refuse any rate,
  and `doctor` says so. Journal rows carry `arm=live|shadow`; shadow rows stay
  out of the rates.
- **`amont-agent harness-review`** prints one row per part (prevents, stance,
  rate, compliance per model, the ignored share per arm, a replay count for
  irreversible parts) and records the reviewed model. `--check` exits 1 on a
  model no review covers.
- **`plan-review stats`** reports each reviewer seat's accepted high-or-blocking
  findings per review, per model, and marks a retire candidate.
  **`implementation-review record`** keeps implementation-review findings with
  their disposition.

## v2.46.0

### Added

- **`bug-nudge`, an advise-only assertion.** When a check runner fails, or
  prints a failure while exiting 0, and the `diagnosing-bugs` skill was not
  loaded this turn or the one before, it asks the agent to load it, once per
  session. It never denies. A failed call's exit counts as the runner's when
  nothing or `&&` follows it; a call that exited 0 is read for failure text
  only where the runner feeds a pipe or precedes `;`. Turn it off with
  `git config --global amont.agent.bug-nudge.stance observe`.
- The Bash payload now carries `tool_response.stderr` and the `error` of a
  failed call, and assertions see the call's output, session and whether it
  failed.

## v2.45.1

### Fixed

- **`file-reread` no longer refuses a command that writes or waits.** A dump
  of a file is excused when the same command writes it (a redirect onto it,
  or a python/perl/node/ruby heredoc whose body writes it) or waits on it in
  a `sleep` loop. Each exception is bound to the dumped path: the word
  `sleep`, a `'w'` or a `sed -i` elsewhere excuses nothing. 18 of 44 denials
  in the 2026-10-12..20 soak were these shapes.
- **`workspace-root-write` no longer denies a relative write after a `cd` it
  cannot resolve** (`cd $r-wt-x`, `cd a*`): the target's directory is
  unknown, so the write is unconfirmed. A literal `cd` still resolves.

## v2.45.0

### Changed

- **amont-agent is three crates**, so the compiler holds the line between
  its two jobs (decisions ADR-0039). `amont-agent-guard` reads tool calls:
  the shell analysis, the rules, stances, assertions and the journal.
  `amont-agent-process` holds the work process: the plan-review panel, the
  implementation review, preview approvals, provenance and `shipped`.
  `amont-agent` is the CLI and the hook's dispatch, which wires both. The
  guard cannot name the process, and neither library can name the binary.
  Behaviour, state paths and the CLI are unchanged: `rules --json` and
  `doctor` are byte-identical to 2.44.0. `cargo install amont-agent` now
  fetches the two libraries at the same exact version.

## v2.44.0

### Changed

- **The quiet-run active entry is written through `amont-quiet`**, the one
  implementation of amont's contract (amont `docs/quiet-runs.md`, decisions
  ADR-0039), in place of this crate's own copy. amont-agent and amont now
  agree on every rule the copies disagreed on. On Windows the entry lives in
  `%LOCALAPPDATA%\quiet\active`. A pid wider than an `i32` is no longer
  treated as alive. The sweep also removes amont's stale `<id>.json.tmp`
  files. The entry's keys come in amont's order.
- **The entry ends as soon as the log is placed**, before the excerpt is
  printed, so a slow reader of the output no longer keeps a finished run
  looking live in relais's pane.

### Fixed

- **With a relative `CLAUDE_CONFIG_DIR`, the ended entry named a relative log
  path**, which a watcher resolves from its own working directory. It is now
  absolute, like the started entry's.

## v2.43.0

### Fixed

- **A verdict handed back as a message is read.** A reviewer that delivers
  its report with a hand-back (Claude Code marks it `origin.kind: peer`,
  `handback: true`) left only a pointer in its completion, so the
  implementation-review and plan-review hooks found no verdict and held the
  push. The report is now read from that structured entry, paired with the
  agent's id.

### Added

- **`amont-agent shipped <plan.md> [--json]`.** Read-only: per repository of
  the plan, each merge commit on origin/main that touched it, with its PR, head,
  first release tag, and the signed `amont-provenance` record and attestation
  gates found for it (ADR-0036); see docs/shipped.md.
- **Provenance record.** When the implementation-review hook passes a push
  that carries a plan, it writes the unsigned `amont-provenance-v1` payload to
  `<config dir>/amont-agent/provenance/<repo>/<pushed sha>` (ADR-0036); the
  record is written once per commit and carries `preview approved`, `evidence` or `not-required` as the preview gate
  decides, and is deferred while the preview gate holds the push
  (`provenance-deferred`); a re-push keeps it (journalled `provenance-kept`); the
  directory is hook-only like the pass files, and `.github/allowed_signers`
  lists the `amont-provenance` namespace. The payload carries no `canon`
  line: attest's canonical tree is the signer's to compute, and amont writes
  it before signing; `review` carries the content id the review read.

### Changed

- **The value a review binds to is the content id.** What `tree-sha` prints
  and an implementation review and a preview approval are keyed by was called
  the "canonical tree", the name attest's SPEC gives a different value
  (canon(T), which counts whether a plan file exists). It is now the
  **content id** (attest SPEC, "Content id"), with known-answer tests. Its
  definition is unchanged, so stored reviews and approvals still match.

## v2.42.0

### Changed

- **Preview approval is keyed by content.** `approve` records the canonical
  tree of the approved commit (`docs/plans/` skipped) as a fifth field of
  `approvals`, and a push is not held when its commit has the same tree: a
  reword, a same-tree amend or a plan-only commit keeps the approval. Old
  four-field lines match only their own commit. A tree-only match is journalled
  as `approved-by-tree <old7>→<new7>`.
- **An implementation review survives a conflict-free rebase.** A pass is
  also filed under the branch patch (`git patch-id --verbatim` of the diff
  since the merge-base, `docs/plans/` left out) with a fingerprint of the
  rule files (`AGENTS.md`, `CLAUDE.md`, `.adr.yaml`, `.adr/`, `.claude/`). A
  push whose tree has no pass but whose patch and rules match one passes,
  journalled `reviewed-by-patch`. A resolved conflict, a changed context
  line, a whitespace edit or new rules still ask for a review (ADR-0034).

## v2.41.0

### Added

- **`amont land` is a push.** A land runs `git push` as a child process the
  hook never sees, so every push guard was walked around by typing `amont
  land`. A land clause is now resolved by `amont land --dry-run --json`
  (amont 1.54.0), once per hook call within 3 s, and the implementation
  review, the preview, push-preflight and pipe-to-tail judge it as they judge
  a `git push`. Only `amont land [--json] [--force]`, alone or after one `cd
  <dir> &&`, in the foreground, is read; any other shape (clauses around it,
  pipes, redirections, env assignments, wrappers, `run_in_background`) is
  unresolvable and held under deny with the readable shape named. A land
  amont refuses itself (main, a dirty tree) is not held. A command with more
  than one push or land is unresolvable.
- **`land-retry`.** A land retries once when its pre-push hook moves HEAD,
  and the retry pushes a commit nobody judged. The judged sha is recorded for
  every land before it runs and compared afterwards with the land's receipt,
  on `PostToolUse` and now `PostToolUseFailure` (registered by `amont-agent
  install`): another commit pushed is said as an unreviewed push.

### Changed

- **`gui-open-unbounded` speaks only on macOS.** `open` launches an app only
  there, so the rule is silent on Linux, Windows and other platforms, where the
  hook knows its platform. A replay has no platform and keeps the advice. The
  platform is read at build time (`Platform::host`) and passed to `confirm` as
  `Context::platform`, the same split as the shell dialect.

## v2.40.0

### Added

- **`gui-open-unbounded`: an app launch sent to the background needs a
  deadline.** `open -a <App>` (or `open <x>.app`, `open -b <id>`) was measured
  to hang twice on 2026-10-14 (63 and 10 minutes, `open -a Simulator` in a
  happier N1 session): the chain after it never ran, the output stayed empty
  and no completion notice came. Trials the same day hung with `-g` and `-j`
  too, and on Finder, so no flag counts as a deadline; only `timeout` does, and
  `-R`, which launches nothing. The rule advises on a background launch with no
  `timeout` and names `timeout 15 open -a <App>` as a call of its own, or the
  headless `xcrun simctl` verbs. Each clause is judged alone, so a bounded
  launch does not hide another. A foreground call (the tool's own timeout
  bounds it), `open README.md` and `open https://…` stay silent.

## v2.39.0

### Added

- **`agent-guidance-written` and `agent-guidance-shape` advise on writes to
  agent guidance.** A Write, Edit or MultiEdit to `SKILL.md`, `CLAUDE.md`,
  `CLAUDE.md.tmpl`, `AGENTS.md`, `MEMORY.md` or an agent definition is told
  once per session and file that the `guidance.*` and `prose.*` rules apply
  (ADR-0026, ADR-0032). `agent-guidance-shape` checks the rebuilt file: a
  skill without a one-line `description:` that says when to use it (a
  `Use <word> …` or `whenever …` clause; skills with
  `disable-model-invocation: true` are exempt), and an always-on file that
  grows past 8,192 bytes. Both are advise-only. The write branch of the hook
  now collects every write rule's text. `tools/agent-guidance-rate.py`
  counts the writes: 0.66 per 1,000 tool calls over 131,285 calls.

## v2.38.0

### Added

- **`workspace-root-write` refuses an output file written directly into a
  workspace root.** A redirect (`>`, `>>`, `&>`, `>!`, `>&file`, …) or `tee`
  target whose directory is in no git tree and holds at least two repositories
  is denied, and the refusal names the linked worktree the session touched
  last (when it ignores the file) or the session's scratch directory.
  Temp directories and `$HOME` are never roots.
  Demote it with
  `git config --global amont.agent.workspace-root-write.stance observe`.
  `Context` gains `command`, so a `confirm` of an analysis rule can re-read
  its span.

### Fixed

- **`plan-apply --check` verifies an overlapped patch on its `old_string`
  being gone.** Two reviewers' patches on the same lines are resolved by one
  merged edit that holds neither `new_string`; every such patch was reported
  unverified and the fallback recorded `verified: false` (12 of 12 on
  2026-10-11).

## v2.37.0

### Added

- **`amont-agent quiet` says it is running, for relais's pane.** While it
  runs it writes one active-run entry (`$QUIET_ACTIVE_DIR`, else
  `${XDG_STATE_HOME:-~/.local/state}/quiet/active`, 0600) naming the
  command, its session (`CLAUDE_CODE_SESSION_ID`) and its log; when it ends
  the entry gains `exit`, `ended` and the renamed log's path and is left
  for relais's watcher, which shows the run live in its pane (relais
  `docs/quiet-runs.md`). Writing it never changes output or exit code.

## v2.36.0

### Added

- **`amont-agent plan-apply <plan.md>` applies plan-review patches with no
  model.** Reviewers hand back `Patches:` JSON pairs; the command reads them
  from the transcript, applies each `old_string` that occurs exactly once,
  lists the rest as `unmatched` and appends an
  `amont-agent-review-merge-v1` row to the plan-review ledger. `--dry-run`,
  `--check` (verify the remainder after a fallback) and `--record-fallback`
  (record the fallback subagent's row). Exit 3 is new: some patch
  unmatched. See `docs/plan-review.md`.

### Fixed

- `plan-review record` no longer counts an `agent_id` in a merge row as an
  already recorded reviewer.

## v2.35.0

### Added

- **`amont-agent quiet [--max-bytes N] -- <cmd…>` runs a test or lint
  command cheaply and keeps its exit status.** The full output goes to a
  log under `~/.claude/amont-agent/logs/` (tailable as `.log.tmp` while it
  runs); a pass prints one line, `ok <N>s log=<path>`; a failure prints
  each failure block in full (cargo's `failures:` section, a pytest
  traceback, a vitest or eslint failure), the runner's summary and the log
  path. The exit code is the child's. Memory stays under 64 KB whatever the
  output size, and a log that cannot be written still leaves the excerpt
  and the real status. See `docs/quiet.md`.
- **`test-output-trimmed` (advise).** A test, lint or typecheck runner piped
  into `tail`/`head`/`grep` without `pipefail` exits with the trimmer's
  status: of 8,776 such runs in 30 days, 2,179 printed a failure and
  reported success. The advice names `amont run <check>` and `amont-agent
  quiet`. `pipefail` exempts only when the shell analysis proves it on: a
  later `set +o pipefail`, a conditional `set` or a child shell's option
  does not count, and zsh `setopt`/`unsetopt pipefail` is understood.

### Fixed

- **`pipe-to-tail` honours `set -o pipefail`.** Its documentation said so;
  the code never checked. A backtest since 2026-09-11 matches the same 141
  commands with and without the check.
- **`file-reread` can be raised to `deny` safely.** The read record was
  keyed by session only, so a subagent would have been told it had already
  read a file only its parent read; `head -20`, `tail -20` and
  `sed -n '101,120p'` all recorded as the same window; `true || cat f`
  counted as a read; and a compaction kept the record although the context
  lost the content. Records are now per agent (an invalid `agent_id` keeps
  none), carry the exact window and its direction, and are `certain` only
  when the read is proven delivered whole; only a certain record can deny,
  and an uncertain one never speaks. `SessionStart` with `source: compact`
  clears the main record.

## v2.34.0

### Added

- **`attestations/` is swept, except what a plan cites.** A direct child of
  `~/.claude/amont-agent/attestations/` is kept while its newest entry is
  under 30 days old, while a Markdown file under `docs/` of a repository
  under the plan root (or a configured `amont.agent.plan-review.<name>.path`)
  or under `~/.claude/plans` cites it as `attestations/<name>` (a cited
  7-or-more-character sha also keeps the 40-hex directory it starts), or
  while it holds a `.keep`. The rest is renamed to
  `.trash-<unix-secs>-<name>` and deleted 7 days later. `SessionStart` starts
  it at most once a day, in a detached child (the session pays one stat, and
  one spawn a day), under an `attestations.sweeping` lock; any read
  error during the scan removes no directory. `amont-agent attestations`
  lists what is kept and why (dry), `--apply` removes. Journal:
  `attestation-swept`, `attestations-kept`, `attestations-scan-failed`.
  `doctor` prints the store's size and warns when the last run failed or
  the stamp is over 2 days old.
- **`amont-agent plan-review record <plan.md>` keeps the panel's outcomes.**
  One row per completed plan-review reviewer (role, agent id, model, tokens,
  seconds, round, body sha, plan features, verdict, remit and the findings
  the caller passes on stdin) is appended to
  `~/.claude/amont-agent/plan-review/outcomes.jsonl`, deduped by agent id
  under a lock, and each reviewed plan body is saved once under
  `plan-review/bodies/`. See `docs/plan-review.md`.

## v2.33.1

### Fixed

- **A push that changes only tests or test-tool configs needs no preview.**
  `push-preview` counted every file under `app/`, `src/` or `web/`, so a
  commit touching `apps/web/vitest.core.config.ts` was held for a localhost
  approval of a screen that could not have changed. Test files (`*.test.*`,
  `*.spec.*`, anything under `__tests__/`) and unrendered files under
  `e2e/`, `tests/`, `test/` or named `vitest.*`, `jest.*`, `playwright.*`,
  `cypress.*` no longer count as an interface change. A `.tsx`, `.jsx`,
  `.css` or `.html` file under such a directory still counts: it may be a
  route.

## v2.33.0

### Added

- **A session remembers what it asked LSP.** A new `PostToolUse` hook on the
  `LSP` tool (`doctor` names `PostToolUse LSP` when it is missing) records,
  per session and per agent (`main` or the payload's `agent_id`), the file
  of each call and the code files its answer names as headings, under
  `sessions/<session>.lsp` as `asked <agent> <path>` lines, in one path
  normal form. Each call is journalled `lsp`, `lsp-error` (an `Error
  performing` answer, which counts as asked) or `lsp-unparsed` (no text
  `result`: `filePath` alone is recorded); the hook prints nothing.
  `code-read-not-lsp` reads the record: a whole Read of a file the same
  agent asked LSP about gets no LSP advice and is journalled `lsp-first`
  (`read-unbounded-large` still speaks past 16 KB). At `deny`
  (never the default) the refusal names `documentSymbol` and says the Read
  passes once LSP was asked or if LSP errors. Run `amont-agent install
  --write` to add the entry.

### Changed

- **The journal keeps about a week: rotated generations replace halving.**
  `journal.log` used to be read and rewritten in place at 256 KiB, keeping
  the newer half (about 17 hours of records) and losing any record another
  session appended meanwhile. Now, before a write, a `journal.log` over
  256 KiB is rotated by renames only (`journal.log.1` ... `.10`, the oldest
  dropped) and the record goes to a fresh file whose header is created with
  `create_new`. `status` reads all generations, and `doctor` prints the
  generation count and the age of the oldest record.

## v2.32.0

### Added

- **`code-read-not-lsp` and `symbol-grep-not-lsp`: code is navigated with
  LSP.** fleet-lsp 0.5.2 tells every session and subagent to use the LSP
  tool, and the transcripts show the note ignored: whole-file Reads of code
  rose from 6.9 to 21.2 per 1,000 tool calls over five weeks, symbol greps
  ran at 47 to 59 per 1,000 Bash calls, and LSP was called 52 times in all.
  The first rule advises a whole Read of a code file over 4 KB toward
  `documentSymbol`/`goToDefinition` and a windowed Read (an Edit is accepted
  after a Read of another window); the second advises a `grep`/`rg`/`git
  grep` or Grep-tool search for an identifier over code toward
  `workspaceSymbol`/`findReferences`. Each speaks once per file or pattern
  per session, and only where LSP can answer: fleet-lsp on `PATH`, the
  plugin enabled (user, project and local settings merged), a git working
  tree, and an agent whose tools include `LSP` (read from the payload's
  `agent_type` and the agent's definition). A hand-labelled sample of 50
  hits: 44 were real symbol lookups. Both ship `advise`; `git config
  amont.agent.<rule>.stance observe` turns one off.
- **The Grep tool is hooked** (`PreToolUse` `Grep`, its own block): run
  `amont-agent install --write` after upgrading.

### Changed

- `whole-file-dump` and `read-unbounded-large` name LSP, not grep, as the
  way to find the part of a code file LSP serves.
- `amont-agent doctor` names a missing hook entry by event and matcher
  (`missing: PreToolUse Grep`), where it counted events, and says whether
  the LSP rules can speak in the current directory.

## v2.31.0

### Added

- **`unbounded-background-push`: a push sent to the background needs a
  deadline.** `git push` runs the pre-push gate inside it — a test suite, a
  lint pass — and with `run_in_background` no clock ends it and nothing says
  it is still going: on 2026-10-08 a push seeding a fork held a session for
  forty minutes before anyone asked (#86). The rule advises on a background
  `git push` whose output goes to a file (`> push.log 2>&1`, the shape a
  backgrounded push takes) and no `timeout` wrapper, and points at `timeout <s> git push
  …`, which push-preview and implementation-review read through, plus
  `amont rehearse --wait` so the push itself skips the suite. A foreground
  push (the tool's own timeout bounds it) and a dry run stay silent.

## v2.30.2

### Fixed

- **Pushing commits some remote already has needs no preview and no
  implementation review.** Seeding a fork (`git remote rename origin
  upstream`, add the fork as `origin`, push a branch) publishes nothing this
  session wrote: every commit is already on `upstream/*`. `push-preview`
  listed the files with `--not --remotes=<target remote>`, which excludes
  nothing on an empty fork, so upstream's whole history read as an
  unapproved interface change; `implementation-review` found no default
  branch on the fork and asked for a review of it. Both guards now stop at
  "nothing new to any remote" (`git rev-list <src> --not --remotes` is
  empty); a commit new to every remote is still judged exactly as before.
  The same mistake in amont's pre-push gate was amont#301 (1.47.2).

## v2.30.1

### Fixed

- **`push-preview`: an unedited template placeholder is not evidence.** The
  plan templates carry `evidence: <why …>` under `## Preview`. A plan
  approved with that line left as it was declared evidence and passed the
  push with no question. A reason that starts with `<` now declares nothing,
  and the push asks as usual.

## v2.30.0

Approve only what needs judging (ADR-0028, which replaces ADR-0023).
**Existing installs must re-run `amont-agent install --write`**: the
evidence gate needs the new `PostToolUse` hook on `ExitPlanMode`.

### Added

- **`push-preview`: a plan can declare the preview's evidence.** When the
  plan a branch landed was approved through `ExitPlanMode` and its body has
  a `## Preview` section whose first line is `evidence: <reason>`, a UI push
  passes with no question (rule `work.preview-unless-planned-evidence`).
  - **The approval record.** A new `PostToolUse` hook on `ExitPlanMode`
    writes the approved plan's canonical body sha to
    `~/.claude/amont-agent/plan-approved/<sha>`, hashed from
    `planFilePath` when the hook runs. Only the approve shape counts
    (`tool_response` an object carrying `plan`).
  - **The check.** The first plan the branch adds under `docs/plans/` since
    the merge base with the default branch, read at the commit that added
    it, must have an approved sha and the declaration. A picked mockup, a
    pointer plan, a plan already on `main`, a section added later and a
    missing base ref are held as before.
  - **Audit.** Every pass is journalled `evidence`, with the plan, the
    commit and the sha; every record `plan-approved`.
- **`preview register` prints `question_prefix`**: `[preview <id>] <label>`,
  what the marked question starts with, verbatim. A refusal to bind quotes
  it.
- **`implementation-review` counts a resumed review.** A reviewer resumed
  with `SendMessage` on a new block is a review of that tree: the message's
  `to` is a reviewer's `agentId`, its result's `resumedAgentId` matches, and
  the round's structured notification names that SendMessage and agent.
  The plan-review panel still counts fresh launches alone.

### Changed

- **A marked question approves by id.** `Approve` on a question whose
  `[preview …]` marker lists a pending registration approves it; the
  `repo@sha7` label is no longer required (the id starts with the sha7).
  The "bound NOTHING" answer and its `unlisted` journal line are gone.
- **A chained register binds.** `preview register` only has to be the last
  clause of its line, joined by `&&` or `;`; the JSON is read from the last
  non-empty line of stdout. A `PreToolUse` stamp
  (`previews/registers/<tool_use_id>`, swept after a day) and an id, page
  and mtime check keep a line an earlier clause printed from passing as
  the register's. No stamp: not bound. A register that is followed,
  piped, redirected or substituted stays unbound.
- The vendored decisions pack carries ADR-0028.

### Fixed

- **The person was asked twice for one preview** (2026-10-08): a question
  carrying the id but no label bound nothing.

## v2.29.1

### Fixed

- **`push-preview`: an unreadable push is held as unreadable.** Under
  `deny` a push whose shape cannot be read is still held, but it no longer
  says "no approved preview covers" or gives the preview steps. It names
  the shape and its own remedy: push the ref by name, in its own command.
  The most common case is `git tag v1 && git push origin v1`, judged
  before the tag exists; that shape now says so. A push of an existing tag
  needs no preview, as before. The missing-directory hold no longer gets
  the preview steps either (`Confirmed::YesSaying` gains `remedy`).
- **`preview register` on the default branch itself.** A commit that is
  its own merge base (tagging `main`) no longer fails with
  `` `git diff <c>..<c>` failed ``; an empty range is no screen.

## v2.29.0

### Added

- **`publish-without-skill`: a release or a merge needs its skill.** A new
  rule, shipped as `advise` (ceiling `deny`). It fires on three commands:
  - a `git push` that publishes a `v*` tag (`--tags` and `--mirror` included);
  - `gh pr merge`;
  - an HTTP client sent to `/pulls/<n>/merge`.

  The rule looks for a call of the `tag-release` or `merge-when-green` skill
  (a Skill call, or the person typing `/tag-release`) in this turn or in the
  human turn before it. A skill called within that window passes silently.
  - **Reading the transcript.** It is read backwards from its end, and only
    as far as the second human prompt.
  - **Subagents.** A subagent's own transcript (`agent_transcript_path`) is
    read too.
  - **When it cannot tell, it never refuses.** That covers a missing,
    unreadable or truncated transcript, a turn longer than 16 MB, or a skill
    that is not installed.
  - **To refuse:** `git config --global amont.agent.publish-without-skill.stance deny`.
  - **Measured on 2026-10-07:** 8.4–28.3 uncovered publishes per 1000 Bash
    calls by week, falling. Count with `tools/skill-rate.py`.

### Changed

- **`release-tag-push` also matches `+refs/tags/v…` and `--mirror`.** It now
  shares its matcher with `publish-without-skill`. `--follow-tags` stays
  unmatched.

## v2.28.0

### Added

- **`plan-phases-open`: an agent no longer stops between plan phases.** A
  new `Stop` hook, shipped as `deny`: when the agent ends its turn while the
  `active` plan its branch carries (`docs/plans/`, changed since the
  merge-base with the remote default branch) still has an open phase that
  is not a `🧑 decision:`, the turn continues with that phase. It lets the
  turn end in plan mode, while background tasks run, on a last-message line
  starting with `WAITING: <reason>`, and after three continuations on one
  phase, when it tells the person instead. **Existing installs must re-run
  `amont-agent install --write`** to add the `Stop` entry; `doctor` now
  names the events an install lacks.

## v2.27.1

### Fixed

- **A delete-only push is not held under deny** (#66). `git push origin
  --delete <branch>…`, `-d` (also inside a cluster such as `-ud`), and a
  push whose every refspec is `:<ref>` publish nothing, so `push-preview`
  and `implementation-review` now pass them (`a delete publishes nothing`
  and `delete-only` in the journal) instead of holding them as unreadable.
  A push that deletes and publishes at once, `--delete` with a `src:dst`
  refspec, and `--prune` are still unreadable, and still held under deny.
- **A push from a removed session directory is judged, not waved
  through** (#67). Every confirmed rule used to decline as soon as the
  session's cwd was gone, so `cd /abs/repo && git push …` from a session
  left in a torn-down worktree passed every push gate. The test is now
  whether the matched clause's own directory exists, `cd`s followed. When
  it does not, `push-preview` and `implementation-review` hold the push
  under deny, because the shell then runs somewhere the hook cannot name
  (Claude Code resets it to the project root). Other rules still decline.
- **A firing hook call no longer spawns git once per key** (#70). Every
  stance lookup ran `git config` twice (`--global`, then `--system`), so a
  call firing one rule spawned six git processes and a Bash command firing
  several spawned more. Each scope's `amont.agent.*` keys are now read once
  per process with `--get-regexp`, both scopes in parallel. A boolean that
  is actually set is still normalised by git (`--type=bool`), and the scope
  rule is unchanged: only `--global` and `--system`, with their includes.
  Measured on a loaded macOS machine, release build, 100–200 runs each: a
  firing Read went from 111 to 38 ms p50, and a Bash command firing several
  rules from 398 to 38 ms p50 (p99 788 → 69 ms). The silent path is
  unchanged (~10 ms). One git spawn costs ~30 ms here under load, so the
  issue's 30 ms budget is not met on this machine.

## v2.27.0

### Added

- **`amont-agent rules --json`.** One array, one object per rule and per
  assertion, with `id`, `kind`, `default_stance` (what ships), `stance`
  (what is in force here), `max_stance`, `per_1000` and `measured`. The
  keys are an interface: the homebrew tap reads them. `rules` now refuses
  any other argument (exit 2); until now it ignored them, so `rules --json`
  printed the text table.

### Fixed

- **The brew caveat names every rule that refuses by default.** It said
  only `pipe-to-tail` refuses, false since `plan-review-panel` shipped at
  deny in 2.22.0. The release now writes the list from the published
  binary's `rules --json` (`scripts/bump-tap.py`), and from 2.27.0 the
  formula's `brew test` checks it against the brewed binary.

## v2.26.0

### Added

- **`lint-suppression-added`: an edit that adds a lint suppression is
  advised.** On an Edit, MultiEdit or Write the hook rebuilds the file
  before and after (a bounded read that never opens a FIFO) and compares
  suppression markers, not lines: `# type: ignore`, `# noqa`,
  `# pyright:` headers, `eslint-disable`, `@ts-ignore`, `#[allow]`/`#[expect]`,
  `//nolint`, and a lint configuration made looser (tsconfig, eslint,
  pyright, ruff, Cargo `[lints]`, `.golangci.yml`). Editing a line that
  keeps its suppression, or moving one, is silent. The advice points at
  `general.no-disabled-safety`; the journal records the marker kind and
  whether the file was read whole or only the fragments were seen.
  Ships `advise`, ceiling `deny`. `tools/suppression-rate.py` prints the
  weekly rate from transcripts.

## v2.25.0

### Changed

- **A plan's sha ignores formatting.** `plan-sha` and the
  `plan-review-panel` hook read the plan as CommonMark (`pulldown-cmark`,
  pinned exactly), so a formatter that adds blank lines, rewraps lines,
  pads tables or changes list-marker or emphasis style keeps the review
  bound. Every word, number and operator still counts, code blocks and
  spans count exactly as written, and so does the kind of each block
  (`a * b` ≠ a list item `* b`). On the 44 of 47 real plans that prettier
  changes, 36 keep their sha; the 8 others had code or text rewritten.
  Reviews and baselines bound to the old byte sha still count during a
  transition: the hook journals `match=legacy` when one is used, and
  `plan-sha --legacy` prints that sha. Both are removed once the journal
  shows no `match=legacy` for 14 days.
- **An edited plan in a new session is a delta.** Its baseline is now also
  found by its H1 and `repos=`, so backend plus the reviewers of any new
  area are asked for, not the whole panel.
- **A plan whose sha cannot be computed is asked about, not passed.** A
  panic in the Markdown parser goes to the person; `plan-sha` exits 1.

### Added

- **`read-unbounded-large`: a Read with no window over a large file is
  advised.** A Read with no `offset`/`limit` of a regular file over 16 KiB
  says what it costs (up to 2,000 lines in every later turn) and how to
  take the part that is wanted; `offset: 1` with a `limit` is the way
  through for a deliberate whole read. Ships `advise`, ceiling `deny`.
  Plans (`.claude/plans`, `docs/plans`), `.diff`/`.patch`, media and
  `tool-results/` are exempt, and a file the session already read is
  `file-reread`'s to answer. `tools/read-rate.py` prints the weekly rate
  from transcripts.


### Fixed

- **`persisted-output-dump` sees a Windows path.** It matched
  `/tool-results/` only, so on Windows a Read, or a `cat`/`head`, of a
  saved tool result, spelled `\tool-results\`, went unadvised. Either separator, or a mix
  of both, now counts.

- **The pass-file guard refuses writes, not reads.** 2.24.0 refused any
  Bash command naming `~/.claude/amont-agent/implementation-review/`,
  `ls` included (#61). It now refuses a redirect into the store or a
  writing program (`rm`, `cp`, `mv`, `tee`, `python`, `sed`, `chezmoi`,
  `git`, shells, …) with a word naming it, and lets `ls`, `cat`, `find`,
  `grep` and the other readers look at the record. The Write/Edit half is
  unchanged.

## v2.24.0

### Added

- **`implementation-review`: one reviewer reads the diff before the push.**
  Before the push of a branch that carries a plan, an `implementation-review`
  agent has read the diff against the plan and the active rules, and its
  verdict is bound to the **canonical tree id** of the commit — the sha256
  of `git ls-tree -r` without `docs/plans/`, 64 hex in any object format,
  read-only — so recording the review in the plan never makes it stale and
  a code change does. The rule (ADR-0022, `work.implementation-review`)
  resolves the push, takes its base from the remote's default branch
  (`<remote>/HEAD`, `main`, `master`; never the tracking ref, never `HEAD`),
  declines silently when `docs/plans/` did not change or the tree was
  reviewed, and otherwise says why — missing, stale (both trees named),
  `rework` with no delta, or unknown — with the next step. The verdict is
  read from the completed agent's result; a `rework` never passes. Ships
  `advise`; one journal line per push, `review=` and `verdict=` in the
  excerpt for the soak.
- **`amont-agent tree-sha [--block] [-C <dir>] [--] [<rev>]`** prints the
  canonical tree id, or the `<<<TREE repo=<name> sha=…>>>` block the
  reviewer's prompt carries, `<name>` being the directory that holds the
  common `.git` so a worktree named after its task still names its
  repository. Exit 0 / 1 / 2.
- **The person's overrule.** A `rework` that survives the delta goes to
  the person on a marked question (`[implementation-review <repo>@<sha64>]`,
  options exactly Overrule / Fix / Hold); the hook records it at
  `PreToolUse`, trusts the answer only without pre-filled `answers`, and on
  `Overrule` writes the pass file itself — only when the transcript shows
  the `rework` being overruled.
- **Only the hook writes a pass file.** A Write, Edit or MultiEdit under
  `~/.claude/amont-agent/implementation-review/`, or a Bash command naming
  it, is refused whatever the rule's stance, with `.` and `..` folded
  first.

### Changed

- **Bash and AskUserQuestion payloads carry `transcript_path`**, as
  `ExitPlanMode` already did, and `rules::Context` carries it to a
  `confirm`.
- **`Confirmed::YesSaying`**: a `confirm` that learned its reason by
  looking gives the reason to speak and the excerpt to journal, in place
  of the finding's reason and the command span.
- **`mine` breaks a covered-by tie by stance.** When several rules fire on
  every call of a shape — every push rule fires on every push — the one
  that ships loudest is named, not the alphabetically first.

## v2.23.1

### Fixed

- **`preview register --help` is not a registration.** 2.23.0 told the
  session that a chained `--help` call "did not bind"; help registers
  nothing, and binding now ignores it.

## v2.23.0

### Added

- **Mockup mode in `preview register`.** When the previewed branch commits
  a picked mockup's artboards (`*.dc.html` under `docs/mockups/<screen>`, or
  `git config amont.agent.preview.mockups`), the guide must show the
  screen's path, a `Viewport: <width>px · <theme>` line, the artboard
  beside the built screen as files next to it (`artboard.png` /
  `after.png`, also `mockup` / `live`, state pairs by suffix), and a
  `## Differences from the mockup` section (`None`, or `fixed:` /
  `deliberate: <reason>` bullets). The range starts at the merge base with
  the default branch, never the upstream, so a pushed branch stays in
  mockup mode; artboards with no resolvable base are a refusal. The
  refusal gives a paste-ready block; PNG widths that differ by more than a
  tenth warn. The page shows each pair full width, linked to full size,
  with a CSS-only overlay toggle. Prompted by application-landscape PR
  #302, whose preview was approved-asked while the build diverged from the
  picked artboard.
- **`push-preview` holds an unapproved mockup-mode commit** at `deny`
  instead of advising, through a new `Confirmed::YesAt` floor that is
  capped by the rule's `max_stance` and never raised from `observe`. Other
  UI pushes are still advised.
- **`register` prints `label` and `aliases`.** The label is the checkout's
  directory `@sha7`; the aliases are the main worktree's directory and the
  origin repository's name. A marked question may name any of them, so a
  question about `app@abc1234` approves a commit registered from the
  worktree `app-wt-x`.

### Fixed

- **Binding failures reach the session.** A `preview register` that did not
  bind (chained after another command, run in the background, output not
  matching HEAD) was recorded only in the journal; the session asked the
  person anyway and the approval bound nothing. The hook now says so right
  after the command, with the command to run alone. An `Approve` on a
  question that names none of a preview's labels says it approved nothing,
  and the registration stays pending for a corrected question instead of
  being dropped.
- **A guide heading may carry a note**: `## Try it (about 2 minutes)` names
  the Try it section. Other trailing words stay a different heading.
- **`rules` shows the stance in force.** It printed what each rule ships
  as, so a rule promoted to `deny` in `~/.gitconfig` still listed as
  `observe` — the one command you would run to ask whether a rule is armed
  said it was not. It now prints the resolved stance, with
  `(ships as …)` beside it only when a key on this machine moved it; the
  same for assertions. `check` and `status` already did this.
- **`corpus check` names a path that exists.** A disagreement line printed
  the corpus path the binary was built from, which outside a checkout is
  somebody else's disk; it now falls back to `<rule>.cases`.

### Documentation

- **The README is short again**, and the detail it carried lives in the book:
  the full rule table (all 32 rules, `forge-merge-by-hand` and
  `release-tag-push` included) in `docs/rules.md`, the `push-preflight`
  rationale beside it. The book's repository, edit and site URLs pointed at
  `fredericrous/amont`; they name `amont-agent` now, and `analysis.md` is in
  the table of contents.

## v2.22.1

### Changed

- **`plan-sha` and the `plan-review-panel` hook skip YAML front matter**
  (a `---` first line through the next `---`) and the blank lines after
  it. A plan gains front matter when it lands in `docs/plans/`, so the
  landed copy now hashes like the approved file the reviewers read.
  Landing can therefore be checked on the file it writes. Plans without
  front matter hash exactly as in 2.22.0, and stored baselines stay
  valid. A `---` first line with no closing `---` is still text.

## v2.22.0

### Added

- **`plan-review-panel`**, a rule on `ExitPlanMode` that ships as `deny`
  (ADR-0022, `work.plan-review-panel`). A plan is presented for approval
  only after its expert review panel has run. The panel is computed from
  the default tree of each repository in the plan's machine comment
  (`repos=`): one reviewer per language, backend, platform for ops, Unix
  and TUI for a CLI, PO and architect for 500 files or own commits, and 4
  interface roles for a UI. Areas the plan declares it adds (`adds=`) are
  added. A review binds when a `plan-review-<role>` agent launched with the
  plan's review block completed. Completion is read only from structured
  transcript fields, never from notification text echoed in tool output.
  A pass is remembered by plan path and by body, so a later change needs
  only its delta: backend plus the reviewers of any new area. The model
  can fix a missing comment, a missing section or missing reviews, so those
  are refused. After two refusals, and whenever the hook cannot check (no
  transcript, git failed), the person is asked instead. See
  `docs/plan-review.md`.
- **`amont-agent plan-sha [--short] [--block [--lang <l>]] [--] <file|->`**
  prints the sha256 of a plan's canonical body, which is the plan without
  its review section, its full reviews and its machine comment, so writing
  review results never changes it. `--block` prints the
  `<<<PLAN path=… sha=…>>>` line a reviewer's prompt carries. Exit 1 on an
  unreadable file, 2 on a usage error.
- **`amont-agent plan-panel <plan.md>`** prints the review agents a plan
  still needs, computed by the same code the hook judges with: the whole
  panel, the delta since its last accepted body, or nothing (`current`).
  The `/plan-review` skill launches exactly what it lists.
- **`Decision::Ask`**: a hook answer of `permissionDecision: "ask"`, which
  hands the call to the person whatever the permission mode.
- `install` adds a `PreToolUse` block for `ExitPlanMode`.

## v2.21.0

### Changed

- **`preview register` is guide-first** (fleet rule
  `work.preview-is-guided`). A bare "[preview id] Ship repo@sha?" gave the
  person nothing to decide with. `--guide <file.md>` is now required: a
  markdown guide outside the worktree with the H2 sections `Where we are`,
  `What you should see`, `Try it` (at least one numbered step and one
  http(s) URL), `Reference` and `Already checked`, emoji and case aside. A
  guide missing any of them is refused (exit 1) with exactly what is missing
  on stderr; no guide at all is a usage error (exit 2).
- **The guide is rendered to `index.html` beside it**: a self-contained page
  (inline CSS, light and dark, no script) titled `repo@sha` plus the first
  line of `Where we are`, with a large "Open the app" link, the sections in
  order, the guide's images inline and a `before`/`after` pair side by side
  under `Reference`. The converter is hand-rolled for a small markdown
  subset and escapes everything else; no new dependency.
- **The JSON gains `guide`, `page` and `page_url`** (`file://`). The hook
  still reads 2.20.0's shape, and `attestation` is still printed (equal to
  `guide`) for one release so an older hook binds a newer registration. The
  journal's `registered` line names the page.

### Added

- `preview register --open` opens the rendered page with the platform opener
  (`open`, `xdg-open`, `cmd /c start`), fire-and-forget; a failure to open
  never fails the command.

### Deprecated

- `--attestation` is read as `--guide` for this release and refused unless
  the file is a complete guide; stderr says so. It goes in the next.

## v2.20.0

### Fixed

Findings from the first day of the preview-approval soak (ADR-0023).

- **`cd <worktree> && amont-agent preview register …` binds.** It was
  journalled `unbound: not a standalone command`. Leading `cd <literal
  path>` clauses joined by `&&` are now accepted, and the repository is
  resolved through them; it must still be the printed repository at the
  printed `HEAD`. Every other chain stays unbound.
- **Interface changes are judged per package.** A push touching only
  duro-design-system's `packages/cli` was advised because the repository
  root has a `dev` script. A changed file now counts only when its nearest
  `package.json`, read from the pushed commit, has a `dev` script or a UI
  package (`react`, `react-dom`, `react-native`, `react-strict-dom`,
  `@duro-app/ui`) in `dependencies` or as a required peer.
- **Comment-only diffs are not interface changes.** application-landscape
  #301 changed only comments under `app/` and was advised. A `.ts`, `.tsx`,
  `.js`, `.jsx` or `.css` file whose every changed non-blank line is a
  comment no longer counts; any doubt still does.
- **Journal lines name the repository pushed.** `push-preview`,
  `push-published` and preview events were recorded under the session
  cwd's repository; they now name the push target's or the registration's.
- **Answer latency is measured by the hook.** `duration_ms` in the
  `AskUserQuestion` payload is not the person's answer time (a minutes-long
  approval was journalled `option,0s`). The latency is now PostToolUse time
  minus the PreToolUse time recorded for the question, journalled as
  `option,<secs>s,dur=<duration_ms>ms`.

## v2.19.0

### Changed

- **One dispatch for every judge.** The hook, `check`, `backtest`,
  `corpus check`, `backtest --compliance` and `mine` now reach the rules
  through a single `rules::evaluate`, instead of each deciding for itself
  what to do with a command the lexer could not read. Every existing rule
  keeps today's behaviour exactly — skipped on an unreadable command, as
  before — and every corpus replays unchanged. The seam exists for rules
  built on a real shell analysis, which carry their own account of what they
  could not read and so may judge such a command.
- **`check --dialect bash|zsh|unknown`.** A rule may depend on which shell
  runs the command. The hook reads it from `SHELL` as the existing zsh rules
  already did; `check` is told, and defaults to `unknown` — which is also all
  the backtester can say, since a transcript does not record the shell.

### Added

- **`request-fanout`**, the first rule built on a real shell analysis. It
  counts the explicit command-line transfers a command may and must make —
  per destination, through loops, function calls, `case` arms and client
  options such as `--retry`, `--paginate` and curl URL ranges — and advises
  when one destination may see more than 50. It never counts what it cannot
  read: an unbounded or unparsed region is reported beside the counts, never
  folded into them. A paced poll — a loop that sleeps at least ten seconds
  on every path back to its head, with a small burst between sleeps — is
  not fan-out and stays silent. Replayed over 30 days (57,361 calls) it
  fires on the two forms of the 2026-09-27 incident and nothing else. Ships
  `observe`; its ceiling is `advise`, because every bound is an estimate of
  what a program may do at run time.
- **`amont-agent analyze '<command>'`** prints the shell analysis of one
  command as JSON, per call site — what `tools/shell-oracle` checks against
  bash and zsh actually running it.
- **Shell analysis** (`src/analysis/`): a parser for a declared subset of
  bash and zsh, an abstract interpreter over it, and models of the network
  clients. The contract — inputs, assumptions, the subset, and what
  `Unknown` and `Incomplete` mean — is in `docs/analysis.md`.
- **Stance ceilings.** Every rule declares the loudest stance it may take.
  The cap is applied after every configured key, so neither
  `amont.agent.stance deny` nor the rule's own key can pass it, and
  `graduate` refuses to promote past it. Every existing rule's ceiling is
  `deny`, so nothing changes for them; `amont-agent rules` names a ceiling
  only where it is lower.

## v2.18.0

### Added

- **Preview approval (fleet ADR-0023): `push-preview`, `push-published`,
  `amont-agent preview register`.** A commit that changes a user interface is
  published only after the person approved that exact commit on localhost.
  The agent verifies first, registers the clean worktree's preview
  (`preview register --url … --attestation <file outside the worktree>`, bound
  to the session and prompt by the `PostToolUse` hook), and asks a marked
  question (`[preview <id>]`, options `Approve` / `Request changes` / `Hold`).
  Only the person's selection — read from `tool_response.answers` — or a typed
  `approve|ship|lgtm|looks good` as the very next prompt approves; `yes`, `go`,
  `ok` and `continue` do not. A question the model pre-answered through the
  tool's own `answers` input never approves, and under `deny` is refused.
  `push-preview` ships advising and reads a documented subset of push shapes
  (explicit remote and refspecs, `-C`, `cd`); anything else is journalled as
  unresolvable, and held under `deny` in a UI repository. `push-published`
  records, never speaks: published with or without approval, already present,
  or unverified — the numbers the soak review is read from. See
  `docs/preview.md`.
- **Open plans in the session notice (fleet ADR-0022).** A session opening in
  a repository with `docs/plans/` gets one line per `active` plan — title and
  first unchecked phase — and one per pointer file; a malformed `status` is
  reported, since nothing else reads plan front matter.

### Changed

- `install` registers three more hook targets: `UserPromptSubmit`,
  `PreToolUse:AskUserQuestion` and `PostToolUse:AskUserQuestion`. Run
  `amont-agent install --write` after upgrading; `doctor` reports the
  missing targets until you do.

## v2.17.0

### Added

- **`unsplit-expansion` — the zsh trap that never errors.** bash splits an
  unquoted `$var` on `IFS`; zsh does not, so `set -- $rp` sets `$1` to the
  whole string and `$2` to nothing, and `for f in $files` runs once with every
  path glued into one name. Nothing fails: the command runs with the wrong
  arguments and reports success — six PR merges on 2026-09-21 went to
  `…/repos/fredericrous/sre-agent 41/pulls//merge` (URL rejected), and a
  Prometheus query the same day fed an empty window into `increase(…[0s])`.
  The rule reads only the two idioms whose sole purpose is splitting — `set
  [--] $var` and `for x in $var` — and stays silent on `"$var"`, `$@`, `$*`,
  positionals, `$dir/x` and `$(cmd)` (zsh DOES split a command substitution).
  Ships observing.

## v2.16.0

### Added

- **`amont-agent mine` — the step before a rule exists.** `backtest` can only
  price a rule somebody already thought of. `mine` replays the same
  transcripts, groups every Bash call by command SHAPE — the parse with the
  branch, the path, the number and the commit message masked out, the
  program, its verbs and its flag set kept — and ranks the shapes that went
  wrong. Wrong means one of two things the transcript itself records: the
  tool result carried `is_error`, or a near-identical command followed within
  a few tool calls, which is what a model does when its first attempt did not
  land. Only the HEAD of a run of near-identical calls counts, because a
  polling loop is one decision repeated and not nineteen mistakes — without
  that, the top line of the real report was `echo waiting` at 1,088 calls and
  a rate of 0.99. Shapes an existing rule already fires on are listed apart
  as `covered by <rule>` rather than proposed. `--min-support` (5),
  `--min-rate` (0.3), `--window` (3), `--json`, and `--format cases`, which
  writes the same file `explain --format cases` does, so a shape mined today
  is a reviewable case today. Nothing mined reaches the hook: the rule that
  ships is still written by hand.

- **`amont-agent explain <rule> --sample N --rank novelty`.** The default
  sample is the first N matches the walk met, which is the oldest project,
  the oldest session and — because a habit repeats — very often N spellings
  of one command. Novelty picks the N least like each other and least like
  the cases already in `tests/corpus/<rule>.cases`, by greedy max-min over
  the shape distance. Deterministic, and a second review pass does not hand
  back the first pass's cases. Default behaviour is unchanged.

- **`amont-agent backtest --compliance` — what the advice buys.** `advise`
  costs context tokens every session forever and the backtest only prices the
  cost. For every firing this asks what the model did NEXT: when the next
  equivalent command — same shape, within `--window` (20) tool calls — no
  longer matches, the habit changed; when it matches again, the advice was
  ignored or never arrived; when nothing equivalent followed, the firing is
  unanswered and counts towards neither. Per model id and per week, because
  models differ and a pooled figure hides which one is listening. `observe`
  rules are reported beside them as the control — they said nothing, so their
  share is the rate the habit corrects on its own. `deny` rules are left out:
  a refused command never ran, so there is no next command. Measured over
  44,750 Bash calls: `glob-in-flag-value` 93% complied against
  `equals-separator`'s silent 72%, and `path-operand-missing` 6%, which is an
  advise that is not earning its tokens.

### Changed

- **The transcript reader can say what became of a call.** A second walk
  (`for_each_transcript`) buffers a transcript, joins each `tool_result` back
  to its `tool_use` by id, and hands the file's calls over in order with the
  outcome and the issuing model attached — none of which the streaming walk
  could see, because both live on later lines than the call itself. Result
  lines are read with substring scans rather than a JSON parse: a result
  carries the whole output of the command, which is where all the bytes in a
  transcript are, and the two facts wanted are an id and a boolean. The
  backtester's own walk is untouched.

## v2.15.0

### Changed

- **The inside of a command substitution is read.** `$(…)`, backticks and
  `<(…)` were blanked to spaces, so `$(git push | tail -1)` was no
  pipe-to-tail and `$(stat -f '%Sm' f)` — the example in that rule's own
  header — fired nothing. Their insides are now clauses of their own,
  appended after the line's and marked `nested` with the substitution's
  offset; every rule judges them as it would the bare command. Two things
  know a subshell is a subshell: a `cd` inside one moves only that
  substitution's clauses (`cwd_at`), and `X=$(cat f)` is not a dump into
  the tool result (`whole-file-dump`, `persisted-output-dump`,
  `file-reread`). An inside that cannot be read — `$(eval …)` — adds nothing,
  as before. Backtested over 38,611 calls: 7 of 29 totals move, all up and
  all by a few — `stat-bsd-format` 15 → 23, `forge-merge-by-hand` 306 →
  318 (merges captured into a variable), `glob-no-match` +18.

- **`stat-bsd-format` stays silent on the portable pair** `stat -c … ||
  stat -f …`: one spelling tried, then the other, is the form that works on
  either stat — and, now that substitutions are read, the first thing the
  rule met was `"$(stat -c %s "$f" 2>/dev/null || stat -f %z "$f")"`, which a
  deny would have refused.

- **`check` labels a finding with the stance in force**, not the shipped
  one — `[deny, ships as advise]` for a graduated rule — since a reader took
  the old `[advise]` for the verdict the hook would give.

## v2.14.0

### Fixed

- **`glob-no-match` fired on `if [[ $x == *pat* ]]`.** The `[[` and `case`
  exemption looked at the clause's first word, and after `if`, `while`,
  `until`, `elif` or `!` that word is the keyword — so the bare test was
  silent and the introduced one was advised, twice in one live session
  (2026-09-14). The exemption now steps over the keyword. `if grep -q x
  dir/*.rs` still fires: the keyword exempts a test, not an expansion.

- **`file-reread` on a background task's output file** — Read while still
  empty, then read again once the task had written to it — is the shape the
  size-and-mtime fingerprint below was missing live; pinned by a test of its
  own.

- **`worktree-remove-force` corpus topped up to 14 reviewed** (three dirty
  force-removals from the 30-day journal, two `--force`-on-another-verb
  negatives) so `graduate … --to deny` clears its 12-case gate.

- **A stance kept in a file your global config `include`s was invisible.**
  `git config --global --get` does not follow `include` or `includeIf` unless
  told to (measured on git 2.55), so a stance in the file a work identity or a
  personal one usually lives in read as unset, and the rule kept refusing. The
  reader now passes `--includes`; the scope stays what it was — the global and
  system files, and only what THEY name.

- **A Read was remembered before it happened.** The record was written on
  `PreToolUse`, even on the way to a refusal, so a Read that was refused or
  that failed on a path that is not there was on record, and the retry was
  told its contents were already in context. A Read, and a `cat`, are now
  remembered on `PostToolUse` — once the tool has reported it ran. This adds a
  `PostToolUse` entry for Read to the install; re-run
  `amont-agent install --write` (`doctor` says so).

- **`file-reread` trusted the session record over the file.** The Edit and
  Write tools were the only writes it knew about, so a file changed by
  `sed -i`, a formatter, `git checkout` or another session was still "unchanged
  since". A read is now recorded with the file's size and modification time,
  and a file that no longer matches is read again without comment.

- **`push-landed` asked `origin` about a push that went to a fork.** A `git
  push` that names no remote goes where `branch.<name>.pushRemote`, then
  `remote.pushDefault`, then `branch.<name>.remote` says; the assertion read
  only the last of those and accused a push that had landed. It now resolves
  the destination in git's own order.

## v2.13.0

### Added

- **`forge-status-stale-row`** — reducing a commit's append-only `/statuses`
  list by position. The endpoint returns every TRANSITION, newest first, one
  row per context per change, so it has to be deduped — and the obvious
  reduction, keep the first row seen, is wrong. A job that starts and is
  skipped inside one second emits `pending` and `success` with the SAME
  timestamp, and the API returns the pending row first, so that check reads
  `pending` for as long as anyone asks.

  The failure is silent and shaped like patience: an `until` loop on top of
  that reduction never exits, the run is green, the PR is mergeable, and the
  output prints `pending` — exactly what a not-yet-finished check prints. It is
  the mirror of `poll-blank-verdict`, which fires when a wait stops TOO EARLY
  because a blank read as a verdict; this one is a wait that never stops
  because a stale row read as the present.

  Measured over 35,165 calls and five weeks: 5 matches, all inside ONE day —
  0.8 per 1,000 that week, 0.0 in the four before. That shape is the point. The
  reduction had been written into a skill the day before as "keep the FIRST
  (newest) entry", so every later poll copied it, and one of them pinned a
  homelab deploy PR at `pending` while all 22 of its checks were green. A
  defect that arrives by being written down does not trend; it appears at full
  rate the moment the instruction lands. Ships `observe`.

## v2.12.0

### Added

- **`forge-merge-by-hand`** — merging a pull request by POSTing to the forge
  API. `POST /repos/{owner}/{repo}/pulls/{n}/merge` merges; it does not consult
  check runs, and answers `200` identically whether the run concluded success,
  concluded failure, or never started. The web UI greys the button out, the API
  does not, and neither does a shell. Silent by this crate's admission test: a
  merge onto red is indistinguishable at the call site from a merge onto green,
  so no correcting loop can form from the outcome — it is found later, in
  `main`, by someone else.

  Measured over 34,905 calls and five weeks, per 1,000: `0.3 → 4.7 → 4.9 →
  13.8 → 7.1`, 221 matches. That inverts the shapes this crate deliberately
  leaves alone. `--no-verify` fell 25.9 → 5.4 and `git add -A` 42.5 → 5.4 once
  they had consequences a loop could see; this one climbs roughly twentyfold,
  because improvising the procedure **works** — the merge succeeds, the session
  continues, and the shape gets repeated for every later merge rather than the
  instruction naming a skill being re-read.

- **`release-tag-push`** — pushing a version tag, which publishes. A `v*` tag
  drives the build-and-publish workflow, and that workflow reporting `success`
  means only that no step exited non-zero: the artefact can still be stale, or
  built from the wrong commit if the tag landed on the previous HEAD.
  `tag-after-commit` catches that when commit and tag are chained; typed as
  separate commands, nothing did. On an immutable registry the mistake cannot
  be withdrawn, only superseded.

  178 matches over 34,950 calls, per 1,000: `6.9, 4.6, 6.3, 3.8` — noisy, not
  climbing. Ships at `Observe`, and the reason is what it matches: pushing a
  version tag is not a mistake, it is the correct final step of a release, and
  this fires on every one of them. `Advise` would put a paragraph in front of
  an action that is usually right. Kept for cost-of-a-miss rather than
  frequency, with a real rate underneath it for a later graduation.

  The first rule aimed at skill bypass rather than at a wrong command, and the
  first to ship at `Advise` without serving time at `Observe`: the backtester
  supplies the baseline retroactively, which is what it is for, and `Advise` is
  the untried rung — this had never been said at the moment it happened, only
  written down somewhere read hours earlier. Not `Deny`, because an API merge
  is legitimate when the checks really were read first.

  Matches only the raw numbered endpoint, never `gh pr merge` — that is the
  documented last step of the procedure, so firing on it would fire on correct
  use. Requiring the `merge` child of a numbered pull request keeps `/pulls`,
  `/pulls/10` and `/commits/{sha}/status` silent.

## v2.11.0

### Changed

- **Opacity is per pipeline, not per line.** One `xargs` or `sh -c` anywhere
  used to make the whole command unreadable, so every rule went silent for
  every other clause on it. Measured over 33,774 real commands: 369 were
  opaque and 218 of those had a readable pipeline thrown away — the recurring
  shape being `git status -s | xargs git add && git commit … | tail -1`, whose
  second run is exactly what the only blocking rule exists for. The unit is
  the pipeline because `|` chains one command's output into the next, so a
  stage we cannot read makes that run unreadable; `&&`, `||` and `;` do not.
  Unreadable clauses are marked in place and never removed: dropping them
  would leave a clause's `next` still saying `Pipe` while the neighbour is now
  some other run's, inventing a `git push | tail` in the rule that refuses.
- **`eval`, `source` and `.` still hide the whole line.** They run in this
  shell and can move it, and every `confirm` that resolves a path depends on
  knowing where the command runs. Excluding them removes that entire class by
  construction rather than defending against it, at a cost of 44 commands.
- **A partly-read command never refuses.** Findings from one are capped at
  advise whatever stance the rule carries, and journalled under their real
  stance so the evidence accumulates. Total opacity would have let the command
  run; blocking on half a reading is the worst outcome available.
- **`backtest` prints what it could not read** — `opaque` was counted and
  never shown — and `check` names the unread run beneath the verdict.

### Fixed

- **Two rules re-derived what the lexer had already decided.** `sed-in-place`
  scanned every word for `-i`, so `env -i sed s/a/b/ f` found `env`'s flag and
  advised about a spelling nobody wrote. `kubectl-gitops` re-found the program
  by name, which lands on the flag's value in `sudo -u kubectl kubectl apply`,
  so an imperative write went unremarked. `program_index` is `pub(crate)` now:
  a rule that reads past the program asks rather than walks the words itself.

## v2.10.0

### Added

- **The file tier.** `install --write` now adds a `PreToolUse` entry for
  `Read|Edit|Write|MultiEdit` beside the Bash one (`doctor` says so until it
  is re-run), and the hook keeps one small record per session under
  `<config>/amont-agent/sessions/`: every Read, every `cat`-shaped dump, and
  every Edit or Write, by path. Nothing else in the crate remembers anything
  between calls; this is the narrowest state that answers one question.
- **`file-reread`**, advising: a Read — or a `cat`, `sed -n`, `head` — of a
  file this session already read, with nothing written to it since. Measured
  over 41,700 tool calls: 3,381 such re-reads in two sessions of every three,
  15% of every byte the tools returned. A write in between makes the re-read
  right, and the rule says nothing; a different `offset`/`limit` window is a
  different read. `examine` never fires — the backtester has no session to
  consult — so its evidence is the transcript measurement.
- **`whole-file-dump`**, advising: a file poured whole into the tool result
  (`cat FILE`, `sed -n '1,400p'`, `head -200`) where the Read tool would have
  given line numbers, a cap and a window. Files opened this way were 31.5% of
  all tool-result bytes. `confirm` looks at the file: a whole dump under 4 KB,
  a window under a hundred lines, a pipe or a redirect are all left alone.
- **`persisted-output-dump`**, advising: reading back whole a tool result the
  harness saved to a file for being too large — 31 of 83 were, within five
  calls — when `grep`, `head -c` or a windowed Read would take the part that
  was wanted.

### Changed

- **`foreground-poll` compares the loop's budget with the call's timeout.**
  `confirm` now reads the counter (`seq 1 36`, `{1..20}`, `-lt 40`), the
  deadline (`SECONDS+540`, `--timeout=180s`) and the `sleep`, and stays silent
  when the loop's own budget fits inside `tool_input.timeout` (two minutes
  when unset). What is left is a loop that can outlast its clock — the shape
  behind all 110 ten-minute kills measured, every one in the foreground. That
  is the precision a `deny` needs.
- The payload now carries `tool_input.timeout`, and a `Context` its
  `timeout_ms()`.

## v2.9.0

### Added

- **`path-operand-missing`**, advising. A read of a path that is not there —
  `grep -rn X app e2e docs` after `e2e` was renamed, `wc -l` over a file that
  moved, `cat` of a package not installed here. At a terminal that is the
  loudest failure there is; under the Bash tool it is not: `grep` is Claude
  Code's function over ugrep, where a missing path is a `warning:` in
  mid-stream while matches from the other operands print normally, and the
  coreutils print one line and carry on, with the chain's last clause holding
  the exit status. Measured over 32,710 calls: 206 such reads, 71% reported
  as success, the path never mentioned again in two of three. `examine`
  fires on a reader with a literal path operand; `confirm` asks the
  filesystem. Probes (`2>/dev/null`, `||`, `[ -f`), sequences that may have
  just created the path, and anything inside `ssh`/`kubectl exec` are left
  alone.
- **`stat-bsd-format`**, advising. `stat -f '%Sm' file` on GNU coreutils
  reads `-f` as `--file-system`, takes the format as a filename, and prints
  the filesystem report for the real file — six lines and exit 1, which a
  `$(stat -f …)` substitutes where a timestamp was wanted. The mirror of
  `sed-in-place`: `confirm` runs `stat --version`. Rare, and the last spelling
  on a GNU-first Mac that succeeds into the wrong answer. Known gap: a
  `stat` inside `$( )` is a substitution the lexer blanks, so the most
  common real shape is invisible to it.
- **The session notice names the grep shim.** Claude Code's shell snapshot
  runs `grep` as ugrep with `--ignore-files`, so a recursive grep skips every
  .gitignored path silently — 3,128 recursive greps measured, and
  `--no-ignore-files` used zero times. Undetectable per call (the shape is
  one call in ten), so it is said once at session start, only where a
  snapshot defines the function.

### Measured, not built

The GNU-versus-BSD hypothesis for `awk`, `xargs`, `tar`, `column`, `date`,
`base64` and the coreutils: 85 mismatches in 32,710 calls, 70 of them
`sed -i ''`, everything else 0 or 1. Claude Code's `find` is bfs, which
implements every GNU primary tried.

## v2.8.0

### Added

- **Three rules for the shell the Bash tool actually runs.** It is zsh, not
  the login shell, and two of zsh's defaults turn ordinary bash habits into
  silent failures. `glob-no-match` (advising, with a `confirm` that expands
  the pattern against the directory the clause runs in): an unquoted glob
  operand that matches nothing aborts the clause before it starts, the
  `2>/dev/null` beside it cannot hide the shell's own message, and a later
  clause carries the exit status — measured, 86% of 212 real cases came back
  reporting success, and in 170 of them files that did exist went unread too.
  `glob-in-flag-value` (advising): `--include=*.ts` is expanded, or fails,
  before grep sees it — 95% of 132 reported success. `equals-separator`
  (observing): a word beginning with `=` is a command lookup under zsh's
  `EQUALS`, so `echo ===` and `[ "$a" == "b" ]` fail and take every later
  clause with them — loud in 91% of 78 cases, which is why it only watches.
  All three confirm the tool's shell first (`tool_shell`) and stay silent for
  bash, which passes an unmatched glob through as text. This revisits the
  `fish-glob` rule deleted before 1.0: its "fails loudly" argument was made
  from command shape, and the shell's diagnostics say otherwise.

## v2.7.0

### Added

- **`stdin-hang`**, observing. A command that will read standard input with
  nothing on it — `cat > file`, a bare `python3`, `tee` outside a pipe, `sort`
  with no file — does not fail under the Bash tool: stdin is open and never
  closes, so it blocks silently until the tool's ten-minute clock moves it to
  the background, where it blocks some more. The crate's admission test, met
  exactly: nothing names the cause, so no correcting loop can form. Fed is a
  pipe, any `<` redirect, a heredoc, a here-string or a process substitution.
  Measured over 32,401 real commands: one firing, the `cat >` that cost its
  author ten minutes the night it was written, and no false positive once
  `--version`/`-v` were understood as exiting before reading.

### Fixed

- **The lexer reads `<<< word` as a here-string.** It was read as a heredoc
  with no terminator, which made the whole command opaque — every rule said
  "no opinion" on `bc <<< "1+1"` and `python3 <<< 'print(1)'`.
- **A process substitution after a redirect is the redirect's target.** In
  `grep x < <(cmd)` the `(` ended the clause and the `<` was lost, so the
  command read as fed by nothing. `cat <(sort a)` was the same shape.
- **A clause remembers that it carried a heredoc.** The operator, tag and body
  are all consumed by the lexer; `Simple::heredoc` now records that stdin was
  fed, which `stdin-hang` needs and nothing else could see.

## v2.6.0

### Added

- **`status` reads the journal.** It always promised to — *"every rule, its
  stance, and what it has seen"* — but every function in `journal.rs` wrote and
  none read; the only way to ask was `awk` on the file. A `seen, last 30 days`
  column now counts, per rule, what was denied, advised, watched, and how often
  `confirm` declined — with the leading reason. That last number is the one the
  observe-then-graduate loop runs on and the one nothing else can supply: the
  backtester replays `examine` against a world that has moved, so it never runs
  `confirm`. First read of the real journal: `push-preflight` 2 advised against
  143 unconfirmed, `foreground-poll` 24 against 120, `branch-force-delete` 0
  against 19 — rules whose precision lives entirely in `confirm`, now visible.
- **The journal records why `confirm` said no**, in the rule's own words, where
  it used to write the literal `skipped`. A rule declined a thousand times for
  `already in a linked worktree` is a rule watching a convention being followed,
  and that sentence is what tells a reader whether it is precise or merely quiet.
  Older records still count; they show no reason rather than an invented one.
- **`doctor` names the observing rules** beside the acting ones. A rule that
  ships `observe` is live and journaling from its first release, and a line that
  listed only what refuses read as if it were not installed at all.

### Fixed

- **`stale-base` no longer abandons a script at a bare `git`.** Its clause loop
  used `?` on `cmd.subcommand()`, so `git; git checkout -b feat/x` ended the scan
  before reaching the checkout. `let else` skips the clause instead.

- **The id column in `status`, `rules` and `corpus check` is now measured from
  the ids, not written down.** It was the literal `18` in four places.
  `worktree-remove-force` is 21 characters and pushed the later columns out of
  line; `worktree-isolation` is exactly 18 and ran into the next column with no
  space at all, which is how `worktree-isolationobserve` reached a release. Not
  only cosmetic: `tests/stance_scope.rs` reads a stance out of those columns by
  whitespace position, so a glued line hands back the wrong field — latent only
  because the fixtures ask about short ids. A test now walks every listing and
  asserts the first word of each row is an id the binary actually declares.

## v2.5.0

### Added

- **`worktree-isolation`**, observing. A working directory has one HEAD. When
  an agent and a person are both in the primary checkout, a branch created or a
  `--hard` reset by one moves the ground under the other: uncommitted edits ride
  onto a branch they were never meant for, or are reverted outright. Git prints
  nothing unusual — the checkout succeeds — so no correcting loop forms from the
  outcome; the first sign is a file that "went missing", found much later.
  `examine` fires on shape at 5.6 per thousand, flat across four full weeks of
  31,119 calls. `confirm` supplies the two facts that make it a finding: the
  command runs in the **primary** checkout (`--git-dir` equals
  `--git-common-dir` only there), and that repository **already has linked
  worktrees**, which is the evidence that someone is there to collide with.
  Most matched shapes are `cd <repo>-wt-<slug> && git checkout -b …` — the
  convention being followed — and `confirm` silences every one of them.
  Navigating back to the default branch, and `git worktree add -b` itself, are
  never matched: the second is the remedy, and a rule its own advice trips is
  unobeyable.

## v2.4.0

A guard that only ever read commands before they ran now also checks what a
command that reported success actually did. `git push` exiting 0 without the
push landing, `gh run watch --exit-status` returning 0 for a run that concluded
`failure`, a `v*` tag on stale HEAD: all of them report success, and none of
them leaves anything behind for a correcting loop to notice. The same session
that built this produced a fresh example of the class — a polling loop that read
`Could not resolve host` as a CI verdict and announced it as fact — which is the
other half of this release.


### Added

- **`poll-blank-verdict`** — a polling loop that stops on any value other than
  the one it names, so a failed lookup's empty string ends the wait and gets
  reported as the answer. Measured live on 2026-09-06: a laptop woke from a
  four-hour sleep, the loop resumed 3.6 seconds later before the resolver had
  settled, `curl` printed `Could not resolve host`, and the loop announced a CI
  state of "" as fact — twenty-seven seconds later the same name resolved in
  40 ms. It is `pipe-to-tail`'s failure in a different costume: the absence of
  an answer treated as one. 33 firings in 30,486 calls, all reviewed into the
  corpus; ships at `observe`, and the corpus already clears the graduation gate
  if you want `advise`.


Every rule so far reads a command before it runs. That catches a mistake you
can see in the command string, and misses the other half: a command that ran,
exited 0, and did not do the thing.

### Added

- **A second tier: assertions, on `PostToolUse`.** An assertion checks what a
  command that reported success actually did. The first one is `push-landed`:
  after `git push` exits 0, it asks the remote whether the branch is there, at
  the commit you have, and states the two SHAs when they differ. That is the
  2026-08-20 incident — several pushes reported exit 0 and had never left the
  machine — and denying `pipe-to-tail` removed one cause of it, not the class.
  `Everything up-to-date` is also exit 0.
- **`install` now writes three settings entries, not two.** The new one is
  `PostToolUse` on `Bash`. Re-run `amont-agent install --write` to add it;
  `doctor` warns until you do. **Nothing else changes if you don't** — the
  existing two entries keep working exactly as before.
- **`backtest` and `explain` accept an assertion id**, replaying its pure
  `examine` like any rule's. Read the rate correctly: for a rule a firing is a
  mistake caught, for an assertion it is a question asked. `push-landed` fires
  on about one Bash call in twenty-six — that is the cost of one
  `git ls-remote`, not the cost of speaking, and the new `routine` trend label
  says so rather than pretending a habit is failing to improve.
- **`docs/assertions.md`**, and `rules` lists assertions beside the rules.

### Notes

- **An assertion cannot refuse** — the tool has already run, so `deny` speaks
  exactly like `advise`, as it does at a session opening.
- **`PostToolUseFailure` is ignored on purpose.** A failed command is already
  in front of the model; there is nothing invisible left to point out.
- **Assertions ship at `observe`**, like everything else here: they journal and
  say nothing until you promote them with
  `git config --global amont.agent.push-landed.stance advise`.
- **A `verify` can never prompt.** `GIT_TERMINAL_PROMPT=0`, askpass disabled,
  ssh in `BatchMode`, five-second deadline. Hooks have no controlling terminal,
  so a credential prompt would hang the session rather than fail.

## v2.3.0

A stance is a statement by the person at the keyboard. Until now the
repository the agent was standing in could overrule it.

### Changed

- **Stances, and every `amont.agent.*` key, are read from `--global` and
  `--system` git config only.** Git's own search order ends at `--local` and
  `--worktree`, and the last file wins — so a `.git/config` outranked the
  answer you set, and `git config` is not a command any rule here refuses,
  which means the agent whose command was just denied could write one.
  `graduate` and `demote` already wrote `--global`; a stale `--local` key had
  been silently outranking them. **If you set a stance with a bare `git
  config` inside a repository, it is now ignored — re-set it with
  `--global`.**
- **`GIT_CONFIG_GLOBAL` and `GIT_CONFIG_SYSTEM` are no longer stripped at
  startup.** The `GIT_*` sweep that removes `GIT_DIR` and friends — there so
  a session started inside a git hook cannot point our git commands at the
  wrong repository — was taking these two with it, and they say where config
  *lives* rather than which repository this is. Anyone keeping their git
  config somewhere other than `~/.gitconfig` had every stance ignored.
- **The journal is created `0600`, not `0644`**, and an existing `0644` one
  is narrowed in place the next time it is written. It holds command text,
  which the redactor already treats as carrying credentials; the mode should
  have said the same thing. A stricter mode is never widened.

### Fixed

- **A wrapper's own flags are no longer read as the program.** `nice -n 10
  git push`, `sudo -u root git push`, `timeout -k 5 90 git push` and `env -i
  git push` resolved to `-n`/`-u`/`-k`/`-i`, so every rule keyed on `git`
  went silent on the ordinary spelling of three of the six wrappers the
  reader exists to see past. The program's index now comes from the same walk
  as its name, so a program name appearing earlier as somebody else's
  argument (`sudo -u git git push`) can no longer displace it.
- **Redaction follows a credential into the next word.** `--password=x` was
  redacted and `--password x` was not, and neither was `Authorization: Bearer
  <jwt>`. Whatever closes the word — a quote, a comma — is kept attached, so
  the sample stays a command a reader can parse.
- **`uninstall` leaves an empty hook block the author wrote.** It dropped
  every block with an empty `hooks` array, which is not the same set as the
  blocks it emptied.
- **The `agents-md` notice drains amont's stderr while it runs** rather than
  after it exits. A child that filled the pipe buffer would have blocked in
  `write`, never exited, and been killed by the five-second budget — the
  notice going missing exactly when there was most to say.

### Added

- `AGENTS.md` and `CLAUDE.md` are now committed. They are generated by `amont
  agents-md` and had only ever existed in the author's working tree, so
  nobody who cloned this repository got them — and `amont agents-md --check`,
  which the session notice shells out to, had nothing to compare against.

## v2.2.0

Seven rules mined from the transcripts: nineteen thousand Bash calls across
forty-two sessions, sorted by what failed, was killed, or drew a correction.

### Added

- **`foreground-poll`**, advising. A polling loop (`until … do sleep 30;
  done`) or `gh run watch` in the foreground, where the Bash tool's clock
  kills it — 96 commands died at the ten-minute cap, sixteen hours of
  waiting for a kill. `confirm` reads `run_in_background` from the payload
  and stays silent for a call that is already detached.
- **`sed-in-place`**, advising. `sed -i ''` on GNU sed reads the empty
  string as the script (40 of 47 uses failed with `can't read s/…`); bare
  `-i` fails the same way on BSD. `confirm` asks `sed --version` and speaks
  only when the spelling and the sed disagree.
- **`kubectl-gitops`**, advising. An imperative `kubectl apply|create|patch|
  scale|delete …` from a repository that Flux or Argo reconciles: the
  controller reverts the change or the repository stops describing the
  cluster. Deleting a pod or a job is a restart, not drift, and stays
  silent; `confirm` looks for a reconciler's resources among the tracked
  YAML.
- **`tag-after-commit`**, advising. `git commit … && git tag vX` in one
  command: a refused commit leaves the tag on the previous one, and a
  tag-driven release publishes stale code under a new version — once, to
  npm, unrecoverably. Shape only.
- **`worktree-remove-force`**, advising. `--force` deletes whatever the
  worktree still holds; `confirm` runs `git status` inside it and speaks
  only when something would be lost.
- **`amend-pushed`**, advising. `git commit --amend` when a remote-tracking
  branch already contains HEAD.
- **`branch-force-delete`**, observing. `git branch -D` on a branch no
  remote has and the default branch does not contain.

### Changed

- The hook payload now carries `tool_input.run_in_background`, exposed to a
  rule's `confirm` as `Context::background`.

## v2.1.1

### Changed

- **`push-preflight`** now points at `amont rehearse --wait` (amont ≥ 1.28):
  it runs the push gate on a snapshot of `HEAD`, or follows the rehearsal a
  commit already started in the background, and stamps the tree. `amont run
  pre-push` remains the spelling on 1.27, and the remedy says so.

## v2.1.0

A new advisory rule for the moment a push is about to run a slow gate
inside its own connection.

### Added

- **`push-preflight`**, advising. A `git push` in a repository where amont
  runs a test gate at push time, on a tree that has not been rehearsed, is
  told to run `amont run pre-push` first. git opens its connection to the
  remote before `pre-push` and holds it idle for as long as the gate takes;
  a remote that closes idle sessions — Forgejo's own git timeout is six
  minutes — kills the push after the gate has already passed, and the
  failure reads as network. Measured 2026-09-04: three pushes in a row died
  that way, each paying the full suite, before a `--no-verify` retry of the
  already-attested tree went through — the bypass this rule exists to make
  unnecessary. amont ≥ 1.27 stamps the tree a passed gate ran against and
  `amont run pre-push` stamps `HEAD` with no connection open, so the push
  that follows skips the suite. `examine` fires on the shape of a push (not
  `--dry-run`, not `--no-verify`, not amont's own notes push); `confirm`
  stays silent unless amont guards the repository (an amont shim in
  `hooks/pre-push`), `amont list --json --stage pre-push` says a test gate
  runs, and `refs/notes/amont-gate` carries no `pre-push-*` token for
  `HEAD`'s tree.

### Removed

- `packaging/amont-agent.rb`, the seed used once to create the tap's formula.
  It has said `version "0.0.0"` with zero checksums ever since, while the
  real formula moved to 2.0.2 — a file that looks authoritative, is not, and
  drifts further with every release. Nothing referenced it.

  The tap is the single source for the formula, and `scripts/bump-tap.py`
  rewrites it on each release. amont keeps no seed either.

  **What is still missing, and is the real gap:** nothing verifies that the
  tap's formula can install what a release actually shipped. `publish-tap`
  runs `ruby -c`, which proves the file parses and nothing more. amont's own
  formula kept a `bin.install "amont-agent"` line for three releases after
  that binary left the archive, so `brew install` failed outright the whole
  time while every release went green — the checksums matched, the syntax
  was valid, and nobody ran brew. A stale copy in this repository would not
  have caught that; a post-publish `brew install` from the tap would.

## v2.0.2

### Fixed

- **`doctor` no longer accuses a live guard of being dead.** `SessionStart`
  writes the heartbeat once, at the beginning of a session, so any session
  open longer than the six-hour grace made the heartbeat age while the
  transcript kept being written — and `doctor` reported

  ```
  ✗ the guard has not run in 14h
  ```

  with the journal in the same directory, last written seconds earlier by a
  real `pipe-to-tail` denial. A long session is the normal case for this
  tool, so the check was accusing it of the one thing it was demonstrably not
  doing, and sending people to read debug logs for a hook that was working.

  The journal was already read for exactly this purpose and then never
  consulted at the verdict. It now is. Liveness takes the later of the
  heartbeat and the last firing, so the journal keeps the property its own
  comment claimed — it can confirm, never accuse: a genuinely quiet period
  leaves no entries and the heartbeat still decides.

- **`doctor` no longer writes to the journal it is inspecting.** The probe
  that proves the guard works feeds the real binary a command it must refuse,
  and that firing was recorded like any other. So every health check added a
  synthetic `pipe-to-tail` denial to the measurement — the same data `status`
  counts and the per-1000 evidence that gates `graduate` comes from. A rule
  looked more necessary the more often you asked whether the guard was
  healthy.

  It also made the liveness check above unfalsifiable once it started reading
  the journal, since the journal would always be seconds old by the time it
  was read. Both were found by the same test.

## v2.0.1

### Removed

- **There is no npm package, and there will not be one.** `amont-agent` was
  published to npm as part of v2.0.0 — or rather, five of its seven packages
  were, before npm's spam filter rejected the sixth by name. That block was
  worth listening to, because it stopped a package that should not have
  existed.

  `install` bakes the ABSOLUTE path of the running binary into
  `settings.json`, deliberately: a `PATH`-resolved command exits 127 into
  Claude Code's non-blocking bucket the moment `PATH` differs, which disables
  the guard with nothing to notice it. npm cannot supply a stable absolute
  path. Under `npx` the binary sits in npm's `_npx` cache, which npm garbage-
  collects. Under a project-local `npm i -D` it sits in one project's
  `node_modules`, while the guard it configures is machine-global — so
  `rm -rf node_modules` in a single repository would silently disable the
  guard for every session on the machine.

  amont's npm package exists for a reason that does not transfer: it is a
  per-repository tool, and `npm i -D amont` plus a `prepare` script makes the
  hooks travel with the repository. This is per-developer machine
  configuration, and nothing about it belongs to a project.

  The five platform packages published under v2.0.0 have been unpublished.
  The root package `amont-agent` was never published — the release workflow
  publishes platform packages before the package that depends on them, so
  the failure stopped short of creating a root package with a broken
  `optionalDependency`.

  **Install with Homebrew, cargo, the shell installer, or a release binary.**
  Each hands `install` a path that stays put.

## v2.0.0

`amont-agent` is now its own project. It was previously a third binary inside
the [amont](https://github.com/fredericrous/amont) release — bundled in the
tarball, in the `amont` npm package, and in amont's installers.

**Nothing about how the guard behaves has changed.** The hook's output is
byte-identical to 1.18.2 for every rule. Config keys are unchanged
(`amont.agent.*`, `$AMONT_AGENT_OFF`), the journal is still at
`~/.claude/amont-agent/journal.log`, and an existing `settings.json` entry
keeps working.

### If you had it from amont

Your installed copy still works and is not removed. amont 1.19.0 stops
shipping it, so to keep getting updates install it from here:

```sh
brew install fredericrous/tap/amont-agent
# or
curl -fsSL https://raw.githubusercontent.com/fredericrous/amont-agent/main/install/install.sh | sh
```

Then `rm ~/.local/bin/amont-agent` is safe once the new one is on `PATH`, and
`amont-agent doctor` will confirm which one Claude Code is actually running.

### Why the major bump

The version had to exceed 1.18.2 on crates.io regardless. `2.0.0` marks the
real break — it is no longer bundled and must be installed separately — and
keeps the two version streams independent, so `amont 1.19` and
`amont-agent 2.0` never look like they must match.

### Changed

- **No `amont-runtime` dependency.** Six small modules replace what this crate
  used to reach for. `cargo tree` is now `serde` and `serde_json` and nothing
  else — both only for *reading*.
- **A cloned repository can no longer weaken a stance.** amont's config reader
  lets a repository's committed policy `set` lines outrank system and global
  git config — correct for a hook manager, wrong for a guard, because it meant
  a cloned repository could set `amont.agent.<rule>.stance = observe` and
  disarm the guard on the machine of whoever cloned it. The reader here has no
  policy ladder. Stances answer to your own git config and to nothing a
  `git clone` can carry.
- **`settings.json` permissions are no longer widened.** The previous write
  path set mode `0644` unconditionally. An existing file now keeps the mode it
  had, and one created here starts at `0600` — it can hold MCP environment
  blocks, and those hold credentials.
- **The stale-`AGENTS.md` notice now shells out** to `amont agents-md --check`
  instead of linking amont's generator, and decides on amont's *stderr* rather
  than its exit code. `agents-md --check` returns 1 for a file it could not
  read as well as for a drifted one, so the exit code alone would announce
  staleness for a permissions error. With no `amont` on `PATH` the check is
  silent, which is the right answer for anyone who does not use amont.

### Fixed

- **The declared MSRV was not buildable.** Every published version up to 1.18.2
  claimed `rust-version = "1.74"`, inherited from amont's dependency-free
  commit path and — as that manifest's own comment predicted — long since
  drifted: `serde_json`'s `preserve_order` pulls `indexmap` → `hashbrown
  0.17.1`, which is edition 2024 and requires 1.85. Cargo 1.74 could not parse
  it at all. The floor is now **1.85.0**, measured (1.84 fails, 1.85 passes)
  and enforced by CI against the committed lockfile.

### Fixed (2)

- **A closed pipe no longer panics.** `amont-agent rules | head`,
  `--help | grep -q`, or any listing whose reader hangs up early printed a
  Rust backtrace — "failed printing to stdout: Broken pipe" — instead of
  dying from the signal like every other Unix filter. Rust ignores SIGPIPE at
  startup, so `println!` hits EPIPE and EPIPE is a panic.

  This is a bug the split introduced by omission: amont's `main` has restored
  SIGPIPE's default disposition since `amont list | head` panicked, and this
  crate left the workspace with the modules it imported rather than the ones
  it needed. The v2.0.0 release dry run caught it, from a smoke step doing
  `amont-agent --help | grep -q backtest` — which failed on exactly one of
  six build targets, because the output is small enough that whether the race
  fires depends on the machine.

### Added

- **Documentation.** `backtest` → `explain` → `corpus check` → `graduate` is a
  coherent measure-then-block workflow and was previously undocumented
  anywhere. It now has [a page of its own](docs/measuring.md), with the
  `pipe-to-tail` decision as the worked example.
- Windows is now in the test matrix alongside Linux and macOS.
