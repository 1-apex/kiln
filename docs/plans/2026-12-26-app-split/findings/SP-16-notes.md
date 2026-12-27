# SP-16 notes
- Commits on run/app-split-sp-16: d4d16ba (move), 2ded6aa (cuts, State).
- AppView now holds `panels: panels::State`, `side_panels: side_panels::State`, `terminal_subs: terminals::State`; reach their old fields through these.
- Lines: app.rs 446, panels.rs 661, settings_flow.rs 334, side_panels.rs 224, terminals.rs 106.
- `panels::slot` no longer has a caller in app.rs but is still `pub(super)`.
- At the unchanged start commit, `e2e::scroll::scrolling_up_shows_the_jump_button_and_the_bottom_hides_it` failed once under load ("timed out waiting for 200 lines"); it passed on the next run.
- real.py on app.rs exits 1 only because pairs exceed 80 (SP-30 decides that), not because of unplaced names; `drag_sidebar` and `end_sidebar_drag` are listed unplaced as they do not exist at a66b5b3.
