# 036: Defaults from the final spec breaker
**Status:** decided
**Decision:** Set by the General, not by the owner:
- A merge batch waits for the Linux machine; without one it is never green.
- A narrowed run compares with the newest shared commit with `main`, uncommitted and untracked files included, and always runs the tests that check the repo's shape. With no such commit it runs the workspace.
- Uncommitted changes are checked on the PC only. A committed change to Windows-only code or phone browser tests is checked on both machines.
- When the build machine fails before cargo starts, the run moves to the PC and says why. A cargo failure is reported, not run again.
- The local setting lists the runners that belong to each machine; an empty list never waits. CI jobs get a time limit of 60 minutes, against hung ones. A build may wait out several jobs, and says so.
- CI uses the lockfile as committed. Its result is red on a draft. `[skip ci]` is not used on pull request branches.
- The rules for `main` are set when the plan's own pull request (now the last batch's, decision 050) shows the result, before its merge.
- R-C7 belongs to step 1 and R-A7 to step 2.
**Why:** Each closes a gap and changes nothing a user sees.
**Rejected:** a separate first pull request for the CI job; one per run is the rule (that rule is replaced by decision 050)
**Affects:** SPEC.md R-C3, R-C5, R-C6, R-C7, R-E1, R-E2, R-E5, R-E7; decisions 026, 030.
