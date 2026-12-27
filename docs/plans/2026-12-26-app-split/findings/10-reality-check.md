# Reality check: app split

## Answer

No: tools are missing; nothing is red today.

## Tools

The dependency test rejects any Kiln dependency of `app` except `kiln-core`, so it fails once `app` uses the new crate (R-A3).
`crates/core/tests/deps.rs:L109-120`
>     for pkg in ["kiln-app", "kiln-cli", "kiln-hook"] {
>         let kiln: BTreeSet<_> = g
>             .direct(pkg)
>             .iter()
>             .filter(|n| n.starts_with("kiln-"))
>             .cloned()
>             .collect();
>         assert!(
>             kiln.iter().all(|n| n == "kiln-core"),
>             "{pkg} depends on {kiln:?}"
>         );
>     }

It bans `wry` and `tao` only for the hook, its `closure` helper can express it.
`crates/core/tests/deps.rs:L129-130`
>         "wry",
>         "tao",

The replay (R-B2) maps item names through a hand-written table of planned files, never reading new files.
`../../../docs/plans/2026-12-26-app-split/findings/replay/split.py:L63-65`
> def which(f,n):
>     for k,v in M[f].items():
>         if n in v.split(): return k

Replay scripts and `shared-items.json` are only in untracked PLAN: MISSING.

Screenshots (R-B7): 51 PNGs each for Linux and macOS, compared in CI, not on Windows.
`crates/app/src/e2e.rs:L403`
>     /// Writes `target/e2e/out/<name>.png` and, off Windows, compares it with the baseline.

The "Free for all" list exists (R-B4).
`docs/phases/README.md:L75`
> - "Files" is what the parallel steps rest on. A builder that needs another source file says so before touching it. Free for all: one-line `mod` additions, icons in `crates/app/src/assets.rs`, one-line registrations in `crates/cli/src/main.rs`, each phase's own section of the docs, `GLOSSARY.md` and `MANUAL-CHECKS.md`.

The crate lists to edit exist (R-A7).
`docs/ARCHITECTURE.md:L11-12`
> | `core` | `kiln-core` | library |
> | `app` | `kiln-app` | `kiln-desktop` (also `app/src/bin/kiln-launcher.rs`) |

`CLAUDE.md:L13`
> - Dependency direction: `app`, `cli`, `hook` depend on `core`. `core` depends on none of them. No dependencies between `app`, `cli` and `hook`.

The new crate must join the workspace members.
`Cargo.toml:L3`
> members = ["crates/core", "crates/app", "crates/cli", "crates/hook"]

CI, packaging and nextest config need no new crate name.

Cargo slot scripts (R-C2) are untracked: MISSING.
`../../../docs/plans/2026-12-26-app-split/findings/06-cargo-limit.md:L88-90`
> | Dev PC slots | `.claude/worktrees/handoff-44-64/cargo-slot.ps1` | no, untracked |
> | Linux slots | `.claude/worktrees/remote-check.sh`, `remote-bless.sh` | no, untracked |
> | Agent brief | `.claude/worktrees/agent-brief.md` | no, untracked |

## Baselines

All 11 jobs of the last `ci` run on `c8ccd58` passed.

`rtk grep -E "Summary \[" ci.log` (saved from `gh run view 51906850987 --log`, colour codes removed)

```
windows:   2121 passed, 5 skipped (3 slow)
ubuntu:    2123 passed, 5 skipped
macos 1/3: 713 passed; 2/3: 681 passed; 3/3: 728 passed
```

Nothing is red on day one.

Known flaky tests:
`docs/CI-SPEED.md:L88`
> Known, unfixed or unconfirmed: the live card session and shell test (also failed on macOS and Ubuntu), the notify and CDP tests, the e2e scroll race (failed on Windows), the smoke check that detaching keeps the scrolled viewport, and the wall-clock test that places two hundred tickets within one frame. Fix causes; never add retries.

## Overlaps

`overlaps` lists only this plan, no open PR; no ticket is in progress.

Only `local/card-minors` touches the eight files (`cards_panel.rs`, `sidebar.rs`); `git merge-tree` is clean.

`local/ghost-setup` is unmerged, edits `docs/phases/README.md`, and already takes ADR number 0030.

`rtk git ls-tree --name-only local/ghost-setup docs/adr/`

```
docs/adr/0029-result-pages-in-the-workspace.md
docs/adr/0030-ghosts-wait-for-changed-setup.md
```

## Producers

| Data | Producer |
|---|---|
| Edit-to-test times | none yet; first build step |
| Test count | `cargo nextest`, per OS |
| Screenshot baselines | `KILN_E2E_BLESS=1`, `crates/app/src/e2e.rs` |
| `shared-items.json` | `replay/pairs.py`, needs local `sp-*` branches and a scratchpad file |
| New-file mapping for R-B2 | none from real files |
| ADR-0030 | PLAN `adrs/`, copied by a build step |
| New cargo limit | no measuring script |

## Lists

| "Every/each/all" | List |
|---|---|
| Eleven modules (R-A2) | ADR-0026 plus two, `docs/adr/0026-app-model-crate.md` |
| Eight files (R-B1) | decision 006 |
| Shared places (R-B3) | only `STRUCT` and `DISP` in PLAN `replay.py` |
| Existing tests, screenshots (R-B7) | `cargo nextest list`, the baseline folders |
| Load-only failures (R-C1) | partial on main (`docs/CI-SPEED.md`); fuller in PLAN `findings/06-cargo-limit.md`; no command finds them |

## Gaps

| Worst first | Evidence |
|---|---|
| R-B2: replay cannot measure real files | `../../../docs/plans/2026-12-26-app-split/findings/replay/split.py` |
| R-A3: dependency test must change | `crates/core/tests/deps.rs` |
| R-A7: ADR 0030 taken | `local/ghost-setup` |
| R-C2: full run, machine, runner undefined | `docs/phases/README.md` |
| R-C1: no agreed failure list | `docs/CI-SPEED.md` |
| R-A1, R-A5: no edit, command, record place | none found |
| R-A4: count's OS, command undefined | `.github/workflows/ci.yml` |
| R-A2: no test for "app holds none" | none found |
| R-B7: no Windows screenshot comparison | `crates/app/src/e2e.rs` |

## Unverified

No cargo or replay run. The moving modules' test count was not taken. Current use of the slot scripts was not checked.
