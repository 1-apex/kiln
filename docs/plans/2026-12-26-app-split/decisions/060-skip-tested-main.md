# 060: `main` does not build a tested tree again on Linux and Windows

**Status:** decided
**Decided by:** user, 2026-12-27, "yes, free the runners off of main with that change."

**Decision:** on a push to `main` whose git tree is one on which all 11 required checks passed in a pull request run, the Linux and Windows jobs do nothing. The macOS jobs still run. Anything unsure runs every job. No CI job is added (055).

**Why:** `main` repeated tested work on the self-hosted runners (`findings/speedup-machines.md`).

**Rejected:** a new job that looks it up once (055); comparing with the pull request head's tree, as a run tests the head merged with `main`; skipping macOS, whose caches only `main` runs save.

**Affects:** `.github/workflows/ci.yml`; `.github/scripts/ci-tested.sh`; `docs/CI.md`.
