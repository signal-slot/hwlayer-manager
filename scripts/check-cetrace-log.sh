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
function uint(v) { return v ~ /^(0|[1-9][0-9]*)$/ }
# A compose line (docs/trace-format.md 3.4): returns "" or the reason.
function compose_bad(line,    a, n, i, kv, k, v, seen, nb, b, j, prev) {
    n = split(line, a, " ")
    for (i = 4; i <= n; i++) {
        if (a[i] == "") continue
        j = index(a[i], "=")
        if (j < 2) return "compose field \"" a[i] "\" is not key=value"
        k = substr(a[i], 1, j - 1); v = substr(a[i], j + 1)
        if (k in seen) return "compose repeats " k "="
        seen[k] = 1
        if (k == "seq" || k == "t" || k == "at" || k == "out" || k == "sub" || k == "dst" || k == "pixels" || k == "blend_dur") {
            if (!uint(v)) return "compose " k "= is not an unsigned number"
        } else if (k == "blended") {
            if (v == "") return "compose blended= is empty (use -)"
            if (v != "-") {
                nb = split(v, b, ";"); prev = -1
                for (j = 1; j <= nb; j++) {
                    if (!uint(b[j]) || length(b[j]) > 2 || b[j] + 0 > 15) return "compose blended= entry \"" b[j] "\" is not a layer index below 16"
                    if (b[j] + 0 <= prev) return "compose blended= is not strictly ascending"
                    prev = b[j] + 0
                }
            }
        } else return "compose has the unexpected field " k "="
    }
    if (a[3] != "ev=compose") return "compose is not the third field"
    if (!("seq" in seen) || !("t" in seen) || !("at" in seen)) return "compose lacks seq=, t= or at="
    if (!("out" in seen) || !("sub" in seen) || !("dst" in seen) || !("blended" in seen) || !("pixels" in seen)) return "compose lacks one of out=, sub=, dst=, blended=, pixels="
    return ""
}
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
    else if ($0 ~ /^CETRACE v=1 ev=compose( |$)/) {
        ncompose++
        why = compose_bad($0)
        if (why != "" && nbadc++ == 0) badc = why " (CETRACE line " NR ")"
    }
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
    if (nbadc > 0) fail(nbadc " malformed compose line(s); first: " badc)
    if (latched + 0 < min) fail("only " latched + 0 " latched events, need at least " min)
    if (nres == 0) fail("no RESULT line")
    else if (nres > 1) fail(nres " RESULT lines, need exactly one")
    else if (missing != "") fail("RESULT line lacks" missing)
    if (!bad) printf "OK %s frames=%d compose=%d\n", log_name, latched, ncompose
}')
printf '%s\n' "$out"
case $out in
OK*) exit 0 ;;
*) exit 1 ;;
esac
