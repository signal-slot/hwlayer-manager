#!/bin/sh
# Host test for map-symbol-provider.py with synthetic map snippets.
here=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d "${TMPDIR:-/tmp}/mapsym.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
fail=0
cat >"$tmp/a.map" <<'MAP'
Archive member included to satisfy reference by file (symbol)

/opt/sdk/lib/gcc/arm-zephyr-eabi/12/thumb/libgcc.a(_aeabi_memcl.o)
                              /w/build/app/libapp.a(main.c.obj) (__aeabi_uidiv)
/w/build/lib/libcomposition_ffi.a(compiler_builtins-0123abcd.o)
                              /w/build/app/libapp.a(main.c.obj) (__aeabi_memclr4)
/opt/sdk/lib/libc.a(memclr.o)
                              /w/build/app/libapp.a(main.c.obj) (dupsym)
/opt/sdk/lib/libm.a(dup2.o)
                              /w/build/app/libapp.a(main.c.obj) (dupsym)

Discarded input sections

 .text          0x00000000        0x0 junk.o

Linker script and memory map

 .text          0x00001000       0x40 /opt/sdk/lib/gcc/arm-zephyr-eabi/12/thumb/libgcc.a(_aeabi_memcl.o)
                0x00001000                __aeabi_uidiv
 .text.compiler_builtins
                0x00001040       0x20 /w/build/lib/libcomposition_ffi.a(compiler_builtins-0123abcd.o)
                0x00001040                __aeabi_memclr4
 .text          0x00001060       0x10 /opt/sdk/lib/libc.a(memclr.o)
                0x00001060                dupsym
 .text          0x00001070       0x10 /opt/sdk/lib/libm.a(dup2.o)
                0x00001070                dupsym
MAP
out=$(python3 -I "$here/map-symbol-provider.py" "$tmp/a.map" __aeabi_uidiv __aeabi_memclr4 dupsym nosuch); rc=$?
chk() { printf '%s\n' "$out" | grep -qF -- "$1" || { echo "FAIL: missing: $1"; fail=1; }; }
chk 'SYMBOL __aeabi_uidiv: libgcc.a(_aeabi_memcl.o) section .text addr 0x00001000'
chk 'pulled in by libapp.a(main.c.obj) (__aeabi_uidiv)'
chk 'SYMBOL __aeabi_memclr4: libcomposition_ffi.a(compiler_builtins-0123abcd.o) section .text.compiler_builtins addr 0x00001040'
chk 'SYMBOL dupsym: libc.a(memclr.o) section .text addr 0x00001060'
chk 'DUPLICATE libm.a(dup2.o) section .text addr 0x00001070'
chk 'SYMBOL nosuch: not in map'
[ "$rc" = 1 ] || { echo "FAIL: exit $rc, want 1"; fail=1; }
case $out in */opt/*|*/w/build*) echo "FAIL: host path leaked"; fail=1 ;; esac
python3 -I "$here/map-symbol-provider.py" --basename "$tmp/a.map" dupsym >/dev/null || { echo "FAIL: exit for found symbol"; fail=1; }
python3 -I "$here/map-symbol-provider.py" "$tmp/none.map" x >/dev/null 2>&1; [ $? = 2 ] || { echo "FAIL: missing file exit"; fail=1; }
[ $fail = 0 ] && echo "map-symbol-provider.test.sh: PASS"
exit $fail
