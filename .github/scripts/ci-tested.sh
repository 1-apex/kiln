#!/usr/bin/env bash
# On a push to main: was this very tree tested, with all 11 required checks passed, in the pull
# request? Writes skip=true or skip=false to GITHUB_OUTPUT and always exits 0. Anything unsure is false.
# Reads GITHUB_REPOSITORY, GITHUB_SHA and GH_TOKEN; runs before checkout, so it needs only gh.
set -u

required=("lint (windows-latest)" "lint (macos-latest)" "lint (ubuntu-latest)"
    "test (windows-latest)" "test (ubuntu-latest)"
    "test (macos-latest, 1/3)" "test (macos-latest, 2/3)" "test (macos-latest, 3/3)"
    "smoke (windows-latest)" "smoke (macos-latest)" "smoke (ubuntu-latest)")

answer() {
    echo "skip=$1: $2"
    echo "skip=$1" >> "${GITHUB_OUTPUT:-/dev/null}"
    exit 0
}

# api <path> [gh options]: one read, never longer than a few seconds.
api() {
    local path=$1
    shift
    timeout "${KILN_API_TIMEOUT:-5}" gh api "repos/$GITHUB_REPOSITORY/$path" "$@"
}

commit='"\(.tree.sha) \([.parents[].sha]|join(" "))"'

out=$(api "git/commits/$GITHUB_SHA" --jq "$commit") || answer false "cannot read the pushed commit"
read -r tree _ head more <<< "$out"
[ -n "$head" ] && [ -z "$more" ] || answer false "not a merge of one branch"

out=$(api "actions/workflows/ci.yml/runs?head_sha=$head&event=pull_request&per_page=100" \
    --jq '.workflow_runs|sort_by(.id)|reverse|.[]|"\(.id) \(.conclusion)"') || answer false "cannot list the runs"
[ -n "$out" ] || answer false "no pull request run for $head"
# A failed or unfinished run of the same head makes the answer unsure; so does a cancelled newest one.
grep -qvE ' (success|cancelled)$' <<< "$out" && answer false "a run of $head failed or has not finished"
read -r run conclusion <<< "$out"
[ "$conclusion" = success ] || answer false "the newest run of $head was cancelled"

jobs=$(api "actions/runs/$run/jobs?per_page=100" --jq '.jobs[]|"\(.id) \(.conclusion) \(.name)"') ||
    answer false "cannot list the jobs of run $run"
log_job=
for name in "${required[@]}"; do
    found=
    while read -r id result job; do
        [ "$job" = "$name" ] || continue
        [ "$result" = success ] || answer false "run $run: $name is $result"
        found=$id
    done <<< "$jobs"
    [ -n "$found" ] || answer false "run $run: $name is missing"
    [ "$name" != "lint (ubuntu-latest)" ] || log_job=$found
done

# A pull request run tests the merge of its head with main as it then was. The API does not name that
# commit, but every job of the run checks out the same one, and checkout's log does.
# A newer gh refuses a coloured log without the flag, and an older one does not know the flag.
log=$(api "actions/jobs/$log_job/logs" --allow-escape-sequences || api "actions/jobs/$log_job/logs") ||
    answer false "cannot read the log of job $log_job"
merge=$(grep -m1 -oE '\+[0-9a-f]{40}:refs/remotes/pull/[0-9]+/merge' <<< "$log")
merge=${merge#+}
merge=${merge%%:*}
[ -n "$merge" ] || answer false "run $run: the log does not name the tested commit"

out=$(api "git/commits/$merge" --jq "$commit") || answer false "cannot read the tested commit $merge"
read -r tested _ merged_head _ <<< "$out"
[ "$merged_head" = "$head" ] || answer false "$merge is not a merge of $head"
[ "$tested" = "$tree" ] || answer false "run $run tested tree $tested, this is $tree"
answer true "run $run passed all checks on tree $tree"
