---
id: SP-17
title: Split `settings_view`
kind: code
repo: kiln
model: sonnet
depends_on: [SP-01, SP-06, SP-15]
risk: state
status: done
---
## Goal
`crates/app/src/settings_view.rs` is a small parent with three new child files, and behaves as before.

## Read first
Needs SP-04 and SP-06: every check below runs the `check.sh` they deliver.

- `C:/Development/kiln/docs/plans/2026-12-26-app-split/PLAN.md`: "How a file is split" and "Global Constraints".
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/SPEC.md`: R-B1, R-B3, R-B7.
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/07-file-split.md`: the `settings_view.rs` block of the split table.
- `crates/app/src/settings_view/sections/retro.rs`: the `State` struct, the pattern to follow.

## Files
- Create: `crates/app/src/settings_view/nav.rs`
- Create: `crates/app/src/settings_view/save.rs`
- Create: `crates/app/src/settings_view/test_access.rs`
- Modify: `crates/app/src/settings_view.rs`
- Test: `crates/app/src/settings_view/test_access.rs` (test accessors)

The folder already holds `preview.rs`, `registry.rs`, `sections.rs` and `sections/`. Nothing there moves or is renamed. No new name (`nav`, `save`, `test_access`) clashes with them or with a file in `sections/`.

Nine existing files take over their own state in the second commit. This passes the 5-file guide; one builder keeps the struct change whole:
- Modify: `crates/app/src/settings_view/sections/claude.rs`
- Modify: `crates/app/src/settings_view/sections/general.rs`
- Modify: `crates/app/src/settings_view/sections/tickets.rs`
- Modify: `crates/app/src/settings_view/sections/terminal.rs`
- Modify: `crates/app/src/settings_view/sections/reviewer.rs`
- Modify: `crates/app/src/settings_view/sections/status_bar.rs`
- Modify: `crates/app/src/settings_view/sections/notifications.rs`
- Modify: `crates/app/src/settings_view/sections/phone.rs`
- Modify: `crates/app/src/settings_view/sections/layout.rs`

In an existing function body only field paths change (`self.theme` to `self.general.theme`).

### First commit: what each child file gets
Items by name; doc comments and attributes go with them.

| File | Items |
|---|---|
| `nav.rs` | `focus_search`, `clear_search`, `choose`, `listed`, `show_row`, `open_section_of`, `setting_row`, `content`, `section_list` |
| `save.rs` | `take_bar_choice`, `save`, `first_error`, `err`, `footer_error`, `is_unsaved`, `unsaved`, `differs_from_default`, `reset`, `request_save`, `request_close`, `stop_asking`, `escape`, `refused_notice`, `footer`, `quit_row` |
| `test_access.rs` | `listed_keys`, `unsaved_count`, `asking`, `footer_bounds`, `content_bounds`, `scrolled_by`, `scroll_to_y`, `focus_row`, `row_has_focus`, `row_bounds`, `point_at`, `previewed`, `preview_has_sidebar`, `is_in_view` |

Everything else stays: `SettingsEvent`, `has_row`, `listed_sections`, `ChosenSection`, the width constants, `PrefixRow`, `SettingsView`, `take_name`, `switch`, `new`, `watch`, `focus_handle`, `render`.

`test_access.rs` is declared `#[cfg(test)] mod test_access;`. Private moved methods become `pub(super)`, which keeps them visible to `sections/` and `preview.rs` as before; `pub` and `pub(crate)` stay. `quit_row` becomes `pub(super)` and `nav.rs` imports it from `save`.

### Second commit: cuts
| Function | What is cut | New name, file |
|---|---|---|
| `new` | the `cx.observe(&view.search, ..)` block | `watch_search(&view.search, cx)`, `nav.rs` |
| `new` | the baseline loop over `registry::shown()` and `view.baseline = baseline` | `measure_baseline(cx)`, `save.rs` |
| `new` | the initial values of the fields in the `State` tables below, with their `*_value` locals | one `State::new` call per feature; `nav::State::default()` |
| `new` | the loop over `external_prefixes` that calls `add_row` | `add_prefix_rows(window, cx)`, `sections/tickets.rs` |
| `render` | the `reveal.take()` block | `open_revealed(window, cx)`, `nav.rs` |
| `render` | `header` | `header(cx) -> Div`, `nav.rs` |
| `render` | `content`, `area` and `body` | `body(narrow, beside, &draft, cx) -> Div`, `nav.rs` |
| `render` | the `on_key_down` closure body | `key_down(ev, window, cx)`, `save.rs` |

