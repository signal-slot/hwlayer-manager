#!/bin/sh
# Format check for the SoW section 4 / section 10 coverage audit.
# Usage: scripts/check-sow-linux-quality-audit.sh [--parts DIR | FILE]
# Default FILE: docs/sow-linux-quality-audit.md of the repository this script
# lives in. --parts DIR checks the *.md files of DIR (sorted by name) as one
# document; findings name the part file and line. The heading check (8) runs
# only in full-document mode.
# Prints "file:line: reason" and exits 1 on findings, 2 on usage errors, else 0.
# See check-sow-linux-quality-audit-README.md.

here=$(cd "$(dirname "$0")" && pwd) || exit 2
root=$(cd "$here/.." && pwd) || exit 2
usage() { echo "usage: $0 [--parts DIR | FILE]" >&2; exit 2; }

parts=0
case ${1:-} in
    --parts)
        [ $# -eq 2 ] || usage
        [ -d "$2" ] || { echo "$0: not a directory: $2" >&2; exit 2; }
        parts=1
        dir=${2%/}
        set --
        for f in "$dir"/*.md; do [ -f "$f" ] && set -- "$@" "$f"; done
        [ $# -gt 0 ] || { echo "$0: no *.md files in $dir" >&2; exit 2; }
        ;;
    -*) usage ;;
    *)
        [ $# -le 1 ] || usage
        [ $# -eq 1 ] || set -- "$root/docs/sow-linux-quality-audit.md"
        [ -f "$1" ] || { echo "$0: not a file: $1" >&2; exit 2; }
        ;;
esac

out=$(awk -v ROOT="$root" -v PARTS="$parts" '
function trim(s) { gsub(/^[ \t]+|[ \t\r]+$/, "", s); return s }
function bad(msg) { printf "%s:%d: %s\n", FILENAME, FNR, msg; found = 1 }
function exists(p) { return system("test -e \047" ROOT "/" p "\047") == 0 }
function hasfn(p, n) {
    return system("grep -Fq \047fn " n "\047 \047" ROOT "/" p "\047") == 0
}
function checkpath(tok,   p, n, i) {
    p = tok; n = ""
    i = index(p, "::")
    if (i > 0) { n = substr(p, i + 2); p = substr(p, 1, i - 1) }
    else sub(/:[0-9]+(-[0-9]+)?$/, "", p)
    if (p ~ /\047/ || p ~ /^\//) { bad("Where met path is not repo-relative: " p); return }
    if (!exists(p)) { bad("Where met path does not exist: " p); return }
    if (n != "" && p ~ /\.rs$/) {
        sub(/\(\)$/, "", n)
        while ((i = index(n, "::")) > 0) n = substr(n, i + 2)
        if (n !~ /^[A-Za-z0-9_]+$/ || !hasfn(p, n))
            bad("Where met: fn " n " not found in " p)
    }
}
BEGIN {
    HEADER = "| ID | Requirement | Where met | Status | Tag | Gap covered by |"
    n = split("4.1-1 4.1-2 4.1-3 4.1-4 4.1-5a 4.1-5b 4.1-5c 4.1-5d 4.1-5e 4.1-5f 4.1-6 4.1-I1 4.1-I2 4.2-1 4.2-2 4.2-3 10-1a 10-1b 10-1c 10-1d 10-1e 10-1f 10-2a 10-2b 10-3a 10-3b 10-3c 10-3d 10-3e 10-3f 10-4a 10-4b 10-4c 10-4d 10-4e 10-4f 10-5 10-6a 10-6b 10-6c 10-6d 10-6e 10-6f 10-6g 10-6h 10-CI", req, " ")
    for (i = 1; i <= n; i++) want[req[i]] = 1
    nreq = n
    prevtbl = 0
}
FNR == 1 { prevtbl = 0; tblhdr = ""; if (!first) first = FILENAME }
/^## Proposed edits \(not made\)[ \t\r]*$/ { heading = 1 }
{
    line = $0; sub(/\r$/, "", line)
    if (line !~ /^[ \t]*\|/) { prevtbl = 0; next }
    if (!prevtbl) tblhdr = trim(line)
    prevtbl = 1
    t = line; gsub(/\\\|/, "\001", t)
    nf = split(t, c, "|")
    id = trim(c[2])
    if (id !~ /^(4\.[0-9]+|10)-[A-Za-z0-9]+$/) next
    if (id in seen) bad("duplicate row ID " id " (first at " seen[id] ")")
    else seen[id] = FILENAME ":" FNR
    if (!(id in want)) bad("unknown row ID " id)
    if (tblhdr != HEADER) bad("row " id " not under the required table header")
    if (nf - 2 != 6) { bad("row " id " has " (nf - 2) " cells, want 6"); next }
    where = trim(c[4]); st = trim(c[5]); tag = trim(c[6]); gap = trim(c[7])
    if (st !~ /^(met on host|met on board|partial|not met|out of scope by design)$/)
        bad("row " id " status not one of: met on host, met on board, partial, not met, out of scope by design")
    if (tag !~ /^(observed [0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]|read from source|inferred|not measured)/)
        bad("row " id " tag does not begin with observed YYYY-MM-DD, read from source, inferred or not measured")
    if (st == "met on board") {
        if (tag !~ /^observed [0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]/)
            bad("row " id " met on board needs Tag observed YYYY-MM-DD")
        if (where !~ /`docs\/[^`]*`/)
            bad("row " id " met on board needs a backticked docs/ path in Where met")
    }
    if (st == "partial" || st == "not met") {
        if (gap !~ /[A-Z][A-Z0-9]*-[0-9][0-9]/ && gap !~ /plan [0-9]+/ && gap !~ /proposed:/)
            bad("row " id " " st " needs Gap covered by: an ID like X-06, plan N or proposed:")
    }
    w = where
    while (match(w, /`[^`]*`/)) {
        tok = substr(w, RSTART + 1, RLENGTH - 2)
        w = substr(w, RSTART + RLENGTH)
        if (tok ~ /\// && tok !~ /^https?:/) {
            if (tok ~ /[ \t]/) bad("Where met token with space is not a path: " tok)
            else checkpath(tok)
        }
    }
}
END {
    if (!first) exit
    FILENAME = first; FNR = 1
    for (i = 1; i <= nreq; i++)
        if (!(req[i] in seen)) bad("missing row ID " req[i])
    if (!PARTS && !heading) bad("missing heading ## Proposed edits (not made)")
}' "$@") || exit 2
if [ -n "$out" ]; then
    printf '%s\n' "$out"
    exit 1
fi
exit 0
