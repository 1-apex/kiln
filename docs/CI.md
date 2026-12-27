# CI

## Where jobs run

| Job | The owner's runs | Anyone else's pull request |
| --- | --- | --- |
| lint, test, package, spike (Windows, Linux) | self-hosted (`kiln-windows`, `kiln-linux`) | GitHub-hosted |
| smoke (Linux) | self-hosted | GitHub-hosted |
| smoke (Windows) | GitHub-hosted: runs the built binaries, compiles nothing | GitHub-hosted |
| everything on macOS | GitHub-hosted | GitHub-hosted |

Windows and Linux CI run on the owner's runners and macOS on GitHub's, with two exceptions on GitHub's: pull requests from other people, and the Windows GUI smoke until the new machine is there.

The `test (windows-latest)` job builds the binaries for Windows smoke after its tests, from the same `target/`. Windows smoke runs even after a failed test.

The runners of one self-hosted machine take turns to run tests: the `test` jobs build first, then run under one lock per machine (`.github/scripts/ci-lock.sh`), because test runs at once pass their time limits. A job that waits says so, and fails after 30 minutes. GitHub-hosted runners take no lock.

Windows smoke cannot run on a self-hosted runner: a Windows service has no desktop, so GPUI starts headless and opens no window.

A pull request always starts a `ci` run, and every job runs, even if it changes only documents (`docs/`, root `*.md` files or `LICENSE`). A push to `main` of documents only starts nothing.

A run started by hand is a complete run of every job, on a draft's head too. Every `ci` job has a time limit of 60 minutes, and `ci` builds and tests with the lockfile as committed (`--locked`).

`ci` and `spike` run on pull requests (drafts too), on pushes to `main` and by hand. A push to a branch without a pull request starts nothing. A pull request run checks the merge with the base, so a conflicting pull request starts no run. After a stacked pull request's base changes, no run starts by itself: push to it or reopen it before merging. Screenshots are the `e2e-<os>` artifacts of the run.

On a push to `main`, the Linux and Windows jobs first run `.github/scripts/ci-tested.sh`. It looks for a pull request run of the pushed branch that passed all 11 checks on the same git tree as the pushed commit; the tree a run tested is read from its checkout log. If there is one, every other step is skipped (the jobs show as passed, `smoke (windows-latest)` as skipped), and the macOS jobs run as usual. Anything unsure runs every job: a different tree, an API error or timeout, or a failed, unfinished, missing, skipped or cancelled check; a squash or rebase merge always runs every job. The 11 names are listed in the script too: change both together.

## Keeping other people off the machines

The repository is public, and a pull request can rewrite the workflows, so `runs-on` is only routing. What protects the machines:

1. **GitHub holds fork runs.** Settings, Actions, General: approval is required for all external contributors; only GitHub's actions, `Swatinem/rust-cache` and `taiki-e/install-action` are allowed, pinned to a full commit hash; the workflow token is read-only. Keep it so. A new third-party action has to be added to that list.
2. **A gate on each runner** (`ACTIONS_RUNNER_HOOK_JOB_STARTED`, outside the repository). A job runs only if the owner started it and started this attempt, and, for a pull request, wrote it on a branch of this repository. Approving or re-running someone else's run does not get it through. A refused job's runner process is killed, because a failed hook alone still lets `if: always()` steps run.
3. **A separate Windows account** (`kiln-ci`, not an administrator), denied access to `C:\Development`. It cannot change its gate or runner environment.

On Linux the runners run as `kiln-ci` too, without sudo. The gate and each runner's `.env` belong to root. A job can still alter the runner's own program files, which `kiln-ci` must own for self-updates. Network and SSH hardening of the machine is not part of the setup script.

The gate takes nothing from the workflow: a workflow's `env:` does not reach the hook.

Third-party actions are pinned to commit hashes. To update one, change the hash and the version comment together.

## Setting up or updating runners

The setup scripts are safe to run again: they rewrite the gate and keep configured runners. Run one again after it changes. Do it while no job is running.

Windows, from an elevated PowerShell signed in to `gh`:

```powershell
powershell -ExecutionPolicy Bypass -File .github\scripts\setup-windows-runners.ps1 -Repo arenalkyle/kiln
```

Linux, from any machine signed in to `gh` (`$box` is `user@host` of the runner machine):

```powershell
scp .github\scripts\setup-linux-runners.sh "${box}:"
$token = gh api -X POST repos/arenalkyle/kiln/actions/runners/registration-token -q .token
ssh -t $box "bash setup-linux-runners.sh arenalkyle/kiln $token 5"
```

## Local checks and the settings file

`bash .github/scripts/check.sh` runs on the build machine first and on this machine when its slots are full, or on both when committed changes matter on Windows; uncommitted changes stay here. `--on here` and `--on build` pick one. It holds one slot on a machine while it runs; when all are taken it waits. The slot ends together with the run's cargo processes. Do not use an older cargo wrapper with its own slots: stop setting `KILN_CARGO` to it (`check.sh` unsets a `cargo-slot` one, which would take a second slot inside the first and can deadlock).

