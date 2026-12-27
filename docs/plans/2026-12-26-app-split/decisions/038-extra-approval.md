# 038: The extra approval for unattributed changes stays on

**Status:** decided
**Decided by:** delegated (main session)

**Decision:** The setting `require_extra_approval_for_unattributed_changes` stays true in the new rules for `main`.

**Why:** It was to be switched off only if it has an effect with no approval required. GitHub documents that it has none then (https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets).

**Rejected:** switching it off, which loosens a protection for nothing.

**Affects:** SPEC.md R-E5; SP-11.
