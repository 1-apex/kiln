# Run 6 handoff (2026-12-26)

For the next General. Replaces `HANDOFF-RUN5.md`. Plan folder is untracked: never commit it here (SP-31 copies it into the repository).
"(git)" and "(gh)" = checked with that tool at the close of run 6. "(reported)" = passed on by agents, not checked.

## State
- (git, gh) `origin/main` is `0b28761`. #48 `[11/31]` is merged; its `main` run 52055046765 passed; 0 pull requests open.
- (gh) Live ruleset for `main`: no bypass actors, 11 required checks, "up to date" off, 0 approvals.
- 29 of 31 phases done. Left: 29, 31.
- SP-11 is closed by decision 057 and #48.
- (reported) SP-22 and SP-23 load rounds done: 50/50, 20/20, and 12 of 12 full runs green beside them.
- Decisions recorded: 056 (narrow local checks), 057 (no bypass, "up to date" off), 058 (SP-29 shrunk).

## Completed (keep current; goes into the `done` report)

| Phase | Result | Label | Pull request |
|---|---|---|---|
| 1, 2, 3 | merged into `main` | CI green | #23 `[1-3/31]` |
| 4 | merged | CI green | #24 |
| 5 | merged, with CI lock `bf00b01` | CI green; lock seen live (reported) | #25, #32 |
| 6 | merged | CI green | #26 |
| 7 | merged, proven live (reported) | live CI | #27 |
| 8 | merged | CI green | #28 |
| 9 | merged; decision 051 also titled `[9/31]` | CI green | #29, #43 |
| 10 | merged `ff70c37` | merged | #38 |
| 11 | rules for `main` set by the user; rules text merged; closed by decision 057 | CI green | #48 |
| 12 | merged | CI green | #30 |
| 13 | merged | CI green | #29 `[9+13/31]` |
| 14 | merged `1b47f66` | merged | #39 |
| 15 | done, plan folder only | not stated | none |
| 16, 17 | merged `4047528`, `0ea3819` | merged | #34, #35 |
| 18, 19 | merged `dbf67eb`, `b46aa37` | merged | #36, #37 |
| 20 | merged `72a7422` | CI green | #31 |
| 21 | merged `5836b0a`, CI fix `1b47f66` | merged | #33, #40 |
| 22, 23 | merged `1b4b6e9`; load rounds done (reported) | merged; stress-tested | #44 |
| 24, 25 | merged `4e788b8`, `389a0a3` | merged | #41, #42 |
| 26, 28 | merged `fc6dcf9`; median 11.601 s to 2.481 s | merged; timing live-verified (reported) | #45 |
| 27 | merged `3c733b4` | merged | #46 |
| 29 | cause of one timeout proven; fix built, not reviewed | not merged | none yet |
| 30 | merged `1f03819` | merged | #47 |
| 31 | built on a branch, one must-fix left | not merged | none yet |

## Unfinished
### SP-29 (`findings/SP-29-notes.md` has cause and evidence)
- (git) Branch `run/app-split-sp-29-timing`, worktree `.claude/worktrees/sp-29-timing`, clean, not on GitHub. Commits: `c6d8f2c` (timing prints, reviewed clean), `0ebf558` (each e2e harness gets its own git repository), `0ec3948` (merge of `0b28761`).
- **`0ebf558` and `0ec3948` are NOT reviewed.**
- (reported) Builder: 267 tests passed on Windows, ref count unchanged. Not run on Linux or macOS.
- Watch the Linux screenshot baselines in CI: a harness folder now reports its own repository name and branch `main`.

