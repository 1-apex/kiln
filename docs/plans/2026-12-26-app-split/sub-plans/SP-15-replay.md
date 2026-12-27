---
id: SP-15
title: Replay reads the real files
kind: code
repo: kiln
model: sonnet
depends_on: []
risk: parsing
status: done
---
## Goal
`findings/replay/real.py` counts the shared pairs of the recorded edits against the files a checkout really has.

## Read first
All under `C:/Development/kiln/docs/plans/2026-12-26-app-split/`:
- `SPEC.md`: R-B2. `tests/TEST-PLAN.md`: "Replay (SP-15)".
- `findings/replay/replay.py`, `split.py`, `ol.py` (whole).
- The first 30 lines of `findings/shared-items.json`: `{ "<old file path>": { "<session>": ["<item line>", ...] } }`; an empty item is an import or a small shared place.

## Files
- Create: `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/real.py`
- Test: `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/test_real.py`

## Interfaces
- Produces: `real.py <checkout> [--file <old file>]`

Python 3, standard library only, run with `python3 -I`; `real.py` imports no sibling file. It reads `../shared-items.json` relative to itself. It writes nothing.

The eight old files, under `crates/app/src/`: `app.rs`, `settings_view.rs`, `terminal_area.rs`, `cards_panel.rs`, `ticker.rs`, `sidebar.rs`, `phone/api.rs`, `cards_model.rs`.

Item name: as `nm` in `split.py` (the `fn|struct|enum|mod|trait` name, else the `impl` type, else the whole line), and also the name after `const`, `static` or `type`.

Left out, as `replay.py` with `excl=1`: empty items, in every file; then, by name:

| Old file | Names left out |
|---|---|
| `app.rs` | `AppView`, `new`, `render` |
| `settings_view.rs` | `SettingsView`, `new`, `render` |
| `terminal_area.rs` | `TerminalArea`, `new`, `render` |
| `cards_panel.rs` | `CardsPanel`, `new`, `render`, `handle` |
| `ticker.rs` | `Ticker`, `new`, `render` |
| `sidebar.rs` | `TicketsSidebar`, `new`, `render` |
| `phone/api.rs` | `sections`, `post`, `get`, `handle` |

Where a name of one of the eight now lives:
1. The parent, if it defines the name (a definition line at any depth: `fn`, `struct`, `enum`, `mod`, `trait`, `const`, `static`, `type` or `impl`; a `use` is not one, nor is a bare `mod x;`). The parent is the old path; for `cards_model` it is `crates/app-model/src/cards_model.rs`, else the old path when that file is absent.
2. Else every new child that defines it. Children are all `.rs` files under the folder named like the parent, minus those that existed at `c8ccd58`: `cards_panel/{answer,card,copy,evidence,pr,proposal,result,viewer}.rs`, `settings_view/{preview,registry,sections}.rs`, `settings_view/sections/*.rs`, `terminal_area/{browser,cards,closing,files,ghosts,keymap,launch,poll,restoring,windows}.rs`. One child: it counts there. Two or more: listed as doubled, counted in each.
3. Else it counts in the old file and is listed as unplaced.

Files of `shared-items.json` outside the eight count as themselves. A pair is two sessions with an item in the same file; each pair counts once over all files.

Output: first line `pairs <n>`, then one `unplaced <old file>: <name>` or `doubled <old file>: <name>: <child>, <child>` line each. With `--file <old file>` (repo-relative, e.g. `crates/app/src/phone/api.rs`, the old path even for a moved file) also one `<name><TAB><path or unplaced>` line per counted name of that file. Exit 0 at 80 pairs or fewer, 1 above, 2 on a usage error, a missing checkout, or a missing or corrupt `shared-items.json`.

## Tests
`unittest` in `test_real.py`, each on a made-up checkout and made-up items in a temporary folder; the functions of `real.py` take the items as an argument so tests can pass their own. Insert the test's own folder into `sys.path` (`-I` leaves it out).
- `test_moved_name_counts_in_the_child` (R-B2): session 1 edits `fn a`, session 2 `fn b` of `app.rs`. Both defined in the parent: 1 pair. `a` only in `app/panels.rs`: 0 pairs.
- `test_unplaced_name_counts_in_the_old_file_and_is_listed`: session 1 edits `fn gone`, defined nowhere, session 2 `fn b` in the parent: 1 pair, `gone` listed.
- `test_name_in_two_children_counts_in_both`: sessions 1 and 2 edit `fn a`, defined in two children: 1 pair, `a` listed with both.
- `test_empty_checkout_gives_99`: the real `shared-items.json`, no files: 99 pairs.
- `test_planned_table_gives_80`: the real items; a checkout with one stub file `crates/app/src/<group>.rs` per group of `M` in `split.py`, holding `fn <name>() {}` for each of its names: 80 pairs.
- `test_bare_mod_line_is_not_a_definition`: `settings_view.rs` with `mod save;` and `save.rs` with `fn save`: `save` counts in the child only. An inline `mod save {` still defines it in the parent.
- `test_missing_or_corrupt_items_exit_2`: a copy of `real.py` with `shared-items.json` missing, then corrupt: exit 2, a short message, no traceback.

## Steps
- [ ] Write a `real.py` that reports 0 pairs, then the tests; `python3 -I .../findings/replay/test_real.py` fails on assertions.
- [ ] Implement; the same command passes.
- [ ] Run on the unchanged tree: `git archive c8ccd58 crates` extracted into an empty temporary folder, then `python3 -I .../findings/replay/real.py <that folder>`: `pairs 99`, exit 1.
- [ ] Last: the sub-plan's tests pass.

## Gate
Write the tests first and see each fail on an assertion. No `PLAN.md` gate covers these files; run the two commands above.

## Report
Standard.

## Out of scope
`replay.py`, `split.py`, `ol.py`, `shared-items.json` and everything under `crates/`.

## Stop and report when
Standard. Note for this and the split sub-plans: there is no margin at 80. One name that lands elsewhere than its planned file gives 81, so report it; do not change the limit or the counting rule.
