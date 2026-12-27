# SP-22 notes

Commit 82af1e8 on `run/app-split-sp-22` (test module of `phone/server.rs` only). No failure was reproduced: both causes are read in the code.

| Test | Cause (read in the code) | Fix | Before, b5ab542, under load | After, 82af1e8, under load | After, no load of mine |
|---|---|---|---|---|---|
| `a_foreign_host_or_origin` | default head 3 s drops a starved client; a ninth connection is closed while eight slots are open | `time`, `head` 120 s, `connections` 1024 | 50/50 | not run | 50/50, slowest 0.12 s |
| `slow_clients` | the refusal was timed against `time` of 2 s; a slot had 5 s to free | `time`, `head` 20 s; assert the eight are still open; 60 s poll | 50/50 | not run | 50/50, slowest 20.9 s |

- The after-change load round is still owed. Three attempts (about 17:23, 17:30, 17:42) were stopped or never started because CI runs held the build machine. The 50 iterations now take about 17 min (each holds 20 s), so it needs a long stretch without CI.
- "All three loops still going" held for the baseline; no load run failed there.
- Order check as written does not go red: the test opens `limits.connections` streams, so `connections: 9` holds nine and the tenth is refused (1 passed). With only the server given 9 (`start(Limits { connections: 9, ..limits })`) it fails: the ninth gets `200`, not `""`.
- The load overlapped CI jobs on the build machine several times (runs from 23:07:57Z on); the loops were then stopped.
