#!/bin/sh
# Build the M3-03 draft host program (tests/board/am62p_r5f_m3_03/host) with
# AddressSanitizer and UndefinedBehaviorSanitizer, run it, and print PASS or FAIL.
#
# Usage: scripts/check-am62p-m3-03-sanitize.sh
# Env:   CC            compiler (default: gcc, else clang, else cc)
#        M3_03_APP_DIR the M3-03 app directory (default tests/board/am62p_r5f_m3_03;
#                      the self-test points it at a modified copy)
# Exit:  0 = PASS or "SKIP:", 1 = FAIL. Host only; not a board result.
# Same sources as check-am62p-m3-03-c.sh; the Rust engine library is linked
# unsanitized, so only the C code is instrumented.
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
app=${M3_03_APP_DIR:-$root/tests/board/am62p_r5f_m3_03}
base=$root/tests/board/am62p_r5f
tp=$root/backends/twoplane

skip() { echo "SKIP: $1"; exit 0; }

cc=${CC:-}
if [ -z "$cc" ]; then
	for c in gcc clang cc; do
		if command -v "$c" >/dev/null 2>&1; then cc=$c; break; fi
	done
fi
if [ -z "$cc" ] || ! command -v "$cc" >/dev/null 2>&1; then skip "no C compiler"; fi
command -v cargo >/dev/null 2>&1 || skip "cargo is not on PATH"

tmp=$(mktemp -d "${TMPDIR:-.}/m3-03-sanitize.XXXXXX")
trap 'rm -rf "$tmp"' EXIT INT TERM

san="-fsanitize=address,undefined -fno-omit-frame-pointer -fno-sanitize-recover=all"

# Does the compiler link and run with the sanitizers?
printf 'int main(void){return 0;}\n' >"$tmp/probe.c"
# shellcheck disable=SC2086
if ! "$cc" $san "$tmp/probe.c" -o "$tmp/probe" >/dev/null 2>&1 ||
	! "$tmp/probe" >/dev/null 2>&1; then
	skip "$cc has no working ASan/UBSan"
fi

if ! (cd "$root" && cargo build --locked -p composition-ffi-staticlib \
	--message-format=json-render-diagnostics) >"$tmp/cargo.json" 2>"$tmp/cargo.err"; then
	echo "FAIL: cargo build -p composition-ffi-staticlib"
	cat "$tmp/cargo.err"
	exit 1
fi
lib=$(grep '"reason":"compiler-artifact"' "$tmp/cargo.json" |
	grep -o '"[^"]*libcomposition_engine\.a"' | tail -n 1 | tr -d '"')
if [ -z "$lib" ] || [ ! -f "$lib" ]; then
	echo "FAIL: cargo reported no libcomposition_engine.a"
	exit 1
fi

# shellcheck disable=SC2086
if ! "$cc" -std=c11 -g -O1 $san \
	-I"$root/crates/composition-ffi/include" -I"$tp" -I"$base/src" -I"$base/host" \
	-I"$app/src" \
	"$app/host/m3_03_host.c" "$app/src/m3_03_scenes.c" "$base/src/scenes.c" \
	"$tp/ce_twoplane.c" "$lib" -lpthread -ldl -lm -o "$tmp/m3_03_host" 2>"$tmp/cc.err"; then
	echo "FAIL: compile with sanitizers ($cc)"
	cat "$tmp/cc.err"
	exit 1
fi

rc=0
ASAN_OPTIONS=detect_leaks=1 UBSAN_OPTIONS=print_stacktrace=1:halt_on_error=1 \
	"$tmp/m3_03_host" >"$tmp/console.txt" 2>&1 || rc=$?
if [ "$rc" -ne 0 ] || grep -qE 'AddressSanitizer|LeakSanitizer|runtime error:' "$tmp/console.txt"; then
	echo "FAIL: exit $rc under ASan/UBSan ($cc)"
	cat "$tmp/console.txt"
	exit 1
fi
echo "PASS: M3-03 host program clean under ASan and UBSan ($cc; not a board result)"
