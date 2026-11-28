#!/bin/sh
# Static lint: constructs that busybox sh / busybox awk do not support, in the
# board-side AM62P scripts. Fixed pattern list, grep only; no busybox needed.
# Usage: check-busybox-sh.sh [file...]   (files replace the default list)
# Last line: PASS (exit 0) or "FAIL: <n> hit(s)" (exit 1). Usage error: exit 2.
case "${1:-}" in -*) echo "usage: $0 [file...]" >&2; exit 2 ;; esac

here=$(dirname "$0")
if [ $# -eq 0 ]; then
    set -- "$here/am62p-state-snapshot.sh" "$here/am62p-torizon-check.sh" \
        "$here/am62p-board-info.sh" "$here/am62p-r5f-run.sh" \
        "$here/am62p-dss-regdump.sh"
fi

# "construct|ERE" lines; the pattern is everything after the first '|'
patterns='awk strtonum|(^|[^A-Za-z0-9_])strtonum[[:space:]]*\(
awk gensub|(^|[^A-Za-z0-9_])gensub[[:space:]]*\(
awk asort|(^|[^A-Za-z0-9_])asort[[:space:]]*\(
awk asorti|(^|[^A-Za-z0-9_])asorti[[:space:]]*\(
awk systime|(^|[^A-Za-z0-9_])systime[[:space:]]*\(
awk strftime|(^|[^A-Za-z0-9_])strftime[[:space:]]*\(
awk PROCINFO|PROCINFO
[[|\[\[[[:space:]]
declare|(^|[^A-Za-z0-9_])declare[[:space:]]
local -n|local[[:space:]]+-n([[:space:]]|$)
mapfile|(^|[^A-Za-z0-9_])mapfile([[:space:]]|$)
readarray|(^|[^A-Za-z0-9_])readarray([[:space:]]|$)
<<<|<<<
${var,,}|,,\}
${var^^}|\^\^\}
function name|^[[:space:]]*function[[:space:]]+[A-Za-z_]
{1..|\{[0-9]+\.\.
grep -P|grep[[:space:]]+(-[A-Za-z]*P|--perl-regexp)'

hits=0
for f in "$@"; do
    if [ ! -f "$f" ]; then
        echo "SKIP: $f missing"
        continue
    fi
    out=$(echo "$patterns" | while IFS= read -r line; do
        name=${line%%|*}
        pat=${line#*|}
        grep -n -E -e "$pat" "$f" | grep -v -E '^[0-9]+:[[:space:]]*#' |
            while IFS= read -r hit; do
                echo "FAIL: $f:${hit%%:*}: $name"
            done
    done)
    if [ -n "$out" ]; then
        echo "$out"
        hits=$((hits + $(echo "$out" | wc -l)))
    fi
done

if [ "$hits" -eq 0 ]; then
    echo PASS
    exit 0
fi
echo "FAIL: $hits hit(s)"
exit 1
