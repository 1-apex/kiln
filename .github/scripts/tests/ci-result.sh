#!/usr/bin/env bash
set -u

scripts=$(cd "$(dirname "$0")/.." && pwd)

# results <result of changes> <result of the rest> [<job>=<result>]
results() {
    local job line="changes=$1"
    for job in lint test test-windows smoke smoke-windows; do
        if [ "${3%%=*}" = "$job" ]; then line="$line $3"; else line="$line $job=$2"; fi
    done
    echo "$line"
}

# check <case> <DRAFT> <DOCS_ONLY> <RESULTS> <exit>
check() {
    local got
    DRAFT=$2 DOCS_ONLY=$3 RESULTS=$4 bash "$scripts/ci-result.sh" > /dev/null 2>&1
    got=$?
    if [ "$got" = "$5" ]; then
        echo "ok ci-result $1"
    else
        echo "FAIL ci-result $1: exit $got, want $5"
    fi
}

all=$(results success success '')
check 1 false false "$all" 0
check 2 false false "$(results success success test=failure)" 1
check 3 false false "$(results success success smoke=cancelled)" 1
check 4 false false "$(results success success test-windows=skipped)" 1
check 5 true false "$all" 1
check 6 false true "$(results success skipped '')" 0
check 7 false true "$(results success skipped lint=failure)" 1
check 8 false '' "$(results failure skipped '')" 1
check 9 true true "$(results success skipped '')" 1
check 10 '' false "$all" 0
