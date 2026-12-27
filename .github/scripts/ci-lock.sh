#!/usr/bin/env bash
# ci-lock.sh <command> [<arg>...]: on a self-hosted runner, runs the command while holding this
# machine's test lock, so its runners test one at a time (at once, tests pass their time limit).
# Anywhere else it just runs the command. Waits KILN_CI_LOCK_WAIT seconds at most.
set -u

[ "${RUNNER_ENVIRONMENT:-}" = self-hosted ] || exec "$@"

wait=${KILN_CI_LOCK_WAIT:-1800}
name=${KILN_CI_LOCK_NAME:-kiln-ci-test}

waiting() {
    echo "ci-lock: waiting for another test run on this machine (at most $wait s)"
}

give_up() {
    echo "ci-lock: no turn within $wait s: another test run still holds this machine's lock" >&2
    exit 1
}

if command -v flock > /dev/null; then
    # One account runs all of the machine's runners, so its home is shared by them.
    exec 9>> "$HOME/.$name.lock" || exit 1
    if ! flock -n 9; then
        waiting
        flock -w "$wait" 9 || give_up
        echo "ci-lock: waited $SECONDS s"
    fi
    # The command does not get the descriptor: a process it leaves behind cannot keep the lock.
    "$@" 9>&-
    exit
fi

# Windows: one slot of slot.sh, which frees it and ends the command's processes when it dies. The
# run keeps the priority and the test threads it would have without the lock.
export KILN_SLOT_PREFIX="$name" KILN_SLOT_PRIORITY=Normal
export NEXTEST_TEST_THREADS="${NEXTEST_TEST_THREADS:-num-cpus}"
said=
while :; do
    bash "${0%/*}/slot.sh" 1 "$@"
    code=$?
    # slot.sh's code for "all slots are taken"; cargo and nextest do not use it.
    [ "$code" -eq 75 ] || break
    [ -n "$said" ] || waiting
    said=1
    [ "$SECONDS" -lt "$wait" ] || give_up
    sleep "${KILN_CI_LOCK_POLL:-10}"
done
[ -z "$said" ] || echo "ci-lock: waited, then ran"
exit "$code"
