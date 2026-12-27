## Answer

Judgment: rules 1 to 6 close the new routes; rule 7 covers unenforced CI.

## Change 1: narrowed checks

Narrowed runs skip dependents.
`.github/scripts/check.sh:L26-27`
> step clippy clippy -p "$package" --all-targets -- -D warnings
> step nextest nextest run -p "$package" "$@"

A `core` test judges other crates' manifests, so `-p kiln-app` misses a forbidden `kiln-app-model` dependency.
`crates/core/tests/deps.rs:L109-109`
>     for pkg in ["kiln-app", "kiln-cli", "kiln-hook"] {

Judgment: clippy needs a `-p` list; `rdeps(x)` only filters tests.

`-p core`, `cli` or `hook` builds `serde_json` without `preserve_order`, unlike `--workspace` (Windows).
`cargo tree --locked --offline <-p NAME or --workspace> -e normal,build,dev --prefix none -f "{p} [{f}]"`, compared by package and version:

```
core packages with fewer features than in --workspace: 28 of 144
    serde_json v1.0.157 + alloc,indexmap,preserve_order,raw_value
cli packages with fewer features than in --workspace: 27 of 160
hook packages with fewer features than in --workspace: 28 of 145
app packages with fewer features than in --workspace: 2 of 559
```

CLI tests use the binary Cargo builds for them.
`crates/cli/tests/cli.rs:L6-6`
>     Command::new(env!("CARGO_BIN_EXE_kiln"))

App e2e may copy a stale `kiln-hook`, harmlessly.
`crates/app/src/e2e/sessions.rs:L127-128`
> /// Kiln looks for `kiln-hook` beside the running program, and a test binary may sit deeper in
> /// Cargo's folders: put the built one (the stand-in never runs it) beside this one.

Smoke runs real binaries that `-p kiln-app` does not build.
`.github/workflows/ci.yml:L422-422`
>       # The scenarios call the kiln CLI and hook binaries, which `cargo run -p kiln-app` does not build.

Some inputs belong to no package.
`crates/app/src/webview.rs:L47-47`
> const MERMAID: &str = include_str!("../../../vendor/mermaid/mermaid.min.js");

## What each "full set" holds

| Run | fmt, clippy, nextest | doctests | smoke | OS |
| --- | --- | --- | --- | --- |
| `merge-batch.sh` | yes | yes | no | where run |
| `remote-check.sh all` | yes, plus build | no | yes | Linux |
| CI | yes | text guard only | yes | three |

`.github/scripts/merge-batch.sh:L67-70`
>     step nextest nextest run --workspace
>     step doctest test --workspace --doc
>     step clippy clippy --workspace --all-targets -- -D warnings
>     step fmt fmt --all --check

`C:/Development/kiln/.claude/worktrees/remote-check.sh:L79-79`
>     case $what in all) steps="build clippy fmt test smoke" ;; smoke) steps="build smoke" ;; *) steps=$what ;; esac

`.github/workflows/ci.yml:L109-110`
>       # CI runs no doctests (nextest skips them) because there are none. The first one fails here:
>       # add `cargo test --workspace --doc` to the test job then, and drop this step.

CI builds no packages.
`docs/CI.md:L54-54`
> `gh workflow run package.yml --ref <branch>`. It runs only by hand and only for the owner, one run at a time (a newer waiting run replaces an older waiting one). The runners of one machine share a release build folder (`package-target`, beside the runner folders). Dependencies stay built there; Kiln's own crates are rebuilt each run. A run with `publish` ticked builds from nothing. Installers are kept as run artifacts for 14 days.

## Landing

A pull request run tests the base as it then was.
`docs/CI.md:L18-18`
> `ci` and `spike` run on pull requests (drafts too), on pushes to `main` and by hand. A push to a branch without a pull request starts nothing. A pull request run checks the merge with the base, so a conflicting pull request starts no run. Screenshots are the `e2e-<os>` artifacts of the run.

GitHub's merge commit is checked only after landing, except ignored paths.
`.github/workflows/ci.yml:L5-7`
>   push:
>     branches: [main]
>     paths-ignore: ["docs/**", "*.md", LICENSE]

