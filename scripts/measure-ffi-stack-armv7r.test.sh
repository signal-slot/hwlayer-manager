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

# 4. no ce_* function: exit non-zero
printf 'StackSizes [\n  Entry {\n    Functions: [other]\n    Size: 0x8\n  }\n]\n' >"$work/none.txt"
if sh "$script" --report "$work/none.txt" "$work/calls.txt" >/dev/null 2>&1; then
	fail "report without ce_* exited 0"
fi

echo "PASS: measure-ffi-stack-armv7r"
