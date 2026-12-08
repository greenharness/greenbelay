# Map git test tidy: full reviews

- plan-review-backend (sonnet): round 1 approve-with-changes (1 medium: assert env scrub; 2 low: delete old assertion, name release), 29k, 79 s; round 2 approve-with-changes (1 low: rename the old test), 20k, 33 s.
- plan-review-language rust (sonnet): round 1 approve-with-changes (1 low: assert env scrub), 33k, 29 s; round 2 approve-with-changes (1 low: rename the old test), 17k, 13 s.
- plan-review-tui (sonnet): approve in both rounds, no findings, 18k + 12k, 25 s + 5 s.
- plan-review-unix (sonnet): round 1 approve-with-changes (1 low: assert env scrub), 22k, 36 s; round 2 approve, 13k, 8 s.
- codex (high effort): approve, no findings.

Carried into implementation: rename the existing test `map_git_reads_with_time_left`.
