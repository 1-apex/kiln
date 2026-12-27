# SP-14 notes
- Commit `4328e52` on `run/app-split-sp-14`; not merged. `MOVED` (`shape.rs`) has eleven names.
- Open: `check.sh` on the PC is red: 16 `kiln-core::ghost_pr` tests timed out at about 90 s (2122 of 2138 passed). Not rerun. `check.sh --on build --steps clippy,test` passed all 2140, those included.
- `app-model` now has `serde_json` and, on Windows, `windows-sys`; `cards_model.rs` (SP-27) is at `crates/app-model/src/`.
- Test names before and after are identical: 2138 on Windows, 2140 on Linux.
