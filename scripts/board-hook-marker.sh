#!/bin/sh
# board-hook-marker.sh - board-side hook for board-scenarios.sh --hook.
# Called as `CMD ROW PHASE [LABEL]`. Appends one line to the marker file
# and returns at once; the host (kvm-marker-watch.sh) takes the picture.
# Line: UTC-time ROW PHASE LABEL   (LABEL is "-" when empty)
#   HWL_MARKER_FILE  marker file (default /tmp/hwl-board-markers.log)
# See board-hook-marker-README.md.
if [ $# -lt 2 ] || [ $# -gt 3 ]; then
    echo "board-hook-marker: usage: board-hook-marker.sh ROW PHASE [LABEL]" >&2
    exit 2
fi
f=${HWL_MARKER_FILE:-/tmp/hwl-board-markers.log}
# One line, one record: fields may not hold blanks or control characters.
clean() { printf '%s' "$1" | tr -c 'A-Za-z0-9._-' '_'; }
row=$(clean "$1")
phase=$(clean "$2")
label=$(clean "${3:-}")
[ -n "$label" ] || label=-
now=$(date -u +%Y-%m-%dT%H:%M:%SZ)
printf '%s %s %s %s\n' "$now" "$row" "$phase" "$label" >> "$f" || {
    echo "board-hook-marker: cannot append to the marker file" >&2
    exit 1
}
exit 0
