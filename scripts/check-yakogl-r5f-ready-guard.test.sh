#!/bin/sh
# Test of the B1 rule (DSS/DSI Kconfig depends on ARM64 only) in both places:
# scripts/check-yakogl-r5f-ready.sh and the CMake build guard
# tests/board/am62p_r5f_m3_03/cmake/yakogl_kconfig_guard.cmake, on fixture
# Kconfig text: single line, backslash continuation, 'if' block, fixed forms.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
S="$here/check-yakogl-r5f-ready.sh"
G="$here/../tests/board/am62p_r5f_m3_03/cmake/yakogl_kconfig_guard.cmake"
T=$(mktemp -d "${TMPDIR:-/tmp}/yrg.XXXXXX")
trap 'rm -rf "$T"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# case NAME EXPECT(block|pass) <Kconfig text on stdin>
case_() {
	d=$T/$1; mkdir -p "$d/driver/zephyr"
	cat >"$d/driver/zephyr/Kconfig.am62p"
	set +e
	out=$(sh "$S" "$d" 2>&1 | grep -E '^(BLOCKER|CLEAR) kconfig-arm64'); set -e
	case "$out" in BLOCKER*) got=block ;; CLEAR*) got=pass ;; *) got=? ;; esac
	[ "$got" = "$2" ] && ok "$1: script $2" || bad "$1: script gave '$out', want $2"
	cat >"$T/run.cmake" <<EOF
include("$G")
yakogl_kconfig_arm64_only("$d/driver/zephyr/Kconfig.am62p" R)
if(R)
  message(STATUS "GUARD=block")
else()
  message(STATUS "GUARD=pass")
endif()
EOF
	got=$(cmake -P "$T/run.cmake" 2>&1 | sed -n 's/.*GUARD=//p')
	[ "$got" = "$2" ] && ok "$1: cmake $2" || bad "$1: cmake gave '$got', want $2"
}

case_ single block <<'X2'
config YAKOGL_DRV_DSS_AM62P
	bool "dss"
	depends on ARM64
X2
case_ single-dsi block <<'X2'
config YAKOGL_DRV_DSS_AM62P
	depends on ARM64 || CPU_CORTEX_R5
config YAKOGL_DRV_DSI_CDNS_J721E
	depends on ARM64
X2
case_ continuation block <<'X2'
config YAKOGL_DRV_DSS_AM62P
	bool "dss"
	depends on ARM64 && \
		   FOO
X2
case_ continuation-split block <<'X2'
config YAKOGL_DRV_DSS_AM62P
	depends on \
		ARM64
X2
case_ if-block block <<'X2'
if ARM64
config YAKOGL_DRV_DSS_AM62P
	bool "dss"
endif
X2
case_ if-nested block <<'X2'
if ARM64
if FOO
endif
config YAKOGL_DRV_DSI_CDNS_J721E
	bool "dsi"
endif
X2
case_ fixed-single pass <<'X2'
config YAKOGL_DRV_DSS_AM62P
	depends on ARM64 || CPU_CORTEX_R5
config YAKOGL_DRV_DSI_CDNS_J721E
	depends on ARM64 || CPU_CORTEX_R5
X2
case_ fixed-continuation pass <<'X2'
config YAKOGL_DRV_DSS_AM62P
	depends on ARM64 || \
		   CPU_CORTEX_R5
X2
case_ fixed-if pass <<'X2'
if ARM64 || CPU_CORTEX_R5
config YAKOGL_DRV_DSS_AM62P
	bool "dss"
endif
X2
case_ if-closed-before pass <<'X2'
if ARM64
config YAKOGL_OTHER
endif
config YAKOGL_DRV_DSS_AM62P
	bool "dss"
X2
case_ other-config pass <<'X2'
config YAKOGL_OTHER
	depends on ARM64
config YAKOGL_DRV_DSS_AM62P
	bool "dss"
X2

[ "$fail" -eq 0 ] && echo "all passed"
exit "$fail"
