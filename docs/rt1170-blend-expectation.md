# RT1170 cm7: what blend time to expect, worked out before the measurement

Host-only page, 2026-12-30. **Nothing here is measured.** Every bound is
**inferred** from a disassembly and from cited source; no board was used.

**Source reading in support of portability and timing evidence only.** It
never counts toward M1 to M3, and the choice of the M3-06 third target stays
with the owner.

Purpose: recognise a wrong figure from
[`tests/board/rt1170_blend_bench`](../tests/board/rt1170_blend_bench/README.md),
such as a stopped counter or a cache that is off. For each case the page gives:

- **Floor**: the core cannot be faster under the stated rules. A result below
  it is wrong.
- **Question above**: a deliberately pessimistic estimate. A result above it
  needs an explanation first. It is not a proven maximum.

Section 11 does the same for the placements of
[`tests/board/rt1170_tcm_bench`](../tests/board/rt1170_tcm_bench/README.md).

## 1. Check table

Per covered pixel, at 996 MHz. Ranges run over the sizes and both output builds;
the exact row of each case is in sections 6 and 7. Compare with the columns
`cycles/covered px` and `ns/covered px` of
[`rt1170-blend-bench-report.py`](../scripts/rt1170-blend-bench-report-README.md).

| buffers | kind | floor, cycles | floor, ns | question above, ns | `blend+sync` floor, ns | `blend+sync` question above, ns |
|---|---|---|---|---|---|---|
| SDRAM | opaque | 33.5 to 33.9 | 33.6 to 34.0 | 182 to 184 | 33.8 to 34.3 | 184 to 208 |
| SDRAM | premul100 | 34.6 to 35.3 | 34.7 to 35.5 | 205 to 208 | 35.0 to 35.7 | 207 to 232 |
| SDRAM | premul25 | 43.6 to 45.0 | 43.8 to 45.1 | 303 to 309 | 44.0 to 45.4 | 306 to 334 |
| OCRAM | opaque | 33.6 to 33.9 | 33.7 to 34.0 | 157 to 158 | 33.9 to 34.3 | 160 to 171 |
| OCRAM | premul100 | 34.7 to 35.3 | 34.9 to 35.5 | 171 to 174 | 35.1 to 35.7 | 175 to 187 |
| OCRAM | premul25 | 43.9 to 45.0 | 44.0 to 45.2 | 245 to 250 | 44.3 to 45.4 | 253 to 263 |
| DTCM | opaque | 33.9 | 34.0 | 127 | no such case | no such case |
| DTCM | premul100 | 35.3 | 35.5 | 132 | no such case | no such case |
| DTCM | premul25 | 45.0 | 45.1 | 177 | no such case | no such case |

At 996 MHz one cycle is 1.004 ns, so the ns columns serve for cycles to 0.4 %.

**Against the panel:** at 720x1280, a full-screen `opaque` or `premul100` blend
cannot fit in one frame period of the RK055 panel. No other case is excluded,
and none is shown to fit (section 8).

## 2. Instructions per pixel

The bench links `ce_blend` from `libcomposition_engine.a`. This is the pixel loop
in the linked `zephyr.elf`, for an XRGB8888 destination, the only format the
bench uses. Blocks are in execution order; addresses are those of the image.

```asm
@ entry, every pixel: 21 instructions
300089de: ldr r0, [sp, #40] @ 0x28
300089e0: ldr.w ip, [fp, #4]
300089e4: adds r3, r0, r5
300089e6: cmp r3, ip
300089e8: bcs.n 30008ace <+0x1ae>
300089ea: ldr r0, [sp, #36] @ 0x24
300089ec: cmp r0, r5
300089ee: beq.n 30008abc <+0x19c>
300089f0: ldr r0, [sp, #28]
300089f2: ldr.w r2, [fp]
300089f6: ldr r4, [sp, #32]
300089f8: ldrb.w ip, [r0]
300089fc: ldr r0, [sp, #24]
300089fe: add r2, r4
30008a00: ldr.w r3, [r9, r5, lsl #2]
30008a04: ldr.w r4, [r2, r5, lsl #2]
30008a08: ldr r1, [r0, #0]
30008a0a: ldr r0, [sp, #20]
30008a0c: ldrb r0, [r0, #0]
30008a0e: cmp r0, #2
30008a10: bne.n 30008a16 <+0xf6>
@ opaque only: 2
30008a12: movs r2, #255 @ 0xff
30008a14: b.n 30008a1a <+0xfa>
@ not opaque: 2 (alpha 0 jumps to the tail)
30008a16: lsrs r2, r4, #24
30008a18: beq.n 300089d2 <+0xb2>
@ arithmetic: 44
30008a1a: muls r2, r1
30008a1c: cmp r0, #1
30008a1e: uxtb r0, r4
30008a20: uxtb.w fp, r3
30008a24: add.w r2, r2, r2, lsl #8
30008a28: add r2, lr
30008a2a: umull r6, r8, r2, sl
30008a2e: it eq
30008a30: moveq.w r1, r8, lsr #15
30008a34: ubfx r2, r4, #8, #8
30008a38: ubfx r4, r4, #16, #8
30008a3c: mul.w r6, r1, r0
30008a40: movw r0, #65535 @ 0xffff
30008a44: muls r2, r1
30008a46: sub.w r0, r0, r8, lsr #15
30008a4a: muls r1, r4
30008a4c: ubfx r4, r3, #16, #8
30008a50: mla fp, r0, fp, r6
30008a54: ubfx r6, r3, #8, #8
30008a58: mla r2, r0, r6, r2
30008a5c: mla r1, r0, r4, r1
30008a60: add r2, lr
30008a62: umull r2, r4, r2, sl
30008a66: add r1, lr
30008a68: add.w r2, fp, lr
30008a6c: umull r2, r6, r2, sl
30008a70: umull r1, r2, r1, sl
30008a74: lsrs r1, r4, #15
30008a76: cmp r1, #255 @ 0xff
30008a78: mov.w r1, #255 @ 0xff
30008a7c: it cc
30008a7e: lsrcc r1, r4, #15
30008a80: lsrs r4, r6, #15
30008a82: cmp r4, #255 @ 0xff
30008a84: mov.w r4, #255 @ 0xff
30008a88: it cc
30008a8a: lsrcc r4, r6, #15
30008a8c: lsrs r6, r2, #15
30008a8e: cmp r6, #255 @ 0xff
30008a90: mov.w r6, #255 @ 0xff
30008a94: it cc
30008a96: lsrcc r6, r2, #15
30008a98: cmp.w ip, #0
30008a9c: bne.w 3000899c <+0x7c>
@ XRGB8888 destination: 2
30008aa0: mov.w r0, #4278190080 @ 0xff000000
30008aa4: b.n 300089c2 <+0xa2>
@ pack: 4
300089c2: orr.w r1, r4, r1, lsl #8
300089c6: orr.w r1, r1, r6, lsl #16
300089ca: ldrd fp, r6, [sp, #12]
300089ce: orr.w r3, r0, r1
@ tail, store and next pixel: 5
300089d2: adds r0, r5, #1
300089d4: str.w r3, [r9, r5, lsl #2]
300089d8: cmp r6, r0
300089da: mov r5, r0
300089dc: beq.n 30008aaa <+0x18a>
```

