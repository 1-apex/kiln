# SP-13 notes
- Commit `70e0c8a` on `run/app-split-sp-13`; not merged. SP-14 adds its names to `MOVED` (`shape.rs`) and its `pub mod` lines to `app-model/src/lib.rs`.
- Open: `check.sh --on build --steps clippy,test` has not passed. Run 1: clippy ok, test red (2 failed, 755 of 2132 ran; one name shown: `kiln-cli` `ghost::tests::start_beside_a_director_of_another_workspace_says_so`). Run 2 (`--no-fail-fast`): bundle upload failed (`scp ... Failure`), nothing ran.
- PC on the same code: `check.sh` green, 2130 passed, 5 skipped; doctest green. Names: only the 2 new tests added, on both systems.
- `steps.sh` passes nextest args to `test` only, not `list`: `list -- --message-format json` prints no JSON. Count with `cargo nextest list` in a slot, or the test run's summary.
- The human list leaves out ignored tests: its line count is `test-count` minus ignored (Windows before: 2128 = 2133 - 5).
- New worktree: a first `list` took about 3 min on the build machine and 2 min on the PC.
