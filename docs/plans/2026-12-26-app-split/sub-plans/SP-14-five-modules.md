---
id: SP-14
title: The other five modules
kind: code
repo: kiln
model: sonnet
depends_on: [SP-13]
risk: none
status: done
---
## Goal
`result_view`, `cards_model`, `ghosts_model`, `console` and `wide_view` live in `kiln-app-model`, and `app` behaves as before on all three systems.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/SPEC.md`: R-A2, R-A4.
- `crates/app-model/Cargo.toml`, `crates/app-model/src/lib.rs` (from SP-13).
- `crates/app/src/console.rs` (whole).
- In `crates/app/Cargo.toml`, the two `[target.'cfg(windows)'...]` blocks; in `crates/app/src/main.rs`, the `mod` lines and each `console::` use.

## Files
- Modify: `crates/app-model/Cargo.toml`, `crates/app-model/src/lib.rs`, `crates/app/Cargo.toml`, `crates/app/src/main.rs`, `Cargo.lock`, `docs/ARCHITECTURE.md`
- Move with `git mv`, from `crates/app/src/` to `crates/app-model/src/`: `result_view.rs`, `cards_model.rs`, `ghosts_model.rs`, `console.rs`, `wide_view.rs`
- Test: `crates/core/tests/shape.rs`

## Interfaces
- Consumes: `const MOVED: &[&str]` from SP-13

Decisions:
- `app-model` dependencies gain `serde_json.workspace = true` (`ghosts_model`); drop it from its dev-dependencies.
- `app-model` gains `[target.'cfg(windows)'.dependencies]` `windows-sys = { version = "0.61", features = [...] }` with `Win32_System_Console`, `Win32_UI_Shell` and `Win32_UI_WindowsAndMessaging`: `console.rs` calls into all three.
- From `app`'s `windows-sys` features remove `Win32_System_Console` and `Win32_UI_Shell` only, after a search shows `console.rs` was their one user. Keep `Win32_UI_WindowsAndMessaging` (`src/bin/kiln-launcher.rs`) and the rest. Fix the manifest comment that names `console`. Remove no other dependency unless a search of `crates/app` finds no other use.
- Unsafe allowance: the `#[allow(unsafe_code)]` lines in `console.rs` move with the file; the crate keeps the workspace lint `unsafe_code = "deny"`. No crate-wide allow.
- `lib.rs`: `console` is declared as `#[cfg_attr(not(windows), allow(dead_code))] pub mod console;`, the attribute it has today in `main.rs` (`should_relaunch` is unused off Windows). The other four are plain `pub mod`.
- `main.rs`: delete the five `mod` lines and console's attribute. Add `result_view`, `cards_model`, `ghosts_model`, `wide_view` to the `use kiln_app_model::{...}` line. Import console separately as `#[cfg(windows)] use kiln_app_model::console;`: every `console::` call is inside `cfg(windows)`, so an unconditional import fails clippy on Linux and macOS.
- No consumer file changes: every one says `crate::<module>`, including `cards_model`'s own `use crate::result_view::...`, which now resolves inside `app-model`. No `impl` in `app` on their types and no `pub(crate)` item in the five files.

## Tests
- `app_holds_none_of_the_moved_modules` (`shape.rs`, R-A2): add the five names to `MOVED`, eleven in all. It fails until they move.
- `bash .github/scripts/check.sh -p kiln-app-model` exits 0 (R-A2).
- Test names unchanged (R-A4), on Windows and Linux: see Steps.

## Steps
- [ ] Before any change, on the commit the work starts from (clean tree), save both systems' test names outside the repo: `bash .github/scripts/check.sh --workspace --steps list --on here`, then `--on build`; keep only the test lines, then `awk '{print $NF}' | sed 's/.*:://' | sort` (never `sort -u`: duplicates count). Each line count equals nextest's `test-count` (same command with `-- --message-format json`).
- [ ] Add the five names to `MOVED`; `cargo nextest run -p kiln-core --test shape` fails on `app_holds_none_of_the_moved_modules`.
- [ ] `git mv` the five files and make the edits above. `cargo check --workspace` passes with no warning and updates `Cargo.lock`.
- [ ] `bash .github/scripts/check.sh -p kiln-app-model` exits 0.
- [ ] `bash .github/scripts/check.sh` exits 0. Commit locally (`--on build` refuses uncommitted changes, exit 1), then `bash .github/scripts/check.sh --on build --steps clippy,test` exits 0 (this covers the non-Windows `cfg` paths). After a failure, fix, amend the commit and run again. Fix a new public-API clippy lint with the smallest change that keeps behaviour; add no `allow`.
- [ ] With the work committed, save the names again, count check included: both lists are identical to the ones before.
- [ ] `docs/ARCHITECTURE.md`: move the five names to the "app-model/src" list and change each `app/src/<name>.rs` path of a moved file to `app-model/src/<name>.rs`. Amend the commit.
- [ ] Last: the sub-plan's tests and the PLAN.md gates that cover them pass.

## Gate
Standard.

## Report
Standard.

## Out of scope
Splitting `cards_model.rs` (SP-27). Moving any other module. Any change inside a moved file's code or tests.

## Stop and report when
Standard. Also: a moved file needs something from `app`; a test name is lost or changes.
