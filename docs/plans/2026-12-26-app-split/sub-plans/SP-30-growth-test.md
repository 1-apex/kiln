---
id: SP-30
title: Growth test and replay result
kind: code
repo: kiln
model: sonnet
depends_on: [SP-16, SP-17, SP-18, SP-19, SP-20, SP-24, SP-25, SP-27, SP-28]
risk: none
status: done
---
## Goal
A test fails when a split file or one of its children grows past its line limit, and the replay shows 80 or fewer shared pairs.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/SPEC.md`, requirements R-B2 and R-B8.
- `crates/core/tests/shape.rs`: how it finds the repo root and lists files.

## Files
- Modify: `crates/core/tests/shape.rs`
- Test: `crates/core/tests/shape.rs`

## Interfaces
- Consumes: `real.py <checkout> [--file <old file>]` from SP-15
- Produces: `fn code_lines(source: &str) -> usize`
- Produces: `fn too_long(files: &[(String, usize)], limits: &[(&str, usize)]) -> Vec<String>`

The script is `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/real.py`.

## Tests
- `code_lines_leaves_out_test_blocks` (R-B8): a made-up file of 10 lines with a 4-line `#[cfg(test)] mod tests { .. }` block (the attribute line is one of the 4) gives 6; a 10-line file with `#[cfg(test)]` over `mod tests;` gives 8.
- `one_line_over_the_limit_fails` (R-B8): `too_long` with no own limit passes a file of 800 and returns one entry for 801; with an own limit of 950, 950 passes and 951 fails.
- `split_files_stay_small` (R-B8): reads the eight files and every `.rs` file below the folder of the same name, and asserts `too_long` returns nothing. The assertion message names each file with its count and limit and says that a limit may only fall.

The eight files: `crates/app/src/app.rs`, `crates/app/src/settings_view.rs`, `crates/app/src/terminal_area.rs`, `crates/app/src/cards_panel.rs`, `crates/app/src/ticker.rs`, `crates/app/src/sidebar.rs`, `crates/app/src/phone/api.rs`, `crates/app-model/src/cards_model.rs`.

Rules:
- `code_lines` counts all lines except each `#[cfg(test)]` module: the attribute, the `mod` line and, for an inline block, everything to its closing brace (with `cargo fmt` that is the `}` at the indentation of the `mod` line).
- Files named `tests.rs` or `*_tests.rs` are left out.
- The default limit is 800. A file that is over 800 now, after the split, gets an entry in one constant table (repo-relative path, limit) equal to its `code_lines` today. No other file is listed.

## Steps
- [ ] Write the two unit tests and see them fail for missing behaviour; then write `code_lines` and `too_long`.
- [ ] Add `split_files_stay_small` with an empty limit table, run `bash .github/scripts/check.sh -p kiln-core`, and put each file it reports over 800 into the table. Run again: green.
- [ ] Run `python3 -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/real.py <your checkout>`: it prints the pairs, their count (80 or fewer) and exits 0. Over 80: report the pairs and stop. Put the count and the unplaced names in your report.
- [ ] If it is over 80, do not change code to lower it: report its whole output and stop.
- [ ] Last: the tests above and the PLAN.md gates that cover them pass. Commit locally: `test(core): keep the split files small`. No push.

## Gate
Standard.

## Report
Standard. Also the pair count and the limit table.

## Out of scope
Splitting or shortening any file; changing `real.py` or `shared-items.json`; the other tests of `shape.rs`.

## Stop and report when
Standard. Also: one of the eight files is missing at its path, or the replay is over 80.
