# 054: Pull requests are merged with auto-merge once all checks pass

**Status:** decided
**Decided by:** user, 2026-12-26, "i setup "allow auto-merge" which allows you to set auto-merge on PRs. so, when all checks pass, we merge it. Let the general know he can turn this on and have everything and anything merged. I'm fine with this being approved. If it passes CI, we have checked it as thoroughly as possible. Do this"

**Decision:** agents may turn on auto-merge on pull requests with base `main`; each merges (merge commit) after all 11 checks pass. Never `--admin`, never a push to `main`. A step auto mode denies goes to the user.

**Why:** The user's words above.

**Affects:** decisions 046 and 050 ("only the user merges"); `HANDOFF-RUN4.md`.
