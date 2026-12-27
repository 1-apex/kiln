# 049: Builds are ephemeral; the shared compile cache stays

**Status:** decided
**Decided by:** user, 2026-12-26 (the rule and the install); the numbers and details below were chosen by agents

**User's words:** "there is a mismanage in how the builds persist. they need to be deleted, whether thats worktrees that are merged or after the build is green, we need them always deleted. they need to be ephemeral, build and delete as we go. we cant have them persist. [...] fix this so it doesnt happena gain" Then: "i believe the cache is what we nee dto keep so we can allow builds to build quickly." And "yes install sccache" (asked about: the build machine, for our builds and the CI runners, 40 GB limit, CI build folders deleted after each run only once the cache is proven to work).

**Decision:** A green run on the build machine deletes its lane and bundle, once the logs are back on the PC. A red run deletes the build output and the bundle. A successful bless deletes the lane. Every new run first deletes leftovers that no run holds. A job on an own runner ends by deleting `target` and `spike/target`, only after the shared cache has proven itself in that job. No clean-up step deletes the compile cache or the cargo home. Whoever merges a branch also removes its worktree and lane, once the merge is checked.

**Chosen by agents:**
- A leftover is deleted after 24 hours. No run starts on the build machine with under 20 GB free.
- A red run keeps the logs (`target/check`) and, when there is a test log, the lane's source and `.git` at that commit, which `bless.sh` needs. The test images go back to the PC (`target/build-machine`) and are deleted there with the rest of the output.
- The cache: 20 GB for the build account and 20 GB for the runners, each on its own socket.
- "Proven in that job": sccache ran more compiles than at the job's start and counted no new cache error.

**Why:** The disk filled to 0 free. Lanes were 11 to 15 GB each and nothing deleted them.

**Cost:** Every run now builds with an empty target folder. Where there is no working cache, that is a full compile. Times are in `findings/ephemeral-builds-notes.md`.

**Rejected:** deleting on a timer only; keeping target folders under a size cap; deleting CI target folders without a proven cache.

**Affects:** `.github/scripts/`, `.github/workflows/`, `docs/CI.md`, `docs/phases/README.md`.
