# App split plan

**Goal:** more parallel work, faster checks: a model crate, eight files split by feature, and one check script for two machines.
**Spec:** `SPEC.md`, the requirements a sub-plan names.
**Architecture:** Pure models move from `crates/app` into `crates/app-model`. The eight busiest files become small parents with a child per feature. `check.sh` works out what to check, takes a slot on the build machine or the PC, and lets CI go first.
**Tech stack:** Rust 1.100.1, GPUI 0.3.0, cargo-nextest 0.9.154, bash, PowerShell 5.1, GitHub Actions.
**Execution:** branch `run/2026-12-26-app-split` from the newest `origin/main` in the worktree `.claude/worktrees/run-app-split`; the main checkout stays as it is. This folder in the main checkout is the only live copy; SP-31 commits it to the run branch at the end. One worktree and one local commit per sub-plan (two for a file split), merged into the run branch; several small draft pull requests to `main`, one per batch, stacked where they depend on each other (decision 050), and only the owner merges. Pushes go in batches of the run branch's work, each on its own branch; the first, with what is already merged on the run branch and its draft pull request, before SP-07's live CI proof, which needs a CI run to look at.

## Design

- **Placement:** `crates/app-model` (package `kiln-app-model`, library `kiln_app_model`); child modules beside each split file; scripts in `.github/scripts`; shape tests in `crates/core/tests`.
- **Model:** types keep their names and owners. `main.rs` re-exports the moved modules, so `crate::cards_model` still resolves.
- **Data flow:** `check.sh` lists the changed files, maps them to crates, picks a machine, and runs `steps.sh` there. Settings come from one local file.
- **Concurrency:** a slot is held by a process: `flock` on Linux, a named mutex on Windows. The process that holds it owns the cargo processes, and they end with it.
- **Saving:** the scripts keep no state but logs. Timings and counts go into `docs/CI-SPEED.md`.
- **Test layers:** stand-ins on `PATH` for the scripts; made-up graphs for the crate rules; existing tests for the splits; full runs on the real machine for the limit.
- **Rejected:** rewriting the scripts in Rust as an `xtask` crate: it would have to be compiled before every check.

How a file is split (SP-16 to SP-20, SP-24, SP-25, SP-27):
1. First commit: move the items as the table in `findings/07-file-split.md` says. No body changes. Moved private methods become `pub(super)`; the old file re-exports moved items.
2. Second commit: cut the struct, `new`, `render` and dispatch functions. Fields that only one child file uses become that file's `State`, as `crates/app/src/settings_view.rs` does with `sections::retro::State::new`. Each part of `render` and each arm becomes one call. The order of calls, of widths and of early returns stays.
3. After each commit, on the clean tree, run `check.sh` again: only a committed change is compared with the Linux screenshots.
4. A doc comment that quotes a statement ("At `...`:") moves, with that sentence unchanged, to the function that now holds the statement.
5. Test names at the start commit and after the second are the same on both systems: `check.sh --workspace --steps list` with `--on here` and `--on build`, last `::` segment, `sort` without `-u`.

Documents (`docs/**`, `*.md` in the root, `LICENSE`) widen no check, in CI and in `check.sh` alike, unless a crate reads them (decision 040). `check.sh` still runs the shape tests; CI builds nothing.

## Gates

- Format: `cargo fmt --all --check`
- Lint: `cargo clippy --workspace --all-targets --locked -- -D warnings`
- Tests: `cargo nextest run --workspace --locked`
- Doctests: `cargo test --workspace --doc --locked`
- Script tests: `bash .github/scripts/tests/run.sh`
- From SP-04 on, builders, fixers and reviewers run `bash .github/scripts/check.sh`, which narrows the first three. The full set runs once per merge batch.

## Global Constraints

