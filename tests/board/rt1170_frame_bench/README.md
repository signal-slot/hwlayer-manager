# One whole composed frame on the i.MX RT1170 Cortex-M7 (Zephyr)

A Zephyr v4.5.0 application for the Cortex-M7 of the i.MX RT1170 that times one
frame from the producer's redraw to the latch, with the DWT cycle counter.
[`docs/precomposition-latch-budget.md`](../../../docs/precomposition-latch-budget.md)
splits a composed frame into terms, and four apps time them apart:
[`rt1170_producer_bench`](../rt1170_producer_bench/README.md),
[`rt1170_engine_bench`](../rt1170_engine_bench/README.md),
[`rt1170_blend_bench`](../rt1170_blend_bench/README.md) and
[`rt1170_sync_bench`](../rt1170_sync_bench/README.md). This app runs the steps
in sequence, so that each finds the caches as the step before left them. It
shows whether the sum of the parts describes a real frame.

**Portability and timing evidence only.** It never counts toward M1 to M3, and
it does not choose the M3-06 third target (that stays the owner's decision).
The backend is fake: no display code, nothing is shown.

**Status: nothing has been measured yet.** Built for both board revisions, and
run under an emulator for its function only (2026-12-30, below).

## Build

Prerequisites as for [`rt1170_blend_bench`](../rt1170_blend_bench/README.md):
a Zephyr v4.5.0 workspace with `hal_nxp` and `cmsis_6`
(`scripts/prepare-zephyr.sh`), the Zephyr SDK with `arm-zephyr-eabi`, and Rust
with `thumbv7em-none-eabihf`. Both revisions, from the repository root:

```sh
sh scripts/build-rt1170-apps.sh --app rt1170_frame_bench
```

Or one at a time from the Zephyr workspace (`cd "$ZEPHYR_WORKSPACE"`), with
`<repo>` the repository root:

```sh
west build -p always -b mimxrt1170_evk@A/mimxrt1176/cm7 -d <build>/rt1170_frame_bench_A <repo>/tests/board/rt1170_frame_bench
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 -d <build>/rt1170_frame_bench_B <repo>/tests/board/rt1170_frame_bench
```

The build runs cargo for `libcomposition_engine.a` in the build directory; to
link one built beforehand add
`-- -DCOMPOSITION_ENGINE_LIB=/path/to/libcomposition_engine.a`.

| Option | Default | Meaning |
|---|---|---|
| `CONFIG_FRAME_BENCH_ITERATIONS` | 50 (20 to 1000) | Timed frames per case, after two untimed ones |
| `CONFIG_BOOT_DELAY` | 45000 | Milliseconds of uptime before the first line (`rt1170_blend_bench`, "Boot delay") |
| `CONFIG_MAIN_STACK_SIZE` | 24576 | See "Memory" |

Host build of 2026-12-30 (Zephyr v4.5.0, Zephyr SDK 1.0.1): both builds `ok`,
with no compiler warning in the app. Link report:

| Revision | FLASH | RAM (SDRAM) | DTCM |
|---|---|---|---|
| A | 122116 B of 16 MB | 8356096 B of 64 MB | 5128 B of 256 KB |
| B | 122304 B of 64 MB | 8356096 B of 64 MB | 5128 B of 256 KB |

## Cases

Ten cases: the five of this table in this order, then the same five again with
the producer's own cache clean. The output is 720x1280 (the EVK's RK055 panel)
with one plane, so an overlay has to be blended into the buffer below it.

| Case | Overlay (ARGB8888) | At | Blend |
|---|---|---|---|
| `360x640-opaque` | 360x640, the A1-A6 rule (w/2) x (h/2) | 180,320 | `CE_BLEND_OPAQUE` |
| `360x640-premul` | 360x640 | 180,320 | `CE_BLEND_PREMULTIPLIED`, alpha 0x80 in every pixel |
| `64x64-opaque` | 64x64 | 328,608 | `CE_BLEND_OPAQUE` |
| `64x64-premul` | 64x64 | 328,608 | `CE_BLEND_PREMULTIPLIED`, alpha 0x80 in every pixel |
| `no-overlay` | none: one layer, nothing to blend | | |
| `<each name above>+draw_clean` | the same | the same | the same; the producer also cleans all of D (step 3 below) |

As in the other benches, a premultiplied blend rebuilds the coverage map inside
`ce_blend`, and an opaque one uses no map.

