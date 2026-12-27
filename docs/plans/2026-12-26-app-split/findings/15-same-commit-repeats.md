# Repeats of a passed check on the same commit

## Answer

Judgment: 353 is not what a per-commit record saves; the measured remote saving is small, and local calls cannot be judged.

Replacement sentence for the spec: "A per-commit record would have skipped 13 of the 496 remote step-runs with a known commit (5.6 step-minutes), counting passes by any agent (2 by the same agent); 254 of the 353 repeated calls were local, with no known commit."

Every output block below comes from this one command.

`python -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/same_commit.py`

A repeat means the same commit, step and, for tests, nextest arguments.
`C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/same_commit.py:L262-263`
> def key(r, s):
>     return (r["sha"], s, r["args"] if s == "test" else ())

A pass counts only if its run finished before the repeat started.
`C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/same_commit.py:L280-281`
>             done = [p for p in same if p["end"] <= r["start"]]
>             passed = [p for p in done if p["steps"][s][0] == "PASS"]

## 1 to 3. Remote runs

The commit is known for 193 of 230 remote invocations.
`python -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/same_commit.py`
```
remote invocations 230 sha known 193 sha unknown 37 {'header': 148, 'done/HEAD line': 45}
sha-known invocations with no step line 22 distinct shas 144
step-runs with known sha 496 step minutes 424.0 | step-runs with unknown sha 36
```

By the same agent, 2 step-runs (0.4 minutes) repeated a pass, 1 (2.1 minutes) reran a failure, and 179 (136.9 minutes) repeated a step on another commit.
`python -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/same_commit.py`
```
== scope: same agent
  after-FAIL rerun, result now FAIL: n=1
  of those, result now PASS: n=2
1 after PASS: n=2 step_min=0.4
2 after FAIL only: n=1 step_min=2.1
3 same agent ran step+args before, only on other sha: n=179 step_min=136.9
first run: n=314 step_min=284.6
invocations fully skippable 0 call_min 0.0 partly skippable 1
```

By any agent, 13 step-runs (5.6 minutes) repeated a pass and all passed again; 2 whole invocations (13.5 call minutes, 8.2 of them waiting for a slot) would not have been needed.
`python -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/same_commit.py`
```
== scope: any agent
  after-FAIL rerun, result now FAIL: n=1
  of those, result now PASS: n=13
1 after PASS: n=13 step_min=5.6
2 after FAIL only: n=1 step_min=2.1
3 same agent ran step+args before, only on other sha: n=178 step_min=134.2
after-PASS step-runs by step {'clippy': 3, 'fmt': 3, 'build': 3, 'test': 2, 'smoke': 2}
invocations fully skippable 2 call_min 13.5 partly skippable 3
fully skippable: with slot line 2 queued 2 slot wait_min 8.2
```

The 353 calls split as follows.
`python -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/same_commit.py`
```
old repeat figure 353 {'local, commit unknown': 254, 'remote, no requested step had passed on this sha': 75, 'remote, sha unknown': 20, 'remote, sha known, no step line': 3, 'remote, some steps already passed on this sha': 1}
```

## 4. Full-set runs

Each pair is (calls, minutes); "chained" means one command running both clippy and tests.
`python -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/same_commit.py`
```
remote all {'builder': (80, 435.4), 'reviewer': (12, 66.7), 'fixer': (22, 124.2), 'runner': (1, 7.0)} total 115 633.4
remote chained {'builder': (0, 0.0), 'reviewer': (1, 0.5), 'fixer': (0, 0.0), 'runner': (0, 0.0)} total 1 0.5
local chained {'builder': (23, 80.7), 'reviewer': (10, 53.3), 'fixer': (2, 10.4), 'runner': (1, 1.2)} total 36 145.7
```

Judgment: narrowing could touch up to these 152 calls and 779.6 call minutes, which include waiting, so it is a ceiling and not a saving.

## Hand check

Three random after-pass samples held in the transcripts: the same commit, and the earlier step passed before the repeat call began.
`python -I C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/replay/same_commit.py`
```
earlier agent-a748d18260eee1e67.jsonl call L255 21:40:10 result L271 21:46:27 == clippy PASS exit=0 secs=9 | done sha=331ccc7fe5ec25829e7eade908f6d9efa37e0877 exit=0
repeat agent-a7ca478d00be45579.jsonl call L73 21:47:41 result L97 21:54:49 sha=331ccc7fe5ec25829e7eade908f6d9efa37e0877 steps=all | == clippy PASS exit=0 secs=1
earlier agent-adb155baa4c8f79ae.jsonl call L153 21:36:06 result L154 21:36:57 sha=3e21488fdaabd3c0cedd2c7a78463267194f64c0 steps=clippy | == clippy PASS exit=0 secs=4 | done sha=3e21488fdaabd3c0cedd2c7a78463267194f64c0 exit=0
repeat agent-a234ad58ff7bddc8f.jsonl call L71 21:40:34 result L94 21:46:19 == clippy PASS exit=0 secs=1
earlier agent-a8bc27a4fc69cf1de.jsonl call L439 21:48:43 result L440 21:51:44 sha=97f14397db7ddf3932945fcaf8065c1b5ee8d50f steps=all | == build PASS exit=0 secs=6
repeat agent-ac203532bc98c0717.jsonl call L128 21:54:56 result L226 22:01:45 sha=97f14397db7ddf3932945fcaf8065c1b5ee8d50f steps=all | == build PASS exit=0 secs=0 | done sha=97f14397db7ddf3932945fcaf8065c1b5ee8d50f exit=0
```

The second repeat's commit is in its header line.
`~/.claude/projects/C--Development-kiln/307c03fa-e7a4-4b02-887a-7fd849cb804c/subagents/agent-a234ad58ff7bddc8f.jsonl:L84`
> sha=3e21488fdaabd3c0cedd2c7a78463267194f64c0 steps=all

Judgment: the sampled repeats took 0 to 1 seconds for the step, so cargo's cache already made them cheap.

## Unverified

The 37 invocations without a known commit, with their 36 step-runs, could hide further repeats, as could the 22 with no step line, so the counts are lower bounds.

Commits and output were matched to calls by the script's reading of log files and task output; only the three samples were checked by hand.

Checks by the main session and by agent kinds outside the 177 were not counted, nor were bless runs.

Local calls have no trustworthy commit, so their repeats are unknown.
