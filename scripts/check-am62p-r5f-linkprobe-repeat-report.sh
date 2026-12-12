#!/bin/sh
# Check the dated link-probe repeat addendum report
# docs/am62p-r5f-link-probe-repeat-run-report-YYYY-MM-DD.md.
# Usage: sh scripts/check-am62p-r5f-linkprobe-repeat-report.sh [REPORT ...]
# No argument: every docs/am62p-r5f-link-probe-repeat-run-report-*.md (passes
# when there is none). Output per file: "ok FILE" or "fail FILE: reason".
# Exit 0 all ok, 1 any fail, 2 usage. See the README of this script.

here=$(cd "$(dirname "$0")" && pwd) || exit 2
case ${1:-} in -*) echo "usage: check-am62p-r5f-linkprobe-repeat-report.sh [REPORT ...]" >&2; exit 2 ;; esac

if [ $# -eq 0 ]; then
    for g in "$here"/../docs/am62p-r5f-link-probe-repeat-run-report-*.md; do
        [ -e "$g" ] && set -- "$@" "$g"
    done
    if [ $# -eq 0 ]; then
        echo "ok: no am62p-r5f-link-probe-repeat-run-report-*.md to check"
        exit 0
    fi
fi

valid_date() { # YYYY-MM-DD
    y=${1%%-*}; r=${1#*-}; m=${r%%-*}; d=${r#*-}
    case $m in 01|03|05|07|08|10|12) max=31 ;; 04|06|09|11) max=30 ;;
    02) if [ $((y % 4)) -eq 0 ] && { [ $((y % 100)) -ne 0 ] || [ $((y % 400)) -eq 0 ]; }
        then max=29; else max=28; fi ;;
    *) return 1 ;; esac
    case $d in 0[1-9]|[12][0-9]|3[01]) ;; *) return 1 ;; esac
    d=${d#0}
    [ "$d" -le "$max" ]
}

rc=0
for f in "$@"; do
    if [ ! -f "$f" ] || [ ! -r "$f" ]; then
        echo "fail $f: cannot read file"
        rc=1
        continue
    fi
    base=${f##*/}
    date=
    case $base in
    am62p-r5f-link-probe-repeat-run-report-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md)
        stem=${base%.md}
        date=${stem#"${stem%??????????}"}
        ;;
    esac
    probs=
    if [ -z "$date" ]; then
        probs="file name is not am62p-r5f-link-probe-repeat-run-report-YYYY-MM-DD.md
"
    elif ! valid_date "$date"; then
        probs="file name date $date is not a valid calendar date
"
    fi
    out=$(awk -v D="$date" '
    { sub(/\r$/, "") }
    /^[ \t]*(```|~~~)/ {
        if (!inblk) {
            inblk = 1
            tag = (prevnb != "" && D != "" && index(prevnb, "observed " D)) || (D != "" && index($0, "observed " D))
            res = 0; sc = 0; mw = 0
            startl = NR
        } else {
            inblk = 0
            if (res || sc) {
                runs++
                if (!res) printf "line %d: run block has no RESULT line\n", startl
                if (!sc) printf "line %d: run block has no SCENE 10 line\n", startl
                else if (!mw) printf "line %d: SCENE 10 line has no \"mid-write <n>\" count\n", startl
                if (!tag && D != "") printf "line %d: run block not tagged \"observed %s\"\n", startl, D
            }
        }
        next
    }
    { if ($0 ~ /[^ \t]/) prevnb = $0 }
    inblk {
        if ($0 ~ /(^|[ \t])RESULT (PASS|FAIL)/) res++
        if ($0 ~ /SCENE 10([^0-9]|$)/) {
            sc++
            if ($0 ~ /mid-write [0-9]+/) mw++
        }
    }
    END {
        if (inblk) print "unterminated code block"
        if (runs < 5) printf "%d run blocks (RESULT and SCENE 10 lines), need at least 5\n", runs
    }' "$f")
    [ -n "$out" ] && probs="$probs$out
"
    if ! grep -Fq 'am62p-r5f-link-probe-run-report-2026-12-12.md' "$f"; then
        probs="${probs}no link to am62p-r5f-link-probe-run-report-2026-12-12.md
"
    fi
    tz=$(sh "$here/check-torizon-final.sh" "$f" 2>&1) || probs="$probs${tz#fail $f: }
"
    if grep -Eq '(^|[^0-9.])[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}([^0-9]|$)' "$f"; then
        probs="${probs}contains an IPv4 address
"
    fi
    if grep -Eq '/dev/tty[A-Za-z0-9_]' "$f"; then
        probs="${probs}contains a /dev/tty* path
"
    fi
    if grep -E 'BOOT_ID' "$f" | grep -Evq 'BOOT_ID[ \t:=]*(<omitted>)?[ \t`*]*$'; then
        probs="${probs}BOOT_ID with a value other than <omitted>
"
    fi
    if [ -n "$probs" ]; then
        printf '%s' "$probs" | while IFS= read -r l; do [ -n "$l" ] && echo "fail $f: $l"; done
        rc=1
    else
        echo "ok $f"
    fi
done
exit $rc
