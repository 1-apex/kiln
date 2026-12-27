---
id: SP-13
title: Model crate with six modules
kind: code
repo: kiln
model: sonnet
depends_on: [SP-02, SP-03, SP-06]
risk: none
status: done
---
## Goal
A new crate `kiln-app-model` holds `tickets_model`, `status_bar_model`, `warnings_model`, `panel_sides`, `chips` and `diff_poll`, `app` uses them through a re-export, and tests enforce the crate rules.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/SPEC.md`: R-A2, R-A3, R-A4, R-A7.
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/tests/TEST-PLAN.md`: "Crate rules (SP-13)".
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/adrs/0030-app-model-crate-changes.md`.
- `crates/core/tests/deps.rs` (whole), `crates/core/tests/shape.rs` (from SP-04).

## Files
- Create: `crates/app-model/Cargo.toml`, `crates/app-model/src/lib.rs`, `docs/adr/0030-app-model-crate-changes.md`
- Modify: `Cargo.toml`, `Cargo.lock`, `crates/app/Cargo.toml`, `crates/app/src/main.rs`, `CLAUDE.md`, `docs/ARCHITECTURE.md`
- Move with `git mv`, from `crates/app/src/` to `crates/app-model/src/`: `tickets_model.rs`, `status_bar_model.rs`, `warnings_model.rs`, `panel_sides.rs`, `chips.rs`, `diff_poll.rs`
- Test: `crates/core/tests/deps.rs`, `crates/core/tests/shape.rs`

## Interfaces
- Consumes: `check.sh [-p <crate>]... [--workspace] [--steps <step,...>] [--on auto|here|build] [-- <nextest args>...]` from SP-04
- Produces: `fn app_model_problems(graph: &Graph) -> Vec<String>`
- Produces: `const MOVED: &[&str]`

Decisions:
- Root `Cargo.toml`: add `"crates/app-model"` to `members` and `kiln-app-model = { path = "crates/app-model" }` to `[workspace.dependencies]`.
- New manifest: package `kiln-app-model`; `version`, `edition`, `license`, `rust-version`, `publish` from the workspace, as in `crates/app/Cargo.toml`; `[lints] workspace = true`; dependencies `kiln-core.workspace = true`; dev-dependencies `serde_json.workspace = true` and `tempfile.workspace = true` (`diff_poll` tests use both).
- `crates/app/Cargo.toml`: add `kiln-app-model.workspace = true` under `[dependencies]`. The line must start with `kiln-`: `check.sh` finds dependents that way. Remove nothing.
- `lib.rs`: only the six `pub mod` lines.
- `main.rs`: delete the six `mod` lines; add one `use kiln_app_model::{chips, diff_poll, panel_sides, status_bar_model, tickets_model, warnings_model};`.
- No consumer file changes: every one says `crate::<module>`, which resolves to the re-export. Checked: no `super::` or `self::` path to these modules, no `impl` in `app` on their types, no `#[cfg(test)]` item outside their test modules.
- `diff_poll.rs` has one `pub(crate)` item, `record`, inside its test module. Nothing outside uses it: leave it.

## Tests
- `app_model_rules_catch_each_broken_edge` (`deps.rs`, R-A3): build `Graph` values by hand. `app_model_problems` returns exactly one problem for each of: `kiln-app-model` to `kiln-cli`; to `gpui`; to `wry`; to `tao` through another crate; `kiln-cli` to `kiln-app-model`; `kiln-core` to `kiln-app-model`. None for `kiln-app` to `kiln-app-model` to `kiln-core` (plus `kiln-app` to `kiln-core`). Each graph holds only the edges it needs, so no second rule fires.
- `dependency_direction` (R-A3): also asserts `app_model_problems(&g)` is empty. Problems are: a direct `kiln-` dependency of `kiln-app-model` other than `kiln-core`; `gpui*`, `wry` or `tao` in its closure; a `kiln-` package other than `kiln-app` that depends on it directly. In `binaries_depend_only_on_core_among_kiln_crates`, only `kiln-app` may also depend on `kiln-app-model`.
- `app_holds_none_of_the_moved_modules` (`shape.rs`, R-A2): `MOVED` lists the six names. For each, `crates/app/src/<name>.rs` and `crates/app/src/<name>/` do not exist, and no `.rs` file under `crates/app/src` has a `mod <name>;` line (with or without `pub` or `pub(crate)`).
- Test names unchanged (R-A4), per system: see Steps.

## Steps
- [ ] Before any change, on the commit the work starts from (clean tree), save the test names of both systems outside the repo: `bash .github/scripts/check.sh --workspace --steps list --on here`, then `--on build`. Keep only the test lines, then `awk '{print $NF}' | sed 's/.*:://' | sort` (never `sort -u`: duplicates count). Each list's line count equals nextest's `test-count` (same command with `-- --message-format json`).
- [ ] Write the three tests (with `app_model_problems` returning no problems). `cargo nextest run -p kiln-core --test deps --test shape`: the two new tests fail on their assertions.
- [ ] `git mv` the six files, create the crate, edit both manifests and `main.rs`, fill in `app_model_problems`.
- [ ] `cargo check --workspace` updates `Cargo.lock`; it passes with no warning.
- [ ] `bash .github/scripts/check.sh -p kiln-app-model` exits 0 (the crate builds alone).
- [ ] `bash .github/scripts/check.sh` exits 0. Commit locally (`--on build` refuses uncommitted changes, exit 1), then `bash .github/scripts/check.sh --on build --steps clippy,test` exits 0. After a failure, fix, amend the commit and run again. If clippy raises a public-API lint in the new library, make the smallest fix that keeps behaviour and call sites, such as adding `impl Default`; add no `allow`.
- [ ] With the work committed, save the names again, the same way, count check included. On each system the only differences are added lines: `app_holds_none_of_the_moved_modules`, `app_model_rules_catch_each_broken_edge`.
- [ ] Docs: copy the ADR file unchanged. `CLAUDE.md` "Crates and dependencies": add an `app-model` bullet (package `kiln-app-model`: pure models; `core` is its only Kiln dependency; never `gpui`, `wry` or `tao`; only `app` depends on it) and make the "Dependency direction" line agree. `docs/ARCHITECTURE.md`: a row in "## Crates", and move the six names from the "## app/src" list to a new "## app-model/src" list; fix any `app/src/<name>.rs` path to a moved file. `GLOSSARY.md` lists no crates: leave it. Amend the commit.
- [ ] Last: the sub-plan's tests and the PLAN.md gates that cover them pass.

## Gate
Standard.

## Report
Standard.

## Out of scope
The other five modules (SP-14). Any change inside a moved file's code or tests. `app`'s third-party dependencies.

## Stop and report when
Standard. Also: a moved file needs something from `app`; a test name is lost or changes.
