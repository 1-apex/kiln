# Build and test capacity

## Answer

The limit is per machine; both can be full at once, memory permitting.

## The limit

The PC holds four named mutexes local to that machine.
`C:/Development/kiln/.claude/worktrees/handoff-44-64/cargo-slot.ps1:L4`
> $slots = 0..3 | ForEach-Object { New-Object System.Threading.Mutex($false, "Local\kiln-cargo-slot-$_") }

The build machine holds four lock files of its own.
`C:/Development/kiln/.claude/worktrees/remote-check.sh:L62`
>         for s in 1 2 3 4; do

The written PC rule names only the dev PC.
`docs/phases/README.md:L70`
> On the dev PC (16 threads) at most 4 builders run at once, and at most 4 cargo runs with 4 jobs each. Start the ones that unblock most first: 51.1, 53.1, 57.1, 48.1 in step 2; 57.2, 54.1, 55.1 in step 3; 58.1, 56.1, 52.1 in step 4.

## Running on the build machine

An agent commits, then runs `remote-check.sh <lane> <branch> [step]`, which ships a git bundle.
`C:/Development/kiln/.claude/worktrees/remote-check.sh:L37`
> git bundle create -q "$tmp/$incoming" "refs/heads/$branch" || exit 4

Each lane has its own checkout and home, so its own target folder unless `env.sh` overrides.
`C:/Development/kiln/.claude/worktrees/remote-check.sh:L55`
>     export HOME=$L/home TMPDIR=$L/tmp CARGO_BUILD_JOBS=4 NEXTEST_TEST_THREADS=4

The owner's CI lint, test and smoke jobs run on the build machine's runners.
`.github/workflows/ci.yml:L37`
>       ) && (matrix.os == 'windows-latest' && 'kiln-windows' || 'kiln-linux') || matrix.os }}

The Linux runner setup sets no job limit and takes no slot.
`.github/scripts/setup-linux-runners.sh:L102-104`
>     printf '%s\n' LANG=C.UTF-8 RUSTUP_SELF_UPDATE=disable \
>       "FONTCONFIG_FILE=$ci_home/ci-fonts/fonts.conf" \
>       "ACTIONS_RUNNER_HOOK_JOB_STARTED=$gate" | as_ci tee -a .env >/dev/null

## Where each check can run

Whole-workspace build, clippy and fmt go to the build machine.
`C:/Development/kiln/.claude/worktrees/remote-check.sh:L84-86`
>             build) run cargo build --workspace ;;
>             clippy) run cargo clippy --workspace --all-targets -- -D warnings ;;
>             fmt) run cargo fmt --all --check ;;

So do nextest, with e2e and Linux screenshots.
`C:/Development/kiln/.claude/worktrees/remote-check.sh:L89`
>                 private cargo nextest run --workspace "$@"

So does Linux smoke.
`C:/Development/kiln/.claude/worktrees/remote-check.sh:L96`
>                     private xvfb-run -n $((160 + slot * 10)) -s "-screen 0 1280x1024x24" cargo run -p kiln-app -- --smoke

Doctests have no script step.
`C:/Development/kiln/.claude/worktrees/remote-check.sh:L79`
>     case $what in all) steps="build clippy fmt test smoke" ;; smoke) steps="build smoke" ;; *) steps=$what ;; esac

Windows `cfg` code and phone browser tests stay on the PC.
`C:/Development/kiln/.claude/worktrees/agent-brief.md:L14`
> - Local cargo only for Windows-only code and phone browser tests (`-p kiln-app phone`): `rtk proxy nice -n 10 cargo ... -j 4`. No GUI smoke on this PC.

Windows smoke, like macOS, stays in CI.
`docs/CI.md:L14`
> Windows smoke cannot run on a self-hosted runner: a Windows service has no desktop, so GPUI starts headless and opens no window.

Screenshots are not compared on Windows.
`crates/app/src/e2e.rs:L403`
>     /// Writes `target/e2e/out/<name>.png` and, off Windows, compares it with the baseline.

## Lighter runs

The last plan required per sub-plan:
`docs/plans/2026-12-25-cards-bars-panels-speed/PLAN.md:L38`
> A sub-plan runs its crate's tests, lint and format. The full set runs once per merged batch.

`check.sh` does this for one package, with nextest filters.
`.github/scripts/check.sh:L25-27`
> step fmt fmt --all --check
> step clippy clippy -p "$package" --all-targets -- -D warnings
> step nextest nextest run -p "$package" "$@"

An earlier round repeated the full set often.
`C:/Development/kiln/.claude/worktrees/handoff-44-64/RETRO.md:L21`
> 4. **The same full check run over and over.** [M] 188 chained cargo calls (7.8 h); 88 ran build+check+clippy+fmt+nextest+test together. BRIEF.md makes builder, reviewer and merger each run the full set, so a sub-phase with one fix round runs it 4-5 times. [M] `cargo build` before nextest adds little: nextest builds anyway [I].

The remote script cannot narrow build or clippy, and has no `cargo check` step.

## Shared cache

The PC wrapper uses sccache; the remote script sets none.

One round measured a low hit rate (`CI-SPEED.md` later says 73%).
`C:/Development/kiln/.claude/worktrees/handoff-44-64/RETRO.md:L22`
> 5. **Compile cost per worktree.** [M] Each worktree has its own target (run 33 GB, p58-2 32 GB, others 0.2-5.5 GB). sccache: 40% hit rate (426 of 1063); 277 calls not cacheable (157 bin, 80 proc-macro).

A shared target folder was rejected.
`docs/plans/2026-12-25-cards-bars-panels-speed/findings/05-minors-speed.md:L53`
> Lever 23, one shared `CARGO_TARGET_DIR`. Rejected in the notes: lock waits.

## Load-only tests

Six are listed as passing alone; `06-cargo-limit.md` gives causes and more.
`docs/plans/2026-12-25-cards-bars-panels-speed/STATUS.md:L108-113`
>   - e2e::warnings::two_sessions_on_one_file_name_each_other
>   - e2e::waiting::a_session_that_waits_is_marked_until_it_is_answered
>   - phone::server::tests::a_foreign_host_or_origin_is_refused_even_with_the_token
>   - phone::server::tests::slow_clients_are_dropped_and_no_more_than_eight_are_held
>   - e2e::find::find_steps_through_matches_and_closes
>   - e2e::fresh::a_cards_button_continues_in_the_window_of_its_panel

## Ranking

Judgment: 1. Fill both at once: send Linux checks to the build machine; almost no effort, up to four more runs.

Judgment: 2. Add package and doctest options to the script and drop `build` from `all`; small.

Judgment: 3. Limit runner jobs or share slots with CI; small.

Judgment: 4. Fix load-only tests; days.

Judgment: 5. Try sccache on the build machine; hours, gain unknown.

Judgment: 6. More slots, after measuring.

## First build step: look at the build machine

| Check | Why |
|---|---|
| `nproc`, `free -h`, swap | cores; memory |
| `df -h`, size of lane and runner `target/` folders | many targets |
| contents of `env.sh` | toolchain, target folder, wrapper |
| versions of cargo, nextest, sccache | offload tools |
| Xvfb, lavapipe, `unshare`, a browser | e2e, smoke, phone tests |
| runners running, their `.env`, load during a CI run | competition |

## Unverified

The build machine was not contacted.

The agent brief says five Kiln runners run there beside another project's.

That brief is dated 2026-12-25.

Whether `-p` narrows the script's `--workspace` run was not checked; `-E` is safer.

No record counts how many full workspace runs the last plan needed.
