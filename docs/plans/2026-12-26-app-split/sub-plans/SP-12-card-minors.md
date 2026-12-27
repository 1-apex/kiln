---
id: SP-12
title: Finish and land `local/card-minors`
kind: code
repo: kiln
model: sonnet
depends_on: [SP-06]
risk: none
status: done
---
## Goal
The four commits of the local branch `local/card-minors`, with its stopped last commit finished, are merged and green on this sub-plan's branch.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/SPEC.md`, requirement R-B6.
- `rtk git log --oneline origin/main..local/card-minors`, then `rtk git show local/card-minors` (the last commit, "wip: cards panel minors, stopped").
- `docs/UI.md`: the paragraphs that begin "Asked by the user on 2026-12-23: a card carries" and "A result card (the panel only)".

## Files
- Modify (by the merge): `crates/app/src/cards_panel.rs`, `cards_panel/copy.rs`, `cards_panel/result.rs`, `cards_panel/viewer.rs`, `image_view.rs`, `sidebar.rs`, `docs/UI.md`
- Test: `crates/app/src/e2e/cards.rs`

The branch is checked out in `C:/Development/kiln/.claude/worktrees/lane-c`. Leave that worktree and the branch itself alone; merge the branch into your own branch. A trial merge with `origin/main` had no conflict.

## Interfaces
None.

## Tests
The last commit makes three changes. Its tests, all in `e2e::cards`:
- `folding_a_part_lets_go_of_its_picture` (changed): a picture inside a part has its own index, `PART_SHOTS` = 256 per part (the first part's first picture is 256); folding the part shrinks it.
- `folding_a_part_leaves_a_top_picture_grown`: a top picture grown (index 0) stays grown when a part is toggled.
- `a_part_row_unfolds_and_folds_from_the_keyboard`: focus plus Enter opens part 0, Enter again closes it.
- `the_ticket_link_closes_the_panel_only_when_the_ticket_opens`: following a link to the missing `kiln-999` leaves the cards panel open and no Ticket shown; following a real Ticket shows it and closes the panel. The closing moved from `cards_panel.rs` to the `AreaEvent::OpenTicket` arm in `sidebar.rs`.

One of these is said to be half done. Which one could not be told by reading: all four bodies are complete and end in `h.finish()`, and none has been run. Run them and find out. The two keyboard tests reach their control by `window.focus_next`, so check that they press the control they mean (the ticket test calls it once and assumes the Ticket link comes first).

The branch changes the assertions of the first test on purpose; keep them.

## Steps
- [ ] `rtk git merge --no-ff local/card-minors` in your worktree: no conflict.
- [ ] `bash .github/scripts/check.sh --on here -p kiln-app --steps test -- e2e::cards`. Note each failure and its assertion.
- [ ] Fix each failure in the product code where the behaviour above is not met; fix a test only where it does not do what its name says (for example it focuses the wrong control). Add no retry and no sleep.
- [ ] Look for behaviour of the three changes that has no test or is only partly written (for example the full-screen picture viewer for a picture inside a part, which now looks pictures up by index).
- [ ] If a change stays unclear, leave that change and its test out, land the rest, and report what was left out and why, for the owner.
- [ ] Commit locally: `fix(app): finish the cards panel minors`. No push.
- [ ] Last, with nothing uncommitted or untracked: `bash .github/scripts/check.sh -p kiln-app --on build` passes (format, lint and tests on Linux, where screenshots are compared). After a fix, commit and run it again.

## Gate
Standard.

## Report
Standard. Also name the half-done test, or say none was found.

## Out of scope
Splitting `cards_panel.rs` or `sidebar.rs` (SP-24, SP-25); new card features; screenshot baselines.

## Stop and report when
Standard. Also: the merge has a conflict, the fix needs a UI behaviour that `docs/UI.md` does not decide, a Linux screenshot differs from its baseline (do not bless it), or no Linux machine is reached.
