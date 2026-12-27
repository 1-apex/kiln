---
id: SP-06
title: Runs on the build machine, with overflow
kind: code
repo: kiln
model: sonnet
depends_on: [SP-05]
risk: concurrency
status: done
---
## Goal
`check.sh` uses the build machine first, the PC else, both where Windows matters; a lost run keeps no slot.

## Read first
- In `C:/Development/kiln/docs/plans/2026-12-26-app-split/`: `PLAN.md` "Design", "Interfaces"; `SPEC.md` R-C3, R-C4, R-C6; `tests/TEST-PLAN.md` "overflow".
- `C:/Development/kiln/.claude/worktrees/remote-check.sh` (port bundle, lane, private `/tmp`; never commit it).
- `.github/scripts/check.sh`, `steps.sh`, `slot.sh`, `tests/slots.sh`.

## Files
- Create: `.github/scripts/remote.sh`, `.github/scripts/remote-lib.sh`, `.github/scripts/remote-slot.sh`, `.github/scripts/remote-run.sh`
- Modify: `.github/scripts/check.sh`, `docs/CI.md` (the settings file section)
- Test: `.github/scripts/tests/overflow.sh`
- Notes: `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/SP-06-notes.md`

## Interfaces
- Consumes: `steps.sh <workspace|crate,...> <step,...> [-- <nextest args>...]` from SP-04
- Consumes: `slot.sh <count> <command> [<arg>...]` from SP-05
- Consumes: `KILN_CHECK_SETTINGS` from SP-05
- Consumes: `KILN_PC_SLOTS` from SP-05
- Produces: `remote.sh <workspace|crate,...> <step,...> [-- <nextest args>...]`
- Produces: `remote_session <script file> [<arg>...]`
- Produces: `in_slot <count> <lane> <command> [<arg>...]`
- Produces: `KILN_BUILD_HOST`
- Produces: `KILN_BUILD_SLOTS`
- Produces: `check.sh [-p <crate>]... [--workspace] [--steps <step,...>] [--on auto|here|build] [-- <nextest args>...]`

PC side:
- `remote.sh`: exit 75 all slots taken; 76 not reached, or failed before cargo; else `steps.sh`'s code. Ships `HEAD` as a git bundle (`scp` to `kiln-remote/incoming/`, unique name), then `remote_session remote-run.sh` with lane, sha, bundle name, `${KILN_BUILD_SLOTS:-4}` and its own arguments. Lane = the worktree's folder name with every character outside `A-Za-z0-9_-` replaced, starting with a letter or digit. `ssh` and `scp` use `-o BatchMode=yes -o ConnectTimeout=10`; `ssh` also `-o ServerAliveInterval=15 -o ServerAliveCountMax=4`.
- `remote_session` (in `remote-lib.sh`, also used by SP-08): runs `ssh ... bash -s` and writes to stdin a `set --` line with `%q` arguments, then `remote-slot.sh`, then the script file, then an empty line every 10 s. The writer stops when `ssh` ends or the calling shell (`$$`, that of `remote.sh`) is gone. Output streams through. Returns the script's code; 76 when `ssh` returns 255.
- Only `remote.sh` decides on 76, by the line `kiln: cargo-start`. Not seen: 75 and 2 pass, any other failure is 76. Seen: 0, 1, 2 pass; anything else (a lost connection, 137, 143) is exit 1 with `connection lost: not checked`: never green, never moved to the PC, also in a both-machines run.
- A sent script is all functions, ending `main "$@"; exit $?`, so bash reads it before the heartbeats.

Build machine side:
- `remote-slot.sh`: sources `$HOME/kiln-remote/env.sh` (sets `D` and the toolchain), then defines `in_slot`. Lane lock `$D/locks/lane-<lane>.lock`, then one of `<count>` slot locks `$D/locks/slot-<n>.lock` (today's names), by `flock`; busy lane or no free slot: return 75 at once.
- `in_slot` then gives the command: a private `/tmp` (`unshare --user --map-current-user --mount --keep-caps --pid --fork --kill-child --mount-proc`, bind `$D/lanes/<lane>/privtmp`, `mkdir` `.X11-unix`, exit 97 if the mount fails), `TMPDIR=/tmp`, `HOME=$D/lanes/<lane>/home`, `CARGO_BUILD_JOBS=4`, `NEXTEST_TEST_THREADS=4`, `KILN_DISPLAY` = 160 + slot x 10 (slot from 1), `nice -n 10`, stdin `/dev/null`, its own process group, lock descriptors closed.
- Everything a run starts dies with it, a child in its own session too. Heartbeat: when 60 s pass without a line, or stdin ends, TERM to the group; after 10 s KILL the namespace's first process (`unshare`'s child) and `wait` for `unshare`. The outer shell holds the locks, frees them only after the namespace is gone, and survives a dead link with `trap : PIPE HUP`, not `""`. An sccache server from `env.sh` starts before the locks.
- `remote-run.sh`: in `$D/lanes/<lane>/src`, under `in_slot`: fetch the bundle, `checkout -f --detach`, `git clean -qfd`, confirm `HEAD` is the sha, delete the bundle and any in `$D/incoming` older than a day, print `kiln: cargo-start`, then `bash .github/scripts/steps.sh` from the shipped commit, the whole of it inside the one private `/tmp`. Its logs stay in `$D/lanes/<lane>/src/target/check/<step>.log`; SP-08 reads `test.log` there.

