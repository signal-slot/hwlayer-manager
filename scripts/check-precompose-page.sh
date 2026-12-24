#!/bin/sh
# Check the dated Armadillo-X2 pre-composition board page.
# Usage: sh scripts/check-precompose-page.sh <docs/board-regression-armadillo-x2-precompose-YYYY-MM-DD.md>
# Output: 'ok' or one 'fail <file>:<line>: <reason>' line per problem.
# Exit 0 ok, 1 fail, 2 usage error. See check-precompose-page-README.md.
# Not a wrapper of check-board-regression-page.sh: that script wants a table of
# A1-A6 cells, a baseline file and a commit/kernel line, none of which this page shape has.

[ $# -eq 1 ] || { echo "usage: check-precompose-page.sh <page.md>" >&2; exit 2; }
f=$1
case $f in -*) echo "usage: check-precompose-page.sh <page.md>" >&2; exit 2 ;; esac
[ -f "$f" ] && [ -r "$f" ] || { echo "check-precompose-page.sh: cannot read $f" >&2; exit 2; }

out=$(mktemp "${TMPDIR:-.}/cpp.XXXXXX") || exit 2
trap 'rm -f "$out"' EXIT HUP INT TERM
fail() { printf 'fail %s:%s: %s\n' "$f" "$1" "$2" >>"$out"; }

# (1) file name date, title date
base=${f##*/}
date_re='[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'
fdate=
case $base in
board-regression-armadillo-x2-precompose-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md)
    fdate=${base%.md}
    fdate=${fdate#board-regression-armadillo-x2-precompose-}
    ;;
*) fail 1 "file name does not match board-regression-armadillo-x2-precompose-<YYYY-MM-DD>.md" ;;
esac
title=$(grep -n -m1 '^# ' "$f")
if [ -z "$title" ]; then
    fail 1 "no title line ('# ...')"
elif [ -n "$fdate" ]; then
    tl=${title%%:*}
    printf '%s\n' "$title" | grep -Eq "(^|[^0-9])$fdate([^0-9]|\$)" ||
        fail "$tl" "title has no date equal to the file name date $fdate"
    td=$(printf '%s\n' "${title#*:}" | grep -Eo "$date_re" | grep -vx "$fdate" | head -n 1)
    [ -z "$td" ] || fail "$tl" "title carries a second date $td that differs from the file name date"
fi

# (2) six ROW lines, once each
for r in 1 2 3 4 5 6; do
    c=$(grep -Ec "^ROW A$r log=[^ ]+ picture=[^ ]+ trace=[^ ]+ row=[^ ]+[[:space:]]*$" "$f")
    [ "$c" -eq 1 ] || fail 1 "expected exactly one 'ROW A$r log=... picture=... trace=... row=...' line, found $c"
done
grep -nE '^ROW ' "$f" | grep -Ev '^[0-9]+:ROW A[1-6] log=[^ ]+ picture=[^ ]+ trace=[^ ]+ row=[^ ]+[[:space:]]*$' |
    while IFS= read -r l; do fail "${l%%:*}" "malformed ROW line"; done

# (3) statements
grep -Fq 'never counts toward M1, M2 or M3' "$f" ||
    fail 1 "page lacks the sentence 'never counts toward M1, M2 or M3'"
grep -Ei 'composed frame' "$f" | grep -Eiq 'not (a )?hardware composition|is not hardware' ||
    fail 1 "page does not say that a composed frame is not hardware composition"

# (4) blend-time table: a caption line naming blend with a tag, and a table with a blend column
cap=$(grep -nEi '^[[:space:]]*(\*\*|_|\*)?table[^|]*blend' "$f" | head -n 1)
if [ -z "$cap" ]; then
    fail 1 "no blend-time table caption (a line starting 'Table' that names blend)"
else
    printf '%s\n' "${cap#*:}" | grep -Eq "observed $date_re|not measured" ||
        fail "${cap%%:*}" "blend-time caption has neither 'observed <date>' nor 'not measured'"
fi
grep -E '^[[:space:]]*\|' "$f" | grep -Ei 'blend' | grep -Eiq 'pixel|frame' ||
    fail 1 "no table with a blend time column (per pixel or per frame)"

# (5) privacy
scan() { # kind regex
    grep -nE -e "$2" "$f" | while IFS= read -r l; do fail "${l%%:*}" "$1 found"; done
}
scan "IPv4 address" '(^|[^0-9.])([0-9]{1,3}\.){3}[0-9]{1,3}($|[^0-9])'
scan "host name *.local" '[A-Za-z0-9_-]\.local($|[^A-Za-z0-9_-])'
scan "host name *.ts.net" '[A-Za-z0-9_-]\.ts\.net($|[^A-Za-z0-9_-])'
scan "/dev/tty path" '/dev/tty'

if [ -s "$out" ]; then
    sort -u "$out"
    exit 1
fi
echo ok
