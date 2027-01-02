# RT1170: how much the panel's scanout should slow a blend in SDRAM, read from source

Host-only page, 2027-01-02. **Nothing here is measured**; no board was used.

**Portability and timing evidence only.** This page never counts toward M1 to M3
and does not choose the M3-06 third target; that choice stays with the owner.

The blend budget ([`precomposition-latch-budget.md`](precomposition-latch-budget.md))
needs the time of a blend *while the panel is being refreshed*. On the i.MX
RT1170 the eLCDIF reads the frame from the same SDRAM the blend works in.

Tags: **[S]** read from source (file and line given). **[I]** inferred:
calculated or assumed.

## 1. Short answer

All **[I]**, for a 720x1280 XRGB8888 frame on screen, the format the eLCDIF
needs to show a blended buffer (section 4).

| question | answer |
|---|---|
| Share of the SDRAM's peak rate that scanout takes | 29.0 % at a frame period of 16.035 ms, 27.3 % at 17.041 ms |
| Least slowdown that can be promised | none. The blend may hide all of it |
| Likely size, if the blend is as slow as the pessimistic estimate and scanout uses the bus perfectly | 12 to 18 % longer |
| The same, if scanout reads 128-byte bursts at the overhead assumed for the CPU | 27 to 42 % longer |
| Proven maximum | none. It depends on burst length and arbitration, which are not in the sources read |
| Does it change which cases can fit a frame? | no. The two cases that cannot fit still cannot, the others stay undecided |

Only a board run settles it. [`rt1170_scanout_bench`](../tests/board/rt1170_scanout_bench/README.md)
is written for that and has not been run.

## 2. What was read

| short name | file |
|---|---|
| **E** | `drivers/display/display_mcux_elcdif.c` |
| **V** | `drivers/display/display_mcux_lcdifv2.c` |
| **P** | `boards/shields/rk055hdmipi4ma0/rk055hdmipi4ma0.overlay` |
| **X** | `boards/nxp/mimxrt1170_evk/xmcd/xmcd.c` |
| **C** | `soc/nxp/imxrt/imxrt11xx/soc.c` |
| **K** | `soc/nxp/imxrt/imxrt11xx/Kconfig` |
| **DCD** | `boards/nxp/mimxrt1170_evk/dcd/dcd.c` |
| **HE** | `drivers/elcdif/fsl_elcdif.c`, and `.h` where said |
| **HS** | `drivers/semc/fsl_semc.c` |
| **HC** | `devices/RT/RT1170/MIMXRT1176/drivers/fsl_clock.h` |
| **HN** | `devices/RT/RT1170/MIMXRT1176/drivers/nic301/fsl_nic301.h` |
| **RL**, **RS** | `devices/RT/RT1170/periph/PERI_LCDIF.h`, `PERI_SEMC.h` |

The first seven are in `$ZEPHYR_WORKSPACE/zephyr` (v4.5.0, `41d10b59730`). The
others are in `modules/hal/nxp/mcux/mcux-sdk-ng/` of the same workspace
(hal_nxp `a8b437ef366f`). The apps are those of this repository at `0b6f9392`.
The chip's reference manual was not read.

## 3. Which RT1170 apps time a blend during scanout

**One: `rt1170_scanout_bench`.** All rows **[S]**, from each app's `prj.conf`,
`CMakeLists.txt` and `src/main.c`.

| app | `CONFIG_DISPLAY` | blend | scanout during the blend | blend timed |
|---|---|---|---|---|
| [`rt1170_scanout_bench`](../tests/board/rt1170_scanout_bench/README.md) | yes | `ce_blend`: 720x1280 and 64x64 in SDRAM, 64x64 in DTCM | off and on, in alternating blocks (`run_block`, `start_scanout`, `stop_scanout`) | **yes, both ways** |
| [`rt1170_event_delay`](../tests/board/rt1170_event_delay/README.md) | yes | `blend_once`, 360x640 in SDRAM, case `woken-blend` | on | no. It is background load; only the number of blends is printed (`rounds=`) |
| `rt1170_blend_bench`, `rt1170_tcm_bench`, `rt1170_sync_bench`, `rt1170_frame_bench` | no | `ce_blend` | none: no display driver is built | yes, without scanout |
| `rt1170_blend_check` | no | `ce_blend` | none | no |
| `rt1170_engine_bench` | no | callback `be_blend`, not the crate's blend | none | no |
| `rt1170_mem_bench`, `rt1170_producer_bench` | no | none | none | no |
| `rt1170_vsync_probe`, `rt1170_latch_probe`, `rt1170_elcdif_underflow_probe`, `rt1170_lcdifv2_latch_probe` | yes | none | on | no |

