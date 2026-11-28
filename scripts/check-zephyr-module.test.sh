#!/bin/sh
# Self-test of check-zephyr-module.sh: the real module passes, broken copies
# written under $TMPDIR fail. Never runs west.
set -u
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/.." && pwd)
chk=$here/check-zephyr-module.sh
tmp=$(mktemp -d "${TMPDIR:-.}/zmodtest.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
rc=0
bad() { echo "FAIL: $*" >&2; rc=1; }

# fresh NAME: a copy of the module under test with the paths it names
fresh() {
    d=$tmp/$1
    mkdir -p "$d/zephyr" "$d/crates/composition-ffi/include" "$d/backends/twoplane"
    cp "$repo"/zephyr/module.yml "$repo"/zephyr/CMakeLists.txt "$repo"/zephyr/Kconfig "$d/zephyr/"
    : >"$d/crates/composition-ffi/include/composition_engine.h"
    : >"$d/backends/twoplane/ce_twoplane.c"
    mkdir -p "$d/crates/composition-ffi-staticlib" "$d/docs"
    : >"$d/docs/m3-05-zephyr-module-design.md"
}
# expect NAME WANT_RC
expect() {
    out=$(sh "$chk" --no-build "$tmp/$1" 2>&1)
    got=$?
    [ "$got" -eq "$2" ] || bad "$1: exit $got, wanted $2: $out"
}

out=$(sh "$chk" --no-build 2>&1) || bad "real module fails: $out"
case $out in
*"zephyr build: not run (--no-build)"*) ;;
*) bad "no 'not run' line: $out" ;;
esac

fresh good
expect good 0

fresh nomod
rm "$tmp/nomod/zephyr/Kconfig"
expect nomod 1

fresh badyaml
printf 'name: [unclosed\nbuild: {\n' >"$tmp/badyaml/zephyr/module.yml"
expect badyaml 1

fresh badpath
sed 's#zephyr/Kconfig#zephyr/Missing#' "$repo/zephyr/module.yml" >"$tmp/badpath/zephyr/module.yml"
expect badpath 1

fresh badsrc
sed 's#backends/twoplane/ce_twoplane.c#backends/twoplane/nope.c#' "$repo/zephyr/CMakeLists.txt" >"$tmp/badsrc/zephyr/CMakeLists.txt"
expect badsrc 1

fresh badcmake
printf 'if(CONFIG_X)\nset(A\n' >"$tmp/badcmake/zephyr/CMakeLists.txt"
expect badcmake 1

fresh showcase
echo '# uses the showcase tree' >>"$tmp/showcase/zephyr/Kconfig"
expect showcase 1

fresh extra
: >"$tmp/extra/zephyr/stray.c"
expect extra 1

[ "$rc" -eq 0 ] && echo PASS
exit "$rc"
