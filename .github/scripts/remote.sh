#!/usr/bin/env bash
# Runs steps.sh for HEAD on the build machine. 75: all slots taken; 76: not reached, or failed before cargo.
set -u

usage() {
    echo "usage: remote.sh <workspace|crate,...> <step,...> [-- <nextest args>...]" >&2
    exit 2
}

[ $# -ge 2 ] || usage
here=$(cd "$(dirname "$0")" && pwd) || exit 76
. "$here/remote-lib.sh" || exit 76
[ -n "${KILN_BUILD_HOST:-}" ] || {
    echo "remote.sh: KILN_BUILD_HOST is not set" >&2
    exit 76
}

top=$(git rev-parse --show-toplevel) && sha=$(git -C "$top" rev-parse HEAD) || exit 76
lane=$(lane_name "$top")

code=0
remote_preflight || code=$?
[ "$code" = 0 ] || exit "$code"

tmp=$(mktemp -d) || exit 76
trap 'rm -rf "$tmp"' EXIT
bundle="$lane-$$-$RANDOM.bundle"
git -C "$top" bundle create -q "$tmp/$bundle" HEAD || exit 76
# A relative path: a drive letter would read as a machine name.
(cd "$tmp" && scp -q "${remote_options[@]}" "./$bundle" "$KILN_BUILD_HOST:kiln-remote/incoming/$bundle") || exit 76

remote_session "$here/remote-run.sh" "$lane" "$sha" "$bundle" "${KILN_BUILD_SLOTS:-4}" "$@" | tee "$tmp/out"
code=${PIPESTATUS[0]}

# Copies the logs and test images to target/build-machine before the lane is deleted.
fetch_results() {
    local dir=kiln-remote/lanes/$lane/src/target
    ssh "${remote_options[@]}" "$KILN_BUILD_HOST" \
        "if [ -d $dir/check ]; then cd $dir && tar -cf - check \$([ ! -d e2e/out ] || echo e2e/out); else tar -cf - -T /dev/null; fi" \
        < /dev/null > "$tmp/results.tar" || return
    rm -rf "$top/target/build-machine"
    mkdir -p "$top/target/build-machine" && tar -C "$top/target/build-machine" -xf "$tmp/results.tar"
}

if grep -qx 'kiln: cargo-start' "$tmp/out"; then
    if [ "$code" != 76 ]; then
        kind=red
        [ "$code" != 0 ] || kind=green
        if fetch_results; then
            echo "remote.sh: logs are in target/build-machine"
            remote_clean "$lane" "$sha" "$kind" "$bundle"
        else
            echo "remote.sh: the logs could not be copied back" >&2
            # A red clean keeps the logs there; a green one would delete them.
            [ "$kind" = green ] || remote_clean "$lane" "$sha" "$kind" "$bundle"
        fi
    fi
    case $code in
        0 | 1 | 2) exit "$code" ;;
    esac
    echo "remote.sh: connection lost: not checked (code $code)" >&2
    exit 1
fi
case $code in
    75) exit 75 ;;
    76) ;;
    *) remote_clean "$lane" "$sha" red "$bundle" ;;
esac
[ "$code" != 2 ] || exit 2
echo "remote.sh: failed before cargo started (code $code)" >&2
exit 76
