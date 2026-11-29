#!/bin/sh
# Build tests/qemu/am62p_r5f_scenes for upstream Zephyr's qemu_cortex_r5, run
# it in QEMU and compare its console with the host reference.
#
# This is QEMU EMULATION, not an AM62P observation: the app runs the AM62P
# board test's scene sequence on a fake display driver. What it shows is
# that the engine's C API links into a real Zephyr firmware build for a
# Cortex-R5 and runs there (M3-05).
#
# Usage: scripts/run-qemu-r5-scenes.sh [--build-dir DIR]
#   --build-dir DIR  where west builds (default: $TMPDIR/qemu-r5-scenes, or
#                    <repo>/target/qemu-r5-scenes when TMPDIR is unset or
#                    under /tmp; never /tmp)
#
# Environment:
#   ZEPHYR_WORKSPACE        west workspace holding zephyr/ (scripts/prepare-zephyr.sh)
#   ZEPHYR_SDK_INSTALL_DIR  Zephyr SDK with the arm-zephyr-eabi toolchain
#   ZEPHYR_VENV             optional: a Python venv whose bin/ has west; it is
#                           put first on PATH
#   QEMU_BIN_PATH           optional: the directory of qemu-system-xilinx-aarch64
#                           (the Zephyr SDK's host tools have it); else the
#                           SDK's host tools and PATH are searched
#   QEMU_R5_TIMEOUT         seconds the QEMU run may take (default 120)
#
# Output: the build's ELF size, the app's console, then one last line:
#   QEMU-R5 SKIP: <reason>   something needed is missing; exit 0
#   QEMU-R5 PASS             built, ran, console equals the reference; exit 0
#   QEMU-R5 FAIL: <reason>   exit 1
# Exit 2: bad usage.
#
# The reference is scripts/testdata/am62p-console/host-run.txt. Its SCENE and
# RESULT lines must equal the QEMU run's, except the vsync count in RESULT.
set -u

root=$(cd "$(dirname "$0")/.." && pwd) || exit 2
app=$root/tests/qemu/am62p_r5f_scenes
reference=$root/scripts/testdata/am62p-console/host-run.txt
board=qemu_cortex_r5
rust_target=armv7r-none-eabihf
qemu=qemu-system-xilinx-aarch64

skip() { echo "QEMU-R5 SKIP: $1"; exit 0; }
fail() { echo "QEMU-R5 FAIL: $1"; exit 1; }

build=
while [ $# -gt 0 ]; do
	case $1 in
	--build-dir)
		[ $# -ge 2 ] || { echo "error: --build-dir needs a directory" >&2; exit 2; }
		build=$2
		shift
		;;
	-h | --help)
		sed -n '2,31p' "$0" | sed 's/^# \{0,1\}//'
		exit 0
		;;
	*) echo "error: unknown argument $1" >&2; exit 2 ;;
	esac
	shift
done

# ---- What the build and the run need; anything missing is a SKIP ----

[ -n "${ZEPHYR_WORKSPACE:-}" ] || skip "ZEPHYR_WORKSPACE is not set"
[ -d "$ZEPHYR_WORKSPACE/zephyr" ] ||
	skip "ZEPHYR_WORKSPACE has no zephyr directory (no workspace)"
[ -d "$ZEPHYR_WORKSPACE/zephyr/boards/qemu/cortex_r5" ] ||
	skip "the workspace has no board $board (zephyr/boards/qemu/cortex_r5)"

[ -n "${ZEPHYR_SDK_INSTALL_DIR:-}" ] || skip "ZEPHYR_SDK_INSTALL_DIR is not set"
[ -x "$ZEPHYR_SDK_INSTALL_DIR/gnu/arm-zephyr-eabi/bin/arm-zephyr-eabi-gcc" ] ||
	[ -x "$ZEPHYR_SDK_INSTALL_DIR/arm-zephyr-eabi/bin/arm-zephyr-eabi-gcc" ] ||
	skip "ZEPHYR_SDK_INSTALL_DIR has no arm-zephyr-eabi toolchain (no SDK)"

if [ -n "${ZEPHYR_VENV:-}" ] && [ -x "$ZEPHYR_VENV/bin/west" ]; then
	PATH=$ZEPHYR_VENV/bin:$PATH
	export PATH
fi
command -v west > /dev/null 2>&1 || skip "west not found on PATH"
command -v cargo > /dev/null 2>&1 || skip "cargo not found on PATH"
libdir=$(rustc --print target-libdir --target "$rust_target" 2> /dev/null)
[ -n "$libdir" ] && [ -d "$libdir" ] ||
	skip "Rust target $rust_target is not installed (rustup target add $rust_target)"

# Zephyr's qemu_cortex_r5 does not run on a plain qemu-system-arm: its
# board.cmake asks for $qemu (Xilinx's QEMU, machine arm-generic-fdt), which
# the Zephyr SDK's host tools provide. Zephyr looks in QEMU_BIN_PATH, then on
# PATH; the SDK's host tools directories are tried here as well.
qemu_dir=
for d in "${QEMU_BIN_PATH:-}" \
	"$ZEPHYR_SDK_INSTALL_DIR/sysroots/x86_64-pokysdk-linux/usr/bin" \
	"$ZEPHYR_SDK_INSTALL_DIR/hosttools/sysroots/x86_64-pokysdk-linux/usr/bin"; do
	if [ -n "$d" ] && [ -x "$d/$qemu" ]; then
		qemu_dir=$d
		break
	fi
