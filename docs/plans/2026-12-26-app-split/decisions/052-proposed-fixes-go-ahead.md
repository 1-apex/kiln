# 052: Proposed fixes go ahead without asking

**Status:** decided
**Decided by:** user, 2026-12-26, "always approved to do that. continue forward. mark on each PR which phase they are of the plan like #/# so i know. im leaving so your proposed fixes are fine to take forward and take action on."

**Decision:** Failed CI jobs are rerun once, one pull request at a time, with no builds of ours running; anything that fails again gets a real fix, not another rerun; from now on pushes go one pull request at a time. This holds for later pull requests too, and proposed fixes go ahead without asking. Each pull request is marked with its phase of the plan. It does not cover merges to `main`, the rules for `main` (SP-11), releases, spending money, or anything that cannot be undone.

**Added by the user, 2026-12-26:** "yes, titles must include phase number or ticket number (if ticket is matched, which these arent.) I want you to run until we hit 65% usage of our 5 hour session. Polling every 10ish minutes with a sub-agent doing just that and reporting back the usage % of our 5h window. Have it read back to us what the % is now so we know that works. When it hits 65%, i want you to tell the generals that this is the last round of sub-agents to be working. That will conclude the work in this session. send the prompt to me again and when the general closes out, report the table of what was completed. send me that % now"

**Title rule:** every pull request title names its phase out of the plan (`[n/31]`), or its ticket number if a ticket matches; none does here. The stop rule at 65% is in `HANDOFF-RUN3.md`, "Limits".

**Question answered:** ("that" in the user's words) rerun the failed CI jobs once, one pull request at a time, with no builds of ours running; anything that fails again gets a real fix, not another rerun; from now on push one pull request at a time.

**Why:** The user's words above: the user is away and the run must go on without questions.

**Rejected:** none recorded.

**Affects:** decision 050; `HANDOFF-RUN3.md`; STATUS.md.
