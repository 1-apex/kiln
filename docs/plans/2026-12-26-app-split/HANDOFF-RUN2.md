**Replaced by `HANDOFF-RUN3.md`.**

# Run 2 handoff (2026-12-26)

For the next General. Start with `STATUS.md`, section "Next session: start here", which has the order of work. Plan folder is untracked: never commit it (SP-31 does).
"(git)" = checked with git when this was written. Everything else is (reported): passed on by the General, not checked.

## Heads (git)
- `run/2026-12-26-app-split` `7d1b332`, full check green. SP-07 (merge `18f9c80`), SP-08 (`d034ea5`), SP-09 (`0c0d913`), SP-13 (`4a749cc`) and SP-12 (`7d1b332`) are in, with `b27fdfa` (script test fix) and `755a959` (UI.md paths). No `origin/` copy of it.
- `run/app-split-sp-07` `ca026d3`, `sp-08` `63d3e77`, `sp-09` `a8d79fc`, `sp-12` `869e742`, `sp-13` `70e0c8a` (all merged, branches kept, worktrees removed)
- `sp-16` `2ded6aa`, `sp-17` `7813052`, `sp-18` `db9651b`, `sp-19` `16795ac`, `sp-20` `2f62256`, `sp-21` `9473c8a` (built, not landed; all trees clean per builders, (reported))
- `run/app-split-ephemeral-builds` `244b361` (git; earlier notes said `d034ea5`), worktree `.claude/worktrees/ephemeral-builds`

## Done
- SP-07 and SP-08: built, reviewed, no must-fix, merged without a push. SP-07 stays open: step 1, the live CI proof, needs the push.
- The branch's first 14 commits passed the check for secrets and personal information. The later commits need the same check before the push.
- Build machine disk: the first approved list is deleted, 128 GB freed, 136 GB free.
- SP-09 built (`a8d79fc` on `run/app-split-sp-09`), reviewed, no must-fix; done, merged, full check green. Minor, now in `STATUS.md`: `merge-batch.sh:95` does not show "connection lost" in `result.md`; `:43` `git merge` overwrites an ignored untracked file (older behaviour); `:20` untracked files are missed if `status.showUntrackedFiles=no`; a reused `KILN_MERGE_OUT` can leave an old `result.md` (all reported).
- Build machine clean-up finished: about 268 GB freed (reported). The CI runners' target folders (about 105 GB, another account) stay until their cache works (reported).
- sccache 0.23.0 installed for our build account, proven on `kiln-core` only (a fresh folder: 55.9 s cold, 10.5 s warm) (reported). Limits: 20 GB for lanes, 20 GB for runners (reported).
- SP-12 at `869e742` (opening a Ticket never closes the cards panel): reviewed with no problems, Linux gate green (683 passed) (reported); done, merged without conflict, full check green.
- SP-13 (`70e0c8a`): reviewed; done, merged, full check green.
- Runner cache service `kiln-ci-sccache` installed by the user, 20 GB; no compile through it yet: unproven until the first CI run (reported).

## Running (agent names)
- None.

## Built, not landed
- Ephemeral builds, `run/app-split-ephemeral-builds` `244b361` (4 commits, 16 files, clean, not pushed): not finished, not reviewed (reported). Shown on the build machine: a green run leaves no lane or upload; a failed run keeps only its source and `test.log` (123 MB); with a deleted target folder a repeat run hit the cache 126 of 126 times (test step 180 s); a first full workspace run had 74 hits, 1250 misses, clippy 158 s, tests 432 s; cache 1 of 20 GiB; script tests 76 ok. Tested only with stand-ins: the 24-hour clean-up, the lock check, the low-space message, `bless.sh`. Never run on a real runner: the clean-up steps in `ci.yml`, `spike.yml` and `package.yml`. A job deletes its target folder only if sccache worked in that job, else keeps it and warns. Reviewer judges: the 24-hour clean-up goes by folder time and also deletes idle lanes of the old scripts, with failed runs' logs; the sccache-worked check counts the whole cache server, so another job's compiles could count and a target folder could be deleted wrongly. Open: `package-target` stays on self-hosted package jobs; Windows runners have no cache and keep target; sccache compiles run outside the build slot limits; script test `slots 4` failed once (75 instead of 0), not reproduced. Left: warm-cache full workspace run from a second lane; data-loss review; fix; land; CI proof after the first push. After it is merged, merged branches also lose their worktree and lane (the run 1 rule "leave other worktrees alone" predates this). Details: decision 049, `findings\ephemeral-builds-notes.md`.
- SP-16, `2ded6aa` (`app.rs` split): needs a review, including R-B1 and R-B3. Check that `panels::State::new` running before the struct literal does not change focus or tab order (reported).
- SP-17, `7813052` (`settings_view.rs` split): needs a review. Step 1, a green check before the change, did not pass: `e2e::scroll::a_wheel_passes_the_jump_button_and_a_press_does_not` timed out before any change, and `e2e::closing::a_pane_names_all_and_the_question_goes_when_the_work_ends` timed out once at the move commit; both passed in the last full run. Check whether SP-21 or SP-22 covers the closing test (reported).
- SP-18, `db9651b` (`terminal_area.rs` split): needs a review. Deviation to judge: `workspace_key` and `polled_at` stay on `TerminalArea` (reported).
- SP-19, `16795ac` (`ticker.rs` split): needs a review. The builder added `usage::State::new()` (reported).
- SP-20, `2f62256` (`phone/api.rs` split): reviewed, no problems; land it (reported).
- SP-21, `9473c8a`: fix round 1 of 2 done (records no longer claim an echo race; the 240 s limit also covers the child-program waits in `fresh.rs`); load run 20 of 20 green, 360 passed. Needs a re-check of only the two must-fix problems and the fix's diff, by a reviewer other than the builder. To judge: the load lanes did not hold slots all the time, against "three runs beside it" in `tests\TEST-PLAN.md`. No failure was ever reproduced. Minor: the Steps of `sub-plans\SP-21-e2e-load.md` still say "Fix the echo race" (reported).
- Common to SP-16 to SP-20: all trees clean, full checks reported green on both machines, test names unchanged against `a66b5b3`, GUI smoke not run (CI only); `real.py` exits 1 and the builders call that a pass because the unplaced names are in other files: the reviewer checks that against the sub-plan; no separate log line proves the Linux screenshot comparison ran; some doc comments still quote old field paths (minor). Details: `findings\SP-NN-notes.md` (reported).

