# Run 5 handoff (2026-12-26)

For the next General. Replaces `HANDOFF-RUN4.md`. Plan folder is untracked: never commit it (SP-31 does).
"(git)" and "(gh)" = checked with that tool at the close of the session. "(reported)" = passed on by agents, not checked.

## Done
- (gh) #39 to #47 are merged, 0 pull requests open; (git) `origin/main` is `1f03819` (#47); no app-split branch is left on GitHub.
- 28 of 31 phases are done. Left: 29, 11, 31.
- (reported) The CI fix (#40) was reviewed clean and is on `main`. Slow delete solved: 0 to 11 s in the Linux jobs of #39 to #47.
- (reported) Safe runner count measured: 2 per machine (table and undo commands in `findings/speedup-machines.md`, "Runner count").
- (reported) Since runners were switched off: Linux tests 3m19 to 4m42, Windows 7m11, no test failures. The cost is queueing (one Linux test waited 44 min with nine pull requests open).
- Pull requests are opened at once, not two at a time.

## Runners (reported)
- The user switched off `kiln-win-3`, `the build machine-3` to `-5`, and another project's two runners on the build machine: `actions.runner.arenalkyle-another project.the build machine-another project-1.service` and `actions.runner.arenalkyle-another project.the build machine-another project-2.service`.
- **Another project's CI waits until they are back:** `sudo systemctl enable --now` with those two names.

## `main` CI (gh)
- Newest: run 52046605054 on `1f03819`, pending when looked at. 52046182866 (`3c733b4`) queued.
- 52043864530 (`4e788b8`) and 52041607886 (`1b47f66`) passed. Four later runs were cancelled.
- 52038199253 (`ff70c37`) failed. (reported) 2 timeouts and 1 timing test with 3 jobs on the build machine.

## Completed (keep current; goes into the `done` report)

| Phase | Result | Label | Pull request |
|---|---|---|---|
| 1, 2, 3 | merged into `main` (gh) | CI green | #23 `[1-3/31]` |
| 4 | merged | CI green | #24 |
| 5 | merged, with CI lock `bf00b01` | CI green; lock seen live (reported) | #25, #32 |
| 6 | merged | CI green | #26 |
| 7 | merged, proven live (reported) | live CI | #27 |
| 8 | merged | CI green | #28 |
| 9 | merged; decision 051 also titled `[9/31]` | CI green | #29, #43 |
| 10 | merged `ff70c37` | merged | #38 |
| 11 | rules for `main` set by the user; rest of the sub-plan open | open | none |
| 12 | merged | CI green | #30 |
| 13 | merged | CI green | #29 `[9+13/31]` |
| 14 | merged (gh shows `1b47f66`, the same as #40) | merged | #39 |
| 15 | done, plan folder only | not stated | none (no commit) |
| 16, 17 | merged `4047528`, `0ea3819` | merged | #34, #35 |
| 18, 19 | merged `dbf67eb`, `b46aa37` | merged | #36, #37 |
| 20 | merged `72a7422` | CI green | #31 |
| 21 | merged `5836b0a`, CI fix `1b47f66` | merged | #33, #40 |
| 22, 23 | merged `1b4b6e9`; stress round under load owed | merged | #44 |
| 24, 25 | merged `4e788b8`, `389a0a3` | merged | #41, #42 |
| 26, 28 | merged `fc6dcf9`; median 11.601 s to 2.481 s | merged; timing live-verified (reported) | #45 |
| 27 | merged `3c733b4` | merged | #46 |
| 29 | trial of 4 local runs not green | not done | none |
| 30 | merged `1f03819` | merged; its `main` run pending | #47 |
| 31 | not started | none | none |

## Unfinished
- **SP-29** (git: `run/app-split-sp-29` at `68acbdc`, one README line not in `main`, worktree clean; `findings/SP-29-notes.md`): warm-up 4/4 green, round 1 0/4, each one timeout at 90 s (`kiln-core::index many_threads_can_create_and_use_a_new_index_at_once` x3, `e2e::bar::an_ended_session_is_not_named_by_a_number_given_out_again` x1), but 5 CI jobs ran beside it. `KILN_BUILD_SLOTS` stays 4. Decide whether the phase still makes sense if full tests move to CI.
- **Stress rounds owed:** SP-22 (load round after the change) and SP-23 (TEST-PLAN "Load": three load lanes, then `check.sh --on build -p kiln-core --steps test -- --stress-count 20 -E 'test(/^cdp::/)'`), without CI on the build machine.
- **SP-11:** the sub-plan asks for a required job `ci result` (ruled out, decision 055), "up to date" on, no bypass, two tracked rule files (decisions 030, 037). What is left needs a decision.
- **SP-31:** counts of the run; commits the plan folder; fixes the outdated "In progress" entry in the repository's `STATUS.md` (cites draft #23).
- **`ci/app-split-fast-delete`** (`f3adebf`, cache hit line; local, not reviewed): optional.
- **CI fix minors, not fixed** (reported): `is_alive` is true when `tasklist` fails (`proc.rs:10`); `docs.rs:176` can hardly fail after `wait_ok` and does not see grandchildren; `web_tests.rs:559` and two sibling tests rely on a fixed 600 ms sleep.
- **#32 leftovers:** Linux flock cases in run 52028967833's logs not looked up (not reported since). Not proven: a real cancel.

## Clean-up list for the user (delete nothing without their yes to an exact list)
The user's rule: merged worktrees and old builds go. About 312 GB of `target` folders in the PC's worktrees (reported).
(git) All app-split worktrees listed here are clean. Paths are under `C:\Development\kiln\.claude\worktrees\`.
- **Worktrees, can go now:** `phase10`, `s16`, `s17`, `cuts`, `s19`, `s20`, `s21`, `s22`, `s23`, `ci-fixes`, `ci-flakes`, `ci-once`, `ghost-stop`, `decision-051`, `ephemeral-builds`, `pr27-fix`, `sp-10`, `sp-14`, `sp-19`, `sp-22`, `sp-23`, `sp-24`, `sp-25`, `sp-26`, `sp-27`, `sp-28`, `sp-30`. `sp-13` is an empty folder, not a worktree.
- **After SP-31:** `run-app-split`, `lane-e` (plan-lint's root).
- **Keep:** `sp-29` (open), `fast-delete` (until decided).
- **Branches merged into `main` by history:** `ci/app-split-9-phone-api` to `-23-small-files-test` (15 branches), `ci/app-split-ci-fixes`, `ci/app-split-ci-lock`, `run/2026-12-26-app-split-sp01`, `-sp03` to `-sp06`, `run/app-split-land-6` to `-8`, `run/app-split-pr27-land`, `run/app-split-ephemeral-builds`, `run/app-split-sp-07` to `-10`, `-12` to `-14`, `-16` to `-21`, `-24`, `-25`.
- **In `main` by content, not by history** (need `git branch -D`): `run/app-split-051`, `-pr27-fix`, `-sp-22`, `-sp-23`, `ci/app-split-ci-flakes`, `ci/app-split-ghost-stop` (trial merge leaves `main` unchanged).
- **Superseded, trial merge conflicts:** `run/2026-12-26-app-split` (`b0238fb`) and `run/app-split-sp-26`, `-27`, `-28`, `-30` (all inside it). It differs from `main` in 13 files, where `main` is newer or reworked (judged by the file list, not line by line).
- **Not in `main`:** `ci/app-split-ci-once` (dropped work, never push it), `ci/app-split-fast-delete`, `run/app-split-sp-29`.

## Next
1. Check that `main` is green on `1f03819`.
2. Get the user's decision on the local-check rule (narrow local check plus CI).
3. SP-29.
4. Stress rounds of SP-22 and SP-23.
5. SP-11.
6. SP-31.
7. Give the user the clean-up list.

Titles keep `[n/31]`, body first line `Phase <n> of 31 in the app split plan.` Check for secrets and personal information before each push.

## Open problems
- (reported) Phase 10 minors: the comment at `ci.yml:3` is true only for pushes to `main`; `ephemeral.sh` and `lanes.sh` tests need 20 GB free where the copy sits.
- (reported) Race fix leftovers: `poll.rs` `deliveries` has the same small race; a card write during the first poll could make the next poll notify every open decision as new.
- (reported) Time out under load, no owner: `e2e::closing::a_pane_names_all_and_the_question_goes_when_the_work_ends`, `e2e::scroll::a_wheel_passes_the_jump_button_and_a_press_does_not`, and the two SP-29 tests above. Short limits that fail under load: `kiln-hook trim::tests::five_megabytes_take_under_200_ms`, `ghosts::quitting_returns_at_once_while_a_step_ends`, `terminal::find::tests::a_word_ten_thousand_lines_up_is_found_quickly`.
- (reported) `SCCACHE_IDLE_TIMEOUT=0` of the runner cache service is not in the repository. The Windows runners' `target` persists and they have no sccache.
- Other minor findings: `STATUS.md`, "Minor findings".

## Waiting on the user
- Narrow local check plus CI instead of the full local run (proposed by the main session; no approval seen).
- Which speed-ups to apply (`findings/speedup-process.md`, `speedup-machines.md`). Proposed (reported): the planning skill makes fewer, larger pieces; local checks wait only for CI's test step; skip Linux and Windows on `main` when the same tree was tested; Windows script tests only when CI files changed; one review for several move-only pieces. Not proposed: macOS tests only on `main`.
- What is left of SP-11.
- The clean-up list. Offered, not chosen (reported): a Mac as a runner.

## Limits
- **Stop at 65% of the 5-hour usage window.** The main session polls and tells the General. Then: no new sub-agents, let running ones finish, update `STATUS.md` and this handoff, report the table of what was completed and the prompt to continue.
- **Merging** (decision 054): only through pull requests with auto-merge after all 11 checks pass, base `main`, merge commits. Type exactly `rtk gh pr merge <number> --auto --merge`, nothing after it. Never `--admin`, never a push to `main`.
- If auto mode denies a step, it goes to the user, never done another way.
- No new CI jobs (decision 055).
- No releases, no spending, nothing that cannot be undone. The user answers: ask. Keep answers short.
- No feature or fix lands besides the plan and card-minors (decision 016); fixes for failing CI are covered by decision 052.
- No load rounds beside merge checks. Builders and reviewers run only the tests their change touches. A running CI job blocks new builds on its machine (decision 034).
- `check.sh` does not run on macOS for this plan; the build machine's name is replaced by "the build machine" in the committed plan copy.

## Approvals, the user's words
Run 4 and 5:
- "ok so just mark them as ready to begin with so we dont run CI twice, or fix the ci.yaml so it only runs the tests once per this, dont need to rerun on draft -> pull request." (decision 053)
- "ci change should come asap so we can reduce this time assap."
- "i setup "allow auto-merge" which allows you to set auto-merge on PRs. so, when all checks pass, we merge it. Let the general know he can turn this on and have everything and anything merged. I'm fine with this being approved. If it passes CI, we have checked it as thoroughly as possible. Do this" (decision 054)
- "alert me when the CI change comes through, i want to see the PR, we can have auto-merge on it but i want the link" (link sent)
- "i dont want another new job called ci result, that's going to enlarge our issue of having too little runers. we'd need a runner for that. just mark all the jobs currently running as required." (decision 055)
- "yes" (to: "Do you approve lowering required approvals on `main` from 1 to 0?")
- "i did 1 and 2. its saved." (the two ruleset steps)
- "both machines have nothing running but this conversation."
- "i merged 31. what do you need me to do? what cant you do"
- "you do ` Best: run /permissions and add the allow rule Bash(rtk gh pr merge * --auto --merge). That should stop auto mode blocking auto-merge.`"
- "whats left?"
- "are we moving faster now?" (being measured)
- "it was finished. our checks maybe need to be better there? cause it has been merged for 5-10 minutes" (so: watch checks live, start the next step at once)
- "investigate what else is on our side that we can speedup. look at the entire path from start to finish of the coding process: me, to you, to claude.md, to grilling skill, to planning skill, to new session withd dictator skill, to findings, coding, implementing, testing, two machines, CI, reviewing, linting, to github, to our worktrees, to hardware, and anything else ive missed." (investigate only; changes need the user's decision)
- "where are we at? what's left? give me a table"
- "when it menas four pRs prepared, not opened and theyve been reviewed. why are they not just opened?"
- "how does a queued run add to load? it doesnt cause load until it's in use." (the user is right: a queued run costs nothing)
- "only enable the amount of workers before we have this issue. whether that's 1/2/3/4/5/6/7 github runnrs that we can have at once. just open that many so we dont run into this issue, and allow PRs to be opening all the time. we will be able to test quicker that way and validate."
- "why are we not just testing via PRs and their CI/tests? that will tell us failures and whether or not it works from there. running tests locally only to run them again remotely is dumb. is it not? answer me as to why we dont just do the work, review, fix, then make a draft PR to run the tests there?"
- "we can turn off another project too"
- "i turned off the runners you said to disable. on my machine and on the build machine"
- "theyre off. where are we at with our turning off of th eapp split work?"

Run 3, still in force:
- "/dictator C:\Development\kiln\docs\plans\2026-12-26-app-split"
- "ok do the smaller pull requests. push it in batches. fix the dictator skill as such or whatever else locally says to do 1 large PR." (decision 050)
- "always approved to do that. continue forward. mark on each PR which phase they are of the plan like #/# so i know. im leaving so your proposed fixes are fine to take forward and take action on." (decision 052)
- "yes, titles must include phase number or ticket number (if ticket is matched, which these arent.) I want you to run until we hit 65% usage of our 5 hour session. Polling every 10ish minutes with a sub-agent doing just that and reporting back the usage % of our 5h window. Have it read back to us what the % is now so we know that works. When it hits 65%, i want you to tell the generals that this is the last round of sub-agents to be working. That will conclude the work in this session. send the prompt to me again and when the general closes out, report the table of what was completed. send me that % now" (decision 052)

Run 2, still in force:
- "approved." Answer to: push the run branch to the public repository in batches after a check for secrets and personal information, one draft pull request to `main` that only the user merges; `check.sh` does not run on macOS for this plan; the build machine's name is replaced in the committed plan copy. (Decisions 050, 053 and 054 replace the draft pull request and "only the user merges".)
- "paralellize all that you can."
- "ok we need to delete the old builds on there." Answer to an exact list of old build folders.
- "you should be able to clear probably 400gb of storage. there is a mismanage in how the builds persist. they need to be deleted, whether thats worktrees that are merged or after the build is green, we need them always deleted. they need to be ephemeral, build and delete as we go. we cant have them persist. clean that machine up because that's improper management by you and the other agents. fix this so it doesnt happena gain"
- "i believe the cache is what we nee dto keep so we can allow builds to build quickly." (target folders are deleted; sccache and the cargo home stay)
- "yes install sccache" (on the Linux build machine, 40 GB limit; CI build folders are deleted only once the cache is proven)
- "i think we can keep it open. theyre on opposite sides of the screen most of the time. otherwise, we can add a setting to close it after opening link from there so people have the option for it." (opening a Ticket never closes the cards panel; the setting is a later option)
- "yes that proposed fix is fine." (decision 051)

## Prompt for the next General
The user types only:

> /dictator C:\Development\kiln\docs\plans\2026-12-26-app-split
