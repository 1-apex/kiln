# 042: Starved waits get more room, races get a real fix

**Status:** decided
**Decided by:** delegated (planner)

**Decision:** Tests that fail only under load are first run under load. A race is fixed at its cause. A wait that was only starved gets a longer limit, in the tests alone. Limits in the product stay.

**Why:** The limits guard against hangs; they do not test speed. A longer one hides no failure and is not a retry.

**Rejected:** retries; leaving the tests and keeping the limit at four.

**Affects:** SPEC.md R-C1; SP-21 to SP-23.
