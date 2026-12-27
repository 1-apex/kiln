# Speed-ups: the human and agent side (app-split run)

Snapshot: 2026-12-27 about 00:48 UTC. All times UTC. Builds, CI, machines and hardware are covered elsewhere.

## Sources and limits

- Transcripts of this config folder: run 1 (session cf7c, 08:00-10:27), run 3 (dc78, from 20:27). 132 sub-agents, 3,744 tool calls.
- Grilling, planning and run 2 are not in these transcripts. Their times come from file times and commit times, so they are approximate.
- Token counts: "new" = input + cache write + output; "reread" = cache read.
- Scripts: `an.py`, `b.py`, `c.py`, `d.py` in the session scratch folder `speedup-process` (temporary).

## 1. Timeline

| Stage | Window | Hours | Basis |
|---|---|---|---|
| Grilling | 06:31-07:20 | 0.8 | first findings file to last QA.md write |
| Planning | 07:20-08:00 | 0.7 | sub-plan and test-plan file times |
| Run 1 (layers 1-4) | 08:00-10:27 | 2.4 | transcript |
| Waiting for the user | 10:27-about 18:00 | 7.5 | no agents, no commits between 11:00 and 18:00 |
| Run 2 | about 18:00-20:20 | 2.3 | commits, HANDOFF.md time |
| Run 3 | 20:27-00:48 | 4.3 | transcript |

Total about 18.3 h; waiting for the user is about 41% of it.

Agent time inside runs 1 and 3 (agents overlap, so this is not wall time), grouped by agent description:

| Work | Agents | Minutes |
|---|---|---|
| Build | 19 | 485 |
| Land and merge (includes some CI waiting) | 18 | 211 |
| Review | 23 | 153 |
| CI watch and full-check runs | 9 | 144 |
| Fix | 10 | 80 |
| Status, handoff, other, usage polls | 47 | 45 |

- Waiting on checks: 289 min inside check or cargo calls, plus 413 min of wait loops watching check logs.
- Waiting on CI: 204 min of wait loops running `gh`.
- Waiting for a build slot: not measurable on its own. `check.sh` printed a "waiting for a slot" line 22 times; the wait is inside the figures above.

## 2. Per agent type (minutes exclude idle after a report)

| Type | Count | Median min | Max min | Total min | In tool calls | New tokens median / max | Reread total |
|---|---|---|---|---|---|---|---|
| builder | 40 | 8.9 | 69 | 747 | 89% | 90k / 377k | 58M |
| reviewer | 29 | 2.5 | 32 | 167 | 73% | 79k / 290k | 22M |
| runner | 29 | 0.1 | 65 | 91 | 94% | 12k / 66k | 3M |
| fixer | 10 | 3.0 | 41 | 73 | 92% | 37k / 112k | 4M |
| General | 6 | 4.1 | 11 | 34 | 28% | 558k / 1,087k | 32M |
| finder | 12 | 1.1 | 7 | 18 | 52% | 36k / 95k | 2M |
| researcher | 5 | 2.4 | 12 | 21 | 64% | 111k / 120k | 4M |

