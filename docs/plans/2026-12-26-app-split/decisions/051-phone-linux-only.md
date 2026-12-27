# 051: Changes to the phone code are checked on Linux only

**Status:** decided
**Decided by:** user, 2026-12-26, "yes that proposed fix is fine." (`HANDOFF-RUN2.md`, line 52)

**Decision:** Changes to `crates/app/src/phone/` are checked on Linux only, and the Windows check runs once at the merge. This replaces the matching part of decision 025.

**Question answered:** agents check changes to the phone code (`crates/app/src/phone/`) on Linux only, and the Windows check runs once at the merge; saves up to about 12 minutes per check, but Windows-only faults show up later.

**Why:** The user's words above.

**Rejected:** none recorded.

**Affects:** decision 025; `.github/scripts/check.sh` and its script test (built on `run/app-split-051`).
