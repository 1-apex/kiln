---
id: SP-19
title: Split `ticker`
kind: code
repo: kiln
model: sonnet
depends_on: [SP-01, SP-06, SP-15]
risk: state
status: done
---
## Goal
`crates/app/src/ticker.rs` (1611 lines) is split by feature into child modules, and its struct, `new` and `render` only hand over to them, with no change in behaviour.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/PLAN.md`: "How a file is split" and "Global Constraints".
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/07-file-split.md`: the `ticker.rs` block of "Split table". Its line numbers are old; go by item name.
- Pattern for a `State` struct: `crates/app/src/settings_view.rs`, the lines naming `sections::retro::State`.
- `crates/app/src/ticker.rs`: the struct, `new` and `render`. Grep for other items.

## Files
- Modify: `crates/app/src/ticker.rs`
- Create: `crates/app/src/ticker/layout.rs`
- Create: `crates/app/src/ticker/resize.rs`
- Create: `crates/app/src/ticker/checks.rs`
- Create: `crates/app/src/ticker/menu.rs`
- Create: `crates/app/src/ticker/usage.rs`
- Create: `crates/app/src/ticker/cards_button.rs`
- Create: `crates/app/src/ticker/activity.rs`

No child module exists under `ticker/` today. `crates/app/src/ticker_model.rs` is a sibling, not a child; leave it.

**Commit 1: move only.** No body changes.

| File | Items |
|---|---|
| `layout.rs` | `Place` (enum and `impl`, `priority`), `measure`, `panel_left`, `fit_fresh`, `place_label`, `scale`, `strip_height`, `meter_width`, `text_for_height`, `stretch`, `button_height`, `icon_side`, `bar_content`, `text_width`, `render_place`, the 7 tests of `mod tests` |
| `resize.rs` | `Resize`, `size`, `save_size`, `start_resize`, `drag_resize`, `end_resize` |
| `checks.rs` | `check_label`, `render_checks` |
| `menu.rs` | `perform`, `with_menu`, `open_menu`, `render_item` |
| `usage.rs` | `meter_bar`, `render_segment`, `rules_within`, `segment_width`, `render_usage` |
| `cards_button.rs` | `render_cards_button` |
| `activity.rs` | `render_activity`, `render_running` |

Everything else stays in `ticker.rs`. A const used by exactly one resulting file moves there; otherwise it stays. Moved private items and methods become `pub(super)`. `ticker.rs` re-exports, at its old visibility, each moved item that code outside names as `crate::ticker::<name>` (today `bar_content`, `button_height`, `measure`, `meter_bar`, `strip_height`).

**Commit 2: hand over.** State structs, each a field of `Ticker` named after its module:

| Struct | Fields (old name in `Ticker`) |
|---|---|
| `resize::State` as `resize` | `drag: Option<Resize>` (`resize`), `over: f32` (`resize_over`) |
| `usage::State` as `usage_state` | `opener: &'static str` |
| `checks::State` as `check_state` | `run_ends: RunEnds` |
| `cards_button::State` as `cards_state` | `arrivals: Arrivals` |
| `menu::State` as `menu` | `bar: Entity<BarMenu>` (`menu`), `item_focus: HashMap<&'static str, FocusHandle>` |

The entities `usage`, `checks`, `processes`, `feed` and `cards_panel`, and `bounds`, `pulses`, `account`, `area`, `window`, are used by more than one file and stay in `Ticker`.

Cuts in `new`, in today's order (the `observe` of `feed` stays in `new`, between `checks` and `processes`):

| Cut | New function | File |
|---|---|---|
| `on_opener`, `UsagePanel`, its observe | `new_usage_panel` | `usage.rs` |
| `on_button`, `ChecksPanel`, its observe | `new_checks_panel` | `checks.rs` |
| `on_running`, `ProcessesPanel`, its observe | `new_processes` | `activity.rs` |
| `BarMenu`, observe, subscribe, `item_focus` | `State::new` | `menu.rs` |

Cuts in `render`, in today's order:

