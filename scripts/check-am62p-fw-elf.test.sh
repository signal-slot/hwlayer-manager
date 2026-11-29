#!/bin/sh
# Test of check-am62p-fw-elf.sh with tiny fixture ELFs built at test time
# under $TMPDIR (nothing committed).  Needs clang with lld (32-bit ARM target)
# or arm-none-eabi-gcc; without a compiler only the SKIP path is tested.
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-am62p-fw-elf.sh
tmp=$(mktemp -d "${TMPDIR:-.}/fwelf.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT
pass=0; failn=0
t() { # name, expected-status, expected-last-line-prefix, command...
    name=$1; want=$2; pre=$3; shift 3
    out=$("$@" 2>&1); st=$?
    last=$(echo "$out" | tail -n 1)
    case $last in "$pre"*) lok=1 ;; *) lok=0 ;; esac
    if [ "$st" = "$want" ] && [ $lok = 1 ]; then pass=$((pass+1)); echo "ok   $name"
    else failn=$((failn+1)); echo "FAIL $name (status $st, last '$last')"; echo "$out" | sed 's/^/     /'; fi
}

# SKIP path: a readelf that does not exist.
t skip-no-readelf 0 "SKIP:" env CHECK_FW_ELF_READELF="$tmp/none" sh "$chk" "$tmp/x"
t usage 2 "usage" sh "$chk"

cc=
if command -v arm-none-eabi-gcc >/dev/null 2>&1; then cc=gcc
elif command -v clang >/dev/null 2>&1 && command -v ld.lld >/dev/null 2>&1 &&
     echo 'int _start(void){return 0;}' > "$tmp/p.c" &&
     clang --target=armv7r-none-eabi -ffreestanding -nostdlib -fuse-ld=lld \
        "$tmp/p.c" -o "$tmp/p.elf" 2>/dev/null; then cc=clang; fi

have_readelf=
for r in readelf arm-zephyr-eabi-readelf llvm-readelf; do
    if command -v "$r" >/dev/null 2>&1; then have_readelf=1; break; fi
done
if [ -z "$cc" ] || [ -z "$have_readelf" ]; then
    echo "SKIP: no ARM-capable compiler or no readelf; only the SKIP path ran"
    if [ "$failn" = 0 ]; then exit 0; else exit 1; fi
fi

# Synthetic layout: code at 0x1000, resource table right after.
cat > "$tmp/l.ld" <<'EOF'
ENTRY(_start)
MEMORY { M (rwx) : ORIGIN = 0x1000, LENGTH = 0x1000
         F (rwx) : ORIGIN = 0x8000, LENGTH = 0x100 }
PHDRS { m PT_LOAD; f PT_LOAD; }
SECTIONS {
  .text : { *(.text*) } > M :m
  .resource_table : { KEEP(*(.resource_table)) } > M :m
  .far : { KEEP(*(.far)) } > F :f
}
EOF
cat > "$tmp/fw.c" <<'EOF'
int _start(void) { return 0; }
#ifndef TRACE_DA
#define TRACE_DA 0x1200
#endif
#ifndef TRACE_LEN
#define TRACE_LEN 0x100
#endif
#ifndef NO_TABLE
/* ver, num, reserved[2], offset[1], then one entry of 12 words */
__attribute__((section(".resource_table"), used, aligned(4)))
const unsigned rt[] = { 1, 1, 0, 0, 20,
#ifdef NO_TRACE
  0, 0x1000, 0x100, 0, 0, 0, 0, 0, 0, 0, 0, 0   /* RSC_CARVEOUT only */
#else
  2, TRACE_DA, TRACE_LEN, 0, 0, 0, 0, 0, 0, 0, 0, 0   /* RSC_TRACE */
#endif
};
#endif
#ifdef FAR_SEG
__attribute__((section(".far"), used)) const unsigned far_data[4] = { 1, 2, 3, 4 };
#endif
EOF

build() { # out, defines...
    out=$1; shift
    if [ "$cc" = clang ]; then
        clang --target=armv7r-none-eabi -ffreestanding -nostdlib -fuse-ld=lld \
            -Wl,-T,"$tmp/l.ld" "$@" "$tmp/fw.c" -o "$out"
    else
        arm-none-eabi-gcc -ffreestanding -nostdlib -Wl,-T,"$tmp/l.ld" "$@" "$tmp/fw.c" -o "$out"
    fi
}
build "$tmp/good.elf" || { echo "FAIL fixture build"; exit 1; }
build "$tmp/notable.elf" -DNO_TABLE || exit 1
build "$tmp/notrace.elf" -DNO_TRACE || exit 1
build "$tmp/far.elf" -DFAR_SEG || exit 1

build "$tmp/tout.elf" -DTRACE_DA=0x3000 || exit 1
build "$tmp/tzero.elf" -DTRACE_LEN=0 || exit 1
build "$tmp/tstraddle.elf" -DTRACE_DA=0x1f80 || exit 1

R=0x1000:0x1000
t good 0 PASS sh "$chk" "$tmp/good.elf" --region $R
t good-two-regions 0 PASS sh "$chk" "$tmp/good.elf" --region 0x800:0x100 --region 4096:4096
t good-no-region 0 PASS sh "$chk" "$tmp/good.elf"
t no-table 1 "FAIL: no .resource_table" sh "$chk" "$tmp/notable.elf" --region $R
t no-trace 1 "FAIL: resource table has no trace" sh "$chk" "$tmp/notrace.elf" --region $R
t segment-outside 1 "FAIL: PT_LOAD outside" sh "$chk" "$tmp/far.elf" --region $R
t far-ok-with-both 0 PASS sh "$chk" "$tmp/far.elf" --region $R --region 0x8000:0x100
t region-too-small 1 "FAIL: PT_LOAD outside" sh "$chk" "$tmp/good.elf" --region 0x1000:0x10
t trace-line 0 "check ok: trace buffer inside a --region: da=0x1200 len=0x100 (da=4608 len=256)" sh -c "sh '$chk' '$tmp/good.elf' --region $R | grep 'trace buffer'"
t trace-out-of-range 1 "FAIL: trace buffer outside every --region" sh "$chk" "$tmp/tout.elf" --region $R
t trace-len-0 1 "FAIL: trace buffer len is 0" sh "$chk" "$tmp/tzero.elf" --region $R
t trace-straddle 1 "FAIL: trace buffer outside every --region" sh "$chk" "$tmp/tstraddle.elf" --region $R
t trace-straddle-ok-two 0 PASS sh "$chk" "$tmp/tstraddle.elf" --region $R --region 0x2000:0x100 --region 0x1f00:0x200
t trace-end-exact 0 PASS sh "$chk" "$tmp/good.elf" --region 0x1000:0x300
t not-elf 1 "FAIL:" sh "$chk" "$chk"

echo "$pass passed, $failn failed"
[ $failn = 0 ]
