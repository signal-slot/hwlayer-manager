#!/bin/sh
# Lint: a timing or rate number in a markdown doc carries a date or a source tag.
# usage: check-timing-claims.sh [--include-code] [FILE.md...]
# With no FILE (also with --include-code alone) it checks the default set of
# scripts/check-fence-board-page.sh: docs/fences/{in-fence,out-fence,
# implicit-sync,release-producer}-*-YYYY-MM-DD.md, found relative to this
# script's own directory. If none exist it prints a note and exits 0.
# A line with a number followed by ns, us, µs, ms, s (directly after the
# number), Hz, kHz, MHz, fps, vsync(s) or frame(s) needs one of:
#   a date YYYY-MM-DD on the line (a table row is one line) or in the nearest
#   preceding heading, or the marker 'not measured', 'read from source',
#   'inferred' (or 'observed (YYYY-MM-DD)', which holds a date).
# Fenced code blocks are skipped unless --include-code is given.
# Output: FAIL <file>:<line>: <reason> per hit, then PASS or FAIL.
# Exit: 0 clean, 1 hits, 2 missing file, unknown option or unusable script dir.
set -u
inc=0
n=0
for a in "$@"; do
    case $a in
    --include-code) inc=1 ;;
    -*)
        echo "usage: $0 [--include-code] [FILE.md...]" >&2
        exit 2
        ;;
    *) n=$((n + 1)) ;;
    esac
done
if [ "$n" -eq 0 ]; then
    here=$(cd "$(dirname "$0")" && pwd) || exit 2
    for f in "$here"/../docs/fences/in-fence-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md \
        "$here"/../docs/fences/out-fence-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md \
        "$here"/../docs/fences/implicit-sync-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md \
        "$here"/../docs/fences/release-producer-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md; do
        [ -f "$f" ] && set -- "$@" "$f" && n=$((n + 1))
    done
    if [ "$n" -eq 0 ]; then
        echo "check-timing-claims.sh: no dated fence board pages present, nothing to check"
        exit 0
    fi
fi
for a in "$@"; do
    case $a in
    --include-code) ;;
    *)
        if [ ! -f "$a" ]; then
            echo "$0: no such file: $a" >&2
            exit 2
        fi
        ;;
    esac
done

hits=0
for f in "$@"; do
    [ "$f" = "--include-code" ] && continue
    out=$(awk -v inc="$inc" -v file="$f" '
    BEGIN {
        date = "[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]"
        pre = "(^|[^A-Za-z0-9_.])"
        num = "[0-9]+([.][0-9]+)?"
        unit1 = pre num " ?(ns|us|µs|ms|Hz|kHz|MHz|fps)([^A-Za-z0-9]|$)"
        unit2 = pre num "s([^A-Za-z0-9]|$)"
        unit3 = pre num " ?(vsyncs?|frames?)([^A-Za-z0-9]|$)"
        fence = 0; hd = 0
    }
    {
        line = $0
        if (line ~ /^[ \t]*(```|~~~)/) { fence = !fence; next }
        if (fence && !inc) next
        if (!fence && line ~ /^#+[ \t]/) hd = (line ~ date)
        if (line ~ unit1 || line ~ unit2 || line ~ unit3) {
            if (line ~ date || (!fence && hd)) next
            l = tolower(line)
            if (index(l, "not measured") || index(l, "read from source") || index(l, "inferred")) next
            printf "FAIL %s:%d: timing number without date or marker (not measured / read from source / inferred)\n", file, NR
        }
    }' "$f") || exit 2
    if [ -n "$out" ]; then
        echo "$out"
        hits=$((hits + $(echo "$out" | wc -l)))
    fi
done
if [ "$hits" -gt 0 ]; then
    echo FAIL
    exit 1
fi
echo PASS
