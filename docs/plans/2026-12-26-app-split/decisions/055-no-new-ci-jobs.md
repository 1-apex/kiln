# 055: No new CI jobs; the running jobs are the required checks

**Status:** decided
**Decided by:** user, 2026-12-26, "i dont want another new job called ci result, that's going to enlarge our issue of having too little runers. we'd need a runner for that. just mark all the jobs currently running as required."

**Decision:** the plan adds no CI job. The 11 existing jobs are the required checks on `main`; their names stay.

**Why:** The user's words above: too few runners.

**Rejected:** one `ci result` job that waits for the others.

**Affects:** decision 030 (the one result job); SP-10, SP-11; `HANDOFF-RUN4.md`.
