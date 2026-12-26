#!/usr/bin/env bash
# The build machine's side of a slot. Sent ahead of a script, or sourced; needs flock and unshare.
. "$HOME/kiln-remote/env.sh" || exit 1

# The shared compile cache, when the build account has it; set for this script only, never globally.
# It lives outside the lanes, so no clean-up deletes it. What depends on the install is set here.
# The server takes its settings from whoever starts it, and listens on a socket, not on a port
# that other accounts could send compiles to.
use_sccache() {
    # env.sh and each lane change HOME; D is always <the account's home>/kiln-remote.
    local home=${D%/*}
    local binary=$home/.local/opt/sccache-0.23.0/bin/sccache
    [ -x "$binary" ] || {
        echo "kiln: no sccache on the build machine: building without a shared compile cache"
        return 0
    }
    export RUSTC_WRAPPER=$binary SCCACHE_DIR=$home/.cache/sccache-kiln SCCACHE_CACHE_SIZE=20G \
        SCCACHE_SERVER_UDS=$home/.cache/sccache-kiln.sock CARGO_INCREMENTAL=0 \
        SCCACHE_BASEDIRS_GIT_ROOT=true SCCACHE_BASEDIRS_VERBATIM_ENV_DEPS=CARGO_MANIFEST_DIR,CARGO_MANIFEST_PATH
}

# in_slot <count> <lane> <command> [<arg>...]: 75 at once when the lane is busy or all slots are taken.
# Stdin is the heartbeat: the run ends with it, or after 60 s without a line.
in_slot() (
    count=$1 lane=$2
    shift 2
    # A handler, not "": an ignored signal would be inherited by the command.
    trap : PIPE HUP
    case ${RUSTC_WRAPPER:-} in
        sccache | */sccache)
            # The server starts before the locks, so it never holds one.
            # Niced: the server runs the compiles.
            nice -n 10 "$RUSTC_WRAPPER" --start-server > /dev/null 2>&1 < /dev/null ||
                "$RUSTC_WRAPPER" --show-stats > /dev/null 2>&1 || unset RUSTC_WRAPPER
            ;;
    esac
    L=$D/lanes/$lane
    mkdir -p "$D/locks" || exit 1
    exec {lane_fd}> "$D/locks/lane-$lane.lock" || exit 1
    flock -n "$lane_fd" || exit 75
    # After the lock: a sweep may delete the lane until then. Its age counts from the last run.
    mkdir -p "$L/home" && touch "$L" || exit 1
    slot=0
    for ((n = 1; n <= count; n++)); do
        exec {slot_fd}> "$D/locks/slot-$n.lock" || exit 1
        if flock -n "$slot_fd"; then
            slot=$n
            break
        fi
        exec {slot_fd}>&-
    done
    [ "$slot" != 0 ] || exit 75
    # From here the lane is this run's: what fetches or cleans it later asks for this id.
    printf '%s\n' "${run_id:-}" > "$L/run-id" || exit 1
    rm -rf "$L/privtmp" 2> /dev/null
    mkdir -p "$L/privtmp/.X11-unix" || exit 1

    TMPDIR=/tmp HOME=$L/home CARGO_BUILD_JOBS=4 NEXTEST_TEST_THREADS=4 KILN_DISPLAY=$((160 + slot * 10)) \
        setsid nice -n 10 unshare --user --map-current-user --mount --keep-caps --pid --fork --kill-child --mount-proc \
        sh -c 'mount --bind "$1" /tmp || exit 97; shift; exec "$@"' sh "$L/privtmp" "$@" \
        < /dev/null {lane_fd}>&- {slot_fd}>&- &
    group=$!

    last=$SECONDS stopped=
    while kill -0 "$group" 2> /dev/null; do
        read -r -t 1 _ && {
            last=$SECONDS
            continue
        }
        # Above 128 is the one-second timeout; anything else is the end of stdin.
        if [ $? -le 128 ] || [ $((SECONDS - last)) -ge 60 ]; then
            stopped=1
            break
        fi
    done
    if [ -n "$stopped" ]; then
        kill -TERM -- "-$group" 2> /dev/null
        for ((n = 0; n < 100; n++)); do
            kill -0 "$group" 2> /dev/null || break
            sleep 0.1
        done
        # The namespace's first process takes every other one with it.
        pkill -KILL -P "$group" 2> /dev/null
    fi
    code=0
    wait "$group" || code=$?
    while kill -0 "$group" 2> /dev/null; do
        code=0
        wait "$group" || code=$?
    done
    [ -z "$stopped" ] || [ "$code" != 0 ] || code=143
    exit "$code"
)
