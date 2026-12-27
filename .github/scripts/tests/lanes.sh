#!/usr/bin/env bash
# What a run does with its lane once it has ended, when another run got there first. Linux only.
set -u

scripts=$(cd "$(dirname "$0")/.." && pwd)
root=$(cd "$scripts/../.." && pwd)

result() {
    local case=$1 got=$2 want=$3
    if [ "$got" = "$want" ]; then
        echo "ok lanes $case"
    else
        echo "FAIL lanes $case: got [${got//$'\n'/; }], want [${want//$'\n'/; }]"
    fi
}

there() {
    if [ -e "$1" ]; then echo kept; else echo gone; fi
}

why=
if ! command -v flock > /dev/null; then
    why="no flock"
elif ! unshare --user --map-current-user --mount --keep-caps --pid --fork --kill-child --mount-proc true 2> /dev/null; then
    why="unshare fails"
fi
if [ -n "$why" ]; then
    for name in red-before-fetch red-before-clean still-running no-lane failed-fetch no-run-id bless-taken; do
        if [ "${KILN_NO_SKIP:-}" = 1 ]; then
            echo "FAIL lanes $name: $why"
        else
            echo "ok lanes $name (skipped: $why)"
        fi
    done
    exit 0
fi

# Not under /tmp, which a run in a slot replaces with its own.
mkdir -p "$root/target"
tmp=$(mktemp -d "$root/target/lanes.XXXXXX")
fake=$tmp/home
cleanup() {
    : > "$fake/release"
    rm -rf "$tmp"
}
trap cleanup EXIT

export KILN_CHECK_SETTINGS="$tmp/check.env" KILN_POLL=1
unset KILN_BUILD_SLOTS KILN_BUILD_RUNNERS KILN_PC_RUNNERS KILN_CARGO RUSTC_WRAPPER HOOK HOOK_AT

D=$fake/kiln-remote
mkdir -p "$D/bin" "$D/incoming" "$D/lanes" "$D/locks" "$tmp/bin"
: > "$KILN_CHECK_SETTINGS"
printf 'D=$HOME/kiln-remote\nexport PATH=$D/bin:$PATH\n' > "$D/env.sh"
# The connection programs, run here with a home of their own. HOOK runs ahead of connection number
# HOOK_AT of a run: 1 the sweep, 2 the run itself, 3 the fetch, 4 the clean-up.
cat > "$tmp/bin/ssh" <<'EOF'
#!/usr/bin/env bash
while [ "$1" = -o ]; do shift 2; done
shift
if [ -n "${HOOK_AT:-}" ]; then
    echo >> "$FAKE/calls"
    if [ "$(wc -l < "$FAKE/calls")" -eq "$HOOK_AT" ]; then
        export HOOK_AT=
        eval "$HOOK" < /dev/null
    fi
