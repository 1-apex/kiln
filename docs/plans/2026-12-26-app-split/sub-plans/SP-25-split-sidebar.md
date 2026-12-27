---
id: SP-25
title: Split `sidebar`
kind: code
repo: kiln
model: sonnet
depends_on: [SP-12, SP-15]
risk: state
status: done
---
## Goal
`crates/app/src/sidebar.rs` is split into six child modules, and its struct, `new`, `render` and `render_detail` only hand over, with no change in behaviour.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/PLAN.md`, "How a file is split".
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/07-file-split.md`, the `sidebar.rs` rows of "Split table" and `render_detail` under "Long functions".
- `crates/app/src/settings_view.rs`: search `sections::retro::State` and follow that pattern.
- `crates/app/src/sidebar.rs`: the struct, `new`, `render` and `render_detail`, found by search.

## Files
Seven files, over the guide of five: they are one split of one file and cannot land apart.

- Create: `crates/app/src/sidebar/detail.rs`
- Create: `crates/app/src/sidebar/edits.rs`
- Create: `crates/app/src/sidebar/list.rs`
- Create: `crates/app/src/sidebar/repo.rs`
- Create: `crates/app/src/sidebar/open.rs`
- Create: `crates/app/src/sidebar/detail_view.rs`
- Modify: `crates/app/src/sidebar.rs`

There is no `sidebar/` folder yet. `diff_sidebar` is another module: leave it alone.

The table was counted before the card fixes (SP-12) landed, so find items by name. The one change since: in `new`, the `AreaEvent::OpenTicket` arm now also closes the cards when that Ticket became the selected one. Keep it.

First commit, items per file (the rest stays):

| file | items |
|---|---|
| `detail` | `Detail`, `existing_doc`, `detail_id`, `detail_ticket`, `timeline`, `detail_error`, `write`, `open_detail`, `close_detail`, `reload_detail`, `edit`, `edit_then`, `saving`, `begin_close` |
| `edits` | the free and the method `allowed_by_line`, `save_title`, `add_comment`, `add_label`, `remove_label`, `set_agent_ready`, `agent_ready`, `set_priority`, `set_state`, `set_result_cards`, `result_cards`, `start_session`, `open_working_doc`, `open_doc_as_file`, `open_in_editor` |
| `list` | `start_watching`, `set_retention_days`, `refresh`, `apply_snapshot`, `set_sessions`, `regroup`, `groups`, `loaded`, `selected`, `row_running`, `input_event`, `select_first`, `request_focus`, `move_by`, `toggle_group`, `set_show_all_done`, `set_input`, `quick_create`, `render_list`, `render_item` |
| `repo` | `set_repo`, `repo`, `refresh_ghost`, `read_places`, `render_repo` |
| `open` | `load_snapshot`, `open_command`, `open_in_default_app`, `body_text`, and their two tests |
| `detail_view` | `heading`, `chip`, `pulsing`, `render_detail`, `relation_link` |

Methods go in an `impl TicketsSidebar` block in each child. Private methods and free functions become `pub(super)`; `pub` and `pub(crate)` stay. `Detail` leaves the parent, so it and its fields become `pub(super)`. The parent keeps `pub(crate) use open::open_in_default_app;` (used by `doc_view`, `file_view` and `terminal_area/files`). `bind_keys`, `FocusTarget`, `drain_writes`, the actions and the constants stay.

Second commit, state. `list::State` and `repo::State` are `pub(super)` with `pub(super)` fields, held in fields named `list_state` and `repo_state` (there is already a method `repo`):

| struct | fields | built by |
|---|---|---|
| `list::State` | `ws_key`, `retention_days`, `groups`, `collapsed`, `show_all_done`, `loading`, `reload`, `loaded_once`, `dirty`, `service` | `list::State::new(ws: &Workspace, retention_days: u32)` |
| `repo::State` | `ghost_reads` | `#[derive(Default)]` |

Every other field stays on `TicketsSidebar`. A listed field that another file turns out to use stays there too; report it.

Second commit, cuts. Parameters are what the moved block reads. Keep the order of calls, of widths and of early returns.

| function | what is cut | new name | file |
|---|---|---|---|
| `new` | the input `subscribe_in` loop | `watch_inputs` | `list` |
| `new` | the `AreaEvent` match; it stays a dispatcher | `area_event` | `sidebar.rs` |
| `area_event` | `TicketsChanged` | `tickets_changed` | `list` |
| `area_event` | `SessionsChanged` | `sessions_changed` | `list` |
| `area_event` | `OpenTicket` | `open_from_area` | `detail` |
| `render` | pending input values and the focus request | `apply_pending` | `list` |
| `render` | the `scroll_to_selected` block | `reveal_selected` | `list` |
| `render` | the `InputEscape` closure body | `escape` | `detail` |
| `render` | the "Saving" row | `render_saving` | `edits` |
| `render` | the notice row, still after "Saving" | `render_notice` | `list` |

`render_detail` becomes one method per block, all in `detail_view`, each returning its element (an `Option` for a block that is conditional) for `render_detail` to add in the same order: `render_title` (title and disk note), `render_states`, `render_close_reason`, `render_priority`, `render_agent_ready`, `render_result_cards`, `render_labels` (chips and the add box), `render_relations`, `render_actions` (the button row from `start-session`), `render_error`, `render_usage`, `render_sessions`, `render_body`, `render_comments` (with the comment box), `render_frame` (back bar, scroll and `wipe_in`). `render_repo` is already one call, between `render_agent_ready` and `render_result_cards`; the timeline stays one line.

## Interfaces
- Consumes: `real.py <checkout> [--file <old file>]` from SP-15
- Produces: the same public paths as before under `crate::sidebar` (`TicketsSidebar`, `FocusTarget`, `bind_keys`, `open_in_default_app`, the actions)

## Tests
No new tests: the behaviour does not change.
- All existing tests, unchanged, including the two that move to `open.rs`: `bash .github/scripts/check.sh -p kiln-app` exits 0 (R-B7).
- Review: each child file holds the items of its row above (R-B1).
- Review: the struct, `new`, `render` and `render_detail` only hand over (R-B3).
- `python3 -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/real.py <checkout> --file crates/app/src/sidebar.rs` places every name where the table says.
- `sidebar.rs` and each child are at most 800 lines, not counting test blocks.

## Steps
- [ ] Move the items of the first table and declare the six `mod` lines; no body changes. `bash .github/scripts/check.sh -p kiln-app` exits 0. Commit `refactor(app): move sidebar items into child files`.
- [ ] Make the `State` structs and the cuts. Commit `refactor(app): sidebar only hands over`.
- [ ] Run `real.py` as in Tests and compare every name with the tables.
- [ ] Last: the sub-plan's tests and the PLAN.md gates that cover them pass.
- [ ] Last of all, on the clean tree after the second commit: `check.sh` passes with the Linux screenshots compared, and the test names match (PLAN.md, "How a file is split", 3 to 5).

## Gate
Standard.

## Report
Standard.

## Out of scope
Any behaviour, text or look, `diff_sidebar`, existing test bodies and baseline images.

## Stop and report when
Standard.
