#!/bin/sh
# Compare the vsync total of the AM62P board test's RESULT line with the
# window proposed in docs/am62p-dss-vp-timing-source.md (section 5.3):
# 2400 to 2440 at 60 Hz with 5000 ms holds, scaled by f/60.
# The window is a proposal, not a pass criterion: exit 0 either way.
# Hold other than 5000 ms: lo = 8 scenes * hold_s * f (the 40 s at 60 Hz of
# the study, generalised); hi = lo + 40 * f / 60 (draw/setup allowance).
# Exit 2: no RESULT line, or bad arguments.
# Usage: check-am62p-vsync-window.sh --console FILE --refresh-hz F [--hold-ms MS]

usage() {
	echo "usage: $0 --console FILE --refresh-hz F [--hold-ms MS]" >&2
	exit 2
}

console=
hz=
hold=5000
while [ $# -gt 0 ]; do
	[ $# -ge 2 ] || usage
	case $1 in
	--console) console=$2 ;;
	--refresh-hz) hz=$2 ;;
	--hold-ms) hold=$2 ;;
	*) usage ;;
	esac
	shift 2
done
[ -n "$console" ] && [ -n "$hz" ] || usage
[ -r "$console" ] || { echo "cannot read console file" >&2; exit 2; }
for v in "$hz" "$hold"; do
	printf '%s\n' "$v" | grep -Eq '^[0-9]+(\.[0-9]+)?$' || usage
done
awk -v h="$hz" 'BEGIN { exit !(h + 0 > 0) }' || usage
awk -v h="$hold" 'BEGIN { exit !(h + 0 > 0) }' || usage

n=$(awk '
	/RESULT/ && match($0, /vsyncs [0-9]+/) {
		v = substr($0, RSTART + 7, RLENGTH - 7); found = 1
	}
	END { if (found) print v }' "$console")
[ -n "$n" ] || { echo "no RESULT line with a vsync total in the console file" >&2; exit 2; }

awk -v n="$n" -v f="$hz" -v hold="$hold" '
function fmt(x,   r) {
	r = int(x + 0.5)
	if (x - r > 1e-9 || r - x > 1e-9) return sprintf("%.1f", x)
	return r
}
BEGIN {
	lo = 8 * (hold / 1000) * f
	hi = lo + 40 * f / 60
	v = (n + 0 >= lo - 1e-9 && n + 0 <= hi + 1e-9) ? "inside" : "outside"
	printf "VSYNC-WINDOW n=%s expected=%s-%s refresh_hz=%s verdict=%s (proposal, from docs/am62p-dss-vp-timing-source.md)\n", n, fmt(lo), fmt(hi), f, v
}'
exit 0
