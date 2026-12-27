---
id: SP-07
title: CI goes first
kind: code
repo: kiln
model: sonnet
depends_on: [SP-06]
risk: concurrency
status: done
---
## Goal
`check.sh` starts no new build on a machine while one of Kiln's CI jobs runs there.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/SPEC.md`: R-C5, R-C7.
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/tests/TEST-PLAN.md`: "ci-first".
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/PLAN.md`: "Interfaces".
- `.github/scripts/check.sh`, `.github/scripts/tests/overflow.sh`.
- `docs/phases/README.md`: "## Agent loop". `docs/CI.md`: "## Where jobs run" and the settings file section.
- `.github/workflows/ci.yml`, `package.yml`, `spike.yml`: only the `runs-on` lines (grep, with a few lines after).

## Files
- Modify: `.github/scripts/check.sh`, `docs/phases/README.md`, `docs/CI.md`
- Test: `.github/scripts/tests/ci-first.sh`
- Notes: `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/SP-07-notes.md`

## Interfaces
- Consumes: `check.sh [-p <crate>]... [--workspace] [--steps <step,...>] [--on auto|here|build] [-- <nextest args>...]` from SP-04
- Consumes: `KILN_CHECK_SETTINGS` from SP-05
- Consumes: `KILN_BUILD_HOST` from SP-06
- Produces: `busy_runners <runner name>...`
- Produces: `check.sh [-p <crate>]... [--workspace] [--steps <step,...>] [--on auto|here|build] [-- <nextest args>...]`
- Produces: `KILN_BUILD_RUNNERS`
- Produces: `KILN_PC_RUNNERS`

Decisions:
- `busy_runners` (function in `check.sh`): prints those of the given names that are busy, from
  `gh api "repos/{owner}/{repo}/actions/runners" --paginate --jq '.runners[] | select(.busy) | .name'`
  with a 15 s limit (`timeout 15`). Prints nothing when `gh` fails, is absent or does not answer in time: the run then starts.
- `KILN_BUILD_RUNNERS` and `KILN_PC_RUNNERS`: names separated by spaces, from the settings file. An empty list asks nothing and never waits.
- Asked before each try of a machine, in the loop SP-06 built. A busy machine is skipped and its slots are not touched (no `slot.sh`, no `remote.sh`). When it waits, the message says that CI runs there. This holds for `--on here`, `--on build` and each side of a both-machines run.
- A build already running finishes. No runner is paused or changed.
- `merge-batch.sh` is not edited: it waits the same way once it runs `check.sh` (SP-09).
- The Linux runners' names carry the build machine's name: they go only into the local settings file, never into a tracked file, a test or the notes.
- `docs/phases/README.md`: replace the line "While CI runs on the self-hosted runners, the same PC starts no other cargo run." with what happens now: `check.sh` starts no new build on a machine while one of Kiln's CI jobs runs there; a build already running finishes; no runner is paused; cargo outside `check.sh` is not used to get round it.
- `docs/CI.md`: add the two runner settings to the settings file section (example names made up, such as `kiln-win-1 kiln-win-2 kiln-win-3`); state that Windows and Linux CI run on the owner's runners and macOS on GitHub's, with two exceptions on GitHub's: pull requests from other people, and the Windows GUI smoke until the new machine is there.
- R-C7 review: `ci.yml`, `package.yml` and `spike.yml` must already route that way; change nothing if they do. A job that does not: report it.

## Tests
`.github/scripts/tests/ci-first.sh`: the set-up of `overflow.sh`, plus a stand-in `gh` first on `PATH` that prints the busy names it is told to and logs its calls; runner names from variables. (R-C5)

| Case | GitHub's answer | Expected |
|---|---|---|
| 1 | build runner busy | runs here |
| 2 | PC runner busy, build slots taken | waits, says CI |
| 3 | both busy, then idle | waits, then runs on the build machine |
| 4 | `gh` fails | runs at once |
| 5 | busy, runner lists empty | runs at once |
| 6 | a runner of another machine busy | runs at once |

- Case 1 also asserts that `remote.sh` was not called.
- Case 5 also asserts that `gh` was not called.

## Steps
- [ ] First, before building: prove that busy runners show. Wait for the CI run of the first batch's draft pull request (PLAN.md "Execution"): poll `gh run list --branch <that batch's branch> --status in_progress` in short calls, 30 minutes at most. While it runs, call the `gh api` line above, read-only. Note the time and how many runners showed busy, without names. You push nothing and start no run; if none runs in time, or a running self-hosted job does not show as busy, stop and report (the fallback design is `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/19-runner-sharing.md`).
- [ ] Write `ci-first.sh`; it fails.
- [ ] Add `busy_runners` and its use to `check.sh`; cases 1 to 6 print `ok`.
- [ ] Change the two documents; check the three workflows' `runs-on`.
- [ ] Last: `bash .github/scripts/tests/run.sh` and `bash .github/scripts/check.sh` pass.

## Gate
Standard.

## Report
Standard.

## Out of scope
Runner setup scripts, workflow changes, lock files on runners, `merge-batch.sh`.

## Stop and report when
Standard. Also: the first step cannot be proven.
