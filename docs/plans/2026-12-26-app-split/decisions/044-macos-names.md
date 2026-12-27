# 044: macOS test names come from a run started by hand

**Status:** decided
**Decided by:** delegated (planner)

**Decision:** The `ci` workflow is started by hand on the pushed run branch, so that the macOS tests run while the pull request is still a draft.

**Why:** Drafts skip the macOS tests, and R-A4 needs their names after the batch.

**Rejected:** comparing only after the pull request is marked ready.

**Affects:** SPEC.md R-A4; SP-31.
