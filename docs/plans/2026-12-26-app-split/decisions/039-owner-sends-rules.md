# 039: The owner sends the rules for main himself

**Status:** decided
**Decided by:** delegated (main session)

**Decision:** The build prepares the rules file, the saved present rules, and the commands to send, read back and restore. The owner runs them just before the merge. The file changes only what 030, 036 and 037 name; the read-back compares the whole ruleset. No agent sends it, also not as a test. The run stops there with the pull request green.

**Why:** It fits 036, which sets them before the merge, and 037, by which agents never change them.

**Rejected:** an agent sending it after a yes from the owner.

**Affects:** SPEC.md R-E5, R-E8; SP-11.