fi
cd "$FAKE" && HOME=$FAKE exec bash -c "$*"
EOF
cat > "$tmp/bin/scp" <<'EOF'
#!/usr/bin/env bash
to=${!#}
cp "${*: -2:1}" "$FAKE/${to#*:}"
EOF
# The bless run's cargo: rewrites the one baseline.
printf '#!/usr/bin/env bash\necho new > crates/app/e2e/linux/cards.png\n' > "$D/bin/cargo"
chmod +x "$tmp/bin/ssh" "$tmp/bin/scp" "$D/bin/cargo"
box="box-$$"
export PATH="$tmp/bin:$PATH" FAKE="$fake" SCRIPTS="$scripts" KILN_BUILD_HOST="$box"

repo=$tmp/repo
git init -q "$repo"
cd "$repo" || exit 1
git config user.name test
git config user.email test@example.invalid
mkdir -p .github/scripts crates/app/e2e/linux
echo old > crates/app/e2e/linux/cards.png
echo '/target/' > .gitignore
# Stand-in steps.sh: "...fail" is red; "...hold" stays half-way until released.
cat > .github/scripts/steps.sh <<'EOF'
mkdir -p target/check target/debug target/e2e/out
echo built > target/debug/big
echo shot > target/e2e/out/cards.png
printf '%s\n' '        FAIL [   1.000s] kiln-app e2e::cards::shows' \
    '    cards: 42 pixels differ from e2e/linux/cards.png' \
    '     Summary [  10.000s] 1 test run: 0 passed, 1 failed, 0 skipped' > target/check/test.log
if [[ $2 == *hold ]]; then
    : > "$FAKE/held"
    for ((n = 0; n < 600; n++)); do
        [ ! -e "$FAKE/release" ] || break
        sleep 0.1
    done
fi
[[ $2 != *fail ]]
EOF
git add . && git commit -qm base
git update-ref refs/remotes/origin/main HEAD
L=$D/lanes/repo
logs=$repo/target/build-machine

# fresh: no lane, and on this side the results of an earlier run.
fresh() {
    rm -rf "$L" "$logs" "$fake/calls" "$fake/held" "$fake/release" "$fake/b.code"
    mkdir -p "$logs"
    echo earlier > "$logs/previous"
}

# remote <step>: sets code.
remote() {
    code=0
    timeout 120 bash "$scripts/remote.sh" kiln-core "$1" > "$tmp/out" 2>&1 || code=$?
}

# hooked <connection> <hook> <step>: a run with something happening ahead of one of its connections.
hooked() {
    rm -f "$fake/calls"
    HOOK_AT=$1 HOOK=$2 remote "$3"
}

said() {
    grep -c "$1" "$tmp/out"
}

# A second run of the same worktree and commit, from start to red.
b_red='timeout 100 bash "$SCRIPTS/remote.sh" kiln-core test-fail > "$FAKE/b.out" 2>&1; echo $? > "$FAKE/b.code"'
for at in 3:red-before-fetch 4:red-before-clean; do
    fresh
    hooked "${at%:*}" "$b_red" test
    result "${at#*:}" "$code $(cat "$fake/b.code"), test.log $(there "$L/src/target/check/test.log"), source $(there "$L/src/.github"), refused $(($(said "is another run's") > 0))" \
        "0 1, test.log kept, source kept, refused 1"
done

# The second run is still running when the first fetches.
b_hold='{ timeout 100 bash "$SCRIPTS/remote.sh" kiln-core test-hold; echo $? > "$FAKE/b.code"; } > "$FAKE/b.out" 2>&1 &
for ((n = 0; n < 600; n++)); do [ ! -e "$FAKE/held" ] || break; sleep 0.1; done'
fresh
hooked 3 "$b_hold" test
got="$code, held $(said 'is held by another run'), earlier $(there "$logs/previous"), half $(there "$logs/check/test.log"), lane $(there "$L/src/target/check/test.log")"
: > "$fake/release"
for ((n = 0; n < 600; n++)); do
    [ ! -s "$fake/b.code" ] || break
    sleep 0.1
done
result still-running "$got, b $(cat "$fake/b.code")" "0, held 1, earlier kept, half gone, lane kept, b 0"

fresh
hooked 3 'rm -rf "$FAKE/kiln-remote/lanes/repo"' test
result no-lane "$code, earlier $(there "$logs/previous"), none $(said 'no lane repo'), reported $(said 'could not be copied back')" \
    "0, earlier kept, none 1, reported 1"

# A red run whose fetch failed keeps the images that were not copied.
fresh
hooked 3 'exit 1' test-fail
result failed-fetch "$code, earlier $(there "$logs/previous"), images $(there "$L/src/target/e2e/out/cards.png"), build $(there "$L/src/target/debug"), test.log $(there "$L/src/target/check/test.log")" \
    "1, earlier kept, images kept, build gone, test.log kept"

# A lane without a run id is an older script's: only the sweep takes it, a day later.
fresh
hooked 4 'rm -f "$FAKE/kiln-remote/lanes/repo/run-id"' test
got="$code, after the run $(there "$L/src")"
mv "$L" "$D/lanes/older"
touch -d '25 hours ago' "$D/lanes/older"
remote test
result no-run-id "$got, after a day $(there "$D/lanes/older")" "0, after the run kept, after a day gone"

# bless.sh, when another run took its lane before the images came back.
fresh
remote test-fail
rm -f "$fake/calls"
code=0
HOOK_AT=3 HOOK='echo other > "$FAKE/kiln-remote/lanes/repo/run-id"' \
    timeout 120 bash "$scripts/bless.sh" > "$tmp/out" 2>&1 || code=$?
result bless-taken "$code, image $(cat crates/app/e2e/linux/cards.png), lane $(there "$L"), refused $(($(said "is another run's") > 0))" \
    "4, image old, lane kept, refused 1"
