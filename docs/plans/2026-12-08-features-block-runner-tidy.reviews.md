# Reviews: tidy the features block's runner

## Full reviews (reference)

The earlier two rounds were reset by the person on 2026-12-08. Round 1 on
body 75ead6e5: all six approve-with-changes (tui 30k 42 s, backend 54k 72 s,
architect 44k 81 s, po 38k 77 s, unix 35k 79 s, rust 56k 120 s); every
finding accepted. Round 2 on body 102beac8: po, architect, rust, unix approve;
tui and backend one low each. Codex: approve-with-changes, one high (blocking
stderr write; applied) and one medium. Delta on body 15b17d3d: all six, no
blocker, low findings only.

Carried into implementation:

1. When `GREENBELAY_GREENCRAG` is set, the advice names that program (tui).
2. Tests: an ignored SIGHUP lets the brief finish; a grandchild is killed by an
   interrupt during the drain (backend).
3. `PollFd` and `Nfds` mirror `greenbelay-guard/src/quiet.rs` (architect).
4. The full-stderr test uses a `UnixStream::pair()` filled down to single
   bytes and set back to blocking before the spawn (rust, backend, unix).
5. macOS `poll` may not support terminal devices: write on `POLLOUT` or
   `POLLNVAL`, and check the line shows on a pseudo-terminal (tui).
6. The stderr line is best-effort, and Verification's interrupt cases include
   the full-stderr one (po, unix).
7. Only an interrupt during construction guarantees no stdout; once emission
   starts, output may be partial (codex).
