#!/bin/sh
# Self-test for x2-console-filter.py, synthetic logs only.
# Run: sh scripts/x2-console-filter.test.sh

here=$(cd "$(dirname "$0")" && pwd)
tool=$here/x2-console-filter.py
root=$(mktemp -d "${TMPDIR:-.}/x2-console-filter.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
flt() { python3 -I "$tool" "$@"; }
has() { grep -qF -- "$2" "$1" && ok "$3" || bad "$3"; }
hasnt() { grep -qF -- "$2" "$1" && bad "$3" || ok "$3"; }

E=$(printf '\033')
R=$(printf '\r')
{
	echo "[    1.000000] imx-lcdifv3 32e80000.display-controller: bound"
	echo "[    1.100000] unrelated: thing failed"
	echo "CASE pitch-modeset start$R"
	echo "[    2.000000] $E[31m[drm:drm_atomic_helper_wait_for_flip_done] *ERROR* flip_done timed out$E[0m$R"
	echo "[    2.100000] dwhdmi-imx 32fd8000.hdmi: mode set"
	echo "CASE pitch-modeset end"
	echo "[    3.000000] imx-drm display-subsystem: late note"
	echo "CASE format-sweep start"
	echo "[    4.000000] lcdifv3: FIFO underrun"
	echo "[    4.100000] hdmi: link ok"
	echo "[    4.200000] sdhci: error not ours"
	echo "CASE format-sweep end"
	echo "[    5.000000] drm: WARNING: CPU: 0 at atomic"
} > "$root/log.txt"
{
	echo "[    1.0] drm: ok"
	echo "[    1.1] [drm:foo] fine"
} > "$root/clean.txt"

flt "$root/log.txt" > "$root/o1"; rc=$?
[ $rc = 1 ] && ok "errors exit 1" || bad "errors exit 1 (got $rc)"
has "$root/o1" "[    1.000000] imx-lcdifv3" "timestamp kept"
hasnt "$root/o1" "unrelated" "non-kernel line dropped"
hasnt "$root/o1" "sdhci" "unrelated error dropped"
hasnt "$root/o1" "$E" "ANSI stripped"
hasnt "$root/o1" "$R" "CR stripped"
has "$root/o1" "messages 7 errors 3" "summary counts"

flt "$root/clean.txt" > "$root/o2"; rc=$?
[ $rc = 0 ] && ok "clean exit 0" || bad "clean exit 0 (got $rc)"
has "$root/o2" "messages 2 errors 0" "clean summary"

flt "$root/log.txt" --since "CASE pitch-modeset start" --until "CASE pitch-modeset end" > "$root/o3"; rc=$?
[ $rc = 1 ] && ok "window exit 1" || bad "window exit 1 (got $rc)"
has "$root/o3" "messages 2 errors 1" "window summary"
hasnt "$root/o3" "bound" "before --since dropped"

flt "$root/log.txt" --until "CASE pitch-modeset start" > "$root/o4"; rc=$?
[ $rc = 0 ] && has "$root/o4" "messages 1 errors 0" "until only" || bad "until only"

flt "$root/log.txt" --case-markers > "$root/o5"; rc=$?
[ $rc = 1 ] && ok "cases exit 1" || bad "cases exit 1 (got $rc)"
has "$root/o5" "case pitch-modeset: messages 2 errors 1" "case 1"
has "$root/o5" "case format-sweep: messages 2 errors 1" "case 2"
hasnt "$root/o5" "late note" "outside-case dropped"
has "$root/o5" "total errors 2" "case total"

flt "$root/clean.txt" --case-markers > "$root/o6"; rc=$?
[ $rc = 0 ] && ok "no cases exit 0" || bad "no cases exit 0 (got $rc)"

flt "$root/log.txt" --since "no such marker" >/dev/null 2>&1; rc=$?
[ $rc = 2 ] && ok "missing marker exit 2" || bad "missing marker exit 2 (got $rc)"
flt "$root/nonexistent" >/dev/null 2>&1; rc=$?
[ $rc = 2 ] && ok "missing file exit 2" || bad "missing file exit 2 (got $rc)"
flt >/dev/null 2>&1; rc=$?
[ $rc = 2 ] && ok "no args exit 2" || bad "no args exit 2 (got $rc)"
flt --bogus "$root/log.txt" >/dev/null 2>&1; rc=$?
[ $rc = 2 ] && ok "bad option exit 2" || bad "bad option exit 2 (got $rc)"

[ $fail = 0 ] && echo "all passed" || echo "FAILED"
exit $fail
