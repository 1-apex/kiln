# 017: Checks are offloaded to the Linux build machine
**Status:** decided
**Decision:** Checks run on the Linux build machine, and the limit goes up there first. The PC stays at four.
**Why:** The owner chose 3a: "we need to offload to the build machine."
**Rejected:** raising the limit on the PC, alone or as well.
**Affects:** SPEC.md R-C2, R-C3; narrows 008.
