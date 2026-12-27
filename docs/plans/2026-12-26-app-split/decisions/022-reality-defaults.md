# 022: Defaults from the reality check
**Status:** decided
**Decision:** Defaults set by the General, not by the owner:
- The replay reads the new files themselves, by a script in the repo, and lists names it cannot place.
- The first move also changes `crates/core/tests/deps.rs`, which fails once `app` uses the new crate.
- Our ADR keeps number 0030. The unmerged `local/ghost-setup` also has a 0030; it waits (016) and takes the next number.
- Screenshots are compared in CI on Linux and macOS, as today.
- A test checks that `app` holds none of the moved modules.
**Why:** Each closes a gap in `findings/10-reality-check.md` without changing what a user sees.
**Rejected:** renumbering the approved ADR.
**Affects:** SPEC.md R-A2, R-A3, R-A7, R-B2, R-B7.
