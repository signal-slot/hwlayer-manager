#!/bin/sh
# Self-test for am62p-m3-shared-addr.py. Run: sh scripts/am62p-m3-shared-addr.test.sh
# Carve-out and section addresses below are made up for the test.
here=$(cd "$(dirname "$0")" && pwd)
tool=$here/am62p-m3-shared-addr.py
root=$(mktemp -d "${TMPDIR:-.}/m3-shared-addr-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
run() { name=$1; want=$2; shift 2
    python3 -I "$tool" "$@" > "$root/out" 2> "$root/err"; rc=$?
    [ $rc -eq "$want" ] && ok "$name exits $want" || bad "$name exit $rc (wanted $want)"
}
out_is() { [ "$(cat "$root/out")" = "$2" ] && ok "$1 output" || bad "$1 output: $(cat "$root/out")"; }
err_has() { grep -q "$2" "$root/err" && ok "$1 message" || bad "$1 message: $(cat "$root/err")"; }

# Minimal ELF32 LE builder: mk(path, sec_name, sec_addr, sec_size, sec_align, sym_name, sym_val, sym_in_sec)
cat > "$root/mk.py" <<'PY'
import struct, sys
path, sname, saddr, ssize, salign, ymname, yval, yin = sys.argv[1:9]
saddr, ssize, salign, yval, yin = int(saddr, 0), int(ssize), int(salign), int(yval, 0), int(yin)
shstr = b"\0.shstrtab\0.symtab\0.strtab\0" + (sname.encode() + b"\0" if sname else b"")
def idx(n): return shstr.find(b"\0" + n.encode() + b"\0") + 1
strtab = b"\0" + (ymname.encode() + b"\0" if ymname else b"")
sym = struct.pack("<IIIBBH", 0, 0, 0, 0, 0, 0)
if ymname:
    sym += struct.pack("<IIIBBH", 1, yval, 4, 0x11, 0, 2 if yin else 1)
data = b"\0" * 16
off = 52
blobs = [(data, 0), (shstr, 0), (sym, 0), (strtab, 0)]
offs = []
body = b""
for b, _ in blobs:
    offs.append(off + len(body)); body += b
shoff = off + len(body)
def sh(name, typ, flags, addr, o, size, link, info, align, ent):
    return struct.pack("<IIIIIIIIII", name, typ, flags, addr, o, size, link, info, align, ent)
shs = [sh(0,0,0,0,0,0,0,0,0,0)]
# 1: dummy section, 2: target section (if sname), 3.. tables
names = [idx(".shstrtab"), idx(".symtab"), idx(".strtab")]
shs.append(sh(0, 1, 3, 0x1000, offs[0], 16, 0, 0, 4, 0))          # 1 unnamed other
shs.append(sh(idx(sname) if sname else 0, 1, 3, saddr, offs[0], ssize, 0, 0, salign, 0))  # 2
shs.append(sh(names[0], 3, 0, 0, offs[1], len(shstr), 0, 0, 1, 0))  # 3 shstrtab
shs.append(sh(names[1], 2, 0, 0, offs[2], len(sym), 5, 1, 4, 16))   # 4 symtab
shs.append(sh(names[2], 3, 0, 0, offs[3], len(strtab), 0, 0, 1, 0)) # 5 strtab
hdr = b"\x7fELF" + bytes([1, 1, 1, 0]) + b"\0" * 8
hdr += struct.pack("<HHIIIIIHHHHHH", 2, 40, 1, 0, 0, shoff, 0, 52, 0, 0, 40, len(shs), 3)
open(path, "wb").write(hdr + body + b"".join(shs))
PY
mk() { p=$1; shift; python3 -I "$root/mk.py" "$root/$p" "$@" || { bad "build $p"; return 1; }; }

mk good.elf .m3_shared 0x80100000 65536 65536 m3_shared 0x80100000 1
run good 0 "$root/good.elf"
out_is good "M3_SHARED addr 0x80100000 size 65536 section-align 65536"
run "carve-out exact" 0 "$root/good.elf" --carveout 0x80100000:0x10000
run "carve-out =form" 0 "$root/good.elf" --carveout=0x80000000:0x1000000
run "carve-out decimal" 0 "$root/good.elf" --carveout 2147483648:16777216

run "below carve-out" 1 "$root/good.elf" --carveout 0x80110000:0x100000
err_has "below carve-out" "outside the given carve-out"
run "above carve-out" 1 "$root/good.elf" --carveout 0x80000000:0x100000
run "overhang carve-out" 1 "$root/good.elf" --carveout 0x80000000:0x100800

mk nosec.elf "" 0x80100000 65536 65536 m3_shared 0x80100000 1
run "no section" 1 "$root/nosec.elf"; err_has "no section" "section .m3_shared missing"
mk othersec.elf .other 0x80100000 65536 65536 m3_shared 0x80100000 1
run "other section name" 1 "$root/othersec.elf"; err_has "other section" "section .m3_shared missing"
mk nosym.elf .m3_shared 0x80100000 65536 65536 "" 0 0
run "no symbol" 1 "$root/nosym.elf"; err_has "no symbol" "symbol m3_shared missing"
mk wrongsym.elf .m3_shared 0x80100000 65536 65536 other_sym 0x80100000 1
run "other symbol name" 1 "$root/wrongsym.elf"; err_has "other symbol" "symbol m3_shared missing"
mk symelsewhere.elf .m3_shared 0x80100000 65536 65536 m3_shared 0x80100000 0
run "symbol in other section" 1 "$root/symelsewhere.elf"; err_has "symbol elsewhere" "not in section"
mk symout.elf .m3_shared 0x80100000 65536 65536 m3_shared 0x80200000 1
run "symbol outside section" 1 "$root/symout.elf"; err_has "symbol outside" "outside section"
mk misaddr.elf .m3_shared 0x80108000 65536 65536 m3_shared 0x80108000 1
run "address not 64 KiB aligned" 1 "$root/misaddr.elf"; err_has "unaligned" "not 64 KiB aligned"
mk misalign.elf .m3_shared 0x80100000 65536 4096 m3_shared 0x80100000 1
run "section align 4 KiB" 1 "$root/misalign.elf"; err_has "section align" "alignment"
mk empty.elf .m3_shared 0x80100000 0 65536 m3_shared 0x80100000 1
run "empty section" 1 "$root/empty.elf"; err_has "empty" "empty"

printf 'not an elf at all, just text\n' > "$root/junk"
run "not ELF" 1 "$root/junk"; err_has "not ELF" "not an ELF"
: > "$root/zero"
run "empty file" 1 "$root/zero"
python3 -I -c "
import sys
d=bytearray(open(sys.argv[1],'rb').read()); d[4]=2; open(sys.argv[2],'wb').write(d)" "$root/good.elf" "$root/elf64.elf"
run "ELF64 class" 1 "$root/elf64.elf"; err_has "ELF64" "not ELF32"
python3 -I -c "
import sys
d=bytearray(open(sys.argv[1],'rb').read()); d[5]=2; open(sys.argv[2],'wb').write(d)" "$root/good.elf" "$root/be.elf"
run "big-endian" 1 "$root/be.elf"; err_has "big-endian" "little-endian"
head -c 120 "$root/good.elf" > "$root/trunc.elf"
run "truncated" 1 "$root/trunc.elf"; err_has "truncated" "outside file"
run "missing file" 1 "$root/does-not-exist"

run "no args" 2
run "two ELFs" 2 "$root/good.elf" "$root/good.elf"
run "unknown option" 2 "$root/good.elf" --bogus
run "carveout without value" 2 "$root/good.elf" --carveout
run "carveout no colon" 2 "$root/good.elf" --carveout 0x80000000
run "carveout bad number" 2 "$root/good.elf" --carveout zz:10
run "carveout zero size" 2 "$root/good.elf" --carveout 0x80000000:0

# Real toolchain object, if available (addresses made up).
gcc=
[ -n "${ZEPHYR_SDK_INSTALL_DIR:-}" ] && gcc=$ZEPHYR_SDK_INSTALL_DIR/gnu/arm-zephyr-eabi/bin/arm-zephyr-eabi-gcc
if [ -n "$gcc" ] && [ -x "$gcc" ]; then
    cat > "$root/t.c" <<'C'
char m3_shared[256] __attribute__((section(".m3_shared"), aligned(65536)));
void _start(void) { m3_shared[0] = 1; }
C
    cat > "$root/t.ld" <<'LD'
SECTIONS {
  . = 0x80200000;
  .text : { *(.text*) }
  . = ALIGN(65536);
  .m3_shared : { *(.m3_shared) }
}
LD
    if "$gcc" -mcpu=cortex-r5 -nostdlib -nostartfiles -ffreestanding -T "$root/t.ld" -o "$root/real.elf" "$root/t.c" 2> "$root/cc.err"; then
        run "real gcc ELF" 0 "$root/real.elf" --carveout 0x80000000:0x1000000
        grep -Eq '^M3_SHARED addr 0x802[0-9a-f]{5} size 256 section-align 65536$' "$root/out" \
            && ok "real gcc ELF output" || bad "real gcc ELF output: $(cat "$root/out")"
        run "real gcc ELF outside" 1 "$root/real.elf" --carveout 0x90000000:0x1000000
    else
        bad "gcc build: $(cat "$root/cc.err")"
    fi
else
    echo "skip: no arm-zephyr-eabi-gcc (python-built ELFs only)"
fi

[ $fail -eq 0 ] && echo "PASS" || echo "FAILED"
exit $fail
