# SP-18 notes (branch run/app-split-sp-18: f8db2ee moves, db9651b hand-over)
- `workspace_key` and `polled_at` stay on `TerminalArea`: second users `notifications.rs` and `awake.rs`. So `new` calls `cards::State::default()`, and `workspace_key_of(&ws)` stays in the literal.
- State fields on `TerminalArea`: `info`, `tabs`, `launching`, `card_state`, `polling`, `file_state`, `browser_state`, `window_state`. Code in other sub-plans that reads a moved field needs that prefix.
- New in `tabs.rs`: `reopen_tabs(cx)`; new in `terminal_area.rs`: `quit(cx)`.
- Doc comments in `files.rs` and `poll.rs` that quote `self.held_tabs` / `self.polled` were fixed at landing.
- `real.py` exits 1 only because pairs exceed 80 (SP-30 decides that), not because of unplaced names.
