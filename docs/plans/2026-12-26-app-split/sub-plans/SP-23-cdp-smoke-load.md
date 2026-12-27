---
id: SP-23
title: CDP and smoke deadlines
kind: code
repo: kiln
model: sonnet
depends_on: [SP-06, SP-22]
risk: concurrency
status: done
---
stress round under load owed
## Goal
CDP tests and the GUI smoke no longer fail only because a loaded machine is slow.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/06-cargo-limit.md`, "Cause C"
- `crates/core/src/cdp/tests.rs`: `wait_until`, `FAST`, `capture_page_at` and every `recv_timeout`
- `crates/core/src/cdp/fake.rs`: `WAIT` and `until`
- `crates/app/src/smoke/mod.rs`: `TIMEOUT`, `SCENARIO_TIMEOUT`, `run_child`, `wait_for_or`
- `crates/app/src/smoke/windows.rs`, the wait for "stream done"; `crates/app/src/main.rs`, the "overall timeout" thread

## Files
- Modify: `crates/core/src/cdp/tests.rs`
- Modify: `crates/core/src/cdp/fake.rs`
- Modify: `crates/app/src/smoke/mod.rs`
- Create: `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/SP-23-notes.md`

## Interfaces
- Consumes: `check.sh [-p <crate>]... [--workspace] [--steps <step,...>] [--on auto|here|build] [-- <nextest args>...]` from SP-06
- Consumes: none
- Produces: none

## Tests
Under R-C1. What is already fixed on the default branch:
- `1fbee7b` fixed a real CDP cause: on Windows a timed socket read failed under load and looked like the browser closing. It covers every test that reads the fake or real browser. Do not redo it.
- `4d71276` fixed `a_page_that_never_rests_is_not_taken_until_it_does` (quiet 2 s, timed by the clock). Leave it.

| What | Race or deadline | Change |
|---|---|---|
| `a_page_loaded_edited_and_loaded_again_gives_one_pair`, two `kept.recv_timeout` of 10 s | Seen in the code: fixed deadline; a failure after `1fbee7b` is to be reproduced | 60 s |
| `two_sizes_are_two_pages_and_an_equal_picture_is_not_kept`, `next` | the same | 60 s |
| `a_browser_that_closes_ends_the_capture` | the same | 60 s |
| `a_page_watch_reports_content_coming_and_going`, `next` | the same | 60 s |
| `an_installed_browser_gives_a_picture`, 30 s picture wait | the same; skips without a browser | 60 s |
| `FAST.answer`, 10 s | no test is about this time | 60 s |
| `WAIT` in `fake.rs` (`until`), 10 s | the same; also used by e2e and smoke | 60 s |
| Smoke `TIMEOUT`, 30 s | To be reproduced. Counted in 50 ms timer steps | 90 s |

The CDP values come from one constant in `tests.rs`, `const DEADLINE: Duration = Duration::from_secs(60);`, used for `answer` and every row above in that file; `WAIT` in `fake.rs` keeps its own name with 60 s. The negative waits stay as they are (`recv_timeout(FAST.gap)`, `sleep(FAST.gap * 2)`).

Smoke limits must stay in order: `TIMEOUT` 90 s is below `SCENARIO_TIMEOUT` 120 s (each scenario process's "overall timeout"), which is below the 150 s after which `run_child` kills it. `SCENARIO_TIMEOUT` is unchanged. A scenario with several waits still ends at 120 s; that is the intent.

The detached-viewport check in `smoke/windows.rs` (recorded open, not reproduced): to be reproduced. Its stream wait gets the 90 s; its assertions on the viewport do not change.

## Steps
- [ ] Make the changes in the table.
- **Load** (every stress run below): as in `C:/Development/kiln/docs/plans/2026-12-26-app-split/tests/TEST-PLAN.md`, "Load".
- [ ] Commit (`--on build` refuses uncommitted changes; a later fix is a second commit).
- [ ] `bash .github/scripts/check.sh --on build -p kiln-core --steps test -- --stress-count 20 -E 'test(/^cdp::/)'` under the load: all pass.
- [ ] `bash .github/scripts/check.sh --on build --workspace --steps smoke`: every scenario passes.
- [ ] Write `findings/SP-23-notes.md`: per row above, cause (naming `1fbee7b` or `4d71276` where it already fixed it), fix, result.
- [ ] Last: the sub-plan's tests and the PLAN.md gates that cover them pass.

## Gate
No new test: only deadlines change, so there is no red run. Run the commands under `## Gates` in `PLAN.md` that cover the changed files.

## Report
Standard.

## Out of scope
CDP and smoke logic, assertions, baseline images, `.config/nextest.toml`, e2e waits (SP-21), phone tests (SP-22). No retries.

## Stop and report when
- A test's expected value looks wrong, or the spec and this sub-plan disagree. Don't change the value; cite both.
- A CDP test or smoke scenario still fails with the longer limits: that is a race, report its output.
- Two attempts at the same step failed.
