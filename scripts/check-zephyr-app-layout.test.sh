#!/bin/sh
# Host test for check-zephyr-app-layout.sh using fixture trees.
set -u
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-zephyr-app-layout.sh
fx=$here/testdata/check-zephyr-app-layout
fails=0

# expect NAME ROOT EXIT-CODE PATTERN...
expect() {
    name=$1
    dir=$2
    code=$3
    shift 3
    out=$(sh "$chk" "$dir" 2>&1)
    rc=$?
    if [ "$rc" -ne "$code" ]; then
        echo "FAIL $name: exit $rc, want $code"
        fails=$((fails + 1))
    fi
    for p in "$@"; do
        if ! printf '%s\n' "$out" | grep -q -- "$p"; then
            echo "FAIL $name: no '$p' in:"
            echo "$out"
            fails=$((fails + 1))
        fi
    done
}

expect good "$fx/good" 0 '^ok app1$' '^skip boards: not an app'
expect bad "$fx/bad" 1 '^fail noconf: missing prj.conf' '^fail nosrc: missing src/' \
    '^fail emptysrc: src/ is empty' '^fail noreadme: missing README.md' \
    '^fail nowest: README.md has no west build' '^fail showcase: refers to MCUI_SHOWCASE_DIR'
# Apps without src/, in a tests/board tree as check-zephyr-apps.sh reads it.
tmp=$(mktemp -d) || exit 1
trap 'rm -rf "$tmp"' EXIT
board=$tmp/tests/board

# app NAME [CMAKE-TEXT]: an app with every file but src/.
app() {
    mkdir -p "$board/$1"
    printf '%s\n' "${2:-project($1)}" >"$board/$1/CMakeLists.txt"
    : >"$board/$1/prj.conf"
    echo 'west build -b native_sim' >"$board/$1/README.md"
}

app owner
mkdir "$board/owner/src"
: >"$board/owner/src/main.c"
app borrower 'target_sources(app PRIVATE ../owner/src/main.c)'
app dirshare 'set(SHARED ${CMAKE_CURRENT_SOURCE_DIR}/../owner/src)'
mkdir -p "$board/soc/vendor/chip"
: >"$board/soc/CMakeLists.txt"
: >"$board/soc/vendor/chip/soc.yml"
expect shared "$board" 0 '^ok borrower$' '^ok dirshare$' '^ok owner$' \
    '^skip soc: not an app (SoC root)$'

app nosource
app gone 'target_sources(app PRIVATE ../owner/src/absent.c)'
app commented '# target_sources(app PRIVATE ../owner/src/main.c)'
app marked 'target_sources(app PRIVATE ../owner/src/main.c)'
echo 'set(X $ENV{MCUI_SHOWCASE_DIR})' >>"$board/marked/CMakeLists.txt"
expect notshared "$board" 1 '^fail nosource: missing src/$' '^fail gone: missing src/$' \
    '^fail commented: missing src/$' '^ok borrower$' \
    '^fail marked: refers to MCUI_SHOWCASE_DIR$'
sh "$chk" /nonexistent/dir >/dev/null 2>&1
if [ $? -ne 2 ]; then
    echo "FAIL missing root: want exit 2"
    fails=$((fails + 1))
fi
[ "$fails" -eq 0 ] && echo "all passed"
[ "$fails" -eq 0 ]
