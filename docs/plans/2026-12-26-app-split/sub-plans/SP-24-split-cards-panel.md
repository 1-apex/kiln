---
id: SP-24
title: Split `cards_panel`
kind: code
repo: kiln
model: sonnet
depends_on: [SP-12, SP-15]
risk: state
status: done
---
## Goal
`crates/app/src/cards_panel.rs` is split into nine child modules, and its struct, `new`, `render` and `handle` only hand over, with no change in behaviour.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/PLAN.md`, "How a file is split".
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/07-file-split.md`, the `cards_panel.rs` rows of "Split table" and `handle` under "Long functions".
- `crates/app/src/settings_view.rs`: search `sections::retro::State` and follow that pattern.
- `crates/app/src/cards_panel.rs`: the struct, `new`, `handle`, `render_cards` and `render`, found by search.

## Files
Ten files, over the guide of five: they are one split of one file and cannot land apart.

- Create: `crates/app/src/cards_panel/commands.rs`
- Create: `crates/app/src/cards_panel/panel_view.rs`
- Create: `crates/app/src/cards_panel/card_views.rs`
- Create: `crates/app/src/cards_panel/export.rs`
- Create: `crates/app/src/cards_panel/pr_actions.rs`
- Create: `crates/app/src/cards_panel/answering.rs`
- Create: `crates/app/src/cards_panel/drafts.rs`
- Create: `crates/app/src/cards_panel/tabs.rs`
- Create: `crates/app/src/cards_panel/list.rs`
- Modify: `crates/app/src/cards_panel.rs`

The folder already holds `answer`, `card`, `copy`, `evidence`, `pr`, `proposal`, `result` and `viewer`. Do not edit them. No name is taken, but `answering`/`answer`, `card_views`/`card` and `pr_actions`/`pr` are look-alikes, and the field `answering` (pull request calls) has nothing to do with the module `answering`.

The table was counted before the card fixes (SP-12) landed, so find items by name. Since then: a `fitted` field (used only by `viewer.rs`; it stays on `CardsPanel`), new imports, and two changed arms of `handle`: `TogglePart` keeps a grown picture with `s.index >= result::PART_SHOTS`, and `OpenTicket` no longer closes the cards. Move the arms as they are now.

First commit, items per file (the rest stays):

| file | items |
|---|---|
| `commands` | `CardCmd` |
| `panel_view` | `is_open`, `origin`, `showing`, `show`, `switch`, `look`, `width`, `settle_width`, `drop_hidden_look`, `pressed_at`, `view`, `focus_card`, `retro`, `live`, `toggle_session`, `show_asked`, `show_card`, `close`, `close_from`, `dismiss`, `set_filter`, `set_show_resolved`, `set_ticket_only` |
| `card_views` | `views`, `listed`, `view_of` |
| `export` | `copy_text`, `save_page` |
| `pr_actions` | `pr_of`, `answer_pr`, `press_merge`, `chat`, `watch_checks`, `check`, `follow_replaced` |
| `answering` | `listen`, `answer_of`, `send`, `drop_stale_notes`, `note_for` |
| `drafts` | `read_script`, `kept`, `draft_state`, `typed_name`, `read_proposal`, `scroll_draft`, `save`, `undo`, `on_card` |
| `tabs` | `render_tabs` |
| `list` | `render_row`, `render_needs`, `render_tickets`, `render_cards`, `scrolling`, `scrolling_within` |

Methods go in an `impl CardsPanel` block in each child. Private ones become `pub(super)`; `pub` and `pub(crate)` stay. The parent keeps `pub use commands::CardCmd;` and `pub(crate) use list::scrolling;`. `quiet`, `image_width` and `CardHandler` stay in the parent.

Second commit, state. Each is `#[derive(Default)] pub(super) struct State` with `pub(super)` fields, held by `CardsPanel` in a field named after its module:

| file | fields moved into `State` |
|---|---|
| `panel_view` | `origin`, `pressed_at`, `was_open` (after `area_changed` moves here) |
| `export` | `paging` |
| `pr_actions` | `recheck` |
| `drafts` | `reading` |
| `list` | `usage_open` |

