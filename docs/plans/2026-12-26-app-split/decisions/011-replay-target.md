# 011: The split is proved by a replay
**Status:** superseded by 023
**Decision:** Replay the changes of the last plan against the new files. Pairs of sub-plans that share an app file fall from 143 to 71 or fewer.
**Why:** The owner chose 1a. The result is known before the next plan starts.
**Rejected:** judging by the next plan.
**Affects:** SPEC.md R-B2. The target is asked again if `findings/07-file-split.md` shows it is wrong.
