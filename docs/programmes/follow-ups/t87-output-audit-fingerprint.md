+++
type = "task"
mode = "afk"
status = "closed"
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

gist: `output-audit --fingerprint FILE [--rebaseline]` refuses a changed recipe (exit 3) and the second baseline week, 2026-12-14..21, is saved with its fingerprint.

2026-12-21. Plan `docs/plans/2026-12-21-output-audit-fingerprint.md`.

- **Changed recipe:** exit 3, one stderr message (what differs, that `--rebaseline` keeps both, the command to paste), nothing on stdout, sidecar bytes unchanged. Shown with `filters.summary_bytes: 100 -> 200`.
- **Unchanged recipe:** exit 0, one stderr line (`baseline written`, `recorded run N`), stdout as without the flag; `--json` gains a `fingerprint` key `{path, status, fingerprint}` only with the flag.
- **The recipe:** the keys of `tools/measure_fingerprint.py`; `script` is a digest of the dump classifier's answers on a fixed probe table (a release does not move it, a changed class does), `filters` the thresholds. Not interchangeable with the helper's fingerprints, but the helper's `fingerprint()` verifies a Rust-written sidecar.
- **Ceiling:** the probe table is a sample; a classifier change no probe exercises goes unseen. No lock: concurrent runs may lose a run entry.
- **The baseline was never fingerprinted** (counted by greenbelay before 6.10.0), so `2026-W46.json` stays comparable by its rows only; this week and later ones carry a fingerprint.

Second baseline week, 2026-12-14T00:00:00Z to 2026-12-21T00:00:00Z (complete: 8,688 files scanned, 0 unreadable or truncated, 2,256 sessions), built by greenbelay 6.36.0 plus this change:

- JSON: `/Users/fredericrous/.local/state/greenbelay/output-audit/2026-W51.json`; sidecar: `/Users/fredericrous/.local/state/greenbelay/output-audit/2026-W51.fp.json`.
- Fingerprint: `sha256:9cb56a77d8302e6318b9613a2008894b77d8bbf70bd334c653cd509ebb504035`.
- Main conversation Bash dumps: 9,176 results, 405 over 8 KiB, 7 with long lines, 60 refused. Subagents: 725 results, 70 over 8 KiB, 0 with long lines, 5 refused.
- By class, main (calls, large, long, refused): whole-one 233/2/0/6; whole-one (mixed output) 1,527/48/4/23; whole-many 9/0/0/2; whole-many (mixed output) 129/30/0/21; window 612/21/0/0; window (mixed output) 5,267/132/3/0; window-many 235/37/0/0; window-many (mixed output) 970/101/0/0; mixed 29/4/0/1; mixed (mixed output) 165/30/0/7.
- By class, subagents: whole-one 10/0/0/0; whole-one (mixed output) 82/5/0/2; whole-many 3/0/0/0; whole-many (mixed output) 13/3/0/0; window 36/1/0/0; window (mixed output) 371/11/0/0; window-many 44/9/0/0; window-many (mixed output) 141/33/0/0; mixed 3/1/0/0; mixed (mixed output) 22/7/0/3.
- This is the same week as the 2026-12-14 recount of blue-factory t23 (main 9,164 and sidechain 725 there; the main count has grown by 12 results since). Re-run it with `greenbelay output-audit --since 2026-12-14T00:00:00Z --until 2026-12-21T00:00:00Z --fingerprint <sidecar>`: the transcripts of that week are still on disk, so a later build's change to the classifier is refused until rebaselined.

## Handoff

