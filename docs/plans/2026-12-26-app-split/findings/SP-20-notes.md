# SP-20 notes
- Branch `run/app-split-sp-20`: `b851d67` (move), `2f62256` (hand over). `phone/api.rs` now 364 lines; children `api/{reply,cards,ghosts,todos,results}.rs`, largest 458 with tests.
- Child tests use the helper as `super::super::tests::card`.
- `check.sh --workspace --steps list` prints the names to stdout: 2128 here, 2130 on the build machine, the same at `a66b5b3` and `2f62256`.
- A `phone/` path makes `check.sh` run both machines. Under load one full run took about 20 minutes, mostly the PC (`test` 733 s).
- Seen once: redirected `check.sh` output of a two-machine run ended with NUL padding and without the build machine's step lines (cause not checked).
