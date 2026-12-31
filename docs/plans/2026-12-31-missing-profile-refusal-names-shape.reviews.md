# Full reviews: a missing-profile refusal names the prompt shape

Round 1 (sonnet), body f15730f6ec8a:
- backend: approve-with-changes; push-level test missing (medium), "exactly one" `Profile:` line (low). 40.7k, 81 s.
- lang:rust: approve-with-changes; tests belong in the root harness (medium), copy lines up (low), `rework` refusal gets no hint (low). 43.1k, 63 s.
- tui: approve-with-changes; brief heading hides TREE (high), RULES line dropped (medium), sentence splits the briefs list (medium), `rework` shape (low). 28.2k, 46 s.
- unix: approve-with-changes; same wording and ordering points, root test never run (low). 33.9k, 43 s.

Round 2 (sonnet), body 915a9c101f0f: all round-1 findings resolved.
- backend, lang:rust, unix, tui: no Verification row for the rework-only refusal (medium/low). Carried into implementation: add that test.
- tui also: a rework-only refusal names no `--profile` value. Carried: name it on the rework line.

codex: approve, no findings.
