#!/bin/sh
# Test of scripts/measure-ffi-stack-armv7r.sh: the SKIP path and the parser on
# synthetic llvm-readobj / llvm-objdump text. No toolchain is needed.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
script="$here/measure-ffi-stack-armv7r.sh"
work=$(mktemp -d "${TMPDIR:-$here/../target}/measure-stack-test.XXXXXX")
trap 'rm -rf "$work"' EXIT

fail() { echo "FAIL: $*" >&2; exit 1; }

# 1. SKIP path: a toolchain name that cannot exist, exit 0.
out=$(STACK_TOOLCHAIN=no-such-toolchain-xyz sh "$script") || fail "skip exited non-zero"
case $out in
"STACK SKIP: "*) ;;
*) fail "no SKIP line: $out" ;;
esac

# 2. usage error
if sh "$script" --bogus >/dev/null 2>&1; then fail "bad usage exited 0"; fi

# 3. parser on synthetic input
cat >"$work/sizes.txt" <<'EOF'
File: libcomposition_engine.a(x.o)
Format: elf32-littlearm
StackSizes [
  Entry {
    Functions: [ce_leaf]
    Size: 0x10
  }
  Entry {
    Functions: [ce_big]
    Size: 0x120
  }
  Entry {
    Functions: [helper]
    Size: 0x20
  }
  Entry {
    Functions: [ce_chain]
    Size: 8
  }
  Entry {
    Functions: [ce_indirect]
    Size: 0x18
  }
  Entry {
    Functions: [ce_extern]
    Size: 0x4
  }
  Entry {
    Functions: [ce_rec]
    Size: 0x4
  }
  Entry {
    Functions: [not_exported]
    Size: 0x40
  }
]
EOF
cat >"$work/calls.txt" <<'EOF'
libcomposition_engine.a(x.o):	file format elf32-littlearm

Disassembly of section .text.ce_leaf:

00000000 <ce_leaf>:
       0: e92d4800      push    {r11, lr}
       4: e8bd8800      pop     {r11, pc}

Disassembly of section .text.ce_big:

00000000 <ce_big>:
       0: eb000000      bl      0x8 <ce_big+0x8>
		00000000:  R_ARM_CALL	helper
       4: e49df004      ldr     pc, [sp], #4

Disassembly of section .text.helper:

00000000 <helper>:
       0: e12fff1e      bx      lr

Disassembly of section .text.ce_chain:

00000000 <ce_chain>:
       0: eb000000      bl      0x8 <ce_chain+0x8>
		00000000:  R_ARM_CALL	.text.ce_big
       4: eb000000      bl      0xc <ce_chain+0xc>
		00000004:  R_ARM_CALL	ce_leaf

00000000 <ce_indirect>:
       0: e12fff33      blx     r3

00000000 <ce_extern>:
       0: eb000000      bl      0x8 <ce_extern+0x8>
		00000000:  R_ARM_CALL	__aeabi_memcpy

00000000 <ce_rec>:
       0: eb000000      bl      0x8 <ce_rec+0x8>
		00000000:  R_ARM_CALL	ce_rec
EOF

out=$(sh "$script" --report "$work/sizes.txt" "$work/calls.txt") || fail "report exited non-zero"
want="STACK ce_big frame=288 depth=320
STACK ce_chain frame=8 depth=328
STACK ce_extern frame=4 depth=not-bounded (no frame figure for __aeabi_memcpy)
STACK ce_indirect frame=24 depth=not-bounded (indirect call in ce_indirect)
STACK ce_leaf frame=16 depth=16
STACK ce_rec frame=4 depth=not-bounded (recursion in ce_rec)"
[ "$out" = "$want" ] || fail "report mismatch:
$out
--- want
$want"

# 4. calls without a relocation (llvm-objdump -dr of Thumb code): the
# assembler has resolved the bl, so only the instruction shows the edge.
: >"$work/sizes2.txt"
for f in ce_self:8 self_rec:16 ce_cond:8 ce_near:8 near:32 ce_ping:8 pong:8 ce_mixed:8 unrel:8; do
	printf 'Entry {\n  Functions: [%s]\n  Size: %s\n}\n' "${f%:*}" "${f#*:}" >>"$work/sizes2.txt"
done
cat >"$work/calls2.txt" <<'EOF'
00000000 <ce_self>:
       4: f7ff fffe    	bl	0x4 <ce_self+0x4>       @ imm = #-0x4
			00000004:  R_ARM_THM_CALL	self_rec

00000000 <self_rec>:
       a: db06         	blt	0x1a <self_rec+0x1a>    @ imm = #0xc
       e: f7ff fff7    	bl	0x0 <self_rec>          @ imm = #-0x12

00000000 <ce_cond>:
       2: d9fd         	bls	0x0 <ce_cond>           @ imm = #-0x6
       4: d3fc         	blo	0x0 <ce_cond>           @ imm = #-0x8
       6: dbfb         	blt	0x0 <ce_cond>           @ imm = #-0xa
       8: ddfa         	ble	0x0 <ce_cond>           @ imm = #-0xc
       a: f7ff bff9    	b.w	0x0 <ce_cond>           @ imm = #-0xe

00000000 <ce_near>:
       0: f000 f80e    	bl	0x22 <near+0x2>         @ imm = #0x1c

00000020 <near>:
      20: 4770         	bx	lr

00000000 <ce_ping>:
       0: 9b00000e     	blls	0x40 <pong>             @ imm = #0x38

00000040 <pong>:
      40: ebffffee     	bl	0x0 <ce_ping>           @ imm = #-0x48

00000000 <ce_mixed>:
       0: 4798         	blx	r3
       2: f7ff fffe    	bl	0x2 <ce_mixed+0x2>      @ imm = #-0x4
			00000002:  R_ARM_THM_CALL	__aeabi_memcpy
       6: f7ff fffe    	bl	0x6 <ce_mixed+0x6>      @ imm = #-0x4
			00000006:  R_ARM_THM_CALL	unrel

00000000 <unrel>:
       0: f7ff fffe    	bl	0x0 <unrel>             @ imm = #-0x4
EOF
out=$(sh "$script" --report "$work/sizes2.txt" "$work/calls2.txt") || fail "report 2 exited non-zero"
want="STACK ce_cond frame=8 depth=8
STACK ce_mixed frame=8 depth=not-bounded (recursion in unrel)
STACK ce_near frame=8 depth=40
STACK ce_ping frame=8 depth=not-bounded (recursion through ce_ping)
STACK ce_self frame=8 depth=not-bounded (recursion in self_rec)"
[ "$out" = "$want" ] || fail "relocation-free calls:
$out
--- want
$want"

# 5. no ce_* function: exit non-zero
printf 'StackSizes [\n  Entry {\n    Functions: [other]\n    Size: 0x8\n  }\n]\n' >"$work/none.txt"
if sh "$script" --report "$work/none.txt" "$work/calls.txt" >/dev/null 2>&1; then
	fail "report without ce_* exited 0"
fi

echo "PASS: measure-ffi-stack-armv7r"
