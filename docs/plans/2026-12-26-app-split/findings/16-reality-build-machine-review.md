# Reality check: the build machine, slots, review and landing

## Answer

Judgment: partly: E builds on tracked scripts; C needs slot scripts tracked, plus overflow, pause and settings; scripts have no tests.

## Tools

Slot scripts are under `.claude/worktrees/`.

| Req | Needs | State |
|---|---|---|
| C1 | list in findings/06 | untracked |
| C2 | remote-check.sh 62, parallel starter | no starter |
| C3 | remote-check.sh 66, cargo-slot.ps1 4 | no overflow |
| C4 | three slot scripts | untracked |
| C5 | pause code | missing |
| C6 | local setting | missing |
| C7 | workflows, docs/CI-SPEED.md | present |
| E1 | check.sh 25-27 | one package |
| E2 | merge-batch.sh 67-70 | present |
| E3 | pass record | missing |
| E4 | transcript_times.py | untracked |

Fixed host.
`C:/Development/kiln/.claude/worktrees/remote-check.sh:L9`
> HOST=the build machine

Stopping needs a password.
`C:/Development/kiln/.claude/worktrees/agent-brief.md:L12`
> - Runners (2026-12-25): all five of this repo's runners on the build machine are running and idle, units `actions.runner.arenalkyle-kiln.the build machine-<1..5>.service` (label `kiln-linux`); idle they cost about 70 MB each and no CPU, so leave them up. Stop one only if idle: `ssh -t the build machine 'sudo systemctl stop actions.runner.arenalkyle-kiln.the build machine-<n>.service'`; start before a push: same with `start`. Both need the user's password. Never touch another project's runners.

## Tests without the machine

No script tests found; `check.sh` was tried manually.
`docs/CI-SPEED.md:L154`
>   - [x] The script runs all three checks for a named crate and exits non-zero on any failure (tried with a stand-in cargo).

Stand-in cargo works.
`.github/scripts/check.sh:L14`
> read -r -a cargo <<< "${KILN_CARGO:-cargo}"

`.github/scripts/merge-batch.sh:L35`
> read -r -a cargo <<< "${KILN_CARGO:-cargo}"

Judgment: stand-ins and `git grep` prove C3-C6, E1, E3; not C2.

## Baselines

Hosted Windows and Ubuntu were green on 2026-12-23.
`rtk gh api repos/arenalkyle/kiln/actions/runs/<id>/jobs` (seconds; latest is 51906850987, self-hosted except `smoke (windows-latest)`)
```
job              51256065797  51264130608  51906850987
lint windows     145          87           17
test windows     313          333          177
smoke windows    315          175          31
lint ubuntu      164          171          34
test ubuntu      385          322          127
smoke ubuntu     289          300          23
```

Hosted Ubuntu needed a rounding fix.
`rtk git log -1 --format=%B 94d7faa`
```
The first pull request was the first run there. Lavapipe rounds colours by
up to 2 of 255 differently from the self-hosted runner
```

Linux baselines grew since; I found no later hosted run.
`rtk git ls-tree -r --name-only <rev> crates/app/e2e/linux | rtk wc -l`
```
fa27701: 12
HEAD:    51
```

Runners limit fonts to DejaVu; `ci.yml` does not.
`.github/scripts/setup-linux-runners.sh:L103`
>       "FONTCONFIG_FILE=$ci_home/ci-fonts/fonts.conf" \

Linux renders with lavapipe.
`.github/workflows/ci.yml:L217`
>         run: echo "VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json" >> "$GITHUB_ENV"

Judgment: hosted needs 11 `ci` jobs (5 macOS), 3 `spike`.

## Routing to hosted

| Workflow | Lines | Label |
|---|---|---|
| ci.yml | 37, 133, 357 | both |
| ci.yml | 256 | kiln-windows |
| package.yml | 38 | both |
| package.yml | 239 | kiln-linux |
| spike.yml | 33 | both |

Judgment: smallest Windows change: `'kiln-windows'` to `'windows-latest'`, plus docs/CI.md.

Linux routing was answered after this check.
`C:/Development/kiln/docs/plans/2026-12-26-app-split/QA.md:L133`
> **Answer:** 1. we use our own runners. that's how it's going to be. only use github's for mac.

All runners were idle.
`rtk gh api repos/arenalkyle/kiln/actions/runners`
```
kiln-win-1..3  online  busy=false  kiln-windows
The build machine-1..5    online  busy=false  kiln-linux
```

## Overlaps

Judgment: three branches overlap; no PR.
`rtk git diff --name-only origin/main...<branch> -- .github docs/CI.md docs/phases/README.md`
```
local/ci-speed:          .github/scripts/merge-batch.sh
local/ghost-setup:       docs/phases/README.md
ci/linux-runner-account: .github/scripts/setup-linux-runners.sh, docs/CI.md
```

## Producers

| Value | Writer |
|---|---|
| Machine, slots | hard-coded in the slot scripts |
| New slot number | C2's builder |
| Pass record | none yet |
| 114, 353 | transcript_times.py (findings/14) |

## Name of the machine

R-C4 fails today.
`rtk git grep -c -E "the build machine|HOST=the build machine" -- . ':!vendor'`
```
docs/ARCHITECTURE.md:1
docs/plans/2026-12-25-cards-bars-panels-speed/STATUS.md:6
```

One hit is a module.
`docs/ARCHITECTURE.md:L42`
> - `phone/`: `server`, `api`, `events`, `pair`, `redact`, `tailscale`.

Judgment: committing this plan adds hits.

## Gaps

Judgment: no PC overflow; add a no-wait "full" exit.

Judgment: no pause code, `sudo` needs a password; remove runner labels by API (owner).

Judgment: Linux routing undecided, C7 needs it (owner).

Judgment: hosted screenshots unproven; set DejaVu fonts, try a PR.

Judgment: no settings; `KILN_BUILD_HOST`, `KILN_SLOTS` (default 4).

Judgment: tracked plans name the machine (owner).

Judgment: no script tests; add one, plus a CI step.

Judgment: E1: accept several `-p` and a step list.

Judgment: E3: record in git common dir by commit, OS, check, filter; skip dirty trees.

Judgment: commit E4's script.

Judgment: leave `local/ci-speed` unmerged.

## Unverified

The build machine was not contacted. Hosted concurrency limits were not checked. Nothing was built.
