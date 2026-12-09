# Full reviews: Unmapped drops test paths

## Round 1 (sonnet-5-5)

- backend, approve-with-changes (17k, 15 s): ADR citation 0099 (rejected: ADR-0093 defines unmapped; 0099 amends block placement); concrete piloted run (accepted); state the cap and the excluded sum (accepted).
- lang:rust, approve-with-changes (20k, 20 s): ADR citation (rejected, as above); near-miss cases `tests_util.rs`, `testsuite/a.rs` (accepted); table test on `is_excluded` with a bare `tests` file (accepted); reword the doc comment, use `rsplit_once` (accepted).
- tui, approve-with-changes (18k, 19 s): explain `excluded` in the lead (rejected: the lead copies the decision and asks no finding of excluded paths); separate named test, cap test unchanged (accepted); root-level `tests.rs` (accepted); exact grep for the run (accepted).
- unix, approve-with-changes (15k, 13 s): state the repo-relative `/` path assumption (accepted); near-miss cases (accepted); cap test named in Verification (accepted); exit status in the run (accepted; stderr not asserted empty).

## Round 2 (resumed)

- backend, approve (20k, 7 s): all three resolved; confirm the cap value is above four.
- lang:rust, approve (23k, 8 s): all resolved; low: reword the Behaviour cap line; low: the scratch run needs a base commit. Carried.
- tui, approve (21k, 8 s): all resolved; low: reword the cap line. Carried.
- unix, approve-with-changes (18k, 6 s): all resolved; low: a case with more test paths than the cap, asserting the full `excluded`. Carried.
