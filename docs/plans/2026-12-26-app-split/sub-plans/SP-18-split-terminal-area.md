---
id: SP-18
title: Split `terminal_area`
kind: code
repo: kiln
model: sonnet
depends_on: [SP-01, SP-06, SP-15]
risk: state
status: done
---
## Goal
`crates/app/src/terminal_area.rs` is a small parent with four new child files, and behaves as before.

## Read first
Needs SP-04 and SP-06: every check below runs the `check.sh` they deliver.

- `C:/Development/kiln/docs/plans/2026-12-26-app-split/PLAN.md`: "How a file is split" and "Global Constraints".
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/SPEC.md`: R-B1, R-B3, R-B7.
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/07-file-split.md`: the `terminal_area.rs` block of the split table.
- `crates/app/src/settings_view/sections/retro.rs`: the `State` struct, the pattern to follow.

## Files
- Create: `crates/app/src/terminal_area/events.rs`
- Create: `crates/app/src/terminal_area/session_info.rs`
- Create: `crates/app/src/terminal_area/tabs.rs`
- Create: `crates/app/src/terminal_area/queries.rs`
- Modify: `crates/app/src/terminal_area.rs`
- Test: `crates/app/src/terminal_area.rs` (the existing unit test stays)

The folder already holds `browser`, `cards`, `closing`, `files`, `ghosts`, `keymap`, `launch`, `poll`, `restoring` and `windows`. Nothing there moves or is renamed. The four new names do not clash with them.

Six existing files take over their own state in the second commit. This passes the 5-file guide; one builder keeps the struct change whole:
- Modify: `crates/app/src/terminal_area/browser.rs`
- Modify: `crates/app/src/terminal_area/cards.rs`
- Modify: `crates/app/src/terminal_area/files.rs`
- Modify: `crates/app/src/terminal_area/launch.rs`
- Modify: `crates/app/src/terminal_area/poll.rs`
- Modify: `crates/app/src/terminal_area/windows.rs`

In an existing function body only field paths change (`self.pruned` to `self.polling.pruned`).

### First commit: what each child file gets
Doc comments and attributes move with each item.

| File | Items |
|---|---|
| `events.rs` | `DragSource`, `AreaEvent`, `DocTarget`, `doc_target`, `AreaSummary` |
| `session_info.rs` | `of_this_run`, `session_terminal`, `session_in`, `session_name`, `ended_name`, `unseen_warnings`, `mark_warning_seen`, `digests`, `set_notice`, `focus_chip`, `show_session`, `show_decision`, `open_ticket`, `focused_tab`, `attention`, `clicked`, `found_commands`, `service`, `windows`, `layout`, `cwd`, `set_cwd`, `brief_context`, `set_context`, `notice`, `view`, `window_handle`, `summary`, `terminal`, `terminal_view`, `window_label`, `session_label`, `tab_label` |
| `tabs.rs` | `system_shell`, `chosen_shell`, `new_shell`, `status_bar_hidden`, `status_bar_text`, `default_spec`, `save_tabs`, `after_change`, `numbers`, `renumber`, `kind`, `dimmed_panes`, `settings`, `active_terminal` |
| `queries.rs` | `header`, `left_running`, `usage_totals`, `show_usage_card`, `set_sidebar_hidden`, `sessions`, `workspace`, `session_card_records`, `ask_session`, `living_terminal`, `sidebar_hidden`, `cards`, `dirs`, `chips`, `tickets_enabled`, `usage`, `ticker_items`, `needs_you`, `tickets_awaiting`, `chip_keys`, `with_ticker_input` |

Everything else stays: the module docs, `DropTarget`, `PaneBounds`, `DimmedPanes`, `actions!`, `impl EventEmitter<AreaEvent>`, `TerminalArea`, `new`, and the test module with `an_ended_session_without_a_process_names_no_terminal_of_this_run`.

Private moved methods become `pub(super)`, still visible to existing children; `pub` and `pub(crate)` stay. The parent re-exports every item of `events.rs` that a path outside names (`pub use events::{..}`; `AreaEvent`, `DragSource`, `DocTarget` and the function `doc_target` at least), and imports the others only where used. The test needs `#[cfg(test)] use session_info::of_this_run;`, with `of_this_run` as `pub(super)`.

### Second commit: cuts
Only `new` and the struct are cut.

| Function | What is cut | New name, file |
|---|---|---|
| `new` | the `clicked` channel, the task that calls `open_clicked`, and `seen_warnings` | `session_info::State::new(cx)`, called after `background::watch_ghosts` |
| `new` | the `dimmed` initial value | `tabs::State::default()` |
| `new` | the body of the `on_app_quit` closure | method `quit(cx)`, stays in `terminal_area.rs`; its nine calls keep their order |
| `new` | the initial values of the fields in the second `State` table | one `State::new` or `State::default` call per feature in the struct literal; `cards::State::new(&ws)` before `ws` moves into `context` |
| `new` | the block that reopens remembered tabs (`tickets_enabled`, `restorable_tabs`, the loop) | `reopen_tabs(cx)`, `tabs.rs` |

