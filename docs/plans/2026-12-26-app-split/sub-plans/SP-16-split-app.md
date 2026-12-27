---
id: SP-16
title: Split `app`
kind: code
repo: kiln
model: sonnet
depends_on: [SP-01, SP-06, SP-15]
risk: state
status: done
---
## Goal
`crates/app/src/app.rs` is a small parent with four child files, one per feature, and behaves as before.

## Read first
Needs SP-04 and SP-06: every check below runs the `check.sh` they deliver.

- `C:/Development/kiln/docs/plans/2026-12-26-app-split/PLAN.md`: "How a file is split" and "Global Constraints".
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/SPEC.md`: R-B1, R-B3, R-B7.
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/07-file-split.md`: the `app.rs` block of the split table.
- `crates/app/src/settings_view.rs`: how `new` calls `sections::retro::State::new`; `crates/app/src/settings_view/sections/retro.rs`: the `State` struct.

## Files
- Create: `crates/app/src/app/panels.rs`
- Create: `crates/app/src/app/terminals.rs`
- Create: `crates/app/src/app/side_panels.rs`
- Create: `crates/app/src/app/settings_flow.rs`
- Modify: `crates/app/src/app.rs`
- Test: `crates/app/src/app/panels.rs` (the moved unit test)

`crates/app/src/app/` does not exist yet, so no new module name clashes with a child. The names `terminals` is also a field and method of `AppView`; a module of that name does not conflict.

### First commit: what each child file gets
Items by name; doc comments and `#[cfg(test)]` attributes go with them.

| File | Items |
|---|---|
| `panels.rs` | `Drag`, `place`, `slot`, `diff_panel`, `set_diff_panel_collapsed`, `toggle_diff_panel`, `bump`, `is_open`, `share_of`, `open_shares`, `shown_shares`, `keep`, `bar`, `limit_for`, `reshare`, `save_widths`, `columns`, `columns_for_test`, `handle_focus_for_test`, `set_panel_sides`, `shown`, `sync_visible`, `sync_sidebar_hidden`, `column`, `drag_panel`, `resize`, `end_drag`, `share_evenly`, `handle_key`, `stretched`, test `a_divider_stretches_past_its_limits_and_keeps_the_limit` |
| `terminals.rs` | `ensure_terminals`, `attach_terminals` |
| `side_panels.rs` | `ensure_sidebar`, `todo_panel`, `set_todo_open`, `ghosts_panel`, `set_ghosts_open`, `restore_bar`, `sidebar`, `sidebar_collapsed`, `save_sidebar_state`, `set_sidebar_collapsed`, `toggle_sidebar`, `focus_sidebar` |
| `settings_flow.rs` | `open_settings`, `settings_saved`, `apply_settings`, `accounts_changed`, `choose_bar_entry`, `change_settings`, `settings_for_test`, `muted`, `toggle_mute`, `save_folders`, `save_muted`, `close_settings` |

Everything else stays, including `ScreenKind`, `AppView`, `new`, `window_moved`, `save_window_state`, `focus_terminal`, `focus_handle`, `render`, `DIVIDER_STRETCH`, `WINDOW_SAVE_AFTER` and `actions!`. `KEY_STEP` goes to `panels.rs` if only moved items use it.

Methods become `impl AppView` blocks in the child. Private moved methods and free items the parent or a sibling uses become `pub(super)`, as do `Drag`'s fields. `pub` and `pub(crate)` stay. The parent imports moved free items with `use panels::{..}`. Child modules see the private fields of `AppView`.

