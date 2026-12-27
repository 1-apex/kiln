# SP-27 notes (run/app-split-sp-27: 93d435b move, a154479 cut)
- card_view is in `cards_model/card_view.rs`; the parent keeps 4 consts and the test helpers `at`, `card`, `rows`.
- `real.py --file crates/app/src/cards_model.rs`: pairs 79, exit 0.
- Test names before and after are the same: here 2139, build 2141.
- `[`card_view`]` and `[`primary_option`]` doc links in `view.rs` no longer resolve in `cargo doc` (3 warnings, no gate runs it).
- 93d435b on the PC: first run 6 `kiln-app` e2e timeouts while dirty; clean-tree run 684 passed.