### One frame

1. `ce_begin_write` of D, the 720x1280 XRGB8888 destination. There are two,
   used in turn: the other one is "on screen".
2. The producer redraws all of D: the `gradient` loop of
   `rt1170_producer_bench`, also at `-O2`. The compiler specialises it for this
   size; the inner loop has the same seven instructions per pixel (disassembly
   of both revision B builds, 2026-12-30).
3. Only in the `+draw_clean` cases: the producer cleans the whole of D from the
   D-cache, with one `sys_cache_data_flush_range` over its 3686400 bytes, as
   `draw+clean` of `rt1170_producer_bench`. A return value other than 0 fails
   the case.
4. `ce_finish_write`.
5. `ce_present_multi`. The engine plans the frame and calls the app's blender,
   which runs `ce_blend` and then **cleans the written ranges from the D-cache,
   before it returns** to the engine: inside the blend step, as the budget page
   requires (§1, step 6). Then the engine calls the fake backend's commit, which
   accepts.
6. The app hands the fake backend the latch and calls `ce_poll_event` until it
   returns 0. That takes the latch, the overlay's release and the release of the
   earlier D, after which the next frame can start.

The overlay is drawn once per case, before the timing: its producer is idle, and
the engine gives the buffer back after each blend.

## What is timed

`FRAME-CASE` is the whole frame, steps 1 to 6. The spans use the same `CYCCNT`
readings, so in every iteration they add up to the frame exactly, `rest`
included; the app checks this. Their medians need not add up.

