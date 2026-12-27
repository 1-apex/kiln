# 021: CI runners give way to builds, then move away
**Status:** decided
**Decision:** Idle CI runners on the Linux build machine may be paused while it does builds. Later a separate machine takes over the runners, and the build machine does only Kiln's Rust builds. The plan works before that machine arrives. Machine and slot count are local settings, so the change is configuration.
**Why:** The owner: "yes, we can pause idle runners on the build machine for builds and whatever else." and "We will soon have another machine with 24+ threads to be used as well that will be just for the runners, then the build machine can be used entirely for rust builds for kiln (for now)". No date is known.
**Rejected:** waiting for the new machine.
**Affects:** SPEC.md R-C5, R-C6, and the later work.
