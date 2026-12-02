# Full reviews: relay reads drive lines

Round 1 (body e8a70500435b): backend, lang:rust, lang:typescript, tui, unix, all approve-with-changes. Common finding: the DRIVE grammar was under-specified (anchoring, partial lists, trailing prose). Also: merge Phase 2 into Phase 1; nudge example needs a form that matches DRIVE; Named becomes a union; verification needs literal values. Rejected: a 50-id cap and an atomic log write (MAX_PROMPT_CHARS bounds the line; the write path is out of scope).

Round 2 (body d56073e3b579): backend approve-with-changes, lang:rust approve, lang:typescript approve-with-changes, tui approve, unix approve. The round before it found that the separator [, ]+ let ,, through; fixed to one comma per separator.

Carried into implementation: the separator uses \s, so a newline between ids is accepted (drive: t1 newline t2 gives two ids); the test pins that, and the "(no m flag)" rationale in Verification is wrong, since null comes from "more" not being a stem. Reviewers lang:typescript and tui preferred [ \t] only or accept; accepted as two ids. tsc --noEmit is run if the plugin has a typecheck.
