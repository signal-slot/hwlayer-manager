#!/bin/sh
# Mechanical check of a dated Linux board results doc (A1-A6 per board).
# Usage: scripts/check-linux-board-results.sh [--board NAME]... FILE
# Default boards: NanoPC-T6, RPi5, reTerminal. Rules and layout:
# scripts/check-linux-board-results-README.md.
# Prints "FILE:LINE: [board NAME] reason" per problem; exit 1 on findings,
# 2 on usage errors. Row structure (verdict, host time, tag) is delegated to
# scripts/check-board-results.sh; this script adds the board list, the
# SKIPPED/BLOCKED-reason rules and the stricter disclaimer.

here=$(cd "$(dirname "$0")" && pwd) || exit 2
usage() { echo "usage: $0 [--board NAME]... FILE" >&2; exit 2; }

boards=
file=
while [ $# -gt 0 ]; do
    case $1 in
        --board) [ $# -ge 2 ] || usage
                 case $2 in ''|-*) usage ;; esac
                 boards="$boards$2
"
                 shift 2 ;;
        -*) usage ;;
        *) [ -z "$file" ] || usage; file=$1; shift ;;
    esac
done
[ -n "$file" ] || usage
[ -f "$file" ] || { echo "$0: not a file: $file" >&2; exit 2; }
[ -n "$boards" ] || boards='NanoPC-T6
RPi5
reTerminal
'

sub=$(sh "$here/check-board-results.sh" "$file" 2>&1)
rc=$?
[ "$rc" -le 1 ] || { echo "$0: check-board-results.sh failed ($rc): $sub" >&2; exit 2; }

out=$( { printf '%s\n' "$boards"; printf '@@SUB\n%s\n' "$sub"; printf '@@FILE\n'; cat "$file"; } |
awk -v F="$file" '
function trim(s) { gsub(/^[ \t\r]+|[ \t\r]+$/, "", s); return s }
/^@@SUB$/ && mode == 0 { mode = 1; next }
mode == 0 { if (trim($0) != "") want[++nw] = trim($0); next }
/^@@FILE$/ && mode == 1 { mode = 2; next }
mode == 1 { if ($0 != "") subl[++ns] = $0; next }
{
    n++
    l = tolower($0)
    if (l ~ /portability evidence/ && l ~ /never count toward m1, m2 or m3/) disc = 1
    if ($0 ~ /^#+[ \t]/) {
        board = ""
        if ($0 ~ /^##[ \t]+Board:[ \t]*[^ \t]/) {
            board = trim(substr($0, index($0, ":") + 1))
            have[tolower(board)] = 1
        }
    }
    bof[n] = board
    if (board != "" && $0 ~ /^[ \t]*\|/) {
        s = trim($0); sub(/^\|/, "", s); sub(/\|$/, "", s)
        split(s, c, "|")
        if (trim(c[1]) ~ /^A[0-9]+$/) {
            v = trim(c[2])
            if (v == "SKIPPED")
                printf "%s:%d: [board %s] row %s: verdict SKIPPED is not allowed (PASS, FAIL or BLOCKED)\n", F, n, board, trim(c[1])
            if (v == "BLOCKED" && trim(c[5]) == "")
                printf "%s:%d: [board %s] row %s: BLOCKED without a reason\n", F, n, board, trim(c[1])
        }
    }
}
END {
    for (i = 1; i <= nw; i++)
        if (!have[tolower(want[i])])
            printf "%s:1: [board %s] no section \"## Board: %s\"\n", F, want[i], want[i]
    for (i = 1; i <= ns; i++) {
        if (subl[i] ~ /missing disclaimer|no board section/) continue
        ln = subl[i]; sub(/^[^:]*:/, "", ln); sub(/:.*/, "", ln); ln += 0
        if (subl[i] ~ /board "/) {
            m = subl[i]; sub(/: board "/, ": [board ", m); sub(/": /, "] ", m); print m
        } else if (ln in bof && bof[ln] != "") {
            m = subl[i]; sub(/^[^:]*:[0-9]+: /, "", m)
            printf "%s:%d: [board %s] %s\n", F, ln, bof[ln], m
        } else print subl[i]
    }
    if (!disc)
        printf "%s:1: missing disclaimer (a line with \"portability evidence\" and \"never count toward M1, M2 or M3\")\n", F
}')
if [ -n "$out" ]; then
    printf '%s\n' "$out"
    exit 1
fi
exit 0
