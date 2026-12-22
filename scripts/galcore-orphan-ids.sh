#!/bin/sh
# Extract the galcore signal ids of a drm-harness log, for orphan recovery.
# Usage: galcore-orphan-ids.sh [--command] [--device DEV] LOG...
# Reads lines "galcore_fence point=<p> signal_id=<id>" (id: decimal), prints the
# ids deduplicated in order of first appearance, one per line; with --command
# one "drm-harness galcore-release [--device DEV] --signal-id <a> ..." line.
# Malformed galcore_fence lines are skipped with a warning on stderr.
# Exit 0 ids found, 1 none, 2 usage error or unreadable file.
# See galcore-orphan-ids-README.md.  POSIX sh + awk.

usage() {
    echo "usage: galcore-orphan-ids.sh [--command] [--device DEV] LOG..." >&2
    exit 2
}
cmd=0 dev=
while [ $# -gt 0 ]; do
    case $1 in
    --command) cmd=1; shift ;;
    --device) [ $# -ge 2 ] || usage; dev=$2; shift 2 ;;
    --help|-h) usage ;;
    --) shift; break ;;
    -?*) echo "galcore-orphan-ids.sh: unknown option $1" >&2; usage ;;
    *) break ;;
    esac
done
[ $# -ge 1 ] || usage
for f in "$@"; do
    if [ ! -f "$f" ] || [ ! -r "$f" ]; then
        echo "galcore-orphan-ids.sh: cannot read $f" >&2
        exit 2
    fi
done

ids=$(awk '
    $1 == "galcore_fence" {
        id = ""; pt = ""
        for (i = 2; i <= NF; i++) {
            if ($i ~ /^signal_id=/) id = substr($i, 11)
            else if ($i ~ /^point=/) pt = substr($i, 7)
        }
        if (id ~ /^[0-9]+$/ && pt != "") {
            if (!(id in seen)) { seen[id] = 1; print id }
        } else {
            printf "galcore-orphan-ids.sh: %s:%d: malformed galcore_fence line ignored\n", FILENAME, FNR > "/dev/stderr"
        }
    }' "$@") || exit 2

[ -n "$ids" ] || exit 1
if [ "$cmd" = 1 ]; then
    line="drm-harness galcore-release"
    [ -z "$dev" ] || line="$line --device $dev"
    for i in $ids; do line="$line --signal-id $i"; done
    echo "$line"
else
    echo "$ids"
fi
exit 0
