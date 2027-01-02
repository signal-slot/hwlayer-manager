# An opaque overlay blended and copied on the i.MX RT1170 Cortex-M7 (Zephyr)

A Zephyr v4.5.0 application for the Cortex-M7 of the i.MX RT1170. It puts the
same opaque overlay on the same base through two C entry points of
`crates/composition-ffi/include/composition_engine.h` and times both with the
DWT cycle counter:

- `ce_blend`, which loads every destination pixel and runs the general
  arithmetic, also for an opaque overlay;
- `ce_blend_copy_opaque`, which never loads the destination.

Both must leave the same pixels. The question is how much of the blend time an
opaque overlay, as in rows A1-A6 of `docs/board-scenarios.md`, can save. The
instruction counts are in
[`docs/composition-blend-thumbv7em-codegen.md`](../../../docs/composition-blend-thumbv7em-codegen.md)
(3.75 against 78 per pixel); they say nothing about the cost of the memory.

**Status: host build only, not run on a board** (2027-01-02). **Nothing is
measured yet**; no number in this file is a board figure.

**Portability and timing evidence only.** It never counts toward M1 to M3, and
it does not choose the M3-06 third target; that stays the owner's decision. It
does not touch the display.

## Build

Needs a Zephyr v4.5.0 workspace with `hal_nxp` and `cmsis_6`
(`scripts/prepare-zephyr.sh`), the Zephyr SDK with `arm-zephyr-eabi`, and cargo
with the `thumbv7em-none-eabihf` target. From the workspace
(`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
# Revision A (MIMXRT1170-EVK)
west build -p always -b mimxrt1170_evk@A/mimxrt1176/cm7 -d <build>/copy_bench_A <repo>/tests/board/rt1170_copy_bench
# Revision B (MIMXRT1170-EVKB)
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 -d <build>/copy_bench_B <repo>/tests/board/rt1170_copy_bench
```

The build runs cargo for `libcomposition_engine.a` as
[`../rt1170_blend_bench`](../rt1170_blend_bench/README.md#build) does;
`-- -DCOMPOSITION_ENGINE_LIB=/path/to/libcomposition_engine.a` links one built
beforehand.

| Option (`-- -DCONFIG_...=...`) | Default | Meaning |
|---|---|---|
| `CONFIG_COPY_BENCH_ITERATIONS` | 20 | Timed calls per run, after one untimed warm-up |
| `CONFIG_BOOT_DELAY` | 45000 | ms of uptime before the first line, to attach the console again after a power cycle. `main` waits for it itself, because Zephyr's own wait wraps ([why](../rt1170_blend_bench/README.md#boot-delay)) |

### Host build 2027-01-02 (task image)

Zephyr v4.5.0, Zephyr SDK 1.0.1, cargo 1.100.1. Both commands exited 0 without a
compiler warning.

| Revision | FLASH | RAM (SDRAM) | DTCM | OCRAM1 | OCRAM2 |
|---|---|---|---|---|---|
| A | 62968 B of 16 MB | 10812 KB of 64 MB | 32 KB of 256 KB | 16 KB of 512 KB | 16 KB of 512 KB |
| B | 63156 B of 64 MB | 10812 KB of 64 MB | 32 KB of 256 KB | 16 KB of 512 KB | 16 KB of 512 KB |

`src/main.c` also ran on the build host, against stand-ins for Zephyr and the
registers kept outside this repository, with the real library. The normal run
ended in `status=ok`. Six faults put in on purpose ended in `status=fail`: a
wrong pixel inside and one outside the overlay, calls that do nothing, a failed
clean, a D-cache that is off, a counter that stops. This checks the app's logic
and says nothing about the RT1170.

## Cases

| Case | Buffers | Destination surface | Runs |
|---|---|---|---|
| `1280x720-opaque` | SDRAM | 1280x720, all of it | all four |
| `960x540-opaque` | SDRAM | 1280x720, overlay centred at 160,90 | all four |
| `64x64-opaque` | SDRAM | 1280x720, overlay centred at 608,328 | all four |
| `64x64-opaque.dtcm` | DTCM | 64x64 | `blend`, `copy` |
| `64x64-opaque.ocram` | OCRAM1 (destination), OCRAM2 (source) | 64x64 | all four |

The four runs of a case, in this order:

| Run | Timed interval | Printed as |
|---|---|---|
| `blend` | `ce_blend` | `BENCH ... path=blend` |
| `copy` | `ce_blend_copy_opaque` | `COPY-BENCH path=copy` |
| `blend+sync` | `ce_blend`, then the D-cache clean of the rows it wrote | `BENCH ... path=blend+sync` |
| `copy+sync` | `ce_blend_copy_opaque`, then the same clean | `COPY-BENCH path=copy+sync` |

DTCM is not cached, so a clean there would measure nothing and is left out.
Main's stack is in SDRAM and the code runs from flash in every case.

## Method

As [`../rt1170_blend_bench`](../rt1170_blend_bench/README.md#what-is-timed)
unless stated.

1. **Pixels first.** Each entry point puts an overlay in which every pixel
   differs, alpha bytes other than `0xFF` included, on a fresh base. The whole
   destination surface is compared word by word, outside the overlay too, and
   the pixels of `ce_blend` also with the expected ones. A case that fails is
   **not timed** and the run ends in `fail`.
2. **Same arguments.** Both get the same structures: `CE_BLEND_OPAQUE`,
   `CE_ALPHA_OPAQUE`, XRGB8888, no coverage map. The timed overlay is
   `0xFFFF0000`, as in the blend bench. After each run every overlay pixel is
   checked.
3. **Cache state.** A timed call starts right after a call of the **same entry
   point** with the same arguments and nothing cleaned. In the `+sync` runs that
   is an untimed call before each timed interval.
4. **Clean.** `sys_cache_data_flush_range` over the written rows only: one call
   per row, or one for all when the rows are contiguous. Its return value is
   checked. All ranges are whole cache lines. No invalidate is done or timed.
5. **Counter.** DWT `CYCCNT`, interrupts stay enabled, each sample is checked
   against the uptime and the counter is checked after each run. ns come from the
   M7 root clock read at run time, which is computed and not measured.

## Console output

Angle brackets are placeholders. `<case>` is a name from "Cases"; `<run>` has the
run after `opaque`, for example `64x64-opaque-copy+sync.ocram`.

```
BENCH-INFO app=rt1170_copy_bench board=<target> output=1280x720 iterations=<n>
BENCH-INFO buffers sdram_dst=<addr> sdram_src=<addr> ref=<addr>
BENCH-INFO buffers dtcm_dst=<addr> dtcm_src=<addr> ocram_dst=<addr> ocram_src=<addr>
BENCH-INFO placement ce_blend=<addr> ce_blend_copy_opaque=<addr> main_stack=<addr>
BENCH-INFO abi_check_blend=<0|1>
CLOCK m7_root_hz=<n> sys_clock_hw_cycles_per_sec=<n> SystemCoreClock=<n> (unused)
CLOCK ns_from=<m7_root|sys_clock_hw_cycles_per_sec> hz=<n>
CACHE dcache=<on|off> icache=<on|off> ccr=<hex> (board default, not changed by the app)
DWT lsr=<hex> unlocked=<0|1> ctrl=<hex> count_check_cycles=<n> read_overhead_cycles=<n>
BENCH-INFO at=header uptime_ms=<n>
PRECOMPOSE-BENCH v1 date=@DATE@ soc=nxp,mimxrt1176 output=1280x720 format=XR24 iterations=<n>
CASE-MEM case=<case> dst=<SDRAM|DTCM|OCRAM> src=<...> map=none dst_surface=<WxH> at=<x>,<y>
CASE-CHECK case=<case> <ok|fail> blend_returned=<n> copy_returned=<n> pixels=<n> differ=<n> blend_wrong=<n>
CASE-SYNC case=<run> clean=dst rows=<n> row_bytes=<n> calls=<n> start=after_untimed_<function> src_invalidate=none
CASE-RESULT case=<run> <ok|fail> wrong=<n>
CASE-CYCLES case=<run> covered=<n> min=<n> median=<n> max=<n>
BENCH case=<run> dst=<WxH> src=<WxH> covered=<n> path=<blend|blend+sync> ns_min=<n> ns_median=<n> ns_max=<n>
COPY-BENCH path=<copy|copy+sync> case=<run> dst=<WxH> src=<WxH> covered=<n> cycles_min=<n> cycles_median=<n> cycles_max=<n> ns_min=<n> ns_median=<n> ns_max=<n>
BENCH-ERROR <text>
BENCH-INFO at=end uptime_ms=<n> copy_lines=<n>
BENCH-END cases=<n>
COPY-BENCH-DONE status=<ok|fail> errors=<n>
```

| Line | Meaning |
|---|---|
| `BENCH-INFO app=` | Build target, size of the SDRAM base surface, timed calls per run |
| `BENCH-INFO buffers`, `placement` | Addresses of the buffers (`ref` holds the blended pixels for the comparison), of the two functions and of main's stack |
| `BENCH-INFO abi_check_blend` | Header and library agree on the structures |
| `CLOCK`, `CACHE`, `DWT` | The clock that ns come from, the cache bits, the counter set-up and the check that it counts |
| `BENCH-INFO at=` | Uptime at both ends, for a check of the clock from the host; `copy_lines` counts the `COPY-BENCH path=` lines (9 in a good run) |
| `PRECOMPOSE-BENCH v1`, `BENCH`, `BENCH-END` | The `ce_blend` runs, in the format of [`scripts/precompose-bench-summary-README.md`](../../../scripts/precompose-bench-summary-README.md). `BENCH-END` counts the `BENCH` lines only (9 in a good run) |
| `COPY-BENCH path=` | A copy run. The v1 format has no path name for it, so it is not a v1 line. `dst` and `src` are both the overlay's size |
| `CASE-MEM` | Where the buffers are, and the overlay's place in the destination |
| `CASE-CHECK` | The comparison before the timing. `differ`: pixels in which the two paths differ. `blend_wrong`: pixels of `ce_blend` that are not the expected ones |
| `CASE-SYNC` | What a `+sync` run cleans |
| `CASE-RESULT` | The overlay after the timed calls; `wrong` counts bad pixels |
| `CASE-CYCLES` | Raw cycles of a `ce_blend` run; a copy run has them on its own line |
| `BENCH-ERROR` | What failed. For differing pixels: the first one and both values |
| `COPY-BENCH-DONE` | Always the last line. `ok`: nothing failed |

## How to compare the two paths

Capture until the prefix `COPY-BENCH-DONE`. With `status=fail`, read the
`BENCH-ERROR` lines and `CASE-CHECK ... fail`, and compare nothing.

Per case, from the medians:

1. `copy` against `blend`: what skipping the destination load and the arithmetic
   saves in the call itself. Divide by `covered` for a figure per pixel.
2. `copy+sync` against `blend+sync`: what it saves **per frame for a display that
   does not snoop the cache**. This is the pair for the latch budget.
3. `64x64-opaque.dtcm` shows the two loops with the least memory cost in them. If
   the ratio falls from there to `1280x720-opaque`, memory and not the core limits
   the copy.
4. A difference no larger than the min to max spread is not an effect.

The `ce_blend` runs can also go through the existing v1 tools, which drop the copy
lines:

```sh
sh tests/board/rt1170_blend_bench/host/extract.sh console.log "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > bench.log
python3 -I scripts/precompose-bench-summary.py bench.log
```

Give `extract.sh` the time of the capture if that was earlier.

[`scripts/rt1170-copy-report.py`](../../../scripts/rt1170-copy-report-README.md)
reads the whole console log, checks it and prints both paths and their ratio per
case:

```sh
python3 -I scripts/rt1170-copy-report.py --date YYYY-MM-DD console.log
```

## Limits

- **Opaque overlays at full plane alpha only.** Nothing here says anything about a
  translucent overlay, for which there is no copy.
- **`copy` alone leaves work behind.** Lines still dirty at the end are written
  back later, untimed, as with `blend`. Use the `+sync` pair for a whole frame.
- **The start state is that of the same entry point.** Part of the small SDRAM and
  OCRAM cases may still be in the D-cache from the call before; a first call over
  cold buffers costs more.
- **SDRAM against on-chip is not a pure memory comparison:** the destination row
  stride is 5120 bytes in SDRAM and 256 on chip.
- **Not the blend bench's base.** The output is 1280x720 here, so a `BENCH` figure
  of the same case name has another stride than there. The bounds of
  `docs/rt1170-blend-expectation.md` do not cover this output size.
- **No scanout runs**, so nothing competes for the SDRAM.
- **One CPU copy loop.** No DMA or PXP copy is timed.

Flash path and console are facts of the board session and are not recorded here.
