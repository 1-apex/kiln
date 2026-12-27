# What holds cargo runs at about four

## Answer

Eleven tests or checks remain open, mostly on fixed deadlines; four-slot scripts and written rules also set the limit.

## Recorded tests

"Open" means no later fix was found.

| Test or check | State | Cause |
|---|---|---|
| `app/src/e2e/warnings.rs:34` two_sessions_on_one_file | open | A |
| `app/src/e2e/waiting.rs:31` a_session_that_waits | open | A |
| `app/src/e2e/find.rs:33` find_steps_through_matches | open | A |
| `app/src/e2e/fresh.rs:329` a_cards_button_continues | open | A |
| `app/src/e2e/live_card.rs:40` card follows a Session and shell | open; 28d8316 predates the listing | A |
| `app/src/e2e/notify.rs` notify tests | open; not reproduced | A |
| `app/src/e2e/scroll.rs` scroll race | unconfirmed; 8616702 predates the listing | A |
| `app/src/phone/server.rs:693` foreign_host_or_origin | open | B |
| `app/src/phone/server.rs:763` slow_clients_are_dropped | open | B |
| `core/src/cdp/tests.rs` CDP tests | unconfirmed; 1fbee7b, 4d71276 predate the listing | C |
| `app/src/smoke/windows.rs:102-128` detached viewport | open; not reproduced | C |
| `app/src/e2e/card_text.rs:62` | fixed: 82e676c, 38b0fee | |
| `core/src/graph/layout.rs:552` two hundred tickets | fixed: 9328b65, counts passes | |
| `core/tests/ghost_director.rs` switched-off race | fixed: dd800b4 | |
| `core/tests/browser_session.rs`, `an_installed_browser` | serialised within one run: 30c2f91 | |

## Cause A: harness deadlines

Each harness wait has 60 s.
`crates/app/src/e2e.rs:L134`
> const TIMEOUT: Duration = Duration::from_secs(60);

nextest kills the whole test at 90 s.
`.config/nextest.toml:L7`
> slow-timeout = { period = "30s", terminate-after = 3, grace-period = "5s" }

Waits depend on real child programs.
`crates/app/src/e2e/find.rs:L59-61`
>     h.wait_for("200 lines", |_| {
>         t.with_model(|m| m.has_line_anywhere("done:"))
>     });

## Cause B: short phone server limits

Inference: a starved client misses the head limit.
`crates/app/src/phone/server.rs:L31-33`
>             connections: 8,
>             time: Duration::from_secs(10),
>             head: Duration::from_secs(3),

The slow-client test wants a ninth request refused within 2 s.
`crates/app/src/phone/server.rs:L765`
>             time: Duration::from_secs(2),

`crates/app/src/phone/server.rs:L772`
>         assert!(start.elapsed() < limits.time, "the ninth waited");

It then allows 5 s for a slot to free.
`crates/app/src/phone/server.rs:L781`
>             assert!(again.elapsed() < Duration::from_secs(5), "no slot freed");

## Cause C: other fixed deadlines

CDP tests use fixed deadlines.
`crates/core/src/cdp/tests.rs:L300`
>     kept.recv_timeout(Duration::from_secs(10)).unwrap();

The smoke scenario allows 30 s for its stream.
`crates/app/src/smoke/mod.rs:L54`
> const TIMEOUT: Duration = Duration::from_secs(30);

One logged run timed out all smoke scenarios.
`docs/plans/2026-12-25-cards-bars-panels-speed/findings/SP-16-notes.md:L6`
> - The one log naming `windows` as failed had all 12 scenarios failing (480 s, `overall timeout`).

Inference: the browser group does not span separate runs.
`.config/nextest.toml:L19`
> real-browser = { max-threads = 1 }

## What else sets the limit

| Limit | File to change | In repo |
|---|---|---|
| Written rule, dev PC | `docs/phases/README.md` | yes |
| About 4 jobs | `CLAUDE.md` | yes |
| Dev PC slots | `.claude/worktrees/handoff-44-64/cargo-slot.ps1` | no, untracked |
| Linux slots | `.claude/worktrees/remote-check.sh`, `remote-bless.sh` | no, untracked |
| Agent brief | `.claude/worktrees/agent-brief.md` | no, untracked |

The phase rules state the cap.
`docs/phases/README.md:L70`
> On the dev PC (16 threads) at most 4 builders run at once, and at most 4 cargo runs with 4 jobs each. Start the ones that unblock most first: 51.1, 53.1, 57.1, 48.1 in step 2; 57.2, 54.1, 55.1 in step 3; 58.1, 56.1, 52.1 in step 4.

The project guide states the job count.
`CLAUDE.md:L71`
> 4. After each, the `reviewer` (never the builder) starts the targeted tests in the background and reads the risky code while they run. Local cargo runs at BelowNormal priority with about 4 jobs; GUI smoke runs only in CI. Never hide a flaky test with retries.

The dev PC wrapper has four slots.
`C:/Development/kiln/.claude/worktrees/handoff-44-64/cargo-slot.ps1:L4`
> $slots = 0..3 | ForEach-Object { New-Object System.Threading.Mutex($false, "Local\kiln-cargo-slot-$_") }

The Linux script has four slots of its own.
`C:/Development/kiln/.claude/worktrees/remote-check.sh:L62`
>         for s in 1 2 3 4; do

`C:/Development/kiln/.claude/worktrees/remote-check.sh:L55`
>     export HOME=$L/home TMPDIR=$L/tmp CARGO_BUILD_JOBS=4 NEXTEST_TEST_THREADS=4

`remote-bless.sh` repeats that loop, and the same machine hosts five CI runners.
`C:/Development/kiln/.claude/worktrees/agent-brief.md:L12`
> - Runners (2026-12-25): all five of this repo's runners on the build machine are running and idle

## Checking a higher limit

No repo script starts several full runs at once; `merge-batch.sh` runs one.
`.github/scripts/merge-batch.sh:L67`
>     step nextest nextest run --workspace

Parallel `remote-check.sh` lanes with `test` give PASS or FAIL each, four at most.

## Unverified

Nothing was run. The notify, scroll and CDP records name no single test. The dev PC wrapper may be unused now: the agent brief calls `nice` with `-j 4`. the build machine cores and memory were not checked.
