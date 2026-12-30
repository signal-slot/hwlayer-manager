#!/bin/sh
# Check a dated pre-composition page. Two shapes, chosen by the file name:
#   board-regression-armadillo-x2-precompose-YYYY-MM-DD.md  (rows A1-A6 on the X2)
#   precompose-bench-<board>-YYYY-MM-DD.md                  (a precompose-bench run, docs/observed/)
# Usage: sh scripts/check-precompose-page.sh <page.md>
# Output: 'ok' or one 'fail <file>:<line>: <reason>' line per problem.
# Exit 0 ok, 1 fail, 2 usage error. See check-precompose-page-README.md.
# Not a wrapper of check-board-regression-page.sh: that script wants a table of
# A1-A6 cells, a baseline file and a commit/kernel line, none of which these page shapes have.

[ $# -eq 1 ] || { echo "usage: check-precompose-page.sh <page.md>" >&2; exit 2; }
f=$1
case $f in -*) echo "usage: check-precompose-page.sh <page.md>" >&2; exit 2 ;; esac
[ -f "$f" ] && [ -r "$f" ] || { echo "check-precompose-page.sh: cannot read $f" >&2; exit 2; }

out=$(mktemp "${TMPDIR:-.}/cpp.XXXXXX") || exit 2
trap 'rm -f "$out"' EXIT HUP INT TERM
fail() { printf 'fail %s:%s: %s\n' "$f" "$1" "$2" >>"$out"; }

# (1) file name date and shape, title date
base=${f##*/}
date_re='[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'
fdate=
shape=x2
case $base in
board-regression-armadillo-x2-precompose-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md)
    fdate=${base%.md}
    fdate=${fdate#board-regression-armadillo-x2-precompose-}
    ;;
*)
    if printf '%s\n' "$base" | grep -Eq "^precompose-bench-[a-z0-9-]+-$date_re\\.md\$"; then
        shape=bench
        fdate=${base%.md}
        fdate=${fdate#"${fdate%??????????}"}
    else
        fail 1 "file name does not match board-regression-armadillo-x2-precompose-<YYYY-MM-DD>.md or precompose-bench-<board>-<YYYY-MM-DD>.md"
    fi
    ;;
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

# (2) six ROW lines, once each (X2 board-regression shape only)
if [ "$shape" = x2 ]; then
    for r in 1 2 3 4 5 6; do
        c=$(grep -Ec "^ROW A$r log=[^ ]+ picture=[^ ]+ trace=[^ ]+ row=[^ ]+[[:space:]]*$" "$f")
        [ "$c" -eq 1 ] || fail 1 "expected exactly one 'ROW A$r log=... picture=... trace=... row=...' line, found $c"
    done
    grep -nE '^ROW ' "$f" | grep -Ev '^[0-9]+:ROW A[1-6] log=[^ ]+ picture=[^ ]+ trace=[^ ]+ row=[^ ]+[[:space:]]*$' |
        while IFS= read -r l; do fail "${l%%:*}" "malformed ROW line"; done
fi

# (3) statements
grep -Fq 'never counts toward M1, M2 or M3' "$f" ||
    fail 1 "page lacks the sentence 'never counts toward M1, M2 or M3'"
if [ "$shape" = x2 ]; then
    grep -Ei 'composed frame' "$f" | grep -Eiq 'not (a )?hardware composition|is not hardware' ||
        fail 1 "page does not say that a composed frame is not hardware composition"
fi

# (4) blend-time table: a caption line naming blend with a tag (both shapes), and,
# on the X2 shape, a table with a blend column
cap=$(grep -nEi '^[[:space:]]*(\*\*|_|\*)?table[^|]*blend' "$f" | head -n 1)
if [ -z "$cap" ]; then
    fail 1 "no blend-time table caption (a line starting 'Table' that names blend)"
else
    printf '%s\n' "${cap#*:}" | grep -Eq "observed $date_re|not measured" ||
        fail "${cap%%:*}" "blend-time caption has neither 'observed <date>' nor 'not measured'"
fi
if [ "$shape" = x2 ]; then
    grep -E '^[[:space:]]*\|' "$f" | grep -Ei 'blend' | grep -Eiq 'pixel|frame' ||
        fail 1 "no table with a blend time column (per pixel or per frame)"
fi

# (5) precompose-bench shape: tags, the shadow path, the run conditions
if [ "$shape" = bench ]; then
    grep -Eq "observed $date_re" "$f" || fail 1 "page never uses the tag 'observed <YYYY-MM-DD>'"
    grep -Fq 'inferred' "$f" || fail 1 "page never uses the tag 'inferred'"
    grep -Fq 'not measured' "$f" || fail 1 "page never uses the tag 'not measured'"
    { grep -E '^[[:space:]]*\|' "$f" | grep -Eiq 'shadow'; } ||
        { grep -Ei 'shadow' "$f" | grep -Fq 'not measured'; } ||
        fail 1 "page names path=shadow in no table and has no line saying shadow is not measured"
    # a value: a known governor name or a `quoted` value; else 'not measured'
    grep -Ei 'governor' "$f" |
        grep -Eiq 'not measured|performance|ondemand|schedutil|powersave|userspace|conservative|`[^`]+`' ||
        fail 1 "no line recording the cpufreq governor (a value or 'not measured')"
    # a value: a number with a unit (C, degC, °C, millidegree) or a `quoted` value
    grep -Ei 'temperature' "$f" |
        grep -Eiq 'not measured|[0-9][[:space:]]*(°|deg|m?c([^a-z]|$)|millidegree)|`[^`]+`' ||
        fail 1 "no line recording the SoC temperature (a value or 'not measured')"
    grep -Ei 'mapping attribute' "$f" |
        grep -Eiq 'not measured|write-combin|uncached|non-cacheable|cacheable|cached|`[^`]+`' ||
        fail 1 "no line recording the dumb-buffer mapping attribute (a value or 'not measured')"
    # (5b) only for a page that names a one-frame path; shadow-frame is also the
    # start of shadow-frame-heapsrc and shadow-frame-copysrc
    if grep -Fq 'shadow-frame' "$f"; then
        { grep -E '^[[:space:]]*\|' "$f" | grep -Fq 'shadow-frame'; } ||
            fail 1 "page names shadow-frame but no table line names it"
        grep -i 'frame period' "$f" | grep -Eq '[0-9][[:space:]]*ms([^A-Za-z]|$)' ||
            fail 1 "page names shadow-frame but has no 'frame period' line with a number in ms"
        # a 'fit' line that names a size (or none/all/every/no size), or 'not measured' about it
        { grep -Ei '(^|[^a-z])fits?([^a-z]|$)' "$f" |
            grep -Eiq '[0-9]+x[0-9]+|(^|[^a-z])(none|(all|every|no)( [a-z]+)? sizes?)([^a-z]|$)'; } ||
            { grep -Ei 'shadow-frame|frame period|(^|[^a-z])fits?([^a-z]|$)' "$f" | grep -Fq 'not measured'; } ||
            fail 1 "page names shadow-frame but does not say which overlay sizes fit (or 'not measured')"
    fi
    # (5c) every gap named as gap_us=<n> (the header field of a paced log) labels a table
    grep -Eo 'gap_us=[0-9]+' "$f" | sort -u | while IFS= read -r g; do
        grep -Ei '^[[:space:]]*(\*\*|_|\*)?table' "$f" | grep -Eq "$g([^0-9]|\$)" ||
            fail 1 "page names $g but no table caption (a line starting 'Table') carries it"
    done
fi

# (6) privacy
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
