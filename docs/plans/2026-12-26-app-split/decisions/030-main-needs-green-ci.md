# 030: GitHub refuses a merge into main until CI is green
**Status:** decided
**Decision:** The rules for `main` require one CI result and drop the approval. The result comes from a job that always runs, also for documents only, and is red unless every job it waits for passed or was rightly skipped. Set during the build, as 036 says.
**Why:** The owner chose 1a. Nothing requires CI today (C-040), and the approval was passed over each time (C-041). A workflow skipped by path or by `[skip ci]` would block the merge.
**Rejected:** a written rule only.
**Affects:** SPEC.md R-E5, R-E7.
