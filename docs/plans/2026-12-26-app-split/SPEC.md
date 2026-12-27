# App split spec

Owner's words: "Grill me on splitting Kiln's app crate (ADR-0026). This session is for planning only: build nothing."

Earlier goal, 2026-12-25: "i'd like to get this changes and stuff out in a faster manner."

## Goal

More parallel work, for faster iteration. Owner's words, 2026-12-26: "ok well whichever between 1a and 1d is best, we should take. we want more parallel work because that allows us to iterate far quicker."

Widened, owner's words, 2026-12-26: "we will pause and just do this split, we need improvements across the codebase in efficiency and parallelization before we should iterate again. iterating, adding features, or fixing is extremely time consuming right now. it's very slow."

Sources: ADR-0026, phase 67 in `docs/CI-SPEED.md`, `docs/grilling-app-split.md` in the main checkout.

## Requirements

### A: the model crate

- **R-A1** (002, 012, 020, 033) The time from a model edit to its test result is recorded before any module moves: median of five, warm build, measured as 020 says. `verify: review`
- **R-A2** (009, 022) `kiln-app-model` holds the nine modules of ADR-0026, `result_view` and `wide_view`. `verify: test`: a build of `kiln-app-model` alone passes, and `app` holds none of the eleven.
- **R-A3** (003, 022) `kiln-app-model` depends on `kiln-core` and no other Kiln crate, and never on `gpui`, `wry` or `tao`; only `app` depends on it. `verify: test`: `dependency_direction` fails when either rule is broken.
- **R-A4** (009, 020, 033) The move loses no test. `verify: test`: on each OS the list of test names, module paths aside, is the same before and after each move commit on Windows and Linux, and before and after the batch on macOS.
- **R-A5** (001) The same edit is timed after the first batch. `verify: review`
- **R-A6** (010, 033) At half the time or less, `ticker_model`, `terminal_header` and `writes` move too; otherwise nothing more moves and the eleven stay. `ticker_model` needs two small cuts, not one (C-021). `verify: review`
- **R-A7** (014) `docs/adr/` holds ADR-0030 as approved, and the crate lists in `CLAUDE.md` and `docs/ARCHITECTURE.md` name the crate. `verify: review`

### B: the shared files

- **R-B1** (006, 020) The eight files are split by feature as the table in `findings/07-file-split.md` says, along the crate lines in `findings/04-gpui-crates.md`. `verify: review`
- **R-B2** (022, 023, 033) `verify: test`: the replay of `findings/shared-items.json` against the new files gives 80 shared pairs or fewer, from 143, leaving out pairs that meet only in imports and the shared places.
- **R-B3** (007, 033) The struct, `new`, `render` and dispatch functions only hand over to per-feature code. `verify: review`
- **R-B4** (007) The "Free for all" list in `docs/phases/README.md` allows one self-contained call or field per change in those places, and import lines, except where order matters. It is the first build step (019, 020). `verify: review`
- **R-B5** (012) `cards_model` is split after it has moved. `verify: review`
- **R-B6** (013, 020, 033) `local/card-minors` is finished and lands before `cards_panel` and `sidebar` are split. `verify: review`
- **R-B7** (006) A split changes no behaviour. `verify: test`: the existing test bodies, assertions and baseline images pass unchanged; paths and imports may change.

- **R-B8** (015, 020, 033) A test fails when one of the eight files or their children passes 800 lines without tests, or its own recorded limit if it was over that after the split. `verify: test`: one line over the limit fails, at the limit passes.

### C: the cargo limit

- **R-C1** (008) Each test that fails only under load has a named cause and a fix, with no retry added. `verify: review`
- **R-C2** (008, 017, 033) On the Linux build machine the limit is raised as far as full runs side by side stay green, and the new number goes into the local setting. `verify: test`: on that machine, that many full runs at once all pass, three times.
- **R-C3** (017, 025, 032, 033, 036) Checks go to the Linux build machine first and to the PC when its slots are full, up to four there. Committed changes to Windows-only code and phone browser tests are checked on both; uncommitted changes on the PC only. `verify: test`: with stand-ins, a run starts on the PC when every slot of the first is taken, when it cannot be reached or fails before cargo starts, and when none is set; with all slots of both taken, it waits for whichever is free first and says what it waits for; a cargo failure is not run again; a committed Windows-only change runs on both, and an uncommitted one on the PC only.
- **R-C4** (018, 032) The slot scripts are tracked, and no tracked file outside `docs/plans/` names the machine. `verify: test`: a search for `ssh`, `scp` or a host setting followed by a fixed name finds nothing.
- **R-C5** (034, 036) No new build starts on a machine while one of Kiln's CI jobs runs there; a build already running finishes, and no runner is paused. `verify: test`: with a stand-in for GitHub's answer, a busy runner sends the run to the other machine, both busy makes it wait, and it starts when they are idle, when GitHub does not answer, or when the setting is off.
- **R-C6** (021, 033, 036) The build machine, each machine's number of slots and its runners are read from local settings. `verify: test`: changing the setting changes the number of runs allowed, with no change to a tracked file.
- **R-C7** (028, 035) Windows and Linux CI run on the owner's runners and macOS on GitHub's. Two exceptions run on GitHub's: pull requests from other people, and the Windows GUI smoke until the new machine is there. The rule in `docs/phases/README.md` about cargo on the PC while CI runs says what R-C5 does. `verify: review`

