#!/usr/bin/env bash
# The build machine keeps no old builds. Sent after remote-slot.sh, which sets D:
#   preflight [<lane to keep>]                      sweeps, then 77 when too little space is free
#   fetch <lane> <run id>                           a tar of the run's logs and test images
#   images <lane> <run id>                          a tar of a bless run's images, then deletes them
#   cleanup <lane> <sha> <green|red|unfetched> <run id> [<bundle>]    after a run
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

# The lane is this run's while it holds this run's id: in_slot writes it. An older script writes none.
mine() {
    [ -n "$2" ] && [ "$(cat "$1/run-id" 2> /dev/null)" = "$2" ]
}

# Under the lane's lock: <fetch|images> <lane> <run id>.
send_lane() {
    local what=$1 lane=$2 id=$3 L=$D/lanes/$2
    [ -d "$L" ] && [ ! -L "$L" ] || {
        echo "remote-clean.sh: no lane $lane on the build machine, nothing copied" >&2
        return 66
    }
    mine "$L" "$id" || {
        echo "remote-clean.sh: the lane $lane is another run's (or has no run id), nothing copied" >&2
        return 65
    }
    if [ "$what" = images ] && [ -d "$L/$id" ]; then
        tar -C "$L/$id" -cf - . && rm -rf -- "${L:?}/$id"
    elif [ "$what" = fetch ] && [ -d "$L/src/target/check" ]; then
        cd "$L/src/target" && tar -cf - check $([ ! -d e2e/out ] || echo e2e/out)
    else
        tar -cf - -T /dev/null
    fi
}

# Under the lane's lock. A green lane goes whole. A red one keeps its logs, and with a test log the
# source bless.sh runs again; unfetched is a red one whose test images were not copied back.
clean_lane() {
    local lane=$1 sha=$2 kind=$3 id=$4 L=$D/lanes/$1 images=check
    [ -d "$L" ] && [ ! -L "$L" ] || return 0
    mine "$L" "$id" || {
        echo "remote-clean.sh: the lane $lane is another run's (or has no run id), nothing deleted" >&2
        return 0
    }
    [ "$kind" != unfetched ] || images=e2e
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
    [ ! -d "$L/src/target" ] || find "$L/src/target" -mindepth 1 -maxdepth 1 ! -name check ! -name "$images" -exec rm -rf -- {} +
}

main() {
    case ${1:-} in
        preflight)
            sweep "${2:-}"
            space
            ;;
        fetch | images)
            local lane=${2:-} code=0
            lane_ok "$lane" || return 2
            with_lane "$lane" send_lane "$1" "$lane" "${3:-}" || code=$?
            [ "$code" != 75 ] || echo "remote-clean.sh: the lane $lane is held by another run, nothing copied" >&2
            return "$code"
            ;;
        cleanup)
            local lane=${2:-} sha=${3:-} kind=${4:-} id=${5:-} bundle=${6:-} code=0
            lane_ok "$lane" || {
                echo "remote-clean.sh: not a lane name, nothing deleted: '$lane'" >&2
                return 2
            }
            [[ $bundle != "$lane"-*.bundle || $bundle == */* ]] || rm -f -- "$D/incoming/$bundle"
            with_lane "$lane" clean_lane "$lane" "$sha" "$kind" "$id" || code=$?
            [ "$code" != 75 ] || {
                echo "remote-clean.sh: the lane $lane is held by another run, nothing deleted" >&2
                code=0
            }
            return "$code"
            ;;
        *) return 2 ;;
    esac
}

main "$@"; exit $?
