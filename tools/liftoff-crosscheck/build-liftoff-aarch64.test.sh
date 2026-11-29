#!/usr/bin/env bash
# Offline test of build-liftoff-aarch64.sh's argument handling and refusals
# (fake trees only, nothing is fetched; the --allow-other-commit case lets the
# host compiler fail on an empty fake tree), plus a check of a cross
# build if one exists: `file` must report a static aarch64 ELF.
# Run: bash tools/liftoff-crosscheck/build-liftoff-aarch64.test.sh
# The cross-built driver is looked up in $LIFTOFF_REAL_AARCH64_BIN, else
# $TMPDIR/liftoff-real-build-aarch64/liftoff-real-driver; absent: skipped.
# Needs $TMPDIR (not /tmp). Never opens a DRM device.
set -u

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
script="$here/build-liftoff-aarch64.sh"
pin=c4226a79b7a52f59bb51789b1eda112658609125
other=0123456789abcdef0123456789abcdef01234567

[ -n "${TMPDIR:-}" ] || {
	echo "TMPDIR must be set" >&2
	exit 2
}
default_bin="$TMPDIR/liftoff-real-build-aarch64/liftoff-real-driver"
root="$(mktemp -d "$TMPDIR/build-liftoff-aarch64-test.XXXXXX")" || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0

# The env that could make the script fetch or pick another source.
unset CONNECTED_DEPS_DIR LIBLIFTOFF_SRC LIBDRM_SRC AARCH64_SYSROOT LIBDRM_CFLAGS LIBDRM_LIBS

run() { # args... ; sets rc, out (stdout) and err (stderr)
	out="$(timeout 20 bash "$script" "$@" 2>"$root/err" </dev/null)"
	rc=$?
	err="$(cat "$root/err")"
}
pass() { echo "ok   $1"; }
bad() {
	echo "FAIL $1: rc=$rc"
	printf '%s\n' "$err"
	fail=1
}
expect_refusal() { # NAME PATTERN args...
	local name="$1" pat="$2"
	shift 2
	run "$@"
	if [ "$rc" -ne 0 ] && [[ $err == *"$pat"* ]] && [ -z "$out" ]; then
		pass "$name"
	else bad "$name"; fi
}

fake_tree() { # DIR COMMIT
	mkdir -p "$1/include"
	: >"$1/include/libliftoff.h"
	: >"$1/alloc.c"
	echo "$2" >"$1/.liftoff-crosscheck-commit"
}
fake_tree "$root/other" "$other"
fake_tree "$root/pinned-$pin" ""

run --help
if [ "$rc" -eq 0 ] && [[ $out == *"Usage: build-liftoff-aarch64.sh"* ]] && [[ $out == *"--native"* ]]; then
	pass "--help"
else bad "--help"; fi

expect_refusal "unknown option" "unknown argument --commit" --commit
expect_refusal "stray argument" "unknown argument somedir" somedir
expect_refusal "--host with --native" "give only one of --host and --native" --host --native
expect_refusal "--build-dir without value" "--build-dir needs a value" --build-dir
expect_refusal "--liftoff-src without value" "--liftoff-src needs a value" --host --liftoff-src
case "$(uname -m)" in
aarch64 | arm64) echo "skip --native on a non-aarch64 machine (this is aarch64)" ;;
*) expect_refusal "--native on $(uname -m)" "--native builds on an aarch64 board" --native ;;
esac
expect_refusal "build dir under /tmp" "is under /tmp or /var/tmp" --host --build-dir /tmp/liftoff-real-test
expect_refusal "build dir under /var/tmp" "is under /tmp or /var/tmp" --host --build-dir=/var/tmp/x
expect_refusal "build dir inside the git tree" "is inside the git tree" --host --build-dir "$here/build"
expect_refusal "cross mode without CONNECTED_DEPS_DIR" "cross mode needs CONNECTED_DEPS_DIR" \
	--build-dir "$root/b-cross"
expect_refusal "host mode without any libliftoff source" "give --liftoff-src, LIBLIFTOFF_SRC or CONNECTED_DEPS_DIR" \
	--host --build-dir "$root/b-host"
expect_refusal "libliftoff at another commit" "not the pinned $pin" \
	--host --build-dir "$root/b-other" --liftoff-src "$root/other"
expect_refusal "unidentifiable libliftoff tree" "is at 'unknown', not the pinned" \
	--host --build-dir "$root/b-unknown" --liftoff-src "$root/pinned-$pin"
mkdir -p "$root/not-liftoff"
expect_refusal "not a libliftoff tree" "is not a libliftoff source tree" \
	--host --build-dir "$root/b-not" --liftoff-src "$root/not-liftoff"

# --allow-other-commit turns the refusal into a warning; the build then fails
# on the empty fake sources, which is fine: only the warning is checked.
run --host --build-dir "$root/b-allow" --liftoff-src "$root/other" --allow-other-commit
if [[ $err == *WARNING*"not the pinned $pin (--allow-other-commit)"* ]] && [[ $err != *"to build it anyway"* ]]; then
	pass "--allow-other-commit warns"
else bad "--allow-other-commit warns"; fi

bin="${LIFTOFF_REAL_AARCH64_BIN:-$default_bin}"
if [ -e "$bin" ]; then
	desc="$(file -b "$bin")"
	case "$desc" in
	*"ELF 64-bit"*"ARM aarch64"*"statically linked"*) echo "ok   cross build is a static aarch64 ELF: $desc" ;;
	*)
		echo "FAIL cross build $bin: $desc"
		fail=1
		;;
	esac
else
	echo "skip no cross build at $bin (run build-liftoff-aarch64.sh first)"
fi

exit "$fail"
