#!/usr/bin/env bash
# Builds are ephemeral: lanes and bundles on the build machine, target folders on the CI runners.
set -u

scripts=$(cd "$(dirname "$0")/.." && pwd)
root=$(cd "$scripts/../.." && pwd)
# Not under /tmp, which a run in a slot replaces with its own.
mkdir -p "$root/target"
tmp=$(mktemp -d "$root/target/ephemeral.XXXXXX")
holder=
cleanup() {
    [ -z "$holder" ] || kill "$holder" 2> /dev/null
    wait 2> /dev/null
    rm -rf "$tmp"
}
trap cleanup EXIT

export KILN_CHECK_SETTINGS="$tmp/check.env" KILN_POLL=1
unset KILN_BUILD_HOST KILN_BUILD_SLOTS KILN_BUILD_RUNNERS KILN_PC_RUNNERS KILN_CARGO RUSTC_WRAPPER SCCACHE_DIR SCCACHE_CACHE_SIZE
: > "$KILN_CHECK_SETTINGS"

result() {
    local case=$1 got=$2 want=$3
    if [ "$got" = "$want" ]; then
        echo "ok ephemeral $case"
    else
        echo "FAIL ephemeral $case: got [${got//$'\n'/; }], want [${want//$'\n'/; }]"
    fi
}

there() {
    if [ -e "$1" ]; then echo kept; else echo gone; fi
}

# The CI runners' side, on any machine.
cat > "$tmp/sccache" <<'EOF'
#!/usr/bin/env bash
printf 'Compile requests executed %6s\nCache errors %18s\n' "${COMPILED:-5}" "${ERRORS:-0}"
exit "${STATS:-0}"
EOF
chmod +x "$tmp/sccache"
mkdir -p "$tmp/.cache"

# drop <RUSTC_WRAPPER> <code of --show-stats> [<compiles> <errors>]: what is left of a job's two
# target folders, when the job started with 3 compiles and no error.
drop() {
    rm -rf "$tmp/job"
    mkdir -p "$tmp/job/target" "$tmp/job/spike/target"
    (cd "$tmp/job" && RUSTC_WRAPPER=$1 STATS=$2 COMPILED=${3:-5} ERRORS=${4:-0} KILN_SCCACHE_BEFORE='3 0' \
        bash "$scripts/ci-drop-target.sh" "${@:5}") > "$tmp/out" 2>&1
    echo "exit=$? $(there "$tmp/job/target") $(there "$tmp/job/spike/target") warned=$(grep -c '^::warning::' "$tmp/out")"
}

# use <runner's sccache> <code of --show-stats>: the variables a job's later steps get.
use() {
    : > "$tmp/env"
    HOME=$tmp KILN_CI_SCCACHE=$1 STATS=$2 GITHUB_ENV="$tmp/env" bash "$scripts/ci-use-sccache.sh" > "$tmp/out" 2>&1
    echo "exit=$? vars=$(grep -c . "$tmp/env") said=$(grep -c 'no working shared compile cache' "$tmp/out")"
}

if [ "$(uname -s)" = Linux ]; then
    result "ci use no server" "$(use "$tmp/sccache" 0)" "exit=0 vars=0 said=1"
    : > "$tmp/.cache/sccache.sock"
    result "ci use cache" "$(use "$tmp/sccache" 0), $(grep -cx -e "RUSTC_WRAPPER=$tmp/sccache" -e 'KILN_SCCACHE_BEFORE=5 0' "$tmp/env")" \
        "exit=0 vars=8 said=0, 2"
    result "ci use dead cache" "$(use "$tmp/sccache" 1)" "exit=0 vars=0 said=1"
    result "ci use absent" "$(use "$tmp/absent" 0)" "exit=0 vars=0 said=1"
fi