## Next
The order of work is in `STATUS.md`, section "Next session: start here". CI runs block new builds on the same machine (decision 034): time the push between build waves.

## Waiting on the user
- At the end: the merge to `main` and the rules for `main`. Nothing else.

## Approvals and limits, the user's words
- "/dictator C:\Development\kiln\docs\plans\2026-12-26-app-split -- layers 1-4 are done. what is open here? start the work as you find the questions."
- "approved." Answer to: push `run/2026-12-26-app-split` to the public repository in batches after a check for secrets and personal information, and open one draft pull request to `main` that only the user merges; accept that `check.sh` does not run on macOS for this plan, macOS is a later item; the build machine's name is replaced by "the build machine" in the committed plan copy.
- "paralellize all that you can."
- "ok we need to delete the old builds on there." Answer to an exact list of old build folders.
- "you should be able to clear probably 400gb of storage. there is a mismanage in how the builds persist. they need to be deleted, whether thats worktrees that are merged or after the build is green, we need them always deleted. they need to be ephemeral, build and delete as we go. we cant have them persist. clean that machine up because that's improper management by you and the other agents. fix this so it doesnt happena gain"
- "i believe the cache is what we nee dto keep so we can allow builds to build quickly." Meaning for the work (reported): target folders are deleted; the shared compile cache (sccache) and the cargo home stay. The ephemeral-builds builder and the clean-up agent have been told; the builder must prove the cache works before it deletes target folders in CI.
- "yes install sccache" Answer to: install sccache on the Linux build machine, for our builds and the CI runners, 40 GB limit; CI build folders are deleted after each run only once the cache is proven to work; the runner part may need a sudo command from the user.
- "i think we can keep it open. theyre on opposite sides of the screen most of the time. otherwise, we can add a setting to close it after opening link from there so people have the option for it." Answer to the SP-12 cards panel question. Taken as: opening a Ticket never closes the cards panel; a setting to close it is a later option, not built now.
- "dont spawn more sub-agents after this set. after all these sub-agents finish out, let's write everything to status and update whatever handoff we use. i want to be able to do `/dictator C:\Development\kiln\docs\plans\2026-12-26-app-split` and that's it for the next session." Meaning: this session starts no new agent; the running ones finish; then the final status and handoff.
- "yes that proposed fix is fine." Answer to: agents check changes to the phone code (`crates/app/src/phone/`) on Linux only, and the Windows check runs once at the merge; saves up to about 12 minutes per check, but Windows-only faults show up later. This replaces the matching part of decision 025.
- "approved", in reply to the main session's question "Do you approve pushing commit 79919bb on the branch `docs/next-round-part-4` to the public repository?" Covers that commit on that branch only: no other branch, no force, no pull request, no merge.
- Not approved: any merge to `main`; the rules for `main`.

## Working rules from the speed check
- Builders and reviewers run only the tests their change touches; the full set runs once per merge batch.
- No load rounds beside merge checks.
- To measure: more test threads when slots are free; optimised dependencies in test builds.
- Causes (reported): 4 slots all in use; app tests take 240 to 584 s on 16 cores shared by all slots.

## Minor findings
- `docs/UI.md` lines 124 and 152 may name old paths of files SP-13 moved (in the SP-13 worktree one of the two names `app/src/warnings_model.rs`).
- Under `--on auto`, `both()` in `check.sh` returns this PC's result if the build machine drops out, so a green exit can lack the Linux comparison.
- An empty folder `.claude\worktrees\sp-13` is held by some program; it can be deleted later.
- A setting to close the cards panel after opening a Ticket is a later option, not built.

## Start the next session
Type only: `/dictator C:\Development\kiln\docs\plans\2026-12-26-app-split`
