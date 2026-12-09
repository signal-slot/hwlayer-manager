#!/bin/sh
# Rehearse the M3 post-run pipeline on host fixtures, no board, no network:
# console -> trace dump -> am62p-trace-extract -> am62p-console-compare ->
# check-m3-session-dir -> (m3-report-fill -> check-m3-report, if present).
# One PASS/SKIP/FAIL line per step; exit 0 when every step that ran passed.
here=$(cd "$(dirname "$0")" && pwd) || exit 2
fix=$here/testdata/am62p-console/host-run.txt
tmp=$(mktemp -d "${TMPDIR:-/tmp}/m3-rehearsal.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
bad=0
pass() { echo "PASS: $1"; }
skip() { echo "SKIP: $1"; }
fail() { echo "FAIL: $1"; bad=1; }

# (a) console lines: the committed host-run fixture, header comment dropped
if grep -E '^(SCENE|RESULT) ' "$fix" >"$tmp/host.txt" &&
    [ "$(grep -c '^SCENE [1-8] [a-z0-9-]*:' "$tmp/host.txt")" -ge 8 ] &&
    grep -q '^RESULT ' "$tmp/host.txt"; then
    pass "a: console lines from fixture"
else
    fail "a: console lines from fixture"
fi

# (b) wrap into a trace0 dump (cut first line, banner, NUL padding), extract
(
    printf 'tail of an older run: SCENE 8 mixed-fo\n'
    printf 'BEGIN hwlayer-manager board test am62p_r5f\n'
    sed 's/^/[trace] /' "$tmp/host.txt"
    head -c 64 /dev/zero
) >"$tmp/trace.txt"
if python3 -I "$here/am62p-trace-extract.py" "$tmp/trace.txt" >"$tmp/board.txt" 2>"$tmp/ex.err" &&
    [ -s "$tmp/board.txt" ]; then
    pass "b: trace-extract"
else
    fail "b: trace-extract: $(cat "$tmp/ex.err")"
fi

# (c) compare with the host reference
if python3 -I "$here/am62p-console-compare.py" "$tmp/board.txt" "$tmp/host.txt" >"$tmp/cmp.out" 2>&1; then
    pass "c: console-compare"
else
    fail "c: console-compare: $(tail -n 3 "$tmp/cmp.out")"
fi

# (d) session directory with placeholder PNGs
s=$tmp/session
mkdir -p "$s/photos" "$s/verdicts" || exit 2
cp "$tmp/trace.txt" "$s/trace.txt"
n=1
while [ $n -le 8 ]; do
    printf '\211PNG\r\n\032\nplaceholder %s\n' "$n" >"$s/photos/scene$n.png"
    echo "scene $n: placeholder verdict" >"$s/verdicts/scene$n.txt"
    n=$((n + 1))
done
echo "| item | value |" >"$s/board-info.md"
echo "placeholder" >"$s/state-before.txt"
if sh "$here/check-m3-session-dir.sh" "$s" >"$tmp/dir.out" 2>&1; then
    pass "d: check-m3-session-dir"
else
    fail "d: check-m3-session-dir: $(tail -n 3 "$tmp/dir.out")"
fi

# (e) report fill, only when the tool exists. This session holds only
# placeholder photographs and a placeholder board-info, so placeholders
# remain: the filler must run (exit 0, or 1 = placeholders listed; 2 is an
# input error) and write a report. check-m3-report.sh needs real photographs
# and values; scripts/m3-report-fill.test.sh runs it on a fully filled report.
if [ -f "$here/m3-report-fill.py" ]; then
    python3 -I "$here/m3-report-fill.py" --date 2026-01-01 --console "$tmp/board.txt" \
        --board-info "$s/board-info.md" --photos "$s/photos" --verdicts "$s/verdicts" \
        >"$tmp/report.md" 2>"$tmp/fill.err"
    frc=$?
    if [ "$frc" -le 1 ] && [ -s "$tmp/report.md" ]; then
        pass "e: m3-report-fill (exit $frc)"
    else
        fail "e: report: exit $frc: $(tail -n 3 "$tmp/fill.err")"
    fi
else
    skip "e: m3-report-fill.py not on this tip"
fi
exit $bad
