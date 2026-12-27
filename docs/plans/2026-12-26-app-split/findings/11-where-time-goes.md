# Where the time of a sub-plan goes

## Answer

Judgment: the records read cannot split a sub-plan into coding, building, testing, slot wait and file wait; they give only idle time and three commit-bounded phases.

## Run wall time (counted from author dates; cause judged)

The run is `342b679..3696dbc`, 1227 minutes on 2026-12-25, times in UTC-6.

| Idle window | Minutes | Share | Cause |
|---|---|---|---|
| 02:20 to 10:02 | 462 | 38% | judged: plan written, waiting for the owner's go |
| 12:05 to 13:49 | 104 | 8% | paused by the owner |
| 17:40 to 18:39 | 59 | 5% | judged: waiting for the owner |
| Active | 602 | 49% | agents committing |

From the 10:02 start, idle is 163 of 740 minutes (22%).

Commits bound the windows.
`git log --format='%h %ad %s' --date=format:'%H:%M' 342b679..3696dbc`
```
41ccd4f 02:20 docs(plan): plan cards, bars, panels, Ghosts and speed in 47 sub-plans [skip ci]
db467ec 10:02 docs(plan): start the cards and bars run [skip ci]
e59cf48 17:40 docs(status): SP-16 built, nothing running [skip ci]
126ee39 18:39 docs(plan): resume the cards-bars run [skip ci]
```

The owner ended the second window.
`docs/plans/2026-12-25-cards-bars-panels-speed/STATUS.md:L37`
> - **User message:** 2026-12-25 "So, pick up where it left off from."

## Branch phases (counted; 49 `local/sp-*` branches, idle removed)

Each commit goes to the smallest branch holding it; merges are excluded.

`python -I an.py` (scratchpad script over `git log 342b679..3696dbc`)
```
build n 49 median 10 mean 18 max 67 sum 884
review+fix n 49 median 13 mean 15 max 58 sum 733
last->land n 49 median 13 mean 14 max 39 sum 664
reviewwait n 31 median 13 mean 15 max 35 sum 477
idle 625.0
```

| Phase | Bounds | Median min | Share of branch minutes |
|---|---|---|---|
| Build, lower bound | first commit to last commit before the first `fix` | 10 | 39% |
| Review and fix | that commit to last commit; 0 without a `fix` | 13 | 32% |
| Land | last commit to merge, including any clean review | 13 | 29% |

Judgment: 31 of 49 branches had fixes (`reviewwait` above is the gap before the first); branches overlap, so this is not wall time.

## Largest causes, in order (judged ranking)

Judgment: 1. Waiting for the owner, up to 625 minutes; `/dictator` exists, and I saw nothing planned against a late go.
Judgment: 2. Review, fix and landing, 61% of branch minutes.

Review also costs tokens.
`docs/speed-tracking.html:L65`
> "Tokens: 25-35% realistic combined (estimate, price ratios assumed). 50% would also need fewer review and fix rounds (review plus fix is 36% of weighted); 75% not reachable with the listed fixes.",

Rules against it exist.
`docs/phases/README.md:L98`
> - The builder gives the reviewer the check command and its result. The full set runs once per merge batch.

Judgment: 3. Dependencies, shared files and load, size unknown; findings 03 and 06 cover them, and the app-split spec (R-C1) plans test fixes.

Stacking builds was allowed mid-run.
`docs/plans/2026-12-25-cards-bars-panels-speed/STATUS.md:L33`
> - **User message:** 2026-12-25 "why can't we do more parallelization? if we built this app with parallelizing more heavily in-mind, would we be able to have done more iterations quicker? i'd like to get this changes and stuff out in a faster manner." (answered; builds may now start on top of a built, unlanded dependency, accepting merge work; ADR-0026 is suggested for a decision after the run)

Judgment: 4. Cargo slots; waits happened, minutes unknown.

The issue ledger counts them.
`docs/plans/2026-12-25-cards-bars-panels-speed/findings/AGENT-ISSUES.md:L6`
> | 7 | A full check waited for a free slot on the Linux build machine | fixed: the check script runs up to four at once |

Logging the wait was proposed.
`docs/CI-SPEED.md:L137`
> | Log slot wait and run time in the cargo wrapper | measurement only; slot waits are unknown | |

## CI

CI is not a large cause: five run-branch `ci` runs during the run took 31.5 minutes in total.

`python -I c2.py` (over `rtk gh run list --limit 40 --json ...`)
```
51896175260 2026-12-26T04:22:44Z success 6.8
51874578965 2026-12-26T01:01:22Z failure 4.5
51863359113 2026-12-25T23:20:09Z success 6.5
51847254245 2026-12-25T21:00:09Z failure 6.3
51823492344 2026-12-25T17:41:01Z success 7.3
runs 5 total min 31.5
```

Judgment: in seven runs read with `rtk gh run view <id> --json jobs`, jobs queued at most 0.1 minutes, except Windows smoke, which follows Windows tests.

## Agent hours, previous run

Command times predate this run.
`docs/CI-SPEED.md:L131`
> From session records of 12-21 to 12-24 (hours summed over parallel agents, permission waits included): polling loops 52 h, `gh run watch` and `view` 20 h, nextest 11 h, chained full sets 9 h. Polling had largely stopped by the end.

## Unverified

Coding, build and test time, and time before each first commit, are unknown.

Cargo-slot wait, file wait and merge effort in minutes are unknown.

Session transcripts were not read, though they may hold the missing split.

The build machine slot logs and the cargo wrapper were not read.

Author dates were taken as true; 9 of 330 commits differ from committer date by over a minute.

The `fix` prefix was not checked against review reports.
