# SP-06 notes

- Build machine (read-only look): 16 cores, 27 GB memory, 72 GB of 444 GB disk free, cargo 1.100.1, nextest 0.9.154, `Xvfb`, `unshare`, `flock`, `env.sh` present, no sccache.
- `remote.sh` and `remote-lib.sh` read the environment only: a caller (SP-08) sources `check.env` and exports `KILN_BUILD_HOST` first.
- `remote_session <script>`: the script gets `remote-slot.sh` in front (so `D` and `in_slot`), must be all functions and end `main "$@"; exit $?` on one line. `env.sh` changes `HOME` and the folder.
- Logs: `$D/lanes/<lane>/src/target/check/<step>.log`; lane = worktree folder name. The machine needs `kiln-remote/incoming/` already.
- Measured: `--on build -p kiln-core` 108 s; default check of the workspace on both machines 255 s (build machine tests 175 s, PC 249 s).
- `check.env` written without `KILN_BUILD_RUNNERS` / `KILN_PC_RUNNERS` (values unknown): SP-07 must add them.
- Both Linux branches ran on the build machine: `overflow` with `KILN_NO_SKIP=1` and `slots` all ok. `slots priority` fails if started under `nice` (19 is the cap).
- While a slot is busy, each retry uploads the bundle again (every `KILN_POLL` seconds).
