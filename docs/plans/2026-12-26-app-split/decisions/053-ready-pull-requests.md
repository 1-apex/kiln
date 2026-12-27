# 053: Pull requests of this plan are opened ready for review

**Status:** decided
**Decided by:** user, 2026-12-26, "ok so just mark them as ready to begin with so we dont run CI twice, or fix the ci.yaml so it only runs the tests once per this, dont need to rerun on draft -> pull request."

**Decision:** pull requests of this plan are opened ready for review, so CI runs once; a failed one goes back to draft; ci.yml is not changed.

**Question answered:** how to stop CI running twice (opened as draft, then marked ready).

**Why:** The user's words above.

**Rejected:** changing `ci.yml` so a draft marked ready does not rerun.

**Affects:** decisions 046 and 050 (the "draft" part); `HANDOFF-RUN3.md`.
