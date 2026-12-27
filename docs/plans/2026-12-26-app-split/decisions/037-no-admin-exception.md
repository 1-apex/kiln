# 037: Nobody merges into main past CI
**Status:** decided
**Decision:** The exception for admins goes. A red or missing CI result blocks every merge into `main`. When the runners are down, the owner switches the rule off in GitHub's settings and on again. Agents never switch it off, change it or work around it.
**Why:** The owner chose 1a. Agents use his login, so an exception for him is one for them.
**Rejected:** an exception for admins on pull requests.
**Affects:** SPEC.md R-E5, R-E8. Completes 030.
