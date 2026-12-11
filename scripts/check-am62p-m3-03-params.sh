#!/bin/sh
# Rebuild and run the M3-03 host scenes 9 to 12 (see check-am62p-m3-03-c.sh)
# over a fixed matrix of M3_* parameter sets given as -D overrides.
#
# Usage: scripts/check-am62p-m3-03-params.sh [OUT_DIR]
#        (default: target/am62p-m3-03-params)
# Environment: CC (default cc); PARAMS_SETS = space-separated set names to
# run instead of the whole matrix (default: all).
#
# One line per set: "PARAMS <set>: PASS|FAIL", then "PARAMS PASS|FAIL".
# A set named fail-* must NOT compile because of a violated _Static_assert;
# it passes when the compiler rejects it with a static-assertion message.
# The set d-sized builds with the flags the params tool derives from a
# synthetic D (fixture, not a measurement).
# Host only: not a board result. Without a C compiler or cargo it prints
# "skipped" and exits 0. Exit status: 0 = PARAMS PASS (or skipped), 1 = else.
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
out=${1:-$root/target/am62p-m3-03-params}
cc=${CC:-cc}
app=$root/tests/board/am62p_r5f_m3_03
base=$root/tests/board/am62p_r5f
tp=$root/backends/twoplane

command -v "$cc" >/dev/null 2>&1 || { echo "skipped: no C compiler ($cc)"; exit 0; }
command -v cargo >/dev/null 2>&1 || { echo "skipped: cargo is not on PATH"; exit 0; }

# name|flags. Defaults in m3_03_scenes.c: LATCH_TIMEOUT_MS 200, STOP_C_MS 1000,
# BURST_N 3, BURST_FLIP_AT 1, SWEEP_COARSE_STEPS 8, FINE_WINDOW_US 200, STEP 10.
sets='default|
sweep-short|-DM3_SWEEP_FINE_WINDOW_US=40u -DM3_SWEEP_FINE_STEP_US=20u -DM3_SWEEP_COARSE_STEPS=2u
sweep-long|-DM3_SWEEP_FINE_WINDOW_US=2000u -DM3_SWEEP_FINE_STEP_US=5u -DM3_SWEEP_COARSE_STEPS=32u
burst-2-flip0|-DM3_BURST_N=2u -DM3_BURST_FLIP_AT=0u
burst-2-flip1|-DM3_BURST_N=2u -DM3_BURST_FLIP_AT=1u
burst-3-flip2|-DM3_BURST_N=3u -DM3_BURST_FLIP_AT=2u
burst-8-flip7|-DM3_BURST_N=8u -DM3_BURST_FLIP_AT=7u
stop-c-boundary|-DM3_LATCH_TIMEOUT_MS=200u -DM3_STOP_C_MS=201u
latch-boundary|-DM3_LATCH_TIMEOUT_MS=999u -DM3_STOP_C_MS=1000u
fail-stop-c-equal|-DM3_LATCH_TIMEOUT_MS=1000u -DM3_STOP_C_MS=1000u
fail-flip-at-n|-DM3_BURST_N=3u -DM3_BURST_FLIP_AT=3u
fail-burst-1|-DM3_BURST_N=1u -DM3_BURST_FLIP_AT=0u
fail-sweep-step-0|-DM3_SWEEP_FINE_STEP_US=0u'

# Set d-sized: flags from scripts/am62p-m3-03-params.py with a SYNTHETIC D.
# The four timing values below are fixture values chosen to exercise a
# D-sized fine sweep window (2 * D = 600 us, step 30 us); they are NOT
# measurements and say nothing about the board.
dflags=$(python3 "$root/scripts/am62p-m3-03-params.py" --frame-us 16667 \
	--go-set-max-us 100 --commit-to-latch-us 8000 --latch-to-callback-us 300 \
	--flags-only | sed -n "s/^-DEXTRA_CFLAGS='\(.*\)'\$/\1/p") || dflags=
case $dflags in
*-DM3_SWEEP_FINE_WINDOW_US=600u*) ;;
*) echo "fail: params tool gave no D-sized flags: $dflags" >&2; exit 1 ;;
esac
sets="$sets
d-sized|$dflags"

mkdir -p "$out"
(cd "$root" && cargo build --locked -p composition-ffi-staticlib \
	--message-format=json-render-diagnostics) >"$out/cargo.json" || {
	echo "fail: cargo build -p composition-ffi-staticlib" >&2; exit 1; }
lib=$(grep '"reason":"compiler-artifact"' "$out/cargo.json" |
	grep -o '"[^"]*libcomposition_engine\.a"' | tail -n 1 | tr -d '"')
[ -n "$lib" ] && [ -f "$lib" ] || { echo "fail: no libcomposition_engine.a" >&2; exit 1; }

total=0
bad=0
want=${PARAMS_SETS:-}
while IFS='|' read -r name flags; do
	if [ -n "$want" ]; then
		case " $want " in *" $name "*) ;; *) continue ;; esac
	fi
	total=$((total + 1))
	ok=0
	# shellcheck disable=SC2086
	if "$cc" -std=c11 -Wall -Wextra -Werror -pedantic $flags \
		-I"$root/crates/composition-ffi/include" -I"$tp" -I"$base/src" -I"$base/host" \
		-I"$app/src" \
		"$app/host/m3_03_host.c" "$app/src/m3_03_scenes.c" "$base/src/scenes.c" \
		"$tp/ce_twoplane.c" "$lib" -lpthread -ldl -lm -o "$out/$name.bin" \
		>"$out/$name.cc.txt" 2>&1; then
		case $name in
		fail-*) echo "  $name compiled but must not" ;;
		*)
			rc=0
			"$out/$name.bin" >"$out/$name.console.txt" 2>&1 || rc=$?
			if [ "$rc" -eq 0 ] && grep -q '^RESULT PASS' "$out/$name.console.txt" &&
				! grep -q 'FAIL' "$out/$name.console.txt"; then
				ok=1
			else
				echo "  $name: host run rc=$rc, see $out/$name.console.txt"
			fi ;;
		esac
	else
		case $name in
		fail-*)
			if grep -qi 'static assert' "$out/$name.cc.txt"; then
				ok=1
			else
				echo "  $name failed, but not on a static assertion: $out/$name.cc.txt"
			fi ;;
		*) echo "  $name does not compile: $out/$name.cc.txt" ;;
		esac
	fi
	if [ "$ok" -eq 1 ]; then echo "PARAMS $name: PASS"; else echo "PARAMS $name: FAIL"; bad=$((bad + 1)); fi
done <<EOS
$sets
EOS

if [ "$total" -eq 0 ]; then echo "PARAMS FAIL (no set selected)"; exit 1; fi
if [ "$bad" -ne 0 ]; then echo "PARAMS FAIL"; exit 1; fi
echo "PARAMS PASS ($total sets; host only, not a board result)"