| Span | From | To | Budget term |
|---|---|---|---|
| `draw` | after `ce_begin_write` | the last pixel's store of the redraw | `p` |
| `draw_clean` | the last pixel's store of the redraw | return of the producer's `sys_cache_data_flush_range` over all of D. Only in the `+draw_clean` cases | none of its own; it adds to `p` |
| `before_blend` | before `ce_finish_write`, after the producer's clean if there is one | entry of the blender callback: `ce_finish_write`, planning and checks | `e` |
| `blend` | entry of the blender callback | return of `ce_blend`, with the callback's look-up of the surfaces | `t_blend` |
| `clean` | return of `ce_blend` | the end of the clean: `ce_blend_touched_ranges`, then one `sys_cache_data_flush_range` per range, rounded out to 32-byte lines (`ranges-total` of `rt1170_sync_bench`) | `m_post` |
| `after_blend` | the end of the clean | return of `ce_present_multi`: the overlay's release, the fake commit and the engine's bookkeeping after it | `c`, without a real backend |
| `rest` | the stated remainder | `ce_begin_write`, plus everything after `ce_present_multi`: feeding the latch and all polls | none (the polls are the engine's part of `d`) |

`no-overlay` never enters the blender, so it cannot be split there. It has three
spans: `draw`, `engine` (`ce_finish_write` and all of `ce_present_multi`) and
`rest`. It has no `blend` and **no `clean`**. `no-overlay+draw_clean` has
`draw_clean` as well.

**To get the price of the producer's clean, compare the `FRAME-CASE` lines of a
case and its `+draw_clean` twin**, not `draw_clean` alone. Without the clean, D's
dirty lines still reach memory when later steps, or the next frame's redraw,
push them out of the cache, and those spans pay for it. With it, those steps
find clean lines, so their spans can be shorter. The two cases differ in
nothing else.

Not timed: drawing the overlay, filling the buffers, two warm-up frames per
case, the checks and the printing. Before a case both D are filled with
`0xDEADBEEF` and the whole D-cache is cleaned and invalidated.

- No barrier is added between the spans. Stores still in the write buffer at the
  end of a span are paid for in a later one. Each flush call ends with a DSB.
- Interrupts stay enabled; a SysTick that lands in a frame is in its figures.
- Nothing waits for a display: the latch comes at once. The frame is CPU time,
  not a frame interval.
- Code runs from flash through the I-cache. The caches are at the board default
  (the `CACHE` line); with the D-cache off the app stops with `status=fail`.

### What the API cannot express

- **There is no step for the producer's own cache clean.** `ce_finish_write`
  only changes the buffer's state, and the engine calls no cache hook; the
  blender is the only place, and it runs only for a composition. A display
  master that is not coherent with the cache needs all of D in memory, so the
  producer has to clean it before `ce_finish_write`, and nothing in the engine
  notices if it does not. The `+draw_clean` cases do that in the app.
- **The cases without the suffix leave that cost out.** They clean what the
  blend wrote (and the rest of the cache lines at the edges), nothing else:
  lines of D that the redraw left dirty outside the overlay are not cleaned, and
  in `no-overlay` nothing is. Such a frame is not fit for a non-coherent display.
- **The limit that remains.** `draw_clean` is one way to clean D: by address,
  over every line of the buffer (115200), though the 32 KiB cache (inferred, not
  read on the board) holds 1024. `sys_cache_data_flush_all` could be cheaper and
  is not tried here
  ([`docs/rt1170-blend-cache-clean-source.md`](../../../docs/rt1170-blend-cache-clean-source.md)
  §4.1). The rows under the overlay are cleaned twice, by the producer and after
  the blend. And no display reads D, so the app cannot show that the cleans are
  sufficient (see "Checks").
- The engine reports neither the blend's time nor its pixel count to a C caller.
  The readings around the blend and the clean, and the count, come from the
  app's own callback.

## Memory

| Buffer | Size | Bytes | Where |
|---|---|---|---|
| `dst_px[0]`, `dst_px[1]` (D) | 720x1280x4 | 3686400 each | SDRAM |
| `overlay_px` | 360x640x4 (64x64 uses the first 16384 bytes) | 921600 | SDRAM |
| `map_words`, the coverage map | 640 words | 2560 | SDRAM |
| `ranges`, the list of written ranges | 641 entries | 5128 | DTCM, not cached |
| `engine_storage` | `CE_ENGINE_SIZE` | 28672 | SDRAM |
| `samples`, `span_samples` | 4 bytes per frame, times 1 and 8 | 200 and 1600 at 50 frames | SDRAM |
| main stack | `CONFIG_MAIN_STACK_SIZE` | 24576 | SDRAM |

The pixel buffers, the map and the list start on 32-byte lines. `FRAME-INFO`
prints the addresses.

The deepest call chain of `ce_present_multi` is 16392 bytes without the C
callbacks, and `ce_blend`, called in the blender, needs 528 more: compiler
figures from
[`docs/precomposition-ffi-fill-stack.md`](../../../docs/precomposition-ffi-fill-stack.md).
The stack leaves 7656 bytes for the callbacks, `main`, `printk` and an exception
frame. Of those, `main` (184), `run_frame` (960) and `be_blend` (112) take 1256
on that chain, which leaves **6400 bytes** (disassembly of both builds,
2026-12-30). The `draw_clean` step added 8 bytes to that chain; its flush call
returns before `ce_present_multi` starts. The app prints how much was never used
(`main_stack_unused=`).

## Checks

- **Pixels.** After the timing of each case, every pixel of the last frame's D
  is compared with a value that `main.c` works out itself. Outside the overlay
  it is the producer's pixel of that very frame (the gradient carries the frame
  number). Inside it is the overlay's pixel (opaque), or per channel
  `s + d * 127 / 255` to the nearest integer (premultiplied, alpha 128 of 255).
  Overlay pixels depend on their position, so a shifted blend shows. The
  comparison reads through the cache: it does **not** prove that either clean was
  sufficient; `rt1170_sync_bench` has that check for the clean after a blend.
- **Engine.** The status of every call, the return value of every cache clean,
  the plan, the number of blends and commits, the pixel and range counts, the
  submission and every event are checked after the frame's last reading.
- **Counter.** The guards of `rt1170_blend_bench` ("Clock and cycles"): it must
  count at the start, still be enabled after a case with no sample of 0, and
  agree with the uptime around each frame within 2 ms. A frame of 4 s or more is
  an error.

A case that fails gets no `FRAME-CASE` and no `FRAME-SPAN` line, and the run ends
`status=fail`.

## Run

Not done here. Flash and capture as the other RT1170 apps (`rt1170_blend_bench`,
"Flash and run"), until the `FRAME-DONE` line. Nothing is printed before 45 s of
uptime; count that in the capture's timeout.

## Console output