- `kiln-app-model` depends on `kiln-core` and no other Kiln crate, never on `gpui`, `wry` or `tao`; only `app` depends on it.
- Existing test bodies, assertions and baseline images stay unchanged; paths and imports may change.
- No retries, no weakened check.
- 800 lines without tests per split file and child.
- Shared pairs in the replay: 80 or fewer, from 143.
- Slots: 4 by default on each machine. CI job limit: 60 minutes.
- No tracked file outside `docs/plans/` names the build machine.
- Agents never switch off, change or work around the rules for `main`.
- No runner is paused; nothing is installed on the build machine.
- Nothing personal in source. No new code comments; existing ones may move.
- Only this plan's work and `local/card-minors` land until the plan is merged.

## File map

| Path | Responsibility | Sub-plans |
|---|---|---|
| `.github/scripts/check.sh` | what to check, and where | 04, 06, 07 |
| `.github/scripts/steps.sh`, `documents.sh` | runs the steps with cargo; what a document is | 04 |
| `.github/scripts/slot.sh`, `slot.ps1` | one slot on this machine | 05 |
| `.github/scripts/remote.sh`, `remote-lib.sh`, `remote-slot.sh`, `remote-run.sh` | one run on the build machine | 06 |
| `.github/scripts/bless.sh` | Linux baselines | 08 |
| `.github/scripts/merge-batch.sh` | the full set per batch | 09 |
| `.github/scripts/ci-result.sh`, `docs-only.sh`, `.github/workflows/ci.yml` | one CI result | 04, 10 |
| `.github/main-rules.json` | the rules for `main` | 11 |
| `.github/scripts/tests/` | script tests | 04 to 10 |
| `crates/core/tests/deps.rs`, `shape.rs` | crate rules; shape of the repo | 04, 13, 14, 30 |
| `crates/app-model/` | the moved models | 13, 14, 27, 28 |
| the eight files and their children | `findings/07-file-split.md` | 16 to 20, 24, 25, 27 |

## Sub-plans

Steps: decision 026.

| ID | Title | Kind | Model | Depends on |
|---|---|---|---|---|
| SP-01 | Step 1: rule for the shared places | docs | haiku | |
| SP-02 | Step 1: timing before any move | docs | sonnet | |
| SP-03 | Step 1: same `serde_json` features everywhere | code | haiku | |
| SP-04 | Step 1: check script narrows to the change | code | sonnet | SP-01 |
| SP-05 | Step 1: slots and local settings | code | sonnet | SP-04 |
| SP-06 | Step 1: runs on the build machine, with overflow | code | sonnet | SP-05 |
| SP-07 | Step 1: CI goes first | code | sonnet | SP-06 |
| SP-08 | Step 1: Linux baselines by a tracked script | code | sonnet | SP-06 |
| SP-09 | Step 1: full set once per merge batch | code | sonnet | SP-07 |
| SP-10 | Step 1: one CI result | code | sonnet | SP-07 |
| SP-11 | Step 1: rules for `main` | config | sonnet | SP-10 |
| SP-12 | Step 2: finish and land `local/card-minors` | code | sonnet | SP-06 |
| SP-13 | Step 2: model crate with six modules | code | sonnet | SP-02, SP-03, SP-06 |
| SP-14 | Step 2: the other five modules | code | sonnet | SP-13 |
| SP-15 | Step 2: replay reads the real files | code | sonnet | |
| SP-16 | Step 2: split `app` | code | sonnet | SP-01, SP-06, SP-15 |
| SP-17 | Step 2: split `settings_view` | code | sonnet | SP-01, SP-06, SP-15 |
| SP-18 | Step 2: split `terminal_area` | code | sonnet | SP-01, SP-06, SP-15 |
| SP-19 | Step 2: split `ticker` | code | sonnet | SP-01, SP-06, SP-15 |
| SP-20 | Step 2: split `phone/api` | code | sonnet | SP-01, SP-06, SP-15 |
| SP-21 | Step 2: e2e tests that fail under load | code | sonnet | SP-06 |
| SP-22 | Step 2: phone server tests that fail under load | code | sonnet | SP-06, SP-21 |
| SP-23 | Step 2: CDP and smoke deadlines | code | sonnet | SP-06, SP-22 |
| SP-24 | Step 3: split `cards_panel` | code | sonnet | SP-12, SP-15 |
| SP-25 | Step 3: split `sidebar` | code | sonnet | SP-12, SP-15 |
| SP-26 | Step 3: timing after the batch | docs | sonnet | SP-14 |
| SP-27 | Step 3: split `cards_model` | code | sonnet | SP-15, SP-26 |
| SP-28 | Step 3: three more modules, if the time halved | code | sonnet | SP-18, SP-19, SP-26 |
| SP-29 | Step 3: higher limit on the build machine | config | sonnet | SP-07, SP-09, SP-21, SP-22, SP-23 |
| SP-30 | Step 3: growth test and replay result | code | sonnet | SP-16, SP-17, SP-18, SP-19, SP-20, SP-24, SP-25, SP-27, SP-28 |
| SP-31 | Step 4: counts of this run | docs | sonnet | SP-30 |

