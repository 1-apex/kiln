#!/usr/bin/env bash
set -u

. "${0%/*}/documents.sh"

base=$(git rev-parse --verify --quiet "${1:-}^{commit}") || {
    echo "docs-only: not a commit: ${1:-}" >&2
    exit 1
}
paths=$(git -c core.quotePath=false diff --name-only --no-renames "$base" HEAD) || exit 1

only=false
if [ -n "$paths" ]; then
    only=true
    while IFS= read -r path; do
        [ "$(document_kind "$path")" = document ] || only=false
    done <<< "$paths"
fi
echo "$only"
