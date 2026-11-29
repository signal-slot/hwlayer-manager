#!/bin/sh
# Self-test for metrics-table.py. Fixtures are inline and synthetic (invented
# numbers and dates), not board data.
set -u
cd "$(dirname "$0")" || exit 1
T="python3 -I metrics-table.py"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
tmp=$(mktemp -d "${TMPDIR:-.}/mtab.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT

cat >"$tmp/run1.txt" <<'EOF'
# synthetic
RUN date=2026-01-02 side=linux tool=trace-to-metrics
METRIC id=M-1.median name="frame interval median" unit=ms value=16.667000
METRIC id=M-3.dropped name="dropped frames" unit=frames value=0
harness note, ignored
METRIC id=M-5.plane name="plane assignment" value=layer 0 plane 31 zpos 0
EOF
cat >"$tmp/run2.txt" <<'EOF'
RUN date=2026-01-02 side=linux tool=trace-to-metrics
METRIC id=M-3.dropped name="dropped frames" unit=frames value=2
METRIC id=M-3.timeouts name="latch timeouts" unit=events value=1
EOF
cat >"$tmp/x.txt" <<'EOF'
RUN date=2026-01-03 side=linux run=repeat-3
METRIC id=M-1.median name="frame interval median" unit=ms value=16.700000
METRIC id=M-3.dropped name="dropped frames" unit=frames value=
EOF

# Default columns: first appearance order over the files.
cat >"$tmp/want-default" <<'EOF'
| Run | Date | M-1.median | M-3.dropped | M-5.plane | M-3.timeouts |
| --- | --- | --- | --- | --- | --- |
| run1 | 2026-01-02 | 16.667000 ms | 0 frames | layer 0 plane 31 zpos 0 | not measured |
| run2 | 2026-01-02 | not measured | 2 frames | not measured | 1 events |
| repeat-3 | 2026-01-03 | 16.700000 ms | not measured | not measured | not measured |
EOF
$T "$tmp/run1.txt" "$tmp/run2.txt" "$tmp/x.txt" >"$tmp/got-default" || bad "default exit"
cmp -s "$tmp/want-default" "$tmp/got-default" && ok "default table exact" || {
	bad "default table exact"; diff "$tmp/want-default" "$tmp/got-default"; }

# --metrics chooses and orders; an id no run has is all 'not measured'.
cat >"$tmp/want-sel" <<'EOF'
| Run | Date | M-3.timeouts | M-1.median | M-4.cpu |
| --- | --- | --- | --- | --- |
| run2 | 2026-01-02 | 1 events | not measured | not measured |
| run1 | 2026-01-02 | not measured | 16.667000 ms | not measured |
EOF
$T --metrics M-3.timeouts,M-1.median,M-4.cpu "$tmp/run2.txt" "$tmp/run1.txt" >"$tmp/got-sel" || bad "select exit"
cmp -s "$tmp/want-sel" "$tmp/got-sel" && ok "--metrics table exact" || {
	bad "--metrics table exact"; diff "$tmp/want-sel" "$tmp/got-sel"; }

# Input errors are exit 2.
printf 'METRIC id=a unit=ms value=1\n' >"$tmp/nodate.txt"
printf 'RUN date=2026-01-02\nRUN date=2026-01-03\n' >"$tmp/twodates.txt"
printf 'RUN date=2026-01-02\nMETRIC id=a value=1\nMETRIC id=a value=2\n' >"$tmp/dup.txt"
printf 'RUN date=2026-01-02\nMETRIC name="x" value=1\n' >"$tmp/noid.txt"
for f in nodate twodates dup noid; do
	$T "$tmp/$f.txt" >/dev/null 2>&1
	[ $? -eq 2 ] && ok "$f exit 2" || bad "$f exit 2"
done
$T "$tmp/nonexistent.txt" >/dev/null 2>&1
[ $? -eq 2 ] && ok "unreadable exit 2" || bad "unreadable exit 2"
$T --metrics a,,b "$tmp/run1.txt" >/dev/null 2>&1
[ $? -eq 2 ] && ok "empty --metrics id exit 2" || bad "empty --metrics id exit 2"

[ $fail -eq 0 ] && echo "metrics-table: all ok"
exit $fail
