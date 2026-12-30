#!/bin/sh
# Self-test for board-compare-table.py. Test data is SYNTHETIC (invented).
here=$(cd "$(dirname "$0")" && pwd) || exit 2
d=$here/testdata/board-compare-table
tmp=${TMPDIR:-/tmp}/bct.$$
mkdir -p "$tmp" || exit 2
trap 'rm -rf "$tmp"' EXIT
fail=0

bad() { echo "FAIL: $1"; fail=1; }
has() { printf '%s\n' "$out" | grep -qF -- "$1" || bad "missing: $1"; }
hasnt() { printf '%s\n' "$out" | grep -qF -- "$1" && bad "unexpected: $1"; }

out=$(python3 -I "$here/board-compare-table.py" "$d/synthetic-a.txt" "$d/synthetic-b-variant.txt") || { echo "FAIL: exit"; exit 1; }

n=$(printf '%s\n' "$out" | grep -c '^|')
[ "$n" -eq 11 ] || bad "expected 11 table lines (header, rule, 9 rows), got $n"
cells=$(printf '%s\n' "$out" | grep '^|' | awk -F'|' 'NF != 5' | wc -l)
[ "$cells" -eq 0 ] || bad "every table line needs metric + 2 board cells"
for r in commit_to_latched latched_to_released late_frames dropped timeouts cpu rss bandwidth power; do
    has "| $r |"
done
has "16.70 ms (16.60..16.90) [observed 2026-01-01]"
has "20.00 ms (19.00..21.00) [observed 2026-01-02]"
has "| latched_to_released | 16.70 ms (16.60..16.80) [observed 2026-01-01] | not measured |"
has "| bandwidth | not available | not available |"
has "| power | not available | not available |"
hasnt "77"
has "synthetic-board-b (variant) |"
hasnt "synthetic-board-a (variant)"
has "- docs/observed/synthetic-a.md"
has "- docs/observed/synthetic-b.md"

printf '%s\n' "$out" > "$tmp/t.md"
sh "$here/check-doc-tags.sh" "$tmp/t.md" > /dev/null || bad "check-doc-tags rejects the table"

python3 -I "$here/board-compare-table.py" "$d/synthetic-undated.txt" > /dev/null 2> "$tmp/err"
rc=$?
[ "$rc" -eq 2 ] || bad "undated input: exit $rc, want 2"
grep -q "date" "$tmp/err" || bad "undated input: no message about date"

# YUV-top marks, one per spelling (SYNTHETIC input, written here).
i=0
for line in "RUN variant=yuv-top" "RUN date=2026-01-02 mode=dry-run top_format=NV12" \
    "SUMMARY runs=1 variant=top_format=YUYV" \
    "SUMMARY runs=1 variant=alpha=0xffff,top_format=NV12"; do
    i=$((i + 1))
    printf '%s\n' "# date: 2026-01-02" "# board: synthetic-yuv" \
        "# page: docs/observed/synthetic-yuv.md" "$line" \
        'METRIC id=latched_to_released unit=ms median=16.7' > "$tmp/yuv$i.txt"
    out=$(python3 -I "$here/board-compare-table.py" "$tmp/yuv$i.txt") || bad "yuv input $i: exit"
    has "| metric | synthetic-yuv (variant) |"
done

[ "$fail" -eq 0 ] && echo "board-compare-table: ok"
exit "$fail"
