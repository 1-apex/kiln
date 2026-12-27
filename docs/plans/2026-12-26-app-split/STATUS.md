---
updated: 2026-12-27
---
# App split status

## Next session: start here
- `/dictator C:\Development\kiln\docs\plans\2026-12-26-app-split`
- `Handoff: C:\Development\kiln\docs\plans\2026-12-26-app-split\HANDOFF-RUN6.md`
- Its "Next", "Limits" and "Approvals" are the ones in force (decisions 054 to 058).

## Current state
- **`main`:** `7ce40da` (#50), documents only, so it started no run; the run before it, 52068260866 on `b3eddc1` (#49), green (checked with git and gh).
- **Ruleset for `main`:** no bypass, 11 checks, "up to date" off (checked with gh).
- **Done:** 31 of 31 phases. SP-01 to SP-31; SP-11 closed by decision 057 and #48; SP-29 closed by decision 059; SP-22 and SP-23 load rounds 50/50 and 20/20, 12 of 12 full runs green beside them (reported).
- **SP-29:** merged (#49), closed by the owner. One timeout's cause proven; the other "likely slow disk, not proven" (`findings/SP-29-notes.md`).
- **SP-31:** finished by its own pull request `[31/31]`, which carries a copy of this folder.
- **In progress:** nothing; `[31/31]` is merged (#50).
- **Next:** nothing in this plan.
- **Waiting on the user:** which further speed-ups to apply (the first, skipping tested jobs on `main`, is decision 060).

## Limits
- Merge only by `rtk gh pr merge <number> --auto --merge` after the 11 checks (054); no `--admin`, no push to `main`; no new CI jobs (055); locally only build, lint and the tests the change touches (056); stop at 65% of the 5-hour window; no feature or fix lands besides the plan and card-minors (016).

## Pointers
- **Order and landing:** `PLAN.md`, "Execution" and "Sub-plans". `QA.md` stays, untracked.
- **Delegated choices:** decisions 038 to 045, for the owner to veto.
- **Earlier runs:** `HANDOFF.md`, `HANDOFF-RUN2.md` to `HANDOFF-RUN5.md`.

## Minor findings
- `e2e::scroll::a_wheel_passes_the_jump_button_and_a_press_does_not` and `e2e::closing::a_pane_names_all_and_the_question_goes_when_the_work_ends` time out under load and have no owner.
- `docs/phases/README.md:76` does not say outright that the one-call changes are free for all.
- `.github/scripts/steps.sh:49-66` prints only the FAIL line for a compile error or failed doctest.
- `check.sh -p none` runs nothing and exits 0.
- `documents_read` misses paths built with `join()`.
- `.github/scripts/check.sh:59`: a malformed list line without a folder silently skips that document.
- `crates/core/tests/shape.rs:29`: `.exists()` should be `.is_file()`.
- `slot.sh:42`: Git Bash converts `//x`-style arguments.
- `slot.sh:26-28`: a restarted sccache server can inherit fd 9 and hold the slot.
- `docs/CI.md:54` does not say `check.sh` needs Windows or Linux.
- SP-06, `check.sh:188`: the PC half has no trap, so killing only `check.sh`'s pid leaves a waiting PC half that later starts cargo.
- SP-06, `check.sh:201`: use `git status --untracked-files=all` and treat a failed status as dirty.
- SP-06, `remote-slot.sh:24`: `KILN_BUILD_SLOTS` of 0 or non-numeric makes `--on build` wait forever.
- SP-06: each busy retry re-uploads the bundle.
- SP-07, `check.sh:141-142`: the CI wait is skipped silently when `gh` is missing, logged out or slow.
- SP-07, `check.sh:175-185`: GitHub is asked every 10 s per waiting run; ask every 30-60 s.
- SP-07, `tests/overflow.sh:21`, `tests/run.sh:6`, `tests/slots.sh:16`: `KILN_*_RUNNERS` are not unset.
- SP-08, `bless.sh:165`: does not wait for busy CI runners (R-C5) and no sub-plan covers it.
- SP-08: no real bless run has happened yet.
- SP-09, `merge-batch.sh:95`: `result.md` does not show "connection lost".
- SP-09, `merge-batch.sh:43`: `git merge` overwrites an ignored untracked file (older behaviour).
- SP-09, `merge-batch.sh:20`: untracked files are missed if `status.showUntrackedFiles=no`.
- SP-09, `merge-batch.sh`: a reused `KILN_MERGE_OUT` can leave an old `result.md`.
- SP-09: `result.md` names the failed test but not its message, and its `log=` path points at an older local file.
- SP-13: the dependency test ignores dev-dependencies, so `gpui` as a dev-dependency of `kiln-app-model` would pass.
- User's idea: a setting to close the cards panel after a Ticket is opened from it. Later option, not built.
- `check.sh` on both machines did not finish in 10 minutes in one call; run `--on here` and `--on build` apart.
- Under `--on auto`, `both()` in `check.sh` returns this PC's result if the build machine drops out, so a green exit can lack the Linux comparison.
- An empty folder `.claude\worktrees\sp-13` is held by some program; it can be deleted later.
- e2e helpers that spawn git do not clear inherited git variables: `cards.rs`, `ghosts.rs`, `live_card.rs`, `no_comments.rs`, `page_shots.rs`, `phone.rs`, `search.rs`, `sessions.rs`, `status_bar.rs`, `ticket_usage.rs`, `warnings.rs`.
- `core/src/gitinfo.rs:23`, `quickopen.rs:37` and `session/launch.rs:151` follow an inherited `GIT_DIR` (read only).
- The index file lock at `core/src/index/mod.rs:221` has no time limit.
- `core` `externals.rs:65` can read before it writes in a deferred transaction (untested inference: could give "database is locked").
- `.github/scripts/tests/ci-tested.sh:20`: the stand-in `gh` ignores the query, so removing `&event=pull_request` from `ci-tested.sh:31` fails no test.
- `.github/workflows/ci.yml:22`: `actions: read` is workflow-wide, though only the lookup in four jobs uses it.
