#!/bin/sh
# Check that a raw m2scene log is complete enough for the metrics.
# Usage: check-cetrace-log.sh LOG [MIN_FRAMES]   (default 300)
# Checks form only, not hardware truth. See check-cetrace-log-README.md.
if [ $# -lt 1 ] || [ $# -gt 2 ]; then
    echo "usage: $0 LOG [MIN_FRAMES]" >&2
    exit 2
fi
log=$1
min=${2:-300}
case $min in
'' | *[!0-9]*) echo "usage: MIN_FRAMES must be a number" >&2; exit 2 ;;
esac
if [ ! -f "$log" ] || [ ! -r "$log" ]; then
    echo "FAIL $log: cannot read file"
    exit 1
fi

# One awk pass over the file (CR stripped); prints the verdict lines.
out=$(tr -d '\r' <"$log" | awk -v log_name="$log" -v min="$min" '
function fail(m) { printf "FAIL %s: %s\n", log_name, m; bad = 1 }
/^#[ \t]*date[ \t]*[:=][ \t]*[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9][ \t]*$/ {
    d = $0
    sub(/^#[ \t]*date[ \t]*[:=][ \t]*/, "", d); sub(/[ \t]*$/, "", d)
    if (ndate == 0) first = d
    else if (d != first) differ = 1
    ndate++
    next
}
/^CETRACE/ {
    total++
    if ($0 !~ /^CETRACE v=1 /) badver++
    else if ($0 ~ /^CETRACE v=1 ev=latched( |$)/) latched++
    next
}
/^RESULT( |$)/ {
    nres++
    line = $0
    for (i = 0; i < 4; i++) {
        k = (i == 0 ? "committed" : i == 1 ? "latched" : i == 2 ? "dropped" : "timeouts")
        if ((" " line) !~ (" " k "=[0-9]+( |$)")) missing = missing " " k
    }
    next
}
END {
    if (ndate == 0) fail("no \"# date: YYYY-MM-DD\" line")
    if (differ) fail("# date: lines give different dates")
    if (total == 0) fail("no CETRACE lines")
    if (badver > 0) fail(badver " line(s) start with CETRACE but not with \"CETRACE v=1 \"")
    if (latched + 0 < min) fail("only " latched + 0 " latched events, need at least " min)
    if (nres == 0) fail("no RESULT line")
    else if (nres > 1) fail(nres " RESULT lines, need exactly one")
    else if (missing != "") fail("RESULT line lacks" missing)
    if (!bad) printf "OK %s frames=%d\n", log_name, latched
}')
printf '%s\n' "$out"
case $out in
OK*) exit 0 ;;
*) exit 1 ;;
esac
