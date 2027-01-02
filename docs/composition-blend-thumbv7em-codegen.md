# composition-blend on thumbv7em-none-eabihf: code size and inner-loop instruction mix

Host-only inspection (2026-12-24). It helps to read the RT1170 blend timing
later (`precomposition-design.md` §9). **Nothing here is a measurement**: no
board was run, and every cycle figure is *inferred* and *not measured*.

## Toolchain (observed)

- `rustc 1.100.1 (20ddd0171 2026-11-25)`, target `thumbv7em-none-eabihf`
  (Cortex-M4/M7 class, `fpv4-sp-d16`), `--release` (workspace profile,
  `opt-level=3`), no LTO, one codegen unit for the crate.
- Commit `d07c47c5ad7e` of hwlayer-manager (`crates/composition-blend`,
  unchanged by this page).
- Command: `CARGO_TARGET_DIR=$TMPDIR/tgt cargo rustc -p composition-blend
  --release --target thumbv7em-none-eabihf -- --emit asm,link`; sizes from
  `arm-zephyr-eabi-nm -S` on the object (Zephyr SDK 1.0.1).
- Caveat: a Zephyr build links the crate through a different final crate and
  may inline `blend` into a caller (the bench calls it from the FFI entry
  point). Treat sizes and counts as those of this standalone build.
