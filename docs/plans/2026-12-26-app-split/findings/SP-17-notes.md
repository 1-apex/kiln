# SP-17 notes
- Commits on `run/app-split-sp-17`: `6a439c2` (move), `7813052` (cuts and `State`).
- PC load failures, one per run, each a different test: `e2e::scroll::a_wheel_passes_the_jump_button_and_a_press_does_not` (start commit), `e2e::closing::a_pane_names_all_and_the_question_goes_when_the_work_ends` (after the move). The last full run passed on both.
- One `scp` to the build machine failed (`write remote ... Failure`); `check.sh` then used the PC only, so no Linux screenshots that run.
- `real.py --file` lists only the names with recorded edits (5 here) and exits 1 at 98 pairs, only because pairs exceed 80 (SP-30 decides that), not because of unplaced names.
- Moving fields into `State`: a `view.field` chain that rustfmt splits over two lines is missed by a one-line search.
