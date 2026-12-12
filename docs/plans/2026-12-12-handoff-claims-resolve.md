---
status: done
branch: prog/follow-ups/f96-handoff-claims-resolve
repos: [greenbelay]
ticket: decisions:follow-ups/f96-handoff-claims-resolve
plan-id: p-01M9MKCEQSNSP7ZY2DMRJCQFZ0
---
# A handoff names only paths and commits that exist

## Review panel

👉 **Decide:** none — approve if an advise-only note, counted before any deny, is worth one more Stop check.
📍 greenbelay · 2 phases · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet), codex.
**Changed by review:** marker prompt read as words with absolute paths only; claims are passed, missing or unchecked, counted apart; continued-turn handoffs checked, capped at advise.
**Verdicts:** round 1 4 approve-with-changes (20 accepted, 1 rejected); round 2 4 approve-with-changes; codex 3 high applied; delta 2 approve-with-changes; 14 carried; words 1042 → 1460 (×1.40); remove 0, merge 1.

## Picture

```
 today                            after this plan
 -----                            ---------------
 turn ends "safe to /clear"       turn ends "safe to /clear"
   |                                |
   v                                v
 clear-relay clears              [handoff-claims]
   |                              each `path` exists?
   v                              each `sha` resolves?
 next session follows               |            \
 a wrong sha or a gone path        all pass     one fails
                                    |            |
                                    v            v
                              clear-relay     note names the claim
                                clears        (advise; deny later)
```

A handoff used to reach the next session unchecked; after this plan, a
missing path or an unresolved commit in it is named before the clear.

## Goal

When a turn ends with the handoff marker (`safe to /clear`), greenbelay checks
the claims the handoff makes: each backticked path must exist and each
backticked commit must resolve (`git rev-parse --verify`). A claim that fails
is reported with the claim, the file it came from and why. The new rule
`handoff-claims` ships at `advise` (a note to the person), ceiling `deny`,
and journals every marker Stop it checks, so a dated count can decide `deny`.

## Non-goals

- relais is not touched. `relais-handoff/1` (relais SPEC §31) reads only
  whether a `## Handoff` heading exists; relais never parses the body, so
  there is no relais writer or reader to check in.
- PR claims (`repo#123`) are recognised but not verified: that needs the
  forge API, which a Stop hook's 2-second budget does not allow.
- A commit that resolves only in the local checkout passes: the check is
  `git rev-parse` in the checkout. Whether it is on a remote is left as fog
  for the recount (a size handoff is pushed by the programme protocol).
- No `deny` now. A `deny` is a Continue, and the clear-relay plugin acts on
  the same marker line; that interaction is judged with the recount.

## Code review

- greenbelay: backend, lang:rust, unix, tui

## Behaviour

**When it runs.** In `src/hook.rs::on_stop`, after `clear-at-boundary` (which
is silent on a marker Stop) and after `plan-phases-open` (its Continue wins; the note is returned only when it is Silent): only when the
Stop's last message contains `MARKER`, a continued turn included: the
handoff a `clear-at-boundary` Continue asked for ends on such a Stop. The
size-fire and spoke-this-turn checks that silence `plan-phases-open` do not
skip it. In a continued turn the stance is capped at `advise`, so this rule
never sends a second Continue; a hook test covers that sequence.

**Where the handoff is.** Two sources, both read live:

1. The `## Handoff` section (heading to the next `## ` heading, outside
   fences) of every file this turn's main chain wrote (each one with a Handoff section is checked) with Edit, Write or
   NotebookEdit (the turn window of `clear_boundary`), read from disk.
   Relative paths in it resolve against that file's repository top
   (`git rev-parse --show-toplevel` of its directory).
2. The last message's marker line (the `next:` prompt the clear-relay
   submits). Its outer backtick pair is stripped, and the prompt inside is
   read as words, not backticked spans: split on whitespace, trailing `,`
   `;` `.` and enclosing `(` `)` dropped. Only absolute and `~/` paths and
   commits count there: the prompt's repository is not known, so a relative
   path is prose. A test uses a real resume line, `resume <phase>: <gist>;
   worktree /missing/wt, plan docs/plans/x.md; read its ## Handoff`: the
   worktree is reported, the plan path ignored.