### Second commit: cuts
| Function | What is cut | New name, file |
|---|---|---|
| `new` | loading Settings and Workspace, up to and including the theme and the saved-Workspace open (order: load, take from the living area, font size global, shortcuts, theme, open) | `load_start(dirs, living, cx) -> (Settings, Option<Workspace>, Option<String>)`, `settings_flow.rs` |
| `new` | the `window_subs` array with `seen` | `window_subs(bar_menu, window, cx) -> [Subscription; 5]`, stays in `app.rs` |
| `new` | panel order, widths and the two focus-handle arrays | `panels::State::new(&dirs, cx)` |
| `render` | first-run focus claim | `claim_first_run_focus(window, cx)`, `app.rs` |
| `render` | `stretches`, `window_width`, `columns`, the `gave_way` check, `drawn_panels`, `sync_visible` | `lay_out(window, cx) -> (Columns, [f32; 4])`, `panels.rs` |
| `render` | `Main` arm: the path child of the heading | `path_label(cx)`, `app.rs` |
| `render` | `Main` arm: the `stretch` closure, left columns, terminals with restore bar, right columns, `paint_probe("main")` | `main_body(&columns, stretches, cx) -> Div`, `panels.rs` |
| `render` | `Settings` arm | `settings_body()`, `settings_flow.rs` |
| `render` | the `TitleBar` child | `title_bar(heading, actions, cx)`, `app.rs` |
| `render` | the bar menu sync | `sync_bar_menu(cx)`, `settings_flow.rs` |
| `column` | the closures `slot`, `bordered`, `handle` | methods `slot_box`, `bordered_box`, `resize_handle`, `panels.rs` |
| `column` | one method per `Panel` arm | `tickets_column`, `diff_column`, `todo_column`, `ghosts_column`, each returning `Option<(Div, Stateful<Div>)>`; `sessions_column` returning `Vec<AnyElement>`, `panels.rs` |
| `column` | the resize listeners and left/right ordering | `with_resize(panel, slot, handle, side, cx) -> Vec<AnyElement>`, `panels.rs` |
| `attach_terminals` | the `AreaEvent` closure body | `on_area_event(ev, window, cx)`, `terminals.rs`; `StatusBarText` arm to `area_status_text(size, window, cx)` in `settings_flow.rs`; the two card arms to `show_card_event(ev, cx)` and the quit arm to `asked_to_quit(cx)` in `terminals.rs` |

Keep the order of calls, of the `if`s in the event body and of the columns. Each part of `render` and each arm is one call. Action and mouse listeners stay as written.

### State structs
Each is `pub(super) struct State` with `pub(super)` fields, in its child file.

| File | Field on `AppView` | Fields of `State` |
|---|---|---|
| `panels.rs` | `panels` | `panel_widths`, `drag`, `handle_focus`, `panel_order`, `panel_focus`, `drawn_panels`, `window_width`, `bar_width` |
| `side_panels.rs` | `side_panels` | `todo_subs`, `ghosts_subs`, `sidebar_root`, `diff_sub` |
| `terminals.rs` | `terminal_subs` | `panel_sub`, `area_sub` |

All other fields stay on `AppView`. If one of the listed fields turns out to be used by two files, leave it on `AppView` and say so in the report.

## Interfaces
- Consumes: `real.py <checkout> [--file <old file>]` from SP-15

## Tests
No new tests: a split changes no behaviour (R-B7, passes before and after). Test bodies, assertions and baseline images stay as they are.
- `a_divider_stretches_past_its_limits_and_keeps_the_limit`, now in `app::panels::tests`: `stretched(300.0, f32::INFINITY)` is `(300.0, 0.0)`; `stretched(500.0, 400.0)` gives width `400.0` and a positive stretch.
- All `kiln-app` tests, the e2e ones included, pass (R-B7).
- Review (R-B1, R-B3): each child holds the items of its row; `new`, `render`, `column` and the event body only hand over.

## Steps
- [ ] Run `bash .github/scripts/check.sh -p kiln-app` before any change; it passes.
- [ ] Move the items as in "First commit"; no body changes. `check.sh -p kiln-app` passes. Commit `refactor(app): move app.rs into child files`.
- [ ] Run `check.sh -p kiln-app` again on the clean commit, so Linux screenshots are compared; it passes.
- [ ] Make the cuts and `State` structs. `check.sh -p kiln-app` passes. Commit `refactor(app): hand app new, render and dispatch to features`.
- [ ] Run `python3 -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/real.py <your worktree> --file crates/app/src/app.rs`: every name from the first-commit table is listed in its file.
- [ ] `rtk wc -l crates/app/src/app.rs crates/app/src/app/*.rs`: each is 800 or less.
- [ ] Last: the sub-plan's tests and the PLAN.md gates that cover them pass.
- [ ] Last of all, on the clean tree after the second commit: `check.sh` passes with the Linux screenshots compared, and the test names match (PLAN.md, "How a file is split", 3 to 5).

## Gate
Standard.

## Report
Standard.

## Out of scope
The other split files, `top_bar.rs`, any behaviour or visual change, new comments, new tests, `main.rs`.

## Stop and report when
Standard.
