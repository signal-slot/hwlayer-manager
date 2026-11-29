#!/bin/sh
# imx95-m7-uart-capture.sh - capture a serial console for a fixed time.
# Usage: imx95-m7-uart-capture.sh [--seconds N] [--baud B] DEVICE OUTFILE
# See imx95-m7-uart-capture-README.md. Exit: 0 captured, 1 I/O error, 2 usage.
usage() {
    echo "usage: $0 [--seconds N] [--baud B] DEVICE OUTFILE" >&2
    exit 2
}
secs=${UART_CAPTURE_SECONDS:-10}
baud=115200
while [ $# -gt 0 ]; do
    case $1 in
    --seconds) [ $# -ge 2 ] || usage; secs=$2; shift 2 ;;
    --baud) [ $# -ge 2 ] || usage; baud=$2; shift 2 ;;
    --) shift; break ;;
    -*) usage ;;
    *) break ;;
    esac
done
[ $# -eq 2 ] || usage
dev=$1
out=$2
case $secs in ''|*[!0-9]*) usage ;; esac
case $baud in ''|*[!0-9]*) usage ;; esac
[ "$secs" -ge 1 ] || usage

if [ ! -r "$dev" ] || [ -d "$dev" ]; then
    echo "cannot read $dev" >&2
    exit 1
fi
tmpd=${TMPDIR:-/tmp}
body=$(mktemp "$tmpd/uartcap.XXXXXX") || exit 1
trap 'rm -f "$body"' EXIT
if [ -c "$dev" ]; then
    stty -F "$dev" "$baud" raw -echo || { echo "stty failed on $dev" >&2; exit 1; }
fi
timeout "$secs" cat "$dev" >"$body" 2>/dev/null
lines=$(wc -l <"$body" | tr -d ' ')
now=$(date -u +%Y-%m-%dT%H:%M:%SZ)
{
    echo "# capture start $now seconds=$secs"
    cat "$body"
    echo "# capture end lines=$lines"
} >"$out" 2>/dev/null || { echo "cannot write $out" >&2; exit 1; }
exit 0