A handoff written through Bash (`cat >`, `sed -i`) is not read; the docs
say so, and the recount names it as a gap.

**What is a claim.** Only text between single backticks, outside fenced code
blocks, as one span with no whitespace:

- **commit**: 7 to 40 lowercase hex characters with at least one digit and
  one letter (`1794893825` and `deadbeef` are not commits, nor is a number such as `1e10000`); a path whose first segment looks like a host (`example.com/x.html`) is prose.
- **path**: starts with `/` or `~/`; or is relative, contains `/`, and its
  last segment has a letter-led extension or the span ends with `/`. A
  trailing `:<line>` or `:<line>:<col>` is dropped first.
- **pr**: `<name>#<digits>`; recognised, never checked.
- Anything else is prose: spans with `<`, `>`, `{`, `}`, `*`, `?`, `$`, `|`,
  `;`, `=`, `@`, `…`, `://`, a `:` left after the line suffix, `..`
  ranges between commits, or a leading `-`. Branch names
  (`prog/<slug>/<id>`, `origin/main`) have no extension, so they are prose.
- A path on a line that says it is not there yet or any more (`create`,
  `write`, `add`, `new`, `will`, `not yet`, `removed`, `deleted`, `gone`,
  `missing`, as whole words, any case) is prose: a handoff may name the next
  file to write or the worktree it removed.

**Which repository a relative path is in.** A relative path passes when it
exists under any candidate repository listed below, not only the source's.

