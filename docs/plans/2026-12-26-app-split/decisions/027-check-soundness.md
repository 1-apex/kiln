# 027: Fewer checks must not let a broken change land
**Status:** decided
**Decision:** Rules set by the General, not by the owner:
- A narrowed run covers the changed crates and every crate that depends on them. A change to a manifest, or to a file outside the crates, runs the whole workspace.
- The full set is format, build, lint, all tests, doctests and smoke on Linux, with the lockfile as committed. CI adds Windows and macOS.
- Narrow and full runs build `serde_json` with the same features.
- A pass counts only for the same commit, exact command, machine, system, toolchain, tool versions and settings, from a clean checkout. A pass after a failure on the same commit is not recorded. A narrowed pass never counts as a full one.
- The merge batch and CI never read the record. What lands contains the newest `main`, and every CI job passed on it.
**Why:** `findings/17-check-soundness.md` found each of these routes open.
**Rejected:** trusting the record when landing.
**Affects:** SPEC.md R-E1, R-E2, R-E3, R-E5, R-E6; narrows 024.
