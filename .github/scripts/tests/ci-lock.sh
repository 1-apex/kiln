#!/usr/bin/env bash
set -u

scripts=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
cleanup() {
    rm -f "$tmp"/release.*
    wait 2>/dev/null
    rm -rf "$tmp"
}
trap cleanup EXIT

# A temp lock name and home: the machine's real test lock is never touched.
export KILN_CI_LOCK_NAME="kiln-ci-lock-test-$$-$RANDOM" KILN_CI_LOCK_POLL=1 HOME="$tmp/home"
export RUNNER_ENVIRONMENT=self-hosted
unset KILN_CI_LOCK_WAIT KILN_SLOT_PRIORITY RUSTC_WRAPPER CARGO_BUILD_JOBS NEXTEST_TEST_THREADS
mkdir "$HOME"

linux=
! command -v flock > /dev/null || linux=1

lock() {
    bash "$scripts/ci-lock.sh" "$@"
}

result() {
    local case=$1 got=$2 want=$3
    if [ "$got" = "$want" ]; then
        echo "ok ci-lock $case"
    else
        echo "FAIL ci-lock $case: got [${got//$'\n'/; }], want [${want//$'\n'/; }]"
    fi
}

# Waits for a signal, never for a fixed time; gives up after about 60 s.
until_true() {
    local tries=600
    until "$@"; do
        tries=$((tries - 1))
        [ "$tries" -gt 0 ] || return 1
        sleep 0.1
    done
}

# hold <name>: a command that keeps the lock until $tmp/release.<name> is gone.
hold() {
    touch "$tmp/release.$1"
    bash "$scripts/ci-lock.sh" bash -c 'touch "$1"; while [ -e "$2" ]; do sleep 0.2; done' \
        _ "$tmp/held.$1" "$tmp/release.$1" > "$tmp/hold.$1.log" 2>&1 &
    holder=$!
    until_true test -e "$tmp/held.$1" || echo "FAIL ci-lock: holder $1 never held: $(tail -3 "$tmp/hold.$1.log")"
}

release() {
    rm -f "$tmp/release.$1"
    wait "$holder" 2>/dev/null
}

code=0
lock bash -c 'exit 3' > /dev/null 2>&1 || code=$?
result "exit code" "$code" 3
result "freed after a run" "$(KILN_CI_LOCK_WAIT=20 lock echo ran 2>&1)" ran

hold 1
result "hosted runner takes no lock" "$(RUNNER_ENVIRONMENT=github-hosted lock echo ran 2>&1)" ran

code=0
KILN_CI_LOCK_WAIT=2 lock touch "$tmp/ran" > "$tmp/out" 2>&1 || code=$?
got="$code, said $(grep -c 'no turn within 2 s' "$tmp/out")"
[ ! -e "$tmp/ran" ] || got="$got, command ran"
result "over the limit" "$got" "1, said 1"

lock touch "$tmp/second" > "$tmp/second.log" 2>&1 &
second=$!
until_true grep -q '^ci-lock: waiting' "$tmp/second.log"
got="waiting"
[ ! -e "$tmp/second" ] || got="ran early"
release 1
code=0
wait "$second" || code=$?
[ ! -e "$tmp/second" ] || got="$got, then ran"
result "second waits" "$got, $code" "waiting, then ran, 0"

# The process that holds the lock is killed, as in a cancelled job: the script on Linux, where the
# command does not hold it, and slot.ps1's PowerShell on Windows, whose command ends with it.
if [ -n "$linux" ]; then
    hold 2
    kill -9 "$holder"
else
    touch "$tmp/release.2"
    bash "$scripts/ci-lock.sh" bash -c \
        'cat /proc/$$/winpid > "$1.tmp"; mv "$1.tmp" "$1"; while [ -e "$2" ]; do sleep 0.2; done' \
        _ "$tmp/held.2" "$tmp/release.2" > "$tmp/hold.2.log" 2>&1 &
    holder=$!
    until_true test -e "$tmp/held.2"
    powershell.exe -NoProfile -Command \
        "Stop-Process -Force -Id (Get-CimInstance Win32_Process -Filter 'ProcessId=$(cat "$tmp/held.2")').ParentProcessId"
fi
wait "$holder" 2>/dev/null
result "freed after a kill" "$(KILN_CI_LOCK_WAIT=30 lock echo ran 2>&1 | tail -n 1)" ran
rm -f "$tmp/release.2"

if [ -n "$linux" ]; then
    lock bash -c 'sleep 100 > /dev/null 2>&1 & echo $! > "$1"' _ "$tmp/child" > /dev/null 2>&1
    result "a process left behind" "$(KILN_CI_LOCK_WAIT=5 lock echo ran 2>&1)" ran
    kill "$(cat "$tmp/child")"
fi
