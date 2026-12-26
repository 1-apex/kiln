#!/usr/bin/env bash
# Sourced. Runs a script on the build machine (KILN_BUILD_HOST), tied to this shell by heartbeats.

remote_options=(-o BatchMode=yes -o ConnectTimeout=10)

# lane_name <worktree folder>: the lane that folder uses on the build machine.
lane_name() (
    LC_ALL=C
    name=${1##*/}
    name=${name//[!A-Za-z0-9_-]/-}
    [[ $name == [A-Za-z0-9]* ]] || name=x$name
    printf '%s' "$name"
)

# What the remote bash reads: the arguments, the slot functions, the script, then an empty line every 10 s.
remote_input() {
    local script=$1 waited=0
    shift
    printf 'set -- '
    [ $# -eq 0 ] || printf '%q ' "$@"
    printf '\n'
    cat "${BASH_SOURCE[0]%/*}/remote-slot.sh" "$script"
    while kill -0 $$ 2> /dev/null; do
        sleep 1
        waited=$((waited + 1))
        [ "$waited" -lt 10 ] || {
            echo || return
            waited=0
        }
    done
}

# remote_session <script file> [<arg>...]: the script's code; 76 when the connection fails.
remote_session() {
    local input writer code=0
    exec {input}< <(remote_input "$@" 2> /dev/null)
    writer=$!
    ssh "${remote_options[@]}" -o ServerAliveInterval=15 -o ServerAliveCountMax=4 \
        "$KILN_BUILD_HOST" bash -s <&"$input" || code=$?
    kill "$writer" 2> /dev/null
    exec {input}<&-
    [ "$code" != 255 ] || code=76
    return "$code"
}

# remote_preflight [<lane to keep>]: sweeps what old runs left. 77: too little space; 76: not reached.
remote_preflight() {
    local code=0
    remote_session "${BASH_SOURCE[0]%/*}/remote-clean.sh" preflight "${1:-}" || code=$?
    case $code in
        0 | 77) return "$code" ;;
    esac
    return 76
}

# remote_fetch <fetch|images> <lane> <run id>: a tar on stdout; fails when the lane is not this run's.
remote_fetch() {
    remote_session "${BASH_SOURCE[0]%/*}/remote-clean.sh" "$@"
}

# remote_clean <lane> <sha> <green|red|unfetched> <run id> [<bundle>]
remote_clean() {
    remote_session "${BASH_SOURCE[0]%/*}/remote-clean.sh" cleanup "$@" ||
        echo "the lane $1 was not deleted; a later run deletes it after 24 hours" >&2
}
