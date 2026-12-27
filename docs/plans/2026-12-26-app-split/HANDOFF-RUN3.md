**Replaced by `HANDOFF-RUN4.md`.**

# Run 3 handoff (2026-12-26)

For the next General. Replaces `HANDOFF-RUN2.md` and `HANDOFF.md`. Plan folder is untracked: never commit it (SP-31 does).
"(git)" and "(gh)" = checked with that tool when this was written. "(reported)" = passed on by run 3's agents, not checked.

## Done
- (git) Run branch `run/2026-12-26-app-split` at `b5ab542`, worktree `.claude/worktrees/run-app-split`, tree clean, no `origin/` copy. SP-16, 17, 18, 20, 21, 19, 14, 24, 25, ephemeral builds, SP-10 and decision 051 are merged in.
- (reported) Full check green at `38fd695` on both machines (build machine 2140 passed, PC 2138 passed), label unit-tested. GUI smoke not run. The merged tree at `b5ab542` has had no full check yet.
- (reported) `7d1b332..96e0383` and both later branch ranges (SP-10, decision 051) passed the check for secrets and personal information.
- (gh) Stacked pull requests, titles and first body line marked with the phase out of 31. the user merged #23 to #26 into `main` (merge commit `98c8bf9`) and then #27 (`6827422`); the table below is from before that:

| PR | Phase | Branch `ci/app-split-...` | Head | Latest run | Result |
|---|---|---|---|---|---|
| #23 | 1-3 | `1-groundwork` (base `main`) | `d360011` | 52013008498 | passed, ready: the user merges, first |
| #24 | 4 | `2-narrow-checks` | `64c8c6b` | 52014316254 | passed, ready |
| #25 | 5 | `3-build-slots` | `492fe2c` | 52015973200 | passed, ready |
| #26 | 6 | `4-two-machines` | `a66b5b3` | 52017679765 | passed, ready: the user merges, last of these four |
| #27 | 7 | `5-ci-first` | `18f9c80` | 52019332109 | failed, draft: only `smoke (macos-latest)` (job 160839751616), "SMOKE FAIL: Show resolved does not list the resolved card", scenario `results`, 15.7 s; not rerun; needs a root cause and a real fix |
| #28 | 8 | `6-bless` | `d034ea5` | 52007051364 | failed, draft; not rerun yet (one rerun of its failed jobs still allowed) |
| #29 | 9+13 | `7-model-crate` | `755a959` | 52007059375 | passed, draft; waits for #28 |
| #30 | 12 | `8-cards-panel` | `7d1b332` | 52007066063 | passed, draft; waits for #29 |

- (checked) No agent of ours is running and no build of ours is running.

- (gh) #23 also has an earlier passing run, 52005945256. (reported) It ran alone, in 6 minutes; the failing one started when #23 was marked ready while seven others were queued.
- (reported) Failures are mostly time limits; on #27 two screenshot comparisons (`shots::decision_card_answered`, `decision_card_of_a_finding`, 88 pixels) that took about 5 times as long as in a passing run. Load is likely, not proven.
- (reported) SP-07's live proof passed: all 8 of our runners busy during CI (20:53:12Z), 0 after (21:17:19Z). SP-07 is `done` (`findings/SP-07-notes.md`).
- (reported) Compile cache: a second full run had 1324 hits, 0 misses, of 1329 compiles. It shows in no CI log yet: unproven in CI.

## Completed in run 3 (keep current; goes into the `done` report)

| Item | Result | Label | Pull request |
|---|---|---|---|
| SP-16, SP-17, SP-18, SP-20, SP-21 | merged into the run branch | unit-tested | none yet |
| SP-19 | merged into the run branch at `06d9349`; reviewed, no must-fix | not stated | none yet (`[19/31]`) |
| Ephemeral builds | merged at `fc21a34`; reviewed, no must-fix | not stated | none yet (in `[10/31]` with SP-10) |
| SP-14 | merged at `23b7167`; reviewed by reading, no must-fix; full check on the merged tree not run | not stated | none yet (`[14/31]`) |
| SP-24 | merged at `ed01b54`; reviewed by reading, no must-fix | not stated | none yet (`[24/31]`) |
| SP-25 | merged at `f81b0b0`, comment fix `96e0383`; reviewed by reading, no must-fix; `kiln-app` check green on both machines before the merge | unit-tested | none yet (`[25/31]`) |
| SP-10 | built, fixed, re-reviewed, no must-fix; merged at `20a1d42` (branch head `9a8926f`); script tests pass; workflow YAML not yet run on GitHub; merged on the run branch, not pushed | unit-tested | none yet (goes with the next pull request after `[25/31]`) |
| Decision 051 | built, fixed, re-reviewed, no must-fix; merged at `b5ab542` (branch head `43d93ee`); script tests pass; workflow YAML not yet run on GitHub; merged on the run branch, not pushed | unit-tested | none yet (goes with the next pull request after `[25/31]`) |
| SP-07 live proof | passed; SP-07 done | live CI | #27 |
| SP-01 to SP-09, SP-12, SP-13 | pull requests opened; #23 to #26 green and ready for the user to merge (live CI); #27 to #30 drafts | see CI table above | #23 to #30 |
| Small pull request rule | in the dictator skill and the plan | not stated | none |

