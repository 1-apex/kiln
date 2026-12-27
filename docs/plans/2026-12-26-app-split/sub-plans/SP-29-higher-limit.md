---
id: SP-29
title: Higher limit on the build machine
kind: config
repo: kiln
model: sonnet
depends_on: [SP-07, SP-09, SP-21, SP-22, SP-23]
risk: concurrency
status: todo
---
Decision 058 (`decisions/058-shrink-sp-29.md`): limit stays 4; trials dropped; closes once the two timeouts are explained.
## Goal
The build machine's slot count is the highest number of full runs that were measured to pass side by side, and the phase rules name the setting instead of a fixed cap.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/SPEC.md`, R-C2 and R-C6
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/PLAN.md`, "Interfaces" (script commands, exit codes, settings file)
- `.github/scripts/check.sh` and `.github/scripts/remote-slot.sh`: how slots, lanes and smoke displays are chosen
- `docs/phases/README.md`, the paragraph starting "On the dev PC (16 threads)"

## Files
- Modify: `docs/phases/README.md`
- Modify (outside the repo, never committed): the settings file, by default `~/.config/kiln-dev/check.env`
- Create: `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/SP-29-notes.md`

## Interfaces
- Consumes: `check.sh [-p <crate>]... [--workspace] [--steps <step,...>] [--on auto|here|build] [-- <nextest args>...]` from SP-06
- Consumes: `KILN_BUILD_SLOTS` from SP-06

## Tests
- Check R-C2: with `KILN_BUILD_SLOTS` at the final number N, N runs of the command below, each from its own worktree of one commit, all exit 0, three rounds in a row:
```
bash .github/scripts/check.sh --on build --workspace --steps fmt,clippy,test,doctest,smoke
```
- Check R-C6: the trial and the final number are set in the settings file only; `git diff --stat` shows `docs/phases/README.md` as the one tracked change.

## Steps
- [ ] Look at the build machine first and note cores, memory, swap and free disk: `ssh "$KILN_BUILD_HOST" 'nproc; free -m; df -h'` (the host comes from the settings file). Install nothing.
- [ ] Confirm from `remote-slot.sh` that slot numbers above 4 get their own lane, private `/tmp` and, for smoke, their own X display.
- [ ] Make worktrees of one commit, as many as the round needs, outside the tracked tree. Trial numbers go in a copy of the settings file named by `KILN_CHECK_SETTINGS`, so other sessions keep their value.
- [ ] Wait for the runners to be idle and no other Kiln run on the machine. Do not empty `KILN_BUILD_RUNNERS` or pause a runner. A round in which a run waited for CI is repeated.
- [ ] N = 4: one uncounted round to warm the lanes, then three rounds. Start all N at once; record each exit code, the wall time from start to the last exit, the lowest available memory and the swap used (sample `free -m` on the machine).
- [ ] Raise N by one and repeat (warm-up, three rounds) until one of these:
  - a run fails: last green number is N-1. Name the failing test or step and its cause from the output; never rerun it to get green;
  - swap grows during a round, or the disk runs short: N-1;
  - throughput (N divided by the median round time) is lower than at N-1: N-1.
- [ ] Record per N in `findings/SP-29-notes.md`: passes, median time, throughput, lowest memory (one line each), then the chosen number and why it stopped.
- [ ] Set `KILN_BUILD_SLOTS` in the real settings file to the chosen number. Remove the trial copy and the worktrees you made.
- [ ] In `docs/phases/README.md`, replace "at most 4 cargo runs with 4 jobs each" with "as many cargo runs as the slot settings allow (`KILN_PC_SLOTS` and `KILN_BUILD_SLOTS` in the local settings file), with 4 jobs each". The limit of 4 builders stays. No machine name.
- [ ] Last: the sub-plan's tests and the PLAN.md gates that cover them pass.

## Gate
The two checks under Tests; no test is written first.

## Report
Standard.

## Out of scope
Jobs and test threads per run (4 each), the PC's slot count, CI runners, the test scripts themselves, installing anything on the build machine.

## Stop and report when
- N = 4 is not green: leave the setting at 4 and report the failing test with its cause.
- More than four slots needs a change to a script (lane, `/tmp` or display): report what is missing.
- The build machine cannot be reached, or CI keeps it busy so that no round can start.
- Two attempts at the same step failed.
