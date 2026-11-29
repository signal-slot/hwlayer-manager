#!/bin/sh
# Self-test of check-am62p-vsync-window.sh.
here=$(cd "$(dirname "$0")" && pwd)
run() { sh "$here/check-am62p-vsync-window.sh" "$@"; }
d=$(mktemp -d "${TMPDIR:-/tmp}/vsyncwin.XXXXXX") || exit 1
trap 'rm -rf "$d"' EXIT
fail=0
ck() { # name want-rc want-substring args...
	name=$1 rc=$2 sub=$3
	shift 3
	out=$(run "$@" 2>/dev/null)
	got=$?
	if [ "$got" = "$rc" ] && case $out in *"$sub"*) true ;; *) false ;; esac; then
		echo "ok   $name"
	else
		echo "FAIL $name (rc $got): $out"
		fail=1
	fi
}
mk() { printf 'SCENE 1 x\nRESULT PASS (8 scenes, vsyncs %s)\n' "$2" >"$d/$1"; }
mk in60 2415
mk out60 61
mk r75 3010
printf 'SCENE 1 x\n' >"$d/none"

ck inside-60 0 "n=2415 expected=2400-2440 refresh_hz=60 verdict=inside (proposal" --console "$d/in60" --refresh-hz 60
ck outside-60 0 "verdict=outside" --console "$d/out60" --refresh-hz 60
ck scaled-75 0 "expected=3000-3050 refresh_hz=75 verdict=inside" --console "$d/r75" --refresh-hz 75
ck no-result 2 "" --console "$d/none" --refresh-hz 60
ck bad-args 2 "" --console "$d/in60" --refresh-hz abc
exit $fail
