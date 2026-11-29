#!/bin/sh
# Rebuild the figures of an observed board-metrics page from its raw logs.
# Usage: recompute-board-metrics.sh DIR [--refresh-hz HZ]
# See scripts/recompute-board-metrics-README.md. POSIX sh; no tool is changed.
here=$(cd "$(dirname "$0")" && pwd)
usage() { echo "usage: $0 DIR [--refresh-hz HZ]" >&2; exit 2; }

dir=; hz=
while [ $# -gt 0 ]; do
    case $1 in
        --refresh-hz) [ $# -ge 2 ] || usage; hz=$2; shift 2 ;;
        -*) usage ;;
        *) [ -z "$dir" ] || usage; dir=$1; shift ;;
    esac
done
if [ -z "$dir" ] || [ ! -d "$dir" ]; then
    echo "recompute-board-metrics: not a directory: $dir" >&2
    exit 2
fi

work=$(mktemp -d "${TMPDIR:-/tmp}/recompute.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
: >"$work/all"
usable=0

for f in "$dir"/*; do
    [ -f "$f" ] || continue
    src=$f
    case $f in
        *.gz) gzip -dc "$f" >"$work/in" 2>/dev/null || continue; src=$work/in ;;
    esac
    grep -q 'CETRACE v=1' "$src" 2>/dev/null || continue
    name=$(basename "$f")

    h=$hz
    if [ -z "$h" ]; then
        # MODE 1920x1080@60.000Hz output 0 (crtc 94)
        h=$(sed -n 's/^MODE [0-9]*x[0-9]*@\([0-9][0-9.]*\)Hz.*/\1/p' "$src" | head -n 1)
    fi

    python3 -I "$here/trace-to-metrics.py" "$src" >"$work/a" 2>/dev/null
    rc=$?
    if [ $rc -ne 0 ]; then echo "skip $name: trace-to-metrics.py exit $rc"; continue; fi
    python3 -I "$here/trace-extra-metrics.py" "$src" >"$work/b" 2>/dev/null
    rc=$?
    if [ $rc -ne 0 ]; then echo "skip $name: trace-extra-metrics.py exit $rc"; continue; fi
    : >"$work/c"
    if [ -n "$h" ]; then
        python3 -I "$here/frame-interval-metrics.py" --refresh-hz "$h" "$src" >"$work/c" 2>/dev/null
        rc=$?
        if [ $rc -ne 0 ]; then echo "skip $name: frame-interval-metrics.py exit $rc"; continue; fi
    fi
    # One RUN line per log (metrics-summary starts a new run at every RUN
    # line): keep trace-to-metrics' RUN, take only METRIC lines from the rest.
    # trace-to-metrics prints M-5.plane with an unquoted value that contains
    # spaces, which metrics-summary rejects; quote such a value here. A
    # trailing variant=V on trace-extra METRIC lines makes metrics-summary read
    # the value as non-numeric; drop it (the RUN line carries the variant).
    {
        cat "$work/a"
        grep '^METRIC ' "$work/b"
        grep '^METRIC ' "$work/c"
    } | sed -e 's/ variant=[^ ]*$//' \
            -e 's/^\(METRIC .* value=\)\([^" ][^"]* [^"]*\)$/\1"\2"/' >"$work/one"
    if [ -n "$h" ]; then echo "# log $name refresh_hz=$h"; else echo "# log $name"; fi
    cat "$work/one"
    cat "$work/one" >>"$work/all"
    usable=$((usable + 1))
done

if [ "$usable" -eq 0 ]; then
    echo "recompute-board-metrics: no usable m2scene log in $dir" >&2
    exit 1
fi
echo "# summary"
python3 -I "$here/metrics-summary.py" "$work/all"
rc=$?
if [ $rc -ne 0 ]; then
    echo "recompute-board-metrics: metrics-summary.py exit $rc" >&2
    exit 1
fi