done
if [ -n "$qemu_dir" ]; then
	QEMU_BIN_PATH=$qemu_dir
	export QEMU_BIN_PATH
else
	# An unusable QEMU_BIN_PATH would hide the one on PATH from Zephyr.
	unset QEMU_BIN_PATH
	command -v "$qemu" > /dev/null 2>&1 ||
		skip "$qemu not found (QEMU_BIN_PATH, the SDK's host tools, PATH)"
fi
command -v timeout > /dev/null 2>&1 || skip "timeout not found on PATH"

# ---- Build ----

if [ -z "$build" ]; then
	case ${TMPDIR:-} in
	'' | /tmp | /tmp/* | /var/tmp | /var/tmp/*) build=$root/target/qemu-r5-scenes ;;
	*) build=$TMPDIR/qemu-r5-scenes ;;
	esac
fi
case $build in
/tmp | /tmp/* | /var/tmp | /var/tmp/*) echo "error: the build directory must not be under /tmp" >&2; exit 2 ;;
esac
mkdir -p "$build" || fail "cannot create the build directory"
build=$(cd "$build" && pwd) || fail "cannot enter the build directory"
log=$build/qemu-r5-scenes.log

export ZEPHYR_WORKSPACE ZEPHYR_SDK_INSTALL_DIR
ZEPHYR_BASE=$ZEPHYR_WORKSPACE/zephyr
ZEPHYR_TOOLCHAIN_VARIANT=zephyr
export ZEPHYR_BASE ZEPHYR_TOOLCHAIN_VARIANT

zephyr_version=$(awk -F' = ' '/^VERSION_MAJOR/ { a = $2 } /^VERSION_MINOR/ { b = $2 }
	/^PATCHLEVEL/ { c = $2 } END { print a "." b "." c }' "$ZEPHYR_BASE/VERSION" 2> /dev/null)
sdk_version=$(sed -n 1p "$ZEPHYR_SDK_INSTALL_DIR/sdk_version" 2> /dev/null)
echo "== west build -p always -b $board (Zephyr ${zephyr_version:-unknown}, SDK ${sdk_version:-unknown})"
# west finds its build command only inside the workspace.
if ! (cd "$ZEPHYR_WORKSPACE" && west build -p always -b "$board" -d "$build/west" "$app") \
	> "$build/build.log" 2>&1; then
	tail -n 40 "$build/build.log"
	fail "west build failed (full log: build.log in the build directory)"
fi
elf=$build/west/zephyr/zephyr.elf
[ -f "$elf" ] || fail "the build left no zephyr.elf"

echo "== size of zephyr.elf"
size_tool=$(ls "$ZEPHYR_SDK_INSTALL_DIR"/gnu/arm-zephyr-eabi/bin/arm-zephyr-eabi-size \
	"$ZEPHYR_SDK_INSTALL_DIR"/arm-zephyr-eabi/bin/arm-zephyr-eabi-size 2> /dev/null | sed -n 1p)
if [ -n "$size_tool" ]; then
	"$size_tool" "$elf" | sed "s|$build/west/||"
else
	echo "(no arm-zephyr-eabi-size in the SDK)"
fi

# ---- Run ----

limit=${QEMU_R5_TIMEOUT:-120}
echo "== west build -t run (QEMU emulation, at most $limit s)"
# timeout puts the run in its own process group and signals all of it, so a
# QEMU that never exits does not stay behind.
(cd "$ZEPHYR_WORKSPACE" && timeout -k 5 "$limit" west build -d "$build/west" -t run) \
	< /dev/null > "$log.raw" 2>&1
rc=$?
tr -d '\r' < "$log.raw" > "$log"
rm -f "$log.raw"

# The app's console: from scenes.c's BEGIN line to the app's last line.
sed -n '/BEGIN hwlayer-manager board test/,/^QEMU-R5-APP [A-Z]/p' "$log"

[ "$rc" -ne 124 ] && [ "$rc" -ne 137 ] || fail "the QEMU run did not end within $limit s"

# SCENE and RESULT lines, without the vsync count (simulated on both sides,
# with different clocks).
lines() {
	grep -E '^(SCENE|RESULT) ' "$1" | sed 's/vsyncs [0-9][0-9]*/vsyncs N/'
}
lines "$reference" > "$build/expected.txt"
lines "$log" > "$build/actual.txt"
[ -s "$build/expected.txt" ] || fail "the reference has no SCENE or RESULT line"
[ -s "$build/actual.txt" ] || {
	tail -n 20 "$log"
	fail "the run printed no SCENE or RESULT line"
}
if ! diff -u "$build/expected.txt" "$build/actual.txt"; then
	fail "SCENE/RESULT lines differ from scripts/testdata/am62p-console/host-run.txt"
fi
grep -q '^QEMU-R5-APP PASS$' "$log" || fail "the app did not print QEMU-R5-APP PASS"
[ "$rc" -eq 0 ] || fail "west build -t run returned $rc"

echo "== SCENE/RESULT lines equal the host reference (vsync count ignored)"
echo "QEMU-R5 PASS"
