# 057: No bypass on the `main` ruleset; "require branches to be up to date" stays off

**Status:** decided
**Decided by:** user, 2026-12-26, "do all propoesd fixes. i removed adminf rom bypass list"

**Decision:** the owner removed the admin role from the bypass list of ruleset 30285635 (`main needs a PR`). "Require branches to be up to date" (`strict_required_status_checks_policy`) stays off: each merge would make every open pull request rerun all 11 jobs. If the runners are down, the owner switches the ruleset off by hand. The two rule JSON files and their tests of SP-11 are dropped.

**Why:** The user's words above. Live answer of `GET repos/arenalkyle/kiln/rulesets/30285635` on 2026-12-26: `bypass_actors` `[]`, `current_user_can_bypass` `never`, `enforcement` `active`, `strict_required_status_checks_policy` `false`, 11 required checks.

**Affects:** `sub-plans/SP-11-main-rules.md`; decision 054 (auto-merge still needs all 11 checks; no admin path).
