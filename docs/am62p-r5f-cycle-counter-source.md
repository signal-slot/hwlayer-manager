# AM62P MCU R5F: the PMU cycle counter and the core clock, for the readiness board app's timing

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Source study, 2026-12-12. Nothing here is measured: no board was used, no image was built, no figure is a result. It is the
source basis for the "time from flag set to the wait returning" line of `tests/board/am62p_r5f_readiness` (written by
another item; this note does not touch it). Tags: **read from source** (the file and line are given), **inferred**
(reasoning, or architecture-manual knowledge that is not in this workspace), **not measured**.

Sources read (read from source, 2026-12-12): Zephyr `v4.5.0` in `$ZEPHYR_WORKSPACE` (`/opt/zephyrproject/zephyr`,
`VERSION` lines 1-4), this repository's board definition under `tests/board/`, and the repository's earlier reports. TI
documentation was not downloaded: the one TI figure used (the core's maximum clock) comes from a web search snippet of
the AM62P datasheet SPRSP89 (read 2026-12-12), tagged below.

## Answer in short

| Question | Answer | Tag |
|---|---|---|
| Does Zephyr v4.5.0 enable or use the R5 PMU cycle counter? | **No.** No `PMCR`, `PMCNTENSET` or `PMCCNTR` access exists under `arch/arm`, `soc`, `drivers`, `include` or `subsys`; the only hits are Cortex-M DWT code (`arch/arm/include/cortex_m/dwt.h:100,132`) and AArch64 PMUv3 (`arch/arm64/core/pmuv3.c`). Neither this repository's `tests/board/soc/ti/k3/am62px/*.c` nor the boot code touches it | read from source |
| Does `CONFIG_TIMING_FUNCTIONS` work on this core? | **Not as a cycle counter.** `ARCH_HAS_TIMING_FUNCTIONS` is selected for ARM only `if CPU_CORTEX_M_HAS_DWT` (`arch/arm/core/Kconfig:36`); `CPU_CORTEX_R5` (`arch/arm/core/cortex_a_r/Kconfig:166-172`) does not select it, and `subsys/timing/timing.c:22-27` then calls `arch_timing_init()`, which no Cortex-A/R file defines. The app must read the PMU itself | read from source; link failure inferred (not built) |
| What does `k_cycle_get_32()` count on this image? | The **MCU_TIMER0** counter `TCRR` (`drivers/timer/ti_dmtimer.c:132-143`), at `SYS_CLOCK_HW_CYCLES_PER_SEC` = the CPU node's `timebase-frequency`, 25 MHz (`dts/arm/ti/j722s_mcu_r5.dtsi:27`; `kernel/Kconfig:759-760`). It is **not** the core clock | read from source |
| Core clock | Not set anywhere in this repository or in Zephyr's devicetree. TI's datasheet gives an upper limit of 800 MHz for the MCU R5F; the frequency the system firmware actually sets on the Verdin is **not read** | read from source (absence); TI figure: web-search snippet of SPRSP89, inferred as a ceiling |
| Counter width, wrap | 32 bits; wraps after 2^32 core cycles (table below) | inferred (ARM architecture) |
| Conversion | `ns = delta_cycles * 1e9 / f_core`, with `f_core` an input the report must state and mark | inferred |

## 1. Enabling and reading `PMCCNTR` on a Cortex-R5

All register encodings in this section are from the ARM Architecture Reference Manual (ARMv7-A/R, performance
monitors) and the Cortex-R5 TRM, **neither of which is in this workspace**: the whole section is **inferred** and must be
checked against the manual before the app is trusted. The first board run shows whether it works (a counter that does
not advance is visible at once; see section 5).

| Step | Instruction (AArch32, CP15) | Bit | Tag |
|---|---|---|---|
| Read `PMCR` | `mrc p15, 0, <Rt>, c9, c12, 0` | - | inferred |
| Enable the counters | set `PMCR.E` (bit 0), write back with `mcr p15, 0, <Rt>, c9, c12, 0` | E = bit 0 | inferred |
| Reset the cycle counter to 0 | set `PMCR.C` (bit 2); the bit reads as 0 and self-clears | C = bit 2 | inferred |
| Divide by 64 | `PMCR.D` (bit 3): 0 counts every core cycle, 1 counts every 64th | D = bit 3 | inferred |
| Enable the cycle counter | `mcr p15, 0, <Rt>, c9, c12, 1` (`PMCNTENSET`) with bit 31 set | C-enable = bit 31 | inferred |
| Read the counter | `mrc p15, 0, <Rt>, c9, c13, 0` (`PMCCNTR`) | 32-bit value | inferred |
| Overflow flag | `PMOVSR` `mrc p15, 0, <Rt>, c9, c12, 3`, bit 31 set on a wrap; write 1 to clear | bit 31 | inferred |
| User access | `PMUSERENR` `c9, c14, 0`, bit 0 `EN`; privileged code does not need it | EN = bit 0 | inferred |

Sequence for the app, privileged mode, once at start: `PMCR |= E | C` (D left 0 for single-cycle resolution), then
`PMCNTENSET = 1 << 31`. Zephyr threads run privileged here: the link probe's `prj.conf` has no `CONFIG_USERSPACE`, and
the board defconfig sets `CONFIG_ARM_MPU=n` (`tests/board/boards/toradex/verdin_am62p/verdin_am62p_am62p54_mcu_r5f0_0_defconfig:10`),
so `PMUSERENR` is not needed (read from source: the two files; the consequence is inferred). An ISR reads the counter the
same way as a thread: the PMU is not banked by mode.

Things the manual excerpt cannot settle from here, each to be checked on the first run:

- Whether the Cortex-R5 integration lets the PMU count at all when the debug-enable inputs are tied off (`DBGEN`,
  `NIDEN`): inferred, not read.
- Whether `PMCCNTR` keeps counting while the core sits in `WFI` (the idle thread does: `arch/arm/core/cortex_a_r/cpu_idle.c:55`
  `SLEEP_IF_ALLOWED(__WFI)`). **Answered for this setup: it does not** (inferred, from figures observed 2026-12-12; see the
  [readiness report](fences/am62p-r5f-readiness-2026-12-12.md)). Over the 50 ms timeout scene, `PMCCNTR` advanced only
  185316 to 210034 cycles (observed 2026-12-12), while the 25 MHz counter showed about 50.5 ms over the same spans
  (ticks25 1245492 to 1288458, means near 1262100, observed 2026-12-12). The scene is the only one whose span holds idle
  time, so the counter stops in `WFI` in the idle thread (inferred). A span that includes idle time is therefore short by the
  idle time; use the report's ticks25 column as the duration for such spans. The cycle column counts only cycles the core ran.
- Whether `PMCR.D` is writable on this core: inferred. The app does not need it.

## 2. Width and wrap time

The counter is 32 bits wide (inferred from the architecture). With `D = 0` it counts core cycles; with `D = 1` every 64th.

| Core clock `f_core` | Wrap, `D = 0` (2^32 / f) | Wrap, `D = 1` (64 x that) | Resolution, `D = 0` | Tag |
|---|---|---|---|---|
| 800 MHz (TI datasheet ceiling) | 5.369 s | 343.6 s | 1.25 ns | inferred (arithmetic; frequency is a ceiling, not the board's) |
| 400 MHz (illustration only) | 10.737 s | 687.2 s | 2.5 ns | inferred (arithmetic; the frequency is an assumption) |
| 25 MHz `TCRR` of `k_cycle_get_32` (for comparison) | 171.80 s | not applicable | 40 ns | read from source (rate), inferred (arithmetic) |

The readiness scenarios (ready, failed, timeout) are all shorter than a few seconds by the QEMU scenario's own
timeouts only if the timeout case is kept short; a timeout case longer than the wrap (about 5 s at 800 MHz) returns a (about 5 s: inferred)
wrong subtraction without any sign of it. The app should keep every timed span far below the wrap, and read `PMOVSR`
bit 31 after the span: set means at least one wrap (inferred). A single wrap is recovered by the unsigned 32-bit
subtraction `end - start`; two or more cannot be told from none.

## 3. Does Zephyr v4.5.0 already use it for this board?

- **PMU: no** (read from source, 2026-12-12). Searches over `arch`, `soc`, `drivers`, `include` and `subsys` for `PMCCNTR`,
  `c9, c12..c14` and `pmccntr` find only `arch/arm64/core/pmuv3.c` (AArch64, includes a CPU-clock calibration at lines 83-131
  that has no AArch32 counterpart) and nothing under `arch/arm/core/cortex_a_r`.
- **Timing subsystem:** `include/zephyr/timing/timing.h:319-323` and `subsys/timing/timing.c:22-27` choose the board, SoC or
  arch hooks; only Cortex-M with a DWT provides the arch hooks (`arch/arm/core/cortex_m/CMakeLists.txt:56-57`
  builds `timing.c`; `arch/arm/core/Kconfig:36`). So `timing_counter_get()` is unavailable on this R5 unless the app
  defines `CONFIG_SOC_HAS_TIMING_FUNCTIONS` hooks itself. The simpler route is an app-local inline `mrc`.
- **This repository:** `tests/board/soc/ti/k3/am62px/soc_r5.c:56-63` (`soc_early_init_hook`) only enables the caches
  (`sys_cache_data_enable`, `sys_cache_instr_enable`) and unlocks control partitions; `soc_r5_fixups.c` handles the VIM and
  the timer's posted mode. No PMU access (read from source). No app under `tests/board/am62p_r5f*` sets
  `CONFIG_TIMING_FUNCTIONS` (read from source: `grep` over `prj.conf` and `*.conf`).
- **System timer:** `chosen { zephyr,system-timer = &systick_timer; }` (`dts/arm/ti/j722s_mcu_r5.dtsi:20-22`), node
  `systick_timer: timer@4800000` of `ti,am654-timer` (same file, from line 59), driver `drivers/timer/ti_dmtimer.c`.
  `sys_clock_cycle_get_32()` returns `TCRR` (lines 132-143, under a spinlock), and `arch_k_cycle_get_32()` calls it
  (`include/zephyr/arch/arm/misc.h:22-27`). `SYS_CLOCK_HW_CYCLES_PER_SEC` comes from `timebase-frequency` = `DT_FREQ_M(25)`
  (`j722s_mcu_r5.dtsi:27`; `kernel/Kconfig:759-760`). The board file sets no `clksel` property (the binding has an optional one,
  `dts/bindings/timer/ti,am654-timer.yaml:18-26`), so the driver does not select a clock source
  (`ti_dmtimer.c:169-176` is skipped): what feeds `MCU_TIMER0` is the reset or firmware default, **not read** (inferred to be the
  25 MHz the DT states). Observed 2026-12-11 (`docs/am62p-r5f-run-report-2026-12-11.md:139`): the R5F's `k_uptime_get`
  advanced 1000 ms per tick over ten ticks, which supports the 25 MHz rate to the poll granularity of that report only. (observed 2026-12-11)

## 4. The MCU R5F core clock

- **This repository's board definition does not state it** (read from source, 2026-12-12). The board DTS
  (`tests/board/boards/toradex/verdin_am62p/verdin_am62p_am62p54_mcu_r5f0_0.dts:51-55`) enables `cpu@0` with no `clock-frequency`;
  `tests/board/dts/arm/ti/am62p54_mcu_r5.dtsi` includes Zephyr's `ti/j722s_mcu_r5.dtsi` and adds no CPU clock;
  `dts/arm/armv7-r.dtsi` has none either. The only clock values in the tree are `timebase-frequency` (25 MHz, the timer), (read from source)
  the console UART's `clock-frequency = <48000000>` (`dts/arm/ti/j722s_mcu.dtsi:28`) and `mcu_rti0` 25 MHz (line 38): none is the core's. (read from source)
- **No TISCI client on this core** (`tests/board/dts/arm/ti/am62p54_mcu_r5.dtsi:24-32`), so nothing in the image asks the system
  firmware for a clock or reads one. The core therefore runs at whatever the system firmware (Device Manager) and the
  boot flow set before Linux's remoteproc starts the core (inferred; the remoteproc path is in
  `docs/am62p-r5f-remoteproc-source.md`).
- **TI documentation:** the AM62P datasheet (SPRSP89) lists the MCU Cortex-R5F as running at up to 800 MHz (web-search (inferred ceiling)
  snippet read 2026-12-12; the page with the clock table was not opened, so "up to" is the only reading). **inferred**:
  the Verdin's operating frequency may be lower; Linux's `k3-am62p` device tree may carry an `assigned-clocks`
  entry that was not read. Do not publish a nanosecond figure with 800 MHz as an observed frequency. (inferred)
- **Repository evidence about speed, indirect:** the board defconfig comment records a loop iteration of 630 ns with the (read from source)
  caches off (`verdin_am62p_am62p54_mcu_r5f0_0_defconfig:3-5`, "measured" by that file's author; no date, no
  report: read from source, not a figure of this note). It carries no clock value.
- **How the report should obtain `f_core` without guessing:** (a) count PMU cycles against `k_cycle_get_32()` (25 MHz (inferred)
  `TCRR`) over a busy-wait span (for example `k_busy_wait` for 100 ms, which uses the system timer: inferred) and compute
  `f_core = d_pmu * 25e6 / d_tcrr`; or (b) read the clock from Linux (`/sys/kernel/debug/clk/clk_summary`, an inferred
  location) before starting the core. (a) is the only one inside the app. Either gives a measured figure only
  once run; until then every ns value is "not measured".

## 5. Overhead of reading the counter

| Item | Statement | Tag |
|---|---|---|
| One `mrc p15, 0, Rt, c9, c13, 0` | a CP15 move, a few core cycles, not necessarily one; the exact count is in the Cortex-R5 TRM (not read) | inferred |
| Two reads around nothing (`end - start` with no code between) | the app should print this as its own line (`overhead_cycles`) from at least 1000 back-to-back pairs (minimum and median), and keep the raw readiness values unsubtracted in the log | inferred (recommendation); value not measured |
| A `printk` between reads | not an overhead to subtract: on this image the console is the RAM buffer (`prj.conf` of the link probe: `CONFIG_RAM_CONSOLE=y`), but the format and copy cost is still large and must stay outside the timed span | read from source (config); cost not measured |
| Cache and TLB effects of the first read | none for a CP15 read; but the code path around it is cached DDR (`CONFIG_CACHE_MANAGEMENT=y`, defconfig line 5), so the first pass through the ISR and the wait is slower than later ones: report the first run separately | read from source (config); effect inferred |

## 6. What a "flag set to wait returned" time includes and excludes

The span is `t0 = PMCCNTR` read immediately before the store that sets the readiness flag, `t1 = PMCCNTR` read immediately after
the wait function returns in the waiting thread. Both reads are in the app (inferred design; the app is another item's).

**Includes** (inferred from Zephyr's design; none of it measured):

- the flag store itself, the work of whatever wakes the waiter (the flag-set function's own signalling, here
  `ce_twoplane`'s readiness table, whose source this item does not touch);
- the cost of the first `mrc` pair's own overhead (section 5), a few cycles;
- the scheduler: marking the waiting thread ready, the reschedule decision, and the context switch
  (`arch/arm/core/cortex_a_r/switch.S`, `swap_helper.S`), if the waiter slept;
- for a **timer-ISR setter**: nothing before `t0`, because `t0` is read inside the ISR. The time from the timer's
  match to ISR entry is **excluded** (interrupt latency, VIM dispatch, `isr_wrapper.S`); the ISR-to-thread
  hand-off after `t0` is **included**, including the exit path that runs the scheduler (`exc_exit.S`);
- for a **second-thread setter**: the span starts when that thread runs, so the setter's own wake-up from its
  `k_sleep`/`k_busy_wait` is excluded; the preemption switch to the waiter after `t0` is included, and if both threads
  have the same priority a time slice or a cooperative yield could delay the waiter (inferred; priorities are the app's).

**Excludes:**

- the wait's own start-up before the flag is set (waiter's entry cost; unless `t0` is taken before it);
- timer ISR latency and any tick alignment of the timer: the timer interrupt fires on a tick boundary of `MCU_TIMER0`
  (`ti_dmtimer.c:74-106`), and the setter's `k_timer` expiry is rounded to a tick (`CONFIG_SYS_CLOCK_TICKS_PER_SEC` not
  checked here), so the set instant is not the programmed instant;
- the console: lines are printed after `t1`.

**Pitfalls** (all inferred):

- A wait that **times out** has no flag-set instant; it measures timeout accuracy against the kernel clock (`t1 - t0` where `t0` is
  before the wait starts), a different quantity. Name it differently in the log.
- If the core stops counting in `WFI` (section 1), spans that contain idle time under-count. The cross-check: print the
  `k_cycle_get_32()` (25 MHz) delta of the same span beside the PMU delta; at 25 MHz each tick is 40 ns, and for spans (inferred)
  of microseconds the `TCRR` delta is only a coarse sanity check, but for the timeout case (milliseconds) the two should
  agree after the conversion below; a disagreement exposes a stopped or mis-set `f_core`.
- Interrupts during the span (the system tick at its configured rate, the console) add to the figure; they are part of it
  and not separated.
- A write to the flag from a ISR and a cached read in the waiter: the flag is in cacheable DDR with a single core, so no
  coherence delay (read from source: the board has one core and `CONFIG_CACHE_MANAGEMENT=y`; the single-core reading is
  inferred).

## 7. Conversion

```
delta_cycles = (uint32_t)(t1 - t0)                    # unsigned 32-bit; valid if the span < one wrap
cycles       = delta_cycles << (6 if PMCR.D else 0)   # D = 1: each count is 64 core cycles
ns           = cycles * 1000 / f_core_MHz             # 64-bit integer arithmetic; f_core_MHz integer or use kHz
```

Equivalent: `ns = cycles * 1e9 / f_core_Hz`. Use `uint64_t` for the product: `delta_cycles * 1000` overflows 32 bits above
4.29 million counts. With `D = 0` the resolution is one core period (1.25 ns at 800 MHz, inferred), so the
conversion does not lose precision at integer MHz. Report both the raw cycle delta and `f_core` that was used, and tag
`f_core` as observed (with its date and method, section 4) or as an assumed value; a figure converted with an assumed
`f_core` is not an observation.

## 8. Which inputs are read from source and which are inferred

| Input | Status |
|---|---|
| Zephyr v4.5.0 has no AArch32 PMU use; `TIMING_FUNCTIONS` is Cortex-M only; `k_cycle_get_32` is the `TCRR` at 25 MHz | read from source (files and lines above) |
| The board definition sets no core clock; no TISCI client; no `clksel` | read from source |
| TI ceiling of 800 MHz for the MCU R5F | secondary: a web-search snippet of the datasheet, the page not opened; treat as inferred |
| `PMCR`, `PMCNTENSET`, `PMCCNTR`, `PMOVSR`, `PMUSERENR` encodings and bits; 32-bit width; divide-by-64 | inferred (ARM manuals not in the workspace) |
| PMU works with this integration; `D` writable | inferred, to be tested on the first run |
| `PMCCNTR` stops in `WFI` (idle thread); ticks25 is the duration for spans with idle time | inferred from figures observed 2026-12-12, [readiness report](fences/am62p-r5f-readiness-2026-12-12.md) |
| Operating core clock on the Verdin | **not measured**; to be obtained by calibration against `TCRR` or from Linux |
| Reading overhead in cycles; interrupt latency; scheduler cost; any ns figure | **not measured** |

Open points for the app and its report: (1) enable sequence from section 1 executed at start and its read-back of `PMCR` and
`PMCNTENSET` printed, so a refused enable is visible; (2) `f_core` by calibration and the date of that run; (3) the `overhead_cycles` line; (4) the
`TCRR` delta beside each PMU delta; (5) `PMOVSR` after each timed span; (6) the timeout case labelled as timeout accuracy.
None counts toward M3 (display path, real DMA-done interrupts): not measured.
