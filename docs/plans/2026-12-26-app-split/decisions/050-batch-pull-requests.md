# 050: The work ships as several small draft pull requests, one per batch

**Status:** decided
**Decided by:** user, 2026-12-26, "ok do the smaller pull requests. push it in batches. fix the dictator skill as such or whatever else locally says to do 1 large PR."

**Decision:** The plan's work is pushed to the public repository in batches, each on its own branch and after a check for secrets and personal information. One draft pull request to `main` is opened per batch, starting with what is already merged on the run branch; batches that depend on each other are stacked. Each is marked ready when its reviews and CI are green. Only the user merges. This replaces the "one draft pull request" part of decision 046.

**Question answered:** push the plan's work to the public repository in batches, each on its own branch and after a check for secrets and personal information; one draft pull request to `main` per batch, starting with what is already merged on the run branch; each marked ready when its reviews and CI are green; only the user merges.

**Why:** The user's words above.

**Rejected:** one draft pull request for the whole plan.

**Affects:** decisions 036, 044, 046; PLAN.md "Execution"; STATUS.md; SP-07, SP-11, SP-31.
