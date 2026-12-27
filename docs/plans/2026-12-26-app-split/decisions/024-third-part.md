# 024: The plan also takes in review, fixing and landing
**Status:** decided
**Decision:** A third part fixes the largest measured causes there. No fix may weaken a check. In the last run, checks took 61% of 2,259 agent minutes and coding about 24%:
- The full set ran 114 times, though the rule is once per merge batch: builders, fixers and reviewers run checks for the crates they touched, by a script that can narrow every step.
- An agent repeated the same check 353 times in 675 calls: the result is recorded by commit, and an unchanged commit is not checked again.
- Waiting for a slot took at least 152 minutes: part C raises the slots.
**Why:** The owner chose 2a. Figures: `findings/14-transcript-times.md`. The list is the General's.
**Rejected:** a second plan; the split and the build machine only.
**Affects:** SPEC.md part E.
