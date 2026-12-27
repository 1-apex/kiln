# Ephemeral builds: notes

Branch `run/app-split-ephemeral-builds`, head `e19a233`, six commits on `d034ea5`. Not merged, not pushed. Decision 049. The data-loss review found a lane race, fixed in `d49fd6c`; the fix itself is not yet reviewed.

## Done
- `remote-clean.sh` (new): deletes a lane after a green run, the build output after a red one, and unheld leftovers older than 24 hours; refuses a run under 20 GB free.
- `remote.sh` fetches `target/check` and `target/e2e/out` to `<worktree>/target/build-machine` before it deletes anything. A green run whose fetch failed is not cleaned.
- Each run writes its id to `<lane>/run-id` under the lane lock. Fetch, bless's image fetch and clean-up take the lock and check it; another id, no id or a held lock means nothing is copied or deleted. A missing lane or empty archive is a failed fetch; a red run whose fetch failed keeps `target/e2e`.
- Builds on the build machine use sccache (set in `remote-slot.sh` only).
- CI: `ci-use-sccache.sh`, `ci-drop-target.sh`, steps in `ci.yml`, `spike.yml`, `package.yml`.
- `docs/CI.md`, `docs/phases/README.md`, decision 049, `TREE.md` (plan files are untracked, in the main checkout).

## What is tested, and on what
- Lane deletion, live on the build machine, own lane only:
  - red run (one shape test failed, on a line of the new test script, since fixed): lane 123 MB with source and `test.log`, bundle gone, log back on the PC;
  - green `-p kiln-core --steps test`: 1319 passed, no lane and no bundle left;
  - green `--workspace`: fmt, clippy, 2130 passed, 5 skipped, no lane and no bundle left.
- 24-hour sweep, held lock, odd names, symlink, empty name, 20 GB refusal, bless: `tests/ephemeral.sh` only, under a fake HOME with stand-in ssh and scp on the build machine. No real bless run. The sweep deleted nothing on the real folder as far as checked (no lane or bundle was older than 24 hours before the live runs).
- CI target deletion: `tests/ephemeral.sh` with a fake sccache only. Never run on a runner. The first CI run after a push is the proof (BLOCKED).
- `tests/lanes.sh` (7 cases, the race and its neighbours): all 7 fail on `244b361`, all pass after the fix (build machine; skipped where there is no `flock`).
- `tests/run.sh` on `d49fd6c`, once each: build machine with `KILN_NO_SKIP=1` 83 ok, 0 skipped, 0 failed; this PC 59 ok, 19 skipped, 0 failed. `e19a233` changes one line of `lanes.sh`, which alone was run again (7 ok).
- One earlier full run had `FAIL slots 4: got [command gone, then 75], want [command gone, then 0]`. `slots.sh` and `slot.sh` are unchanged; later full runs passed. Possibly caused by orphaned test processes of a run that was cut off. Not investigated.

## Cache and cost
- Build machine: `~/.cache/sccache-kiln`, limit 20 GiB, 1 GiB used after these runs, own unix socket, sccache 0.23.0.
- Warm cache, deleted target (`-p kiln-core --steps test`): 126 hits, 0 misses, 0 errors; test step 180 s, of which the tests 148 s.
- The same command in the earlier red run, cache less filled: 201 s, tests 151 s.
- Cold cache, workspace: 1329 compiles, 74 hits, 1250 misses; clippy 158 s, test step 432 s (tests 229 s); 708 s with the slot wait.
- Warm cache, workspace, second lane with another name (`e19a233`, green, lane and bundle gone after): 1329 compiles, 1324 hits, 0 misses, 0 errors; clippy 82 s, test step 501 s (tests 361 s), 2130 passed, 5 skipped; 1331 s in all, of which about 12 min waiting while CI ran on the build machine. Alongside: other lanes (`sp-14`, `sp-24`, `sp-25`), load 8 to 14 while compiling.
- The same on `d49fd6c` just before: clippy 58 s, test step 704 s (tests 571 s), red on the machine-name shape test (the new script test, fixed in `e19a233`); 801 s in all. Alongside: `c1`, `run-app-split`, `sp-24`, load 20 to 85. Its cache counts were lost.
- The sccache server exits after 10 idle minutes and its counters go with it: read them while the run is going. A CI job whose tests outlast that would read reset counts and keep its `target` (not checked on a runner).
- From the install (another agent, not checked here): `-p kiln-core` cold 55.9 s, fresh folder with warm cache 10.5 s, 123 of 123 hits.
- Runners: service `kiln-ci-sccache` active (`systemctl is-active`), `/usr/local/bin/sccache` 0.23.0, `~/.cache/sccache`, limit 20 GiB, nothing compiled yet.

## Left, and for the review
- Sweep: a lane counts as old by the time its folder was last touched. The old `remote-slot.sh` recreates `privtmp` on every run, which refreshes that time, so an old-script lane is deleted by the sweep only once it has been idle for over 24 hours, with any red-run log in it.
- A run id is written only by the new `remote-slot.sh`. An old-script run that took a lane after a new one leaves the id in place; only the commit check guards that case, and it needs the same worktree at the same commit to run two script versions.
- "Proven in this job" reads server-wide counts. The runners share one server, so another job's compiles also count.
- Self-hosted package jobs build into `package-target`, outside the workspace: it still persists.
- Windows runners set no `RUSTC_WRAPPER`, so they keep `target` and warn.
- With sccache the compiles run in the server, outside the slot's limits; only its `nice` 10 applies.
- Branches without this change still leave lanes and build without the cache.
- Merger's duty: remove the worktree and lane of this branch after the merge.
