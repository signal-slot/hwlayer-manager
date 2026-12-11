#!/bin/sh
# Self-test of check-am62p-m3-03-link.sh on a plain host: skip paths and the
# map parse path (through M3_03_LINK_MAP). Needs python3; no west, no Zephyr.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
sc=$here/check-am62p-m3-03-link.sh
t=${TMPDIR:-/var/tmp}/am62p-m3-03-link-test.$$
trap 'rm -rf "$t"' EXIT
mkdir -p "$t/empty"

die() { echo "FAIL: $1"; exit 1; }

# skip: each variable missing in turn
for miss in YAKOGL_DIR ZEPHYR_WORKSPACE ZEPHYR_SDK_INSTALL_DIR; do
    out=$(env -u YAKOGL_DIR -u ZEPHYR_WORKSPACE -u ZEPHYR_SDK_INSTALL_DIR -u M3_03_LINK_MAP \
        YAKOGL_DIR=$t ZEPHYR_WORKSPACE=$t ZEPHYR_SDK_INSTALL_DIR=$t \
        env -u "$miss" sh "$sc") || die "$miss missing: exit not 0"
    case $out in "SKIP: $miss is not set") ;; *) die "$miss: got '$out'" ;; esac
done
# skip: west not found
out=$(env -u M3_03_LINK_MAP YAKOGL_DIR=$t ZEPHYR_WORKSPACE=$t ZEPHYR_SDK_INSTALL_DIR=$t \
    PATH="$t/empty" /bin/sh "$sc") || die "no west: exit not 0"
case $out in "SKIP: west not found"*) ;; *) die "no west: got '$out'" ;; esac

# parse path
cat >"$t/good.map" <<'MAP'
Archive member included to satisfy reference by file (symbol)

cargo/armv7r-none-eabihf/release/libcomposition_engine.a(compiler_builtins-1.rcgu.o)
                              app/libapp.a(main.c.obj) (__aeabi_memclr4)
cargo/armv7r-none-eabihf/release/libcomposition_engine.a(compiler_builtins-2.rcgu.o)
                              app/libapp.a(main.c.obj) (memset)

Linker script and memory map

 .text.__aeabi_memclr4
                0x9ba0c3d4       0x44 cargo/armv7r-none-eabihf/release/libcomposition_engine.a(compiler_builtins-1.rcgu.o)
                0x9ba0c3d4                __aeabi_memclr4
 .text.memset   0x9ba0c500       0x20 cargo/armv7r-none-eabihf/release/libcomposition_engine.a(compiler_builtins-2.rcgu.o)
                0x9ba0c500                memset
MAP
rc=0
out=$(M3_03_LINK_MAP=$t/good.map sh "$sc") || rc=$?
[ "$rc" -eq 0 ] || die "good map: exit $rc: $out"
printf '%s\n' "$out" | grep -q '^SYMBOL __aeabi_memclr4: libcomposition_engine.a(compiler_builtins-1.rcgu.o)$' || die "memclr4 line: $out"
printf '%s\n' "$out" | grep -q '^SYMBOL memset: libcomposition_engine.a(compiler_builtins-2.rcgu.o)$' || die "memset line: $out"
printf '%s\n' "$out" | grep -q '^SYMBOL __aeabi_memclr8: not in map$' || die "memclr8 line: $out"
printf '%s\n' "$out" | grep -q '^SYMBOL memcpy: not in map$' || die "memcpy line: $out"
printf '%s\n' "$out" | grep -q '^LINK PASS$' || die "no LINK PASS"

# wrong supplier: must fail
sed 's#cargo/armv7r-none-eabihf/release/libcomposition_engine.a(compiler_builtins-1.rcgu.o)#libc.a(memclr.o)#' \
    "$t/good.map" >"$t/bad.map"
rc=0
out=$(M3_03_LINK_MAP=$t/bad.map sh "$sc") || rc=$?
[ "$rc" -eq 1 ] || die "bad supplier: exit $rc"
printf '%s\n' "$out" | grep -q '^LINK FAIL' || die "bad supplier: no FAIL line"

# memclr4 absent: must fail
rc=0
M3_03_LINK_MAP=$t/empty/none sh "$sc" >/dev/null 2>&1 || rc=$?
[ "$rc" -eq 1 ] || die "unreadable map: exit $rc"
: >"$t/none.map"
rc=0
M3_03_LINK_MAP=$t/none.map sh "$sc" >/dev/null 2>&1 || rc=$?
[ "$rc" -eq 1 ] || die "empty map: exit $rc"

# build dir under /tmp is refused (only reached with a full environment, so
# use a fake west that must not be called)
printf '#!/bin/sh\nexit 99\n' >"$t/empty/west"; chmod +x "$t/empty/west"
mkdir -p "$t/driver" "$t/d"
rc=0
env -u M3_03_LINK_MAP YAKOGL_DIR=$t ZEPHYR_WORKSPACE=$t ZEPHYR_SDK_INSTALL_DIR=$t PATH="$t/empty:$PATH" \
    sh "$sc" -d /tmp/x >/dev/null 2>&1 || rc=$?
[ "$rc" -ne 0 ] || die "-d /tmp accepted"
# a failing build fails the check
mkdir -p "$t/d/driver"
rc=0
env -u M3_03_LINK_MAP YAKOGL_DIR=$t/d ZEPHYR_WORKSPACE=$t ZEPHYR_SDK_INSTALL_DIR=$t PATH="$t/empty:$PATH" \
    sh "$sc" -d "$t/b" >/dev/null 2>&1 || rc=$?
[ "$rc" -eq 1 ] || die "failing west: exit $rc"
echo "ok: check-am62p-m3-03-link self-test"
