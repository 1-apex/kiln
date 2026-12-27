# Speed-ups on the machine side: code change to merged pull request
Date 2026-12-26. Read-only. No builds, tests or benchmarks were run. Code read at `origin/main` (0ea3819); the local checkout is older.
Times are minutes unless marked s. [M] measured, [C] calculated from measured times, [G] guess.
CI data: `gh run list` and `gh run view <id> --json jobs` for `ci` runs created since 12-26 21:40 UTC; 23 finished runs for the run-level figures.
## 1. Where a pull request's minutes go
Per job, median / max. "Start" is run creation to job start, so it holds both queue time and waiting for `needs`.

| job | n | start | run | largest steps (median / max, s) |
|---|---|---|---|---|
| lint macOS (hosted) | 25 | 0.1 / 9.4 | 1.4 / 1.9 | cache 15/21, clippy 42/59 |
| lint Ubuntu | 26 | 0.0 / 6.4 | 1.8 / 4.2 | clippy 18/49, script tests 77/90 |
| lint Windows | 24 | 0.0 / 7.2 | 3.1 / 10.0 | clippy 18/35, script tests 147/560 |
| test macOS 1/3 | 20 | 0.1 / 7.0 | 4.8 / 5.6 | cache 45/64, test 205/262 |
| test macOS 2/3 | 20 | 0.1 / 9.8 | 5.8 / 7.8 | test 265/328 |
| test macOS 3/3 | 21 | 0.1 / 9.5 | 5.8 / 6.5 | test 263/303 |
| test Ubuntu | 25 | 0.0 / 6.4 | 2.4 / 5.0 | build tests 33/88, test 112/209 |
| test Windows | 23 | 0.0 / 6.4 | 4.0 / 8.1 | set up job 8/65, build tests 49/93, test 178/338, smoke build 22/53 |
| smoke macOS | 24 | 0.1 / 6.5 | 2.6 / 3.5 | cache 42/57, build 67/95, smoke 29/34 |
| smoke Ubuntu | 26 | 0.0 / 6.4 | 1.1 / 3.1 | build 24/155, smoke 26/47 |
| smoke Windows (hosted) | 23 | 4.1 / 11.3 | 0.6 / 0.7 | starts after test Windows (E1) |

| run-level fact [M] | value | source |
|---|---|---|
| run wall, creation to last job end | ready pull request mostly 5.6 to 6.9, some 8.3 to 10.2; draft (8 jobs) 4.3 to 5.0; `main` push 5.5 to 17.6 | run jobs JSON |
| critical path of a ready pull request | usually a macOS test shard (cache about 50 s, compile 60 to 110 s, tests 100 to 200 s); lint Windows last in three runs, smoke Windows in several | step times |
| overlap with another run (correlation only) | 11 overlapped runs: median wall 8.6; 12 runs alone: 5.9 | job times |
| test step, alone against overlapped, median s | Windows 161 / 237, Ubuntu 96 / 132; Windows script tests 127 / 170, max 311 / 560 | step times |
| macOS queue | start up to 9.8 (run 52026981673, a `main` run); a ready run has 5 macOS jobs, the account runs 5 at once (E1, E7) | job times |
| `main` repeats tested work | 27 of 30 recent merge commits have the pull request head's tree (all but #21, #31, #32) | `git rev-parse <merge>^{tree}` against `<merge>^2^{tree}` |
## 2. Where a local check's minutes go (existing notes only)
| fact | value | evidence |
|---|---|---|
| share of builder time in checks (12-25 run) | 61%: remote 770 min, local cargo 617 min [M] | E2 |
| slot waits | 55 queued runs, 151.6 min, median 59 s, max 17.4 min [M] | E3 |
| full passing runs | median call 251 s, steps 229.5 s [M] | E3 |
| warm sccache, full workspace, build machine | clippy 82 s, test step 501 s (tests 361 s), 1331 s in all, about 12 min waiting while CI ran [M], one instance | E4 |
| one edit, one crate's tests | 11.6 s before the app split, 2.5 s after [M]; already gained | E5 |
| waiting on CI | `check.sh` skips a machine while any of its CI runners is busy, lint and smoke included | E8 |
| dirty tree | checked on the PC only; only commits go to the build machine | E8 |
| link time alone | not measurable from the logs read | none |
## 3. The two machines
| | the PC | the build machine |
|---|---|---|
| CPU | Ryzen 7 7800X3D, 8 cores / 16 threads | Ryzen 9 6900HX, 16 threads |
| memory | 31.2 GB, 13.5 free | 27 GB, 24 available at that moment, swap 1 of 24 GB used |
| disks | NVMe 2 TB and SATA SSD 224 GB; C: 265 GB free; D: 223 GB free and empty | SSD 444 GB, 163 free |
| CI runners | 3 Windows (`kiln-windows`) | 5 Linux (`kiln-linux`) |
| load when queried | 90% (9 cargo, 9 rustc processes, no runner job) | 16.2 to 41.8 over 16 threads |