| path | instructions | loads | stores | multiplies | branches | `it` |
|---|---|---|---|---|---|---|
| opaque: 21 + 2 + 44 + 2 + 4 + 5 | 78 | 14 | 1 | 11 | 7 | 4 |
| premultiplied, alpha not 0: the same sum | 78 | 14 | 1 | 11 | 7 | 4 |

- **Plane alpha:** there is no separate path. `r1` holds the plane alpha and is
  multiplied in for every pixel, so any plane alpha costs the same 78. The
  bench has no such case: it always passes `CE_ALPHA_OPAQUE`.
- **Loads:** 12 of the 14 read the stack or structures on it; an `ldrd` counts
  once. The other two are the source and the destination pixel. The destination
  is read for opaque sources too.
- **78, not 80:** [`composition-blend-thumbv7em-codegen.md`](composition-blend-thumbv7em-codegen.md)
  counts 80 in a standalone build of the crate. A standalone build of today
  still loads the constant 32767 twice per pixel (`movw`). The library linked
  here keeps it in `lr`. The other instruction counts are the same.

A premultiplied case also rebuilds the coverage map. That scan costs 6
instructions per transparent source pixel:

```asm
ldrb r6, [r3, #3] ; cmp r6, #0 ; bne.n <set> ; adds r3, #4 ; cmp r3, r0 ; beq.n <clear>
```

It stops at the first pixel of a 16-pixel run that is not transparent, so it is
cheap for `premul100`. For `premul25` it reads three transparent pixels per
covered one: 3 x 6 = 18 more instructions, plus the per-run work.

## 3. Instructions per call

**I** instructions, **B** branches, **T** `it` instructions, **L** loads, **M**
multiplies, for one `ce_blend` call. Counted in an emulator from the linked
image (section 10). Everything in the call is included: argument checks, map
rebuild, run scan and per-row overhead. The `blend+sync` cases make the same call.

**both builds**

| case | covered px | I | B | T | L | M |
|---|---|---|---|---|---|---|
| `64x64-opaque-blend` | 4096 | 323640 | 28966 | 16465 | 58510 | 45188 |
| `64x64-premul100-blend` | 4096 | 338760 | 32020 | 16925 | 60210 | 45383 |
| `64x64-premul25-blend` | 1024 | 113208 | 16564 | 4445 | 19170 | 11495 |
| `256x256-opaque-blend` | 65536 | 5127288 | 459814 | 262417 | 921934 | 721412 |
| `256x256-premul100-blend` | 65536 | 5328456 | 502660 | 267293 | 940914 | 722183 |
| `256x256-premul25-blend` | 16384 | 1767432 | 258820 | 69917 | 295218 | 181127 |
| `64x64-opaque-blend.dtcm` | 4096 | 323640 | 28966 | 16465 | 58510 | 45188 |
| `64x64-premul100-blend.dtcm` | 4096 | 338760 | 32020 | 16925 | 60210 | 45383 |
| `64x64-premul25-blend.dtcm` | 1024 | 113208 | 16564 | 4445 | 19170 | 11495 |
| `64x64-opaque-blend.ocram` | 4096 | 323632 | 28963 | 16465 | 58508 | 45188 |
| `64x64-premul100-blend.ocram` | 4096 | 338763 | 32020 | 16926 | 60211 | 45383 |
| `64x64-premul25-blend.ocram` | 1024 | 113211 | 16564 | 4446 | 19171 | 11495 |
| `256x256-opaque-blend.ocram` | 65536 | 5127280 | 459811 | 262417 | 921932 | 721412 |
| `256x256-premul100-blend.ocram` | 65536 | 5328459 | 502660 | 267294 | 940915 | 722183 |
| `256x256-premul25-blend.ocram` | 16384 | 1767435 | 258820 | 69918 | 295219 | 181127 |

**1920x1080 build**

| case | covered px | I | B | T | L | M |
|---|---|---|---|---|---|---|
| `1920x120-opaque-blend` | 230400 | 17978656 | 1613318 | 921737 | 3227718 | 2534644 |
| `1920x120-premul100-blend` | 230400 | 18647504 | 1758308 | 936509 | 3286554 | 2535007 |
| `1920x120-premul25-blend` | 57600 | 6176834 | 904568 | 244949 | 1027644 | 634027 |
| `1920x1080-opaque-blend` | 2073600 | 161804896 | 14519558 | 8295497 | 29048838 | 22811764 |
| `1920x1080-premul100-blend` | 2073600 | 167822864 | 15824228 | 8428349 | 29578074 | 22815007 |
| `1920x1080-premul25-blend` | 518400 | 55586834 | 8140568 | 2204309 | 9247884 | 5706187 |
| `960x540-opaque-blend` | 518400 | 40467436 | 3630998 | 2074157 | 7266858 | 5703484 |
| `960x540-premul100-blend` | 518400 | 41985044 | 3959078 | 2108189 | 7401894 | 5705107 |
| `960x540-premul25-blend` | 129600 | 13909229 | 2036948 | 551369 | 2315499 | 1427497 |

