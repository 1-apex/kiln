---
id: SP-04
title: Check script narrows to the change
kind: code
repo: kiln
model: sonnet
depends_on: [SP-01]
risk: parsing
status: done
---
## Goal
`check.sh` with no arguments checks exactly the crates the change can affect, plus the repo's shape tests, on this machine.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/PLAN.md`: "Design", "Gates", "Global Constraints", "Interfaces".
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/SPEC.md`: R-E1, R-C4.
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/tests/TEST-PLAN.md`: the text under the first table, "narrowing", "Machine names".
- `.github/scripts/check.sh`; `crates/core/tests/deps.rs` (test style).
- `C:/Development/kiln/.claude/worktrees/remote-check.sh`: only `report()`.
- `.github/workflows/ci.yml`: the `lint` job only. `docs/phases/README.md`: "## Agent loop".

## Files
- Modify: `.github/scripts/check.sh` (full rewrite; the old `check.sh <package>` form goes), `.github/workflows/ci.yml`, `docs/phases/README.md`
- Create: `.github/scripts/documents.sh`, `.github/scripts/steps.sh`, `.github/scripts/tests/run.sh`
- Test: `.github/scripts/tests/narrowing.sh`, `crates/core/tests/shape.rs`

## Interfaces
- Produces: `check.sh [-p <crate>]... [--workspace] [--steps <step,...>] [--on auto|here|build] [-- <nextest args>...]`
- Produces: `steps.sh <workspace|crate,...> <step,...> [-- <nextest args>...]`
- Produces: `tests/run.sh [<test name>...]`
- Produces: `fn names_a_machine(line: &str) -> bool`
- Produces: `document_kind <path>`
- Produces: `fn documents_read(file: &str, source: &str) -> Vec<String>`

Decisions (bash with `set -u`, for Git Bash and Linux):
- Steps: `fmt, clippy, test, doctest, smoke, list`; default `fmt,clippy,test`. Unknown: exit 2.
- `check.sh`: exit 0 passed, 1 a step failed, 2 usage. It works in `git rev-parse --show-toplevel` and calls `steps.sh` beside itself. `--on` is accepted and has no effect yet (SP-06).
- `-p` (repeatable) takes exactly those package names; `--workspace` the workspace; neither: narrow.
- Narrowing: base = `git merge-base HEAD origin/main`. Changed = `git diff --name-only --no-renames <base>` plus `git ls-files --others --exclude-standard`. Paths that `document_kind` calls `document` drop out; `crate <folder>` counts as a file of that crate. `crates/<dir>/**` except `crates/<dir>/Cargo.toml` maps to that crate's package (`kiln-<dir>`). Anything else, a missing base, or a folder without `Cargo.toml`: workspace.
- Dependents: from the `kiln-*` dependency lines of every `crates/*/Cargo.toml` (dev-dependencies count), add dependents until nothing is added. If the result is every crate, use the workspace.
- `documents.sh`, sourced by `check.sh` (and `docs-only.sh`, SP-10), is the one rule for documents: `docs/**`, `*.md` in the root, `LICENSE`. Its `READ_BY_CRATES='…'` holds one `<path> <crate folder>` line per exception; empty today (no crate reads one). `document_kind` prints `document`, `other` or `crate <folder>`.
- No crate left (documents only): the crate argument of `steps.sh` is `none` (PowerShell would later drop an empty one).
- `steps.sh`: exit 0 or 1 only, 2 usage. All asked steps run. `KILN_CARGO` (may hold several words) replaces `cargo`. It passes `--locked` to every step but fmt.

| Step | `workspace` | crate list |
|---|---|---|
| fmt | `fmt --all --check` | `fmt -p a -p b --check` |
| clippy | `clippy --workspace --all-targets --locked -- -D warnings` | `-p` per crate |
| test | `nextest run --workspace --locked` | `nextest run -p … --locked`, then the shape run |
| doctest | `test --workspace --doc --locked` | `-p` per crate that has `src/lib.rs`; none: skip |
| smoke | build the workspace, then the app with `--smoke` | only if the list has `kiln-app` |
| list | `nextest list --workspace --locked` | `-p` per crate; print the whole output |