So every blend figure from the other benches will be one **without** scanout.
The `mps2_an500_*` builds run in an emulator without this SDRAM or a real
display controller, so they cannot show the effect **[I]**.

## 4. What scanout reads

**Inputs**

| input | value | source |
|---|---|---|
| visible frame | 720 x 1280 | P:36-37 **[S]** |
| line and frame with porches | 762 clocks, 1312 lines, so 999 744 clocks per frame | P:41-46 **[S]**, sums **[I]** ([frame period page](rt1170-rk055-frame-period-source.md) §4) |
| pixel clock (a), devicetree | 62 346 240 Hz | P:56 **[S]** |
| pixel clock (b), root divider 9 | 528 MHz / 9 = 58 666 667 Hz | C:593-603, HC:104-108 **[S]**, division **[I]** |
| frame period (a), (b) | 16.035 ms, 17.041 ms | the same page §4 **[I]**; which one the board runs is not known |
| formats, eLCDIF (default controller) | RGB565, RGB888, XRGB8888 | E:34-35 **[S]** |
| formats, LCDIFv2 | RGB565, RGB888, ARGB8888 | V:33-34 **[S]** |
| format set by the shield | RGB565 | P:59 **[S]** |
| bytes per pixel | 2, 3, 4 | E:297-299 computes them from the format's bit count **[S]** |

The eLCDIF has one buffer address for the frame (E:227) **[S]**, so each visible
pixel is taken to be read once per frame and nothing during the porches **[I]**.

**Rates**, all **[I]**:

```
bytes per frame = 720 * 1280 * bytes per pixel
average rate    = bytes per frame / frame period
rate in a line  = 720 * bytes per pixel / (762 / pixel clock)
```

Example, XRGB8888 at (a): 3 686 400 B / 16.0354 ms = 229.9 MB/s, and
2880 B / 12.222 us = 235.6 MB/s. MB is 10^6 bytes.

| format | bytes per frame | average (a) | average (b) | in a line (a) | in a line (b) |
|---|---|---|---|---|---|
| RGB565 | 1 843 200 | 114.9 MB/s | 108.2 MB/s | 117.8 MB/s | 110.9 MB/s |
| RGB888 | 2 764 800 | 172.4 MB/s | 162.2 MB/s | 176.7 MB/s | 166.3 MB/s |
| XRGB8888, ARGB8888 | 3 686 400 | 229.9 MB/s | 216.3 MB/s | 235.6 MB/s | 221.7 MB/s |

- For a blend longer than a frame, the average counts. A shorter one can lie
  wholly inside the visible lines, where the rate is 2.5 % higher (1312 / 1280),
  or start in the vertical blanking (32 lines: 0.391 ms or 0.416 ms), where
  little or nothing is read.
- **Use the XRGB8888 row for an in-place blend.** `ce_blend` writes only
  XRGB8888 or ARGB8888 (`dst_format` in `composition_engine.h`) **[S]**. So a
  blended buffer that goes on screen has 4 bytes per pixel. The shield's RGB565
  would need a conversion.

## 5. What the SDRAM can deliver

| input | value | source |
|---|---|---|
| SDRAM clock | 198 MHz | X:24-27, in the boot header's XMCD block: the value's comment **[S]** |
| bus width | 32 bits | X:30-31 **[S]** |
| transfers per clock | 1 | the part is a W9825G6KH-5I (`mimxrt1170_evk_mimxrt1176_cm7.dts:37-41`) **[S]**; that it is single data rate is **[I]** |

```
peak = 198 MHz * 4 bytes * 1 = 792 MB/s                [I]
```

