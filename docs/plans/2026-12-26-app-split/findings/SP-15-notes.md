# SP-15 notes
- Run: `python3 -I findings/replay/real.py <checkout> [--file <old file>]`; tests: `python3 -I findings/replay/test_real.py`.
- `c8ccd58` unchanged: `pairs 99`, exit 1. Unplaced there (edited, no longer defined): `app.rs` `drag_sidebar`, `end_sidebar_drag`; `cards_panel.rs` `drop_hidden_wide`, `toggle`.
- The planned-table stub without those four names still gives 80.
- `--file` joins a doubled name's paths with ", "; a file with no recorded edits exits 2.
- Changed after review: a bare `mod x;` is no longer a definition (rule 1 amended), else SP-17's `mod save;` and SP-27's `mod card_view;` would keep the moved `fn` in the parent. A missing or corrupt `shared-items.json` now exits 2, not 1 (which means over 80).
