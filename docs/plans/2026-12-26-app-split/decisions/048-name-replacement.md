# 048: The build machine's name is replaced in the committed copy

**Status:** decided
**Decided by:** user, 2026-12-26, answer "approved." to the proposal below

**Decision:** In the copy of the plan folder that SP-31 commits, the build machine's name is replaced by "the build machine". The name is not written into any file, log or report. SP-31 has a step for the replacement and a checkable item that no file in the committed copy holds the name.

**Proposal (the coordinator's text, not the user's words):** "in the copy of the plan folder that SP-31 commits, replace the build machine's name with 'the build machine'"

**Why:** The copy goes to the public repository, and PLAN.md and SPEC.md R-C4 keep the machine's name out of tracked files outside `docs/plans/`. The user answered "approved." to this proposal, given together with the proposals of decisions 046 and 047.

**Rejected:** none recorded.

**Affects:** SP-31 (Steps and Tests); PLAN.md "Global Constraints" (no tracked file outside `docs/plans/` names the machine).