This is the peak of [`rt1170-blend-expectation.md`](rt1170-blend-expectation.md) §5.
No access pattern reaches it: refresh and row changes take time too.

**Is it still 198 MHz when the app runs?** Probably, not proven:

- The boot ROM sets the clock from the XMCD. Which clock root it uses is not in
  the sources read.
- `clock_init` never sets the SEMC clock root **[S]** (no `kCLOCK_Root_Semc` in
  C), but it does set up PLL2 and its PFDs again (C:264-276) **[S]**.
- PLL2 PFD1 is a possible input of that root (HC:934) and has divider 16
  (K:75-77) **[S]**. 528 MHz x 18 / 16 = 594 MHz, and 594 / 3 = 198 MHz **[I]**.
  That fits the XMCD, but does not show that the ROM uses it.
- The board's DCD file sets another clock: root 4 to `0x703` (DCD:29-32) **[S]**.
  Read as PLL3 PFD0 / 4 that is 480 x 18 / 13 / 4 = 166 MHz, 665 MB/s **[I]**. The
  board's `CMakeLists.txt` does not compile that file **[S]**; the XMCD is the
  default ([memory page](rt1170-cm7-memory-source.md) §5).

**Scanout's share of 792 MB/s** = average rate / 792, all **[I]**:

| format | (a) 16.035 ms | (b) 17.041 ms | (a) if the SDRAM ran at 166 MHz |
|---|---|---|---|
| RGB565 | 14.5 % | 13.7 % | 17.3 % |
| RGB888 | 21.8 % | 20.5 % | 25.9 % |
| XRGB8888 | 29.0 % | 27.3 % | 34.6 % |

**The time scanout occupies the bus is larger than this share.** Every burst also
costs row opening and controller time. The expectation page assumes 30 clocks for
a 32-byte line, of which 8 carry data, so 22 are overhead. With the same 22
clocks per scanout burst, all **[I]**:

```
occupied share = rate / burst bytes * (22 + burst bytes / 4) / 198 MHz
```

| burst length, assumed | XRGB8888 (a) | XRGB8888 (b) |
|---|---|---|
| perfect use of the bus | 29.0 % | 27.3 % |
| 128 bytes | 49.0 % | 46.1 % |
| 64 bytes | 68.9 % | 64.9 % |
| 32 bytes | 109 % | 102 % |

Above 100 % scanout could not run at all. Either the eLCDIF reads longer bursts,
or 22 clocks is too pessimistic for it. The sources do not say which.

## 6. How much longer a blend could take

Cases: the in-place SDRAM cases of the blend bench's 720x1280 build, `path=blend`.
Everything in this section is **[I]**. Inputs: instruction counts, line transfers
and formulas of [`rt1170-blend-expectation.md`](rt1170-blend-expectation.md) §3 to
§6; buffers in cached SDRAM from
[`rt1170-cm7-memory-source.md`](rt1170-cm7-memory-source.md) §1 and §3.
*u* is the share of time scanout occupies the bus.

### 6.1 The least: nothing

A floor is the larger of the core's time and the bus's time. Scanout leaves the
bus 792 - 229.9 = 562.1 MB/s at (a), 575.7 MB/s at (b).

| kind | SDRAM bytes per covered pixel | bus time without scanout | with scanout (a) | with scanout (b) | core floor |
|---|---|---|---|---|---|
| `opaque` | 12 | 15.2 ns | 21.3 ns | 20.8 ns | 33.6 ns |
| `premul100` | 14 | 17.7 ns | 24.9 ns | 24.3 ns | 34.7 ns |
| `premul25` | 26 | 32.8 ns | 46.3 ns | 45.2 ns | 43.8 ns |

- **Bytes:** 4 for the source, 8 to read and write back the destination, and the
  map scan: 2 in `premul100` (it touches one of two lines per 16-pixel run), 14
  in `premul25` (that, plus three transparent pixels read in full per covered
  one). Section 5 of the expectation page charges whole words for the covered
  part, 16 and 28 bytes, and so gets 20.2 and 35.4 ns.