SP-11 and SP-13 edit different sections of `CLAUDE.md`. SP-04, 05, 06, 13, 14 and 28 pass the file guide by small wiring files.

For each batch's pull request: reviews clean and every job but `ci result` green (it is red on a draft), mark it ready, wait for `ci result` on that run. After the last batch's, stop. The owner sends the rules for `main` (SP-11, decision 039) and merges.

SP-02 and SP-26 run alone on the PC. Splits pass the size guide: moves decide nothing.

## Interfaces

```
check.sh [-p <crate>]... [--workspace] [--steps <step,...>] [--on auto|here|build] [-- <nextest args>...]
steps.sh <workspace|crate,...> <step,...> [-- <nextest args>...]
slot.sh <count> <command> [<arg>...]
remote.sh <workspace|crate,...> <step,...> [-- <nextest args>...]
remote_session <script file> [<arg>...]
in_slot <count> <lane> <command> [<arg>...]
busy_runners <runner name>...
document_kind <path>
docs-only.sh <base commit>
ci-result.sh
tests/run.sh [<test name>...]
KILN_CHECK_SETTINGS
KILN_BUILD_HOST
KILN_BUILD_SLOTS
KILN_PC_SLOTS
KILN_BUILD_RUNNERS
KILN_PC_RUNNERS
real.py <checkout> [--file <old file>]
fn names_a_machine(line: &str) -> bool
fn documents_read(file: &str, source: &str) -> Vec<String>
fn app_model_problems(graph: &Graph) -> Vec<String>
const MOVED: &[&str]
fn code_lines(source: &str) -> usize
fn too_long(files: &[(String, usize)], limits: &[(&str, usize)]) -> Vec<String>
```

What they mean:

```
steps          fmt, clippy, test, doctest, smoke, list; default fmt,clippy,test; all but fmt use --locked
-p             exactly these crates, for a targeted rerun; without it check.sh works them out
check.sh       exit 0 passed, 1 a step failed or no machine allowed, 2 usage
steps.sh       exit 0 or 1, never another code; 2 usage; smoke only on Linux
slot.sh        exit 75 at once when all <count> slots are taken; else the command's own code
remote.sh      exit 75 all slots taken; 76 not reached, or failed before cargo; else steps.sh's code
remote_session function in remote-lib.sh, sourced by remote.sh and bless.sh: sends remote-slot.sh and the script
               over stdin with a heartbeat; returns the script's code, 76 when not reached
in_slot        function in remote-slot.sh, runs on the build machine: lane lock, slot, private /tmp; 75 when full
busy_runners   function in check.sh; prints the busy ones; prints nothing when GitHub does not answer in 15 s
document_kind  function in documents.sh, sourced by check.sh and docs-only.sh; prints document, other,
               or "crate <folder>" for a document that a crate reads
docs-only.sh   prints true or false for the change since <base commit>
ci-result.sh   reads DRAFT, DOCS_ONLY and RESULTS ("lint=success test=success ..."); exit 0 green, 1 red
settings file  bash, sourced; default ~/.config/kiln-dev/check.env; names of runners separated by spaces
               no KILN_BUILD_HOST: PC only; an empty runner list never waits
real.py        in findings/replay/; prints the pairs, the names it cannot place; exit 1 over 80
```
