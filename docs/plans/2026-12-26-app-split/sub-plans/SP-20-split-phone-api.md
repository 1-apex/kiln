---
id: SP-20
title: Split `phone/api`
kind: code
repo: kiln
model: sonnet
depends_on: [SP-01, SP-06, SP-15]
risk: state
status: done
---
## Goal
`crates/app/src/phone/api.rs` (1344 lines) is split by feature into child modules, and its dispatch functions only hand over to them, with no change in behaviour.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/PLAN.md`: "How a file is split" and "Global Constraints".
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/07-file-split.md`: the `phone/api.rs` block of "Split table". Its line numbers are old; go by item name.
- `crates/app/src/phone/api.rs`: `sections`, `get`, `post`, `handle`. Grep for other items.

## Files
- Modify: `crates/app/src/phone/api.rs`
- Create: `crates/app/src/phone/api/reply.rs`
- Create: `crates/app/src/phone/api/cards.rs`
- Create: `crates/app/src/phone/api/ghosts.rs`
- Create: `crates/app/src/phone/api/todos.rs`
- Create: `crates/app/src/phone/api/results.rs`

No child module exists under `phone/api/` today. The new name `cards` sits beside the imports from `kiln_core::cards`; keep those imports by their full path.

**Commit 1: move only.** No body changes.

| File | Items | Tests and test helpers |
|---|---|---|
| `reply.rs` | `Reply`, `reply`, `ok`, `refuse`, `missing`, `unavailable`, `still_working`, `busy`, `send` | none |
| `cards.rs` | `Confirm`, `Confirms` (struct and `impl`: `ask`, `take`), `card_of`, `offered`, `needs_second`, `answered`, `answer`, `put_aside`, `card_json` | `keys`, `options_waiting_and_titles_are_scrubbed`, `a_phone_saves_nothing_and_opens_no_chat`, `merging_discarding_and_allowing_take_a_second_press`, `a_second_press_counts_once_for_what_it_was_asked_for_and_in_time` |
| `ghosts.rs` | `stop_ghost`, `has_run`, `allow_ghost`, `start_ghost`, `of_workspace` | `only_the_open_workspaces_ghosts_are_the_phones` |
| `todos.rs` | `todo_write`, `add_todo`, `tick_todo` | none |
| `results.rs` | `result_json`, `content_json`, `is_network_path`, `picture_type`, `read_picture`, `reaches_network`, `result_picture`, `picture`, `slot_picture` | `result_card`, `pictured`, `a_network_picture_is_not_read`, `a_result_is_told_without_folders_failed_parts_first`, `only_pictures_named_by_the_card_are_found`, `a_replaced_picture_changes_what_is_sent`, `a_result_picture_up_to_5_mib_is_served_by_its_slot`, `the_mock_and_diff_are_named_not_sent`, `only_a_picture_of_a_size_to_send_leaves` |

Stays in `api.rs`: `Job`, `Door`, `attach`, `view`, `act`, `logged`, `record`, `short_path`, `without_paths`, `limit_json`, `sections`, `subscribe`, `get`, `post`, `handle`, `told_without_folders`, the test helper `card` and `a_202_is_logged_as_pending`. `card` becomes `pub(super)` in `mod tests` for the child test modules; copy the `allow` attributes of `mod tests` to them.

Consts: `CONFIRM_FOR`, `CONFIRMS`, `LOOK_AGAIN` to `cards.rs`; `TODO_CHARS` to `todos.rs`; `PICTURE_BYTES`, `RESULT_PICTURE_BYTES` to `results.rs`; `ACCEPTED`, `APP_TIME`, `GITHUB_TIME` stay.

Moved private items and methods become `pub(super)`. `api.rs` re-exports `pub use` `Reply` and `Confirms`, so `api::Confirms` in `phone/mod.rs` still resolves.

**Commit 2: hand over.** There is no struct, `new` or `render` here, so no `State` struct.

| Function | What is cut | New function | File |
|---|---|---|---|
| `sections` | the `CardStore` block | `cards_section(view: &PhoneView, roots: &Roots) -> Option<Value>` | `cards.rs` |
| `sections` | the `load_runs` block | `ghosts_section(view: &PhoneView, roots: &Roots) -> Option<Value>` | `ghosts.rs` |
| `sections` | `waiting` | `sessions_section(view: &PhoneView, roots: &Roots) -> Value` | `api.rs` |
| `sections` | the `todo::load` block | `todos_section(view: &PhoneView) -> Option<Value>` | `todos.rs` |
| `sections` | `usage` | `usage_section(view: &PhoneView, roots: &Roots) -> Value` | `api.rs` |
| `get` | arm `["state"]` | `state_reply(hub: &Hub) -> Result<Reply, Reply>` | `api.rs` |
| `get` | arm `["push"]` | `push_key(hub: &Hub) -> Result<Reply, Reply>` | `api.rs` |

`sections` pushes in today's order (`cards`, `ghosts`, `sessions`, `todos`, `usage`) and still leaves out a section it cannot read. `post` already makes one call per arm, and `handle` has no code of one feature: both stay as they are.

## Interfaces
- Consumes: `real.py <checkout> [--file <old file>]` from SP-15

## Tests
No new tests: this is a move and a cut (R-B1, R-B3, R-B7).
- The tests in the tables above pass in their new modules with unchanged bodies and assertions; only paths and imports change.
- All other tests of `kiln-app`, among them `crates/app/src/phone/web_tests.rs`, pass unchanged.
- `real.py --file` puts every name where the first table says.

## Steps
- [ ] Commit 1 (`refactor(app): move phone api items into child modules`): the moves; `bash .github/scripts/check.sh -p kiln-app` exits 0.
- [ ] Commit 2 (`refactor(app): phone api sections and get hand over`): the cuts; the same command exits 0.
- [ ] `python3 -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/real.py <checkout> --file crates/app/src/phone/api.rs`: every name is where the table says.
- [ ] No file in the split passes 800 lines without tests (`rtk wc -l`).
- [ ] Last: the sub-plan's tests and the PLAN.md gates that cover them pass.
- [ ] Last of all, on the clean tree after the second commit: `check.sh` passes with the Linux screenshots compared, and the test names match (PLAN.md, "How a file is split", 3 to 5).

## Gate
Standard.

## Report
Standard.

## Out of scope
Any change of routes, replies or logging, the other files of `phone/`, the other shared files, `shape.rs` (SP-30), new comments other than moved doc comments. Do not push.

## Stop and report when
Standard.
