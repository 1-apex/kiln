# Agent time in the run of 2026-12-25, from transcripts

## Answer

Judgment: checks are the largest cost of a sub-agent's time (61%), ahead of the model (17%); all shares below are counted by script, and the causes are judged groupings.

Every output block below comes from this one command.

`python -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/transcript_times.py`

Counted: 177 builder, fixer, reviewer and runner agents that name the plan and started inside the run.
`python -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/transcript_times.py`
```
agents 177 {'builder': 96, 'reviewer': 53, 'fixer': 24, 'runner': 4} excluded roles {'finder': 14, 'general-purpose': 14, 'designer': 1, 'researcher': 3}
total agent-minutes 2259.0
idle excluded min 1177.4
```
Idle means after a finished turn or report until the next message.

## Per agent kind (counted)

Medians in minutes; shares are of each kind's total.

| Kind | Wall | In calls | Between calls | Model share | Check share |
|---|---|---|---|---|---|
| builder | 16.4 | 13.8 | 2.2 | 15% | 61% |
| reviewer | 7.3 | 4.2 | 1.8 | 27% | 53% |
| fixer | 7.6 | 6.9 | 0.6 | 8% | 78% |
| runner | 9.1 | 8.3 | 0.3 | 6% | 74% |

## Largest causes, in order

| Cause | Minutes | Share |
|---|---|---|
| remote-check.sh and remote-bless.sh | 770 | 34% |
| cargo test, clippy, build, fmt, nearly all without ssh | 617 | 27% |
| model or permission between calls | 374 | 17% |
| other shell | 158 | 7% |
| sleeps and waits not overlapping a check | 127 | 6% |
| search and read | 106 | 5% |
| edits | 69 | 3% |
| git | 21 | 1% |

Judgment: coding (model, edits, search) is about 24% of agent time.

Counted: `nextest/test` alone took 527 minutes, and `cargo-slot.ps1` was never called.

## Slot waiting (counted, lower bound)

Queue time is the build machine's slot start minus the call time, less the usual offset; only runs whose output shows both lines count.
`python -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/transcript_times.py`
```
remote-check runs 223 {'remote-check all': 114, 'remote-check test': 95, 'remote-check fmt': 7, 'remote-check clippy': 6, 'remote-check smoke': 1}
with slot line 132 printed waiting 61 lane-busy 8 slots-busy 5
queued runs with slot line n=55 wait_total_min=151.6 median_s=59 max_min=17.4
step test: n=166 median_s=119.0 total_min=347.1 max_min=7.9 fail=54
full passing runs with all step lines 60 median_call_s 251 median_steps_s 229.5 median_residual_s 10
```

## Full set and reruns (counted)

`python -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/transcript_times.py`
```
full set runs 114 median_min 4.4 max_min 21.4 failed 20 unknown 16
check calls {'check calls': 675, 'passed': 490, 'repeat of same check by same agent': 353, 'unknown outcome': 97, 'failed': 88, 'repeat after failure': 59}
```

## Longest single waits (counted)

The longest check calls were a full set of 21.4 minutes and a background nextest of 18.8; the longest slot wait was 17.4, and no gap between calls exceeded 2 minutes.
`python -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/transcript_times.py`
```
between-call gaps n 5378 median_s 2.2 longest_min [2.0, 1.5, 1.4, 1.3, 1.2, 1.2, 1.1, 1.1]
longest calls (min, kind, role, background) [(177.2, 'other shell', 'builder', True), (175.0, 'search/read', 'builder', True), (113.2, 'other shell', 'builder', True), (28.4, 'other shell', 'builder', True), (22.4, 'other shell', 'fixer', True), (21.4, 'remote-check all', 'builder', True), (20.3, 'other shell', 'builder', True), (18.8, 'nextest/test', 'builder', True)]
```
Judgment: the background non-check calls over 100 minutes are watchers or late notices, and they are not counted as agent time.

Background checks are counted to their finishing notice.
`python -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/transcript_times.py`
```
backgrounded 255 of which checks 179 no finishing notice 1 calls without result 0
```

## Unverified

Waiting for a file, merge conflict work and local cargo lock waits could not be separated. Model time could not be split from permission waits. The coordinator session and the excluded agent kinds were not timed. Agents that never name the plan were left out. Check kinds are matched from command text, so a few calls may be misfiled. The contents of the other-shell calls, including a gate script, were not examined for cargo work. Rerun counts do not show whether code changed between runs.
