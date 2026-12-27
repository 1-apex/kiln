---
id: SP-02
title: Timing before any move
kind: docs
repo: kiln
model: sonnet
depends_on: []
risk: none
status: done
---
## Goal
`docs/CI-SPEED.md` records the median time from an edit of a model file to its test result, before any module moves, and states the new gate of phase 67.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/SPEC.md`, requirement R-A1.
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/adrs/0030-app-model-crate-changes.md` (all, under 25 lines).
- `docs/CI-SPEED.md`, from "### 67: smaller rebuilds" to "## Expected result".

## Files
- Modify: `docs/CI-SPEED.md` (the phase 67 section)
- Temporary, never committed: `crates/app/src/cards_model.rs`

## Interfaces
None.

## Tests
Checks (R-A1):
- The table under phase 67 has: commit (`git rev-parse --short HEAD`), machine class without any machine name (OS and thread count), command, all five times in seconds, median.
- Median of five is the third of the sorted times.
- Phase 67 text states this gate in place of "10 s or more saved": the gate is the time from a model edit to its test result, before and after the first batch of moves; at half or less (after x 2 <= before), `ticker_model`, `terminal_header` and `writes` move too; otherwise no more modules move and the moved ones stay. Its 67.1 and 67.2 bullets no longer contradict ADR-0030 (the first batch is the eleven modules it names, not three).

## Steps
This sub-plan runs alone on the PC: nothing else builds while you time.
- [ ] Check that no runner is busy: `rtk gh api "repos/{owner}/{repo}/actions/runners" --jq '.runners[] | select(.busy) | .name'` prints no runner. Also no other `cargo` or `rustc` process runs. Otherwise stop and report.
- [ ] `export CARGO_BUILD_JOBS=4 NEXTEST_TEST_THREADS=4`, then one warm full run: `cargo nextest run --workspace --locked` passes.
- [ ] In `crates/app/src/cards_model.rs`, after the last `use` line, add the two lines `#[allow(dead_code)]` and `const TIMING: u32 = 1;`. Run `cargo nextest run --locked -p kiln-app cards_model` once, untimed; it passes.
- [ ] Before each of the five runs below, and once more after the fifth, check that no runner is busy (`rtk gh api "repos/{owner}/{repo}/actions/runners" --jq '.runners[] | select(.busy) | .name'` prints nothing) and that no other `cargo` or `rustc` process runs. A run with either before or after it is thrown away and repeated.
- [ ] Five times: change the number (2, 3, 4, 5, 6) with Edit, then in one Bash call take `date +%s.%N`, run `cargo nextest run --locked -p kiln-app cards_model`, and take `date +%s.%N` again. The wall clock from the start of that call to the result is the time; record it.
- [ ] Remove both lines. `rtk git status --short` shows no change under `crates/`.
- [ ] Write the table and the new phase 67 text into `docs/CI-SPEED.md`.
- [ ] `rtk git diff --stat` shows only `docs/CI-SPEED.md`. Commit locally: `docs(ci): record the model edit time before the split`. No push.

## Gate
Standard.

## Report
Standard.

## Out of scope
Any change under `crates/`, the second row (SP-26 adds it), the rest of `docs/CI-SPEED.md`.

## Stop and report when
Standard. Also: a runners or other cargo runs keep a clean run from happening, or a run fails.
