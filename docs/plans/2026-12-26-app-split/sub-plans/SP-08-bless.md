---
id: SP-08
title: Linux baselines by a tracked script
kind: code
repo: kiln
model: sonnet
depends_on: [SP-06]
risk: state
status: done
---
## Goal
A tracked `.github/scripts/bless.sh` copies the Linux screenshot baselines that the last test run on the build machine found differing into the worktree it is run in, and commits nothing.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/SPEC.md`, R-C4.
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/PLAN.md`, "Interfaces".
- `C:/Development/kiln/.claude/worktrees/remote-bless.sh` (147 lines, untracked): the script to port. Take its behaviour, not its comments. Never commit it. It has a fixed host line; that name goes into no tracked file.
- `.github/scripts/remote-lib.sh`, `remote-slot.sh`, `remote-run.sh`, `remote.sh` and `check.sh` (from SP-06): the session, the slot, the lane name, the settings file and the test log, `$D/lanes/<lane>/src/target/check/test.log` on the build machine.
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/SP-06-notes.md`, if it exists.

## Files
- Create: `.github/scripts/bless.sh`
- Test: `.github/scripts/tests/bless.sh`

## Interfaces
- Consumes: `remote_session <script file> [<arg>...]` from SP-06
- Consumes: `in_slot <count> <lane> <command> [<arg>...]` from SP-06
- Consumes: `KILN_CHECK_SETTINGS` from SP-05
- Consumes: `KILN_BUILD_HOST` from SP-06
- Consumes: `KILN_BUILD_SLOTS` from SP-06
- Produces: `bless.sh` with no arguments, run inside a worktree. Exit 0 copied or nothing differs; 2 usage; 3 refused; 4 no Linux machine or transfer failed; 5 a named image was not rewritten; else the bless run's code.
- Produces: `bless_list <log file>`, a function in `bless.sh` that prints `T <test>`, `I <image>` and `O <other failure>` lines; it returns 3, with the reason, when the log has no `Summary` line or no `kiln-app` test line (a status line whose binary id is `kiln-app` or starts with `kiln-app::`).

Only `test.log` is read. The run of the shape tests writes its own `shape.log`; never read that one.

## Tests
`.github/scripts/tests/bless.sh`, one line per case, `ok bless <case>` or `FAIL bless <case>: <what>`. The test sources `bless.sh`, so the script runs its main part only when executed (`[[ ${BASH_SOURCE[0]} == "$0" ]]`). Made-up files and settings only (R-C4).
- Case 1: `bless.sh x` exits 2 and prints a usage line.
- Case 2: a settings file with no `KILN_BUILD_HOST`: exit 4, output contains `no Linux machine`, no `ssh` is started (stand-in on `PATH`).
- Case 3: a log with the line `        FAIL [   1.234s] kiln-app e2e::cards::shows_a_card`, then `    cards: 42 pixels differ from e2e/linux/cards.png`, then a `     Summary [  10.000s] 1 test run: 0 passed, 1 failed, 0 skipped` line: `bless_list` prints `I cards.png` and `T e2e::cards::shows_a_card`, and no `O` line.
- Case 4: a log with `        PASS [   0.100s] kiln-app e2e::cards::other`, `        FAIL [   0.100s] kiln-core store::tests::x`, a `Summary` line and no pixel line: prints `O FAIL kiln-core store::tests::x` and no `I` line.
- Case 5: a log with only `kiln-core` test lines and a `Summary` line: `bless_list` returns 3.
- Case 6: the case 3 log without its `Summary` line: returns 3.
- `no_tracked_file_names_the_build_machine` (`crates/core/tests/shape.rs`, from SP-04) passes with the new files added to git (R-C4).

## Steps
- [ ] Write the test; see the cases fail because `bless.sh` is missing.
- [ ] Write `bless.sh`. It sources the settings file the same way `check.sh` does, takes the sha from `git rev-parse HEAD`, the target folder from `git rev-parse --show-toplevel`, and the lane exactly as `remote.sh` does (if that code cannot be reused, move it into `remote-lib.sh`).
- [ ] The remote part is a script file written to a temp folder and passed to `remote_session`. It reads `env.sh` as `remote-run.sh` does and calls `in_slot` with `KILN_BUILD_SLOTS` (default 4) as count. `in_slot` runs a command under `unshare`, in its own pid namespace, so hand it `bash -c` with the needed functions passed through `declare -f`. The command is handed no lock and must not use one; nothing it starts in the background outlives it. All reading of the log and all of the bless run happens inside that command.
- [ ] Keep every refusal of the original, with its message naming `check.sh --on build --steps test` as the command to run first: the lane has no source; the lane's head is not this worktree's `HEAD`; there is no test log; the log is older than that checkout; the log has no `Summary` line. Also refuse (exit 3) a log with no `kiln-app` test line. The bless run's own output goes to `bless.log` beside `test.log`.
- [ ] Keep: other failures are listed under `NOT BLESSED` and left alone; no differing image means exit 0; the run is `cargo nextest run --workspace --locked -E "package(kiln-app) & (test(=a)|test(=b))"` with `KILN_E2E_BLESS=1`; the lane's source is reset and cleaned before and after; a named image that did not change gives exit 5; nothing is copied when the bless run fails.
- [ ] `in_slot` returning 75 (lane busy or no free slot): say once `waiting: all slots are busy`, try again every `KILN_POLL` seconds (default 10). `remote_session` returning 76 gives exit 4.
- [ ] Fetch the images as the original does: a `tar` stream over `ssh -o BatchMode=yes -o ConnectTimeout=10 "$KILN_BUILD_HOST"`, then copy into `crates/app/e2e/linux/` of the worktree and print each path. Commit nothing.
- [ ] The usage line, printed on wrong arguments, says: run `bless.sh` in the worktree, after a `check.sh --on build --steps test`. Name no machine.
- [ ] Last: `bash .github/scripts/tests/run.sh bless` prints only `ok` lines, and `cargo nextest run --locked -p kiln-core` passes.

## Gate
Standard.

## Report
Standard.

## Out of scope
macOS and Windows baselines; changes to the e2e tests; a real bless run that changes committed images; changes to the behaviour of `remote_session` or `in_slot`.

## Stop and report when
Standard. Also stop if a test run through `check.sh --on build` leaves no test log in the lane on the build machine, or if `remote_session` cannot run a script of your own.
