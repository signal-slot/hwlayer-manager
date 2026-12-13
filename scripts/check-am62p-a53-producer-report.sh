#!/bin/sh
# Check the dated A53 producer run report
# docs/am62p-r5f-a53-producer-run-report-2026-12-NN.md.
# Usage: sh scripts/check-am62p-a53-producer-report.sh [REPORT ...]
# No argument: every docs/am62p-r5f-a53-producer-run-report-2026-12-*.md
# (passes when there is none). Output per file: "ok FILE" or one
# "fail FILE: reason" per finding. Exit 0 all ok, 1 any fail, 2 usage.
# See check-am62p-a53-producer-report-README.md.

here=$(cd "$(dirname "$0")" && pwd) || exit 2
case ${1:-} in -*) echo "usage: check-am62p-a53-producer-report.sh [REPORT ...]" >&2; exit 2 ;; esac

if [ $# -eq 0 ]; then
    for g in "$here"/../docs/am62p-r5f-a53-producer-run-report-2026-12-*.md; do
        [ -e "$g" ] && set -- "$@" "$g"
    done
    if [ $# -eq 0 ]; then
        echo "ok: no am62p-r5f-a53-producer-run-report-2026-12-*.md to check"
        exit 0
    fi
fi

rc=0
for f in "$@"; do
    if [ ! -f "$f" ] || [ ! -r "$f" ]; then
        echo "fail $f: cannot read file"
        rc=1
        continue
    fi
    probs=
    add() { probs="$probs$1
"; }
    has() { grep -Eq -- "$1" "$f"; }

    has 'not a display result' || add 'missing "not a display result"'
    has 'not an M3 pass' || add 'missing "not an M3 pass"'
    has 'touches no display register' || add 'missing "touches no display register"'
    has '^[ 	`*>-]*TORIZON UP.*2[0-9]{3}-[0-9]{2}-[0-9]{2}' ||
        add 'no TORIZON UP line with a date (YYYY-MM-DD)'
    if ! has 'config\.gz absent'; then
        for k in CONFIG_DEVMEM CONFIG_STRICT_DEVMEM CONFIG_IO_STRICT_DEVMEM; do
            has "(^|[^A-Z_])$k([ 	]*=[ 	]*[A-Za-z0-9]+|[ 	]+is not set)" ||
                add "no value for $k (and no \"config.gz absent\")"
        done
    fi
    has '^[ 	`*>-]*DEVMEM[ 	]*[:=]?[ 	]*[A-Za-z]' || add 'no DEVMEM verdict line'
    has '^[ 	`*>-]*MAPPING[ 	]*[:=]?[ 	]*[A-Za-z]' || add 'no MAPPING verdict line'
    has '^#+[ 	].*[Ll]atenc' || add 'no latency section heading'

    out=$(awk '
    { sub(/\r$/, "") }
    /(^|[^A-Za-z0-9_.])[0-9]+([.,][0-9]+)?[ \t]*(us|µs|ns|ms|cycles?)([^A-Za-z0-9_]|$)/ {
        if ($0 !~ /observed 2026-/ && $0 !~ /not measured/ && $0 !~ /inferred/)
            printf "line %d: figure with a unit lacks \"observed 2026-\", \"not measured\" or \"inferred\"\n", NR
    }' "$f")
    [ -n "$out" ] && probs="$probs$out
"
    if grep -Eq '(^|[^0-9.])[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}([^0-9]|$)' "$f"; then
        add 'contains an IPv4 address'
    fi
    if grep -Eq '/dev/tty[A-Za-z0-9_]' "$f"; then add 'contains a /dev/tty* path'; fi
    if grep -Eq '[A-Za-z0-9_.-]@[A-Za-z0-9][A-Za-z0-9.-]*' "$f"; then
        add 'contains a hostname-like "@host"'
    fi

    if [ -n "$probs" ]; then
        printf '%s' "$probs" | while IFS= read -r l; do [ -n "$l" ] && echo "fail $f: $l"; done
        rc=1
    else
        echo "ok $f"
    fi
done
exit $rc
