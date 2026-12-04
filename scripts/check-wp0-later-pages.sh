#!/bin/sh
# Structural check for the WP0 "Later" observed pages in docs/observed.
# Usage: sh scripts/check-wp0-later-pages.sh [ROOT]
#        ROOT is the repository root to read (default: the repository holding
#        this script). Used with a fixture root by the self-test.
# Checks every ROOT/docs/platform-capabilities.md (BCM2712 section)*.md and
# ROOT/docs/platform-capabilities.md (i.MX95 section)*.md. No such pages: exit 0.
# Layout and rules: scripts/check-wp0-later-pages-README.md.
# Prints "file:line: reason" (or "file: reason" for name and directory
# problems) per finding; exit 1 on findings, 0 when clean or no pages present,
# 2 on usage errors. Read-only: never writes anything.
set -u

if [ $# -gt 1 ]; then echo "usage: $0 [ROOT]" >&2; exit 2; fi
if [ $# -eq 1 ]; then
    [ -d "$1" ] || { echo "$0: not a directory: $1" >&2; exit 2; }
    root=$1
else
    root=$(cd "$(dirname "$0")/.." && pwd)
fi
obs=$root/docs/observed
if [ ! -d "$obs" ]; then exit 0; fi

valid_date() {
    # 0 for a real calendar date YYYY-MM-DD (years 1970..2100), 1 otherwise.
    awk -v d="$1" 'BEGIN {
        if (d !~ /^[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]$/) exit 1
        y = substr(d, 1, 4) + 0; m = substr(d, 6, 2) + 0; day = substr(d, 9, 2) + 0
        leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
        dm = 31
        if (m == 4 || m == 6 || m == 9 || m == 11) dm = 30
        if (m == 2) dm = leap ? 29 : 28
        if (y < 1970 || y > 2100 || m < 1 || m > 12 || day < 1 || day > dm) exit 1
        exit 0
    }'
}

rc=0
for f in "$obs"/bcm2712-wp0-later-*.md "$obs"/imx95-wp0-later-*.md; do
    [ -f "$f" ] || continue          # glob matched nothing
    name=${f##*/}
    case $name in
        bcm2712-*) fam=bcm2712 ;;
        *)         fam=imx95 ;;
    esac

    stem=${name%.md}
    tail=${stem#*-wp0-later-}
    d=
    case $tail in
        [0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]) d=$tail ;;
    esac
    if [ -z "$d" ]; then
        echo "$f: no YYYY-MM-DD date in the file name (name it <board>-wp0-later-YYYY-MM-DD.md)"
        rc=1
    elif ! valid_date "$d"; then
        echo "$f: invalid date $d in the file name (not a real calendar date)"
        rc=1
    fi

    ldir=${f%.md}
    if [ -e "$ldir" ] && [ ! -d "$ldir" ]; then
        echo "$f: log path $ldir exists but is not a directory"
        rc=1
    elif [ ! -e "$ldir" ]; then
        echo "$f: missing log directory $ldir (the raw logs go in this directory)"
        rc=1
    fi

    out=$(awk -v F="$f" -v FAM="$fam" '
    function trim(s) { gsub(/^[ \t]+|[ \t]+$/, "", s); return s }
    BEGIN {
        k1 = "videoui";      k2 = "priorityhold";  k3 = "producercrash"
        sname[k1] = "video-ui"; sname[k2] = "priority-hold"; sname[k3] = "producer-crash"
    }
    {
        raw = $0
        if (raw ~ /^[ \t]*\|/) {
            s = trim(raw); sub(/^\|/, "", s); sub(/\|$/, "", s)
            split(s, c, "|")
            cell = c[1]; gsub(/[*`]/, "", cell); cell = trim(cell)
            key = tolower(cell); gsub(/[ \t_-]/, "", key)
            if (key == k1 || key == k2 || key == k3) {
                if (seen[key]++)
                    printf "%s:%d: duplicate result row for scenario %s\n", F, NR, sname[key]
                v = c[2]; gsub(/[*`]/, "", v); v = trim(v)
                det = trim(c[3])
                if (v == "PASS" || v == "FAIL" || v == "BLOCKED" || v == "SKIPPED") {
                    if ((v == "BLOCKED" || v == "SKIPPED") && det == "")
                        printf "%s:%d: scenario %s: \"%s\" needs a reason in Detail\n", F, NR, sname[key], v
                } else if (tolower(v) == "not measured") {
                    if (det == "")
                        printf "%s:%d: scenario %s: \"not measured\" needs a reason in Detail\n", F, NR, sname[key]
                } else {
                    printf "%s:%d: scenario %s: verdict \"%s\" is not PASS, FAIL, BLOCKED, SKIPPED or not measured\n", F, NR, sname[key], v
                }
            } else if (index(key, k1) || index(key, k2) || index(key, k3)) {
                printf "%s:%d: unknown scenario row \"%s\": use video-ui, priority-hold or producer-crash\n", F, NR, cell
            }
            lowcell = tolower(cell)
            if (lowcell ~ /^kernel( version)?([ ,\/]|$)/ || lowcell ~ /^bsp\/kernel version/) {
                if (c[2] ~ /[0-9]/) kernelok = 1
            }
        }
        p = raw
        sub(/^[ \t]+/, "", p); sub(/^#+[ \t]*/, "", p); sub(/^>+ ?/, "", p)
        sub(/^[-*][ \t]+/, "", p); gsub(/[*`]/, "", p)
        pl = tolower(p)
        if (pl ~ /^(kernel( version)?|bsp\/kernel version)[ ]*[:=]/) {
            val = pl; sub(/^(kernel( version)?|bsp\/kernel version)[ ]*[:=]/, "", val)
            gsub(/^[ \t]+|[ \t]+$/, "", val)
            if (val ~ /[0-9]/) kernelok = 1
        }
        if (FAM == "bcm2712" && pl ~ /portability evidence/ &&
            pl ~ /no milestone|any milestone|never count toward|does not count toward|M1, M2 or M3/) {
            discoline = 1
        }
        if (pl ~ /m1[- ](pass|passes|passed|passing|conditions?( all| were)? met|acceptance( criteria)?( was)? met|verdict[:= ]*passed)/ ||
            pl ~ /(conditions?|criteria)( all| were)? met for m1/ ||
            pl ~ /(meets|met|meeting) the( all)? m1/) {
            printf "%s:%d: forbidden M1 wording (wp0-later pages do not claim M1): %s\n", F, NR, p
        }
    }
    END {
        if (!seen[k1]) printf "%s:1: no result row for scenario video-ui (add a table row starting \"| video-ui |\")\n", F
        if (!seen[k2]) printf "%s:1: no result row for scenario priority-hold (add a table row starting \"| priority-hold |\")\n", F
        if (!seen[k3]) printf "%s:1: no result row for scenario producer-crash (add a table row starting \"| producer-crash |\")\n", F
        if (!kernelok) printf "%s:1: no kernel version recorded (add a line \"Kernel: <version>\")\n", F
        if (FAM == "bcm2712" && !discoline)
            printf "%s:1: missing disclaimer (one line with \"portability evidence\" and a milestone denial such as \"counts toward no milestone\")\n", F
    }' "$f")
    if [ -n "$out" ]; then
        printf '%s\n' "$out"
        rc=1
    fi
done
exit "$rc"
