# SP-07 notes

- Built and committed on `run/app-split-sp-07` (9736a3b, ca026d3), not pushed or merged.
- First step proven (2026-12-26, reported): during CI at 20:52:43Z all 8 runners were busy; the `gh api` query gave 8 names at 20:53:12Z and 0 at 21:17:19Z after the runs ended. R-C7: routing and the README rule already match. SP-07 done; merged in `18f9c80`.
- Seen with idle runners only (2026-12-26): the `gh api` line exits 0 and prints nothing; 8 runners listed.
- `check.env` now has `KILN_BUILD_RUNNERS` (5 names) and `KILN_PC_RUNNERS` (3 names).
- A settings value must not sit as a literal after `KILN_BUILD_HOST=` in a tracked file: `kiln-core::shape` fails.
- A full `check.sh` that runs both machines did not fit in 10 minutes; `--on build` and `--on here` each did.
- `overflow.sh` and `run.sh` do not unset `KILN_*_RUNNERS`: with them exported in the shell, those tests would ask the real `gh`.
