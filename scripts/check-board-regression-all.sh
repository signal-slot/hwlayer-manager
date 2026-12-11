#!/bin/sh
# Lint every committed board-regression page and baseline.
# Usage: sh scripts/check-board-regression-all.sh [--root DIR]
# Output: 'ok' or one 'fail <file>: <reason>' line per problem ('note ...' lines
# are informational). Exit 0 ok, 1 fail, 2 usage error.
# See check-board-regression-all-README.md. Needs python3 (board-regression.sh compare).

here=$(cd "$(dirname "$0")" && pwd)
usage() { echo "usage: check-board-regression-all.sh [--root DIR]" >&2; exit 2; }
root=$(cd "$here/.." && pwd)
case $# in
0) ;;
2) [ "$1" = --root ] || usage
   [ -d "$2" ] || { echo "check-board-regression-all.sh: no directory $2" >&2; exit 2; }
   root=$(cd "$2" && pwd) ;;
*) usage ;;
esac
command -v python3 >/dev/null 2>&1 || { echo "check-board-regression-all.sh: python3 missing" >&2; exit 2; }

out=$(mktemp "${TMPDIR:-.}/cbra.XXXXXX") || exit 2
trap 'rm -f "$out"' EXIT HUP INT TERM
fail() { printf 'fail %s: %s\n' "$1" "$2" >>"$out"; }
docs=$root/docs

# (a) dated pages (docs/board-regression.md does not match the glob)
for p in "$docs"/board-regression-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md; do
    [ -f "$p" ] || continue
    r=$(sh "$here/check-board-regression-page.sh" "$p" 2>&1)
    rc=$?
    [ "$rc" -eq 0 ] && continue
    printf '%s\n' "$r" | grep -v '^ok$' | sed "s#^fail $docs/#fail docs/#" >>"$out"
    [ "$rc" -ne 1 ] && fail "docs/${p##*/}" "page check exit $rc"
done

# (b) baselines against their stored summary, (c) display restore
for b in "$docs"/board-regression/*.baseline; do
    [ -f "$b" ] || continue
    name=${b##*/}
    name=${name%.baseline}
    d=$docs/board-regression/$name
    rel=docs/board-regression/$name
    if [ -f "$d/summary.txt" ]; then
        r=$(sh "$here/board-regression.sh" compare "$d/summary.txt" "$b" 2>&1)
        rc=$?
        [ "$rc" -eq 0 ] ||
            fail "$rel.baseline" "summary differs from baseline (compare exit $rc): $(printf '%s' "$r" | head -n 1)"
    else
        # The three committed bundles all store summary.txt, so a missing one fails.
        fail "$rel.baseline" "no stored $rel/summary.txt"
    fi
    if [ -f "$d/display-restore.txt" ] && grep -q 'restore-failed' "$d/display-restore.txt"; then
        fail "$rel/display-restore.txt" "contains restore-failed"
    fi
done

if [ -s "$out" ]; then
    sort -u "$out"
    exit 1
fi
echo ok
