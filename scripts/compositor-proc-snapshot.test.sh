#!/bin/sh
# Self-test for compositor-proc-snapshot.sh against fake /proc and /etc trees.
set -u
here=$(cd "$(dirname "$0")" && pwd)
S=$here/compositor-proc-snapshot.sh
FX=$here/compositor-proc-snapshot-fixtures
T=$(mktemp -d "${TMPDIR:-.}/cps.XXXXXX") || exit 1
trap 'rm -rf "$T"' EXIT
fail() { echo "FAIL: $*" >&2; exit 1; }
snap() { r=$1; shift; COMPOSITOR_SNAPSHOT_ROOT=$FX/$r sh "$S" "$@"; }

snap a >"$T/a" || fail "snapshot a"
snap b >"$T/b" || fail "snapshot b"
grep -qx 'process weston' "$T/a" || fail "weston process"
grep -qx 'process Xorg' "$T/a" || fail "Xorg process"
grep -qx 'process init' "$T/a" && fail "unrelated process listed"
grep -qx 'initd weston executable start-link' "$T/a" || fail "initd state"
grep -qx 'initd sway absent' "$T/a" || fail "initd absent"
grep -qx 'dri-holder card weston' "$T/a" || fail "card holder"
grep -qx 'dri-holder render weston' "$T/a" || fail "render holder"
grep -qx 'dri-holder card Xorg' "$T/a" || fail "second card holder"
grep -q '[0-9]\{3\}\|/' "$T/a" && fail "pid or path leaked"
LC_ALL=C sort -c "$T/a" || fail "not sorted"

# equal
out=$(sh "$S" --compare "$T/a" "$T/b"); rc=$?
[ $rc -eq 0 ] && [ "$out" = SAME ] || fail "equal pair rc=$rc"

# differing: weston gone, other holder, initd link lost, extra name
snap c --name mycomp >"$T/c" || fail "snapshot c"
grep -qx 'process mycomp' "$T/c" || fail "--name process"
grep -qx 'process none' "$T/c" && fail "none with mycomp"
grep -qx 'dri-holder render foot' "$T/c" || fail "foot holder"
grep -qx 'dri-holder card mycomp' "$T/c" || fail "mycomp holder"
grep -qx 'initd weston not-executable no-start-link' "$T/c" || fail "initd no-link"
sh "$S" --compare "$T/a" "$T/c" >"$T/out"; rc=$?
[ $rc -eq 1 ] || fail "differing pair rc=$rc"
grep -q '^-dri-holder card weston' "$T/out" || fail "diff lacks holder"
# without --name, mycomp is not seen
snap c >"$T/c0"; grep -qx 'process mycomp' "$T/c0" && fail "unnamed process listed"

# DRM-holder-only difference
cp -R "$FX/a" "$T/ra"
mkdir -p "$T/ra/proc/300/fd"; echo foot >"$T/ra/proc/300/comm"
ln -s /dev/dri/renderD129 "$T/ra/proc/300/fd/3"
COMPOSITOR_SNAPSHOT_ROOT=$T/ra sh "$S" >"$T/h"
sh "$S" --compare "$T/a" "$T/h" >/dev/null; [ $? -eq 1 ] || fail "new holder passed"
grep -qx 'process none' "$T/h" && fail "unexpected none"

# no compositor, no holder
mkdir -p "$T/e/proc/1"; echo init >"$T/e/proc/1/comm"
COMPOSITOR_SNAPSHOT_ROOT=$T/e sh "$S" >"$T/e.out"
grep -qx 'process none' "$T/e.out" && grep -qx 'dri-holder none' "$T/e.out" || fail "empty state"
# missing /proc
COMPOSITOR_SNAPSHOT_ROOT=$T/nope sh "$S" >"$T/n.out" || fail "missing root fails"
grep -qx 'proc unavailable' "$T/n.out" || fail "unavailable"

# usage errors
sh "$S" --bogus >/dev/null 2>&1; [ $? -eq 2 ] || fail "usage rc"
sh "$S" --name 'a b' >/dev/null 2>&1; [ $? -eq 2 ] || fail "bad name rc"
echo PASS
