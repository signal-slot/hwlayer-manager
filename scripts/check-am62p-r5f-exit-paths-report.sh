#!/bin/sh
# Check the dated AM62P R5F run-script exit-paths run report
# docs/am62p-r5f-exit-paths-run-report-YYYY-MM-DD.md.
# Usage: sh scripts/check-am62p-r5f-exit-paths-report.sh [REPORT ...]
# No argument: every docs/am62p-r5f-exit-paths-run-report-*.md (none: ok).
# Output per file: 'ok <file>' or 'fail <file>: <reason>'. Exit 0 all ok,
# 1 any fail, 2 usage. See check-am62p-r5f-exit-paths-report-README.md.

here=$(cd "$(dirname "$0")" && pwd) || exit 2
root=$(cd "$here/.." && pwd)
case ${1:-} in -*) echo "usage: check-am62p-r5f-exit-paths-report.sh [REPORT ...]" >&2; exit 2 ;; esac

if [ $# -eq 0 ]; then
    found=0
    for f in "$root"/docs/am62p-r5f-exit-paths-run-report-*.md; do
        [ -e "$f" ] || continue
        found=1
        set -- "$@" "$f"
    done
    if [ $found -eq 0 ]; then
        echo "ok: no am62p-r5f-exit-paths-run-report-*.md yet"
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
    am62p-r5f-exit-paths-run-report-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md)
        stem=${base%.md}
        date=${stem#"${stem%??????????}"}
        ;;
    esac
    errs=
    if [ -z "$date" ]; then
        errs="file name is not am62p-r5f-exit-paths-run-report-YYYY-MM-DD.md
"
    elif ! valid_date "$date"; then
        errs="file name date $date is not a valid calendar date
"
        date=
    else
        title=$(awk '{ sub(/\r$/, "") } /^# / { print; exit }' "$f")
        case $title in
        *"$date"*) ;;
        *) errs="title does not carry the file name date $date
" ;;
        esac
    fi

    out=$(awk '
    function check_date(s,   y, m, d, mx) {
        y = substr(s, 1, 4) + 0; m = substr(s, 6, 2) + 0; d = substr(s, 9, 2) + 0
        if (m < 1 || m > 12 || d < 1) return 0
        mx = 31
        if (m == 4 || m == 6 || m == 9 || m == 11) mx = 30
        if (m == 2) mx = ((y % 4 == 0 && y % 100 != 0) || y % 400 == 0) ? 29 : 28
        return d <= mx
    }
    BEGIN {
        n = split("exit4 exit129 exit130 exit143 unbind timeout", C, " ")
        want["exit4"] = 4; want["exit129"] = 129; want["exit130"] = 130
        want["exit143"] = 143; want["unbind"] = 1; want["timeout"] = 1
        name["exit4"] = "exit 4"; name["exit129"] = "exit 129"
        name["exit130"] = "exit 130"; name["exit143"] = "exit 143"
        name["unbind"] = "failed unbind"; name["timeout"] = "--timeout expiry"
    }
    { sub(/\r$/, "") }
    /^[ \t]*(```|~~~)/ { inblk = !inblk; if (!inblk) {} ; next }
    {
        line = $0
        if (line ~ /[^ \t]/) last = (line ~ /^TORIZON UP[ \t]*$/) ? "up" : "other"
        if (line ~ /([0-9]{1,3}\.){3}[0-9]{1,3}/) printf "fail: line %d: IPv4 address\n", NR
        if (line ~ /\/dev\/tty/) printf "fail: line %d: /dev/tty path\n", NR
        if (line ~ /BOOT_ID/) {
            v = line; sub(/.*BOOT_ID[ \t=:]*/, "", v)
            if (v != "<omitted>") printf "fail: line %d: BOOT_ID with a value other than <omitted>\n", NR
        }
        if (inblk) next
        if (line !~ /^[ \t]*([-*+|]|[0-9]+[.)])/) next
        l = tolower(line)
        k = ""; cnt = 0
        if (l ~ /(^|[^a-z0-9_])exit 4([^0-9a-z_]|$)/)   { k = "exit4"; cnt++ }
        if (l ~ /(^|[^a-z0-9_])exit 129([^0-9a-z_]|$)/) { k = "exit129"; cnt++ }
        if (l ~ /(^|[^a-z0-9_])exit 130([^0-9a-z_]|$)/) { k = "exit130"; cnt++ }
        if (l ~ /(^|[^a-z0-9_])exit 143([^0-9a-z_]|$)/) { k = "exit143"; cnt++ }
        if (l ~ /failed unbind|unbind fail/)            { k = "unbind"; cnt++ }
        if (l ~ /--timeout/)                            { k = "timeout"; cnt++ }
        if (cnt == 0) next
        if (cnt > 1) { printf "fail: line %d: entry names more than one case\n", NR; next }
        obs = 0; nc = 0; hc = 0; odate = ""
        if (match(l, /observed [0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]/)) {
            obs = 1; odate = substr(l, RSTART + 9, 10)
        }
        if (l ~ /not caused/) nc = 1
        if (k == "timeout" && l ~ /host-covered/) hc = 1
        if (!obs && !nc && !hc) next      # a mention, not an entry
        if (obs && (nc || hc)) { printf "fail: line %d: %s entry is both observed and not caused\n", NR, name[k]; next }
        if (nc && !hc) {
            r = l; sub(/.*not caused/, "", r); gsub(/[^a-z0-9]/, "", r)
            if (length(r) < 3) { printf "fail: line %d: %s is \"not caused\" without a reason\n", NR, name[k]; next }
        }
        seen[k]++
        if (obs) {
            if (!check_date(odate)) { printf "fail: line %d: %s has invalid date %s\n", NR, name[k], odate; next }
            st = ""
            if (match(l, /status[ \t:=]+[0-9]+/)) {
                st = substr(l, RSTART, RLENGTH); sub(/status[ \t:=]+/, "", st)
            }
            if (st == "") printf "fail: line %d: observed %s does not quote the exit status\n", NR, name[k]
            else if (st + 0 != want[k]) printf "fail: line %d: observed %s quotes status %s, expected %d\n", NR, name[k], st, want[k]
        }
    }
    END {
        for (i = 1; i <= n; i++) {
            k = C[i]
            if (seen[k] == 0) printf "fail: no entry for %s\n", name[k]
            else if (seen[k] > 1) printf "fail: %d entries for %s, need one\n", seen[k], name[k]
        }
        if (last != "up") print "fail: last line is not TORIZON UP"
    }' "$f")
    errs="$errs$out"

    tz=$(sh "$here/check-torizon-final.sh" "$f" 2>&1) || errs="$errs
check-torizon-final: ${tz#fail $f: }"

    errs=$(printf '%s\n' "$errs" | sed '/^$/d')
    if [ -n "$errs" ]; then
        printf '%s\n' "$errs" | while IFS= read -r e; do echo "fail $f: ${e#fail: }"; done
        rc=1
    else
        echo "ok $f"
    fi
done
exit $rc
