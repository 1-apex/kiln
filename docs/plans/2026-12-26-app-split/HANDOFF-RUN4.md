# Run 4 handoff (2026-12-26)

For the next General. Replaces `HANDOFF-RUN3.md`. Plan folder is untracked: never commit it (SP-31 does).
"(git)" and "(gh)" = checked with that tool when this was written. "(reported)" = passed on by agents, not checked.

## Done
- (gh) #23 to #32 are merged into `main`; `origin/main` is `72a7422` (#32 `bf00b01`, then #31). (reported) The user merged #23 to #29 and #31; we merged #30 with all 11 checks passed.
- (git) #27's race fix `1047870` (a poll that started before an answer overwrote the answered card) is in `main` and in the run branch. (reported) Unit-tested, reviewed, green in CI.
- (git) Run branch `run/2026-12-26-app-split` at `adad663`, worktree `.claude/worktrees/run-app-split`, tree clean, no `origin/` copy. `b5ab542` is in it and is not on GitHub.
- (reported) Full check at `b5ab542` green on both machines (build machine 2140 passed, incl. headless smoke; PC 2138 passed); no test lost against `7d1b332`.
- (gh) `main` ruleset (id 30285635): active, pull request required with 0 approvals, the 11 jobs required, "up to date" off, admin role can bypass. Auto-merge is allowed on the repository. The user set the rules; an agent of ours was blocked by auto mode from changing them (reported).
- (reported) SP-26 done: `33be690` on `run/app-split-sp-26`, median 11.601 s to 2.481 s (halved), live-verified, reviewed; numbers noted from command output. Sub-plan set to `done`. It cites `b5ab542`, which is not on GitHub.

## Completed (keep current; goes into the `done` report)

