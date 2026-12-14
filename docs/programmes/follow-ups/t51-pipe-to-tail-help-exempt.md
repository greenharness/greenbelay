+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greenbelay"]
+++
# Exempt `--help` from pipe-to-tail

## Question

pipe-to-tail fires on `amont land --help 2>&1 | head -40` and
`greengate land --help | head`: the help text of a mutating command is
read, not run, so a failure there hides nothing. The rule already exempts
`--dry-run`. Should `--help` and `-h` be exempt the same way, and does
anything else (a `help` subcommand, `--version`) belong beside them?

## Look at

- `crates/greenbelay-guard/src/rules/pipe_to_tail.rs`: `is_mutating` and
  the `--dry-run` exemption.
- `crates/greenbelay-guard/tests/fixtures/fix-backtest.jsonl`: the
  `amont land --help … | head -40` firing (#503).

## Answer looks like

- A PR that exempts the help forms with a no-fire test each, or a written
  reason to keep firing on them.

## Resolution

gist: pipe-to-tail exempts the whole unquoted `--help` and `-h` tokens before `--`, like `--dry-run`; `help <sub>` and `--version` need nothing (`help` is no MUTATING row), and a value-taking flag's `-h`/`--help` operand is an accepted miss; test `help_forms_are_not_mutating`, plan `docs/plans/2026-12-14-pipe-to-tail-help-exempt.md`.
