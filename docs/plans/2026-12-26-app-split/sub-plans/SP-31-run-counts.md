---
id: SP-31
title: Counts of this run
kind: docs
repo: kiln
model: sonnet
depends_on: [SP-30]
risk: none
status: done
---
## Goal
`docs/CI-SPEED.md` holds this run's counts beside the earlier run's, and the report says whether no test was lost on macOS and whether the run kept to its scope and order.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/SPEC.md`, requirements R-A4, R-D1, R-D2 and R-E4.
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/14-transcript-times.md`, sections "Answer" and "Full set and reruns".
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/transcript_times.py`: its header constants, `kind`, `load`, the start of `analyse`, and the statements that print "all checks" and "full set runs".
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/PLAN.md`, section "## Sub-plans".

## Files
- Modify: `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/transcript_times.py`
- Modify: `docs/CI-SPEED.md`
- Create: `docs/plans/2026-12-26-app-split/`, a copy of the plan folder
- Modify: `STATUS.md` (one pointer line to the counts, nothing else)

## Interfaces
None.

## Tests
Checks:
- R-E4: beside 114 full runs (by builders, fixers and reviewers) and 61% of agent minutes in checks, the same two figures for this run, with the number of agents counted.
- R-A4, macOS: every test name of the last green `ci` run on `main` before this plan is in the macOS test jobs of a `ci` run started by hand on the pushed branch of the last batch (`rtk gh workflow run ci.yml --ref <that branch>`, decisions 044 and 050: a draft pull request skips macOS). Compare the last `::` segment of each `PASS` line, sorted with duplicates kept, all three shards together. No name may be only in the "before" list; new names are expected.
- R-D1: every merge in `git log --merges --format="%h %s" origin/main..run/2026-12-26-app-split` is a sub-plan of this plan or `local/card-minors` (also list any other commit made directly on the run branch).
- R-D2: each sub-plan was merged after those it depends on, and no sub-plan of a later step (the "Step N" titles) was merged before all of an earlier step's, except as listed in your report.
- Name (decision 048): a search of the committed copy for the build machine's name finds nothing; the pattern is read from the local settings file, not typed here or in the report. The copy reads "the build machine" where the name was.

## Steps
- [ ] The script has this earlier run built in (`START`, `END`, the two marker strings in `load`, the `remote-check` patterns). Add options `--start`, `--end` and `--mark` whose defaults are today's values, and count `check.sh`, `bless.sh` and `merge-batch.sh` calls among `CHECKS` with their own kinds. A full run is a `check.sh` call without `-p` and without nextest arguments whose steps include `test`; print that count, and how many of them have `--workspace`. Run without options before and after the edit: the output is the same.
- [ ] Run it: `python3 -I <script> --start <first commit of the run branch, UTC> --end <now, UTC> --mark app-split`. It reads the transcripts under `~/.claude/projects/C--Development-kiln` and prints counts only; put no transcript text anywhere.
- [ ] Get the two CI runs with `rtk gh run list --workflow ci.yml`; take names from `rtk proxy gh run view <id> --log`, filtered to macOS test jobs and `PASS [` lines. Keep the logs in a temp folder.
- [ ] Run the two `git log` checks.
- [ ] Write a short table into `docs/CI-SPEED.md` (before, this run, command) and the pointer line in `STATUS.md`.
- [ ] Commit locally: `docs(ci): counts of the app split run`. No push. Check with `rtk git diff --stat HEAD~1` that only the two repo files (and the plan script, if tracked) changed.
- [ ] Copy the plan folder `C:/Development/kiln/docs/plans/2026-12-26-app-split` into the worktree's `docs/plans/` and commit it (its `.gitignore` keeps `QA.md` out). First check the copy for a user name, an e-mail address or a home folder (`Users/`), and replace a home folder by `~`. Check that `rtk git status` shows no `QA.md` and that the shape tests pass.
- [ ] In the copy only, replace the build machine's name by "the build machine" (decision 048). Take the name from the local settings file (decision 045), not from any plan file or log; write it nowhere. Then run the search in Tests.

## Gate
Standard.

## Report
Standard. Also the two figures, the macOS result and the R-D1 and R-D2 results.

## Out of scope
Pushing, marking the pull request ready, merging it, rerunning a failed CI job, changing any code under `crates/` or `.github/`.

## Stop and report when
Standard. Also: the run started by hand has no macOS test jobs, a test name is missing, or no transcript matches.
