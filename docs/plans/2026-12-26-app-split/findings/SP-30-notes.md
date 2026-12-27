# SP-30 notes (branch run/app-split-sp-30, local only)
- `crates/core/tests/shape.rs`: limit 800; own limits, all in `terminal_area/`: cards.rs 876, ghosts.rs 1044, launch.rs 1082. A limit may only fall.
- `code_lines` also leaves out attribute lines between `#[cfg(test)]` and `mod`.
- Replay: 79 pairs, exit 0. Unplaced: app.rs `drag_sidebar`, `end_sidebar_drag`; cards_panel.rs `drop_hidden_wide`, `toggle`.
- `split_files_stay_small` lists tracked files only, so a new child counts once added to git.