| Item | Result | Label | Pull request |
|---|---|---|---|
| SP-01 to SP-09, SP-12, SP-13, #27 race fix, #30 | merged into `main` (gh) | CI green | #23 to #30, merged |
| SP-07 live proof | passed (reported) | live CI | #27 |
| CI lock: one test run at a time per machine | merged, `bf00b01` (gh) | merged; flock cases not proven | #32 `[5/31]`, merged |
| SP-20 | merged, `72a7422` (gh) | CI green | #31 `[20/31]`, merged |
| SP-21 | (gh) `7bbabef`, auto-merge on | unit-tested | #33 `[21/31]`, open |
| SP-16 | (gh) `c4d575c`, stacked on #33, auto-merge off | unit-tested | #34 `[16/31]`, open |
| SP-17, SP-18 | in the run branch | unit-tested | being opened |
| SP-19 | run branch (`06d9349`), reviewed, no must-fix | not stated | being opened (`[19/31]`) |
| Ephemeral builds + SP-10 | run branch (`fc21a34`, `20a1d42`), reviewed; workflow YAML not yet run on GitHub | unit-tested | not opened (`[10/31]`, must change first) |
| SP-14, SP-24, SP-25 | run branch (`23b7167`, `ed01b54`, `96e0383`), reviewed by reading, no must-fix | SP-25 unit-tested, others not stated | not opened |
| Decision 051 | run branch (`b5ab542`), reviewed; YAML not yet run on GitHub | unit-tested | not opened; in none of the prepared branches (git) |
| SP-26 | `33be690`, not merged into the run branch (in SP-28's branch) | live-verified (reported) | none |
| SP-22 | `82af1e8`, not reviewed, not merged | unit-tested (reported) | none |
| SP-27 | `93d435b`, `a154479`, not reviewed, not merged | unit-tested (reported) | none |
| SP-28 | `72a59d8`, contains SP-26, not reviewed, not merged | unit-tested (reported) | none |
| Small pull request rule | in the dictator skill and the plan | not stated | none |

## Unfinished
- **#32 leftovers:** in the logs of run 52028967833 look for the Linux flock cases, and in the Windows test log for a recompile after "build the tests". Not proven: two waiting jobs, a real cancel. Branch `ci/app-split-ci-once` holds dropped work: do not push it.
- **`main` run 52028360198** (on `0be866d`) failed (gh). (reported) `phone::web_tests::an_answered_card_falls_below_the_urgent_ones` timed out at 90 s on Windows beside another run; load likely, not proven. If it times out alone, it is a real problem.
- **Landing agent** `a2dc12314e4ddd385`, still running (reported): phases 21, 16, 17, 18, 19 in that order, two pull requests at a time (lower one base `main` with auto-merge; the next stacked, retargeted with `gh pr edit --base main` after the lower merges), `gh pr checks --watch`; stops before phase 10. Its report comes through the caller. Titles and bodies: `pr-texts/`.
- **Prepared local branches** (git; 10 to 14 contain #32; only 10 and 11 are on `origin`):

| Branch `ci/app-split-...` | Phase | Head |
|---|---|---|
| `10-load-tests` | 21 | `7bbabef` |
| `11-split-app` | 16 | `c4d575c` |
| `12-split-settings` | 17 | `5de9485` |
| `13-split-terminal-area` | 18 | `4971e59` |
| `14-split-ticker` | 19 | `634b750` |
| `15-ephemeral-builds` | 10 | `b583d62` |
| `16-more-models` | 14 | `248fcc0` |
| `17-split-cards-panel` | 24 | `3f37bde` |
| `18-split-sidebar` (worktree `.claude/worktrees/cuts`) | 25 | `02d3042` |

- **Phase 10** (`15-ephemeral-builds`) must change before it is opened: remove the `ci result` job and the `changes` job (user: no new jobs), keep the 11 job names, merge `main` (has #32; conflict on the test lines: keep `ci-lock.sh`, add `--locked` there and to both "build the tests" steps), then merge up through branches 16 to 18 and the run branch (18 and the run branch conflict too). Review by another agent. `pr-texts/07-phase10.*` still name the result job: rewrite them. Branches 15 to 18 (phases 10, 14, 24, 25) also need the updated branches 11 to 14 merged in.
- **SP-22** (git: `82af1e8`, clean): not reviewed. Owed: the load round after the change, without CI on the build machine (about 20 min). Its order check (`connections: 9`) cannot go red as written; the server-only probe did go red, accepted as a replacement: add that line to the sub-plan.
- **SP-27** (git: `a154479`, clean): done, not reviewed. (reported) 684 passed, commit 1 on the PC, final commit on the build machine. Open: `cargo doc` warns on 3 unresolved links in `cards_model/view.rs` (minor: write full paths in the doc links); 6 e2e timeouts once on the PC under load.
- **SP-28** (git: `72a59d8` on `c7bbd0e`, clean): done, not reviewed. (reported) Unit-tested on both commits; 4 e2e timeouts once while CI ran.
- **Not started:** SP-23 (after SP-22), SP-29 (after SP-22, SP-23), SP-30, SP-31.
- **Not merged into the run branch:** SP-22, 26, 27, 28.
- **SP-11** (main rules): largely done by the user. Sub-plan differs from the live ruleset: it asks for one required job `ci result`, "up to date" on, no bypass actor, and two tracked rule files (decisions 030, 037). The job is ruled out (decision 055). What is left of SP-11 needs a decision.
- Sub-plans SP-14, 19, 24, 25 are set to `done` (merged into the run branch). SP-10 stays `todo`: rework open.

## Next
1. Watch checks live and start the next step at once (user). Take the landing agent's report; tell the user links and merges promptly.
2. Review SP-22, SP-27, SP-28 (three reviewers, at once by reading; builds only outside CI jobs). Run SP-22's load round.
3. Phase 10 rework (above), review, open; then phases 14, 24, 25. Decision 051 (`b5ab542`) goes in the pull request after [25/31].
4. Merge SP-22, 26, 27, 28 into the run branch; full check once.
5. SP-23 (after 22), SP-30 (after 27, 28), SP-29 (after 22, 23), SP-31.
6. SP-11: bring the sub-plan in line with what the user set.

Titles keep `[n/31]`, body first line `Phase <n> of 31 in the app split plan.` Check for secrets and personal information before each push; full check of the batch before it.

## Open problems
- (reported) Race fix leftovers, minor, not fixed: `poll.rs` `deliveries` has the same small race; a card write during the very first poll could make the next poll notify every open decision as new.
- (git, gh) A docs-only pull request starts no CI (`paths-ignore`) and so stays blocked by the required checks: the owner merges with the admin bypass, or this needs a decision.
- (reported) CI times: ready run about 6 to 7 min, draft 4 to 5; slowest are the macOS test shards on GitHub (5 at once per account). Linux tests 82 s alone, 143 s with 2 jobs, 330 to 408 s with 3 (6 of 6 failed); Windows 137 s alone, 277 s with 2.
- (reported) Two pull requests at a time only once #32 is on `main`. Our own builds load the CI machines: builders wait for CI lint and test jobs.
- (reported) Tests without an owner that time out under load: `e2e::closing::a_pane_names_all_and_the_question_goes_when_the_work_ends`, `e2e::scroll::a_wheel_passes_the_jump_button_and_a_press_does_not`. Short limits that fail under load: `kiln-hook trim::tests::five_megabytes_take_under_200_ms`, `ghosts::quitting_returns_at_once_while_a_step_ends`, `terminal::find::tests::a_word_ten_thousand_lines_up_is_found_quickly`.
- (reported) `SCCACHE_IDLE_TIMEOUT=0` of the runner cache service is not recorded in the repository. The Windows runners' `target` persists and they have no sccache.
- Other minor findings: `STATUS.md`, "Minor findings".

## Waiting on the user
- Nothing blocks. The allow rule `Bash(rtk gh pr merge * --auto --merge)` was added at the user's request (reported; `.claude/settings.local.json` mentions `gh pr merge`, checked).
- Offered, not chosen (reported): macOS tests only on `main`; a Mac as a runner.
- Windows sccache (probably needs an administrator on the runner machine).
- Docs-only pull requests and what is left of SP-11.

## Limits
- **Stop at 65% of the 5-hour usage window.** The main session polls and tells the General; last seen 18% at 17:47 CST (reported). Then: no new sub-agents, let running ones finish, update `STATUS.md` and this handoff, report the table of what was completed and the prompt to continue.
- **Merging** (decision 054): only through pull requests with auto-merge after all 11 checks pass, base `main`, merge commits. Type exactly `rtk gh pr merge <number> --auto --merge`, nothing after it. Never `--admin`, never a push to `main`.
- If auto mode denies a step, it goes to the user, never done another way.
- No new CI jobs (decision 055).
- No releases, no spending, nothing that cannot be undone. The user is back and answers: ask. Keep answers short; tell links and merges promptly.
- No feature or fix lands besides the plan and card-minors (decision 016); fixes for failing CI are covered by decision 052.
- No load rounds beside merge checks. Builders and reviewers run only the tests their change touches. A running CI job blocks new builds on its machine (decision 034).
- `check.sh` does not run on macOS for this plan; the build machine's name is replaced by "the build machine" in the committed plan copy.

## Approvals, the user's words
Run 4:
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
The user types only `/dictator C:\Development\kiln\docs\plans\2026-12-26-app-split`. Then:

> Read `STATUS.md`, "Next session: start here", then `HANDOFF-RUN4.md`. Check the heads, worktrees and pull request states with git and gh. Work "Next" in order. Merge only through pull requests with auto-merge after all 11 checks pass (decision 054). Add no CI job (decision 055). If auto mode denies a step, take it to the user. Never push to `main`, use `--admin`, release, spend money or do anything that cannot be undone.
