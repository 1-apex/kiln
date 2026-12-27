# 034: Runners are never paused, and CI goes first
**Status:** decided
**Decision:** No runner is paused, of either project. While a CI job runs on a machine, no new build starts there; builds already running finish. How, set by the General:
- Before a run takes a slot, the check script asks GitHub which of Kiln's runners are busy. A busy one closes that machine for new builds: the run tries the other machine, else waits and asks again.
- If GitHub does not answer, the build starts.
- A local setting turns this off for a machine that no longer runs CI.
- The first build step that needs it proves it with a real CI run. If busy runners do not show, the fallback is the lock in `findings/19-runner-sharing.md`; if that fails too, builds start without waiting.
- When the new machine takes Windows and Linux, the old runners retire. If it cannot take Windows, the PC keeps its three.
**Why:** The owner chose 1a in round 8. GitHub's list already shows busy runners (C-044), so nothing has to be installed or cleaned up after a crash.
**Rejected:** pausing idle runners; a lock set by the runners' job hook, as more parts for the same result.
**Affects:** SPEC.md R-C5, R-C7. Replaces the pausing in 021 and 028.