- **`opaque` and `premul100`:** the floors do not move. The core could still hide
  all of the scanout.
- **`720x1280-premul25`:** the bus becomes the limit. The floor rises from 10.1 ms
  to 10.4 ms at (a), 10.2 ms at (b). This allows for one vertical blanking in the
  blend and for 64 KiB that the D-cache may save at its start and end. It leaves
  out the eLCDIF's own FIFO.
- **`360x640-premul25`:** no rise can be promised. Its floor is 2.5 ms, and the
  blanking and the cache cover the small difference.

A higher floor is not a predicted slowdown: the time without scanout may already
be far above it.

### 6.2 An estimate: scanout spread evenly

Take the pessimistic time of the expectation page, core time plus memory time.
The core time does not change. While the core waits for memory, scanout gets its
share first:

```
extra = memory time * u / (1 - u)
```

Example, `720x1280-opaque` at (a): 52.4 ms * 0.2903 / 0.7097 = 21.4 ms.

| case | core + memory = total without scanout, ms | extra, perfect bus use, (a) / (b) | extra, 128-byte bursts, (a) / (b) |
|---|---|---|---|
| `720x1280-opaque` | 114.9 + 52.4 = 167.2 | 21.4 / 19.7 ms (13 / 12 %) | 50.3 / 44.8 ms (30 / 27 %) |
| `720x1280-premul100` | 118.7 + 69.8 = 188.5 | 28.5 / 26.2 ms (15 / 14 %) | 67.0 / 59.7 ms (36 / 32 %) |
| `720x1280-premul25` | 39.3 + 30.5 = 69.9 | 12.5 / 11.5 ms (18 / 16 %) | 29.3 / 26.1 ms (42 / 37 %) |
| `360x640-opaque` | 28.7 + 13.1 = 41.8 | 5.4 / 4.9 ms (13 / 12 %) | 12.6 / 11.2 ms (30 / 27 %) |
| `360x640-premul100` | 29.7 + 17.5 = 47.2 | 7.1 / 6.6 ms (15 / 14 %) | 16.8 / 14.9 ms (36 / 32 %) |
| `360x640-premul25` | 9.9 + 7.6 = 17.5 | 3.1 / 2.9 ms (18 / 16 %) | 7.3 / 6.5 ms (42 / 37 %) |

The totals are the "question above" figures of the expectation page, which rounds
them up. These are not maxima. A faster blend loses fewer milliseconds if it waits less for
memory. The percentage depends on how much of the blend is waiting, so a blend
with a fast core part can lose a larger percentage.

### 6.3 A limit for a given *u*

Worst case: every scanout burst falls where the blend is waiting for the bus.
Then, for a blend that takes *T* alone:

```
T with scanout <= T / (1 - u)
```

| XRGB8888 | factor, perfect bus use | 128-byte bursts | 64-byte bursts |
|---|---|---|---|
| (a) | 1.41 | 1.96 | 3.2 |
| (b) | 1.38 | 1.86 | 2.8 |

It holds only if the bus is never idle while a request waits, and scanout costs
the blend only the time it occupies the bus. Two effects are outside it: a CPU
line can get slower because scanout closed the SDRAM row it was using, and a blend
much shorter than a frame can meet a burst that fills the eLCDIF's FIFO. A blend
shorter than a frame can also see the in-line rate, 2.5 % higher.

**So the worst case is not a number here**, because *u* is not known.

### 6.4 What it means for the budget

- `720x1280-opaque` and `720x1280-premul100` already cannot fit in 17.041 ms
  (floors 31.0 and 32.0 ms).
- The other cases stay undecided: no floor reaches the period.
- Until there is a measurement, do not use a blend time without scanout as if it
  were one with scanout. At (a), a blend that takes 11.5 ms alone could take
  16.2 ms (11.5 x 1.41) with perfect bus use, which is over the 16.035 ms period,
  and more otherwise.

## 7. What cannot be predicted from these sources

