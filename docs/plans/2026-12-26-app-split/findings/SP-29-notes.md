# SP-29 notes (closed by the owner, decision 059: "likely slow disk, not proven"; the timing prints will show slow or stuck if it times out again; merged as #49; `KILN_BUILD_SLOTS` stays at 4)

## Cause and evidence (run 6, reported; decision 058: explain the two timeouts)
- **B, `an_ended_session_is_not_named_by_a_number_given_out_again`: proven.** The e2e harness kept its workspace inside the Kiln checkout, so a Session-start snapshot ran `git add -A` over the whole checkout and wrote refs into the developer's repository. Under disk load this step took over 86 s (2 of 16 lane runs, 8 lanes at once).
- **A, `many_threads_can_create_and_use_a_new_index_at_once`: likely slow disk, not proven, no fix** (see "Measured"). It never timed out again: 16 of 16 passed in 14.5 to 20.5 s, every round slow and none stuck.
- Logs: `~\AppData\Local\Temp\claude\s\764879852140\scratchpad\timeouts` (temporary folder; a cleanup can remove it).

## Fix (merged as #49, see "Result")
- `run/app-split-sp-29-timing`, worktree `.claude/worktrees/sp-29-timing`: `c6d8f2c` (timing prints, reviewed clean), `0ebf558` (each e2e harness gets its own git repository), `0ec3948` (merge of `0b28761`). Commits checked with git.
- Builder (reported): 267 tests passed on Windows, ref count unchanged. Linux and macOS ran in the CI of #49.
- Watch the Linux screenshot baselines in CI: a harness folder now reports its own repository name and branch `main`.

## Measured
- Correction: "16 of 16 in 14.5 to 20.5 s" were full 8-lane runs, not alone; alone the index test takes 1.4 to 1.5 s.
- It makes about 450 fsyncs, one after another (40 rounds, about 11 each), and 320 file locks. With a delay added to each fsync: 20 ms 11.0 s, 50 ms 24.5 s, 100 ms 49.7 s, 200 ms 94.3 s; so about 185 to 190 ms per fsync crosses the 90 s limit.
- The sibling test `a_rebuild_under_an_open_connection...` (12 fsyncs, 0.04 s alone) took 8.4 and 9.5 s in trials r2 and r3, about 0.7 to 0.8 s per fsync if all of it was syncing, which fits their timeouts. In r1 it took 0.436 s, so r1 fits only if the disk slowed between the two tests.
- No hang seen in the measured runs, no lock error in the logs. The file lock at `crates/core/src/index/mod.rs:221` has no time limit.
- Verdict: likely slow disk; not proven; a rare hang is not ruled out.

## Result
- PR #49 (branch `ci/app-split-25-e2e-own-repository`, head `3155985`): 11 of 11 checks passed, auto-merged 2026-12-27 06:21 UTC as `b3eddc1`; run 52068260866 on `main` passed (11 jobs).

## Earlier trial (not done: N = 4 not green)

- Machine: 16 threads, 27809 MB, swap 25182 MB, 180 GB free. `remote-slot.sh` has no cap at 4 (lane, `/tmp`, display `160 + slot*10`). Built 68acbdc (README) on `run/app-split-sp-29`.
- N=4 warm-up (b4d9a89, uncounted): 4/4 exit 0, 1334 s.
- N=4 round 1: 0/4 passes, 3411 s, throughput 4.2 runs/h, lowest memory 15448 MB, swap 1590 to 2289 MB. Round 2, 3 and N=5 not run.
- Not an idle-machine round: idle at the start, then all 5 `the build machine-*` CI runners were busy from about 30 s on; load average 26 to 52. Throughput says nothing about 4 alone.
- r1, r2, r3: `kiln-core::index many_threads_can_create_and_use_a_new_index_at_once` hit nextest's 90 s limit (40 rounds of 8 threads).
- r4: `kiln-app e2e::bar::an_ended_session_is_not_named_by_a_number_given_out_again` hit the same 90 s limit, no other output.
- At the time of this trial no cause beyond the time limit was determined (see above); neither test is in the findings' load list. fmt, clippy, doctest, smoke passed in all 4.
