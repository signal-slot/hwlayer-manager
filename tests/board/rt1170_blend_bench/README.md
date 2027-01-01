# composition-blend timing on the i.MX RT1170 Cortex-M7 (Zephyr)

A Zephyr v4.5.0 application for the Cortex-M7 of the i.MX RT1170 that times
the CPU pre-composition blend, `composition-blend`, per frame and per covered
pixel: the first open item of `docs/precomposition-design.md` §9 on an MCU
core. It calls `ce_blend`, the C entry point to the blender in
`crates/composition-ffi/include/composition_engine.h`, linked from
`libcomposition_engine.a`, and times each call with the DWT cycle counter:
alone (`path=blend`) and with the D-cache clean a non-coherent display master
needs after it (`path=blend+sync`, SDRAM and OCRAM only). It prints the `PRECOMPOSE-BENCH v1` lines of
[`scripts/precompose-bench-summary-README.md`](../../../scripts/precompose-bench-summary-README.md),
so that `scripts/precompose-bench-summary.py` turns a run into a table.

**Portability and timing evidence only.** It never counts toward M1 to M3,
and it does not choose the M3-06 third target (that stays the owner's
decision). It does not touch the display: there is no LCDIFv2 code here.

**Status: host build only, not run on a board** (2026-12-30). No figure in
this directory is a measurement. The synthetic numbers of the host test are
invented.

## Target

Upstream Zephyr board `mimxrt1170_evk`, SoC `mimxrt1176`, qualifier `cm7`
(`west boards` in the task image's `$ZEPHYR_WORKSPACE`, Zephyr v4.5.0, lists
revisions `A` and `B`, default `B`). `BOARD` comes from the command line:

| Board | `-b` |
|---|---|
| MIMXRT1170-EVKB (revision B, the default; W25Q512NW flash) | `mimxrt1170_evk@B/mimxrt1176/cm7` |
| MIMXRT1170-EVK (revision A; IS25WP128 flash) | `mimxrt1170_evk@A/mimxrt1176/cm7` |

`mimxrt1170_evk/mimxrt1176/cm7` without a revision builds revision B. Which
board the farm has is the board session's fact (`rt1170-session`), not known
here.

## Build

Prerequisites, as for `tests/board/imx95_m7_engine`: a Zephyr v4.5.0
workspace with `hal_nxp` and `cmsis_6` (`scripts/prepare-zephyr.sh`), the
Zephyr SDK with `arm-zephyr-eabi`, and Rust with `thumbv7em-none-eabihf`
(`rustup target add thumbv7em-none-eabihf`).