### SP-31
- (git) Branch `run/app-split-sp-31`, worktree `.claude/worktrees/sp-31`, clean, not on GitHub. Commits: `5c0783f`, `81038fe` (`docs/CI-SPEED.md`, `STATUS.md`).
- (reported) Reviewed twice. **One must-fix left:** (git) `STATUS.md:7` on that branch starts a "Deferred by the owner" list; (reported) it still names "the app-side card fixes". Remove that phrase (SP-12, #30, did them). Also add the plan-status link to `STATUS.md:7`.
- Not in the repository yet, in the plan folder: `findings/replay/transcript_times.py` and `test_transcript_times.py` (reviewed, reported).
- Still to do: copy the plan folder into the repository, by the rules at `sub-plans/SP-31-run-counts.md` lines 35, 44 and 45 and decision 048. Leave out `QA.md` and `__pycache__`; include the test file. Decide nothing about `pr-texts/`: follow SP-31 or ask.
- Replace home paths in the copy (reported: 14 hits in 7 files, counted before this handoff, which adds some). Replace the build machine's name with "the build machine".

## For the final report: R-D1 exceptions (reported)
- App bug fix `1047870` (an older poll reopened an answered card, in #27) and #32 (one CI test run per machine) have no approval by name, at most decision 052.
- The others are covered by decisions 049, 050, 051, 052 or are plan work.

## Next, in order
1. A different agent reviews `0ebf558` and `0ec3948`.
2. Pull request `[29/31]`, ready (not draft), auto-merge, wait for CI. Then set SP-29 `status: done`.
3. SP-31: fix the phrase; copy the folder with final states; review it, with a check for secrets and personal information; pull request `[31/31]` with auto-merge.
4. Check that `main` is green.
5. Send the user the clean-up list and return `done` with the gist of the completed table.

Titles keep `[n/31]`, body first line `Phase <n> of 31 in the app split plan.` Check for secrets and personal information before each push.

## Runners (reported)
- The user switched off `kiln-win-3`, `the build machine-3` to `-5`, and another project's two runners on the build machine: `actions.runner.arenalkyle-another project.the build machine-another project-1.service` and `actions.runner.arenalkyle-another project.the build machine-another project-2.service`.
- **Another project's CI waits until they are back:** `sudo systemctl enable --now` with those two names.

## Open problems
- (git) 2117 refs under `refs/kiln` in the local repository, some of them test leftovers; which ones is unknown; none deleted.
- (reported) `many_threads_can_create_and_use_a_new_index_at_once`: its three trial timeouts stay unexplained.
- (reported) Time out under load, no owner: `e2e::closing::a_pane_names_all_and_the_question_goes_when_the_work_ends`, `e2e::scroll::a_wheel_passes_the_jump_button_and_a_press_does_not`. Short limits that fail under load: `kiln-hook trim::tests::five_megabytes_take_under_200_ms`, `ghosts::quitting_returns_at_once_while_a_step_ends`, `terminal::find::tests::a_word_ten_thousand_lines_up_is_found_quickly`.
- (reported) Phase 10 minors: the comment at `ci.yml:3` is true only for pushes to `main`; `ephemeral.sh` and `lanes.sh` tests need 20 GB free where the copy sits.
- (reported) Race fix leftovers: `poll.rs` `deliveries` has the same small race; a card write during the first poll could make the next poll notify every open decision as new.
- (reported) CI fix minors: `is_alive` is true when `tasklist` fails (`proc.rs:10`); `docs.rs:176` can hardly fail after `wait_ok` and does not see grandchildren; `web_tests.rs:559` and two sibling tests rely on a fixed 600 ms sleep.
- (reported) `SCCACHE_IDLE_TIMEOUT=0` of the runner cache service is not in the repository. The Windows runners' `target` persists and they have no sccache.
- (reported) #32 leftovers: Linux flock cases in run 52028967833's logs not looked up. Not proven: a real cancel.
- `ci/app-split-fast-delete` (`f3adebf`, cache hit line; local, not reviewed): optional.
- Other minor findings: `STATUS.md`, "Minor findings".

## Clean-up list for the user (delete nothing without their yes to an exact list)
The user's rule: merged worktrees and old builds go. About 312 GB of `target` folders in the PC's worktrees (reported). Paths are under `C:\Development\kiln\.claude\worktrees\`. Clean state was checked in run 5 except for the three new ones, checked in run 6.
- **Worktrees, can go now:** `phase10`, `s16`, `s17`, `cuts`, `s19`, `s20`, `s21`, `s22`, `s23`, `ci-fixes`, `ci-flakes`, `ci-once`, `ghost-stop`, `decision-051`, `ephemeral-builds`, `pr27-fix`, `rules-text`, `sp-10`, `sp-14`, `sp-19`, `sp-22`, `sp-23`, `sp-24`, `sp-25`, `sp-26`, `sp-27`, `sp-28`, `sp-30`. `sp-13` is an empty folder, not a worktree.
- **After SP-29 is merged:** `sp-29-timing`, `sp-29` (its one README line is not in `main`).
- **After SP-31:** `sp-31`, `run-app-split`, `lane-e` (plan-lint's root).
- **Until decided:** `fast-delete`.
- **Branches merged into `main` by history:** `ci/app-split-9-phone-api` to `-23-small-files-test` (15 branches), `ci/app-split-ci-fixes`, `ci/app-split-ci-lock`, `run/2026-12-26-app-split-sp01`, `-sp03` to `-sp06`, `run/app-split-land-6` to `-8`, `run/app-split-pr27-land`, `run/app-split-ephemeral-builds`, `run/app-split-sp-07` to `-10`, `-12` to `-14`, `-16` to `-21`, `-24`, `-25`.
- **This run's branches:** `run/app-split-rules-text` (its commits are in `main`); `run/app-split-sp-29-timing` and `run/app-split-sp-31` after their pull requests merge.
- **In `main` by content, not by history** (need `git branch -D`): `run/app-split-051`, `-pr27-fix`, `-sp-22`, `-sp-23`, `ci/app-split-ci-flakes`, `ci/app-split-ghost-stop`.
- **Superseded, trial merge conflicts:** `run/2026-12-26-app-split` (`b0238fb`) and `run/app-split-sp-26`, `-27`, `-28`, `-30` (all inside it). It differs from `main` in 13 files, where `main` is newer or reworked (judged by the file list, not line by line).
- **Not in `main`:** `ci/app-split-ci-once` (dropped work, never push it), `ci/app-split-fast-delete`, `run/app-split-sp-29`.

## Waiting on the user
- Which speed-ups to apply (`findings/speedup-process.md`, `speedup-machines.md`). Proposed (reported): the planning skill makes fewer, larger pieces; local checks wait only for CI's test step; skip Linux and Windows on `main` when the same tree was tested; Windows script tests only when CI files changed; one review for several move-only pieces. Not proposed: macOS tests only on `main`. Offered, not chosen (reported): a Mac as a runner.
- A yes to the clean-up list.

## Limits
- **Stop at 65% of the 5-hour usage window.** The main session polls and tells the General. Then: no new sub-agents, let running ones finish, update `STATUS.md` and this handoff, report the table of what was completed and the prompt to continue.
- **Merging** (decision 054): only through pull requests with auto-merge after all 11 checks pass, base `main`, merge commits. Type exactly `rtk gh pr merge <number> --auto --merge`, nothing after it. Never `--admin`, never a push to `main`.
- **Testing** (decision 056): locally only build, lint and the tests the change touches; the full test run is pull request CI.
- If auto mode denies a step, it goes to the user, never done another way.
- No new CI jobs (decision 055).
- No releases, no spending, nothing that cannot be undone. The user answers: ask. Keep answers short.
- No feature or fix lands besides the plan and card-minors (decision 016); fixes for failing CI are covered by decision 052.
- No load rounds beside merge checks. A running CI job blocks new builds on its machine (decision 034).
- `check.sh` does not run on macOS for this plan.
- Change nothing from the speed-up findings without the user's decision.

## Approvals, the user's words
Run 6:
- "/dictator C:\Development\kiln\docs\plans\2026-12-26-app-split"
- "yes" (to the testing rule, decision 056)
- "do all propoesd fixes. i removed adminf rom bypass list" (to: admin bypass removed and "up to date" off; one pull request with the rules text and auto-merge; phase 29 shrunk to finding out why the two tests time out)
- "what's left and in progress" (answered)

Run 4 and 5:
- "ok so just mark them as ready to begin with so we dont run CI twice, or fix the ci.yaml so it only runs the tests once per this, dont need to rerun on draft -> pull request." (decision 053)
- "ci change should come asap so we can reduce this time assap."
- "i setup "allow auto-merge" which allows you to set auto-merge on PRs. so, when all checks pass, we merge it. Let the general know he can turn this on and have everything and anything merged. I'm fine with this being approved. If it passes CI, we have checked it as thoroughly as possible. Do this" (decision 054)
- "i dont want another new job called ci result, that's going to enlarge our issue of having too little runers. we'd need a runner for that. just mark all the jobs currently running as required." (decision 055)
- "yes" (to: "Do you approve lowering required approvals on `main` from 1 to 0?")
- "you do ` Best: run /permissions and add the allow rule Bash(rtk gh pr merge * --auto --merge). That should stop auto mode blocking auto-merge.`"
- "it was finished. our checks maybe need to be better there? cause it has been merged for 5-10 minutes" (so: watch checks live, start the next step at once)
- "investigate what else is on our side that we can speedup. look at the entire path from start to finish of the coding process: me, to you, to claude.md, to grilling skill, to planning skill, to new session withd dictator skill, to findings, coding, implementing, testing, two machines, CI, reviewing, linting, to github, to our worktrees, to hardware, and anything else ive missed." (investigate only; changes need the user's decision)
- "only enable the amount of workers before we have this issue. whether that's 1/2/3/4/5/6/7 github runnrs that we can have at once. just open that many so we dont run into this issue, and allow PRs to be opening all the time. we will be able to test quicker that way and validate."

Run 3, still in force:
- "ok do the smaller pull requests. push it in batches. fix the dictator skill as such or whatever else locally says to do 1 large PR." (decision 050)
- "always approved to do that. continue forward. mark on each PR which phase they are of the plan like #/# so i know. im leaving so your proposed fixes are fine to take forward and take action on." (decision 052)
- "yes, titles must include phase number or ticket number (if ticket is matched, which these arent.) I want you to run until we hit 65% usage of our 5 hour session. Polling every 10ish minutes with a sub-agent doing just that and reporting back the usage % of our 5h window. Have it read back to us what the % is now so we know that works. When it hits 65%, i want you to tell the generals that this is the last round of sub-agents to be working. That will conclude the work in this session. send the prompt to me again and when the general closes out, report the table of what was completed. send me that % now" (decision 052)

Run 2, still in force:
- "approved." Answer to: push the run branch to the public repository in batches after a check for secrets and personal information, one draft pull request to `main` that only the user merges; `check.sh` does not run on macOS for this plan; the build machine's name is replaced in the committed plan copy. (Decisions 050, 053 and 054 replace the draft pull request and "only the user merges".)
- "paralellize all that you can."
- "ok we need to delete the old builds on there." Answer to an exact list of old build folders.
- "you should be able to clear probably 400gb of storage. there is a mismanage in how the builds persist. they need to be deleted, whether thats worktrees that are merged or after the build is green, we need them always deleted. they need to be ephemeral, build and delete as we go. we cant have them persist. clean that machine up because that's improper management by you and the other agents. fix this so it doesnt happena gain"
- "i believe the cache is what we nee dto keep so we can allow builds to build quickly." (target folders are deleted; sccache and the cargo home stay)
- "yes install sccache" (on the Linux build machine, 40 GB limit)
- "i think we can keep it open. theyre on opposite sides of the screen most of the time. otherwise, we can add a setting to close it after opening link from there so people have the option for it." (opening a Ticket never closes the cards panel; the setting is a later option)
- "yes that proposed fix is fine." (decision 051)

## Prompt for the next General
> /dictator C:\Development\kiln\docs\plans\2026-12-26-app-split
> Handoff: C:\Development\kiln\docs\plans\2026-12-26-app-split\HANDOFF-RUN6.md
