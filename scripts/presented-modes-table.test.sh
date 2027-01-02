#!/bin/sh
# Self-test for presented-modes-table.py. The logs written here are SYNTHETIC,
# NOT BOARD RESULTS: every number is invented and the expected values were
# worked out by hand.
set -u
cd "$(dirname "$0")" || exit 2
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
tmp=$(mktemp -d "${TMPDIR:-.}/pmt.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
run() { python3 -I presented-modes-table.py "$@"; }
has() { if grep -qxF -- "$2" "$1"; then ok "$3"; else bad "$3"; fi; }

# log FILE MODE OVERLAY BLEND DROPPED; MODE - : no mode=, OVERLAY - : no
# overlay=. Period 10000 us. Flips at 100000, 110000, 130000, 140000 us; the
# commits start 1000 us after the previous flip and take BLEND + 500 us; the
# third also takes 10000 us more. A sixth argument is added to every flip
# sequence difference.
log() {
	f=
	[ "$2" = - ] || f=" mode=$2 path=$2"
	o=
	[ "$3" = - ] || o=" overlay=$3"
	{
		echo '# SYNTHETIC test log, not a board result'
		echo 'output index=0 id=1 connector=X-1 width=800 height=600 refresh_mhz=100000 mode=800x600 vrefresh=100 clock_khz=40000 selected=yes'
		echo "step label=rotate frames=4 expect=\"bars\"$o"
		sub=0
		last=90000
		for flip in 100000 110000 130000 140000; do
			sub=$((sub + 1))
			commit=$(($4 + 500))
			[ "$sub" = 3 ] && commit=$((commit + 10000))
			echo "compose submission=$sub destination=0 destination_buffer=1 blended=1 pixels=4 blend_us=$4 result=ok$f"
			echo "frame_times step=rotate submission=$sub commit_start_ns=$(((last + 1000) * 1000)) commit_us=$commit flip_clock=monotonic flip_ns=$((flip * 1000)) flip_sequence=$((flip / 10000 + sub * ${6:-0})) latency_us=-"
			last=$flip
		done
		echo "rotate_result frames=4 presented=4 dropped=$5 missed_vblanks=0"
	} >"$1"
}

d=$tmp/raw
mkdir "$d"
log "$d/opinplace-run1.log" - - 8000 0
log "$d/opinplace-run2.log" in-place opaque 9000 1
log "$d/opinplace-run3.log" in-place - 12000 2
log "$d/opdirect-run1.log" direct opaque 2000 0
log "$d/pmshadows1a76-run1.log" shadow-s1 premultiplied 3000 0
echo junk >"$d/bench-perf1.log"
run --refresh-us 10000 "$d" >"$tmp/good" || bad "exit"
has "$tmp/good" "A CPU blend is not hardware composition and never counts toward M1, M2 or M3." "note"
has "$tmp/good" "## No tag" "untagged section"
has "$tmp/good" "## Tag a76" "tagged section"
# Miss per steady frame: 1000 + BLEND + 500 (+10000 for the third) - 10000:
# -500, 9500, -500 for 8000; 500, 10500, 500 for 9000; 3500, 13500, 3500.
has "$tmp/good" "| opinplace | 3 | 9 | 9.000 (8.000 to 12.000) | 0.500 (0.500 to 0.500) | 9.000 (9.000 to 9.000) | 1: 6, 2: 3 | 3 (above 1) | 1: 6, 2: 3 | 0: 9 | 3 | 3.500 / 13.500 |" "in place row"
has "$tmp/good" "| opdirect | 1 | 3 | 2.000 (2.000 to 2.000) | 0.500 (0.500 to 0.500) | 9.000 (9.000 to 9.000) | 1: 2, 2: 1 | 1 (above 1) | 1: 2, 2: 1 | 0: 3 | 0 | -6.500 / 3.500 |" "direct row, returned in time"
has "$tmp/good" "| pminplace | 0 | 0 | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a |" "missing set"
has "$tmp/good" "| opinplace | 3 | 9.000 (8.000 to 12.000) | 0.500 (0.500 to 0.500) | 9.000 (9.000 to 9.000) |" "submission 1"
has "$tmp/good" "| pmshadows1 | 1 | 3.000 (3.000 to 3.000) | 0.500 (0.500 to 0.500) | 9.000 (9.000 to 9.000) |" "tagged submission 1"

# A sequence that counts one too many per flip: the periods stay right.
mkdir "$tmp/off"
log "$tmp/off/opdirect-run1.log" direct - 2000 0 1
run --refresh-us 10000 "$tmp/off" >"$tmp/offset" || bad "offset exit"
has "$tmp/offset" "| opdirect | 1 | 3 | 2.000 (2.000 to 2.000) | 0.500 (0.500 to 0.500) | 9.000 (9.000 to 9.000) | 1: 2, 2: 1 | 1 (above 1) | 2: 2, 3: 1 | 1: 3 | 0 | -6.500 / 3.500 |" "sequence offset of 1"
# Flip to flip 10000, 20000 and 10000 us over 13333.4 us: 0.75, 1.50 and 0.75
# periods, rounded to the nearest.
run --refresh-us 13333.4 "$tmp/off" >"$tmp/offset" || bad "rounding exit"
if grep -qF -- "| 1: 3 | 0 (above 1) | 2: 2, 3: 1 | 1: 2, 2: 1 |" "$tmp/offset"; then ok "rounding below half"; else bad "rounding below half"; fi
# 13333 us: the middle quotient is just above 1.5.
run --refresh-us 13333 "$tmp/off" >"$tmp/offset" || bad "rounding exit"
if grep -qF -- "| 1: 2, 2: 1 | 1 (above 1) | 2: 2, 3: 1 | 1: 3 |" "$tmp/offset"; then ok "rounding above half"; else bad "rounding above half"; fi

# refused NAME TEXT: $tmp/x must give exit 1, TEXT on stderr, no stdout.
refused() {
	run --refresh-us 10000 "$tmp/x" >"$tmp/out" 2>"$tmp/err"
	got=$?
	if [ "$got" = 1 ] && [ ! -s "$tmp/out" ] && grep -qF -- "$2" "$tmp/err"; then
		ok "$1"
	else
		bad "$1 (exit $got)"
		cat "$tmp/err"
	fi
	rm -rf "$tmp/x"
}
one() { mkdir "$tmp/x" && log "$tmp/x/$1-run1.log" "$2" "$3" 2000 0; }
one opdirect in-place -; refused "set and mode differ" "needs mode=direct"
one opdirect - -; refused "no mode in a direct set" "needs mode=direct"
one pminplace in-place -; refused "set and overlay differ" "premultiplied overlay"
one opdirect direct premultiplied; refused "premultiplied in an opaque set" "opaque overlay"
one opdirect direct -; sed -i '/^rotate_result/d' "$tmp/x/opdirect-run1.log"; refused "cut log" "need exactly one"
one opdirect direct -; log "$tmp/x/opdirect-run2.log" direct - 2000 0
sed -i 's/height=600 /height=480 /' "$tmp/x/opdirect-run2.log"; refused "output modes differ" "output mode differs"
mkdir "$tmp/x"; refused "no log" "no <set>"

usage() {
	name=$1
	shift
	run "$@" >"$tmp/out" 2>/dev/null
	got=$?
	if [ "$got" = 2 ] && [ ! -s "$tmp/out" ]; then ok "$name"; else bad "$name (exit $got)"; fi
}
usage "no --refresh-us" "$d"
usage "refresh 0" --refresh-us 0 "$d"
usage "no directory" --refresh-us 10000
usage "missing directory" --refresh-us 10000 "$tmp/none"

[ "$fail" -eq 0 ] && echo "presented-modes-table.test.sh: all passed"
exit "$fail"
