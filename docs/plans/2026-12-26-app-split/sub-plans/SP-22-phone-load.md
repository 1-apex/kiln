---
id: SP-22
title: Phone server tests that fail under load
kind: code
repo: kiln
model: sonnet
depends_on: [SP-06, SP-21]
risk: concurrency
status: done
---
stress round under load owed
## Goal
The two phone server tests that fail under load no longer depend on a short deadline, with production limits unchanged.

## Read first
- `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/06-cargo-limit.md`, "Cause B"
- `crates/app/src/phone/server.rs`: `Limits` and its `Default`, `read_request`, the accept loop in `Server::start`, and in the tests `start`, `Phone` and the two tests below

## Files
- Modify: `crates/app/src/phone/server.rs` (the test module only)
- Create: `C:/Development/kiln/docs/plans/2026-12-26-app-split/findings/SP-22-notes.md`

## Interfaces
- Consumes: `check.sh [-p <crate>]... [--workspace] [--steps <step,...>] [--on auto|here|build] [-- <nextest args>...]` from SP-06
- Consumes: none
- Produces: none

## Tests
Both under R-C1.

`a_foreign_host_or_origin_is_refused_even_with_the_token`
- Seen in the code: it runs on `Limits::default()` (head 3 s), so a client starved between connect and write is dropped and gets `""` instead of `403`.
- To be reproduced: the accept loop closes a ninth connection while eight are open, and a request thread frees its slot only after the client may already have read its answer. This test sends many requests in a row.
- Fix: start it with `Limits { time: Duration::from_secs(120), head: Duration::from_secs(120), connections: 1024, ..Limits::default() }`. It does not test limits. Every existing assertion stays (status `403` for each case).

`slow_clients_are_dropped_and_no_more_than_eight_are_held`
- Seen in the code: `assert!(start.elapsed() < limits.time, "the ninth waited")` with `time` of 2 s; past 2 s the held eight are dropped and the ninth may be served. The wait for a free slot allows 5 s.
- Fix: `time` and `head` both 20 s (the held are dropped at the smaller of the two). The ninth `get("/pair", "")` still returns `""`. Replace the elapsed assertion with an order assertion made after it: each of the eight held streams is still open (set non-blocking, a read gives `WouldBlock`, then set blocking again). Keep: each held stream later reads `""`, and `start.elapsed() >= limits.time`. The poll for status `200` on a free slot allows 60 s instead of 5.

## Steps
- **Load** (every stress run below): as in `C:/Development/kiln/docs/plans/2026-12-26-app-split/tests/TEST-PLAN.md`, "Load".
- [ ] Before the change, run the two tests under the load and record passes out of 50. Green here is not a failure of the step.
```
bash .github/scripts/check.sh --on build -p kiln-app --steps test -- --stress-count 50 -E 'test(/phone::server::tests::(a_foreign_host_or_origin|slow_clients)/)'
```
- [ ] Make the two changes.
- [ ] Order check: with `connections` of the slow test's `limits` set to 9 for one run, it fails (the ninth is held, not refused): `bash .github/scripts/check.sh --on here -p kiln-app --steps test -- -E 'test(/phone::server::tests::slow_clients/)'`. Undo.
- [ ] Commit (`--on build` refuses uncommitted changes), then run the stress command again under the load: 50 of 50 for both, each test under 90 s (nextest kills there). A later fix is a second commit.
- [ ] Write `findings/SP-22-notes.md`: test, cause, fix, stress result.
- [ ] Last: the sub-plan's tests and the PLAN.md gates that cover them pass.

## Gate
No new test: the two changed tests are the proof, with the order check above as their red run. Run the commands under `## Gates` in `PLAN.md` that cover the changed file.

## Report
Standard.

## Out of scope
`Limits::default()` and all production code. The other server tests. No retries. The rule that a split leaves test bodies unchanged does not apply here: these two bodies are what is fixed.

## Stop and report when
- A test's expected value looks wrong, or the spec and this sub-plan disagree. Don't change the value; cite both.
- Either test still fails after the change in a way that points at the server's code.
- Two attempts at the same step failed.