## Unfinished
- (git) Merged on the run branch at `b5ab542`: SP-19, ephemeral builds, SP-14, SP-24, SP-25, SP-10, decision 051. (reported) Reviewed by other agents, no must-fix. Still to do on the merged tree: full check on both machines (fmt and script tests pass). (checked) No cargo build or test has run on `96e0383` or `b5ab542`; reviews of them were by reading and scripts only. Tests to watch: `ghost_pr` (16 timeouts on the PC before, load likely), `e2e::live_card::the_card_follows_a_session_and_a_shell_has_none`, `e2e::closing::a_pane_names_all_...` (its timeout under load, see Open problems). Compare test name lists at `7d1b332` and the head on both systems.
- (reported) Secrets and personal-information check of `7d1b332..96e0383` (gitleaks and reading) and of both later branch ranges passed.
- (git) SP-10 (branch head `9a8926f`, worktree `.claude/worktrees/sp-10`) deletes `package-target` on Linux; decision 051 (branch head `43d93ee`, worktree `.claude/worktrees/decision-051`) checks phone code on Linux only, and `merge-batch.sh` now runs the Windows check too. Both merged. Workflow YAML not yet run on GitHub.
- (reported) Windows sccache: runners do not have it; `ci-use-sccache.sh` stops on non-Linux; a lasting server probably needs an administrator: waits on the user.
- (gh) CI reruns (once each) of #23 to #27 passed. The run of #27 after it was marked ready failed (see table). #28 not rerun yet.
- (git) #27's failure in `smoke (macos-latest)`: root cause unknown; the run passed earlier, so a timing problem is possible, not proven. Log: `~\AppData\Local\Temp\claude\s\273812347805\scratchpad\pr27_failed.log`.
- (reported) `real.py` exits 1 only because pairs exceed 80, not because of unplaced names.
- The scratchpad is shared between agents: tell each new agent to use its own new subfolder.
- Todo: SP-11 (needs the user), SP-22, SP-23, SP-26 to SP-31.

