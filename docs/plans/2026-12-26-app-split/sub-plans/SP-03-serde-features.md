---
id: SP-03
title: Same `serde_json` features everywhere
kind: code
repo: kiln
model: haiku
depends_on: []
risk: none
status: done
---
## Goal
A crate checked alone builds `serde_json` with the same features as in the whole workspace (`preserve_order`, `raw_value`), and a test keeps it so.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/SPEC.md`, requirement R-E6.
- `crates/core/tests/deps.rs` (about 170 lines): follow how `Graph::read` runs cargo through the `CARGO` variable.

## Files
- Modify: `Cargo.toml:L22`
> serde_json = "1"

- Test: `crates/core/tests/deps.rs`

## Interfaces
None.

## Tests
- `serde_json_has_the_same_features_in_every_crate` (R-E6), a new test in `deps.rs`: for each workspace crate (take the names from `cargo metadata`, so a crate added later is covered) run `cargo tree --locked -p <crate> -e normal,dev,no-proc-macro --prefix none -f "{p} [{f}]"` from `env!("CARGO_MANIFEST_DIR")`. The command succeeds, and every line that starts with `serde_json v` has both `preserve_order` and `raw_value` in its bracketed feature list. Across all crates at least one such line is seen. The failure message names the crate and the line.
- Build dependencies and proc macros are left out on purpose: they are host tools, not shipped or tested code. With them, `kiln-app` also lists a host copy of `serde_json` with only `[default,std]` under a proc macro, so the test could never pass.
- The existing `dependency_direction` test stays unchanged and green: `kiln-hook` still has no `serde_json` outside dev dependencies.

## Steps
- [ ] Write the test. `cargo nextest run --locked -p kiln-core --test deps` fails on the new test with a crate that lacks a feature: today `core`, `cli` and `hook` do, and `kiln-app` does not.
- [ ] In the root `Cargo.toml`, change the `serde_json` entry quoted in Files to `serde_json = { version = "1", features = ["preserve_order", "raw_value"] }`.
- [ ] `cargo nextest run --locked -p kiln-core --test deps` passes. `Cargo.lock` is unchanged.
- [ ] Each alone passes: `cargo nextest run --locked -p kiln-core`, `-p kiln-cli`, `-p kiln-hook`.
- [ ] Last: the Format, Lint and Tests gates of `PLAN.md` pass. Commit locally: `fix(core): build serde_json with the same features in every crate`. No push.

## Gate
Standard.

## Report
Standard.

## Out of scope
Other dependencies and their features; any source file outside the test.

## Stop and report when
Standard. Also: the key order change breaks an existing assertion (name the test; do not edit it), or `--locked` asks for a new `Cargo.lock`.
