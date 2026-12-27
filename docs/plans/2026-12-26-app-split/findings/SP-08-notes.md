# SP-08 notes

- Commit 63d3e77 on `run/app-split-sp-08`. Usage: `bash .github/scripts/bless.sh` in the worktree, after `check.sh --on build --steps test` with kiln-app in the run.
- `lane_name <folder>` now lives in `remote-lib.sh`; `remote.sh` uses it.
- Live on the build machine: only the refusal on a core-only log (exit 3). Copy, exit 5 and failed-run paths ran with stand-ins only; no real bless run yet.
- `bless.sh` does not wait for CI runners (R-C5): SP-07 changes `check.sh` and may need to cover it.
- The build machine's disk filled to 0 free during this run (scp "write remote ... Failure"), 18 to 24 GB free afterwards; `kiln-remote` was 302 GB.
