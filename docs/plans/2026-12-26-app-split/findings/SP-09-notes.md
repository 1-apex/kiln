# SP-09 notes

- Built and committed on `run/app-split-sp-09` (a8d79fc), not pushed or merged.
- `merge-batch.sh` now runs one `check` step (`check.sh --on build`, full set); log `check.log`.
- Untracked files now stop a batch (exit 2): the run worktree needs a fully clean `git status`.
- Not run for real on the build machine; stand-ins only (the no-Linux case runs the real `check.sh`).
