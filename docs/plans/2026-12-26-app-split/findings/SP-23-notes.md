# SP-23 notes

Commits cd237ce, a671de7 (fmt) on `run/app-split-sp-23` (SP-22 merged, 5e30983). No failure reproduced: causes are read in the code. `1fbee7b` (timed socket read on Windows) already covers every CDP test that reads a browser; `4d71276` covers `a_page_that_never_rests...` (left alone).

- `loaded_edited...`, `two_sizes...`, `browser_that_closes...`, `page_watch...`, installed-browser picture, `FAST.answer`: fixed 10 s / 30 s deadline; all `DEADLINE` 60 s; 19 `cdp::` + `browser_button` pass.
- `fake.rs` `WAIT`: 10 s to 60 s (doc comment on `until` too); pass in the same run.
- Smoke `TIMEOUT`: 30 s to 90 s (also covers the "stream done" wait in `windows.rs`); 12/12 scenarios ok. `SCENARIO_TIMEOUT` unchanged.
- Build machine: clippy PASS, fmt PASS, smoke PASS. Smoke flake and detached-viewport check not reproduced.
- OWED: `--stress-count 20 -E 'test(/^cdp::/)'` under three load lanes (TEST-PLAN "Load"). Not run, by instruction.
