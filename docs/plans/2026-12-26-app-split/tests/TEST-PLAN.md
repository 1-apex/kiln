# Test plan

| Requirement (R- id) | Verify | Test name | Red | Sub-plan |
|---|---|---|---|---|
| R-A1 | review | five times and their median in `docs/CI-SPEED.md` | fails | SP-02 |
| R-A2 | test | `app_holds_none_of_the_moved_modules`; `check.sh -p kiln-app-model` | fails | SP-13, SP-14 |
| R-A3 | test | `app_model_rules_catch_each_broken_edge`, `dependency_direction` | fails | SP-13 |
| R-A4 | test | test names before and after are the same, per system | passes | SP-13, SP-14, SP-31 |
| R-A5 | review | second row beside R-A1's | fails | SP-26 |
| R-A6 | review | moved, or the median that says why not | fails | SP-28 |
| R-A7 | review | ADR-0030 and both crate lists | fails | SP-13 |
| R-B1 | review | each child file holds the items of its table row | fails | SP-16, SP-17, SP-18, SP-19, SP-20, SP-24, SP-25, SP-27 |
| R-B2 | test | `real.py` prints 80 or fewer | fails | SP-15, SP-30 |
| R-B3 | review | struct, `new`, `render` and dispatch only hand over | fails | SP-16, SP-17, SP-18, SP-19, SP-20, SP-24, SP-25 |
| R-B4 | review | the "Free for all" list | fails | SP-01 |
| R-B5 | review | SP-27 depends on SP-14 through SP-26 | passes | SP-27 |
| R-B6 | review | SP-24 and SP-25 depend on SP-12 | passes | SP-12 |
| R-B7 | test | all existing tests, unchanged | passes | SP-16, SP-17, SP-18, SP-19, SP-20, SP-24, SP-25, SP-27 |
| R-B8 | test | `code_lines_leaves_out_test_blocks`, `one_line_over_the_limit_fails`, `split_files_stay_small` | fails | SP-30 |
| R-C1 | review | cause and fix per test, in the notes of each sub-plan | fails | SP-21, SP-22, SP-23 |
| R-C2 | test | that many full runs at once pass, three times | fails | SP-29 |
| R-C3 | test | `overflow` cases 1 to 9 | fails | SP-06 |
| R-C4 | test | `no_tracked_file_names_the_build_machine`, `a_fixed_machine_name_is_found` | fails | SP-04, SP-06, SP-08 |
| R-C5 | test | `ci-first` cases 1 to 6 | fails | SP-07 |
| R-C6 | test | `slots` cases 1 to 5 | fails | SP-05, SP-06 |
| R-C7 | review | `ci.yml` routing and the rule in `docs/phases/README.md` | fails | SP-07 |
| R-D1 | review | the run branch holds only this plan's merges | passes | SP-31 |
| R-D2 | review | steps in the order of `PLAN.md` | passes | SP-31 |
| R-E1 | test | `narrowing` cases 1 to 12, `documents_read_by_crates_are_listed` | fails | SP-04 |
| R-E2 | test | `merge-batch` cases 1 to 5 | fails | SP-09 |
| R-E4 | review | counts beside 114 and 61% | fails | SP-31 |
| R-E5 | owner check | a red or missing result cannot be merged; no one may bypass | fails | SP-11 |
| R-E6 | test | `serde_json_has_the_same_features_in_every_crate` | fails | SP-03 |
| R-E7 | test | `ci-result` cases 1 to 10, `docs-only` cases 1 to 5 | fails | SP-10 |
| R-E8 | review | the line in `CLAUDE.md` | fails | SP-11 |

Script tests are bash files in `.github/scripts/tests/`, one per name above, with stand-ins first on `PATH`. Each case is one line of output: `ok <file> <case>` or `FAIL <file> <case>: <what>`.

## Values

### narrowing (SP-04)

Each case is a throwaway git repo with the five or six crate folders and an `origin/main` ref; the stand-in cargo logs its arguments.

| Case | Change | Crates checked | Shape tests |
|---|---|---|---|
| 1 | `crates/cli/src/main.rs`, committed | `kiln-cli` | yes |
| 2 | the same, not committed | `kiln-cli` | yes |
| 3 | new untracked `crates/cli/src/new.rs` | `kiln-cli` | yes |
| 4 | `crates/core/src/lib.rs` | all, by `--workspace` | within |
| 5 | `crates/app-model/src/lib.rs` | `kiln-app-model`, `kiln-app` | yes |
| 6 | `vendor/x.js` | `--workspace` | within |
| 7 | `Cargo.lock` | `--workspace` | within |
| 8 | `crates/cli/Cargo.toml` | `--workspace` | within |
| 9 | no `origin/main` | `--workspace` | within |
| 10 | `docs/UI.md` only | none | yes |
| 11 | case 1, clippy fails | `kiln-cli`; test still runs; exit 1 | yes |
| 12 | `docs/x.md`, listed as `docs/x.md cli` in `READ_BY_CRATES` | `kiln-cli` | yes |

Shape tests: `nextest run --locked -p kiln-core --test deps --test shape`.

### slots (SP-05)

| Case | Setting | Expected |
|---|---|---|
| 1 | `KILN_PC_SLOTS=1`, one held | second run: exit 75 |
| 2 | `KILN_PC_SLOTS=2`, one held | second run: exit 0 |
| 3 | command exits 3 | exit 3, slot free |
| 4 | holder killed | its command is gone within 15 s, slot free |
| 5 | no settings file | 4 slots, PC only |

