#!/bin/sh
# Check that the AM62P board test's CONFIG_MAIN_STACK_SIZE covers the measured
# stack use of the engine's C API (scripts/measure-ffi-stack-armv7r.sh).
# Report only: changes no configuration.
#
# Usage: check-am62p-main-stack.sh [--figures FILE] [--conf FILE]
#   --figures FILE  read the STACK lines from FILE instead of running the
#                   measurement script
#   --conf FILE     prj.conf to read (default tests/board/am62p_r5f/prj.conf)
#
# Output: "MAIN-STACK size=<n> (<source>) largest=<n> margin=<n> ..." and
#   PASS | WARN: not bounded | FAIL, or "MAIN-STACK SKIP: <reason>".
# Exit: 0 on PASS, WARN and SKIP; 1 on FAIL or a usage/input error.
# The largest figure is the larger of every frame and every numeric depth. A
# depth that is not bounded (indirect calls, runtime helpers) is unknown, so a
# size that covers the known figures is only WARN.
# Zephyr's default CONFIG_MAIN_STACK_SIZE is 1024 bytes, used when prj.conf
# leaves it unset.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
conf=$root/tests/board/am62p_r5f/prj.conf
figures=
while [ $# -gt 0 ]; do
	[ $# -ge 2 ] || { echo "usage: $0 [--figures FILE] [--conf FILE]" >&2; exit 1; }
	case $1 in
	--figures) figures=$2 ;;
	--conf) conf=$2 ;;
	*) echo "usage: $0 [--figures FILE] [--conf FILE]" >&2; exit 1 ;;
	esac
	shift 2
done
[ -f "$conf" ] || { echo "MAIN-STACK FAIL: no such file: $conf" >&2; exit 1; }

size=$(sed -n 's/^[[:space:]]*CONFIG_MAIN_STACK_SIZE=\([0-9][0-9]*\).*/\1/p' "$conf" | tail -n 1)
src=prj.conf
if [ -z "$size" ]; then size=1024; src="Zephyr default, unset in prj.conf"; fi

if [ -n "$figures" ]; then
	[ -f "$figures" ] || { echo "MAIN-STACK FAIL: no such file: $figures" >&2; exit 1; }
	out=$(cat "$figures")
else
	out=$(sh "$root/scripts/measure-ffi-stack-armv7r.sh" 2>&1) || true
fi
if printf '%s\n' "$out" | grep -q '^STACK SKIP'; then
	echo "MAIN-STACK SKIP: $(printf '%s\n' "$out" | sed -n 's/^STACK SKIP: *//p' | head -n 1)"
	exit 0
fi

res=$(printf '%s\n' "$out" | awk -v size="$size" -v src="$src" '
/^STACK / && /frame=[0-9]+/ {
	n++
	match($0, /frame=[0-9]+/); f = substr($0, RSTART + 6, RLENGTH - 6) + 0
	if (f > big) { big = f; who = $2 }
	if (match($0, /depth=[0-9]+/)) {
		d = substr($0, RSTART + 6, RLENGTH - 6) + 0
		if (d > big) { big = d; who = $2 }
	} else unb++
}
END {
	if (!n) { print "MAIN-STACK FAIL: no STACK frame lines in the figures"; print "FAIL"; exit }
	printf "MAIN-STACK size=%d (%s) largest=%d (%s) margin=%d unbounded=%d\n", size, src, big, who, size - big, unb
	if (size < big) print "FAIL"
	else if (unb) print "WARN: not bounded"
	else print "PASS"
}')
printf '%s\n' "$res"
[ "$(printf '%s\n' "$res" | tail -n 1)" = FAIL ] && exit 1
exit 0
