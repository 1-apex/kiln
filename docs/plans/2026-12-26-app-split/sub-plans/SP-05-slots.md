---
id: SP-05
title: Slots and local settings
kind: code
repo: kiln
model: sonnet
depends_on: [SP-04]
risk: concurrency
status: done
---
## Goal
A run of `check.sh` on this machine holds one of a configured number of slots, and the slot and all its cargo processes end together.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/PLAN.md`: "Design" (Concurrency), "Interfaces".
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/SPEC.md`: R-C4, R-C6.
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/tests/TEST-PLAN.md`: "slots".
- `C:/Development/kiln/.claude/worktrees/handoff-44-64/cargo-slot.ps1` (untracked original: port the behaviour, not the comments, never commit it).
- `.github/scripts/check.sh`, `.github/scripts/steps.sh`, `.github/scripts/tests/run.sh`.
- `docs/CI.md`: headings, then only where the new section goes.

## Files
- Create: `.github/scripts/slot.sh`, `.github/scripts/slot.ps1`
- Modify: `.github/scripts/check.sh`, `docs/CI.md`, `.github/scripts/tests/narrowing.sh` and `run.sh` if needed
- Test: `.github/scripts/tests/slots.sh`

## Interfaces
- Consumes: `check.sh [-p <crate>]... [--workspace] [--steps <step,...>] [--on auto|here|build] [-- <nextest args>...]` from SP-04
- Consumes: `steps.sh <workspace|crate,...> <step,...> [-- <nextest args>...]` from SP-04
- Produces: `slot.sh <count> <command> [<arg>...]`
- Produces: `KILN_CHECK_SETTINGS`
- Produces: `KILN_PC_SLOTS`

Decisions:
- `slot.sh`: exit 75 at once when all `<count>` slots are taken; else the command's own code. Bad count: exit 2. It exports `CARGO_BUILD_JOBS` and `NEXTEST_TEST_THREADS`, each 4 unless already set.
- Where `flock` exists (Linux): one lock file per slot in `${XDG_RUNTIME_DIR:-/tmp}`. `slot.sh` locks one and `exec`s `nice -n 10 <command>` with the lock's descriptor left open, so children inherit it and the slot is free only when cargo is gone.
- Else (Git Bash): `exec powershell.exe -NoProfile -ExecutionPolicy Bypass -File slot.ps1 <count> <command> <args>`. Pass the command as a full Windows path (`cygpath -w "$(command -v "$1")"`): a bare `bash` can resolve to WSL's. A command that is a script, not an `.exe`, is run through Git's bash.
- `slot.ps1`: mutexes `Local\kiln-cargo-slot-<n>`, n from 0 (today's names, so old and new wrappers share slots); an abandoned mutex counts as free and held. It puts its own process into a job object with kill-on-close (`Add-Type` with the Win32 calls) before starting the command, sets BelowNormal, passes the exit code on, releases in `finally`. Windows PowerShell 5.1 damages quotes and drops empty arguments with `& exe @args`: start the command with `System.Diagnostics.ProcessStartInfo` (`UseShellExecute = $false`) and quote each argument yourself.
- `KILN_SLOT_PREFIX` (default `kiln-cargo-slot`) replaces the name part of mutexes and lock files, so tests never touch the real slots.
- Compile cache: if `RUSTC_WRAPPER` names sccache, run `"$RUSTC_WRAPPER" --start-server` before the slot is taken (before the job object, or before `flock`), so the server is neither killed with the run nor holds a slot. If it does not start and `--show-stats` fails, unset `RUSTC_WRAPPER`.
- `check.sh` sources `${KILN_CHECK_SETTINGS:-$HOME/.config/kiln-dev/check.env}` if it exists (bash). `KILN_PC_SLOTS` default 4. It runs `steps.sh` through `slot.sh`; on 75 it says once that it waits for a slot on this PC and tries again every `KILN_POLL` seconds (default 10).
- A `KILN_CARGO` that names `cargo-slot` would take a second slot inside the first and can deadlock: `check.sh` unsets it and says so.
- RC and sccache are the owner's: exports in the settings file. `docs/CI.md` gets a section on the settings file (path, the settings, `KILN_PC_SLOTS`) with this example, which names no machine, and says to stop using the old wrapper:

```bash
export KILN_PC_SLOTS=4
export RC='C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\rc.exe'
export RUSTC_WRAPPER="$USERPROFILE/tools/sccache-0.23.0/sccache.exe"
export SCCACHE_CACHE_SIZE=30G SCCACHE_BASEDIRS_GIT_ROOT=true SCCACHE_IGNORE_SERVER_IO_ERROR=1
```

## Tests
`.github/scripts/tests/slots.sh`, on Windows and Linux, with a temp `KILN_SLOT_PREFIX`, temp `XDG_RUNTIME_DIR` and stand-ins. (R-C6)

| Case | Setting | Expected |
|---|---|---|
| 1 | `KILN_PC_SLOTS=1`, one held | second run: exit 75 |
| 2 | `KILN_PC_SLOTS=2`, one held | second run: exit 0 |
| 3 | command exits 3 | exit 3, slot free |
| 4 | holder killed | its command is gone within 15 s, slot free |
| 5 | no settings file | 4 slots, PC only |

- Cases 1 to 4 call `slot.sh` with the count. "Held" means the holder has signalled (a marker file) before the second run starts; no fixed sleep.
- Case 4 on Git Bash: kill the native process with `taskkill //F //PID "$(cat /proc/$!/winpid)"`; check the command's own `winpid` with `tasklist`. On Linux `kill -9 $!`.
- Case 5 goes through `check.sh` with a stand-in cargo: with 4 slots held it says it waits and runs nothing; with 3 held it runs.
- Also assert an argument with spaces and `"` quotes, and a `--`, arrive unchanged.

## Steps
- [ ] Write `slots.sh`; it fails.
- [ ] Write `slot.sh` and `slot.ps1`; cases 1 to 4 print `ok`.
- [ ] Make `check.sh` source the settings, take a slot and wait; case 5 prints `ok`.
- [ ] Add the `docs/CI.md` section.
- [ ] In the notes, list the `RC` and sccache lines the old wrapper set; SP-06 puts them into the settings file.
- [ ] Last: `bash .github/scripts/tests/run.sh` and `bash .github/scripts/check.sh` pass.

## Gate
Standard.

## Report
Standard.

## Out of scope
The build machine and its slot count (SP-06), CI priority (SP-07), writing the owner's settings file, deleting the old wrapper.

## Stop and report when
Standard.