A listed field that another file turns out to use stays on `CardsPanel`; report it.

Second commit, cuts. Parameters are what the moved block reads. Keep the order of calls and of early returns.

| function | what is cut | new name | file |
|---|---|---|---|
| `new` | the `cx.observe` closure body | `area_changed` | `panel_view` |
| `render` | the whole `match self.view` | `render_body` | `list` |
| `render` | the `focus_first` block, still after the body is built | `take_focus` | `panel_view` |
| `render` | the `ClosePanel` closure body | `close_panel` | `panel_view` |
| `handle` | `Pressed` | `press_key` | `answering` |
| `handle` | `OpenMock` | `open_mock` | `export` |
| `handle` | the second `Option` arm | `choose_option -> bool` | `answering` |
| `handle` | the `Send`, `SendText`, `Other`, `Decline` arm | `send_typed` | `answering` |
| `handle` | `Later` | `later` | `answering` |
| `handle` | `ShowSession` | `open_live_session` | `panel_view` |
| `handle` | `OpenFile` | `open_file` | `panel_view` |
| `handle` | `OpenDiff` | `open_diff` | `panel_view` |
| `handle` | `Focus` | `focus_terminal` | `panel_view` |
| `handle` | `Open` | `open_card` | `panel_view` |
| `handle` | `Escape` | `escape` | `panel_view` |
| `handle` | `TogglePart` | `toggle_part` | `card_views` |
| `render_cards` | visible, held and asked order, and `self.shown` | `order_cards` | `list` |
| `render_cards` | put-aside partition, fold and wide card | `lay_out` | `list` |
| `render_cards` | focus handles and the first focus | `focus_listed` | `list` |
| `render_cards` | disarming the second merge press | `disarm_unfocused` | `list` |
| `render_cards` | the `watched` list and `watch_checks` | `watch_drawn` | `list` |
| `render_cards` | the header row | `render_header` | `list` |
| `render_cards` | the Ticket usage line | `render_ticket_usage` | `list` |
| `render_cards` | lost notes, empty message, card rows and fold | `render_rows` | `list` |

`Pressed` always returns without `cx.notify()`: its arm is `press_key(..)` then `return`. The second `Option` arm has early returns that also skip `cx.notify()`: `choose_option` returns `false` for each of them, and the arm returns on `false`. Every other arm still reaches the one `cx.notify()` after the `match`. Arms that are already one statement stay inline.

## Interfaces
- Consumes: `real.py <checkout> [--file <old file>]` from SP-15
- Produces: the same public paths as before under `crate::cards_panel` (`CardCmd`, `CardsPanel`, `PANEL_WIDTH`, `UserConfig`, `ClosePanel`, `bind_keys`, `image_width`, `markdown`, `quiet`, `scrolling`)

## Tests
No new tests.
- All existing tests pass, unchanged (R-B7).
- Review: each child file holds the items of its row above (R-B1).
- Review: the struct, `new`, `render` and `handle` only hand over (R-B3).
- `python3 -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/real.py <checkout> --file crates/app/src/cards_panel.rs` places every name where the table says.
- `cards_panel.rs` and each new child are at most 800 lines without tests.

## Steps
- [ ] Move the items of the first table and declare the nine `mod` lines; no body changes. `bash .github/scripts/check.sh -p kiln-app` exits 0. Commit `refactor(app): move cards_panel items into child files`.
- [ ] Make the `State` structs and the cuts. Commit `refactor(app): cards_panel only hands over`.
- [ ] Run `real.py` as in Tests.
- [ ] Last, on the clean tree after the second commit: `check.sh` passes with the Linux screenshots compared, and the test names match (PLAN.md, "How a file is split", 3 to 5).

## Gate
Standard.

## Report
Standard.

## Out of scope
Existing child modules, `cards_model`, behaviour, tests, baselines.

## Stop and report when
Standard.
