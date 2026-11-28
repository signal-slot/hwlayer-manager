#!/bin/sh
# linux-board-preflight.sh: read-only pre-run check of a Linux DRM board.
# Run it ON the board (copy it, and display-guard.sh, under /tmp).
# See linux-board-preflight-README.md.
#
# Usage: linux-board-preflight.sh [--harness PATH] [--guard PATH]
#
# Environment: PREFLIGHT_SYSFS (default /sys), PREFLIGHT_DEV (default /dev),
# PREFLIGHT_TMP (default /tmp, where free space is read and scratch is kept).
# Exit: 0 ok, 1 blocked, 2 usage error.
#
# Read-only: it runs `systemctl is-active` (through display-guard.sh detect),
# the harness's --help, df and reads. It never stops or starts a unit, never
# opens a DRM node and so never takes DRM master, and never changes DRM, udev
# or seat configuration.

SYSFS=${PREFLIGHT_SYSFS:-/sys}
DEV=${PREFLIGHT_DEV:-/dev}
TMPD=${PREFLIGHT_TMP:-/tmp}
MIN_TMP_KB=10240
SCENARIOS="modeset recovery"

harness=
guard=
here=$(cd "$(dirname "$0")" && pwd)

usage() { echo "usage: linux-board-preflight.sh [--harness PATH] [--guard PATH]" >&2; exit 2; }

while [ $# -gt 0 ]; do
	case $1 in
	--harness) [ $# -ge 2 ] || usage; harness=$2; shift 2 ;;
	--guard) [ $# -ge 2 ] || usage; guard=$2; shift 2 ;;
	*) usage ;;
	esac
done
[ -n "$guard" ] || guard=$here/display-guard.sh

blocked=
block() { [ -n "$blocked" ] || blocked=$1; }
p() { echo "preflight: $*"; }

# DRM card nodes.
cards=
for c in "$DEV"/dri/card*; do
	[ -e "$c" ] || continue
	cards="$cards${cards:+,}$(basename "$c")"
done
p "cards=${cards:-none}"
[ -n "$cards" ] || block no-card

# Connectors: sysfs name, status, mode count.
connected=0
for d in "$SYSFS"/class/drm/card*-*; do
	[ -d "$d" ] || continue
	name=$(basename "$d")
	status=unknown
	[ -r "$d/status" ] && status=$(head -n 1 "$d/status")
	modes=0
	[ -r "$d/modes" ] && modes=$(grep -c . "$d/modes")
	p "connector.$name=$status modes=$modes"
	if [ "$status" = connected ]; then
		connected=$((connected + 1))
		if [ "$modes" -lt 2 ]; then
			p "a5_second_mode.$name=no (modeset needs a second mode; not blocking)"
		fi
	fi
done
p "connected_connectors=$connected"
if [ -n "$cards" ] && [ "$connected" -eq 0 ]; then
	block no-connected-connector
fi

# Active display unit, by display-guard.sh's own detection.
if [ -r "$guard" ]; then
	units=$(sh "$guard" detect 2>/dev/null | tr '\n' ',' | sed 's/,$//')
	p "display_unit=${units:-none}"
else
	p "display_unit=unknown (display-guard.sh not found)"
fi

# Harness starts and lists the scenarios.
if [ -n "$harness" ]; then
	out=$(mktemp "$TMPD/preflight-help.XXXXXX" 2>/dev/null) || out=
	if [ -z "$out" ]; then
		p "harness=unchecked (cannot create scratch file in $TMPD)"
		block harness-not-checked
	else
		if "$harness" --help > "$out" 2>&1; then
			missing=
			for s in $SCENARIOS; do
				grep -q "^  $s " "$out" || missing="$missing${missing:+,}$s"
			done
			if [ -n "$missing" ]; then
				p "harness=started missing_scenarios=$missing"
				block "harness-missing-scenarios-$missing"
			else
				p "harness=ok scenarios=$(echo $SCENARIOS | tr ' ' ',')"
			fi
		else
			p "harness=start-failed"
			block harness-start-failed
		fi
		rm -f "$out"
	fi
else
	p "harness=not-given"
fi

# Free space.
kb=$(df -Pk "$TMPD" 2>/dev/null | awk 'NR==2 { print $4 }')
p "tmp_free_kb=${kb:-unknown}"
case $kb in
'' | *[!0-9]*) ;;
*) [ "$kb" -ge "$MIN_TMP_KB" ] || block tmp-space-low ;;
esac

if [ -n "$blocked" ]; then
	p "VERDICT=blocked reason=$blocked"
	exit 1
fi
p "VERDICT=ok"
exit 0
