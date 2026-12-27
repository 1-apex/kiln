# 032: Defaults for the check script
**Status:** decided
**Decision:** Set by the General, not by the owner:
- One script checks on either machine. It asks for a free slot without waiting; with none free on the first machine it tries the second, and waits only when both are full.
- The machine and each machine's number of slots come from local settings; with none set, it runs on the PC with four slots.
- It takes several crates and a list of steps, and works out the crates from the change by itself.
- It builds on `check.sh`. A test with stand-ins for `cargo` and `ssh` runs in CI on Windows and Linux.
- Older plans under `docs/plans/` keep the machine's name.
- `local/ci-speed` stays unmerged.
**Why:** Each closes a gap in `findings/16-reality-build-machine-review.md`.
**Rejected:** a script per machine.
**Affects:** SPEC.md R-C3, R-C4, R-C6, R-E1.