| fact | value | source |
|---|---|---|
| runners | all 8 online and idle when queried | `gh api repos/{owner}/{repo}/actions/runners` |
| cargo jobs | Windows runners 4, check slots 4, Linux setup script sets none; live Linux runner environment not checked | E9 |
| most cargo jobs on the PC's 16 threads | 3 x 4 + 4 x 4 = 28, before agents [C] | E9 |
| PC worktrees | 43 folders under `.claude/worktrees`, 27 with `target/`, 312 GB, largest 54.3 GB; main `target` 1.4 GB; sccache 8.7 of 30 GB | folder size query |
| build machine | 16 check lanes 143 GB, runner folders 110 GB; sccache installed and a CI sccache service running, but no `SCCACHE` or `RUSTC_WRAPPER` line in the runners' `.env` files | read-only ssh query |
| unused | D: on the PC | disk query |
| antivirus | real-time protection on; exclusions not readable without administrator rights; the runner setup excludes the runner folder | E9 |
## 4. The largest speed-ups, largest first
| # | change | gain | basis | cost and risk | confidence |
|---|---|---|---|---|---|
| 1 | `check.sh`: hold back only while a CI job on that machine is in its `test` step, not while any runner is busy (E8; job steps and runner names are in the jobs API) | up to about 12 min on a check started during CI | [M] one instance | script and script tests; more load, so CI tests may slow or fail; no money, no admin | medium |
| 2 | macOS tests only on `main` | about 2.3 min per ready pull request that runs alone (7 runs, range 1.1 to 3.7); frees 3 of 5 macOS slots | [C] | macOS breaks are found after merge; the ruleset requires these checks, so the user must change it | medium |
| 3 | On a `main` push whose tree equals the tested head tree, skip the steps of the Linux and Windows jobs (a first step per job; no new job) | up to about 2.7 min on a pull request that would overlap a `main` run; a full self-hosted load per merge freed | [C] from the correlation in section 1 | workflow edit; must also require a green run on that head (admin bypass exists); 3 of 30 merges still test | medium-low |
| 4 | Windows "script tests" step (E1) only when `.github/` changed | 2 of 23 runs would have been 4.0 and 1.3 shorter, the rest unchanged; 2.5 min of a Windows runner per run (median) | [C] | a step condition; a script break from outside `.github/` would show later | high |
| 5 | Only one ready pull request at a time; keep the next stacked one draft until the first merges (open now: #36 and #37, both ready) | avoids macOS queueing, up to 9.8; typical start delay is 0.1 | [M] max, gain [C] | no code; the draft must still be marked ready, then run | medium |
| 6 | Set `CARGO_BUILD_JOBS` (4 to 6) for the Linux runners, as Windows does | not measurable now; aims at load 42 on 16 threads | [G] | needs sudo on the build machine; a lone job compiles slower | low |
| 7 | Commit before running the check, so both machines can take it | not measurable | [G] | none beyond habit; extra local commits | medium that it helps |
| 8 | Build the Windows smoke binaries in lint Windows and let smoke Windows need that job | at most about 0.6 to 1 min, only when smoke Windows ends last | [C] | workflow edit; lint Windows gets longer (do #4 first); job names unchanged | low |

Correction: docs-only pull requests need no admin bypass. #38 (`ff70c37`) made them run all jobs; E6 describes the state before it.
## Honest answers
**Mac runner:** gain not measurable. It could remove most of the 2.3 min by which macOS extends a ready run, only if it is as fast as the other machines; one runner would run the 3 shards one after another unless they are merged. Costs money, upkeep and a second self-hosted security surface. Not first.\
**macOS tests only on `main`:** the biggest sure wall-time cut in CI (#2). The price is real: a red `main` on macOS.\
**Windows sccache:** not worth it now. Windows runners keep `target/`, and the sampled logs compiled 2 to 5 crates; "build the tests" is 49 s median. It would help after toolchain or lockfile changes and for new PC worktrees (the PC check already uses sccache). The handoff says it probably needs an administrator (E10, unverified).\
**Merge queue:** no. It adds a queue run per merge unless it replaces the `main` run. I believe GitHub offers it only to organisation-owned repositories (unverified here).\
**Skipping the `main` run:** yes for Linux and Windows (#3). macOS caches are saved only by `main` runs (E1), so skipping macOS there needs another cache rule.\
**Fewer or faster tests:** no evidence that removing tests is safe. Time goes to about 2100 tests; in slow runs up to 32 were flagged slow (run 52025763483, Windows 298 s). The load-sensitive ones are listed in the run 4 handoff; fixing them saves reruns, not measured.\
**Faster linker:** no. `rust-lld` gave "nothing measurable on top of line tables" (E11). `mold` on Linux was not tried; no gain claimed.\
**More runners:** no. Both machines are already loaded, and self-hosted queue time is near zero at the median. The queue that hurts is GitHub's macOS limit.
## 5. Looks slow, not worth changing
| item | why not | evidence |
|---|---|---|
| clippy, fmt | clippy median 18 s self-hosted, 42 s macOS | section 1 |
| doctests | CI no longer runs them | E1 (no doctest step found) |
| debug info | already `line-tables-only` | E11 |
| `cargo nextest archive` for macOS shards | estimated slower, 6.6 against 5.7 | E11 |
| sccache in CI while `target/` survives | not needed | E11 |
| per-commit record of passed checks | 5.6 step-minutes in a whole run | E12 |
| deleting lanes and `target/` (unmerged ephemeral builds work) | frees disk; warm-cache `-p kiln-core` test step still 180 s, tests 148 s | E4 |
| removing old PC worktrees | frees up to 312 GB; speed gain not measurable | section 3 |
| the test lock between runners (8bbfd66) | without it tests failed: 3 Linux jobs at once, 6 of 6 failed | E7 |
## Runner count
**Safe count: 2 on each machine** (of 3 on the PC, 5 on the build machine). Nothing was changed: no service stopped; this task is read-only and auto mode bars stopping programs the agent did not start.
Test step time by other CI jobs on the same machine, time-averaged, runs since 12-26 12:00 UTC, with and without the #32 lock (E13) [M]. "Jobs" is the test job plus the others; the grouping is approximate.

| jobs at once | PC: test runs / failed | build machine: test runs / failed, median s |
|---|---|---|
| 1 | 8 / 0 | 13 / 1 (see below), 76 to 100 |
| 2 | 18 / 0 | 13 / 0, 88 to 96 |
| 3 | 21 / 5 (4 before the lock, 1 after) | 7 / 1, 143 to 145 |
| 4 or more | no sample | 12 / 7, 111 to 482; 6 of 6 failed before the lock |

The lock is not enough, because builds, lint and smoke run beside the locked test. After #38, run 52038199253 had 3 Linux jobs and its test failed (2 timeouts, 1 timing test), with lint, test and smoke taking 8.6, 7.2 and 8.8 min (E14) [M]. That load caused it is inferred.\
The 1-job failure (the build machine-3, 01:39, 388 s) really had the `spike` job beside it on the build machine-1 (E15), which E13 does not count. So 2 jobs has one failure that load cannot be ruled out for (a process-kill test). Before the lock, 2 jobs had none.\
Inferred, not measured: that 2 runners stay safe with `check.sh` also building there (it only holds back new builds while a runner is busy), with #38's cold builds, or with the delete step. Delete steps seen: 0 to 24 s; 480 s unverified. Samples are small, and the PC's one failure with 3 jobs after the lock is not proven to be load.

**Cost with nine pull requests open [C]**, ignoring `needs` and hosted jobs. PC: 6 to 9 runner-minutes each, so 27 to 41 min on 2 runners against 18 to 27 on 3. Build machine: 5 (before #38, alone) to 25 (after, 3 at once) each, so 24 to 111 min on 2 against 10 to 44 on 5. The lock already runs tests one at a time (9 x 1.5 to 6.5 = 14 to 58 min), so extra runners mostly build beside a test or wait, and a wait fails after 30 minutes.

**Commands** (run when the runner shows `busy` false: `gh api repos/arenalkyle/kiln/actions/runners`; with a queue that may be only after it drains). Registrations and files stay.
PC, administrator PowerShell (service name checked):
`Stop-Service actions.runner.arenalkyle-kiln.kiln-win-3; Set-Service actions.runner.arenalkyle-kiln.kiln-win-3 -StartupType Disabled`
Undo: `Set-Service actions.runner.arenalkyle-kiln.kiln-win-3 -StartupType Automatic; Start-Service actions.runner.arenalkyle-kiln.kiln-win-3`
Build machine (unit names unverified; check with `systemctl list-units 'actions.runner.*'`):
`sudo systemctl disable --now actions.runner.arenalkyle-kiln.the build machine-{3,4,5}.service`
Undo: `sudo systemctl enable --now actions.runner.arenalkyle-kiln.the build machine-{3,4,5}.service`
**Labels:** `ci`, `package` and `spike` ask for `kiln-windows`, `kiln-linux` and hosted images (E16). All 8 runners were online and busy at 01:58 UTC; after the commands, 2 per label stay.
## Needs the user
For #2, accept that macOS is tested after merge, and change the ruleset. For #3, accept that `main` is trusted from the pull request run. For #6, run the change on the build machine with sudo.
## Unverified
Disk type of C:, Defender exclusions, scanning of worktree `target/` folders, the live Linux runner job count, GitHub's merge queue rules and whether Windows sccache needs an administrator were not checked.
## Evidence
E1. `git grep -n -E "script tests|tests/run.sh|save-if:|needs: test-windows|5 macOS jobs" 0ea3819 -- .github/workflows/ci.yml`
```
107,217,317,435: save-if: ${{ github.ref == 'refs/heads/main' }}
125: - name: script tests
128:   run: bash .github/scripts/tests/run.sh
144: # the 5 macOS jobs GitHub runs at once. A draft pull request leaves them out; ...
468:     needs: test-windows
```
E2 Time in checks: `docs/plans/2026-12-26-app-split/findings/14-transcript-times.md:L35-36`
> | remote-check.sh and remote-bless.sh | 770 | 34% |
> | cargo test, clippy, build, fmt, nearly all without ssh | 617 | 27% |
E3 Slot waits and full runs: `docs/plans/2026-12-26-app-split/findings/14-transcript-times.md:L55`
> queued runs with slot line n=55 wait_total_min=151.6 median_s=59 max_min=17.4
`docs/plans/2026-12-26-app-split/findings/14-transcript-times.md:L57`
> full passing runs with all step lines 60 median_call_s 251 median_steps_s 229.5
E4 Ephemeral builds notes: `docs/plans/2026-12-26-app-split/findings/ephemeral-builds-notes.md:L26`
> test step 180 s, of which the tests 148 s.
`docs/plans/2026-12-26-app-split/findings/ephemeral-builds-notes.md:L29`
> 1331 s in all, of which about 12 min waiting while CI ran on the build machine.
E5 App split timing: `docs/plans/2026-12-26-app-split/HANDOFF-RUN4.md:L12`
> median 11.601 s to 2.481 s
E6 Docs-only pull requests: `docs/plans/2026-12-26-app-split/HANDOFF-RUN4.md:L74`
> A docs-only pull request starts no CI (`paths-ignore`) and so stays blocked by the required checks
E7 Load and the macOS limit (reported, likely before the test lock): `docs/plans/2026-12-26-app-split/HANDOFF-RUN4.md:L75`
> (5 at once per account). Linux tests 82 s alone, 143 s with 2 jobs, 330 to 408 s with 3 (6 of 6 failed)
E8. `git grep -n -E "busy_runners|status --porcelain|run_on here" 0ea3819 -- .github/scripts/check.sh`
```
157: if [ -n "$build" ] && [ -n "$(busy_runners ${KILN_BUILD_RUNNERS:-})" ]; then
172: if [ -n "$pc" ] && [ -n "$(busy_runners ${KILN_PC_RUNNERS:-})" ]; then
220: [ -z "$(git status --porcelain)" ] || dirty=1
236:             run_on here || code=$?
```
E9. `git grep -n -E "CARGO_BUILD_JOBS|Add-MpPreference" 0ea3819 -- .github/scripts` (no match in `setup-linux-runners.sh`)
```
remote-slot.sh:36:  ... CARGO_BUILD_JOBS=4 NEXTEST_TEST_THREADS=4 ...
slot.sh:14: export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" ...
setup-windows-runners.ps1:43: try { Add-MpPreference -ExclusionPath $Root } ...
setup-windows-runners.ps1:117: ... "CARGO_BUILD_JOBS=$BuildJobs", ...
```
E10 Windows sccache: `docs/plans/2026-12-26-app-split/HANDOFF-RUN4.md:L84`
> Windows sccache (probably needs an administrator on the runner machine).
E11. `git grep -n -E "rust-lld|sccache in CI|line-tables-only|cargo nextest archive" 0ea3819 -- docs/CI-SPEED.md`
```
92: `debug = "line-tables-only"` for dev and test (clean build 369 to 239 s ...
102: - **`rust-lld`:** nothing measurable on top of line tables [M].
103: - **sccache in CI:** not needed once `target/` survives.
167:   - Build once and share (`cargo nextest archive`): not done. ... about 6.6 against 5.7 ...
```
E12 Repeated checks: `docs/plans/2026-12-26-app-split/findings/15-same-commit-repeats.md:L7`
> would have skipped 13 of the 496 remote step-runs with a known commit (5.6 step-minutes)
E13. Job data: `gh api "repos/arenalkyle/kiln/actions/runs/<id>/jobs?filter=all"` for the last 80 `ci` runs, with each test log's nextest `Summary` line (scratch script, not kept in the repository)
E14. `gh api "repos/arenalkyle/kiln/actions/runs/52038199253/jobs"` (start and end, UTC) and job 160906122629's log
```
lint (ubuntu-latest) the build machine-1 success 01:45:53 01:54:31
test (ubuntu-latest) the build machine-3 failure 01:45:54 01:53:07
smoke (ubuntu-latest) the build machine-5 success 01:45:54 01:54:44
Summary [ 332.648s] 2141 tests run: 2138 passed (35 slow), 1 failed, 2 timed out, 5 skipped
```
E15. `gh api "repos/arenalkyle/kiln/actions/runs/52038199331/jobs"`
```
ubuntu-latest the build machine-1 success 01:29:26 01:45:24
```
E16. `git grep -n -E "kiln-windows|kiln-linux" origin/main -- .github/workflows` (lines cut)
```
ci.yml:38: ) && (matrix.os == 'windows-latest' && 'kiln-windows' || 'kiln-linux') || matrix.os }}
ci.yml:290: ) && 'kiln-windows' || 'windows-latest' }}
package.yml:252: ) && 'kiln-linux' || 'ubuntu-24.04' }}
spike.yml:33: ) && (matrix.os == 'windows-latest' && 'kiln-windows' || 'kiln-linux') || matrix.os }}
```
