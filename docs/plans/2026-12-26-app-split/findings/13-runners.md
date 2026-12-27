# Runners on the build machine, and pausing them

## Answer

Judgment: route Linux CI to hosted runners by variable; stop nothing.

## What runs there

Kiln's runners carry the label `kiln-linux`.
`.github/scripts/setup-linux-runners.sh:L2`
> # Sets up self-hosted Linux runners (label kiln-linux) on a dedicated Ubuntu 24.04 machine.

The owner's Linux lint, test, smoke, package and spike jobs use it.
`.github/workflows/ci.yml:L37`
>       ) && (matrix.os == 'windows-latest' && 'kiln-windows' || 'kiln-linux') || matrix.os }}

Each runner is installed as a service.
`.github/scripts/setup-linux-runners.sh:L105-106`
>     sudo ./svc.sh install "$ci"
>     sudo ./svc.sh start

Stopping one needs a password that agents cannot type.
`docs/plans/2026-12-25-cards-bars-panels-speed/STATUS.md:L47`
> - **the build machine:** 4 check slots, 4 jobs each (3 at once tried, 4 not yet). All Kiln CI runners were left running; stop and start commands are in the agent brief, and stopping needs the user's password

Neither remote script touches runners.

```
grep -rniE "systemctl|Runner\.(Worker|Listener)|actions\.runner" remote-check.sh remote-bless.sh
no match
```

## Fallback today

The owner's runs have no hosted fallback when the build machine is busy; only other people's runs go there.

A self-hosted job may queue 24 hours (https://docs.github.com/en/actions/reference/limits).

## Preferred: routing variable

Judgment: replace `'kiln-linux'` in each `runs-on` with `vars.KILN_LINUX || 'kiln-linux'`, and set the variable to `ubuntu-latest`.

Runners get no new jobs, so there is no race.

Failed builds and restarts need no restore, and CI can go green everywhere.

Costs: slower Linux jobs, and screenshot matching on hosted Ubuntu is unverified.

Jobs already queued for `kiln-linux` still run on the build machine.

## Alternative: pause by label

If CI must stay self-hosted:

| Step | Rule |
|---|---|
| Pause | remove `kiln-linux` from each Kiln runner through the GitHub API, from the PC |
| Idle test | then read `busy`; never stop a process, so a running job finishes and no new one should follow |
| Capacity | each still-busy runner costs one slot |
| Resume | add the label in an exit trap, only if no slot lock is held |
| Killed build or restart | the same idempotent resume runs at PC logon, before every push and at each script start |
| Queued jobs | wait; push only after resuming |

A job assigned during removal, or crossing lanes, only adds load.

Judgment: avoid `systemctl stop`; a job can arrive between check and stop.

## Settings, not code

The machine and slot count are fixed in the script today.
`C:/Development/kiln/.claude/worktrees/remote-check.sh:L9`
> HOST=the build machine

`C:/Development/kiln/.claude/worktrees/remote-check.sh:L62`
>         for s in 1 2 3 4; do

Judgment: host from a PC environment variable; slots, jobs and threads from the machine's `env.sh`, defaulting to today's.

## Two states

| | Today | Later |
|---|---|---|
| Linux CI | hosted by variable | new machine registered as `kiln-linux`, variable deleted |
| Builds on the build machine | 4 slots, 4 jobs | slot count raised after measuring |
| Kiln runners on the build machine | idle | unregistered |

State 1 does not depend on state 2.

## Ask the owner

Does "pause idle runners" cover the other project's runners on the build machine, which the agent brief says never to touch?

## Unverified

The build machine was not contacted, so runner count, load and operating system are unknown.

The agent brief (2026-12-25) reports five Kiln runners beside another project's.

A memory note and the setup script name different distributions.

Label removal delay, `gh` permission and hosted cost were not checked.

The new machine's details are unknown.
