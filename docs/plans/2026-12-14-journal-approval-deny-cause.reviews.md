# Full reviews: the journal's approval deny carries its cause

Panel: backend, lang:rust, tui, unix (all sonnet). Body reviewed in round 1:
`66db04b853e3`; round 2 on `fecb5347abaf`. Seats are listed in launch order.

## Round 1

- backend: approve-with-changes. The stance mapping (floor, ceiling, remedy)
  is not stated; the Behaviour's "any branch" is untested; the cause is
  unbounded as a journal excerpt; the phases split into two without a gate
  between. Accepted: mapping stated, scope named, cause capped, phases merged,
  Verification made concrete.
- lang:rust: approve-with-changes. `Needs::Unapproved` needs `Option<String>`
  and `confirm` must rename `_finding`; the drive-no-fix case; the negative
  test must assert the whole line. Accepted.
- tui: approve-with-changes. The 200-character excerpt cap cuts
  `(or git timed out)`, the most important finding. Accepted (the tail is
  journalled). The fixed-tag option is rejected: a tag needs a field at about
  twenty `programme_cause` sites.
- unix: approve-with-changes. Exit code and stderr bytes are stated
  byte-identical; Verification compares the journal tail to stderr's cause
  after whitespace collapse. Accepted.

## Round 2 (delta)

- backend: approve-with-changes. Consumer count (carried: name the
  construction sites); redaction runs after the tail cut (carried: test a
  multibyte cut).
- lang:rust: approve-with-changes. Cut on a character boundary (carried);
  bind the `Blocker::Ticket` cause, not `_` (carried).
- tui: approve-with-changes. The Behaviour's "any branch" is wider than the
  code: `Needs::Unapproved` only, so a drive-fixable `prog/` cause keeps
  `ticket-rejected` (medium, carried: implemented to the code, see the
  implementation review); stderr byte identity (carried as a check); multibyte
  tail; the `_finding` rename (carried).
- unix: approve. Redaction runs on the cut text; the ASCII tail equality
  holds (carried as a note).

## Carried into implementation

No body edit after round 2 (only a high or blocking finding may change it).
The eight round-2 items are implemented as stated above and checked against
the diff at the implementation review.
