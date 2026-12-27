---
id: SP-09
title: Full set once per merge batch
kind: code
repo: kiln
model: sonnet
depends_on: [SP-07]
risk: none
status: done
---
## Goal
`merge-batch.sh` checks the merged commit with the full set on Linux through one `check.sh` call, and is never green without a Linux machine.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/SPEC.md`, R-E2.
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/decisions/027-check-soundness.md` and `036-final-defaults.md`.
- `.github/scripts/merge-batch.sh` (all of it, about 130 lines).
- `.github/scripts/check.sh` (from SP-07): options, output lines, the `no Linux machine` message.
- `.github/scripts/tests/run.sh` and one test beside it (from SP-04): how a test uses stand-ins and prints its cases.
- `docs/phases/README.md`, section "Agent loop".

## Files
- Modify: `.github/scripts/merge-batch.sh`
- Modify: `docs/phases/README.md` ("Agent loop" only)
- Test: `.github/scripts/tests/merge-batch.sh`

## Interfaces
- Consumes: `check.sh [-p <crate>]... [--workspace] [--steps <step,...>] [--on auto|here|build] [-- <nextest args>...]` from SP-07
- Consumes: `KILN_CHECK_SETTINGS` from SP-05
- Produces: `merge-batch.sh <branch[:title]>...`, same usage, same `result.md` and `status.md`; exit 0 only when every merge and the check passed.

The one check command, run from the root of the run worktree:

```
bash "$(dirname "$0")/check.sh" --on build --workspace --steps fmt,clippy,test,doctest,smoke
```

## Tests
`.github/scripts/tests/merge-batch.sh`. Each case builds a temporary git repo on a branch `run/test` with a branch `feature`, sets `KILN_MERGE_OUT` to a folder outside that repo, and runs a copy of `merge-batch.sh` placed outside the repo beside a stand-in `check.sh` (cases 1, 2, 3, 5). The value checked is the first line of `result.md`. One output line per case, `ok merge-batch <case>` or `FAIL merge-batch <case>: <what>` (R-E2).

| Case | Situation | Result line |
|---|---|---|
| 1 | all steps pass on the build machine | `Result: green` |
| 2 | doctest fails | `Result: FAILED` |
| 3 | smoke fails | `Result: FAILED` |
| 4 | no `KILN_BUILD_HOST` | `Result: FAILED`, says no Linux machine |
| 5 | merge conflict | `Result: FAILED`, no check runs |

- Case 1 also asserts exit 0 and that the stand-in got exactly `--on build --workspace --steps fmt,clippy,test,doctest,smoke`.
- Cases 2 and 3: the stand-in prints a `FAIL doctest` or `FAIL smoke` line and exits 1; that line is in `result.md`.
- Case 4: the copy of `merge-batch.sh` sits beside copies of the real `.github/scripts/*.sh`; `KILN_CHECK_SETTINGS` names an empty file; stand-in `cargo`, `ssh` and `gh` on `PATH`. `result.md` contains `no Linux machine`; the stand-in `cargo` was not called.
- Case 5: `result.md` says `- not run` under `Checks:`, and the stand-in was not called.
- Case 6: an untracked file in the repo: exit 2, `HEAD` unchanged, the stand-in not called.

## Steps
- [ ] Write the test; see cases 1 to 4 and 6 fail on their assertions.
- [ ] Change the clean-worktree test to `git status --porcelain` (untracked files count) and its message to say uncommitted or untracked changes. It still exits 2, before any merge.
- [ ] Replace the four `step` calls by one step named `check` that runs the command above. `step` runs its arguments directly; remove the `cargo` array and the header line about `KILN_CARGO` (the check scripts honour it themselves). The `Checks:` line stays `check exit N in S s`, the log is `check.log`, and a failure sets `check failed (log: ...)` in `Blocked`.
- [ ] Add `no Linux machine` to the pattern that picks error lines into `result.md`, and check that the per-step `FAIL` lines of `check.sh` match it.
- [ ] Leave waiting to `check.sh`: it waits for a busy or full build machine and for CI. Add no timeout and no second try.
- [ ] In "Agent loop" of `docs/phases/README.md`, say that the full set per merge batch is `bash .github/scripts/merge-batch.sh <branch[:title]>...`, which runs the command above; that it needs the Linux machine and is never green without it.
- [ ] Last: `bash .github/scripts/tests/run.sh merge-batch` prints only `ok` lines.

## Gate
Standard.

## Report
Standard.

## Out of scope
Changes to `check.sh`, `steps.sh` or the remote scripts; the form of `result.md` and `status.md`; the merge logic; pushing.

## Stop and report when
Standard. Also stop if `check.sh` with these arguments cannot report "no Linux machine" without starting cargo.
