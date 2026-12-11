#!/bin/sh
# Check the order signal -> latched -> presented -> released in an in-fence
# log. Format and rules: scripts/check-fence-order-README.md.
# Usage: sh scripts/check-fence-order.sh LOG [TRACE]
# Exit 0 no violation, 1 violation or malformed line, 2 usage/unreadable file.

usage() { echo "usage: check-fence-order.sh LOG [TRACE]" >&2; exit 2; }
[ $# -ge 1 ] && [ $# -le 2 ] || usage
for f in "$@"; do
    case $f in -*) usage ;; esac
    [ -f "$f" ] && [ -r "$f" ] || { echo "check-fence-order.sh: cannot read $f" >&2; exit 2; }
done

# With TRACE, CETRACE lines are read from TRACE only; otherwise from LOG.
awk -v SEP="$#" '
function isuint(s) { return s ~ /^(0|[1-9][0-9]*)$/ }
function malformed(file, n, why) { printf "FENCE-ORDER malformed %s:%d: %s\n", file, n, why; bad = 1 }
function viol(rep, what) { printf "FENCE-ORDER rep=%s violation %s\n", rep, what; nviol++; rv[rep] = 1 }
function field(key,    i, p) {
    for (i = 2; i <= NF; i++) { p = index($i, "="); if (p > 0 && substr($i, 1, p - 1) == key) return substr($i, p + 1) }
    return ""
}
function has(key,    i, p) {
    for (i = 2; i <= NF; i++) { p = index($i, "="); if (p > 0 && substr($i, 1, p - 1) == key) return 1 }
    return 0
}
FNR == 1 { fi++ }
{ sub(/\r$/, "") }
/^FENCE-SIGNAL( |$)/ {
    if (fi != 1) next
    sc = field("scenario"); rp = field("rep"); sb = field("submission"); tn = field("t_ns")
    if (sc == "" || !has("rep") || !has("submission") || !has("t_ns")) { malformed(FILENAME, FNR, "FENCE-SIGNAL needs scenario, rep, submission, t_ns"); next }
    if (!isuint(rp) || !isuint(sb) || !isuint(tn)) { malformed(FILENAME, FNR, "rep, submission and t_ns must be unsigned integers"); next }
    if (sb in sigt) { malformed(FILENAME, FNR, "second FENCE-SIGNAL for submission " sb); next }
    nsig++; ssc[sb] = sc; srep[sb] = rp; sigt[sb] = tn; sigline[sb] = FNR; order[nsig] = sb
    next
}
/^CETRACE( |$)/ {
    if (fi != SEP + 0) next
    ev = substr($3, 1, 3) == "ev=" ? substr($3, 4) : ""
    if (ev == "hdr") {
        c = field("clock")
        if (c != "" && c != "monotonic_ns") malformed(FILENAME, FNR, "hdr clock=" c ", need monotonic_ns")
        next
    }
    if (ev != "latched" && ev != "released") next
    if (!isuint(field("t"))) { malformed(FILENAME, FNR, ev " needs numeric t="); next }
    t = field("t") + 0
    if (ev == "latched") {
        sb = field("sub"); o = field("out")
        if (!isuint(sb) || !isuint(o)) { malformed(FILENAME, FNR, "latched needs numeric out= and sub="); next }
        if (has("tev") && !isuint(field("tev"))) { malformed(FILENAME, FNR, "latched tev= not numeric"); next }
        nl[sb]++
        if (nl[sb] == 1) {
            lt[sb] = t; ll[sb] = FNR; lseq[sb] = ++lcount
            lp[sb] = has("tev") ? field("tev") + 0 : t
            prev[sb] = lastsub[o] == "" ? "" : lastsub[o]
            lastsub[o] = sb
        }
    } else {
        sb = field("sub")
        if (!has("buf") || !isuint(field("buf"))) { malformed(FILENAME, FNR, "released needs numeric buf="); next }
        if (sb == "-") next
        if (!isuint(sb)) { malformed(FILENAME, FNR, "released needs sub= number or -"); next }
        nr[sb]++; rt[sb, nr[sb]] = t; rl[sb, nr[sb]] = FNR
    }
    next
}
END {
    if (nsig == 0 && !bad) malformed(FILENAME, 0, "no FENCE-SIGNAL line")
    for (k = 1; k <= nsig; k++) {
        s = order[k]; r = srep[s]; id = ssc[s] " submission=" s; T = sigt[s] + 0
        if (nl[s] == 0) { viol(r, id " no latched record"); continue }
        if (nl[s] > 1) viol(r, id " " nl[s] " latched records, expected one")
        if (SEP == 1 && ll[s] < sigline[s]) viol(r, id " latched record precedes FENCE-SIGNAL in the log")
        if (lt[s] < T) viol(r, id " latched t=" lt[s] " before signal t_ns=" T)
        if (lp[s] < T) viol(r, id " presented time " lp[s] " before signal t_ns=" T)
        if (lp[s] > lt[s]) viol(r, id " presented time " lp[s] " after its latched record t=" lt[s])
        p = prev[s]
        if (p != "") for (j = 1; j <= nr[p]; j++) {
            if (SEP == 1 && rl[p, j] < ll[s]) viol(r, id " release of previous submission " p " logged before latched")
            if (rt[p, j] < lp[s]) viol(r, id " release of previous submission " p " at t=" rt[p, j] " before presented " lp[s])
            else if (rt[p, j] < lt[s]) viol(r, id " release of previous submission " p " at t=" rt[p, j] " before latched t=" lt[s])
        }
        if (!(r in rv)) { printf "FENCE-ORDER rep=%s ok\n", r }
    }
    printf "FENCE-ORDER total=%d violations=%d\n", nsig, nviol + 0
    exit (nviol > 0 || bad) ? 1 : 0
}' "$@"