Machine settings are in `~/.config/kiln-dev/check.env` (`KILN_CHECK_SETTINGS` names another file). It is optional, sourced by bash, and not part of the repository.

- `KILN_PC_SLOTS`: runs at once on this machine, default 4.
- `KILN_POLL`: seconds between tries while waiting, default 10.
- `KILN_BUILD_HOST`: the Linux build machine, as `ssh` knows it; empty or unset means this machine only. It needs `~/kiln-remote/env.sh` and `~/kiln-remote/incoming/`.
- `KILN_BUILD_SLOTS`: runs at once there, default 4.
- `KILN_BUILD_RUNNERS`, `KILN_PC_RUNNERS`: the CI runners on the build machine and on this machine, names separated by spaces. While one of them runs a job, `check.sh` starts no new build on that machine: it uses the other one, else waits. A build already running finishes and no runner is paused. It asks GitHub through `gh`; with no answer in 15 s the build starts. Empty or unset never waits, for a machine that no longer runs CI.
- `RC`: the Windows resource compiler.
- `RUSTC_WRAPPER` and `SCCACHE_*`: the compile cache.

```bash
export KILN_PC_SLOTS=4
export KILN_BUILD_HOST=
export KILN_BUILD_SLOTS=4
export KILN_BUILD_RUNNERS='kiln-linux-1 kiln-linux-2'
export KILN_PC_RUNNERS='kiln-win-1 kiln-win-2 kiln-win-3'
export RC='C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\rc.exe'
export RUSTC_WRAPPER="$USERPROFILE/tools/sccache-0.23.0/sccache.exe"
export SCCACHE_CACHE_SIZE=30G SCCACHE_BASEDIRS_GIT_ROOT=true SCCACHE_IGNORE_SERVER_IO_ERROR=1
```

## Ephemeral builds

Builds do not persist. The shared compile cache and the cargo home do: no clean-up step deletes them.

- Build machine: a green run deletes its lane and bundle, after its logs and test images are copied to `target/build-machine` here. A red run deletes the build output and the bundle; it keeps the logs and, after a test run, the source `bless.sh` needs. A successful bless deletes the lane. A run fetches from and cleans a lane only while it holds that run's id and no run holds it; otherwise it says so and leaves the lane. A failed fetch keeps the earlier `target/build-machine`, and after a red run the test images stay in the lane. Every new run first deletes lanes and bundles older than 24 hours that no run holds. With under 20 GB free, no run starts there.
- Own runners: each job's last step deletes `target` and `spike/target`, only when `sccache` ran compiles during that job without cache errors. Otherwise it keeps them (under the 30 GB cap) and prints why. The Linux runners' server is the service `kiln-ci-sccache`; Windows runners have no cache yet. A Linux package job empties `package-target` too (the folder itself stays), after uploading its installer and under the same rule.
- sccache: the build account's `~/.local/opt/sccache-0.23.0` for check runs, `/usr/local/bin/sccache` for the Linux runners, 20 GB each, over a socket. Without it, check runs build from nothing and say so.
- Whoever merges a branch also removes its worktree and its lane (`kiln-remote/lanes/<folder name>`), once the merge is checked.

## Package builds

`gh workflow run package.yml --ref <branch>`. It runs only by hand and only for the owner, one run at a time (a newer waiting run replaces an older waiting one). The runners of one machine share a release build folder (`package-target`, beside the runner folders). Dependencies stay built there unless a job empties it (see Ephemeral builds); Kiln's own crates are rebuilt each run. A run with `publish` ticked builds from nothing. Installers are kept as run artifacts for 14 days.

No Docker: it cannot build the macOS or the Windows MSVC installers, the build is already reused outside a container, and giving `kiln-ci` access to Docker would be as good as root.

## Rules for `main`

A GitHub ruleset holds them. Only the owner changes it.

- A change reaches `main` through a pull request. It needs 0 approvals.
- The 11 jobs of `ci.yml` are required checks:
  - `lint (windows-latest)`, `lint (macos-latest)`, `lint (ubuntu-latest)`
  - `test (windows-latest)`, `test (ubuntu-latest)`
  - `test (macos-latest, 1/3)`, `test (macos-latest, 2/3)`, `test (macos-latest, 3/3)`
  - `smoke (windows-latest)`, `smoke (macos-latest)`, `smoke (ubuntu-latest)`
- `main` cannot be deleted or force pushed.
- Nobody can bypass the rules, the owner included.
- "Require branches to be up to date" is off: with it on, each merge would make every open pull request run all jobs again.
- Pull requests merge by auto-merge (merge commit) once every required check passes.
- When the runners are down, the owner switches the ruleset off by hand in GitHub (Settings, Rules, Rulesets), and on again afterwards. Agents never work around, change or switch off these rules.