result "ci no cache" "$(drop '' 0)" "exit=0 kept kept warned=1"
result "ci dead cache" "$(drop "$tmp/sccache" 1)" "exit=0 kept kept warned=1"
result "ci other wrapper" "$(drop true 0)" "exit=0 kept kept warned=1"
result "ci no compile" "$(drop "$tmp/sccache" 0 3 0)" "exit=0 kept kept warned=1"
result "ci cache errors" "$(drop "$tmp/sccache" 0 9 1)" "exit=0 kept kept warned=1"
result "ci working cache" "$(drop "$tmp/sccache" 0)" "exit=0 gone gone warned=0"
package=$tmp/package-target
fill() {
    mkdir -p "$package/release" "$package/.hidden"
    touch "$package/.rustc_info.json" "$package/release/kiln"
}
held() {
    echo "$(there "$package") $(ls -A "$package" | wc -l | tr -d ' ') named=$(grep -c "$package" "$tmp/out")"
}
fill
result "ci package folder, no compile" "$(drop "$tmp/sccache" 0 3 0 "$package"), $(held)" \
    "exit=0 kept kept warned=1, kept 3 named=1"
result "ci package folder, working cache" "$(drop "$tmp/sccache" 0 5 0 "$package"), $(held)" \
    "exit=0 gone gone warned=0, kept 0 named=1"

fill
mkdir -p "$tmp/norm"
cat > "$tmp/norm/rm" <<'EOF'
#!/bin/sh
case "$*" in *package-target*) exit 1 ;; esac
exec /bin/rm "$@"
EOF
chmod +x "$tmp/norm/rm"
result "ci package folder, contents remain" "$(PATH="$tmp/norm:$PATH" drop "$tmp/sccache" 0 5 0 "$package"), $(held), $(grep -c "^::warning::.*$package" "$tmp/out")" \
    "exit=0 gone gone warned=1, kept 3 named=1, 1"

mkdir -p "$tmp/stand" "$tmp/other" "$tmp/home" "$tmp/guard"
for name in find rm; do
    printf '#!/bin/sh\necho "$*" >> "%s"\n' "$tmp/$name.calls" > "$tmp/stand/$name"
    chmod +x "$tmp/stand/$name"
done
refused() {
    local found
    found=$(PATH="$tmp/stand:$PATH" bash -c 'command -v find; command -v rm')
    if [ "$found" != "$tmp/stand/find"$'\n'"$tmp/stand/rm" ]; then
        echo "stand-ins are not first on PATH"
        return
    fi
    : > "$tmp/find.calls"
    : > "$tmp/rm.calls"
    (cd "$tmp/guard" && PATH="$tmp/stand:$PATH" HOME="$tmp/home" RUSTC_WRAPPER="$tmp/sccache" STATS=0 COMPILED=5 ERRORS=0 \
        KILN_SCCACHE_BEFORE='3 0' bash "$scripts/ci-drop-target.sh" "$@") > "$tmp/out" 2>&1
    echo "exit=$? find=$(grep -c . "$tmp/find.calls") rm=[$(cat "$tmp/rm.calls")] warned=$(grep -c '^::warning::' "$tmp/out")"
}
result "ci other folders refused" "$(refused "$tmp/other" "$tmp/home")" \
    "exit=0 find=0 rm=[-rf target spike/target] warned=2"
result "ci roots refused" "$(refused / // C:/ "$tmp/home" "$tmp/absent" '')" \
    "exit=0 find=0 rm=[-rf target spike/target] warned=6"

# The build machine's side, on this machine: Linux only.
why=
if ! command -v flock > /dev/null; then
    why="no flock"
elif ! unshare --user --map-current-user --mount --keep-caps --pid --fork --kill-child --mount-proc true 2> /dev/null; then
    why="unshare fails"
fi
if [ -n "$why" ]; then
    for name in green no-sccache sccache red red-without-test stale empty-name low-space bless; do
        if [ "${KILN_NO_SKIP:-}" = 1 ]; then
            echo "FAIL ephemeral $name: $why"
        else
            echo "ok ephemeral $name (skipped: $why)"
        fi
    done
    exit 0
fi