**720x1280 build**

| case | covered px | I | B | T | L | M |
|---|---|---|---|---|---|---|
| `1920x120-opaque-blend` | 86400 | 6746656 | 605318 | 345737 | 1211718 | 950644 |
| `1920x120-premul100-blend` | 86400 | 7001264 | 660248 | 351509 | 1234554 | 951007 |
| `1920x120-premul25-blend` | 21600 | 2320094 | 339758 | 91949 | 386394 | 238027 |
| `720x1280-opaque-blend` | 921600 | 71960696 | 6456358 | 3687697 | 12924238 | 10140164 |
| `720x1280-premul100-blend` | 921600 | 74674504 | 7041988 | 3749149 | 13167474 | 10144007 |
| `720x1280-premul25-blend` | 230400 | 24742024 | 3623428 | 980509 | 4120434 | 2538887 |
| `360x640-opaque-blend` | 230400 | 18009336 | 1615398 | 922257 | 3236558 | 2535684 |
| `360x640-premul100-blend` | 230400 | 18718024 | 1767268 | 938909 | 3301874 | 2537607 |
| `360x640-premul25-blend` | 57600 | 6214504 | 911428 | 245789 | 1035314 | 635847 |

## 4. Core rules and the two formulas

Source: *Arm Cortex-M7 Processor Technical Reference Manual*, DDI 0489D
(r1p1), [PDF](https://documentation-service.arm.com/static/5e906da3c8052b1608760e3d).
The core revision on the board is not known here.

| rule | where | used for |
|---|---|---|
| "in-order super-scalar pipeline"; "many instructions can be dual-issued" | 1.1 | at most 2 instructions per cycle |
| "Dual 32-bit load channels" | 1.2.3 | at most 2 loads per cycle: 14 / 2 = 7 cycles, not the limit |
| one MAC pipeline, "one MAC per cycle throughput", "two cycle result latency" | 1.2.1 | 11 multiplies take at least 11 cycles, not the limit; 1 extra cycle each in the pessimistic figure |
| BTAC for "single-cycle turn-around" of branches | 1.2.2 | 1 extra cycle per branch in the pessimistic figure |

The manual gives no cycle table and no full pairing rules. Assumptions:

- **Branches and `it` are free in the floor.** The manual does not say what they
  cost, so leaving them out keeps the floor safe. The loop alone gives
  (78 - 7 - 4) / 2 = 33.5 cycles. If they took issue slots it would be 39.
- **Dependencies are ignored in the floor.** The loop has many, so a real figure
  should be clearly above it.
- **Pessimistic core time:** one instruction per cycle, plus 2 stall cycles per
  load, 1 per multiply and 1 per branch. The 2 is an assumption.

```
floor cycles        = (I - B - T) / 2
question-above core = I + 2 L + M + B              cycles
ns                  = cycles / 0.996
```

**Core clock:** 996 MHz, from
[`rt1170-cm7-memory-source.md`](rt1170-cm7-memory-source.md) section 4.

## 5. Memory side

| memory | width and clock | peak | source |
|---|---|---|---|
| SDRAM | 32 bits at 198 MHz, one transfer per clock | 792 MB/s, 5.05 ns per pixel word | `boards/nxp/mimxrt1170_evk/xmcd/xmcd.c:24-31`, read from source; single data rate is inferred from the part named in the board DTS (W9825G6KH, an SDR SDRAM) |
| OCRAM | 64 bits at 240 MHz | 1920 MB/s, 2.08 ns per pixel word | bus root 240 MHz: `soc/nxp/imxrt/imxrt11xx/soc.c:358-361` and `fsl_clock.h:106-108` (480 MHz / 2), read from source; 64-bit AXI port: DDI 0489D 5.4; that OCRAM runs at the bus root clock is an assumption |
| DTCM | 2 x 32 bits at the core clock | 2 words per cycle, 0.50 ns per word | DDI 0489D 1.2.3 and the DTCM interface text; core clock as above |

Best case per covered pixel, every transfer at peak with no latency:

| memory | read source | read and write destination | sum |
|---|---|---|---|
| SDRAM (one shared data bus) | 5.05 ns | 10.10 ns | 15.2 ns |
| OCRAM (AXI reads and writes may overlap) | 2.08 ns | 2.08 ns | 4.2 ns |
| DTCM | 0.50 ns | 1.00 ns | 1.5 ns |

The map scan reads the source once more: `premul100` in SDRAM moves 4 words per
covered pixel (20.2 ns), `premul25` 7 words (4 scanned, 1 source, 2
destination: 35.4 ns). When everything stays in the cache, as the 64x64
buffers may, the best case is 0.

**The core is the limit in every case.** The core can compute while the bus
works, so the floor is the larger of the two times, not their sum. The memory
times above are all below the core floor of the same kind (33.6, 34.7 and
43.8 ns). The floors therefore do not depend on the memory.

For the pessimistic figure the two times are added, and every cache line of 8
pixels is moved each time:

| | line transfer | lines per 8 covered pixels |
|---|---|---|
| SDRAM | 30 clocks of 198 MHz = 151.5 ns | opaque 3, `premul100` 4, `premul25` 7 |
| OCRAM | 20 clocks of 240 MHz = 83.3 ns | the same |
| DTCM | 0: not cached, and the loads are already in the core time | |

The 30 and 20 clocks are **assumptions**. The data itself takes 8 clocks (SDRAM)
or 4 (OCRAM); the rest is for row opening, controller and bus crossing.

**Worked example**, `720x1280-opaque-blend`:

```
floor    = (71960696 - 6456358 - 3687697) / 2          = 30908320 cycles = 31.0 ms
core     = 71960696 + 2*12924238 + 10140164 + 6456358  = 114405694 cycles = 114.9 ms
memory   = 921600 / 8 * 3 * 151.5 ns                   = 52.4 ms
question above                                         = 167.3 ms
```

## 6. Bounds, `path=blend`

Floors are rounded down, the other figures up. Every row follows from section
3 and the formulas of sections 4 and 5.

**both builds**

| case | floor cycles/px | floor ns/px | floor ms/frame | question above ns/px | question above ms/frame |
|---|---|---|---|---|---|
| `64x64-opaque-blend` | 33.9 | 34.0 | 0.139 | 184 | 0.750 |
| `64x64-premul100-blend` | 35.3 | 35.5 | 0.145 | 208 | 0.850 |
| `64x64-premul25-blend` | 45.0 | 45.1 | 0.046 | 309 | 0.317 |
| `256x256-opaque-blend` | 33.6 | 33.7 | 2.211 | 182 | 12.0 |
| `256x256-premul100-blend` | 34.7 | 34.9 | 2.288 | 205 | 13.5 |
| `256x256-premul25-blend` | 43.9 | 44.0 | 0.722 | 305 | 4.982 |
| `64x64-opaque-blend.dtcm` | 33.9 | 34.0 | 0.139 | 127 | 0.517 |
| `64x64-premul100-blend.dtcm` | 35.3 | 35.5 | 0.145 | 132 | 0.539 |
| `64x64-premul25-blend.dtcm` | 45.0 | 45.1 | 0.046 | 177 | 0.181 |
| `64x64-opaque-blend.ocram` | 33.9 | 34.0 | 0.139 | 158 | 0.645 |
| `64x64-premul100-blend.ocram` | 35.3 | 35.5 | 0.145 | 174 | 0.710 |
| `64x64-premul25-blend.ocram` | 45.0 | 45.2 | 0.046 | 250 | 0.255 |
| `256x256-opaque-blend.ocram` | 33.6 | 33.7 | 2.211 | 157 | 10.3 |
| `256x256-premul100-blend.ocram` | 34.7 | 34.9 | 2.288 | 171 | 11.2 |
| `256x256-premul25-blend.ocram` | 43.9 | 44.0 | 0.722 | 245 | 4.004 |

**1920x1080 build**

| case | floor cycles/px | floor ns/px | floor ms/frame | question above ns/px | question above ms/frame |
|---|---|---|---|---|---|
| `1920x120-opaque-blend` | 33.5 | 33.6 | 7.752 | 182 | 41.8 |
| `1920x120-premul100-blend` | 34.6 | 34.7 | 8.008 | 205 | 47.1 |
| `1920x120-premul25-blend` | 43.6 | 43.8 | 2.523 | 303 | 17.5 |
| `1920x1080-opaque-blend` | 33.5 | 33.6 | 69.7 | 182 | 376.1 |
| `1920x1080-premul100-blend` | 34.6 | 34.7 | 72.0 | 205 | 423.8 |
| `1920x1080-premul25-blend` | 43.6 | 43.8 | 22.7 | 303 | 157.1 |
| `960x540-opaque-blend` | 33.5 | 33.6 | 17.4 | 182 | 94.1 |
| `960x540-premul100-blend` | 34.6 | 34.7 | 18.0 | 205 | 106.0 |
| `960x540-premul25-blend` | 43.6 | 43.8 | 5.683 | 304 | 39.3 |

**720x1280 build**

| case | floor cycles/px | floor ns/px | floor ms/frame | question above ns/px | question above ms/frame |
|---|---|---|---|---|---|
| `1920x120-opaque-blend` | 33.5 | 33.6 | 2.909 | 182 | 15.7 |
| `1920x120-premul100-blend` | 34.6 | 34.8 | 3.006 | 205 | 17.7 |
| `1920x120-premul25-blend` | 43.7 | 43.8 | 0.947 | 304 | 6.550 |
| `720x1280-opaque-blend` | 33.5 | 33.6 | 31.0 | 182 | 167.3 |
| `720x1280-premul100-blend` | 34.6 | 34.7 | 32.0 | 205 | 188.5 |
| `720x1280-premul25-blend` | 43.7 | 43.8 | 10.1 | 304 | 69.9 |
| `360x640-opaque-blend` | 33.5 | 33.7 | 7.766 | 182 | 41.9 |
| `360x640-premul100-blend` | 34.7 | 34.8 | 8.038 | 205 | 47.3 |
| `360x640-premul25-blend` | 43.9 | 44.0 | 2.538 | 304 | 17.6 |

## 7. Bounds, `path=blend+sync`

The clean loop in the image (`arch_dcache_flush_range`) is 5 instructions per
32-byte line, one of them a branch:

```asm
str.w r0, [r1, #616] ; adds r0, #32 ; subs r2, r3, r0 ; cmp r2, #0 ; bgt.n <loop>
```

With *N* lines in the range, *calls* as in the bench, and *D* = min(*N*, 1024)
lines that can still be dirty
([`rt1170-blend-cache-clean-source.md`](rt1170-blend-cache-clean-source.md),
section 3):

```
floor          = blend floor + N * (5 - 1) / 2 cycles
question above = blend figure + D * line transfer + (20 N + 200 calls) cycles
```

The 20 cycles per line and 200 per call (barriers included) are assumptions. The
floor assumes the write-back costs nothing.

**both builds**

| case | N | calls | floor cycles/px | floor ns/px | floor ms/frame | question above ns/px | question above ms/frame |
|---|---|---|---|---|---|---|---|
| `64x64-opaque-blend+sync` | 512 | 64 | 34.2 | 34.3 | 0.140 | 208 | 0.851 |
| `64x64-premul100-blend+sync` | 512 | 64 | 35.6 | 35.7 | 0.146 | 232 | 0.950 |
| `64x64-premul25-blend+sync` | 128 | 16 | 45.2 | 45.4 | 0.046 | 334 | 0.342 |
| `256x256-opaque-blend+sync` | 8192 | 256 | 33.8 | 33.9 | 2.227 | 188 | 12.3 |
| `256x256-premul100-blend+sync` | 8192 | 256 | 35.0 | 35.1 | 2.304 | 211 | 13.9 |
| `256x256-premul25-blend+sync` | 2048 | 64 | 44.1 | 44.3 | 0.726 | 317 | 5.191 |
| `64x64-opaque-blend+sync.ocram` | 512 | 1 | 34.2 | 34.3 | 0.140 | 171 | 0.699 |
| `64x64-premul100-blend+sync.ocram` | 512 | 1 | 35.6 | 35.7 | 0.146 | 187 | 0.763 |
| `64x64-premul25-blend+sync.ocram` | 128 | 1 | 45.2 | 45.4 | 0.046 | 263 | 0.269 |
| `256x256-opaque-blend+sync.ocram` | 8192 | 1 | 33.8 | 33.9 | 2.227 | 160 | 10.5 |
| `256x256-premul100-blend+sync.ocram` | 8192 | 1 | 35.0 | 35.1 | 2.304 | 175 | 11.5 |
| `256x256-premul25-blend+sync.ocram` | 2048 | 1 | 44.1 | 44.3 | 0.726 | 253 | 4.131 |

**1920x1080 build**

| case | N | calls | floor cycles/px | floor ns/px | floor ms/frame | question above ns/px | question above ms/frame |
|---|---|---|---|---|---|---|---|
| `1920x120-opaque-blend+sync` | 28800 | 1 | 33.7 | 33.9 | 7.810 | 185 | 42.6 |
| `1920x120-premul100-blend+sync` | 28800 | 1 | 34.8 | 35.0 | 8.066 | 208 | 47.9 |
| `1920x120-premul25-blend+sync` | 7200 | 1 | 43.8 | 44.0 | 2.538 | 309 | 17.8 |
| `1920x1080-opaque-blend+sync` | 259200 | 1 | 33.7 | 33.8 | 70.2 | 184 | 381.5 |
| `1920x1080-premul100-blend+sync` | 259200 | 1 | 34.8 | 35.0 | 72.5 | 207 | 429.2 |
| `1920x1080-premul25-blend+sync` | 64800 | 1 | 43.8 | 44.0 | 22.8 | 306 | 158.5 |
| `960x540-opaque-blend+sync` | 64800 | 540 | 33.7 | 33.9 | 17.5 | 185 | 95.7 |
| `960x540-premul100-blend+sync` | 64800 | 540 | 34.8 | 35.0 | 18.1 | 208 | 107.6 |
| `960x540-premul25-blend+sync` | 16200 | 135 | 43.9 | 44.1 | 5.715 | 307 | 39.8 |

**720x1280 build**

| case | N | calls | floor cycles/px | floor ns/px | floor ms/frame | question above ns/px | question above ms/frame |
|---|---|---|---|---|---|---|---|
| `1920x120-opaque-blend+sync` | 10800 | 1 | 33.7 | 33.9 | 2.931 | 186 | 16.1 |
| `1920x120-premul100-blend+sync` | 10800 | 1 | 34.9 | 35.0 | 3.028 | 209 | 18.1 |
| `1920x120-premul25-blend+sync` | 2700 | 1 | 43.9 | 44.1 | 0.953 | 313 | 6.759 |
| `720x1280-opaque-blend+sync` | 115200 | 1 | 33.7 | 33.9 | 31.2 | 185 | 169.7 |
| `720x1280-premul100-blend+sync` | 115200 | 1 | 34.9 | 35.0 | 32.3 | 208 | 191.0 |
| `720x1280-premul25-blend+sync` | 28800 | 1 | 43.9 | 44.1 | 10.1 | 307 | 70.6 |
| `360x640-opaque-blend+sync` | 29440 | 640 | 33.8 | 33.9 | 7.826 | 186 | 42.8 |
| `360x640-premul100-blend+sync` | 29440 | 640 | 35.0 | 35.1 | 8.097 | 209 | 48.1 |
| `360x640-premul25-blend+sync` | 7360 | 160 | 44.1 | 44.3 | 2.553 | 310 | 17.9 |

## 8. Against the panel's frame period

[`rt1170-rk055-frame-period-source.md`](rt1170-rk055-frame-period-source.md)
gives 16.035 ms or 17.041 ms, depending on the pixel clock. The longer one is
used here. A floor above the period shows that a case cannot fit. A floor below
it shows nothing.

| case, 720x1280 build | floor, ms | floor `blend+sync`, ms | of 17.041 ms | what the floor shows |
|---|---|---|---|---|
| `720x1280-opaque-blend` | 31.0 | 31.2 | 1.8 periods | cannot fit |
| `720x1280-premul100-blend` | 32.0 | 32.3 | 1.8 periods | cannot fit |
| `720x1280-premul25-blend` | 10.1 | 10.1 | 0.59 | undecided |
| `360x640-opaque-blend` (the A1-A6 overlay) | 7.766 | 7.826 | 0.45 | undecided |
| `360x640-premul100-blend` | 8.038 | 8.097 | 0.47 | undecided |
| `360x640-premul25-blend` | 2.538 | 2.553 | 0.14 | undecided |
| `1920x120-*-blend` (clipped to 720x120) | 0.947 to 3.006 | 0.953 to 3.028 | up to 0.17 | undecided |
| `64x64-*`, `256x256-*`, every memory | 0.046 to 2.288 | 0.046 to 2.304 | up to 0.13 | undecided |

The verdict is for the blend loop as linked today. The time available is less
than a period: the producer and the latch need some of it
([`precomposition-latch-budget.md`](precomposition-latch-budget.md)).

## 9. Using the bounds on a board run

| fault | expected effect | does this page catch it? |
|---|---|---|
| counter stopped during a sample | figure too low | yes, when it falls below the floor; the app also checks the counter |
| D-cache off | each of the 14 loads per pixel goes to memory. At 4 SDRAM clocks each (assumed: CAS latency 3 plus 1 transfer): 14 x 20.2 = 283 ns, before any computing | yes for `opaque` and `premul100`; for `premul25` in OCRAM the margin is too small. Read the `CACHE` line first |
| I-cache off | 224 bytes of code per pixel from 4-bit flash at 133 MHz (`xip/evkbmimxrt1170_flexspi_nor_config.c:29-30,47-49`): 224 / 66.5 MB/s = 3.4 us | yes |
| dual issue not effective | about 78 cycles plus stalls | **no**, it is inside the range |
| clock read as 996 MHz but really different | cycles stay about right, ns are wrong by the ratio | **no**. Use the host timestamps the bench README describes |

More checks that need no bound (all inferred):

- `opaque` and `premul100` of the same size should be close: their pixel loops
  have the same length, and the map adds only 3 to 4 instructions per pixel.
- The `.dtcm` figures are the nearest to pure core time.
- Large SDRAM sizes should agree per pixel. The instruction counts per pixel
  differ by less than 1 % from 256x256 up.

A figure inside the range is plausible, not confirmed.

## 10. Coverage and method

**Covered:** all 24 `path=blend` and 21 `path=blend+sync` cases of each output
build (`cases[]` and `main()` in `tests/board/rt1170_blend_bench/src/main.c`).
None is left out. DTCM has no `blend+sync` case in the bench, because it is not
cached. The case names at 64x64 and 256x256 are the same in both builds and so are
their instruction counts. `1920x120` is clipped to 720x120 in the 720x1280 build.

**Versions:** repository commit `28efcea556ca`, Zephyr v4.5.0 (`41d10b59730`),
Zephyr SDK 1.0.1, `rustc 1.100.1 (20ddd0171 2026-11-25)`, board revision B.

```sh
cd $ZEPHYR_WORKSPACE
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 -d <build>/b1920 <repo>/tests/board/rt1170_blend_bench
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 -d <build>/b720 <repo>/tests/board/rt1170_blend_bench -- -DCONFIG_BLEND_BENCH_OUTPUT_720X1280=y
arm-zephyr-eabi-objdump -d --no-show-raw-insn <build>/b1920/zephyr/zephyr.elf
```

The pixel loop is the function whose symbol ends in `5blend0B3_`; the scan is
`rebuild_all`. `blend`, the pixel loop and `rebuild_all` are byte-for-byte the
same listing in both images.

**Counting:** a script (not committed) loaded the flash segments of `zephyr.elf`
into an instruction emulator (unicorn 2.1.4, capstone 5.0.9), called `ce_blend`
with the bench's sizes, positions, pixels and parameters, and added up the
instructions of every executed block. A predicated instruction counts even when its
condition is false.

- The return value equalled the covered count in every run.
- SDRAM cases higher than 128 rows were run at two smaller heights and
  extended linearly. For 256x256 and 360x640 the full run was made as well and
  matched exactly.
- The per-pixel loop count was also done by hand from the listing (section 2).
- The emulator has no timing. It says nothing about cycles.

## 11. What tightly coupled memory should change (`rt1170_tcm_bench`)

Written 2026-12-31, **before any board run** of
[`tests/board/rt1170_tcm_bench`](../tests/board/rt1170_tcm_bench/README.md).
Nothing here is measured. **It is never M1 to M3 evidence and not the choice of
the M3-06 third target**, which stays with the owner. Sections 1 to 10 are
unchanged and are about `rt1170_blend_bench` only.

Tags: **[S]** read from source, that is from the app, the linked image, the Arm
manual of section 4 or a cited page. **[I]** inferred: counted, calculated or
assumed. Every time in this section is **[I]**.

### 11.1 The expectations

One frame is one pass over the 360x640 overlay. A bound is a difference of two
`ns_median` values, in ms per frame.

| comparison (README, "What each comparison answers") | kind | expected direction | bounds |
|---|---|---|---|
| **Stack:** `stack-sdram` minus `stack-dtcm` | both | zero or above: DTCM is not slower | refill part only: at most 0.54 (`opaque`) or 0.77 (`premul100`) with `src-sdram`, 1.32 or 1.53 with `src-dtcm-copy16`. Load latency: no bound |
| **Overlay:** `src-dtcm-copy16` minus `src-sdram` | `opaque` | above zero: the copy does not pay | 0.13 to 2.25, without the SDRAM row effect (11.4) |
| **Overlay:** the same | `premul100` | probably below zero: the copy pays. The bounds do not prove it | -2.10 to 1.97, without the row effect |
| **Code:** `code-flash` minus `code-itcm` | both | about zero, either sign | none (11.5) |
| **All three:** `code-flash.stack-sdram.src-sdram` minus `code-itcm.stack-dtcm.src-dtcm-copy16` | `opaque` | none can be given: a gain of unknown size (stack) against a loss (copy) | none |
| **All three:** the same | `premul100` | probably above zero: all three together are faster | none |

One more prediction is firmer than the two overlay rows, because the parts
common to both kinds cancel: **the copy looks better for `premul100` than for
`opaque`**. Its difference is lower by 0.28 to 2.23 ms (11.4).

**Floors**, by the formula of section 4 with the counts of 11.2. The placement
of stack and code does not change them.

| `ce_blend` reads | `opaque`, ms | `premul100`, ms |
|---|---|---|
| `src-sdram` | 7.766 | 8.038 |
| `src-dtcm-copy16` | 7.899 | 8.173 |

A case below its floor is wrong, whatever its placement.

### 11.2 Counts behind the bounds

One timed pass, `code-flash`, both stacks alike. **[I]**: counted in an
emulator from the linked image, as in section 10. The emulator has no timing.

| kind | reads | I | B | T | L | M |
|---|---|---|---|---|---|---|
| `opaque` | `src-sdram` | 18009407 | 1615404 | 922259 | 3236567 | 2535684 |
| `opaque` | `src-dtcm-copy16` | 18340587 | 1679766 | 925562 | 3303130 | 2537160 |
| `premul100` | `src-sdram` | 18718094 | 1767273 | 938911 | 3301884 | 2537607 |
| `premul100` | `src-dtcm-copy16` | 19057547 | 1832846 | 942682 | 3369890 | 2539200 |

The in-place rows are those of `360x640-*-blend` in section 3 plus about 70
instructions of the app. The ITCM image adds 1 to 80 instructions per pass (the
veneers); its pixel loop has the same instructions.

SDRAM lines of 32 bytes per pass, each counted once **[I]**:

| lines | `src-sdram` | `src-dtcm-copy16` | derivation |
|---|---|---|---|
| overlay, for the blend or the copy | 28800 | 28800 | 360 x 640 x 4 / 32 |
| overlay, for the map scan (`premul100` only) | 14720 | 0 | 23 runs x 640 rows |
| destination, read | 29440 | 29440 | 46 lines x 640 rows; a row starts 16 bytes into a line |
| destination, written back | up to 29440 | up to 29440 | the same lines, dirty |

- **The second read is half a read.** The map scan stops at the first pixel of
  a run whose alpha is not 0 **[S]** (`scan_run` in
  `crates/composition-blend/src/lib.rs`). In `premul100` that is always pixel 0,
  so the scan touches one of the two lines of each 16-pixel run. Section 5
  charges it with every line, which only makes that figure more pessimistic.
- **The scanned lines do not survive until the blend.** `ce_blend` finishes the
  map before it blends, and the overlay is 921600 bytes against a D-cache of
  32 KiB (assumed, as in
  [`rt1170-blend-cache-clean-source.md`](rt1170-blend-cache-clean-source.md)).
- **The destination is the same in all eight cases.** It stays in SDRAM, is
  write-allocated and is read before it is written, for `opaque` too. Its
  2 x 29440 line transfers take 2.38 ms at the peak rate and 8.92 ms at the
  assumed 151.5 ns per line. No placement removes them. They cancel in every
  difference, but they make every gain look smaller as a percentage.

### 11.3 Stack in SDRAM or DTCM

**Direction.** The pixel loop loads from the stack or structures on it 12 times
per pixel (section 2). An SDRAM stack is cached, so these are nearly always
D-cache hits. The core has the same "dual 32-bit load channels to TCM, data
cache" for both **[S]** (DDI 0489D 1.2.3). DTCM differs in one way that can be
counted: a line there cannot be evicted by the pixel stream.

**Bound of the refill part.** A stack line is refilled only after another fill
in its cache set evicted it, whatever the replacement policy. With 256 sets of 4
ways (assumed), the pixel lines cause at most 228 fills per set (`opaque`, and
`premul100` with the copy) or 288 (`premul100` in place). A pass touches 20
(`opaque`) or 23 stack lines. Summing the smaller of accesses and fills + 1
over them gives the most refills:

| kind | reads | refills, at most | with as many write-backs, 151.5 ns each | refills if the cache were LRU |
|---|---|---|---|---|
| `opaque` | `src-sdram` | 1781 | 0.54 ms | 27 |
| `opaque` | `src-dtcm-copy16` | 4348 | 1.32 ms | 241 |
| `premul100` | `src-sdram` | 2529 | 0.77 ms | 38 |
| `premul100` | `src-dtcm-copy16` | 5032 | 1.53 ms | 293 |

This assumes that each pixel line is filled once per use. With LRU the cost is
below 0.09 ms, about 1 % of the floor. The manual does not name the policy.

**No bound for the latency part.** The manual does not give the latency of a
D-cache hit or of a DTCM load. It also splits DTCM by word into D0TCM and D1TCM,
so two loads can compete for one half; how often is not known.

**What would contradict this:**

| result | what it would mean | check first |
|---|---|---|
| `stack-dtcm` slower by more than the spread of the samples | DTCM loads cost more than cache hits, or DTCM has wait states | the `CASE-CHECK` address `stack_at`; then the `dtcm` read of [`rt1170_mem_bench`](../tests/board/rt1170_mem_bench/README.md) |
| a gain above the refill bound | hits are slower than DTCM loads. The excess divided by 3.0 million stack loads per pass is the latency difference | the `CACHE` line: with the D-cache off, 12 loads x 20.2 ns (section 9) x 230400 = 56 ms |

### 11.4 Overlay read from SDRAM or copied to DTCM first

**The copy never saves an overlay read for `opaque`.** `ce_blend` reads each
overlay line once, and so does `memcpy`. For `premul100` it saves the 14720
lines of the map scan.

| term, per frame | least, ms | most, ms | derivation |
|---|---|---|---|
| copy and 39 more calls, `opaque` | +0.132 | +1.227 | differences of the counts in 11.2. Least: (331180 - 64362 - 3303) / 2 cycles. Most: 530144 cycles by the pessimistic formula, plus 691200 because `memcpy` moves 4 words per `ldmia` and `stmia` |
| the same, `premul100` | +0.135 | +1.239 | 135054 cycles; 542631 + 691200 cycles |
| waiting for whole lines | 0 | +1.019 | the blend works for at least 33.5 cycles per pixel while the rest of a line arrives; `memcpy` cannot. At most 7 more SDRAM clocks (35.4 ns) x 28800 lines |
| scan reads saved, `premul100` only | -2.231 | -0.297 | 14720 lines x 30 SDRAM clocks (151.5 ns, section 5) or x 4 clocks (20.2 ns, section 9), both assumptions |

- The 691200 cycles: per 16 bytes, 3 more loads at 3 cycles each and 3 more
  stores at 1 cycle, so 12 cycles x 57600.
- **The 39 extra calls are a small part.** `memcpy` accounts for 305280 of the
  331180 extra instructions of `opaque`; the calls and the row loop for 25900.
- **`premul100` against `opaque`:** the copy and the line wait cancel up to
  0.013 ms, which leaves the saved scan reads: 0.28 to 2.23 ms.
- **Break-even for `premul100`:** the copy pays when a scan miss stalls the core
  for longer than the copy cost divided by 14720 lines: 9.2 ns at the least
  cost, 154 ns at the most. "Probably" in 11.1 rests on the 151.5 ns assumed in
  section 5, near the top of that range.

**Not bounded: SDRAM row changes.** In place, overlay reads alternate with
destination reads and write-backs; the copy reads 16 overlay rows in one run,
which may open fewer SDRAM rows. The bank mapping and the reordering in the SDRAM
controller are not in the sources read here, so no figure is given. The effect
favours the copy in both kinds.

**What would contradict this:**

| result | what it would mean | check first |
|---|---|---|
| `opaque` faster with the copy, by more than the spread | reading the overlay in place costs more than reading it in a run: the row effect | the same case with other `CONFIG_TCM_BENCH_BAND_ROWS`; then the `sdram` read and copy of `rt1170_mem_bench` |
| `opaque` slower by more than 2.25 ms | `memcpy` or the line wait is dearer than assumed | the `placement` line: which memory `memcpy` runs from; then the I-cache in the `CACHE` line |
| `premul100` slower with the copy | the break-even stall is not reached. This contradicts the assumed 151.5 ns, not the counts | the SDRAM read cost per line in `rt1170_mem_bench`, against the break-even |
| the copy no better for `premul100` than for `opaque` | the scan reads cost nothing, or do not happen | `CASE-MEM`: `blend_reads` and `ce_blend_calls`; then the scan loop in the image |

### 11.5 Code in flash or ITCM

**Direction.** The untimed warm-up pass fills the I-cache. A pass touches 62 to
105 code lines (at most 3360 bytes). In the default image they lie between
0x300023b8 and 0x300094f4, and no two of them share a set if the I-cache is
32 KiB with 2 ways (assumed). The timed passes should then not read flash at
all. ITCM and the instruction fetch are both 64 bits wide **[S]** (DDI 0489D
1.2.2, 1.3.6), so ITCM offers nothing that a warm cache lacks.

**No bound can be justified**, for two reasons:

- **Alignment.** The pixel loop starts at 0x30008ea2 in the flash image and at
  0x4b0 in the ITCM image, 2 and 0 bytes into a 64-bit fetch. The loop takes two
  branches per pixel. What a differently aligned target costs is not in
  the manual. It could favour either image.
- **`memcpy` and `memset` stay in flash** in both images, but at other
  addresses. This touches the copy cases and the map clear.

For scale only: reading 3360 bytes once per pass at 66.5 MB/s (section 9) would
take 51 us before any latency, under 0.7 % of the floor. A cold cache at each
pass would therefore hardly show in this app either.

**What would contradict this:**

| result | what it would mean | check first |
|---|---|---|
| `code-itcm` clearly faster, by a similar time per pixel in all eight cases | fetch alignment, or an I-cache that is off or misses | `icache=` in the `CACHE` line. With it off, section 9 expects about 3.4 us per pixel, which cannot be overlooked. Then compare the loop addresses |
| `code-itcm` faster in some cases only | code lines evicting each other | the addresses in the `placement` line and the I-cache geometry in `CCSIDR`, which the app does not print |
| `code-itcm` clearly slower | alignment, or ITCM wait states | the loop addresses, then the ITCM setup of the chip |

### 11.6 All three together

- **The figure is the sum of three single steps**, exactly: stack
  (`code-flash`, `src-sdram`), then overlay (`code-flash`, `stack-dtcm`), then
  code (`stack-dtcm`, `src-dtcm-copy16`). It adds no evidence of its own.
- `opaque`: the stack step is a gain without an upper bound and the overlay step
  a loss, so the sign is open. If the total is a gain, the best `opaque` case
  should still be a `src-sdram` one.
- `premul100`: no step is expected to lose, so the total should be a gain. The
  overlay step is only "probably" a gain, and so is this.
- **What would contradict this:** `src-dtcm-copy16` being the fastest `opaque`
  case, or `premul100` losing in total. Look at the step that has the
  unexpected sign and use its table above. If the total is not the sum of the
  steps, figures from different logs or builds were mixed.

### 11.7 Before comparing

- **Use differences larger than the spread.** Compare `ns_min`, `ns_median` and
  `ns_max` of both cases first. A difference inside their range decides nothing.
- **A link to the plain bench:** `360x640-opaque-blend.code-flash.stack-sdram.src-sdram`
  has the placement of `360x640-opaque-blend` in the 720x1280 build of
  `rt1170_blend_bench`, and nearly the same instruction count. The same holds for
  `premul100`. If these figures differ by more than the spread, find out why
  before reading any comparison. The code and stack addresses differ between
  the two images.

**Method:** repository commit `e427ef16d3db`, board revision B, the toolchain of
section 10. Both images (`code-flash`, `code-itcm`) were built with the commands
of the app's README. `run_job` was run once per case in the emulator with the
app's buffers and pixels; every run covered 230400 pixels. The LRU column of
11.3 comes from replaying the SDRAM accesses through a model of 256 sets and 4
ways. The stack pointer started near the top of the app's stack; a real thread
starts a few words away, which can shift the stack counts slightly. The scripts
are not committed.
