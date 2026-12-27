# How runners and builds share the machines

## Answer

Judgment: never pause a runner; a running CI job marks its machine, and agents start no new cargo run there.

## Design A, marked by a lock (recommended, small)

Judgment: the hook that runs when a job starts first applies today's security gate, then starts a holder of a shared lock that ends with the job's worker process.

Judgment: worker killed or machine restarted, the lock is free with no cleanup; a holder that fails to start does not stop the job.

Judgment: an agent's run takes a slot, then tries the lock; when held it gives the slot back, says that CI is running, and tries the other machine, else waits. A build already running finishes beside CI.

Judgment: CI waits only for a free runner, never for a slot, so it cannot starve.

Judgment: the slots on the PC become lock files, since runner services cannot see mutexes named `Local\`, which belong to one login session.
`C:/Development/kiln/.claude/worktrees/handoff-44-64/cargo-slot.ps1:L4`
> $slots = 0..3 | ForEach-Object { New-Object System.Threading.Mutex($false, "Local\kiln-cargo-slot-$_") }

Judgment: a setting makes agents ignore the lock once the new machine runs CI. If it cannot take Windows jobs, the PC keeps its runners and its lock.

Judgment: it is installed by running both setup scripts again while idle, with the owner's password once.

## Design C, pausing by label

Changing labels needs a token with administration rights (https://docs.github.com/en/rest/authentication/permissions-required-for-fine-grained-personal-access-tokens).

Judgment: the paused state outlives a crash, so a scheduled task must undo it; while that task's machine is off, Linux CI stands still. The other project needs its own token.

## A required result

GitHub fails a job that has queued for 24 hours (https://docs.github.com/en/actions/reference/runners/self-hosted-runners).

Judgment: with runners offline the pull request shows a waiting check; a restarted runner picks it up. Else the job fails after 24 hours and the result job after at most 24 more. Nobody can merge meanwhile, unless the owner switches the rule off (decision 037).

## Unverified

Whether the holder outlives the hook without holding its output was not tried; the build tests it first.