| unknown | what was found |
|---|---|
| Who wins at the bus switch, the eLCDIF or the core | The HAL has read-QoS registers for both (`kNIC_REG_READ_QOS_LCDIF`, `kNIC_REG_READ_QOS_CM7`, HN:73, HN:84; `NIC_SetReadQos`, HN:181) **[S]**. No use of that header was found in Zephyr's `soc/nxp`, `drivers` or `boards/nxp` **[S]**. So the values from reset or the boot ROM stay **[I]**; they are not in the sources |
| How the SDRAM controller orders requests | Its queue weights are `BMCR0` and `BMCR1`: QoS, age, same row, read/write switch, bank rotation (RS:442-492) **[S]**. Zephyr has no SEMC driver, and the ROM's values are not in the sources. Two others are, neither used here: the HAL driver's typical values (HS:42-50, `SEMC_GetDefaultConfig`) and `0x81` for both registers (DCD:734-743) **[S]** |
| Burst length of the eLCDIF | `ELCDIF_RgbModeInit` sets only the number of outstanding requests, to `REQ_16` (HE:127, RL:1143-1150) **[S]**. It leaves `BURST_LEN_8` (RL:1137) as it is after reset. The value and the bus width are not in the sources |
| FIFO size and when it refills | not found |
| SDRAM timing and burst length | `SDRAMCR0` to `SDRAMCR3` are written by the ROM; the XMCD's short form does not contain them **[I]** |
| Row conflicts | depend on the addresses of the frame, source and destination, fixed when the app is linked |
| What gives way | If the core wins, the blend slows less and the panel can run short of data (TX FIFO underflow). A small slowdown with underflows is not a good result |

## 8. What a board run has to print

To settle the slowdown, in one run with one image:

| to print | why | in `rt1170_scanout_bench`? |
|---|---|---|
| The same blend with scanout off and on, in turns: min, median, max | the slowdown itself | yes: `SCANOUT-CASE`, `SCANOUT-DIFF` |
| Proof of the state in each block | an "off" block that still reads is worthless | yes: `state_ok`, `frame_done` in `SCANOUT-BLOCK` |
| Measured frame period, LCDIF root clock, scan format and bytes | the real scanout rate, and (a) or (b) | yes: `SCANOUT-FRAME`, `SCANOUT-CLOCK`, `SCANOUT-BENCH` |
| Underflows during the timed calls | whether the panel paid for the blend | yes: `underflow_calls` |
| A control without SDRAM buffers | shows that the SDRAM is the cause | yes: `64x64-premul.dtcm` |
| Buffer addresses | row conflicts | yes: `SCANOUT-MEM` and `scan_buf` |
| A second scan format | half the bytes should cost roughly half | yes, as a second build: `CONFIG_SCANOUT_BENCH_SCAN_RGB565` |
| The A1-A6 overlay, 360x640, and a `premul25` case | the cases the budget leaves undecided | yes: `360x640-opaque`, `360x640-premul100`, `360x640-premul25` |
| SEMC root clock: `CLOCK_GetRootClockFreq(kCLOCK_Root_Semc)` (HC:805, HC:2188) | 198 MHz or not, and so the peak rate | yes: `semc_root_hz` in `SCANOUT-CLOCK` |
| `SEMC->BMCR0`, `BMCR1`, `SDRAMCR0` to `SDRAMCR3`; `LCDIF->CTRL2` | explains the figure and lets it be compared with another boot path | yes: `SCANOUT-BUS` |
| `NIC_GetReadQos` for LCDIF and CM7 | the same, for the bus switch | **no**: whether these registers can be read safely is not known |
| A plain SDRAM read loop, off and on | it only waits for memory, so it shows *u* better than a blend | yes: `720x1280-read`, one word of every cache line |

**Reading it.** From section 6.3, *u* is at least `1 - T_off / T_on`. All **[I]**:

- `T_on / T_off` up to 1.41 at (a), or 1.38 at (b), with XRGB8888 fits this page
  even with perfect bus use.
- A larger ratio means that scanout uses the bus less well than that, or closes
  rows the blend needs.
- A ratio near 1 without underflows means the core hides the scanout. The blend
  figures without scanout may then be used in the budget, for the cases and the
  format measured.

"Yes" means that the app prints it, not that a board has: the app has not been run.
The first five rows are enough for the slowdown at 720x1280.
