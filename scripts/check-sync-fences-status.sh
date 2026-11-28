#!/bin/sh
# Check that docs/sync-fences.md gives a status for sections 3 to 7.
# Usage: scripts/check-sync-fences-status.sh [FILE]
# Default file: docs/sync-fences.md of the repository this script lives in.
# Each "## 3" .. "## 7" heading must be followed (before the next "## "
# heading) by a line "Status: VALUE" (markdown bold and a trailing period are
# ignored). VALUE, lower-cased, must be one of:
#   not implemented
#   implemented (host)
#   implemented (vkms)
#   implemented (host, vkms)
#   answered (source)
#   partly implemented (host)
#   partly implemented (vkms)
#   partly implemented (host, vkms)
# A status line that mentions hardware, measured, board, or M1/M2/M3 fails.
# Prints one line per section: "section N: ok|FAIL: reason".
# Exit 1 on any FAIL, 2 on usage errors, else 0.

here=$(cd "$(dirname "$0")" && pwd) || exit 2
case $1 in -*) echo "usage: $0 [FILE]" >&2; exit 2 ;; esac
if [ $# -gt 0 ]; then f=$1; else f=$here/../docs/sync-fences.md; fi
[ -f "$f" ] || { echo "$0: not a file: $f" >&2; exit 2; }

out=$(awk '
function report(n,   v, raw) {
    if (!(n in seen)) { printf "section %d: FAIL: heading missing\n", n; bad = 1; return }
    if (!(n in raw_st)) { printf "section %d: FAIL: no Status: line\n", n; bad = 1; return }
    raw = raw_st[n]
    if (tolower(raw) ~ /hardware|measured|board|(^|[^a-z0-9])m[123]([^a-z0-9]|$)/) {
        printf "section %d: FAIL: forbidden claim in status: %s\n", n, raw; bad = 1; return
    }
    v = tolower(raw); gsub(/\*/, "", v); gsub(/^[ \t]+|[ \t.]+$/, "", v)
    if (v ~ /^(not implemented|answered \(source\)|(partly )?implemented \((host|vkms|host, vkms)\))$/)
        printf "section %d: ok: %s\n", n, v
    else { printf "section %d: FAIL: status not in vocabulary: %s\n", n, raw; bad = 1 }
}
/^## / {
    cur = 0
    if (match($0, /^## [0-9]+[.) ]/)) {
        n = substr($0, 4, RLENGTH - 3) + 0
        if (n >= 3 && n <= 7) { cur = n; seen[n] = 1 }
    }
    next
}
cur && !(cur in raw_st) && /^[ \t]*(\*\*)?Status:(\*\*)?[ \t]/ {
    s = $0
    sub(/^[ \t]*(\*\*)?Status:(\*\*)?[ \t]*/, "", s)
    raw_st[cur] = s
}
END { for (n = 3; n <= 7; n++) report(n); exit bad }
' "$f")
rc=$?
printf '%s\n' "$out"
[ $rc -eq 0 ] || exit 1
