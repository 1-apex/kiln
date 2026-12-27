#!/usr/bin/env bash
# A job on an own Linux runner: builds through the runners' sccache when it is there and its service
# answers, by handing its settings to the later steps. Never starts a server, never fails the job.
set -u

binary=${KILN_CI_SCCACHE:-/usr/local/bin/sccache}

none() {
    echo "kiln: no working shared compile cache: $1; building without one"
    exit 0
}

[ "$(uname -s)" = Linux ] || none "none is set up for this system"
[ -x "$binary" ] || none "no sccache on this runner"

settings=(
    "RUSTC_WRAPPER=$binary"
    "SCCACHE_DIR=$HOME/.cache/sccache"
    SCCACHE_CACHE_SIZE=20G
    "SCCACHE_SERVER_UDS=$HOME/.cache/sccache.sock"
    CARGO_INCREMENTAL=0
    SCCACHE_BASEDIRS_GIT_ROOT=true
    SCCACHE_BASEDIRS_VERBATIM_ENV_DEPS=CARGO_MANIFEST_DIR,CARGO_MANIFEST_PATH
)
export "${settings[@]}"
# Without the socket, asking for the counts would start a second server inside this job.
[ -e "$SCCACHE_SERVER_UDS" ] || none "its server is not running"
# What the job's last step compares with, to see that sccache really worked.
before=$(bash "${0%/*}/ci-drop-target.sh" counts) || none "its server does not answer"
printf '%s\n' "${settings[@]}" "KILN_SCCACHE_BEFORE=$before" >> "$GITHUB_ENV"
