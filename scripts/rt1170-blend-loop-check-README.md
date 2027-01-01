# rt1170-blend-loop-check.py

Checks that an RT1170 build links the blend pixel loop that the bounds describe.
The bounds of
[`docs/rt1170-blend-expectation.md`](../docs/rt1170-blend-expectation.md), and
[`rt1170-blend-bounds.py`](rt1170-blend-bounds-README.md) which reads them, hold
for one compiled loop: section 2 of that page, 78 instructions per visible pixel
over XRGB8888. A new Rust toolchain or a change of `crates/composition-blend`
can change the loop without anything else failing. Host only: it reads a file,
it builds nothing and touches no board.

```sh
python3 -I scripts/rt1170-blend-loop-check.py <build>/zephyr/zephyr.elf
python3 -I scripts/rt1170-blend-loop-check.py <target>/thumbv7em-none-eabihf/release/libcomposition_engine.a
```

Python standard library, plus `arm-zephyr-eabi-objdump`: from
`$ZEPHYR_SDK_INSTALL_DIR`, or `--objdump PATH`.

| Exit | Meaning |
|---|---|
| 0 | the loop is the reference loop |
| 1 | a different loop: a short diff, and the bounds no longer apply to this build |
| 2 | usage, no objdump, unreadable file, or the symbol is not found |

`--print` writes the normalised loop of FILE and compares nothing.

## What is compared

- **Symbol:** `composition_blend::blend::{closure#0}`, by its demangled name
  (`objdump -C`). The mangled name carries a crate hash that differs between
  builds. This is the per-span pixel loop of
  [`composition-blend-thumbv7em-codegen.md`](../docs/composition-blend-thumbv7em-codegen.md).
  If a compiler inlines it into `blend`, the result is exit 2, not exit 0.
- **Loop:** all instructions from the first target of a backward branch to the
  last backward branch, in address order.
- **Normalised:** addresses are dropped. A branch target inside the loop becomes
  a label `L<n>`, one outside it `exit<n>`. Comments are dropped. Registers,
  stack offsets and constants are compared as they are.

The reference has 93 instructions: the 80 that the page lists (78 on either
path), and the 13 of the ARGB8888 destination block, which the bench does not
run and the page does not list. A change in that block alone also gives exit 1,
although the XRGB8888 bounds would still hold; read the diff.

**Not compared:** the code outside the loop (the closure's set-up, `blend`, the
coverage-map scan, `ce_blend`), which the page's per-call counts describe
(section 3), and where the code is placed. Exit 0 says that the pixel loop is
the same, not that every bound is still right.

## The reference

[`rt1170-blend-loop-check.ref.txt`](rt1170-blend-loop-check.ref.txt), made on
2027-01-01 from the staticlib:

- Commit `4ccdb97ffaa9`.
- `rustc 1.100.1 (20ddd0171 2026-11-25)`, LLVM 23.1.5; objdump of Zephyr SDK
  1.0.1.
- From the repository root:

```sh
CARGO_TARGET_DIR=$TMPDIR/sl cargo build --locked -p composition-ffi-staticlib \
    --no-default-features --features panic-handler \
    --target thumbv7em-none-eabihf --release
python3 -I scripts/rt1170-blend-loop-check.py --print \
    $TMPDIR/sl/thumbv7em-none-eabihf/release/libcomposition_engine.a
```

The file is a comment header followed by that output.

### Checked against the page and the bench image (observed, host, 2027-01-01)

Both builds give the reference:

```
$ python3 -I scripts/rt1170-blend-loop-check.py $TMPDIR/sl/thumbv7em-none-eabihf/release/libcomposition_engine.a
rt1170-blend-loop-check: same loop as the reference (93 instructions): <TMPDIR>/sl/thumbv7em-none-eabihf/release/libcomposition_engine.a
$ python3 -I scripts/rt1170-blend-loop-check.py <build>/zephyr/zephyr.elf
rt1170-blend-loop-check: same loop as the reference (93 instructions): <build>/zephyr/zephyr.elf
```

Both exited 0. The image was built from commit `4ccdb97ffaa9`, from
`$ZEPHYR_WORKSPACE` (Zephyr v4.5.0):

```sh
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 -d <build> <repo>/tests/board/rt1170_blend_bench
```

The 720x1280 build for revision A and the ITCM image of `rt1170_tcm_bench` gave
the same result.

The listing of section 2 of the page agrees with the reference: taken in address
order, its 80 instructions are the reference without the ARGB8888 block, branch
targets aside. The test checks this. The addresses on the page are those of an
older image; in the image built here the loop lies 0x10 higher (entry at
`0x300089ee`, on the page `0x300089de`). Addresses are not compared.

**If the check fails**, do not just remake the reference. The expectation page's
listing, counts and bounds have to be worked out again first; then the reference
is made from the new loop.

## Test

```sh
sh scripts/rt1170-blend-loop-check.test.sh
```

It runs the comparison on stored disassembly, with a stand-in for objdump, and
compares the reference with the page. It then builds the staticlib (into
`$CARGO_TARGET_DIR`, else `target/`) and checks it; without cargo, the
`thumbv7em-none-eabihf` target or the SDK's objdump that part prints a `skip:`
line.
