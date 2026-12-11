#!/bin/sh
# Static check: does a yakogl checkout support a 32-bit AM62P R5F display
# build?  One check per blocker B1..B5 of docs/am62p-r5f-yakogl-gap.md.
# B6 and B7 of that file are runtime questions and are not checked here.
#
# Usage: check-yakogl-r5f-ready.sh [YAKOGL_DIR]   (default: $YAKOGL_DIR)
# Output: "BLOCKER <name>: <file>:<line>" or "CLEAR <name>" per check, then
#         "YAKOGL R5F READY" (exit 0) or "YAKOGL R5F NOT READY (n blockers)"
#         (exit 1).  No path: usage line, exit 2.  Paths are relative to the
#         yakogl checkout.  Nothing in the checkout is changed.
set -eu

Y=${1:-${YAKOGL_DIR:-}}
if [ -z "$Y" ]; then
	echo "usage: check-yakogl-r5f-ready.sh YAKOGL_DIR   (or set YAKOGL_DIR)"
	exit 2
fi
if [ ! -d "$Y/driver" ]; then
	echo "check-yakogl-r5f-ready.sh: not a yakogl checkout (no driver/ directory)" >&2
	exit 2
fi
cd "$Y"

n=0
blocker() { echo "BLOCKER $1: $2"; n=$((n + 1)); }
clear_() { echo "CLEAR $1"; }

# first "file:line" where grep -n finds ERE $1 in file $2 (empty if none)
first() { grep -nE -- "$1" "$2" 2>/dev/null | head -n 1 | sed -n "s|^\([0-9]*\):.*|$2:\1|p"; }

# B1: 'depends on ARM64' alone (no '||') inside the DSS or DSI config block.
b1=$(awk '
	/^config /   { cur = ($2 == "YAKOGL_DRV_DSS_AM62P" || $2 == "YAKOGL_DRV_DSI_CDNS_J721E") }
	cur && /^[ \t]*depends on ARM64[ \t]*$/ { print FILENAME ":" FNR; exit }
' driver/zephyr/Kconfig.am62p 2>/dev/null || true)
if [ -n "$b1" ]; then blocker kconfig-arm64 "$b1"; else clear_ kconfig-arm64; fi

# B2: CMake refuses a non-arm64 image or only knows the aarch64 Rust target.
b2=$(first 'is built for aarch64 only' driver/zephyr/CMakeLists.txt)
if [ -z "$b2" ] && [ -f driver/zephyr/CMakeLists.txt ] &&
	! grep -q 'armv7r' driver/zephyr/CMakeLists.txt; then
	b2=$(first 'set\(YAKOGL_DRIVERS_RUST_TARGET' driver/zephyr/CMakeLists.txt)
fi
if [ -n "$b2" ]; then blocker cmake-aarch64-only "$b2"; else clear_ cmake-aarch64-only; fi

# B3: Rust layout assertions with LP64 numbers and no pointer-width cfg.
b3=
for f in driver/rust/src/env.rs driver/rust/src/ffi/am62p.rs driver/rust/src/ffi/board.rs; do
	[ -f "$f" ] || continue
	if grep -qE 'assert!\((size_of|offset_of)' "$f" && ! grep -q 'target_pointer_width' "$f"; then
		b3=$(first 'assert!\((size_of|offset_of)' "$f")
		break
	fi
done
if [ -n "$b3" ]; then blocker rust-layout-asserts "$b3"; else clear_ rust-layout-asserts; fi

# B4: C header refuses non-LP64 targets.
b4=$(first '#error.*LP64' driver/rust/include/yakogl_drivers.h)
if [ -n "$b4" ]; then blocker header-lp64 "$b4"; else clear_ header-lp64; fi

# B5: tisci_poll.h declares the API, but only the Zephyr-TISCI-driver
# implementation (lib/tisci_zephyr) defines it: no polling client for the R5F.
b5=
if [ -f driver/include/yakogl_drv/tisci_poll.h ]; then
	impl=$(grep -rlE --include='*.c' --include='*.rs' \
		'^(int|pub .*fn) +yakogl_drv_tisci_version *\(' driver 2>/dev/null |
		grep -v '^driver/lib/tisci_zephyr/' || true)
	if [ -z "$impl" ]; then
		b5=$(first 'yakogl_drv_tisci_version' driver/include/yakogl_drv/tisci_poll.h)
	fi
fi
if [ -n "$b5" ]; then blocker tisci-poll-client "$b5"; else clear_ tisci-poll-client; fi

if [ "$n" -eq 0 ]; then
	echo "YAKOGL R5F READY"
	exit 0
fi
echo "YAKOGL R5F NOT READY ($n blockers)"
exit 1