```
FRAME-INFO app=rt1170_frame_bench board=<target> iterations=<n> warmup=2
FRAME-INFO buffers dst0=<addr> dst1=<addr> overlay=<addr> map=<addr> ranges=<addr>
FRAME-INFO placement ce_present_multi=<addr> ce_blend=<addr> engine=<addr> main_stack=<addr>
FRAME-INFO abi_check=<0|1>                   the four CE_ABI_CHECK macros of the calls used
CLOCK m7_root_hz=<n> sys_clock_hw_cycles_per_sec=<n> SystemCoreClock=<n> (unused)
CLOCK ns_from=<m7_root|sys_clock_hw_cycles_per_sec> hz=<n>
CACHE dcache=<on|off> icache=<on|off> ccr=<hex> (board default, not changed by the app)
DWT lsr=<hex> unlocked=<0|1> ctrl=<hex> count_check_cycles=<n> read_overhead_cycles=<n>
FRAME-INFO at=header uptime_ms=<n>
FRAME-BENCH v1 soc=nxp,mimxrt1176 output=720x1280 iterations=<n>
FRAME-SCENE case=<name> output=720x1280 overlay=<WxH> at=<x>,<y> blend=<opaque|premultiplied|none>
FRAME-CHECK case=<name> <ok|fail> inside=<n> inside_bad=<n> outside=<n> outside_bad=<n>
FRAME-CASE case=<name> cycles_min=<n> cycles_median=<n> cycles_max=<n> ns_min=<n> ns_median=<n> ns_max=<n>
FRAME-SPAN case=<name> span=<name> cycles_min=<n> cycles_median=<n> cycles_max=<n> ns_min=<n> ns_median=<n> ns_max=<n>
FRAME-INFO at=end uptime_ms=<n> main_stack_size=<n> main_stack_unused=<n>
FRAME-DONE status=<ok|fail> cases=<n> errors=<n>
```

| Keyword | Lines in a good run |
|---|---|
| `FRAME-INFO` | 6 |
| `CLOCK`, `CACHE`, `DWT` | 2, 1, 1 |
| `FRAME-BENCH` | 1, the header |
| `FRAME-SCENE`, `FRAME-CHECK`, `FRAME-CASE` | 10 each, in this order per case; `cases=` counts the `FRAME-CASE` lines |
| `FRAME-SPAN` | 59, after their `FRAME-CASE`: 6 for each case with an overlay and 3 for `no-overlay` (27); with `+draw_clean` 7 and 4 (32) |
| `FRAME-ERROR` | 0; the text says what failed |
| `FRAME-DONE` | 1, always the last line |

`no-overlay` prints `overlay=0x0 at=0,0`. `FRAME-SCENE` does not mention the
producer's clean; the case name does. The median is the lower middle sample.
ns come from the core clock in `CLOCK ns_from=`, which is computed from the clock
registers, not measured. These are not `PRECOMPOSE-BENCH` lines;
[`scripts/rt1170-frame-bench-report.py`](../../../scripts/rt1170-frame-bench-report.py)
reads them. A full run has 59 `FRAME-SPAN` lines; the script refuses a case that
lacks one of its spans or has one twice.

## Emulated run, 2026-12-30: function only

`src/main.c`, unchanged, was built for Zephyr's `mps2/an500` and run under
QEMU 8.2.2 with `-icount shift=3` and 20 iterations. A throwaway wrapper, not in
the repository, stood in for the cycle counter, the cache calls, `SCB->CCR` and
`fsl_clock.h`. So the cache maintenance was **not** exercised. **The timings have
no meaning and are not recorded.**

- The run ended `FRAME-DONE status=ok cases=10 errors=0`, all ten `FRAME-CHECK`
  lines `ok` and the line counts as in the table above, with
  `main_stack_unused=9272`: 15304 of the 24576 bytes were used.
- The source as it was before the `+draw_clean` cases, in the same wrapper,
  printed the same `FRAME-SCENE`, `FRAME-CASE` and `FRAME-SPAN` lines for the
  five old cases, figures aside.
- The wrapper's cache calls copied the given range to a second buffer, "memory",
  which it compared with D after every present. In every `+draw_clean` frame the
  two were equal; in every frame of the other cases they differed. This checks
  the ranges the app asks for, not the hardware's clean.
- Three runs with a fault ended `status=fail`: the producer's clean returning an
  error, `draw_clean` counted twice in the spans, and a counter that stops in
  mid-run. A producer's clean that is one cache line short is **not** noticed by
  the app; only the wrapper's comparison showed it.
- An earlier run the same day, before the `+draw_clean` cases, put six faults
  into a copy of the source or the wrapper, and all ended `status=fail`: a blend
  left out, a blend shifted by one pixel, a redraw left out, a latch for the
  wrong submission, a backend that rejects every assignment, and a counter that
  stops in mid-run.