| Cut (today's local or block) | New function | File |
|---|---|---|
| `chip_keys` / `arrivals` pulse | `pulse_arrivals` | `cards_button.rs` |
| `run_ends` loop | `pulse_run_ends` | `checks.rs` |
| `let fresh` lookup | `fresh_offered` | `usage.rs` |
| `let activity` | `activity_shown` | `activity.rs` |
| `let running` | `running_label` | `activity.rs` |
| `let mut places` and the pushed `Running` | `places` | `layout.rs` |
| widths of places | `place_widths` | `layout.rs` |
| widths of segments, then of reset times | `segment_widths` | `usage.rs` |
| width of Activity | `activity_width` | `activity.rs` |
| the three check widths | `check_widths` | `checks.rs` |
| width of the fresh button | `fresh_width` | `usage.rs` |
| `groups`, `rules`, `width`, `button_width`, `available` | `room` | `layout.rs` |
| `let fresh` element | `fresh_element` | `usage.rs` |
| loop over `places` (returns buttons and the running label) | `place_buttons` | `layout.rs` |
| `log_left`, remove `CHECKS`, push checks | `push_checks` (returns `log_left`) | `checks.rs` |
| remove `ACTIVITY`, push it | `push_activity` | `activity.rs` |
| `list_left`, remove `RUNNING`, push it | `push_running` (returns `list_left`) | `activity.rs` |
| `right`, `left_of`, remove `TOKENS`/`MODELS`, `render_usage` | `push_right` (returns elements and `left_of`) | `usage.rs` |
| `let table` | `usage_popup` | `usage.rs` |
| `let log` | `checks_popup` | `checks.rs` |
| `let list` | `running_popup` | `activity.rs` |
| `measure_strip` canvas | `measure_strip` | `layout.rs` |
| `follow_pointer` canvas | `follow_pointer` | `resize.rs` |
| `handle` | `resize_handle` | `resize.rs` |
| `settle("status-stretch", …)` | `settled_stretch` | `resize.rs` |
| `with_menu` and `menu.sync` | `with_bar_menu` | `menu.rs` |

`render` keeps the data reads, the `chain` of widths, `fit`/`fit_fresh` with the `split_at` calls, the strip `div` and the root `div`. The order of widths (places, segments, resets, Activity, checks, fresh), of children and of `anchor_of` reads against `bounds` removals stays. Add `+ use<>` to a returned `impl IntoElement` if it holds a borrow.

## Interfaces
- Consumes: `real.py <checkout> [--file <old file>]` from SP-15

## Tests
No new tests: this is a move and a cut (R-B1, R-B3, R-B7).
- The 7 tests of `ticker.rs`, moved to `layout.rs`, pass with unchanged bodies, among them `the_panel_starts_under_its_chip_and_stays_inside_the_strip` and `a_bigger_bar_drops_items_in_the_same_order`. Only paths and imports change.
- All other tests of `kiln-app` (e2e, baseline images) pass unchanged.
- `real.py --file` puts every name where the first table says.

## Steps
- [ ] Commit 1 (`refactor(app): move ticker items into child modules`): the moves; `bash .github/scripts/check.sh -p kiln-app` exits 0.
- [ ] Commit 2 (`refactor(app): ticker render and new hand over`): the `State` structs and cuts; the same command exits 0.
- [ ] `python3 -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/real.py <checkout> --file crates/app/src/ticker.rs`: every name is where the table says.
- [ ] No file in the split passes 800 lines without tests (`rtk wc -l`).
- [ ] Last: the sub-plan's tests and the PLAN.md gates that cover them pass.
- [ ] Last of all, on the clean tree after the second commit: `check.sh` passes with the Linux screenshots compared, and the test names match (PLAN.md, "How a file is split", 3 to 5).

## Gate
Standard.

## Report
Standard.

## Out of scope
Any change of look or behaviour, `ticker_model.rs` (SP-28), the other shared files, `shape.rs` (SP-30), new comments other than moved doc comments. Do not push.

## Stop and report when
Standard.
