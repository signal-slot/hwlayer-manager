#!/bin/sh
# Check trace logs against the header rules of docs/trace-format.md
# (section 3.1 version, section 5.1 '# date:' and the not-a-hardware-result
# comment). Usage: sh scripts/check-trace-log.sh <log>...
# Output per log: 'ok' or 'fail <file>:<line>: <reason>'; warnings go to
# stderr. Exit 0 all pass, 1 any failure, 2 usage error.
# A compose line (3.4) has its fields checked: out sub dst blended pixels,
# optional blend_dur, nothing else.
# Every CETRACE line's ev= must be a type of section 3.4.
# Only the shape is checked, as the doc does; no date is validated as real.

[ $# -ge 1 ] || { echo "usage: check-trace-log.sh <log>..." >&2; exit 2; }
for f in "$@"; do
    case $f in -*) echo "usage: check-trace-log.sh <log>..." >&2; exit 2 ;; esac
    [ -f "$f" ] && [ -r "$f" ] || { echo "check-trace-log.sh: cannot read $f" >&2; exit 2; }
done

rc=0
for f in "$@"; do
    out=$(awk -v F="$f" '
    function fail(n, why) { if (!bad) { printf "fail %s:%d: %s\n", F, n, why; bad = 1 } }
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
    BEGIN {
        # Event types of docs/trace-format.md section 3.4.
        n = split("hdr check validate commit compose fill latched released dropped latch_timeout device_lost caps_changed", names, " ")
        for (i = 1; i <= n; i++) known[names[i]] = 1
    }
    { sub(/\r$/, "") }
    /^CETRACE( |$)/ {
        v = ""
        if (match($0, /^CETRACE v=[^ ]*/)) v = substr($0, 11, RLENGTH - 10)
        if (v != "1") fail(NR, "unsupported or missing version \"" v "\" (supported: v=1)")
        ev = ""
        if (substr($3, 1, 3) == "ev=") ev = substr($3, 4)
        if (!(ev in known)) fail(NR, "unknown event type \"" ev "\" (docs/trace-format.md 3.4)")
        if (ev == "compose") {
            ncompose++
            why = compose_bad($0)
            if (why != "") fail(NR, why)
        }
        ncet++
        next
    }
    /^#/ {
        l = $0
        if (l ~ /^#[ \t]*date[ \t]*[:=][ \t]*[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9][ \t]*$/) {
            d = l; sub(/^#[ \t]*date[ \t]*[:=][ \t]*/, "", d); sub(/[ \t]*$/, "", d)
            if (date == "") { date = d; dline = NR }
            else if (d != date) fail(NR, "date " d " differs from " date " on line " dline)
            next
        }
        low = tolower(l)
        if (low ~ /not a hardware result/) { nothw = 1; next }
        if (!marked && (low ~ /(^|[^a-z])(host|vkms)([^a-z]|$)/ || low ~ /(^|[^a-z])dry[ -]?run([^a-z]|$)/)) { marked = 1; mline = NR }
        if (low ~ /hardware evidence|(^|[^a-z])board[ \t]*[:=]/) evid = 1
    }
    END {
        if (!ncet) fail(1, "no CETRACE line")
        if (date == "") fail(1, "no \"# date: YYYY-MM-DD\" comment line")
        if (marked && !nothw) fail(mline, "marked as a host, dry or vkms run but no \"not a hardware result\" comment")
        if (!bad) {
            if (!marked && !nothw && !evid) print "warn " F ": not marked as a host/dry/vkms run and no hardware evidence line" > "/dev/stderr"
            print "ok"
        }
        exit bad
    }' "$f")
    st=$?
    [ $st -eq 0 ] || rc=1
    printf '%s\n' "$out"
done
exit $rc
