#!/bin/sh
# Test for check-am62p-image-config.sh against fake app directories in $TMPDIR.
here=$(cd "$(dirname "$0")" && pwd)
T=$(mktemp -d "${TMPDIR:-/tmp}/am62p-cfg.XXXXXX") || exit 1
trap 'rm -rf "$T"' EXIT
mk() { # dir
  mkdir -p "$1/src" "$1/boards"
  printf 'CONFIG_RAM_CONSOLE=y\nCONFIG_PRINTK=y\nCONFIG_UART_CONSOLE=n\n' > "$1/prj.conf"
  printf 'CONFIG_OPENAMP_RSC_TABLE=y\n' > "$1/boards/fake.conf"
  printf '#include <hwlayer_am62p/am62p_dss.h>\n' > "$1/src/hw_am62p.c"
  printf 'target_sources(app PRIVATE\n  src/main.c\n  src/hw_am62p.c)\n' > "$1/CMakeLists.txt"
}
fail() { echo "FAIL: $*" >&2; exit 1; }

mk "$T/good"
out=$(sh "$here/check-am62p-image-config.sh" "$T/good") || fail "good app rejected: $out"
echo "$out" | grep -q '^CONFIG PASS CONFIG_OPENAMP_RSC_TABLE$' || fail "no PASS line"
echo "$out" | grep -q '^SUMMARY pass=6 fail=0$' || fail "summary: $out"

mk "$T/bad"
printf 'CONFIG_FOO=y\n' > "$T/bad/boards/fake.conf"
out=$(sh "$here/check-am62p-image-config.sh" "$T/bad") && fail "missing resource table accepted"
echo "$out" | grep -q '^CONFIG FAIL CONFIG_OPENAMP_RSC_TABLE$' || fail "no FAIL line: $out"
echo "$out" | grep -q '^SUMMARY pass=5 fail=1$' || fail "bad summary: $out"

mk "$T/bad2"
: > "$T/bad2/src/hw_am62p.c"
sh "$here/check-am62p-image-config.sh" "$T/bad2" | grep -q '^CONFIG FAIL DSS_DRIVER_HEADER$' || fail "missing DSS header not caught"
echo "PASS"
