# SP-24 notes

- Branch `run/app-split-sp-24`: 53df749 (move), f5ed470 (hand over). Largest child `list.rs`, 512 lines; parent 345.
- `State` structs: `panel_view`, `export`, `pr_actions`, `drafts`, `list`; no listed field had to stay on `CardsPanel`.
- `list::render_rows` has `#[allow(clippy::too_many_arguments)]`, as `result.rs` does.
- Replay with `--file cards_panel.rs`: pairs 95, exit 1 (only because pairs exceed 80, not because of unplaced names); `drop_hidden_wide` and `toggle` unplaced, as SP-15 notes.
- First commit, this PC: `e2e::live_card::the_card_follows_a_session_and_a_shell_has_none` timed out at 90 s ("the permission" took 67 s), passed on the build machine; not rerun. Both passed after the second commit.
- `check.sh --steps list` here and build, `7d1b332` against f5ed470: same test names (2138 and 2140 lines).
