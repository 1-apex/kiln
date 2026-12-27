---
id: SP-28
title: Three more modules, if the time halved
kind: code
repo: kiln
model: sonnet
depends_on: [SP-18, SP-19, SP-26]
risk: none
status: done
---
## Goal
If the model-edit time halved, `ticker_model`, `terminal_header` and `writes` live in `kiln-app-model`; if not, `docs/CI-SPEED.md` says they were not moved and why.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/SPEC.md`: R-A6.
- `docs/CI-SPEED.md`: the two timing rows and the verdict SP-26 wrote. Nothing else below is needed if it says "not halved".
- `crates/app/src/waiting.rs`: from `pub enum WaitingFor` to `impl TerminalArea`, and its test imports.
- `crates/app/src/session_bar.rs`: `enum Launch` and `impl Launch`.
- `crates/app/src/terminal_area/events.rs`: `DocTarget` (moved there by SP-18).
- `crates/app/src/writes.rs` (test module); the `use` lines of `ticker_model.rs` and `terminal_header.rs`, and the imports of the `ticker_model` tests.

## Files
If not halved:
- Modify: `docs/CI-SPEED.md`

If halved:
- Move with `git mv`, from `crates/app/src/` to `crates/app-model/src/`: `ticker_model.rs`, `terminal_header.rs`, `writes.rs`
- Modify: `crates/app/src/waiting.rs`, `crates/app/src/session_bar.rs`, `crates/app/src/terminal_area/events.rs`, `crates/app/src/main.rs`, `crates/app-model/src/lib.rs`, `crates/app-model/Cargo.toml`, `Cargo.lock`, `docs/ARCHITECTURE.md`
- Test: `crates/core/tests/shape.rs`

## Interfaces
- Consumes: `const MOVED: &[&str]` from SP-13

The condition: move only if the verdict is "after x 2 <= before" (both medians of five). Otherwise add one line under that verdict in `docs/CI-SPEED.md`: `ticker_model`, `terminal_header` and `writes` not moved, with the two medians. Then finish.

Cuts, when moving (each old path keeps working through a re-export, so no other consumer changes):
- `ticker_model`, cut 1: move `WaitingFor` with its `impl`, `resolve` (now `pub`) and `from_hooks`, doc comments included, from `waiting.rs` into `ticker_model.rs`. `waiting.rs` gets `pub use crate::ticker_model::WaitingFor;` and `use crate::ticker_model::resolve;`. `waiting_kind` and the `resolve` tests stay in `waiting.rs`; add test imports they lose.
- `ticker_model`, cut 2: move `enum Launch` and `impl Launch` there too; its method `name` becomes `pub`. `session_bar.rs` gets `pub use crate::ticker_model::Launch;`. `kind_of` stays.
- In the `ticker_model` tests only the paths change: drop `use crate::session_bar::Launch;`, and `crate::waiting::resolve(` becomes `resolve(`. The doc link to `crate::waiting` becomes plain `waiting`.
- `terminal_header`: move `enum DocTarget` with its doc comment and derive into `terminal_header.rs`; `events.rs` gets `pub use crate::terminal_header::DocTarget;`. `doc_target` stays in `events.rs`.
- `writes`: `app-model` gains the dependency `flume = "0.12"`. Its tests replace `gpui::block_on` with a small `block_on` in the test module, std only: pin the future, poll it, and park the thread until a waker (built on `std::task::Wake`) unparks it. No busy loop, no new crate. Test bodies otherwise stay.
- `lib.rs` gains three `pub mod` lines; `main.rs` drops three `mod` lines and imports the three in its `use kiln_app_model::{...}` line.

## Tests
- `app_holds_none_of_the_moved_modules` (`shape.rs`): add `ticker_model`, `terminal_header`, `writes` to `MOVED`; fails until they move.
- The `writes`, `ticker_model`, `terminal_header` and `waiting` tests pass with unchanged bodies.
- Test names unchanged on Windows and Linux, module paths aside.
- Not halved: no test; the check is the line in `docs/CI-SPEED.md`.

## Steps
- [ ] Read the verdict. Not halved: add the line, and stop here.
- [ ] On the commit the work starts from (clean tree), save both systems' test names outside the repo: `bash .github/scripts/check.sh --workspace --steps list --on here`, then `--on build`; keep the test lines, then `awk '{print $NF}' | sed 's/.*:://' | sort` (never `sort -u`: duplicates count). Each line count equals nextest's `test-count` (same command with `-- --message-format json`).
- [ ] Add the three names to `MOVED`; `cargo nextest run -p kiln-core --test shape` fails on that test.
- [ ] Make the `Launch`, `WaitingFor` and `DocTarget` cuts and the `block_on` change in place; `bash .github/scripts/check.sh -p kiln-app` exits 0.
- [ ] `git mv` the three files, edit `lib.rs`, the manifest and `main.rs`; `cargo check --workspace` passes with no warning.
- [ ] `bash .github/scripts/check.sh -p kiln-app-model` exits 0; `bash .github/scripts/check.sh` exits 0.
- [ ] Commit locally (`--on build` refuses uncommitted changes, exit 1), then `bash .github/scripts/check.sh --on build --steps clippy,test` exits 0. After a failure, fix, amend the commit and run again.
- [ ] With the work committed, save the names again, count check included: identical to before.
- [ ] `docs/ARCHITECTURE.md`: move the three names to the "app-model/src" list and fix paths to them. Amend the commit.
- [ ] Last: the sub-plan's tests and the PLAN.md gates that cover them pass.

## Gate
Standard.

## Report
Standard. Say first whether the modules moved, with the two medians.

## Out of scope
Any other module, the phone code included. Measuring again.

## Stop and report when
Standard. Also: `docs/CI-SPEED.md` has no verdict; a moved file needs a further item from `app`.