- Shape run: `nextest run --locked -p kiln-core --test deps --test shape`, only when the list lacks `kiln-core` (workspace and core include it). With `none` it is the only thing that runs. It has its own `shape.log` and `== shape` line; the test step fails if either run fails, so a main FAIL is never hidden.
- Nextest arguments after `--` go to the main test run only, never the shape run. No `--no-tests=pass`: a filter that matches nothing fails.
- Before `test`: `rm -rf target/e2e`. Smoke: Linux only (elsewhere it fails and says so); `cargo build --workspace --locked`; `rm -rf target/smoke`; `KILN_CONFIG_DIR` and `KILN_DATA_DIR` under `target/smoke`, `RUST_LOG=info`; `xvfb-run -n "$KILN_DISPLAY"` (`-a` when unset) `-s "-screen 0 1280x1024x24" cargo run -p kiln-app --locked -- --smoke`.
- Each step writes its output to `target/check/<step>.log` and prints `== <step> PASS|FAIL exit=<code> secs=<n> log=<path>`, then the lines the `report` function of `C:/Development/kiln/.claude/worktrees/remote-check.sh` prints (port it; never commit that file).

- `tests/run.sh`: runs every `tests/*.sh` but itself (or the named ones, without `.sh`); each case prints `ok <file> <case>` or `FAIL <file> <case>: <what>`; exit 1 on any FAIL or non-zero file. It exports `KILN_CHECK_SETTINGS` to a missing path and clears `KILN_CARGO` and `KILN_BUILD_HOST`.

## Tests
- `.github/scripts/tests/narrowing.sh`: each case is a throwaway git repo with the five or six crate folders and an `origin/main` ref; a stand-in `cargo` first on `PATH` logs its arguments. Commit with `git -c user.name=… -c user.email=…`. Run the real `check.sh` with the throwaway repo as cwd. (R-E1)

- Cases 1 to 11: the table in TEST-PLAN "narrowing", exactly. Case 12: `docs/x.md` changed, listed as `docs/x.md cli` (in a copy of the scripts): `kiln-cli` plus shape tests.

- `shape.rs`, `no_tracked_file_names_the_build_machine`: over tracked files outside `docs/plans/` and `vendor/`; no line satisfies `names_a_machine`. It skips `shape.rs` and `crates/core/src/retro/tests.rs` (made-up commands). (R-C4)
- `shape.rs`, `a_fixed_machine_name_is_found`: the true and false lines of TEST-PLAN "Machine names", exactly.
- Rule: `ssh` or `scp` as a whole lower-case word followed by space; skip options (`-o`, `-i`, `-p`, `-l`, `-F` take a value); a name starts with a letter after an optional quote (so `$`, `<`, digits are not names). `ssh`: the next word. `scp`: any later word of the form `name:…` with two or more characters. `HOST=` and `KILN_BUILD_HOST=`: a name right after `=`.
- `shape.rs`, `documents_read_by_crates_are_listed`: in tracked `crates/**/*.rs` (`build.rs` included, `shape.rs` not), `documents_read` takes string literals containing `../`, resolves each against the file's folder and the crate's folder, and returns the documents hit. Each must be in `READ_BY_CRATES`. `file` is repo-relative. Values:

| File | Literal | Gives |
|---|---|---|
| `crates/cli/src/main.rs` | `include_str!("../../../docs/UI.md")` | `["docs/UI.md"]` |
| `crates/core/tests/a.rs` | `.join("../../GLOSSARY.md")` | `["GLOSSARY.md"]` |
| `crates/core/src/ghost/mod.rs` | `include_str!("../../kit/skills/ghost/SKILL.md")` | none |
| any | `"../../o.png"` | none |

## Steps
- [ ] Write `narrowing.sh`, `run.sh` and `shape.rs`; `bash .github/scripts/tests/run.sh` shows FAIL lines.
- [ ] Write `steps.sh` and `check.sh`; every narrowing case prints `ok`.
- [ ] `cargo nextest run --locked -p kiln-core --test shape` passes. A hit in another tracked file: reword that line, or report it.
- [ ] In the `lint` job add a step `script tests`, `if: runner.os != 'macOS'`, `shell: bash`, `run: bash .github/scripts/tests/run.sh`.
- [ ] In `docs/phases/README.md` "Agent loop", replace the "Targeted checks" and "Checks by role" lines: builder, fixer and reviewer run `bash .github/scripts/check.sh` (`-p <crate>` for a targeted rerun, `-- <nextest args>` to filter); the full set runs once per merge batch.
- [ ] Last: `bash .github/scripts/tests/run.sh` and `bash .github/scripts/check.sh --workspace` pass.

## Gate
Standard.

## Report
Standard.

## Out of scope
Slots, the build machine, `merge-batch.sh`.

## Stop and report when
Standard.