### overflow (SP-06)

Stand-in `remote.sh` result, PC state, then expected.

| Case | Build machine | PC | Expected |
|---|---|---|---|
| 1 | free | free | runs there, not here |
| 2 | 75 | free | runs here |
| 3 | `ssh` exits 255 | free | runs here, says why |
| 4 | fails before cargo (76) | free | runs here, says why |
| 5 | not set | free | runs here |
| 6 | 75 twice, then free | full | waits, names both, then runs there |
| 7 | cargo fails (1) | free | exit 1, one run only |
| 8 | committed `cfg(windows)` file; then the same uncommitted | free | both machines; then the PC only |
| 9 | connection lost after `kiln: cargo-start` | free | exit 1, says not checked, no run here |

### ci-first (SP-07)

| Case | GitHub's answer | Expected |
|---|---|---|
| 1 | build runner busy | runs here |
| 2 | PC runner busy, build slots taken | waits, says CI |
| 3 | both busy, then idle | waits, then runs on the build machine |
| 4 | `gh` fails | runs at once |
| 5 | busy, runner lists empty | runs at once |
| 6 | a runner of another machine busy | runs at once |

### merge-batch (SP-09)

| Case | Situation | Result line |
|---|---|---|
| 1 | all steps pass on the build machine | `Result: green` |
| 2 | doctest fails | `Result: FAILED` |
| 3 | smoke fails | `Result: FAILED` |
| 4 | no `KILN_BUILD_HOST` | `Result: FAILED`, says no Linux machine |
| 5 | merge conflict | `Result: FAILED`, no check runs |

### ci-result and docs-only (SP-10)

| Case | DRAFT | DOCS_ONLY | RESULTS | Exit |
|---|---|---|---|---|
| 1 | false | false | all success | 0 |
| 2 | false | false | one failure | 1 |
| 3 | false | false | one cancelled | 1 |
| 4 | false | false | one skipped | 1 |
| 5 | true | false | all success | 1 |
| 6 | false | true | changes success, rest skipped | 0 |
| 7 | false | true | one failure, rest skipped | 1 |
| 8 | false | empty | changes failure, rest skipped | 1 |
| 9 | true | true | changes success, rest skipped | 1 |
| 10 | empty (started by hand) | false | all success | 0 |

docs-only: `docs/a.md` true; `README.md` true; `docs/a.md` with `crates/cli/src/main.rs` false; `crates/core/kit/skills/ghost/SKILL.md` false; `docs/x.md` listed in `READ_BY_CRATES` false.

### Machine names (SP-04)

`names_a_machine` is true for `ssh buildbox 'ls'`, `scp -q a.sh buildbox:`, `ssh -t buildbox "x"`, `KILN_BUILD_HOST=buildbox`, `HOST=buildbox`. False for `ssh -t $box "x"`, `ssh "$HOST"`, `scp a.sh "${box}:"`, `KILN_BUILD_HOST=`, `Network and SSH hardening`, `ssh <host>`. Names in the files of `.github/scripts/tests/` come from variables.

### Documents read by crates (SP-04)

| File | In its source | `documents_read` |
|---|---|---|
| `crates/cli/src/main.rs` | `include_str!("../../../docs/UI.md")` | `docs/UI.md` |
| `crates/core/tests/a.rs` | `.join("../../GLOSSARY.md")` | `GLOSSARY.md` |
| `crates/core/src/ghost/mod.rs` | `include_str!("../../kit/skills/ghost/SKILL.md")` | none |
| `crates/app/src/image_view.rs` | `"../../o.png"` | none |

### Crate rules (SP-13)

`app_model_problems` returns one problem for each made-up graph: `kiln-app-model` to `kiln-cli`; to `gpui`; to `wry`; to `tao` through another crate; `kiln-cli` to `kiln-app-model`; `kiln-core` to `kiln-app-model`. None for `app` to `app-model` to `core`.

### Growth (SP-30)

`code_lines`: a file of 10 lines with a 4-line `#[cfg(test)] mod tests { .. }` block (attribute line included in the 4) gives 6; with `#[cfg(test)]` over `mod tests;` in 10 lines gives 8. `too_long`: 800 passes, 801 fails; with an own limit of 950, 950 passes and 951 fails.

### Replay (SP-15)

On `c8ccd58` unchanged, by the rule of `findings/replay/replay.py` with small places and imports left out: 99 pairs. With the planned table: 80.

### Timing (SP-02, SP-26)

Median of five: the third of the sorted times. Half or less passes: after x 2 <= before.

### Load (SP-21, SP-22, SP-23)

These three run one after another, since each needs all four slots of the build machine.

1. Three load lanes, each in its own worktree of the same commit. Each repeats `bash .github/scripts/check.sh --on build --workspace --steps test` in a loop, in the background, until told to stop.
2. Before the stress run, all three hold a slot and are past compiling: `. ~/.config/kiln-dev/check.env`, then over `ssh "$KILN_BUILD_HOST"`: `. ~/kiln-remote/env.sh; grep "Starting .* tests" $D/lanes/<lane>/src/target/check/test.log`. The log is newer than the start of the run.
3. The stress run is a fourth run through `check.sh`.
4. The result counts when all three loops were still going at its end and none of their runs failed before cargo started. A failing test in a load run does not void it: note its name. Otherwise repeat.
5. Stop the loops, and check that no lane still holds a slot.
