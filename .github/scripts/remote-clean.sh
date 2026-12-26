#!/usr/bin/env bash
# The build machine keeps no old builds. Sent after remote-slot.sh, which sets D:
#   preflight [<lane to keep>]                      sweeps, then 77 when too little space is free
#   cleanup <lane> <sha> <green|red> [<bundle>]     after a run whose results are back
# Only lanes/ and incoming/ are touched: never the cargo home or a compile cache.

stale_hours=24
min_free_gb=20

lane_ok() (
    LC_ALL=C
    [[ $1 =~ ^[A-Za-z0-9][A-Za-z0-9_-]*$ ]]
)

# with_lane <lane> <command> [<arg>...]: runs it holding the lane's lock; 75 when another holds it.
with_lane() (
    lane=$1
    shift
    lane_ok "$lane" && [ -n "${D:-}" ] && mkdir -p "$D/locks" || exit 1
    exec {fd}> "$D/locks/lane-$lane.lock" || exit 1
    flock -n "$fd" || exit 75
    "$@"
)

old() {
    [ -n "$(find "$1" -maxdepth 0 -mmin "+$((stale_hours * 60))" 2> /dev/null)" ]
}

# Asked again under the lock: a run may have ended just now.
remove_old() {
    ! old "$1" || rm -rf -- "$1"
}

# What a killed or cut-off run left behind.
sweep() {
    local keep=$1 path name
    for path in "$D"/lanes/*; do
        name=${path##*/}
        [ -d "$path" ] && [ ! -L "$path" ] && [ "$name" != "$keep" ] && lane_ok "$name" && old "$path" || continue
        with_lane "$name" remove_old "$path"
    done
    for path in "$D"/incoming/*.bundle; do
        # <lane>-<pid>-<number>.bundle
        name=${path##*/}
        name=${name%.bundle}
        name=${name%-*-*}
        [ -f "$path" ] && lane_ok "$name" && old "$path" || continue
        with_lane "$name" remove_old "$path"
    done
}

space() {
    local free
    free=$(df -Pk "$D" | awk 'NR == 2 { print $4 }')
    [[ $free =~ ^[0-9]+$ ]] || return 0
    [ "$free" -ge $((min_free_gb * 1024 * 1024)) ] || {
        echo "check.sh: the build machine has too little free space: $((free / 1024 / 1024)) GB free, a build needs $min_free_gb GB" >&2
        return 77
    }
}

# Under the lane's lock. A green lane goes whole. A red one keeps its logs, and with a test log the
# source bless.sh runs again.
clean_lane() {
    local lane=$1 sha=$2 kind=$3 L=$D/lanes/$1
    [ -d "$L" ] && [ ! -L "$L" ] || return 0
    # Another commit is another run's lane by now.
    [ ! -d "$L/src/.git" ] || [ "$(git -C "$L/src" rev-parse -q --verify HEAD)" = "$sha" ] || return 0
    if [ "$kind" = green ]; then
        rm -rf -- "$L"
        return
    fi
    rm -rf -- "$L/home" "$L/privtmp"
    [ -d "$L/src" ] || return 0
    [ -f "$L/src/target/check/test.log" ] ||
        find "$L/src" -mindepth 1 -maxdepth 1 ! -name target -exec rm -rf -- {} +
    rm -rf -- "$L/src/spike/target"
    [ ! -d "$L/src/target" ] || find "$L/src/target" -mindepth 1 -maxdepth 1 ! -name check -exec rm -rf -- {} +
}

main() {
    case ${1:-} in
        preflight)
            sweep "${2:-}"
            space
            ;;
        cleanup)
            local lane=${2:-} sha=${3:-} kind=${4:-} bundle=${5:-}
            lane_ok "$lane" || {
                echo "remote-clean.sh: not a lane name, nothing deleted: '$lane'" >&2
                return 2
            }
            [[ $bundle != "$lane"-*.bundle || $bundle == */* ]] || rm -f -- "$D/incoming/$bundle"
            with_lane "$lane" clean_lane "$lane" "$sha" "$kind"
            ;;
        *) return 2 ;;
    esac
}

main "$@"; exit $?
