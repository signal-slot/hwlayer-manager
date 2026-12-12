# AM62P MCU R5F: two-plane readiness wait (Zephyr, no display)

**This is not a display result.** The app runs the two-plane backend's
readiness wait (`backends/twoplane`, its flag table and
`ce_twoplane_token_ready`) on the MCU Cortex-R5F of a Toradex Verdin AM62P,
behind a stub hardware layer that touches no register and draws nothing. The
readiness signal comes from a `k_timer` interrupt or a second thread, not
from a real DMA-done interrupt. Nothing here counts toward M3.

Status (2026-12-12, when the app was added): **built on the host, not run on any board.** The build
is recorded in [Build result](#build-result-2026-12-12). A run in QEMU on a
different Cortex-R5 machine is recorded in
[QEMU smoke run](#qemu-smoke-run-2026-12-12); it is not a hardware result.
The board run is a separate item (`readiness-run` of plan #420).

Board runs (2026-12-12): **run four times on the Verdin AM62P MCU R5F**, each
on a fresh boot, through `scripts/am62p-r5f-repeat-runs.sh` and
`scripts/am62p-r5f-run.sh`; every run printed
`RESULT PASS (scenes 1-7, reps 32, checks failed 0)` and the host check gave
`VERDICT PASS` (observed 2026-12-12). The `CLOCK` and `PMU calib` lines put
the core clock at 800 MHz (observed 2026-12-12). The timeout scene's cycle
figures under-count, because `PMCCNTR` stops while the core idles
(inferred from the runs of 2026-12-12); use its ticks25 column. Figures, method and the final
Torizon check are in
[docs/fences/am62p-r5f-readiness-2026-12-12.md](../../../docs/fences/am62p-r5f-readiness-2026-12-12.md).
Still not a display result and not toward M3.

## What it is

The cases are those of the QEMU readiness scenario in
[../../zephyr/qemu_engine](../../zephyr/qemu_engine/README.md) (its
`src/twoplane_ready.c`, run once in QEMU on 2026-12-12:
[docs/fences/qemu-twoplane-readiness-2026-12-12.md](../../../docs/fences/qemu-twoplane-readiness-2026-12-12.md)),
built for the R5F board target as the link probe
[../am62p_r5f_m3_03_link](../am62p_r5f_m3_03_link/README.md) is built:

| Part | Where it comes from |
| --- | --- |
| the two-plane backend | `backends/twoplane/ce_twoplane.c`, by path (never copied, never edited) |
| the engine | `libcomposition_engine.a`, built exactly as the link probe's `CMakeLists.txt` builds it (`composition-ffi-staticlib`, `--no-default-features --features panic-handler`, `--target armv7r-none-eabihf`), into the build directory |
| the hardware layer | `src/hw_stub.c`: the fake two-plane driver of the QEMU scenario (shadow and active plane copies in RAM, one commit per plane write, latched at the next vsync), plus a cycle-counter stamp of the application-plane write. It touches no register |
| the vsync | a 16 ms `k_timer` (`src/main.c`) that calls the stub's frame start |
| the readiness signal | a one-shot `k_timer` (its expiry function runs in the system timer's interrupt) or a second, cooperative thread (`setter_tid`, above `main`), as separate scenes |
| the cycle counter | `src/ccnt.c`, `src/ccnt.h`: the Cortex-R5 PMU cycle counter `PMCCNTR` (CP15 c9), enabled by the app at start (`PMCR.E` on, `PMCR.D` off so it counts every cycle) |

There is no device-tree overlay, no I2C, no GPIO and no display driver.
yakogl's `driver/` module is used only for the Verdin AM62P board and the
AM62P54 SoC that `tests/board` extends; none of its display drivers is
enabled.

## Scenes

Each timed scene runs `TEST_REPS` repetitions (default 32, a CMake cache
variable). The signal comes 20 to 26 ms after the present
(`20 + rep % 7`), so that it falls at different points of the 16 ms vsync
period. The engine thread (`main`) feeds `k_uptime_get()` to
`ce_advance_time`, polls the engine and waits on the backend's wake-up
semaphore (`k_sem_take`, 2 ms at most) between polls.

| n | Name | What happens | Timed |
| --- | --- | --- | --- |
| 1 | `start` | PMU counts; `CE_ABI_CHECK`; backend and engine with `CE_SET_READINESS_OPS`; token 16 refused by `set_readiness`, token 0 by `ce_twoplane_token_ready`; first frame presented | the `CLOCK` line |
| 2 | `ready-isr` | `ce_finish_write_ready` (token 3), present: held, nothing written. The `k_timer` interrupt calls `ce_twoplane_token_ready` (no plane written in it); the engine thread's next poll writes the application plane; the vsync latches it: `presented`, the old buffer `released`, the flag cleared | `set-to-wake`, `set-to-write` |
| 3 | `ready-thread` | as 2, the flag set from the second thread | `set-to-wake`, `set-to-write` |
| 4 | `failed-isr` | `ce_finish_write_ready` (token 5), present: held. The interrupt hands the token to the engine thread and gives the same wake-up (the engine is not thread safe, so `ce_readiness_failed` runs on the engine thread): `dropped`, both buffers `released`, no plane written | `set-to-wake`, `set-to-dropped` |
| 5 | `failed-thread` | as 4, from the second thread | `set-to-wake`, `set-to-dropped` |
| 6 | `timeout` | `ce_set_readiness_timeout(50)`, `ce_finish_write_ready` (token 7, never set), present: held; the engine drops it not before 50 ms of engine time; no plane written | `present-to-dropped` |
| 7 | `after` | a frame without a token: written by the commit, `presented` | |

The metrics, all in `PMCCNTR` cycles and in ns at the assumed clock:

- `set-to-wake`: from the stamp taken just before the signal (in the
  interrupt or the second thread) to the engine thread's first return from
  its wait on the wake-up semaphore that sees the signal. This is the
  "flag set to the wait returning" time.
- `set-to-write`: from the same stamp to the stub's `set_app_buffer`, which
  the engine thread's poll calls once it finds the flag set.
- `set-to-dropped`: from the stamp to the engine thread's poll returning the
  `dropped` event (after its `ce_readiness_failed`).
- `present-to-dropped`: scene 6 has no signal; from just before
  `ce_present` to the poll returning `dropped`. The engine's time is
  `k_uptime_get()` in ms, so the drop comes 50 ms (engine time) after the
  `ce_finish_write_ready` plus the poll period.

A failed check prints `FAIL <line> <condition>` and ends its scene `FAIL`;
the scenes after it print `not run, an earlier scene failed: FAIL`, since the
engine's state is then unknown.

## Clock

`R5F_CORE_HZ` (CMake cache variable, default `800000000`) is the core clock
the cycle counts are converted to ns with. **It is inferred**, not read from
this repository or from the board: 800 MHz is the MCU R5F's rated maximum as
TI's AM62P data sheet gives it, recalled, not checked against the data sheet
in this item, and the clock the firmware sets is not known. No device tree
in this repository, in Zephyr `v4.5.0` (`dts/arm/ti/j722s_mcu_r5.dtsi`
gives only the 25 MHz `timebase-frequency`) or in yakogl's `driver/` at
`88358973d15b` gives the R5F's core clock; the only 800 MHz there is the
GPU's clock in `dts/arm64/ti/ti_am62p54_a53.dtsi` (read from source,
2026-12-12). The app does not ask the system firmware. To check it, the app prints one `CLOCK` line:
`measured_hz` is `PMCCNTR`'s rate over 100 ms of the system timer
(`k_cycle_get_32()`, `CONFIG_SYS_CLOCK_HW_CYCLES_PER_SEC=25000000` in this
build's `.config`, the TI DM timer). If `measured_hz` and `assumed_hz`
differ, the ns figures are wrong by that ratio and the cycle figures stand;
rebuild with `-DR5F_CORE_HZ=<Hz>` or convert by hand.

## Build

The board target and the command are those of
[../am62p_r5f_hello](../am62p_r5f_hello/README.md) and the link probe. Use
west from the Zephyr virtual environment (`/opt/zephyr-venv/bin` on the
machine used), a Zephyr workspace prepared as
[docs/zephyr-workspace.md](../../../docs/zephyr-workspace.md) describes
(`ZEPHYR_WORKSPACE`), the Zephyr SDK (`ZEPHYR_SDK_INSTALL_DIR`) and a
checkout of yakogl's `main` (`YAKOGL_DIR`). For the board, through
`scripts/am62p-r5f-run.sh`, build with the console in the remoteproc trace
buffer:

```sh
cd "$ZEPHYR_WORKSPACE"
west build -p always -b verdin_am62p/am62p54/mcu_r5f0_0 -d <build-dir> <repo>/tests/board/am62p_r5f_readiness \
    -- -DBOARD_ROOT=<repo>/tests/board -DSOC_ROOT=<repo>/tests/board -DDTS_ROOT=<repo>/tests/board \
       -DZEPHYR_EXTRA_MODULES="$YAKOGL_DIR/driver" -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR" \
       -DEXTRA_CONF_FILE=ram_console.conf
```

Without `-DEXTRA_CONF_FILE=ram_console.conf` the console is the board's UART
(`mcu_uart0`), as in the hello app, and the trace buffer stays empty. Other
options: `-DTEST_REPS=<n>`, `-DR5F_CORE_HZ=<Hz>`. Use a build directory
outside `/tmp` and outside the tracked tree (for example `$TMPDIR`). The
image for remoteproc is `<build-dir>/zephyr/zephyr.elf`.

## Build result (2026-12-12)

Everything in this section is observed on 2026-12-12, on an x86_64 Linux
host (a host build, not a board result), with:

- Zephyr `v4.5.0` (`41d10b597304`), workspace `/opt/zephyrproject`
- Zephyr SDK 1.0.1 (`arm-zephyr-eabi-gcc` 14.3.0)
- rustc 1.100.1 (`20ddd0171` 2026-11-25), cargo 1.100.1
- yakogl `main` at `88358973d15b` (`88358973d15b196a57faa0b35587e4ff263300dc`)
- this repository at `bc39696a6fed` plus this directory

**Both builds exit 0** (`west build` exit code 0), with no compiler or linker
warning. The device-tree step prints the three
`unknown vendor prefix 'yakogl'` notes that the hello app and the link probe
also print. `ce_twoplane.c` is compiled from `backends/twoplane` by path.

Memory use, as the link prints it:

| Region | `-DEXTRA_CONF_FILE=ram_console.conf` | default (UART console) | Size |
| --- | --- | --- | --- |
| FLASH | 0 B | 0 B | 0 B |
| RAM | 151152 B (1.20%) | 152912 B (1.22%) | 12 MB |
| ATCM | 288 B | 288 B | 32 KB |
| BTCM | 0 B | 0 B | 32 KB |
| RSC_TABLE | 68 B | 16 B | 64 KB |
| RAM_CONSOLE | 16 KB | 0 B | 64 KB |
| DRAM | 0 B | 0 B | 12 MB |
| IDT_LIST | 0 B | 0 B | 32 KB |

From the `ram_console.conf` build's ELF and `.config`: `.resource_table`
at `0x9b900000` (68 bytes), `ram_console_buf` at `0x9b910000`,
`CONFIG_RAM_CONSOLE_BUFFER_SIZE=16384`, `CONFIG_SYS_CLOCK_TICKS_PER_SEC=10000`,
`CONFIG_TI_DM_TIMER=y`, `CONFIG_DCACHE=y`. The disassembly has 10
`mrc 15, 0, rN, cr9, cr13, {0}` (`PMCCNTR` reads).

## QEMU smoke run (2026-12-12)

**Not a hardware result, and its timing is not a measurement.** To check the
app's logic before a board session, the same source was built for Zephyr's
`qemu_cortex_r5` (a Xilinx ZynqMP RPU model, not the AM62P; built with
`-DCONFIG_FP_HARDABI=y`, no board root) and run in
`qemu-system-xilinx-aarch64` from the SDK's host tools with `-icount
shift=3` (observed 2026-12-12). It printed `RESULT PASS (scenes 1-7, reps
32, checks failed 0)`, every `SCENE` line `ok`, and
`STACK main unused 9544 of 16384`. Its `CLOCK` line read
`measured_hz 37594193` against `assumed_hz 800000000`: QEMU's PMU and timer
follow the instruction count, so its cycle and ns figures mean nothing. Its
output, as a fixture of the log check, is
[host/fixtures/pass.log](host/fixtures/pass.log).

## PMU lines (counter read-backs and calibration)

Added after the `docs/am62p-r5f-cycle-counter-source.md` handoff. The cycle
counter source note's open points (a) to (e) were **not** in the app before
(read from `src/`, 2026-12-12: `ccnt_enable` printed nothing; no `k_cycle_get_32`
beside any PMU delta; no `PMOVSR` read; no overhead line; only the CLOCK line's
100 ms window as a clock check). They are now, on new `PMU` lines. The
`READINESS`, `CLOCK`, `SCENE`, `TIME`, `STACK`, `SUMMARY` and `RESULT` lines
are unchanged. Nothing printed here has been run on a board; the figures in the
examples are placeholders.

| Handoff point | Line | Where |
| --- | --- | --- |
| (a) PMCR and PMCNTENSET read-back | `PMU enable pmcr 0x<hex> pmcntenset 0x<hex> pmovsr 0x<hex>`, once, after `READINESS`. PMCNTENSET bit 31 clear means the enable was refused | `src/main.c` `main`, `src/ccnt.c` |
| (b) 25 MHz delta next to each PMU delta | `PMU span <n> <name> <metric>: count <c> pmu_cycles_mean <m> ticks25 min <a> max <b> mean <t> tb_count <c> pmovsr 0x<hex>`, one after each `TIME` line, over the same repetitions and the same spans (`k_cycle_get_32()`, 25 MHz, ticks of 40 ns). The 25 MHz stamp is taken before the PMU stamp at the signal (and after it at the wake, the write and the drop), so a ticks25 span holds one extra counter read at each end that the PMU span does not. Aggregates, not per-repetition pairs, to keep the 16 KB console buffer | `src/main.c` `stat_add_tb`, `stat_print_tb`; `src/hw_stub.c` |
| (c) PMOVSR overflow bit | the `pmovsr` field of every `PMU span` and `PMU calib` line; read, then bit 31 cleared, so it says "wrapped since the previous PMU line". One per timed scene, not per repetition | `ccnt_pmovsr_take` |
| (d) read overhead | `PMU overhead pmccntr: pairs 1024 min <c> median <c> unit pmu_cycles` and the same for `k_cycle_get_32` (`unit ticks25`): back-to-back read pairs, interrupts not locked, median from a 256-bin histogram. Printed, never subtracted | `src/main.c` `overhead_line`, in scene 1 |
| (e) f_core calibration | `PMU calib <i>: busy_wait_us 10000 ticks25 <t> pmu_cycles <p> f_core_hz <hz> pmovsr 0x<hex>`, three spans of `k_busy_wait(10000)`, both counters read around it; `f_core_hz = pmu_cycles * 25000000 / ticks25` (the 25 MHz is `system_timer_hz` of the CLOCK line). Independent of the CLOCK line's 100 ms window | `src/main.c` `calib_lines`, in scene 1 |

`PMU enable`, `overhead` and `calib` lines come before the first `SCENE`
line (they run in scene 1's body, after the `CLOCK` line, before `SCENE 1`).

The host check accepts these lines (see [Host check](#host-check)); a log
without them still passes with a note.

**Mapping to `scripts/am62p-r5f-pmu-calib.py`** (plan item `pmu-calib`; it
had not merged when this was written, so this follows its input fields
`kind`, `name`, `pmu_delta`, `ref_delta`, `overflow`, `overhead` as the
script's header lists them in the review branch; check against its README
once merged): a `PMU calib` line is `kind=cal`, `pmu_delta=<pmu_cycles>`,
`ref_delta=<ticks25>`, `overflow=` bit 31 of `pmovsr` (0 or 1); a `PMU span`
line is `kind=span`, `name=<name>/<metric>`, `pmu_delta=<pmu_cycles_mean>`,
`ref_delta=<ticks25 mean>`, `overflow=` bit 31 of `pmovsr` (these are means
over `count` repetitions, not single spans); a `PMU overhead pmccntr` line is
`kind=overhead`, `pmu_delta=<min>` (or `<median>`; say which). The `PMU`
lines are `key value` pairs separated by spaces, so a short awk or sed turns
them into its `key=value` form.

## Output

One line each, in this order (the figures are placeholders):

```
readiness: two-plane readiness wait on the AM62P MCU R5F, stub hardware layer, no display, not a display result
READINESS reps 32 vsync_ms 16 set_delay_ms 20..26 ready_timeout_ms 50 latch_timeout_ms 200
CLOCK assumed_hz 800000000 measured_hz <hz> window_ms 100 system_timer_hz 25000000
(PMU enable / PMU overhead / PMU calib lines, see "PMU lines"; PMU span lines follow each TIME line)
SCENE 1 start: cycle counter counts, engine with readiness ops, out-of-table tokens refused, first frame presented: ok
TIME 2 ready-isr set-to-wake: count 32 cycles min <c> max <c> mean <c> ns min <ns> max <ns> mean <ns>
TIME 2 ready-isr set-to-write: count 32 cycles min ... 
SCENE 2 ready-isr: flag set from a k_timer interrupt, reps 32, presented 32, plane writes in the signaller 0, flag cleared at latch: ok
...  (scenes 3 to 6 alike: TIME lines, then the SCENE line)
SCENE 7 after: frame without a token written by the commit, presented: ok
STACK main unused <bytes> of 16384
SUMMARY writes <n> isr_writes 0 vsyncs <n>
RESULT PASS (scenes 1-7, reps 32, checks failed 0)
```

`RESULT FAIL (scenes failed <n>, checks failed <n>)` otherwise. The run takes
about 6 s of board time with the default 32 repetitions (inferred from the
delays: 64 ready reps of about 40 ms, 64 failed reps of about 25 ms, 32
timeout reps of about 52 ms).

## Run on the board

Through [scripts/am62p-r5f-run.sh](../../../scripts/am62p-r5f-run.sh), with
the `ram_console.conf` build copied to the board under `/tmp`, as the hello
app and the link probe were run (see their reports). The script stops copying
the trace buffer at the first line starting with `RESULT`:

```sh
am62p-r5f-run.sh --run-secs 60 --log /tmp/am62p-readiness.log /tmp/<image>.elf <remoteproc> [STOPFILE]
```

Then check the log on the host:

```sh
sh tests/board/am62p_r5f_readiness/host/check-readiness-log.sh <copied log>
```

The core is left running and a second image needs a reboot (the run
script's header). The board's Torizon boot chain must be confirmed up over
ssh before a session ends ([docs/am62p-torizon-recovery.md](../../../docs/am62p-torizon-recovery.md)).

## Host check

[host/check-readiness-log.sh](host/check-readiness-log.sh) (POSIX `sh` and
`awk`) takes a captured log and checks the `READINESS` and `CLOCK` lines, the `PMU` lines if present (format; calib deltas non-zero; overhead min <= median; span count equal to its `TIME` line's; ticks25 min <= mean <= max; a refused enable is a note),
the seven `SCENE` lines (order, names, `ok`/`FAIL`), the `TIME` lines each
scene that ran owes (format, min <= mean <= max, ns matching cycles at
`assumed_hz` within 1 ns, count equal to the repetitions for a scene that
ended `ok`) and one `RESULT` line that agrees with the scenes. Partial lines
from a trace copy taken mid-line are reported as notes and ignored. It ends
with `VERDICT PASS` (exit 0), `VERDICT FAIL: ...` (exit 1) or
`VERDICT INCOMPLETE: ...` (exit 3, no `RESULT` line); usage errors exit 2.

```sh
sh tests/board/am62p_r5f_readiness/host/check-readiness-log.test.sh
```

runs it on the fixtures in `host/fixtures/` (`pass.log` from the QEMU smoke
run, without PMU lines; `pass-pmu.log`, synthetic: `pass.log` plus made-up PMU lines, not a run; `fail.log`, synthetic; `truncated.log` and `missing-result.log`, cut
from `pass.log`) and on variants it makes from `pass.log` (CRLF, a partial
line, a short `RESULT`, contradictions, a wrong count, ns that do not match
the cycles, a missing `CLOCK` or `TIME` line, scenes out of order or
misnamed). On 2026-12-12 it passed under `sh`, `dash` and `busybox sh`
(observed 2026-12-12, host).

## Not measured

- On the board, since the runs of 2026-12-12 (not measured there)
  ([report](../../../docs/fences/am62p-r5f-readiness-2026-12-12.md)): the
  time from the timer's match to the interrupt's entry, and the timeout
  scene's duration in cycles (the cycle counter stops in idle, inferred from
  the runs of 2026-12-12; its ticks25 column holds the duration).
- A real DMA-done interrupt: the signal is a `k_timer` expiry or a thread.
- The display: the stub draws nothing; no panel, no DSS, no latch of a real
  controller. Nothing here counts toward M3.
- The R5F core clock (see [Clock](#clock)): no longer only inferred; on
  2026-12-12 the board runs' `CLOCK` lines showed `measured_hz` 799999600 to
  800000559 (observed 2026-12-12).