### D: the order of work

- **R-D1** (016) Only this plan's work, with `local/card-minors`, lands until the plan is merged. `verify: review`
- **R-D2** (026) What speeds up work most for the least effort is built first, in the four steps of decision 026. `verify: review`

### E: review, fixing and landing

- **R-E1** (024, 027, 036, 040) The check script narrows every step to the changed crates and all that depend on them, and adds the tests of the repo's shape; a changed manifest or file outside the crates runs the whole workspace. A document (`docs/`, `*.md` in the root, `LICENSE`) adds nothing, unless a crate reads it: then it counts as part of that crate. `verify: test`: a change in `cli` alone, committed or not, checks only `cli` and the shape tests; one in `core` checks every crate; one in `vendor/` or `Cargo.lock`, or an unknown base, runs the workspace.
- **R-E2** (024, 027, 031, 036) The full set of decision 027 runs once per merge batch, on the merged commit, on Linux. `verify: test`: a failing doctest or smoke run makes the batch red, and with no Linux machine it is not green.
- **R-E4** (024, 031) The same counts are taken from the transcripts of this plan's own run. `verify: review`: full runs by builders, fixers and reviewers are compared with 114, and minutes in checks with 61%.
- **R-E5** (027, 030, 036, 037, 038, 039) GitHub merges into `main`, for admins too, only a commit that contains the newest `main` and has a green CI result; the approval is dropped, and a pull request stays required. The owner sends these rules himself, just before the merge. `verify: owner check`: a pull request with a red or missing result cannot be merged, and GitHub's rules list no one who may bypass them.
- **R-E6** (027) A crate checked alone builds `serde_json` with the features it has in the whole workspace. `verify: test`: `cargo tree` shows `preserve_order` for each crate on its own.
- **R-E7** (030, 036, 040) One CI job always runs and gives the result. CI's cargo steps use the lockfile as committed, and every job has a time limit of 60 minutes. `verify: test`: a failed, cancelled or wrongly skipped job makes it red, and so does a draft; a change to documents only makes it green without a build, unless a crate reads one of them.
- **R-E8** (037) `CLAUDE.md` tells agents never to switch off, change or work around the rules for `main`; only the owner does, when the runners are down. `verify: review`

## Later work, outside this plan

- Features register themselves, so no shared place is left. The split must not make this harder: each feature keeps its own state and handlers in its own file, so the shared places hold only calls that a registration could replace.
- The CI runners move to a separate machine with 24 or more threads. Trigger: that machine is running. Then the old runners retire and waiting for CI is turned off, by a local setting; if it cannot take Windows jobs, the PC keeps its runners.
- The rest of the phone code leaves `app`.
- Crates for the gpui side: see decision 005 for when to look again.
- `check.sh` runs on macOS: the same checks and slot rules as on Windows and Linux.

## Lifecycles

| Thing | Created | Repeated | Resumed after close | Restart | Two at once |
|---|---|---|---|---|---|
| Cargo slot | when a run starts | the next run takes a free slot, the build machine's first | not resumed; the run starts again | a run that died or lost its connection stops its cargo, then its slot is free | each takes its own; with all taken, the next waits |
| Rules for `main` (R-E5) | once, during the build | set again to the same | read by GitHub at each merge | kept by GitHub | last write wins |
| Local setting with the machine's name | once, by SP-06, or by hand | overwritten | read at each run | kept on disk | last write wins |
| Timing record (R-A1, R-A5) | before the first move | a second row after the batch | kept in the document | kept | one lane owns it |

## Reality check

Run on `c8ccd58`; details in `findings/10-reality-check.md`, `findings/12-build-capacity.md` and `findings/16-reality-build-machine-review.md`.

### Tools

- `crates/core/tests/deps.rs` exists; the first move changes it (022).
- The replay scripts and the slot scripts exist only outside the default branch; R-B2 and R-C4 bring them in.
- `check.sh` and `merge-batch.sh` exist; parts C and E build on them. There is no test for scripts yet; decision 032 adds one.
- What the Linux build machine has (cores, memory, disk, tools) was not looked at; it is the first look of the build, before R-C2.
- `docs/phases/README.md`, `CLAUDE.md`, `docs/ARCHITECTURE.md` and `docs/CI-SPEED.md` exist.

### Baselines

- The last CI run on `main` is green on every OS.
- Lint, tests and smoke ran green on GitHub's Windows and Ubuntu machines on 2026-12-23, so pull requests from others keep working.
- `merge-batch.sh` runs no smoke, and the script for the build machine no doctests; R-E2 closes both.
- Test counts differ by OS, so R-A4 compares names per OS.
- Tests that fail only under load: the list in `findings/06-cargo-limit.md` is what R-C1 closes.

### Overlaps

- `local/card-minors` touches the eight files and merges cleanly; it lands first (013).
- `local/ghost-setup` edits `docs/phases/README.md` and has its own ADR 0030; it waits (016, 022).
- `local/ci-speed` is unmerged and touches CI; it stays so (032).
- No open pull request and no ticket in progress touches the same files.

### Producers

- The timing record: R-A1 and R-A5. The machine and slot settings: R-C6. The line limits: R-B8. The CI result: R-E7. The counts for R-E4: the script in `findings/replay`, committed with the plan.
- The table of new files: `findings/07-file-split.md`.