fake=$tmp/home
D=$fake/kiln-remote
mkdir -p "$D/bin" "$D/incoming" "$D/lanes" "$D/locks" "$D/cargo-home" "$D/sccache" "$D/src" "$tmp/bin"
echo kept > "$D/cargo-home/crate"
echo kept > "$D/sccache/object"
printf 'D=$HOME/kiln-remote\nexport PATH=$D/bin:$PATH CARGO_HOME=$D/cargo-home\n' > "$D/env.sh"
# The connection programs, run here with a home of their own.
cat > "$tmp/bin/ssh" <<'EOF'
#!/usr/bin/env bash
while [ "$1" = -o ]; do shift 2; done
shift
cd "$FAKE" && HOME=$FAKE exec bash -c "$*"
EOF
cat > "$tmp/bin/scp" <<'EOF'
#!/usr/bin/env bash
to=${!#}
from=${*: -2:1}
echo "$to" >> "$FAKE/uploads"
cp "$from" "$FAKE/${to#*:}"
EOF
# The bless run's cargo: rewrites the one baseline.
printf '#!/usr/bin/env bash\necho new > crates/app/e2e/linux/cards.png\n' > "$D/bin/cargo"
chmod +x "$tmp/bin/ssh" "$tmp/bin/scp" "$D/bin/cargo"
box="box-$$"
export PATH="$tmp/bin:$PATH" FAKE="$fake" KILN_BUILD_HOST="$box"

repo=$tmp/repo
git init -q "$repo"
cd "$repo" || exit 1
git config user.name test
git config user.email test@example.invalid
mkdir -p .github/scripts crates/app/e2e/linux
echo old > crates/app/e2e/linux/cards.png
echo '/target/' > .gitignore
# Stand-in steps.sh: builds something; "test..." writes a test log, "...fail" is red.
cat > .github/scripts/steps.sh <<'EOF'
mkdir -p target/check target/debug target/e2e/out
echo "wrapper=${RUSTC_WRAPPER:-} dir=${SCCACHE_DIR:-} size=${SCCACHE_CACHE_SIZE:-}"
echo built > target/debug/big
echo shot > target/e2e/out/cards.png
echo log > target/check/fmt.log
if [[ $2 == test* ]]; then
    printf '%s\n' '        FAIL [   1.000s] kiln-app e2e::cards::shows' \
        '    cards: 42 pixels differ from e2e/linux/cards.png' \
        '     Summary [  10.000s] 1 test run: 0 passed, 1 failed, 0 skipped' > target/check/test.log
fi
[[ $2 != *fail ]]
EOF
git add . && git commit -qm base
git update-ref refs/remotes/origin/main HEAD
L=$D/lanes/repo

# remote <step>: sets code.
remote() {
    code=0
    timeout 120 bash "$scripts/remote.sh" kiln-core "$1" > "$tmp/out" 2>&1 || code=$?
}

bundles() {
    find "$D/incoming" -name '*.bundle' | wc -l | tr -d ' '
}

shared() {
    echo "$(there "$D/cargo-home/crate") $(there "$D/sccache/object")"
}

logs=$repo/target/build-machine
remote test
result green "$code, lane $(there "$L"), bundles $(bundles), log $(there "$logs/check/test.log"), shared $(shared)" \
    "0, lane gone, bundles 0, log kept, shared kept kept"

result no-sccache "$(grep -c 'no sccache on the build machine' "$tmp/out"), $(grep '^wrapper=' "$tmp/out")" \
    "1, wrapper= dir= size="
binary=$fake/.local/opt/sccache-0.23.0/bin/sccache
mkdir -p "${binary%/*}"
printf '#!/usr/bin/env bash\n' > "$binary"
chmod +x "$binary"
remote test
result sccache "$code, $(grep -c 'no sccache' "$tmp/out"), $(grep '^wrapper=' "$tmp/out")" \
    "0, 0, wrapper=$binary dir=$fake/.cache/sccache-kiln size=20G"
rm "$binary"

rm -rf "$logs"
remote test-fail
result red "$code, target $(there "$L/src/target/debug") $(there "$L/src/target/e2e"), test.log $(there "$L/src/target/check/test.log"), source $(there "$L/src/.git"), home $(there "$L/home") $(there "$L/privtmp"), bundles $(bundles), back $(there "$logs/check/test.log") $(there "$logs/e2e/out/cards.png"), shared $(shared)" \
    "1, target gone gone, test.log kept, source kept, home gone gone, bundles 0, back kept kept, shared kept kept"

# bless.sh works from what the red run left, and its success deletes the lane.
code=0
timeout 120 bash "$scripts/bless.sh" > "$tmp/out" 2>&1 || code=$?
result bless "$code, image $(cat crates/app/e2e/linux/cards.png), lane $(there "$L")" "0, image new, lane gone"
git checkout -q -- crates

remote fmt-fail
result red-without-test "$code, target $(there "$L/src/target/debug"), source $(there "$L/src/.git"), log $(there "$L/src/target/check/fmt.log")" \
    "1, target gone, source gone, log kept"
rm -rf "$L"

# Lanes and bundles older than a day go, unless a process holds the lane's lock.
for lane in old fresh held 'odd name' .hidden; do mkdir -p "$D/lanes/$lane/src"; done
mkdir -p "$D/beside" "$tmp/outside"
echo mine > "$tmp/outside/file"
ln -s "$tmp/outside" "$D/lanes/link"
for name in old-1-2 fresh-1-2 held-1-2; do : > "$D/incoming/$name.bundle"; done
: > "$D/incoming/old.txt"
touch -d '25 hours ago' "$D/lanes/old" "$D/lanes/held" "$D/lanes/odd name" "$D/lanes/.hidden" "$D/beside" "$tmp/outside" \
    "$D/incoming/old-1-2.bundle" "$D/incoming/held-1-2.bundle" "$D/incoming/old.txt"
touch -h -d '25 hours ago' "$D/lanes/link"
touch -d '23 hours ago' "$D/lanes/fresh" "$D/incoming/fresh-1-2.bundle"
flock "$D/locks/lane-held.lock" sleep 100 &
holder=$!
while flock -n "$D/locks/lane-held.lock" true; do sleep 0.1; done
remote test
got=
for path in lanes/old lanes/fresh lanes/held "lanes/odd name" lanes/.hidden lanes/link beside incoming/old-1-2.bundle \
    incoming/fresh-1-2.bundle incoming/held-1-2.bundle incoming/old.txt; do
    got="$got$path $(there "$D/$path"), "
done
result stale "$code, ${got}outside $(there "$tmp/outside/file"), shared $(shared)" \
    "0, lanes/old gone, lanes/fresh kept, lanes/held kept, lanes/odd name kept, lanes/.hidden kept, lanes/link kept, beside kept, incoming/old-1-2.bundle gone, incoming/fresh-1-2.bundle kept, incoming/held-1-2.bundle kept, incoming/old.txt kept, outside kept, shared kept kept"
kill "$holder" 2> /dev/null
wait "$holder" 2> /dev/null
holder=

got=
for name in '' . .. ../beside 'odd name' 'a/b'; do
    HOME=$fake bash -c '. "$1/remote-slot.sh" && . "$1/remote-clean.sh" cleanup "$2" 0 green ""' \
        _ "$scripts" "$name" > "$tmp/out" 2>&1
    got="$got$? "
done
result empty-name "$got$(there "$D/lanes/fresh") $(there "$D/beside") $(there "$D/incoming")" "2 2 2 2 2 2 kept kept kept"

printf '#!/usr/bin/env bash\necho h\necho "d 0 0 %s 0 /"\n' $((5 * 1024 * 1024)) > "$D/bin/df"
chmod +x "$D/bin/df"
: > "$fake/uploads"
code=0
timeout 120 bash "$scripts/check.sh" -p kiln-core --steps fmt --on build > "$tmp/out" 2>&1 || code=$?
result low-space "$code, said $(grep -c 'too little free space: 5 GB free, a build needs 20 GB' "$tmp/out"), $(grep -c 'no Linux machine' "$tmp/out"), uploads $(wc -l < "$fake/uploads" | tr -d ' '), lane $(there "$L")" \
    "1, said 1, 0, uploads 0, lane gone"
