#!/bin/sh
# Self-test for presented-frame-terms.py. The logs written here are SYNTHETIC,
# every number invented; the expected values were worked out by hand. The vkms
# log is a virtual device: counts and the residual only, no timing claim.
set -u
cd "$(dirname "$0")" || exit 2
LIVE=../docs/observed/vkms-precompose-frame-2026-12-30/rotate-with-records.log
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
tmp=$(mktemp -d "${TMPDIR:-.}/pft.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
run() { python3 -I presented-frame-terms.py "$@"; }
has() { if grep -qxF -- "$2" "$1"; then ok "$3"; else bad "$3"; fi; }
grepq() { if grep -qF -- "$2" "$1"; then ok "$3"; else bad "$3"; fi; }

# compose <sub> <blend_us>
compose() { echo "compose submission=$1 destination=0 destination_buffer=1 blended=1 pixels=4 blend_us=$2 result=ok"; }
# ftimes <sub> <commit_start_ns> <commit_us> <flip_ns> <flip_sequence> <latency_us>
ftimes() { echo "frame_times step=rotate submission=$1 commit_start_ns=$2 commit_us=$3 flip_clock=monotonic flip_ns=$4 flip_sequence=$5 latency_us=$6"; }

# Log A. The sequence number wraps between submissions 2 and 3; submission 3 is
# seen before its flip time (negative flip_to_seen); 4 has no flip time, so 4
# and 5 have no pair; 6 takes a period more than predicted; 7 has no latency.
{
	compose 1 9000; ftimes 1 1000000000 9400 1016000000 4294967294 16200
	compose 2 9100; ftimes 2 1017000500 9500 1032667000 4294967295 15700
	compose 3 20000; ftimes 3 1034000000 20400 1066001000 1 31900
	compose 4 9000; ftimes 4 1070000000 9300 - - -
	compose 5 9000; ftimes 5 1090000000 9300 1099668000 5 9700
	compose 6 9200; ftimes 6 1101000000 9600 1133002000 7 32100
	compose 7 9000; ftimes 7 1134000000 9300 1149669000 8 -
} >"$tmp/a.log"
run --refresh-us 16667 "$tmp/a.log" >"$tmp/a" || bad "log A exit"
grepq "$tmp/a" "A CPU blend is not hardware composition and never counts toward M1, M2 or M3." "note"
has "$tmp/a" "Composed: yes. \`frame_times\` records: 7. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 5." "A: frames"
# Frames 3, 6 and 7 have a pair.
while IFS= read -r line; do
	has "$tmp/a" "$line" "A: ${line%% | us*}"
done <<'X'
| flip_to_commit | us | 3 | 2 | 1332 | 1333 | 998 | 1333 |
| blend | us | 3 | 2 | 9200 | 20000 | 9000 | 20000 |
| commit_rest | us | 3 | 2 | 400 | 400 | 300 | 400 |
| return_to_flip | us | 3 | 2 | 11601 | 22402 | 6369 | 22402 |
| flip_to_seen | us | 2 | 3 | -1.5 | 98 | -101 | 98 |
| flip_interval | us | 3 | 2 | 33334 | 33334 | 16667 | 33334 |
| interval_minus_seq_periods | us | 3 | 2 | 0 | 0 | 0 | 0 |
| predicted_periods | periods | 3 | 2 | 1 | 2 | 1 | 2 |
| flip_seq_diff | periods | 3 | 2 | 2 | 2 | 1 | 2 |
X
has "$tmp/a" "Periods, observed \`flip_seq_diff\` against predicted: equal 2, observed more 1, observed fewer 0, n/a 2." "A: periods"
# Submission 2: 1000 + 9100 + 400 + 6166 = 16666, one us short of the interval.
has "$tmp/a" "Submission 2 (run 1; not in the table; its predecessor's flip is the modeset's): flip_to_commit=1000 blend=9100 commit_rest=400 return_to_flip=6166 flip_to_seen=33 flip_interval=16667 interval_minus_seq_periods=0 predicted_periods=1 flip_seq_diff=1 residual=1" "A: submission 2"
has "$tmp/a" "Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 4 frames; rounding allows 0 or 1 us." "A: residual"
has "$tmp/a" "- n/a flip_to_commit: 2 frames: no valid flip time in this frame or the previous one" "A: missing flip time"
has "$tmp/a" "- n/a flip_to_seen: 1 frames: latency_us=-" "A: missing latency"

# Log B: submission 3 flips before its commit call returns.
{
	compose 1 9000; ftimes 1 1000000000 9400 1016000000 4294967294 16200
	compose 2 9100; ftimes 2 1017000500 9500 1032667000 4294967295 15700
	compose 3 15000; ftimes 3 1034000000 16000 1049334000 0 16100
} >"$tmp/b.log"
run --refresh-us 16667 "$tmp/a.log" "$tmp/b.log" >"$tmp/ab" || bad "two logs exit"
has "$tmp/ab" "| return_to_flip | us | 1 | 0 | -666 | -666 | -666 | -666 |" "B: negative return_to_flip"
has "$tmp/ab" "Periods, observed \`flip_seq_diff\` against predicted: equal 0, observed more 0, observed fewer 1, n/a 0." "B: fewer periods than predicted"
has "$tmp/ab" "## Over the 2 logs with composition" "over logs heading"
has "$tmp/ab" "| flip_to_commit | us | 2 | 0 | 1332.5 | 1332 | 1333 |" "over logs: flip_to_commit"
has "$tmp/ab" "| return_to_flip | us | 2 | 0 | 5467.5 | -666 | 11601 |" "over logs: return_to_flip"

# A control without composition: commit_rest is commit_us, and it is not mixed
# with the composed logs. 1333 + 200 + 15134 = 16667.
{
	ftimes 1 1000000000 9400 1016000000 10 16200
	ftimes 2 1017000000 200 1032667000 11 15700
	ftimes 3 1034000000 200 1049334000 12 15400
} >"$tmp/c.log"
run --refresh-us 16667 "$tmp/a.log" "$tmp/c.log" >"$tmp/ac" || bad "control exit"
has "$tmp/ac" "| blend | us | 0 | 1 | n/a | n/a | n/a | n/a |" "control: no blend"
has "$tmp/ac" "| commit_rest | us | 1 | 0 | 200 | 200 | 200 | 200 |" "control: commit_rest is commit_us"
has "$tmp/ac" "| return_to_flip | us | 1 | 0 | 15134 | 15134 | 15134 | 15134 |" "control: return_to_flip"
has "$tmp/ac" "## Over the 1 logs without composition" "control: own group"
has "$tmp/ac" "| blend | us | 0 | 1 | n/a | n/a | n/a |" "control: over logs n/a"

# A retry without a blend time in a composed run is not taken as no blend.
sed 's/ blend_us=20000/ blend_us=-/' "$tmp/a.log" >"$tmp/d.log"
run --refresh-us 16667 "$tmp/d.log" >"$tmp/d" || bad "dash blend exit"
has "$tmp/d" "| commit_rest | us | 2 | 3 | 350 | 400 | 300 | 400 |" "blend_us=-: commit_rest n/a"

# Two engine runs in one log: submission 1 of each is left out.
cat "$tmp/b.log" "$tmp/b.log" >"$tmp/e.log"
run --refresh-us 16667 "$tmp/e.log" >"$tmp/e" || bad "two runs exit"
has "$tmp/e" "Composed: yes. \`frame_times\` records: 6. Left out: submission 1 (2). Own line: submission 2 (2). Frames in the table: 2." "two runs: frames"

# Blend mode fields (synthetic, not board results).
mode() { sed "/^compose /s/\$/ mode=$2 path=$2/" "$1"; }
mode "$tmp/a.log" direct >"$tmp/ma.log"
mode "$tmp/b.log" direct >"$tmp/mb.log"
run --refresh-us 16667 "$tmp/ma.log" "$tmp/mb.log" "$tmp/c.log" >"$tmp/m" || bad "mode exit"
has "$tmp/m" "Blend mode of the composed logs: direct." "mode named, control allowed"
if grep -q 'Blend mode' "$tmp/ac"; then bad "no mode line without the fields"; else ok "no mode line without the fields"; fi
mode "$tmp/b.log" shadow-s1 >"$tmp/ms.log"
for other in ms b; do
	run --refresh-us 16667 "$tmp/ma.log" "$tmp/$other.log" >"$tmp/out" 2>"$tmp/err"
	rc=$?
	if [ "$rc" = 1 ] && [ ! -s "$tmp/out" ] && grep -q 'blend modes differ' "$tmp/err"; then ok "modes differ: $other"; else bad "modes differ: $other (rc=$rc)"; fi
done

# The vkms log: counts and the residual only.
run --refresh-us 16665 "$LIVE" >"$tmp/live" || bad "live exit"
has "$tmp/live" "Composed: yes. \`frame_times\` records: 60. Left out: submission 1 (1). Own line: submission 2 (1). Frames in the table: 58." "live: frames"
for v in flip_to_commit blend commit_rest return_to_flip flip_to_seen flip_interval; do
	grepq "$tmp/live" "| $v | us | 58 | 0 |" "live: $v n=58"
done
has "$tmp/live" "Largest residual of terms 1 to 4 (flip_interval minus their sum): 1 us over 59 frames; rounding allows 0 or 1 us." "live: residual"

# --periods-from-flips. Log X (synthetic): the sequence gains one extra count
# per flip. Submissions 3, 4 and 5 flip 1, 2 and 1 periods after the previous
# one, as predicted.
{
	compose 1 9000; ftimes 1 1000000000 9400 1016000000 10 16200
	compose 2 9100; ftimes 2 1017000000 9500 1032667000 12 15700
	compose 3 9000; ftimes 3 1034000000 9400 1049334000 14 15400
	compose 4 20000; ftimes 4 1051000000 20400 1082668000 17 31700
	compose 5 9000; ftimes 5 1084000000 9400 1099335000 19 15400
} >"$tmp/x.log"
# Log Y: the same without the extra count.
sed 's/flip_sequence=12 /flip_sequence=11 /; s/flip_sequence=14 /flip_sequence=12 /; s/flip_sequence=17 /flip_sequence=14 /; s/flip_sequence=19 /flip_sequence=15 /' "$tmp/x.log" >"$tmp/y.log"
for l in x y; do
	run --refresh-us 16667 "$tmp/$l.log" >"$tmp/$l" || bad "log $l exit"
	run --periods-from-flips --refresh-us 16667 "$tmp/$l.log" >"$tmp/${l}f" || bad "log $l exit with flips"
	has "$tmp/${l}f" "Periods, observed from \`flip_ns\` against predicted: equal 3, observed more 0, observed fewer 0, n/a 0." "$l: from flips equal"
	grepq "$tmp/${l}f" "Source of the observed periods: flip timestamps (--periods-from-flips)" "$l: source named"
	has "$tmp/${l}f" "Periods from \`flip_ns\` (value: frames): 1: 2, 2: 1." "$l: periods"
done
has "$tmp/x" "Periods, observed \`flip_seq_diff\` against predicted: equal 0, observed more 3, observed fewer 0, n/a 0." "x: default differs by one"
has "$tmp/y" "Periods, observed \`flip_seq_diff\` against predicted: equal 3, observed more 0, observed fewer 0, n/a 0." "y: default agrees"
has "$tmp/xf" "\`flip_seq_diff\` minus periods from \`flip_ns\` (value: frames): 1: 3." "x: extra count visible"
has "$tmp/yf" "\`flip_seq_diff\` minus periods from \`flip_ns\` (value: frames): 0: 3." "y: no extra count"
grepq "$tmp/xf" "periods_from_flip_ns=1 flip_seq_diff_minus_periods=1" "x: submission 2"
if grep -q 'flip timestamps\|from `flip_ns`\|from_flip' "$tmp/x"; then bad "default: nothing of the option"; else ok "default: nothing of the option"; fi

# Default output unchanged: checksum of log A's and the control's report as the
# script printed it before the option existed (the path lines left out).
sum=$(run --refresh-us 16667 "$tmp/a.log" "$tmp/c.log" | grep -v '^## /\|^## \./' | cksum)
if [ "$sum" = "687837206 5103" ]; then ok "default output unchanged"; else bad "default output unchanged ($sum)"; fi

# Submission 5 flips 1.3 periods after 4 (listed, still counted as 1, as in
# presented-periods.py); 6 has no flip_sequence and 7 follows it: not compared.
{
	cat "$tmp/y.log" | sed 's/flip_ns=1099335000/flip_ns=1104335000/'
	compose 6 9000; ftimes 6 1106000000 9400 1121002000 - 15400
	compose 7 9000; ftimes 7 1123000000 9400 1137669000 17 15400
} >"$tmp/f.log"
run --periods-from-flips --refresh-us 16667 "$tmp/f.log" >"$tmp/f" || bad "far exit"
has "$tmp/f" "Periods, observed from \`flip_ns\` against predicted: equal 3, observed more 0, observed fewer 0, n/a 2." "far: counted by the nearest"
has "$tmp/f" "Largest distance from a whole number of periods: 0.3000; frames above 0.10 periods (still counted): 1." "far: distance"
has "$tmp/f" "- run 1 submission 5: flip to flip 21667000 ns, periods 1, distance 0.3000" "far: listed"
has "$tmp/f" "- not compared: 2 frames: flip_sequence=- in this frame or the previous one" "far: unusable"
python3 -I presented-periods.py --refresh-us 16667 "$tmp/f.log" >"$tmp/pp" || bad "presented-periods on log f"
grepq "$tmp/pp" "Frames with a distance above 0.10 periods: 1" "far: presented-periods agrees"
has "$tmp/pp" "- not compared: 2 frames: flip_sequence=- in this frame or the previous one" "far: same treatment"

# Malformed input: exit 1, a reason on stderr, nothing on stdout.
malformed() {
	run --refresh-us 16667 "$tmp/a.log" "$tmp/bad.log" >"$tmp/out" 2>"$tmp/err"
	rc=$?
	if [ "$rc" = 1 ] && [ ! -s "$tmp/out" ] && [ -s "$tmp/err" ]; then ok "$1"; else bad "$1 (rc=$rc)"; fi
}
sed 's/blend_us=9100/blend_us=99999/' "$tmp/b.log" >"$tmp/bad.log"
malformed "blend longer than the commit"
sed 's/commit_us=9500/commit_us=x/' "$tmp/b.log" >"$tmp/bad.log"
malformed "bad number"
grep '^compose' "$tmp/b.log" >"$tmp/bad.log"
malformed "no frame_times record"
: >"$tmp/bad.log"
malformed "empty log"

# Usage errors and an unreadable file: exit 2.
usage() {
	name=$1
	shift
	run "$@" >"$tmp/out" 2>/dev/null
	rc=$?
	if [ "$rc" = 2 ] && [ ! -s "$tmp/out" ]; then ok "$name"; else bad "$name (rc=$rc)"; fi
}
usage "no argument"
usage "no --refresh-us" "$tmp/a.log"
usage "no log" --refresh-us 16667
usage "refresh 0" --refresh-us 0 "$tmp/a.log"
usage "refresh text" --refresh-us x "$tmp/a.log"
usage "unknown option" --frob --refresh-us 16667 "$tmp/a.log"
usage "missing file" --refresh-us 16667 "$tmp/none"

[ "$fail" -eq 0 ] && echo "presented-frame-terms.test.sh: all passed"
exit "$fail"