**Which repository a commit is in.** The candidates are the source's own
repository top, the cwd's, and, for a commit on a line that names another
repository (`<name>#<n>`, or a word that is the name of a git checkout beside
the source's repository top), that sibling checkout. It passes when any
candidate resolves it. A line naming a `<name>#<n>` whose checkout is not
beside the source repository leaves its commits unchecked.

**Budget and process.** At most 40 claims per Stop, within the same
`Instant` deadline `on_stop` already holds (passed in, not a fresh
`deadline()`), checked between claims. A commit's answer is passed, missing
or unchecked: `BoundedFailure::Exited` gains the exit code (`None` when git
could not start), and only exit 1 of the `rev-parse` below is missing; a
spawn error, another exit, a timeout, `~/` with `HOME` unset or a non-UTF-8
path is unchecked. Across candidate repositories any pass wins; a claim is
missing only when every candidate says missing, else unchecked. Tests cover
a mixed missing and unchecked pair. A
handoff file is read only when it is a regular file, at most 256 KiB. A
commit is checked with `git -C <top> rev-parse --verify --quiet
--end-of-options <sha>^{commit}` (a blob or tree hash fails), stderr
discarded, `GIT_DIR`, `GIT_WORK_TREE` and `GIT_INDEX_FILE` removed. The rule
writes nothing on stderr and fails open: the hook still exits 0.

**What it says.** Lines stay within 80 columns, plain text, no colour; at most
5 failed claims are listed, then `and N more`. At `advise`, a `UserNote`:
`greenbelay/handoff-claims: the handoff names what is not there:` then one
line per failed claim, reason first: `no such path: <claim>` or `no such
commit in <repo>: <claim>`, with `in <source>` (relative to its repository
top) indented below it. Then, when any claim is unchecked, `<m> claims not
checked (time budget or git failure)`; last, `The clear is not blocked: fix
the ## Handoff in <source>, then send the next: prompt again.` At `observe`,
silence. At `deny`, the same text as a Continue. The journal gets one record
per marker Stop with claims: `advised` / `observed` / `denied` with the
failed claims, or `watched` with `handoff-claims ok <checked>/<total>,
<unchecked> unchecked` when none fail. The recount counts checked claims
only.

## Phases

- [x] Phase 1 — Claim extraction, the claims corpus, resolution, the
  judgement and the rule:
  `crates/greenbelay-process/src/handoff_claims.rs`,
  `crates/greenbelay-process/src/lib.rs`,
  `crates/greenbelay-process/tests/corpus/handoff-claims.text`,
  `crates/greenbelay-guard/src/rules/handoff_claims.rs`,
  `crates/greenbelay-guard/src/git.rs`,
  `crates/greenbelay-process/src/block_fingerprint.rs`,
  `crates/greenbelay-guard/src/rules/mod.rs`, `src/rule_table.rs`,
  `crates/greenbelay-guard/src/backtest.rs`,
  `crates/greenbelay-guard/src/corpus.rs`,
  `crates/greenbelay-guard/src/rollup.rs`,
  `crates/greenbelay-guard/tests/corpus/handoff-claims.cases`,
  `tests/rules_json.rs`
- [x] Phase 2 — Hook wiring, docs and changelog: `src/hook.rs`,
  `docs/rules.md`, `CHANGELOG.md`

## Verification

- `cargo test --workspace` passes, including:
  - the claims corpus: every `claim` line yields exactly its claim and kind,
    every `prose` line yields none. It holds a missing path, a missing
    commit, and the look-alikes that must pass: `sha256:b18433d4…`, an
    ellipsised hash, `v0.97.0`, `--steal`, `docs/plans/<date>-<slug>.md`,
    `prog/follow-ups/f96-x`, `origin/main`, a URL, `1794893825`,
    `deadbeef`, `relais#674`, `src/hook.rs:121`, a fenced command, and
    "write `docs/plans/new.md` next";
  - resolution tests on a throwaway repository: an existing path and commit
    pass; a missing path and an unknown commit are each reported with the
    claim; a commit on a line naming a sibling checkout resolves there; a
    relative path present only in a sibling candidate passes; an expired
    deadline leaves every claim unchecked and reports none; a 41-claim
    handoff checks 40;
  - a hook test: a marker Stop whose turn wrote a `## Handoff` naming a
    missing path gets the `UserNote`; the same Stop with every claim present
    is silent; a Stop without the marker is silent.
  **Observed:** `cargo test --workspace` rc=0, 61 suites ok on `aa40ff15`;
  on `a5407c4f` the 23 unit tests and 9 hook tests pass.
- `greenbelay corpus check` passes; `cargo clippy --workspace -- -D warnings`
  is clean. **Observed:** corpus check passes (handoff-claims 4 reviewed,
  4 negative); clippy `--all-targets -D warnings` is clean on `a5407c4f`
  and again, with the unit and hook tests, after the last fix.
- Pilot: `greenbelay` built from the branch, fed a marker Stop payload built
  from a real handoff of this repository's programme (kept as a test
  fixture under `tests/fixtures/`), reports nothing; with one SHA altered,
  reports that SHA. **Observed:** no fixture is kept (real SHAs rot; the
  end-to-end evidence is `tests/hook_handoff_claims.rs` on its own
  repository). Live, decisions' `code-size-signals/map.md` reported
  nothing (`ok 5/5`); a copy with `962c6e1` changed to `962c6e0` reported
  exactly that commit. The wider pilot is under Pilot below.

## Follow-ups

- Recount before any `deny`: on or after 2026-12-26, count the journal's
  `handoff-claims` records (`advised` against `watched`) and read each
  `advised` against its handoff; `deny` needs at most 10% false reports.

## Pilot (2026-12-12)

The branch binary was fed marker Stops whose turn "wrote" nine real handoff
files of decisions, greenbelay and relais (`/tmp/f96-pilot/run.py`, not
kept: real SHAs rot, so the kept end-to-end evidence is
`tests/hook_handoff_claims.rs`, which builds its own repository). The first
run reported 21 of 29 claims in decisions' follow-ups map; reading each one
found four look-alike classes the plan did not name, now prose or resolved,
each with corpus lines and tests:

