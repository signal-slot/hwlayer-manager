# The engine's own time on the i.MX RT1170 Cortex-M7 (Zephyr)

A Zephyr v4.5.0 application for the Cortex-M7 of the i.MX RT1170 that times
the C API of the composition engine
(`crates/composition-ffi/include/composition_engine.h`): `ce_validate_multi`,
`ce_present_multi` and `ce_poll_event`, with the DWT cycle counter. The
backend and the blender are C callbacks in the app that touch no hardware and
no pixels, so only the engine is timed. It prepares two terms of
[`docs/precomposition-latch-budget.md`](../../../docs/precomposition-latch-budget.md)
that no page has for an MCU: `e`, planning and checks before the blend, and
`c`, from the blend's return until the backend has the new state.

**Portability and timing evidence only.** It never counts toward M1 to M3,
and it does not choose the M3-06 third target (that stays the owner's
decision). There is no display code here, and the results are not blend
timings: the app prints no `PRECOMPOSE-BENCH` line.

**Status: no board figure exists yet (not measured).** Built, and run
under an emulator for its function only (2026-12-30, below).

## Build

Prerequisites as for [`rt1170_blend_bench`](../rt1170_blend_bench/README.md):
a Zephyr v4.5.0 workspace with `hal_nxp` and `cmsis_6`
(`scripts/prepare-zephyr.sh`), the Zephyr SDK with `arm-zephyr-eabi`, and Rust
with `thumbv7em-none-eabihf`. From the Zephyr workspace
(`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 -d <build>/rt1170_engine_bench <repo>/tests/board/rt1170_engine_bench
west build -p always -b mimxrt1170_evk@A/mimxrt1176/cm7 -d <build>/rt1170_engine_bench_A <repo>/tests/board/rt1170_engine_bench
```

The build runs cargo itself, as `rt1170_blend_bench` does. Two steps instead
(a library built beforehand): add
`-- -DCOMPOSITION_ENGINE_LIB=/path/to/libcomposition_engine.a`.

| Option | Default | Meaning |
|---|---|---|
| `CONFIG_ENGINE_BENCH_ITERATIONS` | 200 (100 to 1000) | Timed frames per pass over a scene, after two untimed ones. Each gives one sample of every case of the pass; a scene has a warm and a cold pass. |
| `CONFIG_BOOT_DELAY` | 45000 | Milliseconds of uptime before the first line; see "Flash and run". |
| `CONFIG_MAIN_STACK_SIZE` | 24576 | See "Stack". |

Host build 2026-12-30 (Zephyr v4.5.0, Zephyr SDK 1.0.1, rustc 1.100.1): both
commands exited 0 without a compiler warning. Sizes from the link's memory
report (`RAM` is the SDRAM, the board's `zephyr,sram`):

| Revision | FLASH | RAM (SDRAM) |
|---|---|---|
| B | 116604 B | 62848 B |
| A | 116408 B | 62848 B |

## Stack

The engine runs on main's stack, **24576 bytes**. It is based on the deepest
call chain of `ce_present_multi`, **16392 bytes** for `thumbv7em-none-eabihf`
in this build of the library: a compiler figure that leaves out the C
callbacks
([`docs/precomposition-ffi-fill-stack.md`](../../../docs/precomposition-ffi-fill-stack.md)).
The margin of 8184 bytes is for the callbacks, `main` and its callees
(`run_frame` has a frame of about 0.9 KB), `printk` and an exception frame.
That page has no figure for `ce_validate_multi`; its own frame is smaller here
(5688 against 5720 bytes, disassembly) and it runs the same planner.

The app prints how many bytes of the stack were never written
(`main_stack_unused=`).

## Flash and run

Not done here. Flash and capture as the other RT1170 apps
([`rt1170_blend_bench`](../rt1170_blend_bench/README.md), "Flash and run"),
until the `ENGINE-DONE` line. The app does not know the date: note the host's
UTC time at capture.

`main` first waits until **45 s of uptime**, so that the console can be
attached again after a power cycle; count it in the capture's timeout.
Zephyr's own wait for `CONFIG_BOOT_DELAY` wraps after about 4.3 s on this clock
(`rt1170_blend_bench`, "Boot delay"). `-- -DCONFIG_BOOT_DELAY=0` turns it off.

## Cases

Three scenes, in this order. The output is 720x1280 (the EVK's RK055 panel);
layer 0 covers it, layer 1 is 360x640 and centred. The sizes are only numbers
to the engine: no pixel memory exists.

| Scene | Planes | Layers | Compose mask | What the engine does |
|---|---|---|---|---|
| `one-plane` | 1 | 1 | 0 | layer 0 on the plane |
| `two-planes` | 2 | 2 | 0 | each layer on its own plane |
| `composed` | 1 | 2 | 0x2 | layer 1 blended into layer 0's buffer, which goes on the plane |

Thirteen cases. Nine are warm, three per scene:

| Case | Timed call |
|---|---|
| `one-plane-validate`, `two-planes-validate`, `composed-validate` | `ce_validate_multi` |
| `one-plane-present`, `two-planes-present`, `composed-present` | `ce_present_multi`, which plans the frame again itself, then commits |
| `one-plane-poll`, `two-planes-poll`, `composed-poll` | the one `ce_poll_event` that takes a latch from the backend and returns `CE_EVENT_PRESENTED`. In it the engine also queues the release of the previous frame's buffers (1, 2 and 1); the polls that return those are not timed. |

Four are cold: the same calls, each made right after both caches were emptied
("Cold cases"):

| Case | Timed call |
|---|---|
| `one-plane-validate-cold`, `two-planes-validate-cold`, `composed-validate-cold` | `ce_validate_multi` |
| `composed-present-cold` | `ce_present_multi` |

Each scene runs twice, on a fresh engine each time: a warm pass, whose cases
are printed first, then a cold pass. The cold pass makes all three calls of a
frame too, but only the calls in the table above are preceded by the cache
maintenance and reported.

`composed-present` and `composed-present-cold` have four spans each, from timestamps in the callbacks. In every
iteration they add up to the whole call, which the app checks; their medians
need not.

| Span | From | To |
|---|---|---|
| `before_blend` | the call | entry of the blender callback |
| `blender` | entry of the blender callback | its last statement: the cost of the timestamps, no blend |
| `blend_to_commit` | the blender's last statement | entry of the backend's commit callback |
| `rest` | entry of the commit callback | return of the call |

Reading them for the budget (inferred):

- `e` is `before_blend` for a client that only presents. A client that
  validates first adds `composed-validate`. The `-cold` figures are the
  upper-side case of the same terms.
- `blend_to_commit` is the engine's part of `c`. A real backend's commit, up
  to the write that hands over the buffer, comes on top. `rest` is after that
  callback's entry.

Each frame runs in this order: `ce_begin_write` and `ce_finish_write` of its
buffers (two per layer, used in turn), validate, present, the polls that take
the blended layer's release, the latch, the timed poll, the remaining polls.
Only the three calls are timed.

### Cold cases

Before each cold call, `prepare_caches` in `src/main.c` calls
`sys_cache_data_flush_and_invd_all()` (write back and empty the whole D-cache)
and then `sys_cache_instr_invd_all()` (empty the I-cache). It returns before
the uptime and the cycle counter are read for the call, so the maintenance is
outside every timed span. A return value other than 0 is an `ENGINE-ERROR` and
ends the scene.

Read from the Zephyr v4.5.0 tree in `$ZEPHYR_WORKSPACE` (paths from there):

| What | Where |
|---|---|
| Both calls exist; without `CONFIG_CACHE_MANAGEMENT` and `CONFIG_DCACHE` / `CONFIG_ICACHE` they return `-ENOTSUP` | `zephyr/include/zephyr/cache.h:167-173`, `:151-157` |
| `CONFIG_CACHE_MANAGEMENT` is on by default for the M7 core (and is in this app's `.config`, with both caches and `CONFIG_ARCH_CACHE`) | `zephyr/soc/nxp/imxrt/Kconfig.defconfig:86-87` |
| They end in CMSIS `SCB_CleanInvalidateDCache` and `SCB_InvalidateICache` and return 0 | `zephyr/arch/arm/core/cortex_m/cache.c:50-55`, `:93-98` |
| D-cache: DSB, then clean **and** invalidate of every set and way (`DCCISW`), then DSB and ISB | `modules/hal/cmsis_6/CMSIS/Core/Include/m-profile/armv7m_cachel1.h:323-351` |
| I-cache: DSB, ISB, `ICIALLU`, DSB, ISB | the same file, `:93-102` |
| Why not `sys_cache_data_invd_all`: it could drop dirty lines of the current stack, so Zephyr returns `-ENOTSUP`; clean-invalidate "remain[s] available for callers that need safe maintenance" | `zephyr/arch/arm/core/cortex_m/cache.c:35-48` |

- **Safe with the stack in cached memory** (inferred from these lines): the
  stack is in write-back SDRAM, but a dirty line is written to memory before it
  is dropped. A line that the loop itself or an interrupt dirties meanwhile
  stays valid in the cache or is written back in its turn. The I-cache holds no
  dirty data.
- **No barrier of the app's own**: both functions end with DSB and ISB.

**What the figures will not show:**

- **The state after a real blend or a full redraw.** The warm calls repeat with
  nothing in between, so the engine's code and data are mostly in the caches.
  The cold ones start with both caches empty: an upper-side case, because a
  real blend would leave some of the engine's lines in place. The real state is
  probably between the two (inferred, not a proven bound). A real blend also
  leaves dirty lines, which the engine's misses must then write back; the cold
  cases start with none. The engine's state and the stack are in SDRAM, the
  code in flash.
- **A cold start of everything.** The few lines that the return from the
  maintenance and the uptime read bring in are cached again when the timed span
  starts. Branch prediction and the flash controller's prefetch buffers are not
  reset by the app. In `composed-present-cold` the caches are emptied before
  the call only, not at the blender callback, so `blend_to_commit` and `rest`
  profit from what `before_blend` loaded; after a real blend they may not
  (inferred).
- **Larger scenes.** Planning time grows with layers, planes and formats; the
  planes here have two formats each.

Interrupts stay enabled; one that lands in a sample shows in the maximum.

### Checks

The status of every engine call is checked, and so are the plan, the number of
blender and commit calls, the submission identifier and every event. Anything
unexpected is an `ENGINE-ERROR`, ends its scene without the results of the pass
it is in (a failed warm pass also skips the cold one) and makes the last line
say `fail`.

## Clock and cycles

As in `rt1170_blend_bench` ("Clock and cycles"), whose guards this app copies:
the counter must count at the start; after each pass over a scene it must still be enabled
with no sample of 0; and each sample must agree with the uptime around it
within 2 ms. A sample shorter than 2 ms has no lower bound in the last check.
A case that fails gets no `ENGINE-CASE` line.

ns come from the core clock in `CLOCK ns_from=`, which is computed from the
clock registers, not measured. A host that timestamps the `at=header` and
`at=end` lines can check it with that page's formula; the run between them is
short, so set a large `CONFIG_ENGINE_BENCH_ITERATIONS` for this.

## Console output

```
ENGINE-INFO app=rt1170_engine_bench board=<target> iterations=<n> warmup=2
ENGINE-INFO placement ce_present_multi=<addr> engine=<addr> main_stack=<addr>
ENGINE-INFO abi_check=<0|1>                  CE_ABI_CHECK() and CE_ABI_CHECK_PRECOMPOSE()
CLOCK m7_root_hz=<n> sys_clock_hw_cycles_per_sec=<n> SystemCoreClock=<n> (unused)
CLOCK ns_from=<m7_root|sys_clock_hw_cycles_per_sec> hz=<n>
CACHE dcache=<on|off> icache=<on|off> ccr=<hex> ...
DWT lsr=<hex> unlocked=<0|1> ctrl=<hex> count_check_cycles=<n> read_overhead_cycles=<n>
ENGINE-INFO at=header uptime_ms=<n>
ENGINE-BENCH v1 soc=nxp,mimxrt1176 output=720x1280 overlay=360x640 iterations=<n>
ENGINE-SCENE scene=<name> planes=<n> layers=<n> compose_mask=<hex> blended=<n>
ENGINE-CASE case=<name> cycles_min=<n> cycles_median=<n> cycles_max=<n> ns_min=<n> ns_median=<n> ns_max=<n>
ENGINE-SPAN case=<composed-present|composed-present-cold> span=<name> cycles_min=<n> ... ns_max=<n>    (as ENGINE-CASE)
ENGINE-INFO at=end uptime_ms=<n> main_stack_size=<n> main_stack_unused=<n>
ENGINE-DONE status=<ok|fail> cases=<n> errors=<n>
```

| Keyword | Lines in a good run |
|---|---|
| `ENGINE-INFO` | 5 |
| `CLOCK`, `CACHE`, `DWT` | 2, 1, 1 |
| `ENGINE-BENCH` | 1, the header |
| `ENGINE-SCENE` | 3 |
| `ENGINE-CASE` | 13 (9 warm, 4 `-cold`); `cases=` counts them |
| `ENGINE-SPAN` | 8: 4 after `composed-present`, 4 after `composed-present-cold` |
| `ENGINE-ERROR` | 0; the text says what failed |
| `ENGINE-DONE` | 1, always the last line |

The median is the lower middle sample. Zephyr's own boot lines come first.

## Emulated run, 2026-12-30: function only

`src/main.c`, unchanged, was built for Zephyr's `mps2/an500` and run under
QEMU 8.2.2 (installed as
[`mps2_an500_blend_check`](../mps2_an500_blend_check/README.md) says) with
`-icount shift=3` and with `-icount shift=5`. A throwaway wrapper, not in the
repository, stood in for the cycle counter, `SystemCoreClock` and
`fsl_clock.h`, which the emulated board lacks; it also declared the CPU's
caches to Kconfig, counted the cache calls and set `CONFIG_BOOT_DELAY=0`.
**Its timings have no meaning and are not recorded. QEMU models no cache**: the
maintenance code ran, but whether it makes the caches cold was not tested.

- Both runs ended `ENGINE-DONE status=ok cases=13 errors=0` with the line
  counts above and `main_stack_unused=9368`: 15208 of the 24576 bytes were
  used.
- Each cache function was called 808 times: 4 cold cases of 202 frames.
- Without `-icount` some samples were 0 and the app ended `status=fail`: the
  guard refused the stand-in counter.
- Seven runs with a fault put in by the wrapper ended `status=fail`: a counter
  that stops in a warm pass, one that stops in a cold pass, a backend that
  rejects every assignment, a blender that fails, a latch for the wrong
  submission, and an error from either cache call.