Drafts skip the macOS tests.
`.github/workflows/ci.yml:L139-140`
>         # the 5 macOS jobs GitHub runs at once. A draft pull request leaves them out; on a push or a
>         # manual run there is no `pull_request`, so they run.

No status check is required, and role 5 (judgment: admin) bypasses.
`gh api repos/arenalkyle/kiln/rulesets/30285635 --jq "{enforcement,conditions,bypass_actors,rules}"`, trimmed:

```
"bypass_actors":[{"actor_id":5,"actor_type":"RepositoryRole","bypass_mode":"always"}]
"enforcement":"active","rules":[{"type":"deletion"},{"type":"non_fast_forward"},{"type":"pull_request", "required_approving_review_count":1 ...}]
```

Judgment: a `[skip ci]` head is therefore mergeable unchecked.

## Change 2: the pass record

Filtered and full runs share commit and check name.
`C:/Development/kiln/.claude/worktrees/remote-check.sh:L89-89`
>                 private cargo nextest run --workspace "$@"

An outside file is sourced.
`C:/Development/kiln/.claude/worktrees/remote-check.sh:L51-51`
>     . "$HOME/kiln-remote/env.sh" || return 4

The script is untracked.
`C:/Development/kiln/.claude/worktrees/remote-check.sh:L3-3`
> # Local only: never commit this file.

A PC pass skips screenshot comparison.
`crates/app/src/e2e.rs:L403-403`
>     /// Writes `target/e2e/out/<name>.png` and, off Windows, compares it with the baseline.

Browser tests pass without a browser.
`crates/core/src/browser.rs:L537-537`
>             eprintln!("skipped: no Chrome, Edge or Chromium (set {ENV_BROWSER})");

A variable replaces comparison with baseline writing.
`crates/app/src/e2e.rs:L494-494`
>     if std::env::var_os("KILN_E2E_BLESS").is_some() {

Judgment: tracked files, `Cargo.lock` included, are in the commit.
Judgment: the key needs command, host, OS, `rustc -vV`, nextest version, script and `env.sh` hashes, `KILN_*`, `CARGO_*`, `RUSTFLAGS` and `RUSTC_WRAPPER`.
Judgment: browser, Xvfb, fonts, cargo config and date stay unkeyed, hence rule 6.

## Already weaker today

- Builders already check with `-p`: `docs/phases/README.md:L101-101`
> - Checks by role, no separate `cargo build` (nextest builds): builder and fixer run `cargo fmt --all --check`, `cargo clippy -p <crate> --all-targets -- -D warnings` and `cargo nextest run -p <crate>`; the reviewer runs the targeted tests; the merger runs nextest `--workspace`, doctests, clippy `--workspace` and fmt once per merge batch.
- `merge-batch.sh` ignores untracked files: `.github/scripts/merge-batch.sh:L21-21`
> if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
- CI omits `--locked`: `.github/workflows/ci.yml:L123-123`
>         run: cargo clippy --workspace --all-targets -- -D warnings
- Green CI is convention only: `CLAUDE.md:L72-72`
> 5. One `ci/` run branch and one draft pull request to `main` per run; sub-agents merge sub-phases into it locally and push in batches, and a different sub-agent checks each result. CI runs on the pull request; mark it ready when Windows, macOS and Linux all pass. Never push `main`.
- Packaging is unchecked before landing: `docs/CI.md:L54-54`
> `gh workflow run package.yml --ref <branch>`. It runs only by hand and only for the owner, one run at a time (a newer waiting run replaces an older waiting one). The runners of one machine share a release build folder (`package-target`, beside the runner folders). Dependencies stay built there; Kiln's own crates are rebuilt each run. A run with `publish` ticked builds from nothing. Installers are kept as run artifacts for 14 days.

## Unverified

`[skip ci]`, `rdeps()`, non-Windows features, the build machine setup and route reproduction are untested.

## Rules needed

Judgment: seven rules close these routes; decision 027 and SPEC part E hold them.
