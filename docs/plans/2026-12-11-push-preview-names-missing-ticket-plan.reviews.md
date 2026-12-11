# Full reviews: Push preview names the missing ticket plan

## backend (sonnet-5-5)

- Round 1, approve-with-changes (21k, 20 s): evidence ordering in `standing` (medium, accepted); git failure returns `None` (medium, accepted); mockup-deny test (low, accepted); cost line (low, accepted).
- Round 2, approve-with-changes (28k, 11 s): remote not passed (low, carried: `<remote>` stays literal); "(…as above)" spelled out (low, carried).
- After Codex, approve-with-changes (32k, 12 s): `--autosquash` needs `-i` before git 2.44 (medium, accepted); drop "the remote is the pushed one" (low, accepted); one placeholder spelling (low, accepted).
- Final, approve (36k, 9 s): stage the plan before `--fixup` (low, carried: the code adds `git add`); `;`-joined or multi-line (low, carried: multi-line).

## lang:rust (sonnet-5-5)

- Round 1, approve-with-changes (20k, 18 s): untested contracts (medium, accepted); duplicate of backend (rejected); callers of `Needs` (low, rejected: the compiler finds them); unit test for `prog/a`, `prog/a/b/c` (low, accepted).
- Round 2, approve (25k, 8 s): journal-excerpt assertion, case count wording, remote substitution test (low, carried).
- After Codex, approve-with-changes (31k, 14 s): editor-free rebase (medium, accepted); one spelling (low, accepted).
- Final, approve (34k, 5 s): stage before `--fixup` (low, carried).

## tui (sonnet-5-5)

- Round 1, approve-with-changes (16k, 18 s): no bare `<map-repo>` (medium, accepted); name the command (medium, accepted); a rejected `ticket:` on `prog/` (medium, accepted as a non-goal, filed to the inbox); shorter reason (low, accepted); stream assertions (low, accepted).
- Round 2, approve-with-changes (20k, 9 s): nested angle brackets, full parenthetical (low, carried).
- After Codex, approve-with-changes (24k, 12 s): `rebase --autosquash` may open an editor (high, accepted); one command per line (medium, accepted); `--force-with-lease` (low, accepted); `<repo-holding-the-map>` (low, accepted).
- Final, approve (27k, 5 s): print real line breaks (low, carried).

## unix (sonnet-5-5)

- Round 1, approve-with-changes (17k, 15 s): control bytes in the plan path (low, rejected: `git log` quotes such paths); stream and exit contract (low, accepted); quiet `cat-file` (low, accepted).
- Round 2, approve (21k, 8 s): remote parameter, exact absent-map wording (low, carried).
- After Codex, approve (24k, 7 s): one spelling, `--force-with-lease` (low, accepted).
- Final, approve (27k, 5 s): stage before `--fixup` (low, carried).

## codex

- Rework: the existing-plan fix cannot work, because the pass reads the plan at its adding commit (blocking, accepted); `checkout_names().last()` can give an invalid key and mismatches the fixture (medium, accepted).
