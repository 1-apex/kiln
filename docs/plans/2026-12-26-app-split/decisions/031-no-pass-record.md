# 031: Passes are not recorded
**Status:** decided
**Decision:** Set by the General, not by the owner: the record of passes is dropped. Narrowed checks stay.
**Why:** The 353 repeats counted a check after each new commit too. On an unchanged commit only 13 of 496 step runs were repeated, 5.6 minutes in all (`findings/15-same-commit-repeats.md`). The record would add ways for a broken change to land and save almost nothing.
**Rejected:** keeping R-E3 with the key of 027.
**Affects:** SPEC.md R-E2, R-E3, R-E4. Replaces that part of 024 and 027.