- hex after `tree`, `preview`, `digest` and the like, or on a line about
  previews, is an id of another kind (`greenbelay tree-sha` trees, preview
  ids);
- a worktree name (`homelab-wt-f135`) names its checkout by its longest
  hyphen prefix;
- a relative path led by a checkout's name (`greentopo/relais.toml`) also
  resolves from the directory the checkouts share;
- markdown wraps, so the repository a claim is in is read from its whole
  paragraph or list item, not its physical line; `no` joins the absence
  words and a one-segment directory (`app/`) is a notion, not a claim.

After: decisions' follow-ups map 2 of 12 claims reported, both imprecise
handoff text (`scripts/ci/pytest-services.sh` with no repository named,
`verify/heavy.rs` a partial path); relais t19's `~/.config/relais/discord-sessions-webhook`
is a file the person has still to create (its line says "needs"). Three
other maps report nothing. Each journal line was written with its counts.

## Implementation review

- Round 1 (`ccaf4e88`): implementation-review, backend, rust, tui approve-with-changes, unix approve; all fixed in `aa40ff15` (GIT_* removed, continued tag, flag args, names).
- Delta 1: four lows (vacuous GIT_DIR test, unread `Unseen` payload, unchecked reason, 80 columns) fixed in `a5407c4f`.
- Delta 2 (`a5407c4f`): all approve but tui, whose low (the unchecked line wraps at 10+ claims) is fixed by moving the reason to its own line.
- Delta 3: all five approve.
- Delta 4: Windows CI showed the label absolute (git's top spelling); both sides are canonicalized and the label is `/`-joined. All approve; backend and rust lows (fallbacks keep the OS spelling) carried.
- Delta 5: Windows CI then failed a unit test whose `/r` root is relative there; the test root is per-OS. All five approve.
- Kept deliberate: claims are not truncated in the note; paragraph clones stay.

## Full reviews (reference)

**Round 1** (sonnet). backend approve-with-changes (17k, 12 s): 6 findings, all
accepted (budget tests, unchecked counts, marker line absolute only, every
Handoff file checked, merge Phases 1 and 2, pilot fixture). tui
approve-with-changes (15k, 17 s): note says the clear is not blocked, 5-claim
cap, unchecked line accepted; an 80-column test of every line rejected (a path
claim alone can pass 80 columns). unix approve-with-changes (15k, 19 s):
bounded reads, checked/unchecked counts, exact rev-parse argv, env, fail open,
all accepted. lang:rust approve-with-changes (20k, 28 s): marker backticks,
relative path in any candidate, plan-phases-open wins, shared Instant,
look-alikes, Bash-written handoffs, all accepted.

**Round 2** (sonnet), carried into implementation: rust (40-claim cap shared
across files in reading order; non-hex never reaches git; git child killed at
the deadline; pilot fixture builds its own repository); tui (claim on its own
line; order of the trailing lines); unix (git child killed at deadline; scrub
`GIT_COMMON_DIR`, `GIT_OBJECT_DIRECTORY`, `GIT_ALTERNATE_OBJECT_DIRECTORIES`;
deny wording); backend (hook test and fixture named in Phase 2; budget
arithmetic; plan-phases-open-wins test; truncate long claims; note timing
against the clear-relay).

**Codex** (gpt, high effort): 3 high, applied as edits: continued-turn
handoffs checked, capped at advise; the prompt read as words; commit answers
passed, missing or unchecked from git's exit code.

**Delta on the codex edits** (sonnet), carried into implementation:
lang:rust (`..` at the two destructures; `None` also on a signal; a real
exit-128 test; assert the emitted JSON for the continued turn); backend
(absence words are whitespace tokens and scoped to a `;` clause in the
prompt, or `/missing/wt` reads as `missing`; signal case; continued-turn
records tagged so the recount counts a handoff once).

<!-- panel: repos=greenbelay reviewers=backend,lang:rust,tui,unix,codex body-sha=7844dd6ed258 -->
