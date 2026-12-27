#!/usr/bin/env bash
# ci-tested.sh: skip=true only for a tree on which all 11 checks passed in a pull request run.
set -u

scripts=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

mkdir "$tmp/bin"
# Stand-in gh: answers each endpoint from a file, already filtered; a missing file is an API error.
cat > "$tmp/bin/gh" <<'EOF'
#!/usr/bin/env bash
# An old gh does not know the flag for coloured logs; a new one refuses them without it.
flag=$([[ "$*" = *--allow-escape-sequences* ]] && echo yes)
[ "${GH_KIND:-}" = old ] && [ "$flag" ] && exit 1
[ "${GH_KIND:-}" = new ] && [[ "$2" = */logs ]] && [ ! "$flag" ] && exit 1
case "$2" in
*/git/commits/pushed0*) file=pushed ;;
*/git/commits/*) file=tested ;;
*/runs\?*) file=runs ;;
*/runs/*/jobs*) file=jobs ;;
*/logs) file=log ;;
*) exit 1 ;;
esac
cat "$API/$file"
EOF
chmod +x "$tmp/bin/gh"
export PATH="$tmp/bin:$PATH" API="$tmp/api"

tree=aaaa000000000000000000000000000000000000
other=bbbb000000000000000000000000000000000000
head=cccc000000000000000000000000000000000000
base=dddd000000000000000000000000000000000000
merge=eeee000000000000000000000000000000000000
names=("lint (windows-latest)" "lint (macos-latest)" "lint (ubuntu-latest)"
    "test (windows-latest)" "test (ubuntu-latest)"
    "test (macos-latest, 1/3)" "test (macos-latest, 2/3)" "test (macos-latest, 3/3)"
    "smoke (windows-latest)" "smoke (macos-latest)" "smoke (ubuntu-latest)")

# A fresh set of answers in which the pushed tree was tested and every check passed.
good() {
    rm -rf "$API"
    mkdir "$API"
    echo "$tree $base $head" > "$API/pushed"
    echo "$tree $base $head" > "$API/tested"
    echo "7 success" > "$API/runs"
    local i=0 name
    for name in "${names[@]}"; do i=$((i + 1)); echo "$i success $name"; done > "$API/jobs"
    echo "2026 [command]/usr/bin/git fetch --depth=1 origin +$merge:refs/remotes/pull/9/merge" > "$API/log"
}

# check <case> <true|false>: the answer the script gives, which it must give with exit code 0.
check() {
    : > "$tmp/output"
    GITHUB_REPOSITORY=o/r GITHUB_SHA=pushed0 GITHUB_OUTPUT="$tmp/output" \
        bash "$scripts/ci-tested.sh" > "$tmp/said" 2>&1
    local code=$? got
    got=$(cat "$tmp/output")
    if [ "$code" = 0 ] && [ "$got" = "skip=$2" ]; then
        echo "ok ci-tested $1"
    else
        echo "FAIL ci-tested $1: exit $code, got [$got], want [skip=$2]: $(tail -1 "$tmp/said")"
    fi
}

# one_check <case> <conclusion|absent>: one required check is not a success.
one_check() {
    local name
    for name in "lint (windows-latest)" "test (macos-latest, 3/3)" "smoke (windows-latest)"; do
        good
        if [ "$2" = absent ]; then
            grep -vF " $name" "$API/jobs" > "$API/jobs.new"
            mv "$API/jobs.new" "$API/jobs"
        else
            sed -i "s|success \(${name//\//\\/}\)\$|$2 \1|" "$API/jobs"
        fi
        check "$1: $name" false
    done
}

good; check "same tree, all passed" true
good; GH_KIND=old check "an old gh" true
good; GH_KIND=new check "a new gh" true
good; echo "$other $base $head" > "$API/tested"; check "different tree" false
good; printf '8 success\n7 cancelled\n' > "$API/runs"; check "an older cancelled run" true
for file in pushed tested runs jobs log; do
    good; rm "$API/$file"; check "API error: $file" false
done
one_check "failed" failure
one_check "missing" absent
one_check "skipped" skipped
one_check "cancelled" cancelled
good; : > "$API/runs"; check "no pull request run" false
good; printf '8 success\n7 failure\n' > "$API/runs"; check "runs disagree" false
good; printf '8 cancelled\n7 success\n' > "$API/runs"; check "newest run cancelled" false
good; printf '8 null\n7 success\n' > "$API/runs"; check "newest run not finished" false
good; echo "$tree $base" > "$API/pushed"; check "not a merge commit" false
good; echo "$tree $base $other" > "$API/tested"; check "log names another head's merge" false
good; echo "no fetch line" > "$API/log"; check "log without the tested commit" false
good; printf '#!/usr/bin/env bash\nsleep 30\n' > "$tmp/bin/slow"
mv "$tmp/bin/gh" "$tmp/bin/gh.real"; mv "$tmp/bin/slow" "$tmp/bin/gh"; chmod +x "$tmp/bin/gh"
KILN_API_TIMEOUT=1 check "timeout" false
mv "$tmp/bin/gh.real" "$tmp/bin/gh"

# The workflow: the lookup names the same 11 checks, and no step of a Linux or Windows job escapes it.
ci="$scripts/../workflows/ci.yml"
ungated=$(awk '
    function flush() { if (step != "" && seen && !gated) print job ": " step; step = "" }
    /^  [a-z-]+:$/ { flush(); job = $1; seen = 0 }
    /^      - / { flush(); step = $0; gated = 0 }
    /id: tested$/ { seen = 1; gated = 1 }
    /^        if: .*steps\.tested\.outputs\.skip != .true./ { gated = 1 }
    END { flush() }' "$ci")
if [ -z "$ungated" ] && [ "$(grep -c 'id: tested$' "$ci")" = 4 ] &&
    grep -q "if: .*needs\.test-windows\.outputs\.tested != 'true'" "$ci"; then
    echo "ok ci-tested every step is gated"
else
    echo "FAIL ci-tested every step is gated: ${ungated:-lookup steps or the smoke-windows condition missing}"
fi
missing=
for name in "${names[@]}"; do
    grep -qF "\"$name\"" "$scripts/ci-tested.sh" || missing="$missing [$name]"
done
if [ -z "$missing" ]; then echo "ok ci-tested 11 names"; else echo "FAIL ci-tested 11 names:$missing"; fi
