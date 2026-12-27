# 026: Build order, most speed for least effort first
**Status:** decided
**Decision:** Set by the General, not by the owner:
1. The rule for the shared places, the timing before any move, and one check script that narrows, picks the machine and lets CI go first (R-C3 to R-C6, part E), with GitHub's rules for `main`.
2. Side by side: `local/card-minors`; the model move; the splits of the files it does not touch; the tests that fail under load.
3. The splits of `cards_panel`, `sidebar` and `cards_model`; the timing after the batch; the higher limit; the growth and replay tests.
4. The counts of this plan's own run.
**Why:** Step 1 is small and speeds up every later step. The owner wants "more parallel work".
**Rejected:** starting with the model move, which speeds up only model edits.
**Affects:** SPEC.md R-D2; keeps 012, 013 and 019.
