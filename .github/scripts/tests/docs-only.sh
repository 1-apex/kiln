#!/usr/bin/env bash
set -u

scripts=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

mkdir "$tmp/repo"
cd "$tmp/repo" || exit 1
git init -q .
git config user.email test@example.invalid
git config user.name test
git config commit.gpgsign false
git config core.autocrlf false
git commit -q --allow-empty -m base
base=$(git rev-parse HEAD)

# check <case> <scripts folder> <want> <path>...: one commit with those paths on top of the base.
check() {
    local case=$1 folder=$2 want=$3 path got code
    shift 3
    git checkout -q --detach "$base"
    for path in "$@"; do
        mkdir -p "$(dirname "$path")"
        echo x > "$path"
        git add "$path"
    done
    git commit -q -m "$case"
    got=$(bash "$folder/docs-only.sh" "$base" 2>&1)
    code=$?
    if [ "$code" = 0 ] && [ "$got" = "$want" ]; then
        echo "ok docs-only $case"
    else
        echo "FAIL docs-only $case: got [${got//$'\n'/; }] exit $code, want [$want] exit 0"
    fi
}

check 1 "$scripts" true docs/a.md
check 2 "$scripts" true README.md
check 3 "$scripts" false docs/a.md crates/cli/src/main.rs
check 4 "$scripts" false crates/core/kit/skills/ghost/SKILL.md

mkdir "$tmp/listed"
cp "$scripts/docs-only.sh" "$scripts/documents.sh" "$tmp/listed/"
echo "READ_BY_CRATES='docs/x.md crates/core'" >> "$tmp/listed/documents.sh"
check 5 "$tmp/listed" false docs/x.md