- The `--emit asm,link` flags of that command change the pixel loop. The
  per-pixel counts below are of the build without them (corrected 2027-01-02,
  see [the note](#correction-2027-01-02)). The code sizes and the listing
  excerpts are still of the build with them.

## Code size (observed, bytes of `.text`, whole object 3560)

| function | bytes |
|---|---|
| `blend` | 0x370 = 880 |
| `blend::{closure#0}` (the per-span pixel loop) | 0x1c0 = 448 |
| `touched_ranges` | 0x390 = 912 |
| `CoverageMap::new` | 0x62 = 98 |
| `CoverageMap::set_all` | 0x74 = 116 |
| `CoverageMap::rebuild_all` | 0x180 = 384 |
| `CoverageMap::rebuild_damage` | 0x1f6 = 502 |

`is_set`, `for_each_span`, `scan_run`, `blend_px` and `div65535` are inlined.
`blend` plus its closure is 1328 bytes. Without `--emit asm,link` the closure
is 446 bytes and the object 3558.

## Structure (observed)

`blend` computes the window, then runs `for_each_span`, which walks the rows
and (with a map) the 16-pixel runs. For each span it makes an **out-of-line
call** to `blend::{closure#0}` (`bl _RNCNv…blend0B3_`), which holds the
per-pixel loop. Without a map that is one call per row. With a map it is one
call per maximal run of set bits.

The pixel loop is **not specialised** on `mode`, `dst_format` or `plane`:
`mode` and `dst_format` are read through pointers (`ldrb`) on every pixel
and branched on, and the loop has 12 or more live values, so the constants
(source/destination base, limits, plane) are reloaded from stack slots.

## Division by 65535 (observed)

No `udiv` appears anywhere in the object. `(n + 32767) / 65535` is a
multiply-high by `0x80008001` (`movw #32769` / `movt #32768`) with `umull`
and a shift right by 15:

```asm
add     r4, r4, r4, lsl #8      @ sa*257
add     r4, r3                  @ + 32767  (r3 = #32767)
umull   r6, lr, r4, r11         @ r11 = 0x80008001, high word in lr
lsr.w   r1, lr, #15             @ a = n / 65535
```

Per blended pixel there are 4 such divisions on the Xrgb8888 path (alpha,
R, G, B), 5 with an Argb8888 destination. Each costs one `umull`.

## Inner loop (observed)

Per-pixel code is `.LBB0_5` (load and tests), `.LBB0_9`, `.LBB0_10`
(arithmetic), `.LBB0_3` (pack) and `.LBB0_4` (store, loop). Counts are
instructions in the listing on the executed path, including `it` and the
predicated instruction after it (a predicated instruction that does not
execute still takes an issue slot).

Entry, every pixel (`.LBB0_5`):

```asm
ldr   r0, [sp, #40]        @ src index base
ldr.w r12, [r10, #4]       @ src.pixels.len()
adds  r3, r0, r5
cmp   r3, r12
bhs   .LBB0_16             @ bounds check, source  -> panic_bounds_check
ldr   r0, [sp, #36]
cmp   r0, r5
beq   .LBB0_15             @ bounds check, destination -> panic_bounds_check
...
ldr.w r9, [r8, r5, lsl #2] @ d
ldr.w r2, [r2, r5, lsl #2] @ s
...
ldrb  r0, [r0]             @ mode, reloaded per pixel
cmp   r0, #2               @ Opaque ?
bne   .LBB0_9
movs  r4, #255             @ sa = 255
b     .LBB0_10
```

Alpha-0 skip (`.LBB0_9`) and loop tail (`.LBB0_4`):

```asm
.LBB0_9:  lsrs r4, r2, #24 ; beq .LBB0_4      @ sa == 0 -> skip
.LBB0_4:  adds r0, r5, #1
          str.w r9, [r8, r5, lsl #2]          @ d written back unchanged
          cmp r6, r0 ; mov r5, r0 ; beq .LBB0_13
```

Arithmetic (`.LBB0_10`, excerpt): three channel multiplies `mul`/`mla`
into `sc*sw + dc*inv`, three `umull` divisions, three `cmp #255 / it lo`
clamps, then `cmp.w r12,#0 ; bne` on the destination format.

### Counts per pixel on each path

| path | instructions | loads | stores | mul-class (`mul`/`mla`/`umull`) | `udiv` | bounds checks |
|---|---|---|---|---|---|---|
| Opaque over Xrgb8888 (plane 0xFFFF) | 78 | 14 | 1 | 11 | 0 | 2 |
| Premultiplied over Xrgb8888 | 78 | 14 | 1 | 11 | 0 | 2 |
| Premultiplied, source alpha 0 (skipped pixel) | 28 | 13 | 1 | 0 | 0 | 2 |
| any, Argb8888 destination (adds `.LBB0_2`, 13 more, minus 2) | 89 | 14 | 1 | 13 | 0 | 2 |

Derivation: `.LBB0_5` 23 (opaque: through `movs`/`b`) or 21+2 (`.LBB0_9`,
non-opaque), `.LBB0_10` 46, `.LBB0_3` 4, `.LBB0_4` 5. Skip: 21+2+5. The
11 mul-class instructions are 4 `umull` (alpha and three channels) and 7
`mul`/`mla`. The `ldr` count is of load instructions; `ldrd` loads two
words. The same 78-instruction body serves all three modes.

### Correction, 2027-01-02

The table gave 80 instructions for the opaque and premultiplied paths; it now
gives **78**. The Argb8888 row said "about 90" and now says 89.

- **Recount (observed, commit `d07c47c5ad7e`, same toolchain):** with
  `--emit asm,link` the loop is 23 + 48 + 4 + 5 = **80**. Without those flags,
  `cargo build -p composition-blend --release --target thumbv7em-none-eabihf`,
  it is 23 + 46 + 4 + 5 = **78**.
- **Why they differ:** the build with the flags loads the constant 32767 inside
  the loop twice per pixel (two `movw`). The build without them keeps it in
  `lr`. The listing excerpts on this page show the first form.
- **So the old count matched its listing**, but that listing is not what an
  ordinary build produces. The library the RT1170 bench links also has 78
  ([`rt1170-blend-expectation.md`](rt1170-blend-expectation.md), section 2).
- **Recomputed from it:** the cycle table and the arithmetic below it.

To repeat the count without the flags, take the object out of
`libcomposition_blend.rlib` with `arm-zephyr-eabi-ar x` and disassemble it with
`arm-zephyr-eabi-objdump -d`.

Findings for the questions asked:

- **Opaque is not a copy loop.** It goes pixel by pixel through the full
  `blend_px` arithmetic (`sa = 255` is the only shortcut; the plane-alpha
  `0xFFFF` identity is not recognised), so the cost equals the premultiplied
  path (78 instructions against a `memcpy` of about 2 per pixel).
- **Alpha-0 skip** is per pixel: it still loads `s` and `d`, does both bounds
  checks and writes `d` back. Only the coverage map avoids this, by skipping
  whole 16-pixel runs before the closure is called.
- **Bounds checks in the loop:** two per pixel (source index, destination
  index), each a compare and a branch to `panic_bounds_check`.
- **Run scan with a map** (in `blend`, `is_set` inlined): per 16-pixel run
  about 10 instructions for an unset run (index check, `ldr` of the map
  word, shift, test), plus the closure call overhead (prologue and
  epilogue about 40 instructions, with 5 pushes and a 44-byte frame) per
  set span.

## Cycles per pixel (inferred, not measured)

The Cortex-M7 is in-order and dual-issue, with `umull`/`mla` at one per
cycle and 3-cycle load use. The stack slots are in the fast core-coupled
memory when the stack is in DTCM, and slower in the cache or system RAM
otherwise. Taking an IPC between about 1.0 and 1.6 for this
dependency-heavy mix:

| path | instructions | inferred cycles/pixel (not measured) |
|---|---|---|
| Opaque or Premultiplied over Xrgb8888 | 78 | about 49 to 78, plus any data-cache miss on `s` and `d` |
| alpha-0 pixel, no map | 28 | about 18 to 28 |
| alpha-0 run skipped by the map | about 10 per 16 pixels | below 1, plus a run-scan cost per row |

For scale (inferred): 1920x1080 at about 63 cycles per pixel is about
131 Mcycles, which is 0.33 s at 400 MHz (a figure for an RT1170 cm7, to be
confirmed by the board run), so the blend of a full output frame does not
fit in a 60 Hz period on this code as written. A 64x64 overlay (4096
pixels) is about 0.26 Mcycles. These are arithmetic on the table, not
timings; the real figures come from the bench run.

## Suggestions only (the crate is not changed)

- Opaque with `plane_alpha == 0xFFFF` and an Xrgb8888 destination could
  copy the row with `copy_from_slice` and OR in `0xFF000000` (or just
  `memcpy` for a source that already carries `0xFF`). `reads_destination`
  already knows this case. Expected: from about 63 to a few cycles per pixel.
- Hoist `mode`, `dst_format` and `plane` out of the pixel loop (a generic
  or `match` over the three cases, so the compiler specialises it); this
  removes the per-pixel `ldrb`/`cmp` and the stack reloads.
- Iterate with zipped `chunks_exact`/slices per row, so the bounds checks
  leave the pixel loop.
- Premultiplied at plane `0xFFFF` has `inv = 65535 - a` and `sw = plane`:
  `sc*65535 + dc*inv` could use a divide-free form for that plane value.

Each is a suggestion; none is measured, and each needs the equality tests
of the crate to keep passing.

## Cheaper bit-exact row loops (study, 2027-01-01)

Host-only. Three candidate row loops for **full plane alpha** (`0xFFFF`) live in
[`faster_candidates.rs`](../crates/composition-blend/tests/faster_candidates.rs).
**The library is not changed.** Counts are **read from the compiled code** (an
emulator followed the executed path). No board was run, no time is derived from
the counts here, and nothing here counts toward M1 to M3.

**Result.** All three give exactly the pixels of `blend()`, for both destination
formats. Per pixel over Xrgb8888, an opaque source goes from 78 instructions to
3.75, and a translucent premultiplied pixel from 78 to 36.5 (`premul_lanes`).

**Recommendation.** Do not change the library before the first RT1170
measurement. After it, adopt `opaque` first, and `premul_lanes` if premultiplied
overlays matter. `premul_shortcut` is not worth adopting: it is smaller, but
costs more on nearly every path.

### The candidates

| candidate | source mode | what it does |
|---|---|---|
| `opaque` | `Opaque` | `d = s \| 0xFF000000`; never reads the destination |
| `premul_shortcut` | `Premultiplied` | alpha 0: nothing read or written at the destination; alpha 255: `d = s`; otherwise the crate's arithmetic with the plane alpha fixed |
| `premul_lanes` | `Premultiplied` | the same two short ways; otherwise two channels per multiplication |

All are safe Rust without intrinsics. The third one was added because the second
still needs 6 to 8 multiplies for a translucent pixel.

**Why `premul_lanes` is exact.** At plane `0xFFFF` the effective alpha is exactly
`257 * sa`, and `65535 = 257 * 255`. So each channel of the crate's result is
`s + round(d * (255 - sa) / 255)`, clamped to 255. The destination alpha has the
same form. `round(n / 255)` is `(t + (t >> 8)) >> 8` with `t = n + 128`, for every
`n` up to 65025. Each step stays below 65536, so two channels fit in one word.

### Equality evidence (observed, host)

`cargo test -p composition-blend --test faster_candidates`; the reference is
always the public `blend()`. Each test runs each candidate for both formats.

| test | what it covers |
|---|---|
| `every_alpha_source_and_destination_value` | all 2^24 combinations of source alpha, source channel and destination channel, in each colour channel, and every source alpha with every destination alpha. The channels of one pixel differ, so a carry between them would show |
| `random_rows` | 20,000 seeded rows of 1 to 70 pixels. Each of these kinds occurs more than 100,000 times: alpha 0 with colour bits set, alpha 255, alpha between, and a colour byte above alpha |

No difference was found. The tests can fail: four deliberate faults (no clamp, a
rounding constant one too low in `premul_lanes`, no alpha-0 exception, no `0xFF`
alpha in `opaque`) were each rejected by both tests.

Only plane alpha `0xFFFF` is covered. `Coverage` sources have no candidate.

### Counts per pixel (read from the compiled code)

"Mixed" is a seeded row with alpha 0, 128 and 255 equally likely. Fractions come
from loops unrolled by four. An `ldrd` or `strd` counts once, a predicated
instruction always counts, and "mul" is `mul`/`mla`/`umull`.

| source pixel | loop | Xrgb8888: instructions | loads | stores | mul | Argb8888: instructions | loads | stores | mul |
|---|---|---|---|---|---|---|---|---|---|
| opaque | present | 78 | 14 | 1 | 11 | 89 | 14 | 1 | 13 |
| | `opaque` | **3.75** | 0.75 | 0.75 | 0 | **3.75** | 0.75 | 0.75 | 0 |
| premultiplied, alpha 128 | present | 78 | 14 | 1 | 11 | 89 | 14 | 1 | 13 |
| | `premul_shortcut` | 53.5 | 2.5 | 1 | 6 | 56.5 | 2.5 | 1 | 8 |
| | `premul_lanes` | **36.5** | 2 | 1 | 2 | **35.5** | 2 | 1 | 2 |
| premultiplied, alpha 255 | present | 78 | 14 | 1 | 11 | 89 | 14 | 1 | 13 |
| | `premul_shortcut` | 8.5 | 1 | 1 | 0 | 9 | 1.5 | 1 | 0 |
| | `premul_lanes` | **7.25** | 1 | 1 | 0 | **7.25** | 1 | 1 | 0 |
| premultiplied, alpha 0 | present | 28 | 13 | 1 | 0 | 28 | 13 | 1 | 0 |
| | `premul_shortcut` | 5 | 1 | 0 | 0 | 5.5 | 1.5 | 0 | 0 |
| | `premul_lanes` | **4.25** | 1 | 0 | 0 | **4.25** | 1 | 0 | 0 |
| premultiplied, mixed | present | 61.5 | 13.7 | 1 | 7.4 | 68.1 | 13.7 | 1 | 8.5 |
| | `premul_shortcut` | 22.7 | 1.5 | 0.7 | 2.0 | 23.6 | 1.8 | 0.7 | 2.7 |
| | `premul_lanes` | **16.1** | 1.3 | 0.7 | 0.7 | **15.9** | 1.3 | 0.7 | 0.7 |

- **The present loop is the one the RT1170 bench links.** Its pixel loop has the
  same instructions here as in `libcomposition_engine.a`. It is 78, as in the
  first table above and in
  [`rt1170-blend-expectation.md`](rt1170-blend-expectation.md) section 2. For
  Argb8888 it is 89.
- **The opaque loop never loads the destination**: its loads are the source only.
- **Instructions are not cycles.** The candidates branch on each pixel's alpha.
  What a mispredicted branch costs on mixed rows is not in these counts.
- The compiler uses `uxtb16` (two bytes at once) for `premul_lanes` by itself. A
  core without the DSP extension would need more instructions.
- Function sizes: `opaque` 166 bytes, `premul_shortcut` 1162, `premul_lanes` 1754.
- Hand check from the listing: `opaque` has 15 instructions per 4 pixels, and
  `premul_lanes` at alpha 128 over Xrgb8888 has 146 per 4 pixels.

### What a change of the library would involve

Tried in a scratch clone that is not committed. All tests of
`crates/composition-blend` passed there for each variant.

**Where the dispatch goes.** In the closure of `blend()`, once per span, in place
of the pixel loop:

```rust
let n = (x1 - x0) as usize;
let s = &src.pixels[srow + x0 as usize..][..n];
let d = &mut dst.pixels[drow + dx0..][..n];
match (mode, plane) {
    (SrcMode::Opaque, 0xffff) => opaque(d, s),
    (SrcMode::Premultiplied, 0xffff) => premul_lanes(d, s, dst_format),
    _ => {
        for (d, &s) in d.iter_mut().zip(s) {
            *d = blend_px(s, *d, mode, plane, dst_format);
        }
    }
}
```

**What it costs.** "Whole call" is one `blend()` of a single row over Xrgb8888,
set-up and clipping included. 16 pixels is one run of the coverage map.

| library variant | closure, bytes | opaque, per pixel | alpha 128, per pixel | `Coverage`, per pixel | whole call, 1 pixel: opaque / alpha 128 / alpha 0 | whole call, 16 pixels: opaque / alpha 128 / alpha 0 |
|---|---|---|---|---|---|---|
| present | 446 | 78 | 78 | 78 | 384 / 384 / 334 | 1554 / 1554 / 754 |
| `opaque` arm only | 650 (+204) | 3.25 | 72 | 72 | 322 / 391 / 333 | 374 / 1471 / 543 |
| `opaque` and `premul_shortcut` | 1804 (+1358) | 3.25 | 50 | 72 | 323 / 370 / 322 | 375 / 1132 / 420 |
| `opaque` and `premul_lanes` | 2372 (+1926) | 3.25 | 37.75 | 69 | 324 / 359 / 326 | 377 / 929 / 405 |

- **Small rows do not lose**, with one exception: a 1-pixel row that still takes
  the general loop costs up to 7 instructions more (384 to 391). About 300 of the
  instructions of a 1-pixel call are set-up that no variant changes.
- **The general loop gains a little**, because the row slices move the bounds
  checks out of it.
- [`composition-blend-loop-study.md`](composition-blend-loop-study.md) proposed
  six specialised loops for premultiplied sources: 48 instructions per pixel for
  about 3.2 KB. At full plane alpha `premul_lanes` needs fewer of both.
- **Behaviour to keep:** the return value must go on counting every visited pixel,
  alpha 0 included. A transparent pixel would no longer be stored, so
  `touched_ranges` would name more bytes than are written. That is safe for cache
  cleaning, but its documentation says "writes".

**What would become stale.** The change has to come with new figures for these;
old ones must not be scaled by the ratios above.

| page or tool | what no longer holds |
|---|---|
| [`rt1170-blend-expectation.md`](rt1170-blend-expectation.md) | the listing and counts (sections 2, 3), all bounds (1, 6, 7), the panel verdicts (8) and the TCM expectations (11). "The core is the limit in every case" (5) has to be worked out again |
| [`rt1170-blend-bounds.py`](../scripts/rt1170-blend-bounds-README.md) | reads its bounds from that page, so it could report a correct faster figure as below the floor |
| [`rt1170-blend-cache-clean-source.md`](rt1170-blend-cache-clean-source.md) | "the opaque cases load the destination pixel too", and the conclusion that the core's no-allocate mode for long runs of stores does not matter |
| [`precomposition-ffi-fill-stack.md`](precomposition-ffi-fill-stack.md) | the 80-byte frame of the closure, and the depths built on it |
| [`precomposition-design.md`](precomposition-design.md) section 9 and the `precompose-bench` pages it cites | the Linux blend times describe the present loop. They stay valid as records of that commit |
| [`drm-blender-shadow-options.md`](drm-blender-shadow-options.md) | option C is described as not implemented, and the destination read for opaque overlays as present |
| [`presented-blend-vs-bench-source.md`](presented-blend-vs-bench-source.md) | its reading of `blend_px` by line |
| this page and the loop study | every row called "present" or "original" |

An RT1170 figure measured before the change joins this list.

### Commands

Toolchain: `rustc 1.100.1 (20ddd0171 2026-11-25)`, Zephyr SDK 1.0.1 binutils,
unicorn 2.1.4, capstone 5.0.9; library source as at commit `48649527bc15`. The
settings are those of the staticlib build: `--release`, target
`thumbv7em-none-eabihf`, no extra flags. From the repository root:

```sh
REPO=$PWD; W=$TMPDIR/count; mkdir -p $W/src
TOOL=$ZEPHYR_SDK_INSTALL_DIR/gnu/arm-zephyr-eabi/bin/arm-zephyr-eabi
python3 -m venv $TMPDIR/venv
$TMPDIR/venv/bin/pip install unicorn==2.1.4 capstone==5.0.9
# Put the three files below in place: $W/Cargo.toml (with $REPO written out),
# $W/src/lib.rs and $W/count.py. Then add the candidates as they are tested:
sed -n '/^\/\/ candidates: begin/,/^\/\/ candidates: end/p' \
    crates/composition-blend/tests/faster_candidates.rs >> $W/src/lib.rs
cd $W
CARGO_TARGET_DIR=$W/t cargo build --release --target thumbv7em-none-eabihf
$TOOL-ld --gc-sections -Ttext=0x10000 -e present -u candidate -o count.elf \
    t/thumbv7em-none-eabihf/release/libcount.a
$TOOL-objdump -d --no-show-raw-insn count.elf     # the listing
$TOOL-nm -S count.elf                             # the sizes
$TMPDIR/venv/bin/python count.py count.elf $TOOL-nm
# The staticlib, whose pixel loop (symbol ending in 5blend0B3_) was compared:
cd $REPO
CARGO_TARGET_DIR=$TMPDIR/sl cargo build --locked -p composition-ffi-staticlib \
    --no-default-features --features panic-handler \
    --target thumbv7em-none-eabihf --release
$TOOL-objdump -d --no-show-raw-insn \
    $TMPDIR/sl/thumbv7em-none-eabihf/release/libcomposition_engine.a
```

Per pixel is the difference between a row and its first half, divided by half the
length (256 pixels; 8192 for mixed rows). For the library table, `path` in
`Cargo.toml` pointed at a clone with the dispatch above and the candidates in
`src/lib.rs`; the `present` rows of the output are then that variant. Closure
sizes are from `nm -S` on the staticlib of the same clone.

`Cargo.toml`:

```toml
[package]
name = "count"
version = "0.0.0"
edition = "2021"
[lib]
crate-type = ["staticlib"]
[dependencies]
composition-blend = { path = "$REPO/crates/composition-blend" }
[workspace]
```

`src/lib.rs`, before the candidates are added:

```rust
#![no_std]
use composition_blend::*;
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { loop {} }
fn fmt(argb: u32) -> DstFormat { if argb != 0 { DstFormat::Argb8888 } else { DstFormat::Xrgb8888 } }
/// kind 0 opaque, 1 premul_shortcut, 2 premul_lanes: a candidate on one row.
#[no_mangle]
pub fn candidate(d: &mut [u32], s: &[u32], argb: u32, kind: u32) {
    match kind {
        0 => cand_opaque(d, s),
        1 => cand_shortcut(d, s, fmt(argb)),
        _ => cand_lanes(d, s, fmt(argb)),
    }
}
#[no_mangle] #[inline(never)]
pub fn cand_opaque(d: &mut [u32], s: &[u32]) { candidates::opaque(d, s) }
#[no_mangle] #[inline(never)]
pub fn cand_shortcut(d: &mut [u32], s: &[u32], f: DstFormat) { candidates::premul_shortcut(d, s, f) }
#[no_mangle] #[inline(never)]
pub fn cand_lanes(d: &mut [u32], s: &[u32], f: DstFormat) { candidates::premul_lanes(d, s, f) }
/// The crate's blend() on one row. kind 0 opaque, 1 premultiplied, 2 coverage.
#[no_mangle]
pub fn present(d: &mut [u32], s: &[u32], argb: u32, kind: u32) {
    let (width, height, stride) = (s.len() as u32, 1, s.len() as u32);
    let mode = match kind { 0 => SrcMode::Opaque, 1 => SrcMode::Premultiplied, _ => SrcMode::Coverage };
    let _ = blend(&mut SurfaceMut { pixels: d, width, height, stride }, (0, 0),
        &Surface { pixels: s, width, height, stride }, Rect { x: 0, y: 0, w: width, h: 1 },
        &Params { dst_format: fmt(argb), mode, plane_alpha: 0xffff }, None);
}
```

`count.py`:

```python
import random, struct, subprocess, sys
from unicorn import Uc, UC_ARCH_ARM, UC_MODE_THUMB, UC_MODE_MCLASS, UC_HOOK_BLOCK
from unicorn.arm_const import *
from capstone import Cs, CS_ARCH_ARM, CS_MODE_THUMB, CS_MODE_MCLASS
elf, nm = sys.argv[1:3]
sym = {l.split()[-1]: int(l.split()[0], 16) for l in
       subprocess.check_output([nm, elf], text=True).splitlines() if len(l.split()) == 3}
raw = open(elf, "rb").read()
mu = Uc(UC_ARCH_ARM, UC_MODE_THUMB | UC_MODE_MCLASS)
mu.ctl_set_cpu_model(UC_CPU_ARM_CORTEX_M7)
mu.mem_map(0x10000, 0x10000); mu.mem_map(0x20000000, 0x40000)
phoff, = struct.unpack_from("<I", raw, 28); phsize, phnum = struct.unpack_from("<HH", raw, 42)
for i in range(phnum):
    t, off, va, _, size = struct.unpack_from("<5I", raw, phoff + i * phsize)
    if t == 1 and size: mu.mem_write(va, raw[off:off + size])
md = Cs(CS_ARCH_ARM, CS_MODE_THUMB | CS_MODE_MCLASS)
blocks, n = {}, [0, 0, 0, 0]
# Count whole blocks: a predicated instruction counts even when it is skipped.
def hook(mu, a, size, _):
    if (a, size) not in blocks:
        names = [i.mnemonic for i in md.disasm(bytes(mu.mem_read(a, size)), a)]
        blocks[a, size] = [len(names)] + [sum(m.startswith(p) for m in names) for p in
            (("ldr", "ldm", "pop"), ("str", "stm", "push"), ("mul", "mla", "umull"))]
    for i, k in enumerate(blocks[a, size]): n[i] += k
mu.hook_add(UC_HOOK_BLOCK, hook)
D, S, SP, END = 0x20000000, 0x20010000, 0x2003f000, 0x1fff0
def run(fn, src, argb, kind):
    k = len(src); n[:] = [0] * 4
    mu.mem_write(S, struct.pack(f"<{k}I", *src)); mu.mem_write(D, struct.pack("<I", 0x90a0b0c0) * k)
    mu.mem_write(SP, struct.pack("<2I", argb, kind))
    for r, v in zip((UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_R2, UC_ARM_REG_R3,
                     UC_ARM_REG_SP, UC_ARM_REG_LR), (D, k, S, k, SP, END | 1)): mu.reg_write(r, v)
    mu.emu_start(sym[fn] | 1, END)
    return n[:], bytes(mu.mem_read(D, 4 * k))
rng = random.Random(1)
def row(name, k):
    if name == "mixed": return [rng.choice((0, 0x80, 0xff)) << 24 | 0x402010 for _ in range(k)]
    return [name << 24 | 0x402010] * k
print("code       loop       source alpha  dst   insns  loads stores  mul | whole call, 1 / 16 px")
for name, fn, kind, alphas in (("opaque", "present", 0, [0x80]), ("opaque", "candidate", 0, [0x80]),
        ("premul", "present", 1, [0, 0x80, 0xff, "mixed"]), ("coverage", "present", 2, [0x80]), ("shortcut", "candidate", 1, [0, 0x80, 0xff, "mixed"]),
        ("lanes", "candidate", 2, [0, 0x80, 0xff, "mixed"])):
    for al in alphas:
        for argb in (0, 1):
            src = row(al, 8192 if al == "mixed" else 256); h = len(src) // 2
            a, out = run(fn, src, argb, kind); b, _ = run(fn, src[:h], argb, kind)
            if fn == "candidate": assert out == run("present", src, argb, min(kind, 1))[1]
            per = [(x - y) / h for x, y in zip(a, b)]
            short = [run(fn, src[:k], argb, kind)[0][0] for k in (1, 16)]
            print(f"{fn:10} {name:10} {al if al == 'mixed' else hex(al):12} {'ARGB' if argb else 'XRGB'} "
                  + " ".join(f"{p:6.2f}" for p in per) + f" | {short[0]:4} {short[1]:5}")
```

## `copy_opaque` (2027-01-01)

Host-only. `copy_opaque` is the opaque write that never loads the destination
(commit `92ecbacf`). Counts are **read from the compiled code**; an emulator
followed the executed path to add them up. No board was run, and nothing here
counts toward M1 to M3.

### Toolchain and source (observed)

`rustc 1.100.1 (20ddd0171 2026-11-25)` (LLVM 23.1.5), Zephyr SDK 1.0.1
binutils, unicorn 2.1.4, capstone 5.0.9; commit `917a0b4b2b7e` of
hwlayer-manager. The flags are those of the top of this page.

### What the compiler made of it

- **No caller is needed to compile it:** the function is public and not generic,
  so the crate's own object holds it.
- **Code size:** 0x39a = 922 bytes of `.text`.
- **Unrolled by 4**, with up to 3 remaining pixels written as straight-line code.
  A row narrower than 4 pixels skips the unrolled loop.
- **No `memcpy`** and no other library call. The only calls are the two to
  `slice_index_fail`, for a failed row slice.
- **Bounds checks are per row** (source slice and destination slice), none per
  pixel.
- **In the staticlib** (`composition-ffi-staticlib`, same target) the function
  has the same instructions, except the operand order of one `mul`.

The loop, 4 pixels per pass (`lr` is the source, `r8` the destination):

```asm
ldr.w   r5, [lr, #8]
subs    r1, #4
cmp     r3, r1
orr.w   r5, r5, #0xff000000
str.w   r5, [r8, #8]
ldr.w   r5, [lr, #12]
orr.w   r5, r5, #0xff000000
str.w   r5, [r8, #12]
ldr.w   r5, [lr, #16]!
orr.w   r5, r5, #0xff000000
str.w   r5, [r8, #16]!
ldr.w   r5, [lr, #4]
orr.w   r5, r5, #0xff000000
str.w   r5, [r8, #4]
bne.n   <top>
```

### Per covered pixel, next to the opaque path of `blend()`

Opaque source, plane alpha `0xFFFF`, Xrgb8888 destination, no map. Loads and
stores here are **32-bit words** (or bytes) accessed, so an `ldrd` counts twice.
`copy_opaque` takes no format: its code is the same for Argb8888.

| per pixel | instructions | source loads | destination loads | destination stores | stack loads | multiplies |
|---|---|---|---|---|---|---|
| `copy_opaque` | **3.75** | 1 | **0** | 1 | 0 | 0 |
| `blend()` | 78 | 1 | 1 | 1 | 13 | 11 |

Of the 3.75 instructions, `copy_opaque` spends 1 on the load, 1 on the `orr`, 1
on the store and 0.75 on the loop. The 11 multiplies of `blend()` are those of
the first table on this page.

### Per row and per call

Instructions for one more row of `w` pixels (strides equal to `w`):

| row width | `copy_opaque` | `blend()` |
|---|---|---|
| 4 and above, `w = 4k` | `3.75 w + 35` | `78 w + 59` |
| `w = 4k + 1`, `4k + 2`, `4k + 3` | `15 k + 35`, plus 11, 18 or 23 | `78 w + 59` |
| 1, 2, 3 | 38, 45, 50 | 137, 215, 293 |
| 64 | 275 | 5051 |

- **`copy_opaque`, per row:** 12 words loaded from the stack (15 or 16 when pixels
  remain after the unrolled loop), none stored, no function call.
- **`blend()`, per row:** it calls the pixel-loop closure once per row.
- **A whole call of one row**, the wrapper below included: `copy_opaque` takes
  267 instructions at `w = 1` and 1224 at `w = 256`; `blend()` takes 382 and
  20272.

### Lower bound in cycles (inferred, not measured)

- The Cortex-M7 issues at most two instructions per cycle. One pass of the loop
  has 14 instructions besides its branch, which is not counted in case the core
  folds it. So 4 pixels take at least 7 cycles: **at least 1.75 cycles per
  covered pixel** (*inferred*). The opaque path of `blend()` has at most 8
  branches in its 78 instructions, so the same rule gives at least 35.
- It is a floor, not an estimate. Each `ldr`, `orr`, `str` group depends on
  itself, and load-use stalls and branch cost are not in it.
- **It does not include** SDRAM stalls, instruction or data cache misses, a full
  store buffer, or per-row and per-call work. Each pixel still moves 4 bytes from
  the source and 4 bytes to the destination. A large surface in SDRAM can be
  limited by that and not by the core.

### Not reachable through `ce_blend`

`crates/composition-ffi/src/lib.rs` does not name `copy_opaque`. `ce_blend` calls
`composition_blend::blend` for every mode, an opaque one included, and no code in
the staticlib refers to `copy_opaque`. So the RT1170 apps, which enter through the
C API, still run the `blend()` loop for opaque overlays. A Rust caller such as
`composition-drm` can call `copy_opaque` directly.

### The `blend()` counts above still hold

`src/lib.rs` changed since commit `d07c47c5ad7e` of the first sections. The crate
was built at both commits and the two disassemblies compared, with `copy_opaque`
left out and symbol hashes removed:

- **The instructions of every other function are the same.** The only differences
  are the numbers in the names of anonymous constants (`.Lanon.N`) in
  relocations.
- **Sizes are the same** as in the code size table. The whole object is no longer
  3560 bytes: with `copy_opaque` and its constants it is 4522.
- So the sizes of `blend()` still hold as far as they held before. The emulated
  run gives 78 instructions per opaque pixel, as the study section and
  [`rt1170-blend-expectation.md`](rt1170-blend-expectation.md) say. The first
  per-pixel table said 80 until 2027-01-02: that was the count of the
  `--emit asm,link` build, not a slip in counting
  ([correction](#correction-2027-01-02)).

### Commands

From the repository root. `ar` takes the object out of the library so that `nm`
and `objdump` see it alone.

```sh
REPO=$PWD; W=$TMPDIR/copy; mkdir -p $W/src
TOOL=$ZEPHYR_SDK_INSTALL_DIR/gnu/arm-zephyr-eabi/bin/arm-zephyr-eabi
git worktree add --detach $W/old d07c47c5ad7e
for v in new old; do
  src=$REPO; [ $v = old ] && src=$W/old
  (cd $src && CARGO_TARGET_DIR=$W/t-$v cargo rustc -p composition-blend --release \
      --target thumbv7em-none-eabihf -- --emit asm,link)
  mkdir -p $W/x-$v
  (cd $W/x-$v && $TOOL-ar x "$(find $W/t-$v -name libcomposition_blend.rlib | head -1)")
  $TOOL-nm -S --size-sort $W/x-$v/*.o                    # the sizes
  $TOOL-size $W/x-$v/*.o                                 # the whole object
  $TOOL-objdump -dr --no-show-raw-insn $W/x-$v/*.o |     # the listing
    sed -E 's/Cs[A-Za-z0-9]+_/CsX_/g; s/\.Lanon\.[0-9a-f]+\./.Lanon./g' |
    awk '/^Disassembly of section/{skip=/copy_opaque/} !skip' |
    grep -v 'file format' > $W/$v.norm
done
diff $W/old.norm $W/new.norm                           # prints .Lanon lines only
$TOOL-objdump -dr --no-show-raw-insn $W/x-new/*.o        # copy_opaque itself
# Nothing in the staticlib refers to copy_opaque (the count printed is 0):
CARGO_TARGET_DIR=$W/sl cargo build --locked -p composition-ffi-staticlib \
    --no-default-features --features panic-handler \
    --target thumbv7em-none-eabihf --release
$TOOL-objdump -dr --no-show-raw-insn \
    $W/sl/thumbv7em-none-eabihf/release/libcomposition_engine.a | grep -c 'R_ARM.*copy_opaque'
# Counting: put the three files below in place ($REPO written out), then
python3 -m venv $W/venv
$W/venv/bin/pip install unicorn==2.1.4 capstone==5.0.9
(cd $W && CARGO_TARGET_DIR=$W/t cargo build --release --target thumbv7em-none-eabihf)
$TOOL-ld --gc-sections -Ttext=0x10000 -e run -u run -o $W/count.elf \
    $W/t/thumbv7em-none-eabihf/release/libcount.a
$W/venv/bin/python -I $W/count.py $W/count.elf $TOOL-nm
git worktree remove $W/old
```

`Cargo.toml` is that of the study above. `src/lib.rs`, a wrapper outside the tree:

```rust
#![no_std]
use composition_blend::*;
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { loop {} }
/// `rows` rows of `w` pixels through copy_opaque() (kind 0) or through blend()
/// with an opaque source over Xrgb8888 (kind 1). Strides equal `w`.
#[no_mangle]
pub fn run(d: &mut [u32], s: &[u32], w: u32, rows: u32, kind: u32) -> u32 {
    let mut dst = SurfaceMut { pixels: d, width: w, height: rows, stride: w };
    let src = Surface { pixels: s, width: w, height: rows, stride: w };
    let rect = Rect { x: 0, y: 0, w, h: rows };
    let r = if kind == 0 {
        copy_opaque(&mut dst, (0, 0), &src, rect)
    } else {
        let p = Params { dst_format: DstFormat::Xrgb8888, mode: SrcMode::Opaque, plane_alpha: 0xffff };
        blend(&mut dst, (0, 0), &src, rect, &p, None)
    };
    r.unwrap_or(0)
}
```

`count.py` prints, for `kind` 0 (`copy_opaque`) and 1 (`blend()`), the counts for
one more row and of a whole one-row call, and the counts per pixel. It also checks
the pixels written.

```python
import struct, subprocess, sys
from unicorn import Uc, UC_ARCH_ARM, UC_MODE_THUMB, UC_MODE_MCLASS, UC_HOOK_BLOCK, UC_HOOK_MEM_READ, UC_HOOK_MEM_WRITE, UC_MEM_WRITE
from unicorn.arm_const import *
from capstone import Cs, CS_ARCH_ARM, CS_MODE_THUMB, CS_MODE_MCLASS
elf, nm = sys.argv[1:3]
sym = {l.split()[-1]: int(l.split()[0], 16) for l in
       subprocess.check_output([nm, elf], text=True).splitlines() if len(l.split()) == 3}
raw = open(elf, "rb").read()
mu = Uc(UC_ARCH_ARM, UC_MODE_THUMB | UC_MODE_MCLASS)
mu.ctl_set_cpu_model(UC_CPU_ARM_CORTEX_M7)
mu.mem_map(0x10000, 0x10000); mu.mem_map(0x20000000, 0x40000)
phoff, = struct.unpack_from("<I", raw, 28); phsize, phnum = struct.unpack_from("<HH", raw, 42)
for i in range(phnum):
    t, off, va, _, size = struct.unpack_from("<5I", raw, phoff + i * phsize)
    if t == 1 and size: mu.mem_write(va, raw[off:off + size])
md = Cs(CS_ARCH_ARM, CS_MODE_THUMB | CS_MODE_MCLASS)
D, S, SP, END = 0x20000000, 0x20010000, 0x2003f000, 0x1fff0
blocks, n = {}, {}
def block(mu, a, size, _):  # whole blocks: a skipped predicated instruction counts
    if (a, size) not in blocks:
        blocks[a, size] = sum(1 for _ in md.disasm(bytes(mu.mem_read(a, size)), a))
    n["insns"] += blocks[a, size]
def mem(mu, access, a, size, value, _):  # one count per 32-bit word (or byte) accessed
    where = "dst" if D <= a < S else "src" if S <= a < S + 0x10000 else "stack" if 0x20030000 <= a else "other"
    n[where, "st" if access == UC_MEM_WRITE else "ld"] += 1
mu.hook_add(UC_HOOK_BLOCK, block)
mu.hook_add(UC_HOOK_MEM_READ | UC_HOOK_MEM_WRITE, mem)
KEYS = ["insns"] + [(w, o) for w in ("src", "dst", "stack", "other") for o in ("ld", "st")]
def run(w, rows, kind):
    for k in KEYS: n[k] = 0
    px = w * rows
    src = [(i * 0x01010101 + 0x00102030) & 0xffffffff for i in range(px)]
    mu.mem_write(S, struct.pack(f"<{px}I", *src)); mu.mem_write(D, b"\x5a" * 4 * px)
    mu.mem_write(SP, struct.pack("<3I", w, rows, kind))
    for r, v in zip((UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_R2, UC_ARM_REG_R3,
                     UC_ARM_REG_SP, UC_ARM_REG_LR), (D, px, S, px, SP, END | 1)): mu.reg_write(r, v)
    mu.emu_start(sym["run"] | 1, END)
    assert mu.reg_read(UC_ARM_REG_R0) == px
    assert list(struct.unpack(f"<{px}I", mu.mem_read(D, 4 * px))) == [s | 0xff000000 for s in src]
    return dict(n)
def diff(a, b, d): return [(a[k] - b[k]) / d for k in KEYS]
print("kind", "width", "| per row:", " ".join(k if k == "insns" else "-".join(k) for k in KEYS), "| whole call, 1 row: insns")
for kind in (0, 1):
    for w in (1, 2, 3, 4, 5, 6, 7, 8, 16, 64, 65, 66, 67, 128, 256):
        print(kind, w, "|", " ".join(f"{v:g}" for v in diff(run(w, 9, kind), run(w, 1, kind), 8)), "|", run(w, 1, kind)["insns"])
    print("per pixel (width 512 minus 256, 1 row):", kind, diff(run(512, 1, kind), run(256, 1, kind), 256))
```
