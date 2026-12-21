+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Fingerprint output-audit and keep a second baseline week

## Question

From blue-factory t23 (closed 2026-12-21, PR #124). The whole-file-dump recount
of greenbelay#314 compares a saved baseline week (2026-11-09, `2026-W46.json`)
with two recount weeks. Two gaps limit that comparison:

1. `greenbelay output-audit` has no `--fingerprint`, so a changed dump
   classifier cannot be detected. The baseline was counted before 6.10.0 and
   today's build is 6.35.0. blue-factory t15 and t19 built the helper
   (`tools/measure_fingerprint.py`); it is not wired into `output-audit`.
2. There is one attested baseline week. The baseline can no longer be re-run
   (its transcripts rotated out), so a second saved week is needed.

Add `--fingerprint FILE` to `output-audit`, so a recount refuses a changed
recipe unless it is rebaselined, and save a second complete week as a baseline.

## Answer looks like

The option's behaviour on a changed recipe and an unchanged one, and the
second baseline week's rows with its fingerprint.

## Resolution

Not started.

## Handoff

held: waits on blue-factory t98 (does the harness-change cause measure belong to G2)