- All agents: 981 of 1,159 min (85%) in tool calls. The rest is model time plus permission waits.
- Main session: first reply to a user message about 0.1 min; 172k new and 17.5M reread in run 3.
- Redone or thrown away (counted by description, so a lower bound): 1 no-op agent, 1 agent to settle two usage figures, 1 to reword a merge commit, one CI job design redone after the user rejected a new job.
- Fix rounds happened on logic and script units (for example SP-03, SP-04, SP-05, SP-15, SP-21, the build-folder lane race). None of the reviews of the file splits and module moves reported a must-fix.
- Hook refusals: 78, about 4.8 min, 2.8M reread tokens (includes this run's research agents).
- Permission denials: 3, about 1 min of agent time. The user's time spent on the auto-merge block: not measurable.

## 3. Sequential work that could have overlapped

- Run 1: exactly one agent was working for 113 of 147 min. SP-04, SP-05, SP-06 ran as build, review, fix, merge, then the next. Longest stretch with at most one agent: 92 min (08:50-10:22).
- PRs #23 to #30 were marked ready one after another: #23 at 21:43 (second time), then 21:55, 22:09, 22:23, 22:38, 23:23, 23:35, 23:44. Two hours for eight CI passes.
- "Rerun CI #23 to #28" was a single runner for 65 min, 63 of them in wait loops, often with nothing else running.
- Run 3 overall did overlap well: 6 or more agents for 64 of 263 min, one agent for 57 min.
- Gaps between a build ending and its review starting were about 1 min (run 1). That is not where time went.

## 4. Speed-ups, largest first

"Measured" means the cost was measured; how much of it the change recovers is stated separately.

### 1. Give a run a long scope and a usage ceiling, not a layer count
- Change (habit): start with "work the whole plan until 65% of the 5-hour window", and send `/dictator` again, or queue it, before stepping away.
- Gain: up to 7.5 h of calendar time on this plan. Run 1 stopped at its layer limit and nothing ran until about 18:00.
- Cost or risk: more usage; more unreviewed decisions waiting. Confidence: high on the cost, medium on the gain. Measured wait.

### 2. Never let a ready PR wait unseen
- Change: keep auto-merge (set up this run), and add to the dictator skill "Output": one line plus a push notification when a PR turns ready and needs the user.
- Gain: #23 to #26 were ready from 21:43-22:23 and merged at 23:36, so 1.2 to 1.9 h each. #31 to #33 merged 10-18 min after opening, with the user present.
- Cost or risk: auto-merge removes the human look before merge. Whether the allow rule now works is unverified. Confidence: medium. Measured wait; gain is a guess.

### 3. Mark stacked PRs ready together
- Change: retire the "one at a time" rule (decision 052) for ready-marking, now that #31 to #33 era CI changes skip repeated jobs (commit fe4bcbf). Put it in dictator "Landing".
- Gain: about 1.5 h on a batch of eight (8 x 14 min serial against one or two passes).
- Cost or risk: runner load and time-limit failures when many run at once. Confidence: medium. Calculated.

### 4. Start the next unit when its dependency is built, not merged
- Change: dictator SKILL.md step 3 says "dispatch only units whose dependencies are merged". Change to "built and committed; branch from that commit". The earlier cards run already allowed this.
- Gain: run 1 would have ended about 45 min sooner (30% of 147 min).
- Cost or risk: rework on the stacked unit if review finds a must-fix, as it did on SP-04. Confidence: medium. Calculated.

### 5. Plan fewer serial links
- Change: planning SKILL.md step 5: sub-plans that form one chain on the same file (SP-04 to SP-07 all edit `check.sh`) become one sub-plan unless over the size counts.
- Gain: about 20 min of review, fix and merge per link removed. 31 sub-plans each paid it.
- Cost or risk: bigger diffs, harder review. Also note two size rules now exist (user CLAUDE.md "two sub-phases", planning "5 files, 300 lines"). Confidence: low to medium. Calculated from run 1.

### 6. Stop paying a model turn every 3 minutes to wait
- Change: builders hand back after a push and one Haiku runner watches CI; for checks, test whether a longer foreground wait survives, then raise the "under 3 minutes" line in `agents/*.md` and the dictator brief.
- Cost today: 327 wait-loop turns, median 2.6 min, 693 agent-min; 21.5M of 126M reread tokens (17%).
- Gain: perhaps 10% of reread tokens; almost no wall time, since the check takes as long either way.
- Cost or risk: the 3-minute limit exists because commands get moved to the background (51 check calls were). Confidence: low on the mechanism. Cost measured; gain is a guess.

### 7. Read usage without agents
- Change: replace the 10-minute "Poll 5h usage" sub-agent with a script or status-line value, read at unit boundaries.
- Cost today: 25 poll agents (318k new, 0.9M reread), plus about 43 main-session wake-ups from scheduled or meta messages (4.4M reread; not all confirmed to be polls).
- Gain: up to about 5M reread tokens per long run, and a quieter main session. Usage is what ends a run.
- Cost or risk: the script must read the same figure. Confidence: medium. Measured.

### 8. Check move-only units by script, review them once per batch
- Change: for file splits and module moves, run the existing comparison (test names, `real.py`, screenshot compare) and send one reviewer per batch. Needs the dictator rule "review by a different agent stays per branch" relaxed.
- Cost today: 9 split reviews: 72 agent-min, 0.87M new, 10M reread, no must-fix found.
- Gain: about 50 agent-min and most of those tokens.
- Cost or risk: a behaviour change hidden in a `render` or dispatch cut slips through. Confidence: medium. Cost measured; gain calculated.

### 9. Make the General cheaper for a settled plan
- Change: dictator step 1: `model: "sonnet"` for the General when the input is a finished plan folder; keep Opus for open tasks. The user's model rules put planning on Opus, so this is a choice for the user.
- Cost today: 6 Generals, 3.8M new and 32M reread tokens (a quarter of all agent reread), and a handoff every 18 reports.
- Gain: more units per usage window; not measurable in advance. Confidence: low. Guess.

### 10. Land by batch with the merge script
- Change: dictator step 7: one Land agent per batch running `merge-batch.sh` (SP-09), with status updates folded into it.
- Cost today: land and merge is the second largest agent-time group (211 min, 18 agents), part of it CI waiting.
- Gain: unclear; perhaps under 1 h of agent time. Confidence: low. Guess.

## 5. Looks slow, not worth changing

- CLAUDE.md and RTK.md size: user files 6.1 KB, project file similar; a sub-agent starts at 14-15k tokens in all. Main starts at 52k, General at 36k.
- rtk hook refusals: 4.8 min across the whole run. Permission denials: 3.
- Main-session relay: replies in seconds. How long a relayed question took to be fully answered was not measured.
- Grilling and planning: about 1.5 h together for 31 sub-plans and 56 decision files.
- Model thinking time: 15% of agent time at most.
- Edit calls: median 4.5 s; only 13 of 665 took over 30 s.
- Handover from build to review: about 1 min.

## Small things noticed

- `settings.json` sets the main model to sonnet; the user CLAUDE.md says the main session is opus.
- Project CLAUDE.md `continue plan` tells the main session to re-read code and re-run checks; the dictator skill forbids that. Only one applies per run, but the two differ.
