# 041: The check scripts stay bash, with one local settings file

**Status:** decided
**Decided by:** delegated (planner)

**Decision:** The scripts stay bash, with PowerShell only for the Windows slot. Settings come from `~/.config/kiln-dev/check.env`. An empty list of runners means that a machine never waits for CI.

**Why:** They grow from `check.sh` and run without being compiled first.

**Rejected:** an `xtask` crate in Rust.

**Affects:** SPEC.md R-C3 to R-C6; SP-04 to SP-09.
