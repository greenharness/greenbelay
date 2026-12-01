# Full reviews: fire beacon carries tool_use_id

Round 1 and 2 (all sonnet-5-5): backend approve-with-changes then approve;
lang:rust approve-with-changes then approve; tui approve then approve;
unix approve-with-changes then approve-with-changes.

## Carried into implementation
- rust: a test nests an invalid-id `enter` inside a valid scope (outer id survives); the panic test uses `std::panic::catch_unwind` with `AssertUnwindSafe`.
- unix: the subprocess case runs both variants with the beacon env on and the same scratch data dir.
- backend: name the beacon env variable in the Phase 2 test and the docs.
- tui: Phase 3 docs say a `null` id on a tool-call beacon means absent or invalid.
- unix: the silent drop is deliberate; record it in the Decision log at the closing commit.