The doc comment on `new` names `let tickets = this.tickets_enabled();`; move that sentence onto `reopen_tabs`. The calls after it (`restore_start`, `start_polling`, `start_headers`, `start_retro`, `start_ghosts`) keep their order.

### State structs
| File | Field on `TerminalArea` | Fields of `pub(super) struct State` |
|---|---|---|
| `session_info.rs` | `info` | `seen_warnings`, `clicked` |
| `tabs.rs` | `tabs` | `dimmed` |

A field used by only one existing child goes to it; parent and new files use the longer path. Names stay.

| File | Field on `TerminalArea` | Fields of `State` |
|---|---|---|
| `launch.rs` | `launching` | `next_doc`, `starting_for`, `claude_starting`, `shell_starting`, `fresh` |
| `cards.rs` | `card_state` | `workspace_key`, `card_writes`, `pr_sends`, `delivery_verdicts`, `delivery_pump`, `asked_session` |
| `poll.rs` | `polling` | `titles`, `names`, `pruned`, `usage_totals`, `usage_card`, `sidebar_hidden`, `ticker`, `polled`, `polled_at`, `poll_every` |
| `files.rs` | `file_state` | `held_tabs` |
| `browser.rs` | `browser_state` | `shots_kept` |
| `windows.rs` | `window_state` | `handles`, `kept_bounds`, `open_at`, `recent`, `drop_preview`, `opening` |

These stay on `TerminalArea`; the users that keep them there:
- Most children: `service`, `windows`, `notice`, `dirs`, `context`, `views`, `subs`, `docs`, `diffs`, `graphs`, `files`.
- closing, poll and others: `unsaved`, `headers`, `headers_epoch`, `session_labels`, `running`.
- launch with closing, restoring or others: `browsers`, `cwd`, `numbers`, `starting`, `terminal_accounts`, `first_account`.
- poll with cards, ghosts or launch: `cards`, `sessions`, `attention`, `usage`, `digests`, `deliveries`, `detail_ticket`, `cards_open`, `cards_window`.
- Two children each: `browser_panels`, `notifications`, `idle`, `hidden`, `pane_bounds`.
- `pub(crate)`, used outside the folder: `claude_held`, `awake`, `closing`, `checking`, `quit_confirmed`, `looking_to_quit`.
- Already one feature's state: `restore`, `ghosts`. The parent's: `_quit`.

If a field in either table has a second existing user, leave it on `TerminalArea` and say so in the report.

## Interfaces
- Consumes: `real.py <checkout> [--file <old file>]` from SP-15
- Consumes: `check.sh [-p <crate>]... [--workspace] [--steps <step,...>] [--on auto|here|build] [-- <nextest args>...]` from SP-04
- Produces: `pub enum DocTarget`

`DocTarget` lives in `terminal_area/events.rs` after this; SP-28 uses it from there.

## Tests
No new tests: a split changes no behaviour (R-B7, passes before and after). Test bodies, assertions and baselines are unchanged.
- `an_ended_session_without_a_process_names_no_terminal_of_this_run`, unchanged.
- All `kiln-app` tests, the e2e ones included, pass (R-B7).
- Review (R-B1, R-B3): each child holds the items of its row; `new` hands over as in the cuts table.

## Steps
- [ ] Move the items as in "First commit"; no body changes. `check.sh -p kiln-app` passes. Commit `refactor(app): move terminal_area into child files`.
- [ ] Run `check.sh -p kiln-app` again on the clean commit.
- [ ] Make the cuts and `State` structs. `check.sh -p kiln-app` passes. Commit `refactor(app): hand terminal area new to features`.
- [ ] Run `python3 -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/real.py <your worktree> --file crates/app/src/terminal_area.rs`: every name from the first-commit table is listed in its file.
- [ ] `rtk wc -l crates/app/src/terminal_area.rs crates/app/src/terminal_area/{events,session_info,tabs,queries}.rs`: each is 800 or less.
- [ ] Last: the sub-plan's tests and the PLAN.md gates that cover them pass.
- [ ] Last of all, on the clean tree after the second commit: `check.sh` passes with the Linux screenshots compared, and the test names match (PLAN.md, "How a file is split", 3 to 5).

## Gate
Standard.

## Report
Standard.

## Out of scope
`closing.rs`, `ghosts.rs`, `keymap.rs`, `restoring.rs`, the other split files, any behaviour change, new comments, new tests.

## Stop and report when
Standard.
