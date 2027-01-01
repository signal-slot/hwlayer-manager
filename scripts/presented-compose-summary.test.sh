#!/bin/sh
# Self-test for presented-compose-summary.py. The logs made here are synthetic
# (invented numbers, expected values worked out by hand); the live vkms log is a
# virtual device: no timing claim.
set -u
cd "$(dirname "$0")" || exit 2
LIVE=../docs/observed/vkms-precompose-frame-2026-12-30/rotate-with-records.log
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
tmp=$(mktemp -d "${TMPDIR:-.}/pcs.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
run() { python3 -I presented-compose-summary.py "$@"; }
has() { if grep -qxF -- "$2" "$1"; then ok "$3"; else bad "$3"; fi; }
# The lines of the table whose caption starts with $2.
section() {
	awk -v want="$2" '/^Table / { on = index($0, want) > 0 } on' "$1"
}
# exits WANT MESSAGE NAME ARGS...
exits() {
	want=$1 text=$2 name=$3
	shift 3
	run "$@" >"$tmp/out" 2>"$tmp/err"
	got=$?
	if [ "$got" = "$want" ] && [ ! -s "$tmp/out" ] &&
		grep -qF -- "$text" "$tmp/err"; then
		ok "$name"
	else
		bad "$name (exit $got)"
		cat "$tmp/err"
	fi
}

# log FILE DROPPED MISSED, frames on stdin: blend commit commit_to_flip seq
log() {
	{
		echo 'output index=0 id=1 connector=X-1 width=800 height=600 refresh_mhz=60000 mode=800x600 vrefresh=60 clock_khz=40000 selected=yes'
		sub=0
		while read -r blend commit flip seq; do
			sub=$((sub + 1))
			start=$((sub * 1000000000))
			if [ "$flip" = - ]; then ns=-; else ns=$((start + flip * 1000 + 999)); fi
			echo "compose submission=$sub destination=0 destination_buffer=1 blended=1 pixels=100 blend_us=$blend result=ok"
			echo "frame_times step=rotate submission=$sub commit_start_ns=$start commit_us=$commit flip_clock=monotonic flip_ns=$ns flip_sequence=$seq latency_us=-"
		done
		echo "rotate_result frames=5 presented=5 dropped=$2 missed_vblanks=$3"
	} >"$1"
}

log "$tmp/a.log" 0 2 <<EOF
90000 99000 150000 100
1000 1100 5000 102
2000 2300 17000 103
3000 3200 20000 105
4000 4500 51000 108
EOF
# The sequence number wraps between submissions 2 and 3; the last frame has no
# flip.
log "$tmp/b.log" 1 3 <<EOF
80000 88000 140000 4294967294
1500 1600 16667 4294967295
2500 2600 16668 1
3500 3900 33000 3
6000 6100 - -
EOF

run --refresh-us 16667 "$tmp/a.log" "$tmp/b.log" >"$tmp/good" || bad "composed exit"
has "$tmp/good" "NOTE: CPU blend, not hardware composition; never counts toward M1, M2 or M3." "note first"
has "$tmp/good" "| 1 | a.log | 5 | 5 | 5 | 4 |" "run row"
has "$tmp/good" "| 1 | 90000 | 99000 | 9000 | 150000 | n/a |" "submission 1 on its own line"
has "$tmp/good" "| 2 | 80000 | 88000 | 8000 | 140000 | n/a |" "submission 1 of run 2"
has "$tmp/good" "| 1 | blend_us | 4 | 0 | 2500 | 4000 | 1000 | 4000 |" "run 1 blend"
has "$tmp/good" "| 1 | commit_us | 4 | 0 | 2750 | 4500 | 1100 | 4500 |" "run 1 commit"
has "$tmp/good" "| 1 | commit_minus_blend_us | 4 | 0 | 250 | 500 | 100 | 500 |" "run 1 commit without blend"
has "$tmp/good" "| 1 | commit_to_flip_us | 4 | 0 | 18500 | 51000 | 5000 | 51000 |" "run 1 commit to flip"
has "$tmp/good" "| 1 | flip_seq_diff | 4 | 0 | 2 | 3 | 1 | 3 |" "run 1 sequence difference"
has "$tmp/good" "| 2 | blend_us | 4 | 0 | 3000 | 6000 | 1500 | 6000 |" "run 2 blend"
has "$tmp/good" "| 2 | commit_us | 4 | 0 | 3250 | 6100 | 1600 | 6100 |" "run 2 commit"
has "$tmp/good" "| 2 | commit_minus_blend_us | 4 | 0 | 100 | 400 | 100 | 400 |" "run 2 commit without blend"
has "$tmp/good" "| 2 | commit_to_flip_us | 3 | 1 | 16668 | 33000 | 16667 | 33000 |" "run 2 commit to flip, one n/a"
has "$tmp/good" "| 2 | flip_seq_diff | 3 | 1 | 2 | 2 | 1 | 2 |" "run 2 sequence wraps"
has "$tmp/good" "| blend_us | 2 | 0 | 2750 | 2500 | 3000 | 18.2 |" "across blend"
has "$tmp/good" "| commit_us | 2 | 0 | 3000 | 2750 | 3250 | 16.7 |" "across commit"
has "$tmp/good" "| commit_minus_blend_us | 2 | 0 | 175 | 100 | 250 | 85.7 |" "across commit without blend"
has "$tmp/good" "| commit_to_flip_us | 2 | 0 | 17584 | 16668 | 18500 | 10.4 |" "across commit to flip"
has "$tmp/good" "| flip_seq_diff | 2 | 0 | 2 | 2 | 2 | 0.0 |" "across sequence difference"
section "$tmp/good" "by flip_seq_diff" | grep '^| [0-9n]' >"$tmp/seq"
printf '| 1 | 2 |\n| 2 | 4 |\n| 3 | 1 |\n| n/a | 1 |\n' >"$tmp/want"
if cmp -s "$tmp/seq" "$tmp/want"; then ok "sequence counts"; else bad "sequence counts"; fi
section "$tmp/good" "by ceil(" | grep '^| [0-9n]' >"$tmp/ceil"
printf '| 1 | 2 |\n| 2 | 4 |\n| 4 | 1 |\n| n/a | 1 |\n' >"$tmp/want"
if cmp -s "$tmp/ceil" "$tmp/want"; then ok "period counts"; else bad "period counts"; fi
has "$tmp/good" "| dropped | 1 |" "dropped total"
has "$tmp/good" "| missed_vblanks | 5 |" "missed total"

# Submission 1 does not enter the steady-state figures: other values in it
# change Table 2 and nothing else.
mkdir "$tmp/other"
sed -e '/^compose submission=1 /s/blend_us=[0-9]*/blend_us=1/' \
	-e '/^frame_times step=rotate submission=1 /s/commit_us=[0-9]*/commit_us=2/' \
	-e '/^frame_times step=rotate submission=1 /s/flip_ns=[0-9]*/flip_ns=1000003000/' \
	"$tmp/a.log" >"$tmp/other/a.log"
run --refresh-us 16667 "$tmp/other/a.log" "$tmp/b.log" >"$tmp/changed" || bad "changed exit"
has "$tmp/changed" "| 1 | 1 | 2 | 1 | 3 | n/a |" "changed submission 1 is shown"
for f in good changed; do
	awk '/^Table / { on = index($0, "Submission 1") > 0 } !on' "$tmp/$f" >"$tmp/$f.rest"
done
if cmp -s "$tmp/good.rest" "$tmp/changed.rest"; then
	ok "submission 1 left out of the figures"
else
	bad "submission 1 left out of the figures"
fi

# Blend mode fields (synthetic, not board results).
mode() { sed "/^compose /s/\$/ mode=$2 path=$2/" "$1"; }
mode "$tmp/a.log" direct >"$tmp/ma.log"
mode "$tmp/b.log" direct | sed '/^compose submission=5 /s/path=direct/path=-/' >"$tmp/mb.log"
run --refresh-us 16667 "$tmp/ma.log" "$tmp/mb.log" >"$tmp/mode" || bad "mode exit"
has "$tmp/mode" "Blend mode: direct. Composed frames of all runs by path (submission 1 included): - 1, direct 9." "mode and paths"
if grep -q 'Blend mode' "$tmp/good"; then bad "no mode line without the fields"; else ok "no mode line without the fields"; fi
mode "$tmp/b.log" in-place >"$tmp/mi.log"
exits 1 "blend modes differ" "two modes in one call" --refresh-us 16667 "$tmp/ma.log" "$tmp/mi.log"
exits 1 "blend modes differ" "named and unnamed mode" --refresh-us 16667 "$tmp/ma.log" "$tmp/b.log"

# Control runs: the same frame_times records, no compose records.
grep -v '^compose ' "$tmp/a.log" >"$tmp/ca.log"
grep -v '^compose ' "$tmp/b.log" >"$tmp/cb.log"
run --control --refresh-us 16667 "$tmp/ca.log" "$tmp/cb.log" >"$tmp/control" || bad "control exit"
has "$tmp/control" "| 1 | 99000 | 150000 | n/a |" "control submission 1"
for t in "Steady frames of each" "Across runs" "by flip_seq_diff" "by ceil(" "Totals"; do
	section "$tmp/good" "$t" | grep '^| ' | grep -v blend_us >"$tmp/x"
	section "$tmp/control" "$t" | grep '^| ' >"$tmp/y"
	if [ -s "$tmp/y" ] && cmp -s "$tmp/x" "$tmp/y"; then
		ok "control agrees with composed: $t"
	else
		bad "control agrees with composed: $t"
	fi
done
if grep -q 'blend_us' "$tmp/control"; then bad "control has no blend"; else ok "control has no blend"; fi

# No flip at all: n/a with counts.
sed -e 's/flip_ns=[0-9]*/flip_ns=-/' -e 's/flip_sequence=[0-9]*/flip_sequence=-/' \
	"$tmp/ca.log" >"$tmp/noflip.log"
run --control --refresh-us 16667 "$tmp/noflip.log" >"$tmp/noflip" || bad "no flip exit"
has "$tmp/noflip" "| 1 | commit_to_flip_us | 0 | 4 | n/a | n/a | n/a | n/a |" "per run n/a"
has "$tmp/noflip" "| flip_seq_diff | 0 | 1 | n/a | n/a | n/a | n/a |" "across n/a"
has "$tmp/noflip" "| n/a | 4 |" "pooled n/a"

# Mismatching and malformed input: exit 1, nothing on stdout.
sed 's/height=600 /height=480 /' "$tmp/b.log" >"$tmp/mode.log"
exits 1 "output modes differ" "mode mismatch" --refresh-us 16667 "$tmp/a.log" "$tmp/mode.log"
sed 's/^rotate_result frames=5/rotate_result frames=6/' "$tmp/b.log" >"$tmp/req.log"
exits 1 "requested frame counts differ" "requested count mismatch" --refresh-us 16667 "$tmp/a.log" "$tmp/req.log"
grep -v ' submission=5 ' "$tmp/b.log" >"$tmp/short.log"
exits 1 "frame_times record counts differ" "record count mismatch" --refresh-us 16667 "$tmp/a.log" "$tmp/short.log"
grep -v '^compose submission=5 ' "$tmp/b.log" >"$tmp/partly.log"
exits 1 "composed frame counts differ" "composed count mismatch" --refresh-us 16667 "$tmp/a.log" "$tmp/partly.log"
grep -v '^rotate_result' "$tmp/a.log" >"$tmp/cut.log"
exits 1 "need exactly one" "no rotate_result" --refresh-us 16667 "$tmp/cut.log"
grep -v '^output' "$tmp/a.log" >"$tmp/noout.log"
exits 1 "need exactly one" "no output record" --refresh-us 16667 "$tmp/noout.log"
cat "$tmp/a.log" "$tmp/a.log" >"$tmp/twice.log"
exits 1 "one run per log" "two runs in one log" --control --refresh-us 16667 "$tmp/twice.log"
exits 1 "needs --control" "uncomposed log without --control" --refresh-us 16667 "$tmp/ca.log"
exits 1 "shows a composition" "composed log with --control" --control --refresh-us 16667 "$tmp/a.log"
sed 's/commit_us=1100 /commit_us=x /' "$tmp/ca.log" >"$tmp/nan.log"
exits 1 "is not a number" "bad number" --control --refresh-us 16667 "$tmp/nan.log"
sed 's/blend_us=1000 /blend_us=999999 /' "$tmp/a.log" >"$tmp/long.log"
exits 1 "longer than the commit call" "compose-latch-metrics refusal passed on" --refresh-us 16667 "$tmp/long.log"

# Usage errors: exit 2.
exits 2 "required" "no --refresh-us" "$tmp/a.log"
exits 2 "positive integer" "zero --refresh-us" --refresh-us 0 "$tmp/a.log"
exits 2 "at least one LOG" "no log" --refresh-us 16667
exits 2 "unknown option" "unknown option" --nope --refresh-us 16667 "$tmp/a.log"
exits 2 "cannot read" "missing file" --refresh-us 16667 "$tmp/none.log"

# The live vkms log given twice. The expected counts come from awk over the
# log's own records.
run --refresh-us 16665 "$LIVE" "$LIVE" >"$tmp/live" || bad "vkms exit"
has "$tmp/live" "| 2 | rotate-with-records.log | 60 | 60 | 60 | 59 |" "vkms: 59 steady frames"
has "$tmp/live" "| 1 | 9771 | 33100 | 23329 | 27723 | n/a |" "vkms: submission 1"
has "$tmp/live" "| dropped | 0 |" "vkms: dropped"
has "$tmp/live" "| missed_vblanks | 122 |" "vkms: missed vblanks of two runs"
awk '/^frame_times/ {
	for (i = 2; i <= NF; i++) { split($i, a, "="); v[a[1]] = a[2] }
	if (v["submission"] > 1) n[v["flip_sequence"] - prev]++
	prev = v["flip_sequence"]
} END { for (d in n) printf "| %d | %d |\n", d, 2 * n[d] }' "$LIVE" | sort >"$tmp/want"
section "$tmp/live" "by flip_seq_diff" | grep '^| [0-9]' >"$tmp/seq"
if [ -s "$tmp/want" ] && cmp -s "$tmp/seq" "$tmp/want"; then ok "vkms: sequence counts"; else bad "vkms: sequence counts"; fi
if [ "$(section "$tmp/live" "Across runs" | grep -c '| 0\.0 |$')" = 5 ]; then
	ok "vkms: the same log twice has no spread"
else
	bad "vkms: the same log twice has no spread"
fi
# Control parsing of the same frame_times records gives what
# compose-latch-metrics.py gave.
grep -v '^compose ' "$LIVE" >"$tmp/live-control.log"
run --control --refresh-us 16665 "$tmp/live-control.log" "$tmp/live-control.log" >"$tmp/livec" || bad "vkms control exit"
section "$tmp/live" "Steady frames of each" | grep '^| ' | grep -v blend_us >"$tmp/x"
section "$tmp/livec" "Steady frames of each" | grep '^| ' >"$tmp/y"
if cmp -s "$tmp/x" "$tmp/y"; then ok "vkms: control parsing agrees"; else bad "vkms: control parsing agrees"; fi

if [ "$fail" = 0 ]; then echo "PASS"; else echo "FAILED"; fi
exit "$fail"