From the Zephyr workspace (`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the
repository root:

```sh
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 -d <build>/rt1170_blend_bench <repo>/tests/board/rt1170_blend_bench
west build -p always -b mimxrt1170_evk@A/mimxrt1176/cm7 -d <build>/rt1170_blend_bench_A <repo>/tests/board/rt1170_blend_bench
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 -d <build>/rt1170_blend_bench_720x1280 <repo>/tests/board/rt1170_blend_bench -- -DCONFIG_BLEND_BENCH_OUTPUT_720X1280=y
```

`scripts/build-rt1170-apps.sh` builds both output sizes for both board
revisions ([its README](../../../scripts/build-rt1170-apps-README.md)).

The build runs cargo itself, from the repository root with
`CARGO_TARGET_DIR` inside the build directory, exactly as
`tests/board/imx95_m7_engine/CMakeLists.txt` does:

```sh
cargo build --locked -p composition-ffi-staticlib --no-default-features --features panic-handler --target thumbv7em-none-eabihf --release
```

Two steps instead (a library built beforehand): add
`-- -DCOMPOSITION_ENGINE_LIB=/path/to/libcomposition_engine.a`.

Options (`Kconfig`, pass as `-- -DCONFIG_...=...`):

| Option | Default | Meaning |
|---|---|---|
| `CONFIG_BLEND_BENCH_OUTPUT_1920X1080` / `CONFIG_BLEND_BENCH_OUTPUT_720X1280` | 1920x1080 | Output size, the full-screen D of rows A1-A6 (`docs/board-scenarios.md`, `two-planes`). 1920x1080 as the Armadillo-X2 run; 720x1280 is the EVK's RK055 panel (`docs/rt1170-rk055-frame-period-source.md`). |
| `CONFIG_BLEND_BENCH_ITERATIONS` | 20 | Timed calls per case after one untimed warm-up; one value for every case, because the header carries one `iterations`. A `blend+sync` case makes a second, untimed `ce_blend` per iteration (see "The blend+sync cases"). Lower it if the full-frame SDRAM cases make the run too long. |

`CONFIG_BOOT_DELAY` is 45000 ms in `prj.conf`; see "Boot delay" below.

`CONFIG_FPU` and `CONFIG_FP_HARDABI` are set because the Rust target uses the
hard-float calling convention (as in `imx95_m7_engine`).

### Host build 2026-12-30 (task image)

Zephyr v4.5.0, Zephyr SDK 1.0.1, `hal_nxp` of the v4.5.0 `west.yml`, Rust
`thumbv7em-none-eabihf`. Each command exited 0. Sizes from the link's memory
report (`RAM` is the SDRAM, the board's `zephyr,sram`):

| `-b` | Output | FLASH | RAM (SDRAM) | DTCM | OCRAM1 | OCRAM2 |
|---|---|---|---|---|---|---|
| `mimxrt1170_evk@B/mimxrt1176/cm7` | 1920x1080 | 61756 B of 64 MB | 16618368 B of 64 MB | 33024 B of 256 KB | 256 KB of 512 KB | 257 KB of 512 KB |
| `mimxrt1170_evk@A/mimxrt1176/cm7` | 1920x1080 | 61564 B of 16 MB | 16618368 B of 64 MB | 33024 B of 256 KB | 256 KB of 512 KB | 257 KB of 512 KB |
| `mimxrt1170_evk@B/mimxrt1176/cm7` with `-- -DCONFIG_BLEND_BENCH_OUTPUT_720X1280=y` | 720x1280 | 61756 B of 64 MB | 7222 KB of 64 MB | 33024 B of 256 KB | 256 KB of 512 KB | 257 KB of 512 KB |

Commands (each with `-p always`, from `$ZEPHYR_WORKSPACE`, rustc/cargo 1.100.1):
`west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 -d <build>/evkB <repo>/tests/board/rt1170_blend_bench`,
the same with `@A`, and the first with `-- -DCONFIG_BLEND_BENCH_OUTPUT_720X1280=y`.

No compiler warning in the app. The symbol addresses (`nm zephyr.elf`)
confirm the placement of the table below: `dtcm_*` at 0x2000xxxx,
`ocram_dst` at 0x20240000 (OCRAM1), `ocram_src`/`ocram_map` at 0x202c0xxx
(OCRAM2), `sdram_*` at 0x80xxxxxx, `ce_blend` at 0x3000xxxx (flash) and the
main stack (`z_main_stack`) at 0x8000xxxx (SDRAM).

## Flash and run

Not done here: the flash path and the console UART of the farm's board are
the board session's facts. Read from source (Zephyr v4.5.0): the console
is LPUART1 (`zephyr,console`) at `current-speed = <115200>`
(`boards/nxp/mimxrt1170_evk/mimxrt1170_evk.dtsi`), and `west flash` has
LinkServer, J-Link and pyOCD runner arguments for the cm7
(`boards/nxp/mimxrt1170_evk/board.cmake`). Capture the console from reset to
the `BENCH-DONE` line, and note the host time at capture:

```sh
date -u +%Y-%m-%dT%H:%M:%SZ
```

### Boot delay

The console is on the debug probe's USB, which probably drops at a power
cycle (inferred). The app prints its header only once, so it waits until
**45 s of uptime** before its first line: attach the console and start the
capture in that time. Count it in the capture's timeout. 45 s is a chosen
value; the time to attach is not measured.

Read from source (Zephyr v4.5.0):

- `CONFIG_BOOT_DELAY` is a `k_busy_wait` in `boot_banner()`
  (`lib/os/boot_banner.c`), a `SYS_INIT` at level `APPLICATION`, which
  `kernel/init.c` runs before `main`.
- **That wait alone is too short here.** `k_busy_wait` converts to 32-bit
  cycles (`kernel/busy_wait.c`), and 45000 ms at 996 MHz is 4.48e10 cycles.
  The product wraps, and Zephyr waits about 1.88 s (inferred from the source
  and the 32-bit multiply in the built image). No `CONFIG_BOOT_DELAY` gives
  more than about 4.3 s on this clock: 30000 gives about 4.13 s.
- So `main` waits for the rest, until the 64-bit `k_uptime_get()` reaches
  `CONFIG_BOOT_DELAY`. Expect Zephyr's `***** delaying boot 45000ms` line, its
  banner about 2 s later, then silence until 45 s.

The delay disturbs neither the cycle counter nor the uptime check: the counter
is set to 0 and enabled after it, and the check uses uptime differences inside
one sample. The uptime does include the delay. `-- -DCONFIG_BOOT_DELAY=0` turns
it off.

## Extraction

The MCU has no wall clock, so the header carries the placeholder
`date=@DATE@`. [`host/extract.sh`](host/extract.sh) (POSIX sh) takes the
captured log and the host's UTC time:

```sh
sh tests/board/rt1170_blend_bench/host/extract.sh console.log 2026-12-24T12:34:56Z > bench.log
python3 -I scripts/precompose-bench-summary.py bench.log
```

It removes carriage returns and anything before the keyword of a line (a
Zephyr log prefix, serial noise), keeps only the `PRECOMPOSE-BENCH`, `BENCH`
and `BENCH-END` lines and stamps the date. It refuses (exit 1) a log without
`BENCH-DONE status=ok`, without the header or without `BENCH-END`, and a log
whose lines disagree (ns against `CASE-CYCLES` and the clock, `covered`, `dst`
against `src`, the header against `BENCH-INFO app=`); exit 2
on a bad date or an unreadable file.

Host test, **synthetic** logs written by hand (not a board run):

```sh
sh tests/board/rt1170_blend_bench/host/extract-test.sh
```

It feeds a made-up console log (CR LF, boot banner, a log prefix, noise)
with lines of both paths through `extract.sh` and the summary script, and
checks the refusals, a failed D-cache clean and a stopped cycle counter among
them. Passed on 2026-12-30 under `sh` and `dash`.

## What is timed

The cases of `drm-harness precompose-bench` (`tools/drm-harness/src/precompose.rs`),
so the figures compare with the Armadillo-X2 run of 2026-12-24
(`docs/board-regression-armadillo-x2-precompose-2026-12-24.md`), plus the
overlay of rows A1-A6, which that run did not have:

- Base D: the full output, XRGB8888, blue `0xFF002080`, refilled before each
  case (outside the timing).
- Overlays 64x64, 256x256, 1920x120 and the full output, each clipped to the
  output and centred (`placement()`).
- **The A1-A6 overlay:** half the output width by half its height at
  (w/4, h/4), which is where centring puts it: 960x540 at 1920x1080 (518400
  pixels), 360x640 at 720x1280 (230400 pixels), as
  `docs/precompose-overlay-sizes-source.md` reads rows A1-A6. SDRAM, over the
  full-output base. Rows A1-A6 blend it `opaque` only; the two premultiplied
  kinds run too, from the same case loop, and are not what those rows do.
- Kinds: `opaque` (XRGB8888, `CE_BLEND_OPAQUE`, `0xFFFF0000`; no coverage
  map), `premul100` (ARGB8888 premultiplied `0x80804020` everywhere) and
  `premul25` (the top `ceil(h/4)` rows `0x80804020`, the rest alpha 0).
  Plane alpha `CE_ALPHA_OPAQUE`, destination format XRGB8888.
- As the harness's `path=blend`, a premultiplied case passes a coverage map
  to `ce_blend`, so **each timed call includes the coverage scan of the whole
  source** (`ce_blend` rebuilds the map on every call; it cannot reuse one).
  `covered` is the return value: the pixels visited (for `premul25`, the
  covered quarter).
- Case names `<W>x<H>-<kind>-blend` with the size asked for (as the harness:
  `1920x120` keeps its name when clipped to 720 wide), plus a suffix for the
  on-chip cases below. The `dst=`/`src=` of a `BENCH` line is the clipped
  overlay rectangle, as the harness prints it.
- One untimed warm-up call, then `CONFIG_BLEND_BENCH_ITERATIONS` timed calls;
  min, median (the lower middle one, as the harness) and max. Interrupts stay
  enabled. In a short case a SysTick interrupt lands in few samples and the
  median absorbs it. A long sample always contains some: the 24-bit SysTick
  interrupts at least every 16.8 ms at 996 MHz. There the effect is in the
  median too, but small (inferred).
- A check after each case (`CASE-CHECK`): the opaque copy is exact, every row
  of `premul100` changed, the last row of `premul25` did not. Before the
  timing, both paths check that `covered` is the expected count: the overlay's
  width times its rows, for `premul25` times the top quarter of them.
- That is `path=blend`: `ce_blend` does no cache maintenance and none is timed
  there. The 24 `path=blend` cases run first, then the 21 `path=blend+sync`
  cases below.

| Overlay | Memory (dst, src, map) | Case names at 1920x1080 |
|---|---|---|
| 64x64 | SDRAM; again in DTCM and in OCRAM | `64x64-<kind>-blend` |
| 256x256 | SDRAM; again in OCRAM | `256x256-<kind>-blend` |
| 1920x120 | SDRAM | `1920x120-<kind>-blend` |
| full output | SDRAM | `1920x1080-<kind>-blend` |
| **half size: the A1-A6 overlay** | SDRAM | `960x540-<kind>-blend` (`360x640-<kind>-blend` at 720x1280) |

Every SDRAM and OCRAM name also has its `-blend+sync` form.

### Quoting the figures

- **Per covered pixel, quote `opaque` or `premul100`.** `premul25` covers a
  quarter of the source, but each call scans all of it, so its ns per covered
  pixel includes scanning three transparent source pixels per covered one.
- **A `.dtcm` figure means: pixel buffers and map in DTCM, stack in cached
  SDRAM, code in flash.** Only the buffers move between the cases. The main
  stack is in SDRAM (write-back cacheable) and `ce_blend` runs from flash
  through the I-cache in every case; the `BENCH-INFO placement` line prints
  both addresses. The same holds for `.ocram`.
- **SDRAM against OCRAM is not a pure memory comparison.** At 1920x1080 the
  64x64 case has a destination row stride of 7680 bytes in SDRAM, but
  contiguous 256-byte rows in OCRAM (and DTCM). The 256x256 pair differs in
  the same way. The source rows are contiguous in all of them.

### The blend+sync cases

Every SDRAM and OCRAM case runs again as `<W>x<H>-<kind>-blend+sync` (plus
`.ocram`), named as the harness names them. There is none for DTCM: it is
mapped non-cacheable, so maintenance there would measure nothing.

**Timed interval:** from just before `ce_blend` to just after the clean of the
destination rows it wrote, both inside the same two `CYCCNT` reads. The clean
is `sys_cache_data_flush_range`, which Zephyr v4.5.0 implements on this core
as a DSB, one clean by address (`DCCMVAC`) per 32-byte line, a DSB and an ISB
(`arch/arm/core/cortex_m/cache.c`, CMSIS `SCB_CleanDCache_by_Addr`). So this
path ends with a barrier and `path=blend` does not: the difference of the two
is the clean plus waiting for the writes to finish.

**Range:** only the written rows (for `premul25`, the covered top quarter) and
only the overlay's width. When the rows are not contiguous in the surface it
is one call per row, so call overhead is part of the figure; when they are,
one call covers them all. The app checks that the range equals `covered` and,
except for the half-size case, is whole cache lines. A caller that cleans the
whole overlay rectangle, or the span between the first and last row, pays for
more lines.

**Half-size case at 720x1280:** the overlay starts at x = 180 px = 720 bytes,
the middle of a 32-byte line. The clean takes every line a row touches, so each
call cleans 46 lines (1472 bytes) for 1440 bytes written
(`SCB_CleanDCache_by_Addr` of CMSIS 6); `CASE-SYNC row_bytes=` gives the
written 1440. At 1920x1080 its rows are whole lines.

**Not included:** no invalidate of the source before the blend, done or
timed. The CPU wrote the source itself; a source written by another bus master
would need one. The `CASE-SYNC` line says `src_invalidate=none`.

**Cache state at the start:** the same for both paths, by construction. A
`path=blend` call starts right after another `ce_blend` with the same
arguments, with nothing cleaned or invalidated: the D-cache holds what that
call left, dirty destination lines included. A `blend+sync` interval would
otherwise start from the lines its own previous clean left clean, so an
**untimed `ce_blend` runs before each timed interval**. "The same" means the
same kind of state, not the same set of lines.

**Errors:** the return value of every clean is checked. A non-zero one (for
example `-ENOTSUP`), a D-cache that is off, or a range that fails the check
prints `BENCH-ERROR`, the case gets no `BENCH` line and the run ends
`BENCH-DONE status=fail`, which `extract.sh` refuses.

### Memory placement

Printed per case in a `CASE-MEM case=<name> dst=<..> src=<..> map=<..|none> dst_surface=<WxH> at=<x>,<y>` line.

| Cases | dst | src | map | Section |
|---|---|---|---|---|
| `<size>-<kind>-blend` (all five sizes, the A1-A6 overlay among them, over the full-output base) | SDRAM | SDRAM | SDRAM | `.noinit` of `zephyr,sram` = `sdram0` (64 MiB at 0x80000000) |
| `64x64-<kind>-blend.dtcm` | DTCM | DTCM | DTCM | `__dtcm_noinit_section` (`zephyr,dtcm`, 256 KiB at 0x20000000) |
| `64x64-<kind>-blend.ocram`, `256x256-<kind>-blend.ocram` | OCRAM (OCRAM1) | OCRAM (OCRAM2) | OCRAM (OCRAM2) | the `zephyr,memory-region` nodes `ocram1` (512 KiB at 0x20240000) and `ocram2` (512 KiB at 0x202c0000) of `nxp_rt1170.dtsi` |

A full-output base does not fit on chip (1920x1080x4 = 8.3 MB; 720x1280x4 =
3.7 MB), so in the `.dtcm` and `.ocram` cases **the destination is a surface
of the overlay's size** with the overlay at (0,0), not the full output: the
same pixels are touched, but the destination stride is the overlay width.
The `ocram` node at 0x20200000 (the M4 TCM alias, `zephyr,cpu1-region`) is
not used.

Cache state: the board default, which the app reads from `SCB->CCR` and
prints in the `CACHE` line; the build has `CONFIG_DCACHE=y`. The board's MPU
table (`boards/nxp/common/mpu/rt11xx_cm7_mpu_regions.c`, the one compiled into
this build) maps SDRAM, OCRAM1 and OCRAM2 write-back cacheable
(`CONFIG_ARM_MPU_SRAM_WRITE_THROUGH` is off in the build's `.config`) and DTCM
non-cacheable (read from source, `docs/rt1170-cm7-memory-source.md` §3).

### Clock and cycles

The DWT is enabled as `docs/cortex-m7-dwt-timing-source.md` reads from
Zephyr: `DEMCR.TRCENA`, the M7 lock (`LAR = 0xC5ACCE55` when `LSR` says
present and locked), `CYCCNT = 0`, `CTRL.CYCCNTENA`, then a check that it
counts (`DWT ... count_check_cycles=`). Cycles become ns with the core clock
read at run time, `CLOCK_GetRootClockFreq(kCLOCK_Root_M7)` (fallback
`sys_clock_hw_cycles_per_sec()` if that reads 0); both, and the stale
`SystemCoreClock`, are printed in `CLOCK` lines. Raw cycles per case are in
`CASE-CYCLES`. A call longer than 4 s (CYCCNT wraps after about 4.3 s at
996 MHz) is reported as an error.

**A counter that stops during the run** (for example because a debugger
disconnects and clears `DEMCR`) is a `BENCH-ERROR` of the case: it gets no
`BENCH` line and the run ends `status=fail`. Two checks, both outside the timed
interval:

- After each case's loop: `DEMCR.TRCENA` and `CTRL.CYCCNTENA` are still set and
  the smallest sample is not 0.
- For each sample: the cycles agree with the uptime around it within 2 ms.
  Both uptime reads round down to a whole ms, which makes their difference
  wrong by less than 1 ms; the other 1 ms is for the code and a possible
  interrupt between an uptime read and its counter read. This finds a counter
  that stopped and was started again, or was rewritten, in mid-sample. A sample
  of 2 ms or less has no lower bound here, and a gap of up to about 3 ms in a
  longer one can pass.

**The clock is computed, not measured:** `m7_root_hz` comes from the PLL and
divider registers. The uptime cannot check it on the board, because SysTick
counts the same core clock and Zephyr converts with the build-time 996 MHz. A
host can. The app prints its uptime just before the header
(`BENCH-INFO at=header`) and just before `BENCH-END` (`BENCH-INFO at=end`). With
the host's arrival times of these two lines:

```
real core clock = sys_clock_hw_cycles_per_sec * (uptime_end - uptime_header) / (host_end - host_header)
```

If that differs from the `hz=` of `CLOCK ns_from=`, every ns figure is off by
that ratio; the cycle counts are not. The error is that of the host's
timestamps (serial and USB delay) over the length of the run.
`scripts/board-console-capture.py` stores the bytes without timestamps, so this
needs a capture that adds them, kept apart from the log the tools read.

## Console output

```
***** delaying boot 45000ms (per build configuration) *****
*** Booting Zephyr OS build v4.5.0 (delayed boot 45000ms) ***
BENCH-INFO app=rt1170_blend_bench board=<target> output=<WxH> iterations=<n>
BENCH-INFO buffers ...                       addresses of the buffers
BENCH-INFO placement ce_blend=<addr> main_stack=<addr>    code and stack, the same in every case
BENCH-INFO abi_check_blend=<0|1>             CE_ABI_CHECK_BLEND()
CLOCK m7_root_hz=<n> sys_clock_hw_cycles_per_sec=<n> SystemCoreClock=<n> (unused)
CLOCK ns_from=<m7_root|sys_clock_hw_cycles_per_sec> hz=<n>
CACHE dcache=<on|off> icache=<on|off> ccr=<hex> ...
DWT lsr=<hex> unlocked=<0|1> ctrl=<hex> count_check_cycles=<n> read_overhead_cycles=<n>
BENCH-INFO at=header uptime_ms=<n>
PRECOMPOSE-BENCH v1 date=@DATE@ soc=nxp,mimxrt1176 output=<WxH> format=XR24 iterations=<n>
CASE-MEM case=<name> dst=<SDRAM|OCRAM|DTCM> src=<...> map=<...|none> dst_surface=<WxH> at=<x>,<y>
CASE-SYNC case=<name> clean=dst rows=<n> row_bytes=<n> calls=<n> start=after_untimed_ce_blend src_invalidate=none    (blend+sync cases only)
CASE-CHECK case=<name> <ok|fail> ...
CASE-CYCLES case=<name> covered=<n> min=<c> median=<c> max=<c>
BENCH case=<name> dst=<WxH> src=<WxH> covered=<n> path=<blend|blend+sync> ns_min=<n> ns_median=<n> ns_max=<n>
...                                         (24 blend cases, then 21 blend+sync cases)
BENCH-INFO at=end uptime_ms=<n>
BENCH-END cases=<n>
BENCH-DONE status=<ok|fail> errors=<n>
```

`BENCH-ERROR` lines say what failed (ABI check, DWT, a refused `ce_blend`,
an unexpected covered count, a stopped cycle counter, a failed D-cache clean, a
check); the run then ends `BENCH-DONE status=fail`.
