#!/usr/bin/env bash
# The last step of a job on an own runner: deletes the workspace's build output, but only once the
# shared compile cache has proven to work in this job. Without one, the next run would compile
# everything again. `counts` prints "<compiles sccache ran> <cache errors>" of $RUSTC_WRAPPER.
# The server is shared, so the counts include what other runners compile meanwhile.
set -u

wrapper=${RUSTC_WRAPPER:-}
kept="target/ spike/target/${*:+ $*}"

counts() {
    local stats
    stats=$("$wrapper" --show-stats 2> /dev/null) || return 1
    awk '
        /^Compile requests executed +[0-9]+$/ { executed = $NF; seen = 1 }
        /^Cache (read |write )?errors +[0-9]+$/ { errors += $NF }
        END { if (!seen) exit 1; print executed, errors + 0 }' <<< "$stats"
}

keep() {
    echo "::warning::kept, this build is not ephemeral ($kept): $1"
    exit 0
}

if [ "${1:-}" = counts ]; then
    counts
    exit
fi

case ${wrapper##*[/\\]} in
    sccache | sccache.exe) ;;
    *) keep "no shared compile cache (RUSTC_WRAPPER is not sccache)" ;;
esac
read -r compiled_before errors_before <<< "${KILN_SCCACHE_BEFORE:-}"
[ -n "$errors_before" ] || keep "the cache's counts at the start of the job are unknown"
now=$(counts) || keep "the sccache server does not answer"
read -r compiled errors <<< "$now"
[ "$compiled" -gt "$compiled_before" ] || keep "sccache ran no compile in this job, so it is not proven to work"
[ "$errors" -le "$errors_before" ] || keep "sccache had cache errors in this job"
rm -rf target spike/target
deleted="target/ spike/target/"
for folder in "$@"; do
    resolved=
    [ -z "$folder" ] || resolved=$(cd -- "$folder" 2> /dev/null && pwd -P)
    case ${resolved##*/} in
        package-target | target) ;;
        *)
            echo "::warning::$folder is skipped: only an existing package-target or target folder is emptied"
            continue
            ;;
    esac
    find "$resolved" -mindepth 1 -maxdepth 1 -exec rm -rf {} +
    if left=$(ls -A "$resolved") && [ -z "$left" ]; then
        deleted="$deleted, the contents of $folder"
    else
        echo "::warning::$folder could not be emptied, files remain in it"
    fi
done
echo "kiln: build output deleted ($deleted); sccache ran $((compiled - compiled_before)) compiles without cache errors"