`render` keeps `watch_rows`, the width test, `draft`, the screen with its listeners, `footer` and `paint_probe`, in the present order. In `new`, keep the order: the input `watch` loop, the search observer, the prefix rows, the baseline, `watch_rows`, `watch_phone`, `watch_accounts`, `watch_retro`, `watch_ghost_rules`, focus. `switch`, `take_bar_choice` (paths only) and the calls already one per feature stay. The input `watch` loop stays, with the new paths.

### State structs
| File | Field on `SettingsView` | Fields of `pub(super) struct State` |
|---|---|---|
| `save.rs` | `saving` | `baseline_errors`, `banner`, `asking`, `keep_editing`, `footer` (`#[cfg(test)]`) |
| `nav.rs` | `nav` | `query` |

A field goes to a section when exactly one of `sections/*`, `preview.rs` and `registry.rs` uses it; `new`, `save.rs` and `take_bar_choice` then reach it by the longer path. Fields keep their names. Each struct is `pub(in crate::settings_view) struct State`, with `new(&Settings, window, cx)` as in `retro.rs`; `general`'s also takes `workspace_prefix`.

| File in `sections/` | Field on `SettingsView` | Fields of `State` |
|---|---|---|
| `claude.rs` | `claude` | `agent`, `browser_command`, `claude_scrollback`, `no_comment_repos`, `agents_in_use`, `checking_repos` |
| `general.rs` | `general` | `workspace_path`, `workspace_prefix`, `editor_command`, `theme`, `keep_awake` |
| `tickets.rs` | `tickets` | `retention`, `result_cards`, `tickets_enabled`, `rows` |
| `terminal.rs` | `terminal` | `font_size`, `shell`, `shells` |
| `reviewer.rs` | `reviewer` | `reviewer_command`, `review_timeout`, `reviewer` |
| `status_bar.rs` | `status_bar` | `status_hidden`, `status_text` |
| `notifications.rs` | `notifications` | `notifications`, `notify_when_finished`, `idle_minutes`, `sounds`, `sound_permission`, `sound_idle`, `sound_finished` |
| `phone.rs` | `phone` | `phone_on`, `phone_keep_awake`, `phone_notify_off` |
| `layout.rs` | `layout` | `top_order`, `top_hidden`, `top_reset`, `panel_sides` |

These stay on `SettingsView`:
- used by several files: `dirs`, `settings`, `baseline`, `errors`, `reveal`, `search`, `preview`, `scroll`, `focus`;
- already one feature's state: `keys`, `accounts`, `retro`, `ghosts`, `tokens`.

## Interfaces
- Consumes: `real.py <checkout> [--file <old file>]` from SP-15
- Consumes: `check.sh [-p <crate>]... [--workspace] [--steps <step,...>] [--on auto|here|build] [-- <nextest args>...]` from SP-04

## Tests
No new tests: a split changes no behaviour (R-B7, passes before and after). Test bodies, assertions and baseline images stay as they are.
- The settings e2e tests (`crates/app/src/e2e/settings.rs`, `accounts.rs`, `no_comments.rs`) pass unchanged: they use the accessors now in `test_access.rs`.
- The test in `crates/app/src/bar_menu.rs` that asserts `has_row(row)` for every bar row passes unchanged.
- Review (R-B1, R-B3): each child holds the items of its row; `new` and `render` hand over as in the cuts table.

## Steps
- [ ] Run `bash .github/scripts/check.sh -p kiln-app` before any change; it passes.
- [ ] Move the items as in "First commit"; no body changes. `check.sh -p kiln-app` passes. Commit `refactor(app): move settings_view into child files`.
- [ ] Run `check.sh -p kiln-app` again on the clean commit, so Linux screenshots are compared; it passes.
- [ ] Make the cuts and `State` structs. `check.sh -p kiln-app` passes. Commit `refactor(app): hand settings new and render to features`.
- [ ] Run `python3 -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/real.py <your worktree> --file crates/app/src/settings_view.rs`: every name from the first-commit table is listed in its file.
- [ ] `rtk wc -l crates/app/src/settings_view.rs crates/app/src/settings_view/{nav,save,test_access}.rs`: each is 800 or less.
- [ ] Last: the sub-plan's tests and the PLAN.md gates that cover them pass.
- [ ] Last of all, on the clean tree after the second commit: `check.sh` passes with the Linux screenshots compared, and the test names match (PLAN.md, "How a file is split", 3 to 5).

## Gate
Standard.

## Report
Standard.

## Out of scope
`preview.rs`, `registry.rs`, `shortcuts.rs`, `accounts.rs`, `retro.rs`, `ghosts.rs`, `tokens.rs`, the other split files, any behaviour or visual change, new comments, new tests.

## Stop and report when
Standard.
