# Codebase notes for the builders

Read at `c8ccd58`. Only what a lookup would not show.

## Scripts

| Fact | Source |
|---|---|
| Shell code runs in Git Bash on the PC, bash 3.2 on macOS CI and bash 5 on Linux. Git Bash has no `flock`; runner services cannot see `Local\` mutexes, and need not. | `.github/scripts/setup-linux-runners.sh`, `findings/19-runner-sharing.md` |
| `KILN_CARGO` replaces `cargo` in the scripts; it may hold several words. | `.github/scripts/check.sh` |
| The untracked originals are `remote-check.sh`, `remote-bless.sh` and `handoff-44-64/cargo-slot.ps1` under `C:/Development/kiln/.claude/worktrees/`. Port them; never commit them. | the files named |
| The build machine has `~/kiln-remote/env.sh`, which sets `D` (the work folder) and the toolchain. Nobody has looked inside it for this plan. | `remote-check.sh` |
| Tests on the build machine need a private `/tmp`: CI's account uses the same names there. Two smoke runs need two X display numbers. | `remote-check.sh` |
| `CARGO_BUILD_JOBS=4` and `NEXTEST_TEST_THREADS=4` per run. | `remote-check.sh`, `cargo-slot.ps1` |
| Kiln's runners are `kiln-win-1` to `-3` on the PC; the Linux ones carry the build machine's name, so they appear only in the local setting. | `findings/16-reality-build-machine-review.md` |

## Crates

| Fact | Source |
|---|---|
| Crate folders: `core`, `app`, `cli`, `hook`, and `app-model` from SP-13. A crate's Kiln dependencies are the `kiln-*` lines of its `Cargo.toml`; `hook` uses `core` only in tests, and compiles `crates/core/src/trim_rules.rs` by path. | the manifests; `crates/hook/src/main.rs` |
| `serde_json` has `preserve_order` and `raw_value` in the whole workspace, because `gpui` asks for them; `core`, `cli` and `hook` alone build without. | `cargo tree --locked --offline`, per crate and for the workspace |
| None of the eleven modules reads a file by relative path or has a `pub(super)` item; `diff_poll` has one `pub(crate)` item. | text search of the eleven files |
| `crates/app/src/main.rs` lists every module. `app` is a binary crate, so an unused `pub` item in it warns; in `app-model` it does not. | `crates/app/src/main.rs` |

## CI

| Fact | Source |
|---|---|
| `ci.yml` already routes jobs as R-C7 wants: the owner's Windows and Linux jobs on his runners, everything else on GitHub's, Windows smoke on GitHub's. | `.github/workflows/ci.yml` |
| Drafts skip the three macOS test shards. `paths-ignore` stops the workflow for documents, so no result would appear. | `.github/workflows/ci.yml` |
| The ruleset for `main` has id 30285635; an admin role may bypass it today. | `findings/17-check-soundness.md` |

## Tests

| Fact | Source |
|---|---|
| e2e waits poll a condition with a 60 s limit (`crates/app/src/e2e.rs`); nextest kills a test at 90 s, so two slow waits in one test are killed first. | `crates/app/src/e2e.rs`, `.config/nextest.toml` |
| Screenshots are compared on Linux and macOS, not on Windows. | `crates/app/src/e2e.rs` |
