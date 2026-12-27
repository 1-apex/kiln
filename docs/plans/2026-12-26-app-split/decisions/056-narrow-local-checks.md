# 056: Local checks are narrow; the full test run is in pull request CI

**Status:** decided
**Decided by:** user, 2026-12-26, "yes" (in answer to exactly the proposed fix below)

**Decision:** locally run only build, lint and the tests the change touches; the full test run happens only in the pull request's CI, which must pass before the merge.

**Why:** The user's answer above. A full local test run is not needed when CI runs it on every pull request before the merge.

**Affects:** the full local test run in decisions 024, 027 and 040 ("the full set per merge batch"); `STANDARD.md` Gate; `PLAN.md` Gates and its last line; `SPEC.md` R-E2; `tests/TEST-PLAN.md` and `sub-plans/SP-29-higher-limit.md` where they call for full local runs; `sub-plans/SP-11-main-rules.md` and `sub-plans/SP-31-run-counts.md` where they count or name full runs.
