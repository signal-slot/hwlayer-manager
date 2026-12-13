#!/bin/sh
# Check docs/fences/property-presence.md against the recorded probe files.
# Usage: scripts/check-fence-presence.sh [--rows] [DOC]
#   DOC defaults to docs/fences/property-presence.md of this repository.
#   --rows prints, for every recorded file that lists planes or CRTCs, the
#   expected table cells: "path | planes cell | CRTCs cell".
# A table row is a line with a backticked path to a recorded file. Its
# cells are: SoC | board, kernel | path | date | planes | CRTCs | tag, where
# the planes cell starts "N/M: ids" (N of M planes list IN_FENCE_FD, ids =
# those plane ids) and the CRTCs cell likewise for OUT_FENCE_PTR.
# Checks: every row agrees with its file; the date occurs in the file name,
# its first 20 lines or its directory's README.md; every recorded file that
# lists planes or CRTCs has a row.
# Recorded files: crates/composition-drm/tests/data/*/*.txt,
# docs/imx95-probe-*.txt, docs/observed/*/*.txt, and the `fence-caps` output
# of the in-fence board runs, docs/fences/in-fence-*/fence-caps.txt (lines
# "plane ID: IN_FENCE_FD yes|no", "crtc ID: OUT_FENCE_PTR yes|no").
# Pending list: docs/fences/property-presence-pending.txt (override with the
# environment variable FENCE_PRESENCE_PENDING; a missing file at the default
# path is an empty list, at an override path a usage error). Comment lines
# start with '#'; a data line is "<recorded file> <reason>". A recorded file
# with no row that is listed there prints "pending row: <path> (<reason>)"
# and does not fail. Entries fail (exit 1) when the file does not exist,
# when the file already has a row (remove the entry then) or when the reason
# is missing.
# Prints "doc:line: reason" and exits 1 on findings, 2 on usage errors.

