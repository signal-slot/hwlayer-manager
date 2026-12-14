#!/bin/sh
# Check a dated board-regression page and its baseline.
# Usage: sh scripts/check-board-regression-page.sh <docs/board-regression-BOARD-YYYY-MM-DD.md>
# Output: 'ok' or one 'fail <file>:<line>: <reason>' line per problem.
# Exit 0 ok, 1 fail, 2 usage error. See check-board-regression-page-README.md.
# The secret patterns follow scripts/check-no-board-secrets.sh (copied, not
# shared: that script is not changed).

[ $# -eq 1 ] || { echo "usage: check-board-regression-page.sh <page.md>" >&2; exit 2; }
f=$1
case $f in -*) echo "usage: check-board-regression-page.sh <page.md>" >&2; exit 2 ;; esac
[ -f "$f" ] && [ -r "$f" ] || { echo "check-board-regression-page.sh: cannot read $f" >&2; exit 2; }

out=$(mktemp "${TMPDIR:-.}/cbrp.XXXXXX") || exit 2
trap 'rm -f "$out"' EXIT HUP INT TERM
fail() { printf 'fail %s:%s: %s\n' "$f" "$1" "$2" >>"$out"; }

# Exemption: a page whose six A1-A6 rows all have 'not run' in every Log, Picture
# and Trace cell records a session where nothing ran, so there is nothing to
# baseline. Such a page needs no .baseline; all other checks still apply.
nothing_run=$(awk '
function trim(s) { gsub(/^[ \t]+|[ \t]+$/, "", s); return s }
{ sub(/\r$/, "") }
/^[ \t]*\|/ {
    line = $0; sub(/^[ \t]*\|/, "", line); sub(/\|[ \t]*$/, "", line)
    n = split(line, c, "|")
    for (i = 1; i <= n; i++) c[i] = trim(c[i])
    if (!hdr) {
        lo = tolower(line)
        if (lo ~ /log/ && lo ~ /picture/ && lo ~ /trace/) {
            hdr = 1
            for (i = 1; i <= n; i++) {
                h = tolower(c[i])
                if (h ~ /log/ && !lc) lc = i
                else if (h ~ /picture/ && !pc) pc = i
                else if (h ~ /trace/ && !tc) tc = i
            }
        }
        next
    }
    if (c[1] ~ /^A[1-6]([^0-9A-Za-z]|$)/) {
        r = substr(c[1], 1, 2)
        if (r in seen) bad = 1
        seen[r] = 1
        if (!(lc && pc && tc)) bad = 1
        split(lc " " pc " " tc, ix, " ")
        for (k = 1; k <= 3; k++) if (!(ix[k] <= n) || tolower(c[ix[k]]) !~ /^not run([^A-Za-z]|$)/) bad = 1
    }
}
END {
    cnt = 0
    for (i = 1; i <= 6; i++) if (("A" i) in seen) cnt++
    print (hdr && !bad && cnt == 6) ? "yes" : "no"
}' "$f")

# (1) file name and baseline
base=${f##*/}
dir=${f%"$base"}
case $base in
board-regression-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md)
    stem=${base%.md}
    stem=${stem#board-regression-}
    date=${stem#"${stem%??????????}"}
    board=${stem%-"$date"}
    case $board in
    '' | *[!A-Za-z0-9_-]*) fail 1 "bad board name in file name" ;;
    *)
        [ "$nothing_run" = yes ] || [ -f "${dir}board-regression/$board-$date.baseline" ] ||
            fail 1 "baseline ${dir}board-regression/$board-$date.baseline not found"
        ;;
    esac
    ;;
*) fail 1 "file name does not match board-regression-<board>-<YYYY-MM-DD>.md" ;;
esac

