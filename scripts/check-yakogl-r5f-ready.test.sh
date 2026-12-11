#!/bin/sh
# Test for check-yakogl-r5f-ready.sh with two fake yakogl trees.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
S="$here/check-yakogl-r5f-ready.sh"
T=$(mktemp -d "${TMPDIR:-/tmp}/yrr.XXXXXX")
trap 'rm -rf "$T"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
has() { echo "$2" | grep -qF -- "$1" && ok "$3" || bad "$3"; }

mk() { # dir
	mkdir -p "$1/driver/zephyr" "$1/driver/rust/src/ffi" "$1/driver/rust/include" \
		"$1/driver/include/yakogl_drv" "$1/driver/lib/tisci_zephyr" "$1/driver/lib/tisci_poll"
	echo 'int yakogl_drv_tisci_version(const struct device *dev);' >"$1/driver/include/yakogl_drv/tisci_poll.h"
	echo 'int yakogl_drv_tisci_version(const struct device *dev) { return 0; }' >"$1/driver/lib/tisci_zephyr/tisci_zephyr.c"
}

# --- blocked tree
B=$T/blocked; mk "$B"
cat >"$B/driver/zephyr/Kconfig.am62p" <<'X'
config YAKOGL_DRV_DSS_AM62P
	bool "dss"
	depends on ARM64
config YAKOGL_DRV_OTHER
	depends on ARM64
X
printf 'if(X)\n  if(NOT CONFIG_ARM64)\n    message(FATAL_ERROR "yakogl-drivers: libyakogl_drivers.a is built for aarch64 only")\n  endif()\nendif()\n' >"$B/driver/zephyr/CMakeLists.txt"
printf 'fn a(){\n assert!(size_of::<YdEnv>() == 56);\n}\n' >"$B/driver/rust/src/env.rs"
printf '#if defined(__LP64__)\n#else\n#error "yakogl_drivers.h: LP64 targets only"\n#endif\n' >"$B/driver/rust/include/yakogl_drivers.h"
set +e; out=$(sh "$S" "$B"); rc=$?; set -e
[ "$rc" -eq 1 ] && ok "blocked: exit 1" || bad "blocked: exit $rc"
has "BLOCKER kconfig-arm64: driver/zephyr/Kconfig.am62p:3" "$out" "blocked: B1 line"
has "BLOCKER cmake-aarch64-only: driver/zephyr/CMakeLists.txt:3" "$out" "blocked: B2 line"
has "BLOCKER rust-layout-asserts: driver/rust/src/env.rs:2" "$out" "blocked: B3 line"
has "BLOCKER header-lp64: driver/rust/include/yakogl_drivers.h:3" "$out" "blocked: B4 line"
has "BLOCKER tisci-poll-client: driver/include/yakogl_drv/tisci_poll.h:1" "$out" "blocked: B5 line"
has "YAKOGL R5F NOT READY (5 blockers)" "$out" "blocked: verdict"

# --- clean tree
C=$T/clean; mk "$C"
printf 'config YAKOGL_DRV_DSS_AM62P\n\tdepends on ARM64 || CPU_CORTEX_R5\nconfig YAKOGL_DRV_DSI_CDNS_J721E\n\tdepends on ARM64 || CPU_CORTEX_R5\n' >"$C/driver/zephyr/Kconfig.am62p"
printf 'set(YAKOGL_DRIVERS_RUST_TARGET "armv7r-none-eabihf")\n' >"$C/driver/zephyr/CMakeLists.txt"
printf '#[cfg(target_pointer_width = "32")]\nconst _: () = { assert!(size_of::<YdEnv>() == 28); };\n' >"$C/driver/rust/src/env.rs"
printf '#if defined(__LP64__)\n#elif UINTPTR_MAX == 0xffffffff\n#endif\n' >"$C/driver/rust/include/yakogl_drivers.h"
echo 'int yakogl_drv_tisci_version(const struct device *dev) { return 1; }' >"$C/driver/lib/tisci_poll/tisci_poll.c"
set +e; out=$(sh "$S" "$C"); rc=$?; set -e
[ "$rc" -eq 0 ] && ok "clean: exit 0" || bad "clean: exit $rc"
has "YAKOGL R5F READY" "$out" "clean: verdict"
echo "$out" | grep -q BLOCKER && bad "clean: no BLOCKER" || ok "clean: no BLOCKER"
[ "$(echo "$out" | grep -c '^CLEAR ')" -eq 5 ] && ok "clean: five CLEAR" || bad "clean: five CLEAR"

# --- usage and bad path, YAKOGL_DIR
set +e; out=$(env -u YAKOGL_DIR sh "$S"); rc=$?; set -e
[ "$rc" -eq 2 ] && has "usage:" "$out" "no path: usage" && ok "no path: exit 2" || bad "no path: exit $rc"
set +e; YAKOGL_DIR=$C sh "$S" >/dev/null; rc=$?; set -e
[ "$rc" -eq 0 ] && ok "YAKOGL_DIR env" || bad "YAKOGL_DIR env"

[ "$fail" -eq 0 ] && echo "all passed"
exit "$fail"