## Next
1. #27: a researcher (read only) finds the root cause of the `results` smoke failure in `crates/app/src/smoke/`; a builder fixes it. The fix reaches #27 as a commit on its branch, with the branches above it updated by ordinary merges, never a force push. Then #28: one rerun of its failed jobs, alone (`gh run rerun <id> --failed`); when green, mark it ready and check the run that starts. Then #29 and #30 the same way. A second failure gets a real fix by a builder on the run branch, not another rerun.
2. As each is green: mark it ready, one at a time, and check the run that this starts (it adds the three macOS test jobs). Only the user merges. Merge commits, never squash. After a lower one merges and the next one's base changes to `main`, no CI run starts by itself: push to it, or close and reopen it.
3. Full check on both machines at the run head `b5ab542`, once, with no other build of ours running. Full check once per merge batch.
4. After the full check of the batch (and a secrets and personal-information check of any newer commit), push the pull request cut, one at a time, opened ready for review (decision 053), each stacked on the one above, titles marked `[n/31]`, body first line `Phase <n> of 31 in the app split plan.`. Order: `ci/app-split-8-cards-panel` (`7d1b332`) as base; then [20/31] `51215a4`; [21/31] `16d87a4`; [16/31] `558ab9a`; [17/31] `9e61d1b`; [18/31] `38fd695`; [19/31] `06d9349`; [10/31] `9a8926f` (carries ephemeral builds and SP-10); [14/31] `23b7167`; [24/31] `ed01b54`; [25/31] `96e0383`. Decided cut: `b5ab542` (SP-10's merge plus decision 051) goes with the next pull request after [25/31], together with the next unit built on the run branch, so no history is rewritten. [14/31] is stacked on [10/31] though it does not contain it; accepted. Check that CI shows the compile cache and the clean-up.
5. SP-22 (its dependency SP-21 is merged; needs builds, so after the CI reruns), then SP-23; SP-26 alone on the PC after SP-14; SP-27 and SP-28 after SP-26; SP-29 after SP-22 and SP-23; SP-11 after SP-10 (needs the user); SP-30, then SP-31 last. Give the tests without an owner to SP-22 or a new sub-plan.

## Open problems (reported)
- Tests without an owner that time out under load: `e2e::closing::a_pane_names_all_and_the_question_goes_when_the_work_ends`, `e2e::scroll::a_wheel_passes_the_jump_button_and_a_press_does_not` (SP-21, 22, 23 cover neither).
- Short time limits that fail under load: `kiln-hook trim::tests::five_megabytes_take_under_200_ms`, `ghosts::quitting_returns_at_once_while_a_step_ends`, `terminal::find::tests::a_word_ten_thousand_lines_up_is_found_quickly`.
- Two checks on the build machine were killed (code 137, "connection lost") during the SP-19 review; cause unknown, may be CI going first or load.
- An older script that takes a lane leaves the previous run id: logs could be mislabelled, nothing is deleted.
- `SCCACHE_IDLE_TIMEOUT=0` of the runner cache service is not recorded in the repository.
- `package-target` on Linux is deleted by SP-10 (merged on the run branch, not yet run on GitHub). The Windows runners' `target` still persists, and they have no sccache (`RUSTC_WRAPPER`): a lasting server probably needs an administrator on the runner machine, so it waits on the user.
- Other minor findings: `STATUS.md`, "Minor findings".

## Waiting on the user
- The merges to `main`, and the rules for `main` (SP-11). Nothing blocks the run.

## Limits
- **Stop at 65% of the 5-hour usage window.** Last seen: 56% (main session). The main session polls the usage and tells the General when it reaches 65%; the General starts no poller. After that message the General starts no new sub-agents, lets the running ones finish, has `STATUS.md` and this handoff updated, and its `done` report holds the table of what was completed in this run (item, result, label, pull request) and the prompt to continue: `/dictator C:\Development\kiln\docs\plans\2026-12-26-app-split`.
- **Pull request titles:** every title names its phase out of the plan (`[n/31]`), or its ticket number if a ticket matches; none does here. No `[extra]` title: ephemeral builds ships in one pull request with SP-10 (same CI files), titled `[10/31]` (under "your proposed fixes are fine to take forward").
- Not approved: any merge to `main`, the rules for `main`, releases, spending money, anything that cannot be undone.
- No feature or fix lands besides the plan and card-minors (decision 016). Fixes for failing CI are covered by decision 052.
- Push in batches, each on its own branch with its own pull request, opened ready for review so CI runs once, back to draft if it fails, `ci.yml` not changed (decision 053), stacked where dependent (decisions 046, 050), one pull request at a time (052), each after the check for secrets and personal information and after the full check of its batch has passed.
- No load rounds beside merge checks. Builders and reviewers run only the tests their change touches.
- A running CI job blocks new builds on its machine (decision 034): time pushes between build waves.
- `check.sh` does not run on macOS for this plan; the build machine's name is replaced by "the build machine" in the committed plan copy.

## Approvals, the user's words
Run 3:
- "/dictator C:\Development\kiln\docs\plans\2026-12-26-app-split"
- "ok do the smaller pull requests. push it in batches. fix the dictator skill as such or whatever else locally says to do 1 large PR." (decision 050; (git) the repository's rule lines are in `3cbc6ab`; checked: the dictator skill now says each merge batch gets its own small draft pull request)
- "always approved to do that. continue forward. mark on each PR which phase they are of the plan like #/# so i know. im leaving so your proposed fixes are fine to take forward and take action on." (decision 052)
- "yes, titles must include phase number or ticket number (if ticket is matched, which these arent.) I want you to run until we hit 65% usage of our 5 hour session. Polling every 10ish minutes with a sub-agent doing just that and reporting back the usage % of our 5h window. Have it read back to us what the % is now so we know that works. When it hits 65%, i want you to tell the generals that this is the last round of sub-agents to be working. That will conclude the work in this session. send the prompt to me again and when the general closes out, report the table of what was completed. send me that % now" (decision 052)

Run 2, still in force:
- "approved." Answer to: push the run branch to the public repository in batches after a check for secrets and personal information, one draft pull request to `main` that only the user merges; `check.sh` does not run on macOS for this plan; the build machine's name is replaced in the committed plan copy. (Decision 050 replaces "one draft pull request".)
- "paralellize all that you can."
- "ok we need to delete the old builds on there." Answer to an exact list of old build folders.
- "you should be able to clear probably 400gb of storage. there is a mismanage in how the builds persist. they need to be deleted, whether thats worktrees that are merged or after the build is green, we need them always deleted. they need to be ephemeral, build and delete as we go. we cant have them persist. clean that machine up because that's improper management by you and the other agents. fix this so it doesnt happena gain"
- "i believe the cache is what we nee dto keep so we can allow builds to build quickly." (target folders are deleted; sccache and the cargo home stay)
- "yes install sccache" (on the Linux build machine, 40 GB limit; CI build folders are deleted only once the cache is proven)
- "i think we can keep it open. theyre on opposite sides of the screen most of the time. otherwise, we can add a setting to close it after opening link from there so people have the option for it." (opening a Ticket never closes the cards panel; the setting is a later option)
- "yes that proposed fix is fine." (decision 051)

## Prompt for the next General
The user types only `/dictator C:\Development\kiln\docs\plans\2026-12-26-app-split`. Then:

> Read `STATUS.md`, "Next session: start here", then `HANDOFF-RUN3.md`. Check the heads, worktrees and pull request states with git and gh. Work "Next" in order. The user is away: do not ask questions; proposed fixes go ahead (decision 052). Never merge to `main`, change the rules for `main`, release, spend money or do anything that cannot be undone.
