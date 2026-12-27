# Writers' guesses

| SP | Guess | Resolution |
|---|---|---|
| SP-02, SP-26 | timed with 4 jobs and 4 test threads; the line goes after the last `use` | builder decides: both timings use the same |
| SP-02 | phase 67's text follows ADR-0030 | fixed |
| SP-03 | crate names come from `cargo metadata` | fixed: later crates are covered |
| SP-04 | `steps.sh` adds the shape run; crate list `none` for documents only | fixed in SP-04 |
| SP-04 | smoke only when `kiln-app` is listed; doctests skip crates without a library | builder decides: the full set uses the workspace |
| SP-04 | the machine-name and document scans skip `shape.rs`; the first also `retro/tests.rs` | fixed: both hold examples |
| SP-05 | `KILN_SLOT_PREFIX` for tests; a `KILN_CARGO` that names `cargo-slot` is dropped | fixed: a slot inside a slot could hang |
| SP-06 | a busy lane returns 75 | fixed: the PC takes the run |
| SP-06 | a failure before cargo is seen by one printed line | fixed: only `remote.sh` uses it |
| SP-07 | the proof needs a CI run already going | builder decides: wait for the run branch's own CI run |
| SP-08 | four extra test cases; exit 4 without a machine | fixed in SP-08 |
| SP-09 | one `Checks:` line; case 6 for untracked files | fixed in SP-09 |
| SP-10 | the time limit and `--locked` only in `ci.yml` | fixed: SPEC names CI |
| SP-10 | an empty change counts as not documents only | fixed: the safe side |
| SP-11 | the extra approval flag | asked the main session: decision 038 |
| SP-12 | which test is half done is unknown | builder decides: runs them first |
| SP-14 | `console` needs three `windows-sys` features | fixed in SP-14 |
| SP-15 | `--file` takes the old path; `const`, `static` and `type` count | fixed: 80 either way |
| SP-16 to SP-20, SP-24, SP-25, SP-27 | names of new functions and states | builder decides: names change nothing |
| SP-17, SP-18 | existing children keep out | fixed: they may take over their own state |
| SP-21 | seven rows, not eight | fixed: the notify tests are one row |
| SP-22 | `connections: 1024` in the foreign-host test | fixed: it does not test limits |
| SP-23 | `WAIT` in `cdp/fake.rs` also rises | fixed: decision 042 |
| SP-28 | `Launch` moves with `ticker_model` | fixed in SP-28 |
| SP-29 | one uncounted warm-up round per number | builder decides: a cold build is no load test |
| SP-31 | what counts as a full run | fixed in SP-31 |
| SP-31 | macOS names on a draft | asked: decision 044 |
