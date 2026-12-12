#!/bin/sh
# Check that board reports end on Torizon.
# Usage: scripts/check-torizon-final.sh report.md [report.md ...]
# Per file: needs a line "TORIZON UP" (from am62p-torizon-check.sh), no
# "TORIZON NOT-UP ..." line after the last one, and no BOOT_ID line with a
# value (a "BOOT_ID <omitted>" redaction is allowed).
# Output "ok <file>" or "fail <file>: <reason>". Exit 0 all ok, 1 any fail,
# 2 usage. See check-torizon-final-README.md.

if [ "$#" -eq 0 ]; then
    echo "usage: $0 report.md [report.md ...]" >&2
    exit 2
fi
case "$1" in -h|--help) echo "usage: $0 report.md [report.md ...]"; exit 2 ;; esac

rc=0
for f in "$@"; do
    if [ ! -f "$f" ] || [ ! -r "$f" ]; then
        echo "fail $f: cannot read file"
        rc=1
        continue
    fi
    reason=$(awk '
        { sub(/\r$/, "") }
        /^TORIZON UP[ \t]*$/ { up = NR; bad = 0 }
        /^TORIZON NOT-UP/ { if (up) bad = NR; nu = 1 }
        /^BOOT_ID/ {
            v = $0; sub(/^BOOT_ID[ \t]*/, "", v)
            if (v != "<omitted>") boot = NR
        }
        END {
            if (!up) r = "no TORIZON UP line"
            else if (bad) r = "TORIZON NOT-UP at line " bad " after last TORIZON UP at line " up
            else if (boot) r = "BOOT_ID line at line " boot
            print r
        }' "$f")
    if [ -n "$reason" ]; then
        echo "fail $f: $reason"
        rc=1
    else
        echo "ok $f"
    fi
done
exit $rc
