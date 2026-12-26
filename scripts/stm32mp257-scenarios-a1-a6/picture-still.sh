#!/bin/bash
# picture-still.sh ROW LABEL: one KVM still, judged and stripped on the host.
# Environment (all required except PICTURE_EXPECT_DIR; no value is stored here):
#   PICTURE_CAPTURE     command called as `$PICTURE_CAPTURE OUTFILE`
#   PICTURE_DIR         output directory
#   PICTURE_EXPECT_DIR  directory of ROW.json EXPECT files (optional; without
#                       one the still is only stripped, "not judged")
set -u
here=$(cd "$(dirname "$0")" && pwd)
scripts=$(cd "$here/.." && pwd)
row=${1:-}; label=${2:-still}
[ -n "$row" ] || { echo "usage: picture-still.sh ROW [LABEL]" >&2; exit 2; }
case $row$label in *[!A-Za-z0-9_-]*) echo "picture-still: ROW and LABEL: letters, digits, _ and - only" >&2; exit 2 ;; esac
[ -n "${PICTURE_CAPTURE:-}" ] && [ -n "${PICTURE_DIR:-}" ] || { echo "picture-still: PICTURE_CAPTURE and PICTURE_DIR must be set" >&2; exit 2; }
mkdir -p "$PICTURE_DIR" || exit 2
out=$PICTURE_DIR/$row-$label-$(date -u +%H%M%S).png
# shellcheck disable=SC2086
$PICTURE_CAPTURE "$out" >/dev/null 2>&1 && [ -s "$out" ] || { echo "PICTURE $row $label capture failed"; exit 1; }
rc=0; verdict="not judged"
if [ -n "${PICTURE_EXPECT_DIR:-}" ] && [ -f "$PICTURE_EXPECT_DIR/$row.json" ]; then
	python3 -I "$scripts/camera-check.py" "$out" "$PICTURE_EXPECT_DIR/$row.json" > "${out%.png}.check.txt" 2>&1
	case $? in 0) verdict=PASS ;; 1) verdict=FAIL; rc=1 ;; *) verdict="error"; rc=1 ;; esac
fi
python3 -I "$scripts/strip-photo-meta.py" "$out" || rc=1
echo "PICTURE $row $label $verdict $out"
exit $rc
