# SP-02 notes (2026-12-26, commit c8ccd58, Windows 10, 16 threads)
- Raw seconds, const 2..6: 11.734, 11.646, 11.601, 11.582, 11.515. Median 11.601; SP-26 gate: after <= 5.800 (after x 2 <= 11.601).
- No run thrown away: no busy runner and no cargo/rustc before or after any of the five.
- Method: `export CARGO_BUILD_JOBS=4 NEXTEST_TEST_THREADS=4`; `nice -n 10 cargo nextest run --locked -p kiln-app cards_model` (BelowNormal), `date +%s.%N` around it; not through rtk.
- Edit: `#[allow(dead_code)]` + `const TIMING: u32 = N;` after the last top `use` in cards_model.rs; 1 untimed run first; removed afterwards.
- cargo "Finished" per run: 9.92, 9.83, 9.82, 9.73, 9.70 s; tests 31 passed, 645 skipped.
- Warm full run before: 2121 passed, 5 skipped.
