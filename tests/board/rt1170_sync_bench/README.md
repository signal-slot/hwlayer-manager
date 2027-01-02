# D-cache clean after a sparse blend on the i.MX RT1170 Cortex-M7 (Zephyr)

A Zephyr v4.5.0 application for the Cortex-M7 of the i.MX RT1170. It times
`ce_blend` and, apart from it, three ways to clean what the blend wrote from the
D-cache, which a display master that is not coherent with the cache needs:

1. the whole overlay rectangle, row by row;
2. only the ranges that `ce_blend_touched_ranges` reports
   (`crates/composition-ffi/include/composition_engine.h`);
3. the whole D-cache.

[`../rt1170_blend_bench`](../rt1170_blend_bench/README.md) times the first way
on overlays without gaps inside a row.
[`docs/rt1170-blend-cache-clean-source.md`](../../../docs/rt1170-blend-cache-clean-source.md)
§4 says why the other two can only be judged on sparse content.

**Timing evidence only.** It never counts toward M1 to M3, and it does not
choose the M3-06 third target (that stays the owner's decision). No display
output.

**Status: host build only, not run on a board** (2026-12-30). No figure in
this directory is a measurement. The numbers of the host test are invented.

## Build

Prerequisites as for `../rt1170_blend_bench`: a Zephyr v4.5.0 workspace with
`hal_nxp` and `cmsis_6` (`scripts/prepare-zephyr.sh`), the Zephyr SDK with
`arm-zephyr-eabi`, and Rust with `thumbv7em-none-eabihf`. From the Zephyr
workspace (`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mimxrt1170_evk@A/mimxrt1176/cm7 -d <build>/rt1170_sync_bench_A <repo>/tests/board/rt1170_sync_bench
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 -d <build>/rt1170_sync_bench_B <repo>/tests/board/rt1170_sync_bench
```

The build runs cargo for `libcomposition_engine.a` in the build directory; to
link one built beforehand add
`-- -DCOMPOSITION_ENGINE_LIB=/path/to/libcomposition_engine.a`.
`CONFIG_SYNC_BENCH_ITERATIONS` (default 20, 1 to 1000) is the number of timed
passes per case and operation.

Host build of 2026-12-30 (task image, Zephyr v4.5.0, Zephyr SDK 1.0.1): both
commands exit 0 with no compiler warning in the app. Link report:

| `-b` | FLASH | RAM (SDRAM) | DTCM | OCRAM1 | OCRAM2 |
|---|---|---|---|---|---|
| `...@A/...` | 63760 B of 16 MB | 10384992 B of 64 MB | 32 KB of 256 KB | 256 KB of 512 KB | 257 KB of 512 KB |
| `...@B/...` | 63952 B of 64 MB | 10384992 B of 64 MB | 32 KB of 256 KB | 256 KB of 512 KB | 257 KB of 512 KB |

Host build of 2027-01-02, with `ns_median`: both commands exit 0, FLASH 63840 B
(`@A`) and 64036 B (`@B`), RAM unchanged.

## Capture and summary

`prj.conf` sets `CONFIG_BOOT_DELAY=45000`, so that the console can be attached
again after a power cycle. Zephyr's own wait for that option
(`lib/os/boot_banner.c` of Zephyr v4.5.0, before `main`) is one `k_busy_wait`
counted in 32-bit cycles, which wraps at 996 MHz and lasts only about 1.9 s
(inferred from source, not measured). So `main` first calls `wait_boot_delay()`,
which busy-waits until **45 s of uptime**.

The console is the board's `zephyr,console` (LPUART1, 115200). Flashing is not
covered here. Capture from reset to the `SYNC-DONE` line, one run per file, then:

```sh
python3 -I tests/board/rt1170_sync_bench/host/summary.py console.log
```

[`host/summary.py`](host/summary.py) (standard library only) prints two Markdown
tables: the facts of each case, and its times in cycles, in µs and as a share of
the blend. It exits 1, with nothing on stdout, for a log that is incomplete (no
header or `SYNC-DONE`, a missing case, time or check line), failed
(`SYNC-BENCH error`, `status=fail`, a check that is not ok) or inconsistent (a
garbled or repeated line, two runs, case facts that contradict the case name,
each other or are the overlay's figures with a digit lost, a `core_hz` unlike the `info clock`
line's), and 2 for usage or a read error. Its test
uses **synthetic** logs written by hand:

```sh
sh tests/board/rt1170_sync_bench/host/summary-test.sh
```

## Cases

Every case blends a premultiplied ARGB8888 overlay (`0x80804020` where it is
covered, alpha 0 elsewhere) over an XRGB8888 destination, at plane alpha
`CE_ALPHA_OPAQUE`, with a coverage map. Source and map are in the same kind of
memory as the destination. *Visited* is what `ce_blend` returns: the pixels of
all runs of 16 with a covered pixel, which are the bytes that need the clean.

| Case | dst, src, map | Overlay | Coverage | Visited px | Ranges | Lines: rect / ranges |
|---|---|---|---|---:|---:|---:|
| `960x540-full` | SDRAM | 960x540 | full | 518400 (100 %) | 540 | 64800 / 64800 |
| `960x540-block25` | SDRAM | 960x540 | one centred block of 480x270 | 129600 (25 %) | 270 | 64800 / 16200 |
| `960x540-text5` | SDRAM | 960x540 | scattered small marks | 25920 (5.0 %) | 1620 | 64800 / 3240 |
| `960x540-empty` | SDRAM | 960x540 | none | 0 | 0 | 64800 / 0 |
| `256x256-full.ocram` | OCRAM | 256x256 | full | 65536 (100 %) | 1 | 8192 / 8192 |
| `256x256-block25.ocram` | OCRAM | 256x256 | one centred block of 128x128 | 16384 (25 %) | 128 | 8192 / 2048 |
| `256x256-text5.ocram` | OCRAM | 256x256 | scattered small marks | 3360 (5.1 %) | 210 | 8192 / 420 |
| `256x256-empty.ocram` | OCRAM | 256x256 | none | 0 | 0 | 8192 / 0 |

The counts do not depend on the board; they come from `main.c` and the library
run on a PC (2026-12-30, not part of this directory). The app prints its own.

- **SDRAM:** the overlay of rows A1-A6 at (480, 270) of a 1920x1080
  destination, as the half-size case of the blend bench.
- **OCRAM:** the destination (OCRAM1) is a surface of the overlay's size, source
  and map are in OCRAM2, as in the blend bench. The rows of the full case are
  then contiguous, so its ranges merge into one, while the rectangle is still
  cleaned row by row. 960x540 (2 MB) does not fit.
- **text5:** a mark of 6x10 pixels in every tenth cell of 16x20 pixels. A mark
  makes `ce_blend` visit 16x10 pixels, so 5 % of the overlay is visited and
  1.9 % has a non-zero alpha (`alpha_px`). No two marks touch, which gives the
  most ranges for the coverage; the letters of real words would merge.

## What each figure means

| `op` | Timed |
|---|---|
| `blend` | `ce_blend` alone, the rebuild of the coverage map included |
| `rect` | `sys_cache_data_flush_range`, one call per row of the clipped rectangle |
| `ranges-list` | `ce_blend_touched_ranges` with the map that this `ce_blend` left |
| `ranges-flush` | one `sys_cache_data_flush_range` per range, its start rounded down and its end up to a 32-byte line |
| `ranges-total` | `ranges-list` and `ranges-flush` of the same pass; compare this one with `rect` and `all` |
| `all` | `sys_cache_data_flush_all`: by set and way, whatever the overlay |

Min, median (the lower middle one) and max over the timed passes, after one
untimed warm-up. `ranges-total` is taken per pass, so its median need not be the
sum of the other two.

- **Start state:** an untimed `ce_blend` with the same arguments runs before
  every timed pass, `blend` included, and nothing touches the map or the source
  in between. So each clean finds the cache as a blend leaves it.
- **Barrier:** a `DSB` between that untimed blend and the timed part completes
  the blend's outstanding stores. The cleans end with a barrier of their own;
  `blend` does not, as `path=blend` of the blend bench. The time to drain the
  last stores of a blend is therefore in no figure, and `blend` + `rect` can be
  a little below the bench's `blend+sync`.
- **Dirty lines:** both sizes are larger than the D-cache (`dcache_bytes`, read
  from `CCSIDR`), so most of a large blend is written back while it runs, and
  that is in `blend`. A clean pays for the lines it visits and the few still
  dirty.
- **Side effects of a clean:** `ranges-list` reads the map,
  which can push dirty destination lines out before `ranges-flush` starts. The
  range list itself is in DTCM (not cached), so that writing it does not; a list
  in cached memory would. `all` also writes back dirty lines that are not frame
  buffer: map, stack, kernel data.
- **Rounding:** in these cases every range is already whole lines (a run is two
  lines and the overlays start on one), so it adds no line.
- Interrupts stay enabled (a SysTick tick may land in a sample). Cycles are DWT
  `CYCCNT`; the core clock is `CLOCK_GetRootClockFreq(kCLOCK_Root_M7)` (fallback
  `sys_clock_hw_cycles_per_sec()`), printed as `clock_from=`. A pass of 4 s or
  more is an error (the counter wraps).
- After the timing of a case, a sample of 0 or a cleared `TRCENA` or
  `CYCCNTENA` bit (a debugger that disconnects stops the counter) is a
  `SYNC-BENCH error`: the case gets no `time` or `check` line.

## The correctness check

Outside the timing, per case. For each way the app fills the destination with
the base colour, cleans and invalidates the whole D-cache, blends once, cleans
that way, then **invalidates the destination without a write-back** and takes
the CRC-32 of all of it. A dirty line that the clean missed is lost, and memory
still has the base there.

| Field | `ok` means |
|---|---|
| `rect`, `ranges` | the CRC equals that of the same blend followed by `sys_cache_data_flush_all` |
| `all` | that reference equals what the CPU sees after the blend with no maintenance |
| `control` | `differs`: with no clean at all the CRC is another one, so a missed line does show. `same` is an error. `none` for the empty cases, which write nothing |

The check only sees lines that were still dirty at the clean. Lines that the
cache had already written back are in memory either way, so on the large cases
it proves that the result in memory is right, not that every range is needed.

## Output

```
SYNC-BENCH v1 board=<target> core_hz=<n> clock_from=<m7_root|sys_clock> dcache=<on|off> icache=<on|off> dcache_bytes=<n> iterations=<n>
SYNC-BENCH info ...                           clock, buffer addresses, ABI checks, DWT check
SYNC-BENCH case=<name> dst=<mem> src=<mem> map=<mem> surface=<WxH> rect=<WxH> at=<x>,<y> covered=<n> alpha_px=<n> ranges=<n> rect_lines=<n> range_lines=<n>
SYNC-BENCH time case=<name> op=<op> cycles_min=<n> cycles_median=<n> cycles_max=<n> ns_median=<n>   (six per case)
SYNC-BENCH check case=<name> rect=<ok|fail> ranges=<ok|fail> all=<ok|fail> control=<differs|same|none> crc=<hex>
SYNC-BENCH error ...                          what failed
SYNC-DONE status=<ok|fail> cases=<n> errors=<n>
```

`ns_median` is `cycles_median` at `core_hz` in ns, rounded:
`(cycles_median * 10^9 + core_hz / 2) / core_hz` in integers, as the other
benches compute it. The app computes it after the last timed pass of a case. It
is there so that a digit lost from either figure (or from `core_hz`) is noticed:
`host/summary.py` refuses a line whose two values disagree. The minimum and the
maximum have no ns form.

`cases` counts the cases that completed with an ok check: 8 in a good run. The
app stops before the first case, with `status=fail`, if `CE_ABI_CHECK_BLEND()`
or `CE_ABI_CHECK_BLEND_RANGE()` fails, the D-cache is off or the cycle counter
does not count. These are not `PRECOMPOSE-BENCH` lines: it is another
measurement, and `scripts/precompose-bench-summary.py` does not read them.
