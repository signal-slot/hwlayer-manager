#!/bin/sh
# Host check: composition-core and composition-ffi-staticlib build for
# armv7r-none-eabihf, the architecture of the AM62P MCU R5F (M3-05 input).
#
# Usage: scripts/check-armv7r-builds.sh
#
# Runs:
#   cargo build -p composition-core --target armv7r-none-eabihf
#   cargo build -p composition-ffi-staticlib --no-default-features \
#     --features panic-handler --target armv7r-none-eabihf --release
# and prints "PASS armv7r <crate>" or "FAIL armv7r <crate>" for each.
# It is a host build, not a hardware result.
#
# If the Rust target is not installed the script prints
# "SKIP: target not installed" and exits 0. It never installs anything.
#
# Exit: 0 both built or skipped, 1 a build failed, 2 bad usage.
set -eu

target=armv7r-none-eabihf

if [ $# -ne 0 ]; then
	echo "usage: $0" >&2
	exit 2
fi

root=$(cd "$(dirname "$0")/.." && pwd)

# Whole-line match: "armv7r-none-eabihf" must not match a longer name.
if ! rustup target list --installed | grep -Fx -- "$target" >/dev/null; then
	echo "SKIP: target not installed"
	exit 0
fi

cd "$root"
status=0

if cargo build -p composition-core --target "$target"; then
	echo "PASS armv7r composition-core"
else
	echo "FAIL armv7r composition-core"
	status=1
fi

if cargo build -p composition-ffi-staticlib --no-default-features \
	--features panic-handler --target "$target" --release; then
	echo "PASS armv7r composition-ffi-staticlib"
else
	echo "FAIL armv7r composition-ffi-staticlib"
	status=1
fi

exit "$status"
