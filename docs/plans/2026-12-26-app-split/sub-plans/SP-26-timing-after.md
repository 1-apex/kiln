---
id: SP-26
title: Timing after the batch
kind: docs
repo: kiln
model: sonnet
depends_on: [SP-14]
risk: none
status: done
---
## Goal
`docs/CI-SPEED.md` has a second timing row for the same edit after the move to `kiln-app-model`, and a verdict sentence on whether the time halved.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/SPEC.md`, requirements R-A5 and R-A6.
- `docs/CI-SPEED.md`, the phase 67 section only: the first row gives the machine, the command and the method.

## Files
- Modify: `docs/CI-SPEED.md` (the phase 67 section)
- Temporary, never committed: `crates/app-model/src/cards_model.rs`

## Interfaces
None.

## Tests
Checks:
- The second row stands beside the first: commit, the same machine class (no machine name), command `cargo nextest run --locked -p kiln-app-model cards_model`, five times, median (the third of the sorted times).
- One verdict sentence: halved means after x 2 <= before. It gives both medians and says either that `ticker_model`, `terminal_header` and `writes` move too, or that nothing more moves.

## Steps
This sub-plan runs alone on the PC: nothing else builds while you time.
- [ ] Check that no runner is busy: `rtk gh api "repos/{owner}/{repo}/actions/runners" --jq '.runners[] | select(.busy) | .name'` prints no runner. Also no other `cargo` or `rustc` process runs. Confirm this is the machine class of the first row. Otherwise stop and report.
- [ ] `export CARGO_BUILD_JOBS=4 NEXTEST_TEST_THREADS=4`, then one warm full run: `cargo nextest run --workspace --locked` passes.
- [ ] In `crates/app-model/src/cards_model.rs`, after the last `use` line, add the two lines `#[allow(dead_code)]` and `const TIMING: u32 = 1;`. Run `cargo nextest run --locked -p kiln-app-model cards_model` once, untimed; it passes and runs at least one test.
- [ ] Before each of the five runs below, and once more after the fifth, check that no runner is busy (`rtk gh api "repos/{owner}/{repo}/actions/runners" --jq '.runners[] | select(.busy) | .name'` prints nothing) and that no other `cargo` or `rustc` process runs. A run with either before or after it is thrown away and repeated.
- [ ] Five times: change the number (2, 3, 4, 5, 6) with Edit, then in one Bash call take `date +%s.%N`, run `cargo nextest run --locked -p kiln-app-model cards_model`, and take `date +%s.%N` again. Record each wall-clock time.
- [ ] Remove both lines. `rtk git status --short` shows no change under `crates/`.
- [ ] Add the row and the verdict sentence.
- [ ] `rtk git diff --stat` shows only `docs/CI-SPEED.md`. Commit locally: `docs(ci): record the model edit time after the split`. No push.

## Gate
Standard.

## Report
Standard. Say "halved" or "not halved" with both medians: SP-27 and SP-28 wait on it.

## Out of scope
Moving any module (SP-28); any change under `crates/`.

## Stop and report when
Standard. Also: there is no first row, its machine or method cannot be repeated, or runners or other cargo runs keep a clean run from happening.