here=$(cd "$(dirname "$0")" && pwd) || exit 2
root=$(cd "$here/.." && pwd) || exit 2
rows=0
if [ "$1" = --rows ]; then rows=1; shift; fi
[ $# -le 1 ] || { echo "usage: $0 [--rows] [DOC]" >&2; exit 2; }
doc=$1
[ -n "$doc" ] || doc=docs/fences/property-presence.md
cd "$root" || exit 2
pending=${FENCE_PRESENCE_PENDING:-}
if [ -z "$pending" ]; then
    pending=docs/fences/property-presence-pending.txt
    [ -f "$pending" ] || pending=
elif [ ! -f "$pending" ]; then
    echo "$0: not a file: $pending" >&2; exit 2
fi

# cells FILE -> "N/M: ids|N/M: ids" (planes, CRTCs); empty if no listing.
cells() {
    case $1 in
    */fence-caps.txt)
        awk '
        /^plane [0-9]+: IN_FENCE_FD / { np++; if ($4 == "yes") { ip++; pi = pi " " $2 } }
        /^crtc [0-9]+: OUT_FENCE_PTR / { nc++; if ($4 == "yes") { ic++; co = co " " $2 } }
        END {
            if (np + nc == 0) exit
            gsub(/:/, "", pi); gsub(/:/, "", co)
            printf "%d/%d%s|%d/%d%s\n", ip, np, (ip ? ":" pi : ""), ic, nc, (ic ? ":" co : "")
        }' "$1"
        return ;;
    esac
    awk '
    /^(plane [0-9]+( type |:)|crtc [0-9]+ (\(index|active|inactive))/ {
        id = $2; sub(/:$/, "", id)
        if ($1 == "plane") { sec = "p"; np++ } else { sec = "c"; nc++ }
        next
    }
    /^(planes|crtcs|connector|connectors|plane|device|raw|output)([ :]|$)/ { sec = ""; next }
    sec == "p" && /^[ \t]+IN_FENCE_FD[ :(]/ { pi = pi " " id; ip++; sec = "" }
    sec == "c" && /^[ \t]+OUT_FENCE_PTR[ :(]/ { co = co " " id; ic++; sec = "" }
    END {
        if (np + nc == 0) exit
        printf "%d/%d%s|%d/%d%s\n", ip, np, (ip ? ":" pi : ""), ic, nc, (ic ? ":" co : "")
    }' "$1"
}

files=$(ls crates/composition-drm/tests/data/*/*.txt docs/imx95-probe-*.txt \
    docs/observed/*/*.txt docs/fences/in-fence-*/fence-caps.txt 2>/dev/null)

if [ $rows -eq 1 ]; then
    for f in $files; do
        c=$(cells "$f")
        [ -n "$c" ] && printf '%s | %s\n' "$f" "$(printf '%s' "$c" | sed 's/|/ | /')"
    done
    exit 0
fi

[ -f "$doc" ] || { echo "$0: not a file: $doc" >&2; exit 2; }
rc=0
seen=$(mktemp "$TMPDIR/fence-seen.XXXXXX" 2>/dev/null || mktemp /tmp/fence-seen.XXXXXX) || exit 2
trap 'rm -f "$seen"' EXIT HUP INT TERM

n=0
while IFS= read -r line; do
    n=$((n + 1))
    case $line in '|'*) ;; *) continue ;; esac
    path=$(printf '%s\n' "$line" | sed -n 's/.*`\([^` ]*\.txt\)`.*/\1/p')
    [ -n "$path" ] || continue
    if [ ! -f "$path" ]; then
        echo "$doc:$n: no such recorded file: $path"; rc=1; continue
    fi
    echo "$path" >> "$seen"
    want=$(cells "$path")
    # awk fields (separator |): $1 empty, $2 SoC, $3 board, $4 path, $5 date,
    # $6 planes, $7 CRTCs.
    date=$(printf '%s\n' "$line" | awk -F'|' '{ gsub(/^ +| +$/, "", $5); print $5 }')
    pc=$(printf '%s\n' "$line" | awk -F'|' '{ gsub(/^ +| +$/, "", $6); print $6 }')
    cc=$(printf '%s\n' "$line" | awk -F'|' '{ gsub(/^ +| +$/, "", $7); print $7 }')
    if [ -z "$want" ]; then
        echo "$doc:$n: $path lists no plane or CRTC but has a row"; rc=1; continue
    fi
    wp=${want%%|*}; wc=${want#*|}
    case $pc in "$wp"*) ;; *) echo "$doc:$n: $path planes: table '$pc', data '$wp'"; rc=1 ;; esac
    case $cc in "$wc"*) ;; *) echo "$doc:$n: $path CRTCs: table '$cc', data '$wc'"; rc=1 ;; esac
    case $date in
        [0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]) ;;
        *) echo "$doc:$n: $path: bad date cell '$date'"; rc=1; continue ;;
    esac
    case $path in *"$date"*) continue ;; esac
    if head -n 20 "$path" | grep -q "$date"; then continue; fi
    dir=$(dirname "$path")
    if [ -f "$dir/README.md" ] && grep -q "$date" "$dir/README.md"; then continue; fi
    echo "$doc:$n: $path: date $date not found in the file or its README.md"; rc=1
done < "$doc"

plist=$seen.pending
trap 'rm -f "$seen" "$plist"' EXIT HUP INT TERM
: > "$plist"
if [ -n "$pending" ]; then
    n=0
    while IFS= read -r line; do
        n=$((n + 1))
        case $line in ''|'#'*) continue ;; esac
        set -f; set -- $line; set +f
        ppath=$1; shift
        reason=$*
        if [ -z "$reason" ]; then
            echo "$pending:$n: entry $ppath has no reason"; rc=1; continue
        fi
        if [ ! -f "$ppath" ]; then
            echo "$pending:$n: no such recorded file: $ppath"; rc=1; continue
        fi
        if grep -qxF "$ppath" "$seen"; then
            echo "$pending:$n: $ppath already has a row in $doc; remove the entry"; rc=1; continue
        fi
        printf '%s %s\n' "$ppath" "$reason" >> "$plist"
    done < "$pending"
fi

for f in $files; do
    [ -n "$(cells "$f")" ] || continue
    grep -qxF "$f" "$seen" && continue
    r=$(awk -v f="$f" '$1 == f { sub(/^[^ ]+ /, ""); print; exit }' "$plist")
    if [ -n "$r" ]; then
        echo "pending row: $f ($r)"
    else
        echo "$doc: no row for recorded file $f"; rc=1
    fi
done
exit $rc