# (2)+(3) table rows A1-A6 and tagged verdict cells
awk -v F="$f" '
function trim(s) { gsub(/^[ \t]+|[ \t]+$/, "", s); return s }
function fail(n, why) { printf "fail %s:%d: %s\n", F, n, why }
{ sub(/\r$/, "") }
/^[ \t]*\|/ {
    line = $0; sub(/^[ \t]*\|/, "", line); sub(/\|[ \t]*$/, "", line)
    n = split(line, c, "|")
    for (i = 1; i <= n; i++) c[i] = trim(c[i])
    if (!hdr) {
        lo = tolower(line)
        if (lo ~ /log/ && lo ~ /picture/ && lo ~ /trace/) {
            hdr = NR
            for (i = 1; i <= n; i++) {
                h = tolower(c[i])
                if (h ~ /log/ && !lc) lc = i
                else if (h ~ /picture/ && !pc) pc = i
                else if (h ~ /trace/ && !tc) tc = i
            }
        }
        next
    }
    if (c[1] ~ /^A[1-6]([^0-9A-Za-z]|$)/) {
        r = substr(c[1], 1, 2)
        if (r in seen) { fail(NR, "duplicate row " r); next }
        seen[r] = 1
        ix[1] = lc; ix[2] = pc; ix[3] = tc
        nm[1] = "log"; nm[2] = "picture"; nm[3] = "trace"
        for (k = 1; k <= 3; k++) {
            v = (ix[k] && ix[k] <= n) ? c[ix[k]] : ""
            if (v !~ /observed [0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]|read from source|inferred|not measured/)
                fail(NR, "row " r " " nm[k] " cell has no tag (observed <date>, read from source, inferred, not measured)")
        }
    }
}
END {
    if (!hdr) fail(1, "no table with log, picture and trace columns")
    else if (!(lc && pc && tc)) fail(hdr, "table needs separate log, picture and trace columns")
    for (i = 1; i <= 6; i++) if (!(("A" i) in seen)) fail(1, "no table row for A" i)
}' "$f" >>"$out"

# (4) commit, kernel, never-count statement
grep -Eiq 'commit[^|]*(^|[^0-9A-Fa-f])[0-9a-f]{7,40}($|[^0-9A-Fa-f])' "$f" ||
    fail 1 "page does not name the tested commit (7-40 hex chars after 'commit')"
grep -Eiq 'kernel[^0-9]*[0-9]+\.[0-9]+' "$f" || fail 1 "page does not name the kernel version"
grep -Ei 'never' "$f" | grep -Ei 'count' | grep 'M1' | grep 'M2' | grep -q 'M3' ||
    fail 1 "page does not say the runs never count toward M1, M2 or M3"

# (5) board secrets
scan() { # kind regex [exclude-regex]
    grep -nE -e "$2" "$f" | { if [ -n "$3" ]; then grep -vE "$3" || :; else cat; fi; } |
    while IFS= read -r l; do fail "${l%%:*}" "$1 found"; done
}
tty_re='/dev/(tty[A-Za-z0-9_]+([^A-Za-z0-9_<$'
tty_re="$tty_re"'{]|$)|serial/)'
scan "IPv4 address" '(^|[^0-9.])([0-9]{1,3}\.){3}[0-9]{1,3}($|[^0-9])' ':.*(0\.0\.0\.0|127\.0\.0\.1)'
scan "MAC address" '(^|[^0-9A-Fa-f:-])(([0-9A-Fa-f]{2}:){5}|([0-9A-Fa-f]{2}-){5})[0-9A-Fa-f]{2}($|[^0-9A-Fa-f:-])'
scan "serial/tty path" "$tty_re" '/dev/ttyRPMSG'
sed -E 's#actions/[A-Za-z0-9_.-]+@v[0-9][A-Za-z0-9.]*# #g;
s#(^|[^A-Za-z0-9_])(user@host|repo@commit)([^A-Za-z0-9_.-]|$)# #g;
s#(^|[^A-Za-z0-9_.-])(getty|serial-getty|autovt)@tty[A-Za-z0-9_]*([^A-Za-z0-9_.-]|$)# #g;
s#[A-Za-z0-9_.-]+@example\.(com|org|net|invalid)# #g;
s#[0-9]+x[0-9]+@[0-9]+(\.[0-9]+)?# #g;
s#@[0-9a-f]{7,40}([^A-Za-z0-9_.-]|$)# #g' "$f" |
    grep -nE '[A-Za-z0-9_][A-Za-z0-9._-]*@[A-Za-z][A-Za-z0-9-]*' |
    { grep -viE 'git@github\.com|noreply' || :; } |
    while IFS= read -r l; do fail "${l%%:*}" "user@host found"; done

if [ -s "$out" ]; then
    sort -u "$out"
    exit 1
fi
echo ok
