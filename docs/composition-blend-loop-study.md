# composition-blend: what a specialised pixel loop would save on thumbv7em

Host-only study, 2026-12-30, recounted 2027-01-02.
`composition-blend-thumbv7em-codegen.md` shows that the pixel loop of `crates/composition-blend` branches on the mode and the
destination format for every pixel, checks two bounds per pixel, and runs the
full arithmetic for an opaque source at full plane alpha. This page compares
that loop with three rewrites in safe Rust. **The crate is not changed**; the
variants were built in scratch copies and are not committed.

- Instruction counts are **observed (listing)**: read from compiled code, not
  measured on a board. They are not cycles.
- Every count and size here is of a build **without** `--emit asm,link`
  (`rustc 1.100.1`). The first version counted a build with it; see
  [the recount](#recount-2027-01-02).
- No board was run and nothing was timed. Any statement about speed is
  **inferred, not measured**.
- Nothing here counts toward M1 to M3.

## Result

| | original | (a) slices | (b) (a) + one loop per mode and format | (c) (b) + direct opaque path | (a) + direct path only |
|---|---|---|---|---|---|
| instructions per pixel, opaque at plane `0xFFFF`, Xrgb8888 | 78 | 72 | 42 | **3.25** | **3.75** |
| instructions per pixel, premultiplied, Xrgb8888 | 78 | 72 | **48** | **48** | 68 |
| object size, bytes | 3558 | 3548 | 6714 | 6884 | 3712 |
| size against the original | | -10 | +3156 | +3326 | +154 |
| bit-exact with the original | | yes | yes | yes | yes |

**Recommendation:** implement the direct opaque path of (c), first on the
plain row slices of (a) (last column, +154 bytes). It has almost all of the
opaque saving. Add the six loops of (b), which makes the full variant (c), only
if a board run shows that premultiplied blends need it: they cost about 3.2 KB
more. (a) alone is not worth a change for this target. See
[Recommendation](#recommendation).

**Note, 2027-01-02: premultiplied sources at full plane alpha.** The candidate
`premul_lanes` in
[`composition-blend-thumbv7em-codegen.md`](composition-blend-thumbv7em-codegen.md#cheaper-bit-exact-row-loops-study-2027-01-01)
is smaller and needs fewer instructions per pixel than the six loops below. It
holds only for `Premultiplied` at plane alpha `0xFFFF`; other plane alphas and
`Coverage` have no candidate there. Its counts are read from compiled code: no
board was run, instructions are not cycles, and the cost of its branch on each
pixel's alpha is not counted. It is a study in a test, and the library is not
changed.

## The variants

All keep `#![no_std]`, `#![forbid(unsafe_code)]` and an empty dependency list.
Only the pixel loop inside `blend` differs; windowing, the coverage map,
`blend_px` arithmetic and the return value are the same.

Original (`crates/composition-blend/src/lib.rs`, in `blend`):

```rust
for (i, x) in (x0..x1).enumerate() {
    let s = src.pixels[srow + x as usize];
    let d = &mut dst.pixels[drow + dx0 + i];
    *d = blend_px(s, *d, mode, plane, dst_format);
}
```

**(a)** Row slices and zipped iterators. The bounds are checked once per span:

```rust
let n = (x1 - x0) as usize;
let s0 = y as usize * src.stride as usize + x0 as usize;
let d0 = (y as i64 + shy) as usize * dst.stride as usize + (x0 as i64 + shx) as usize;
let srow = &src.pixels[s0..s0 + n];
let drow = &mut dst.pixels[d0..d0 + n];
for (d, &s) in drow.iter_mut().zip(srow) {
    *d = blend_px(s, *d, mode, plane, dst_format);
}
```

**(b)** The loop of (a) becomes `blend_row(drow, srow, mode, plane, dst_format)`,
with one match per span and one monomorphised loop per arm. `blend_px` gets
`#[inline(always)]`, so the constants reach it:

```rust
#[inline(always)]
fn row(dst: &mut [u32], src: &[u32], px: impl Fn(u32, u32) -> u32) {
    for (d, &s) in dst.iter_mut().zip(src) {
        *d = px(s, *d);
    }
}

fn blend_row(dst: &mut [u32], src: &[u32], mode: SrcMode, plane: u32, fmt: DstFormat) {
    use {DstFormat::*, SrcMode::*};
    match (mode, fmt) {
        (Premultiplied, Xrgb8888) => row(dst, src, |s, d| blend_px(s, d, Premultiplied, plane, Xrgb8888)),
        // ... the other five pairs, written the same way
    }
}
```

**(c)** One more arm, placed first:

```rust
(Opaque, _) if plane == 0xFFFF => row(dst, src, |s, _| s | 0xFF00_0000),
```

**(a) + direct path only** is an extra comparison point, not one of the three
planned variants. It separates the direct path from the six loops:

```rust
if mode == SrcMode::Opaque && plane == 0xFFFF {
    for (d, &s) in drow.iter_mut().zip(srow) { *d = s | 0xFF00_0000; }
} else { /* the loop of (a) */ }
```

## Is it bit-exact? (observed)

Yes, for every variant.

Why the direct path is exact: with an opaque source at plane `0xFFFF`,
`a = round(255 * 257 * 65535 / 65535) = 65535`, so `1 - a` is 0. Each channel
is `round(s * 65535 / 65535) = s`, and the alpha is `0xFF` for both formats.
The destination value drops out.

Each check compares the variant with the original. All passed (2026-12-30; the
recount did not repeat them):

| check | cases per variant |
|---|---|
| the crate's own tests, copied unchanged (`cargo test -p composition-blend`) | 5 tests |
| random blends on the host | 1,000,000 blends, 8,342,022 pixels written |
| every (source alpha, source channel, destination channel) at 6 plane alphas, 3 modes, 2 formats, on the host | 603,979,776 pixels |
| random blends run as Thumb code in an emulator | 10,000 blends, 70,727 pixels written |

- The random host blends vary size, stride, position, clipping, mode, format,
  plane alpha and coverage map. They compare the whole destination buffer,
  including padding and pixels outside the rectangle, and the return value.
  4,974 of them are the `BadSurface` error; 90,614 are non-empty opaque blends
  at plane `0xFFFF`, the direct path.
- The plane alphas of the exhaustive check are `0`, `1`, `0x7FFF`, `0x8000`,
  `0xFFFE` and `0xFFFF`. For the direct path it covers every channel and
  destination alpha value. Other plane alphas are covered by the random cases
  only.
- The comparison can fail: three deliberately wrong versions of (c) were each
  rejected (no `0xFF` alpha; direct path from plane `0x7FFF` up; direct path
  also for premultiplied).

## Code size (observed)

`nm` on the object of the build below; whole object is the `text`
column of `size`.

| variant | pixel closure `blend::{closure#0}` | `blend` | whole object | against the original |
|---|---|---|---|---|
| original | 446 | 880 | 3558 | |
| (a) | 436 | 880 | 3548 | -10 |
| (b) | 3602 | 880 | 6714 | +3156 |
| (c) | 3772 | 880 | 6884 | +3326 |
| (a) + direct path only | 600 | 880 | 3712 | +154 |

The original's sizes equal those the codegen page gives for the build without
`--emit asm,link`. (b) and (c) are large
because there are six loops and the compiler also unrolls them by two.

## Instructions per pixel (observed, listing)

Loads, stores and multiplies are instructions, stack accesses included; an
`ldrd` or `strd` counts once. "mul" is `mul`/`mla`/`umull`. No path has a
`udiv`. Fractions come from unrolled loops.

| path | variant | instructions | loads | stores | mul |
|---|---|---|---|---|---|
| Opaque, plane `0xFFFF`, Xrgb8888 | original | 78 | 14 | 1 | 11 |
| | (a) | 72 | 10 | 3 | 11 |
| | (b) | 42 | 2.5 | 1 | 9 |
| | (c) | 3.25 | 0.75 | 0.75 | 0 |
| | (a) + direct | 3.75 | 1 | 1 | 0 |
| Opaque, plane `0xFFFF`, Argb8888 | original | 89 | 14 | 1 | 13 |
| | (a) | 82 | 10 | 3 | 13 |
| | (b) | 52.5 | 4 | 2 | 11 |
| | (c) | 3.25 | 0.75 | 0.75 | 0 |
| | (a) + direct | 3.75 | 1 | 1 | 0 |
| Opaque, other plane alpha, Xrgb8888 | original | 78 | 14 | 1 | 11 |
| | (a) | 72 | 10 | 3 | 11 |
| | (b), (c) | 42 | 2.5 | 1 | 9 |
| | (a) + direct | 68 | 10 | 2 | 11 |
| Opaque, other plane alpha, Argb8888 | original | 89 | 14 | 1 | 13 |
| | (a) | 82 | 10 | 3 | 13 |
| | (b), (c) | 52.5 | 4 | 2 | 11 |
| | (a) + direct | 79 | 10 | 2 | 13 |
| Premultiplied, Xrgb8888 | original | 78 | 14 | 1 | 11 |
| | (a) | 72 | 10 | 3 | 11 |
| | (b), (c) | 48 | 2.5 | 1 | 11 |
| | (a) + direct | 68 | 10 | 2 | 11 |
| Premultiplied, Argb8888 | original | 89 | 14 | 1 | 13 |
| | (a) | 82 | 10 | 3 | 13 |
| | (b), (c) | 61 | 3.5 | 1 | 13 |
| | (a) + direct | 79 | 10 | 2 | 13 |
| Coverage, Xrgb8888 | original | 78 | 14 | 1 | 11 |
| | (a) | 72 | 10 | 3 | 11 |
| | (b), (c) | 48.5 | 2 | 1 | 11 |
| | (a) + direct | 68 | 10 | 2 | 11 |
| Coverage, Argb8888 | original | 89 | 14 | 1 | 13 |
| | (a) | 82 | 10 | 3 | 13 |
| | (b), (c) | 61 | 3.5 | 1 | 13 |
| | (a) + direct | 79 | 10 | 2 | 13 |
| Source alpha 0 (Premultiplied; Coverage is the same or 0.5 lower) | original | 28 | 13 | 1 | 0 |
| | (a) | 15 | 8 | 1 | 0 |
| | (b), (c) | 7.5 | 2.5 | 1 | 0 |
| | (a) + direct | 15 | 8 | 1 | 0 |

What the listing shows:

- **(a)** removes both per-pixel bounds checks, but the branches on mode and
  format stay and two values are spilled to the stack per pixel. It saves 6
  of 78 instructions.
- **(b)** removes the per-pixel branches on mode and format and most
  stack loads. The arithmetic stays: 11 multiplies per premultiplied pixel.
- **(c)** and **(a) + direct** never load the destination on the opaque path.
  The original does, although `reads_destination()` returns false there.
  Whether the cache still fetches the line on a write is a board question.
- An alpha-0 pixel is still loaded and written back in every variant.

The direct loop of (c), four pixels in 13 instructions:

```asm
ldr.w  r0, [r6, #16]!
subs   r2, #4
cmp    lr, r2
ldrd   r4, r1, [r6, #4]
orr.w  r0, r0, #0xff000000
orr.w  r1, r1, #0xff000000
str.w  r1, [r3, #16]!
orr.w  r1, r4, #0xff000000
ldr    r5, [r6, #12]
strd   r0, r1, [r3, #-8]
orr.w  r0, r5, #0xff000000
str    r0, [r3, #4]
bne.n  <loop>
```

### Fixed cost per span (observed, listing)

`blend` calls the closure once per row, or once per run of set bits with a
coverage map. Short spans gain less. Instructions inside the closure for a
whole span, Xrgb8888, plane `0xFFFF`:

| span | original | (a) | (b) | (c) | (a) + direct |
|---|---|---|---|---|---|
| opaque, 1 pixel | 130 | 128 | 110 | 71 | 66 |
| opaque, 16 pixels | 1300 | 1208 | 750 | 123 | 126 |
| premultiplied, 1 pixel | 130 | 128 | 110 | 112 | 125 |
| premultiplied, 16 pixels (one map run) | 1300 | 1208 | 842 | 843 | 1145 |

## How the numbers were produced

Toolchain as on the codegen page: `rustc 1.100.1 (20ddd0171 2026-11-25)`,
Zephyr SDK 1.0.1 binutils. The crate at commit `8b641182bf92` is the one the
codegen page describes. Each variant is a full copy of the repository with only
`crates/composition-blend/src/lib.rs` edited. In each copy:

```sh
CARGO_TARGET_DIR=<dir> cargo build -p composition-blend --release --target thumbv7em-none-eabihf
arm-zephyr-eabi-nm -S <dir>/thumbv7em-none-eabihf/release/libcomposition_blend.rlib
arm-zephyr-eabi-size  <dir>/thumbv7em-none-eabihf/release/libcomposition_blend.rlib
arm-zephyr-eabi-objdump -d --no-show-raw-insn <dir>/thumbv7em-none-eabihf/release/libcomposition_blend.rlib
```

**Counting.** The unrolled loops are hard to count by eye, so a script followed
the executed path. It linked that `.rlib` behind a small C-ABI wrapper, ran it
in an instruction emulator (unicorn 2.1.4, disassembly by capstone 5.0.9), and
counted instructions whose address lies in the pixel closure. One row of equal
pixels was blended (source `0x80402010`, or 0 for the alpha-0 path; destination
`0x90A0B0C0`; "other plane alpha" is `0x8000`). Per pixel is
(count for 256 pixels - count for 128 pixels) / 128. As on the codegen page, a
predicated instruction counts even when its condition is false. The emulator
has no timing model, so it says nothing about cycles.

**Checks.** For the original this gives 78, 89 and 28 instructions, 14, 14 and
13 loads and 11, 13 and 0 multiplies, exactly the codegen page's hand counts.
The direct loops were also counted by hand (13 / 4 and 15 / 4).

**Limits.**

- Rows of mixed alpha were not counted. In the unrolled loops their count
  depends on the pattern.
- A Zephyr build links the crate through `composition-ffi-staticlib` and may
  inline differently. Another compiler version may unroll differently.
- Only thumbv7em was compiled for size and counts. The effect on the Linux
  boards' cores was not studied.

### Recount, 2027-01-02

All five builds were made again under a scratch directory from commit
`8b641182bf92`, the four variants from the descriptions on this page, with the
same toolchain. With `--emit asm,link` the rebuilt crates give the earlier
object and closure sizes of all five, and the earlier counts of the original,
(a) and (a) + direct. Without it:

| variant | instructions per pixel, before → now (Xrgb8888 / Argb8888) |
|---|---|
| original | opaque and general paths 80 / 90 → **78 / 89**; alpha 0: 28, unchanged |
| (a) | 73 / 83 → **72 / 82**; alpha 0: 16 → **15** |
| (b) | unchanged on every path |
| (c) | unchanged on every path |
| (a) + direct path only | general paths 70 / 80 → **68 / 79**; alpha 0: 16 → **15**; direct path 3.75, unchanged |

No variant had to keep an old count.

## Recommendation

**Still holds after the recount.** The order of the variants by instructions per
pixel is the same on every path: on the opaque path at plane `0xFFFF`, original,
(a), (b), (a) + direct, (c), from most to fewest; on the premultiplied, coverage
and other-plane paths, original, (a), (a) + direct, then (b) and (c), which are
equal. With alpha 0, (a) and (a) + direct are equal, as before.

1. **Implement the direct opaque path on row slices: (a) + direct, +154
   bytes.** On the opaque path it goes from 78 instructions per pixel to 3.75
   and from 11 multiplies to none. The A1-A6 rows blend an opaque overlay, so
   they are on this path. The other paths also drop a little (78 to 68). It is
   a few lines of safe code.
2. **Hold the six loops of (b) back until a board run asks for them.** They
   take premultiplied from 78 to 48 instead of 68, for about 3.2 KB more code.
   Applied on top of step 1 the result is variant (c), and (c) is the choice if
   premultiplied overlays matter as much as opaque ones. At full plane alpha,
   see the note of 2027-01-02 under [Result](#result) first.
3. **Do not implement (a) alone**: 6 of 78 instructions, with more stack
   stores.

That fewer instructions make the blend faster is inferred, not measured. In
SDRAM, memory may limit the opaque path long before 3.75 instructions per pixel
do, so the instruction ratio (about 21) must not be quoted as a speed-up.

### What a board run must measure

With `tests/board/rt1170_blend_bench`, the present crate and the changed crate
on the same board in the same session, with the same clock, output size and
iteration count, several runs each:

- **`<size>-opaque-blend` in DTCM, OCRAM and SDRAM.** DTCM shows the
  instruction saving; SDRAM shows what remains of it with real memory. The
  half-size case (`960x540` or `360x640`) is the A1-A6 overlay.
- **`<size>-opaque-blend+sync`**, because the D-cache clean does not shrink
  and becomes a larger share of a faster blend.
- **`<size>-premul100-blend` and `-premul25-blend`**: that step 1 does not slow
  them, and whether they are slow enough to justify (b). These cases include
  the coverage scan of the whole source, which no variant changes.
- **The code size of the linked application**, and `CASE-CHECK ... ok` for
  every case.

The test that the opaque path at plane `0xFFFF` equals the general arithmetic
now exists, as
[`opaque_path.rs`](../crates/composition-blend/tests/opaque_path.rs) in
`crates/composition-blend/tests/`, and a change to the crate has to keep it
passing.

### Existing figures describe the present loop

The Linux figures in `precomposition-design.md` §9 and the first RT1170 figure
were or will be taken with the present loop. If the loop changes, they no
longer describe the crate and need new measurements; they must not be scaled by
the ratios on this page.
