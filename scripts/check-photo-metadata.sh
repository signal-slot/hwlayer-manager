#!/bin/sh
# check-photo-metadata.sh - wrapper; see check-photo-metadata-README.md.
# sh check-photo-metadata.sh [PATH...]   (default: every *.jpg *.jpeg *.png under docs/)
# sh check-photo-metadata.sh strip IN OUT
d=$(cd "$(dirname "$0")" && pwd)
py="python3 -I $d/check-photo-metadata.py"
if [ "$1" = strip ]; then
    exec $py "$@"
fi
if [ "$#" -eq 0 ]; then
    list=$(find "$d/../docs" -type f \( -iname '*.jpg' -o -iname '*.jpeg' -o -iname '*.png' \) | sort)
    [ -n "$list" ] || { echo "no pictures under docs/"; exit 0; }
    IFS='
'
    # shellcheck disable=SC2086
    set -- $list
    unset IFS
fi
exec $py check "$@"
