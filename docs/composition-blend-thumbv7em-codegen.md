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
`blend` plus its closure is 1328 bytes.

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
| Opaque over Xrgb8888 (plane 0xFFFF) | 80 | 14 | 1 | 11 | 0 | 2 |
| Premultiplied over Xrgb8888 | 80 | 14 | 1 | 11 | 0 | 2 |
| Premultiplied, source alpha 0 (skipped pixel) | 28 | 13 | 1 | 0 | 0 | 2 |
| any, Argb8888 destination (adds `.LBB0_2`, 12 more, minus 2) | about 90 | 14 | 1 | 13 | 0 | 2 |

Derivation: `.LBB0_5` 23 (opaque: through `movs`/`b`) or 21+2 (`.LBB0_9`,
non-opaque), `.LBB0_10` 48, `.LBB0_3` 4, `.LBB0_4` 5. Skip: 21+2+5. The
11 mul-class instructions are 4 `umull` (alpha and three channels) and 7
`mul`/`mla`. The `ldr` count is of load instructions; `ldrd` loads two
words. The same 80-instruction body serves all three modes.

Note: the image linked by the bench has **78** instructions per pixel, according
to [`rt1170-blend-expectation.md`](rt1170-blend-expectation.md) (section 2). That
is the opaque path, or premultiplied with source alpha not 0, over Xrgb8888, in
the `zephyr.elf` of `tests/board/rt1170_blend_bench` (board revision B, commit
`28efcea556ca`, host-only, 2026-12-30). The figures on this page are those of the
standalone build.

Findings for the questions asked:

- **Opaque is not a copy loop.** It goes pixel by pixel through the full
  `blend_px` arithmetic (`sa = 255` is the only shortcut; the plane-alpha
  `0xFFFF` identity is not recognised), so the cost equals the premultiplied
  path (80 instructions against a `memcpy` of about 2 per pixel).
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
| Opaque or Premultiplied over Xrgb8888 | 80 | about 50 to 80, plus any data-cache miss on `s` and `d` |
| alpha-0 pixel, no map | 28 | about 18 to 28 |
| alpha-0 run skipped by the map | about 10 per 16 pixels | below 1, plus a run-scan cost per row |

For scale (inferred): 1920x1080 at about 65 cycles per pixel is about
135 Mcycles, which is 0.3 s at 400 MHz (a figure for an RT1170 cm7, to be
confirmed by the board run), so the blend of a full output frame does not
fit in a 60 Hz period on this code as written. A 64x64 overlay (4096
pixels) is about 0.27 Mcycles. These are arithmetic on the table, not
timings; the real figures come from the bench run.

## Suggestions only (the crate is not changed)

- Opaque with `plane_alpha == 0xFFFF` and an Xrgb8888 destination could
  copy the row with `copy_from_slice` and OR in `0xFF000000` (or just
  `memcpy` for a source that already carries `0xFF`). `reads_destination`
  already knows this case. Expected: from about 65 to a few cycles per pixel.
- Hoist `mode`, `dst_format` and `plane` out of the pixel loop (a generic
  or `match` over the three cases, so the compiler specialises it); this
  removes the per-pixel `ldrb`/`cmp` and the stack reloads.
- Iterate with zipped `chunks_exact`/slices per row, so the bounds checks
  leave the pixel loop.
- Premultiplied at plane `0xFFFF` has `inv = 65535 - a` and `sw = plane`:
  `sc*65535 + dc*inv` could use a divide-free form for that plane value.

Each is a suggestion; none is measured, and each needs the equality tests
of the crate to keep passing.
