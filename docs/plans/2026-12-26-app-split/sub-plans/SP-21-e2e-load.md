---
id: SP-21
title: E2e tests that fail under load
kind: code
repo: kiln
model: sonnet
depends_on: [SP-06]
risk: concurrency
status: done
---
## Goal
Each app e2e test that fails only under load has a cause and a fix, no retry, and passes 20 times beside three other runs.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/06-cargo-limit.md`, "Recorded tests" and "Cause A"
- `crates/app/src/e2e.rs`: `TIMEOUT` and `Harness::wait_for_or`
- `.config/nextest.toml`
- `crates/app/src/e2e/waiting.rs`, "its prompt": how to wait on a screen row

## Files
- Modify: `.config/nextest.toml`
- Modify: `crates/app/src/e2e.rs`
- Test: `crates/app/src/e2e/{warnings,waiting,find,fresh,live_card,notify,scroll}.rs`
- Create: `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/SP-21-notes.md`

## Interfaces
- Consumes: `check.sh [-p <crate>]... [--workspace] [--steps <step,...>] [--on auto|here|build] [-- <nextest args>...]` from SP-06

## Tests
All under R-C1. The red run is the stress run before any change; a test that stays green there is exempt. Green is 20 of 20 for each, with three other runs going. Paths are under `crates/app/src/e2e/`.

| Test | What the code shows |
|---|---|
| `warnings.rs` `two_sessions_on_one_file_name_each_other` | To be reproduced. After `show_numbered` and one `settle`, "Session 2 also changed a.rs" is asserted with no wait. |
| `waiting.rs` `a_session_that_waits_is_marked_until_it_is_answered` | To be reproduced. All its state changes are waited for; only the 60 s limits and the screenshots are exposed. |
| `find.rs` `find_steps_through_matches_and_closes` | Read in the code, not reproduced: a 60 s harness wait on a real child program under a 90 s kill. (Corrected: an earlier "echo race" was wrong, since `has_line_anywhere` compares whole lines, `crates/core/src/terminal/model.rs`, so an echoed command never matched `done:` or `$`.) |
| `fresh.rs` `a_cards_button_continues_in_the_window_of_its_panel` | To be reproduced. The click position is read once from `painted`; a later layout change makes the click miss and `new_session` time out. |
| `live_card.rs` `the_card_follows_a_session_and_a_shell_has_none` | To be reproduced. Screenshots of a card with a wall-clock time; a slow run could change the text. |
| `notify.rs` tests | Read in the code, no race found; see "Notify" below. |
| `scroll.rs` `shell_scrollback_by_wheel_and_scrollbar` | Read in the code, not reproduced: the same 60 s wait. (Corrected as in the `find.rs` row: the echoed command never matched `done:`.) |

Notify. `TerminalArea::signal` gives `Gate::attention` the real `Instant::now()`, and `REPEAT_GAP` (5 s, `crates/core/src/notify.rs`) suppresses a repeat of one reason only inside that time. No expected toast or chime in these tests changes with elapsed time: each expected one has another reason than the last, another terminal's gate, or follows typing; each silence comes from `announced`, looking, mute or a setting. So find out from the stress output which test fails, and at which line. A timeout in `Setup::print` shows the agent phase, unread signals and screen (`state`): say whether the shell had run the line. A wrong `bodies()` or `played()`: print the elapsed time between the two signals concerned and say whether it crossed 5 s. A fix never sleeps or depends on elapsed time; if it needs a clock passed into `TerminalArea::signal`, that is production code: stop.

## Steps
- **Load** (every stress run below): as in `C:/Development/kiln/docs/plans/2026-12-26-app-split/tests/TEST-PLAN.md`, "Load".
- [ ] Run the stress command on the unchanged tree under the load, and record each test's passes out of 20:
```
bash .github/scripts/check.sh --on build -p kiln-app --steps test -- --stress-count 20 -E 'test(=e2e::warnings::two_sessions_on_one_file_name_each_other) | test(=e2e::waiting::a_session_that_waits_is_marked_until_it_is_answered) | test(=e2e::find::find_steps_through_matches_and_closes) | test(=e2e::fresh::a_cards_button_continues_in_the_window_of_its_panel) | test(=e2e::live_card::the_card_follows_a_session_and_a_shell_has_none) | test(/^e2e::notify::/) | test(=e2e::scroll::shell_scrollback_by_wheel_and_scrollbar)'
```
  Check the names with `--steps list` first: a filter that matches nothing proves nothing.
- [ ] Fix the two 60 s waits of the `find.rs` and `scroll.rs` rows (not an echo race: the echoed command never matched) without changing a typed command (the screenshots show it, and the baselines stay). In `find.rs` and the shell test of `scroll.rs`, on Unix, "200 lines" waits for a screen row that trims to `done:` (`screen_rows` in `e2e/sessions.rs`); Windows keeps its condition. "the prompt again" waits for the last non-empty screen row to end with `$`.
- [ ] For each other failure, find the cause in the output. A real race is fixed at its cause: wait on the condition, never on time or a longer sleep.
- [ ] Room for starved waits: a field `limit: Duration` on `Harness`, 60 s (`TIMEOUT`) by default, which `wait_for_or` uses; only the listed tests set it to 240 s, and add to `.config/nextest.toml` an override for the listed tests only:
```toml
[[profile.default.overrides]]
filter = "<the -E expression of the stress command, unchanged>"
slow-timeout = { period = "60s", terminate-after = 5, grace-period = "5s" }
```
- [ ] Write each cause as "reproduced" or "read in the code, not reproduced". "Did not reproduce" is never a cause: with no race found, the cause is what the code shows, a 60 s harness wait on a real child program under a 90 s kill, "read in the code, not reproduced".
- [ ] Commit (`--on build` refuses uncommitted changes), then run the stress command again under the load: every listed test passes 20 of 20. A later fix is a second commit.
- [ ] Write `findings/SP-21-notes.md`: one table row per row above (test, cause, fix, stress result before and after).
- [ ] Last: the sub-plan's tests and the PLAN.md gates that cover them pass.

## Gate
No new test is written: the red run is the stress run before the change. Then run the commands under `## Gates` in `PLAN.md` that cover the changed files.

## Report
Standard.

## Out of scope
Retries. Weaker assertions, new baselines (waits may change: not a split). Windows-only scroll tests (the build machine is Linux). Phone (SP-22), CDP and smoke (SP-23).

## Stop and report when
- A test's expected value looks wrong, or the spec and this sub-plan disagree. Don't change the value; cite both.
- A fix needs a change to production code, or a new baseline image.
- The installed nextest refuses `--stress-count` (nothing is installed on the build machine).
- Two attempts at the same step failed.