`check.sh`:
- Order: build machine, then PC. Loop over both until one takes the run (PC = `slot.sh` not 75; build = `remote.sh` not 75), pausing `KILN_POLL` seconds (default 10), saying once which machines it waits for. 76 drops the build machine for this run and says why.
- A 1 is final; never rerun elsewhere.
- No `KILN_BUILD_HOST`: PC only. Uncommitted or untracked changes (`git status --porcelain` not empty): PC only.
- Committed changes (`base..HEAD`) with any of: a changed `.rs` file with a line matching `cfg.*windows|target_os *= *"windows"`; such a line in the diff of `.rs` files (removed lines and deleted files too); a file under `crates/app/src/phone/`, or `crates/app/src/e2e/phone.rs`; a `Cargo.toml`, `Cargo.lock` or `rust-toolchain.toml`. Then both machines, in parallel, red if either is; outputs printed whole; if the build machine drops out, the PC alone counts.
- `--on here`: PC only. `--on build`: never the PC; waits while busy or full. Not set or not reached: exit 1, message `no Linux machine`. Uncommitted changes: exit 1, "commit first".
- After `ssh` write only an option or variable (`shape.rs` checks).

## Tests
`.github/scripts/tests/overflow.sh`: copy the scripts into a temp folder, with stand-ins for `remote.sh` (or `ssh` and `scp` on `PATH` for cases 3 and 4) and cargo; host names come from variables; temp settings and `KILN_SLOT_PREFIX`; `KILN_POLL=1`. (R-C3, R-C6)

- Cases 1 to 8: the table in TEST-PLAN "overflow", exactly.
- Case 9: `ssh` prints `kiln: cargo-start`, then exits 255; again with 137: exit 1, `connection lost: not checked`, nothing runs on the PC.
- Also: `KILN_BUILD_SLOTS=2` reaches `remote-run.sh` as 2; `--on build` without a host exits 1.
- Linux only, without `ssh`: a temp `HOME` with `kiln-remote/env.sh`, a stand-in cargo that sleeps; `in_slot` with count 1 gives 75 to a second lane; closing stdin, and 60 s of silence, each end the run before the slot is free, a `setsid` grandchild included. Without `flock`, or when `unshare` fails on a trial (some CI kernels), print `ok overflow <case> (skipped: <why>)`; with `KILN_NO_SKIP=1` that is a FAIL.

## Steps
- [ ] Read-only look at the build machine (cores, memory, disk, `env.sh`, cargo, nextest, `Xvfb`, `unshare`, `flock`) (named in `remote-check.sh`); note it without its name.
- [ ] `overflow.sh`, failing.
- [ ] Write `remote-slot.sh`, `remote-run.sh`, `remote-lib.sh`, `remote.sh`, then `check.sh`.
- [ ] Add `KILN_BUILD_HOST=` (empty) and `KILN_BUILD_SLOTS=4` to the example in `docs/CI.md`.
- [ ] If `~/.config/kiln-dev/check.env` is missing, create it as decision 045 says, with the exports from SP-05's notes.
- [ ] Commit, then one real run: `bash .github/scripts/check.sh --on build -p kiln-core` passes; note seconds.
- [ ] On the build machine, in the shipped checkout: `KILN_NO_SKIP=1 bash .github/scripts/tests/run.sh overflow` passes.
- [ ] Last: `bash .github/scripts/tests/run.sh` and `bash .github/scripts/check.sh` pass.

## Gate
Standard.

## Report
Standard.

## Out of scope
CI priority, baselines, merges, more slots.

## Stop and report when
Standard. Also: tool missing, machine unreachable.
