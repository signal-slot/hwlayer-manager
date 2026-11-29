#!/usr/bin/env bash
# End-to-end host test of scripts/m2-compare-report.py on two synthetic trace
# logs (scripts/testdata/m2-compare-e2e): a Linux-format log and an M7-mapping
# log that uses only ev= names of docs/trace-format.md. m2-compare-report.py
# reads RUN/METRIC lines, so each log goes through trace-to-metrics.py first.
# The fixtures are SYNTHETIC: invented numbers, not measurements, no hardware
# claim. The zephyr log lacks the validate event and has fewer commits and
# latches than the linux log, so the report must flag both. No script is changed.
set -u
cd "$(dirname "$0")"
D=testdata/m2-compare-e2e
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
tmp=$(mktemp -d "${TMPDIR:-.}/m2e2e.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT

python3 -I trace-to-metrics.py $D/linux.log >"$tmp/linux.txt" || bad "convert linux"
python3 -I trace-to-metrics.py $D/zephyr.log >"$tmp/zephyr.txt" || bad "convert zephyr"
out=$(python3 -I m2-compare-report.py "$tmp/linux.txt" "$tmp/zephyr.txt") || bad "report exit"
has() { grep -qF -- "$1" <<<"$out" && ok "$2" || bad "$2"; }

has "(measured on Linux 2026-01-02, Zephyr 2026-01-03)" "date header"
has "| M-3.submitted submitted frames | 4 frames | 3 frames | -1 frames |" "frame count mismatch flagged"
has "| M-3.latched latched frames | 4 frames | 2 frames | -2 frames |" "latched count mismatch flagged"
has "| M-3.pending pending at end of log | 0 frames | 1 frames | +1 frames |" "pending frame row"
has "| M-5.plane plane assignment (first validate ok) | layer 0 plane 31 zpos 0 | not measured | not measured |" "missing validate event flagged"
has "| M-1.median frame interval median |" "M-1 median row"
has "| M-6.violations event order violations | 0 events | 0 events |" "order violations row"

python3 -I m2-compare-report.py --json "$tmp/linux.txt" "$tmp/zephyr.txt" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
assert d["zephyr_dates"] == ["2026-01-03"], d
assert len(d["rows"]) >= 8, len(d["rows"])' && ok "json rows and dates" || bad "json rows and dates"
exit $fail
