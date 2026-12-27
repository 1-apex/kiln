# 025: Both machines build, and the PC gives up its CI runners
**Status:** decided
**Decision:** The build machine is used first, and the PC takes the overflow, up to its four runs. The self-hosted Windows runners on the PC are disabled. Before that, one CI run with the same jobs on GitHub's machines must be green.
**Why:** The owner chose "3a -- you can also disable the windows runners that we host." Until now the PC may start no cargo run while CI runs (`docs/phases/README.md`).
**Rejected:** keeping the PC for Windows-only checks.
**Affects:** SPEC.md R-C3, R-C7; `docs/phases/README.md`.
