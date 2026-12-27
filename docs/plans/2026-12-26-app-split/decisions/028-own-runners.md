# 028: CI runs on the owner's runners, GitHub's only for macOS
**Status:** decided
**Decision:** Windows and Linux CI run on the owner's own runners, also after the new machine arrives; macOS runs on GitHub's. The Windows runners on the PC stay in service. Idle runners of the other project may be paused too, never one with a job. Pull requests from other people stay on GitHub's machines, on every system.
**Why:** The owner: "we use our own runners. that's how it's going to be. only use github's for mac." and 2b. The repo is public, so outsiders' code on his machines is a risk; that last part is a default he was told of.
**Rejected:** routing Linux or Windows to GitHub.
**Affects:** SPEC.md R-C5, R-C7. Replaces the disabling of runners in 025; keeps 021.
