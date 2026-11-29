#!/bin/sh
# Tests the SKIP and usage paths of run-qemu-r5-scenes.sh with fake
# environments: an empty workspace, an empty SDK and a PATH that holds only
# stub tools. Nothing is built and no QEMU is run.
# Exit 0: every case behaved as expected.
set -u

here=$(cd "$(dirname "$0")" && pwd) || exit 2
script=$here/run-qemu-r5-scenes.sh
sh_bin=$(command -v sh) || exit 2
dirname_bin=$(command -v dirname) || exit 2

tmp=$(mktemp -d "${TMPDIR:-/tmp}/run-qemu-r5-scenes.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT HUP INT TERM

# The script must see only what a case gives it.
unset ZEPHYR_WORKSPACE ZEPHYR_SDK_INSTALL_DIR ZEPHYR_VENV QEMU_BIN_PATH QEMU_R5_TIMEOUT

# A PATH with nothing but dirname (the script needs it to find itself).
bin=$tmp/bin
mkdir -p "$bin"
ln -s "$dirname_bin" "$bin/dirname"

stub() { # name [body]
	printf '#!/bin/sh\n%s\n' "${2:-exit 0}" > "$bin/$1"
	chmod +x "$bin/$1"
}

# Fake trees, filled step by step.
ws=$tmp/ws
sdk=$tmp/sdk
libdir=$tmp/rustlib/armv7r-none-eabihf/lib

failed=0
# expect <name> <exit status> <last line, a shell pattern> [script args...]
# Uses the environment variables set by the caller.
expect() {
	name=$1 want_rc=$2 want=$3
	shift 3
	out=$(PATH=$bin "$sh_bin" "$script" "$@" 2>&1)
	rc=$?
	last=$(printf '%s\n' "$out" | sed -n '$p')
	# shellcheck disable=SC2254
	case $last in
	$want) match=1 ;;
	*) match=0 ;;
	esac
	if [ "$rc" -ne "$want_rc" ] || [ "$match" -ne 1 ]; then
		echo "FAIL $name: exit $rc (expected $want_rc), last line: $last"
		failed=$((failed + 1))
		return
	fi
	echo "ok $name: $last"
}

# --- usage ---
expect "unknown argument" 2 "error: unknown argument*" --nonsense
expect "--build-dir without a value" 2 "error: --build-dir needs a directory" --build-dir

# --- workspace ---
expect "no ZEPHYR_WORKSPACE" 0 "QEMU-R5 SKIP: ZEPHYR_WORKSPACE is not set"

ZEPHYR_WORKSPACE=$ws
export ZEPHYR_WORKSPACE
mkdir -p "$ws"
expect "workspace without zephyr" 0 "QEMU-R5 SKIP: ZEPHYR_WORKSPACE has no zephyr directory*"

mkdir -p "$ws/zephyr/boards/qemu"
expect "workspace without the board" 0 "QEMU-R5 SKIP: the workspace has no board qemu_cortex_r5*"

# --- SDK ---
mkdir -p "$ws/zephyr/boards/qemu/cortex_r5"
expect "no ZEPHYR_SDK_INSTALL_DIR" 0 "QEMU-R5 SKIP: ZEPHYR_SDK_INSTALL_DIR is not set"

ZEPHYR_SDK_INSTALL_DIR=$sdk
export ZEPHYR_SDK_INSTALL_DIR
mkdir -p "$sdk"
expect "SDK without the toolchain" 0 "QEMU-R5 SKIP: ZEPHYR_SDK_INSTALL_DIR has no arm-zephyr-eabi toolchain*"

# --- tools on PATH ---
mkdir -p "$sdk/gnu/arm-zephyr-eabi/bin"
printf '#!/bin/sh\nexit 0\n' > "$sdk/gnu/arm-zephyr-eabi/bin/arm-zephyr-eabi-gcc"
chmod +x "$sdk/gnu/arm-zephyr-eabi/bin/arm-zephyr-eabi-gcc"
expect "no west" 0 "QEMU-R5 SKIP: west not found on PATH"

# From here on a stub west exists. It must never be called: it fails loudly.
stub west 'echo "the test must not build" >&2; exit 99'
expect "no cargo" 0 "QEMU-R5 SKIP: cargo not found on PATH"

stub cargo 'echo "the test must not build" >&2; exit 99'
expect "no rustc" 0 "QEMU-R5 SKIP: Rust target armv7r-none-eabihf is not installed*"

stub rustc "echo '$libdir'"
expect "Rust target not installed" 0 "QEMU-R5 SKIP: Rust target armv7r-none-eabihf is not installed*"

# --- QEMU ---
mkdir -p "$libdir"
expect "no QEMU" 0 "QEMU-R5 SKIP: qemu-system-xilinx-aarch64 not found*"

# A plain qemu-system-arm is not enough for qemu_cortex_r5.
stub qemu-system-arm
expect "only qemu-system-arm" 0 "QEMU-R5 SKIP: qemu-system-xilinx-aarch64 not found*"

QEMU_BIN_PATH=$tmp/no-such-dir
export QEMU_BIN_PATH
expect "QEMU_BIN_PATH without QEMU" 0 "QEMU-R5 SKIP: qemu-system-xilinx-aarch64 not found*"
unset QEMU_BIN_PATH

# QEMU in the SDK's host tools is found; the next thing missing is timeout.
mkdir -p "$sdk/sysroots/x86_64-pokysdk-linux/usr/bin"
printf '#!/bin/sh\nexit 0\n' > "$sdk/sysroots/x86_64-pokysdk-linux/usr/bin/qemu-system-xilinx-aarch64"
chmod +x "$sdk/sysroots/x86_64-pokysdk-linux/usr/bin/qemu-system-xilinx-aarch64"
expect "QEMU in the SDK host tools, no timeout" 0 "QEMU-R5 SKIP: timeout not found on PATH"

# --- everything present: a build directory under /tmp is refused, unbuilt ---
stub timeout 'echo "the test must not run" >&2; exit 99'
expect "build directory under /tmp" 2 "error: the build directory must not be under /tmp" \
	--build-dir /tmp/run-qemu-r5-scenes-refused
[ ! -e /tmp/run-qemu-r5-scenes-refused ] || {
	echo "FAIL: the refused build directory was created"
	failed=$((failed + 1))
}

if [ "$failed" -ne 0 ]; then
	echo "FAIL: $failed case(s)"
	exit 1
fi
echo "ok: run-qemu-r5-scenes"
