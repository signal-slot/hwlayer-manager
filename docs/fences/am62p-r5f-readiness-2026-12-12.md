# AM62P MCU R5F: two-plane readiness wait on the board, 2026-12-12

**This is not a display result and it counts toward no milestone.** The app
[`tests/board/am62p_r5f_readiness`](../../tests/board/am62p_r5f_readiness/README.md)
runs the two-plane backend's readiness wait (`backends/twoplane`, unchanged)
on the MCU Cortex-R5F of a Toradex Verdin AM62P, behind a stub hardware layer
that touches no register and draws nothing. The readiness flag is set from a
`k_timer` interrupt or from a second thread, never by a DMA or display
completion. Four runs, each on a fresh boot, all `RESULT PASS`.

Tags: **observed 2026-12-12** = shown by a run on the board (or by the build
on the task machine) on 2026-12-12; **read from source** = stated in the
linked file; **inferred** = follows from what was observed and the linked
files, not shown directly. Every figure below carries one of them.

## Not measured

Not measured in this report: real DMA-done interrupts (the flag is set by a
timer interrupt or a second thread, never by a DSS or DMA completion), the
display (no panel, no DSS, no latch of a real controller; the stub draws
nothing), interrupt latency other than what the cycle counter shows in this
setup (the time from the timer's match to the interrupt's entry is outside
every span), and anything that would count toward M3. No M3 scene ran.

## Build (observed 2026-12-12, task machine, x86_64 Linux)

- This repository at `bdb5ed9ec897` (tip of `main` when the session started), app unchanged.
- Zephyr `v4.5.0` (`41d10b597304`), workspace `/opt/zephyrproject`; Zephyr SDK 1.0.1 (`arm-zephyr-eabi-gcc` 14.3.0); rustc 1.100.1 (`20ddd0171` 2026-11-25), cargo 1.100.1; yakogl `main` at `6a66095bcefe` (`6a66095bcefe58243843274c3a8097d73c57a29a`), cloned into the machine's dependency cache.
- Command: the app README's "Build" command with `-DEXTRA_CONF_FILE=ram_console.conf`, board `verdin_am62p/am62p54/mcu_r5f0_0`, build directory under `$TMPDIR`, default `TEST_REPS` (32) and `R5F_CORE_HZ` (800000000).
- **`west build` exit 0**, no compiler or linker warning; the device-tree step printed the three `unknown vendor prefix 'yakogl'` notes the app README records.
- Memory (as the link printed it): RAM 152728 B (1.21% of 12 MB), ATCM 288 B, RSC_TABLE 68 B, RAM_CONSOLE 16 KB; `CONFIG_SYS_CLOCK_HW_CYCLES_PER_SEC=25000000`, `CONFIG_RAM_CONSOLE_BUFFER_SIZE=16384` in `.config`.
- sha256 of the image (`zephyr/zephyr.elf`, copied as `am62p-readiness.elf`, 1149452 bytes as remoteproc reported it): `1553e0740809513721451fd57539ae331bdac785941271a0b58340db91c87f73`.
- sha256 of `scripts/am62p-r5f-run.sh` at `bdb5ed9ec897`: `913ac20032794632b496b03792221148c94c5b6af9f2d541835cc0354128e8cd`.

## Method (observed 2026-12-12, 16:18:35Z to 16:23:41Z UTC)

- Board: Verdin AM62P on Torizon OS 7.6.1+build.38, kernel 6.6.138-7.6.1 (from the Torizon check below). Its address is not written here (`<board>`).
- Driver: [`scripts/am62p-r5f-repeat-runs.sh`](../../scripts/am62p-r5f-repeat-runs-README.md) `<image> 4 0 -- --run-secs 60`, as [the readiness runbook](../am62p-r5f-readiness-runbook.md) section 2 gives it. The initial check showed `remoteproc0` offline, so run 1 had no reboot before it; runs 2 to 4 each followed `ssh <board> -- sudo -n systemctl reboot` and `am62p-torizon-check.sh --boot-id-before` printing `TORIZON UP`. A fifth reboot and a final check followed run 4.
- Per run the driver copied `am62p-r5f-run.sh` and the image to the board's `/tmp` with scp, compared the board copies' sha256 with the host's (equal in all four runs: no run exit 125), and ran `ssh <board> -- sudo -n sh /tmp/am62p-r5f-run.sh --run-secs 60 /tmp/am62p-readiness.elf 0`. No stop file was used (the link-probe run of 2026-12-12 used none either; the run script stops copying at the first `RESULT` line).
- remoteproc booted the image in every run (`Booting fw image am62p-readiness.elf, size 1149452`, then `state-after-run: running`); the run script left `/lib/firmware` without the image and left the core running, as its README says.
- Each log's `trace: ` lines were stripped of the prefix and given to [`check-readiness-log.sh`](../../tests/board/am62p_r5f_readiness/host/check-readiness-log.sh). [`am62p-r5f-readiness-summary.py`](../../scripts/am62p-r5f-readiness-summary-README.md) was also run on the four logs (exit 0, four `PASS`); at the time of the runs it did not read the app's `PMU span` lines and flagged `NO-TICKS` on every row, so the tables below were built from the `TIME` and `PMU span` lines directly. Note, 2026-12-12 (after the runs): the summary was updated to read the `PMU span ... ticks25 min/max/mean` lines, so on these logs it no longer flags `NO-TICKS`; its ticks25 columns are the figures to read, and for the timeout scene the ms columns (about 50 ms) are the ones to read. This changes no observed figure here.
- The cases are the QEMU readiness scenario's ([QEMU page](qemu-twoplane-readiness-2026-12-12.md)): ready, failed and timeout. Nothing here is compared numerically with QEMU, whose timing means nothing.
- The camera on the board's panel was not used: the app touches no display.

## Clock and cycle counter (observed 2026-12-12)

- `PMU enable pmcr 0x41151801 pmcntenset 0x80000000 pmovsr 0x00000000` in all four runs (observed 2026-12-12): `PMCNTENSET` bit 31 set, so the cycle counter's enable took; `pmovsr` was `0x00000000` on every `PMU` line of every run, so no span wrapped.
- The `CLOCK` line of each run (100 ms window against the 25 MHz system timer), verbatim, observed 2026-12-12 (kept out of the console blocks below):

| Run | `CLOCK` line | Tag |
| --- | --- | --- |
| 1 | `CLOCK assumed_hz 800000000 measured_hz 800000319 window_ms 100 system_timer_hz 25000000` | observed 2026-12-12 |
| 2 | `CLOCK assumed_hz 800000000 measured_hz 800000559 window_ms 100 system_timer_hz 25000000` | observed 2026-12-12 |
| 3 | `CLOCK assumed_hz 800000000 measured_hz 800000000 window_ms 100 system_timer_hz 25000000` | observed 2026-12-12 |
| 4 | `CLOCK assumed_hz 800000000 measured_hz 799999600 window_ms 100 system_timer_hz 25000000` | observed 2026-12-12 |

- `PMU calib` (`k_busy_wait(10000)`, both counters around it), observed 2026-12-12: `f_core_hz` 799973203 to 799982001 Hz over the twelve lines.
- So the R5F core clock in this setup is 800 MHz within 0.004% (observed 2026-12-12), and the app's ns columns, converted at its assumed 800000000 Hz, stand within that ratio. This is the clock the counter shows while the core runs; whether the core is clocked during idle is the next point.
- Read overhead, printed and never subtracted (observed 2026-12-12): a back-to-back `PMCCNTR` pair min 6 median 6 cycles; a `k_cycle_get_32` pair min 6 median 6 ticks25 (240 ns), in every run.

## Runs (observed 2026-12-12)

Metrics as the app README defines them: `set-to-wake` is the flag set (a
stamp taken just before the signal, in the interrupt or the second thread) to
the engine thread's wait on the wake-up semaphore returning; `set-to-write`
to the stub's application-plane write; `set-to-dropped` to the poll returning
`dropped`; `present-to-dropped` is the timeout scene's span from before
`ce_present` to `dropped` (no flag is set there). Each `TIME` line is over
the scene's 32 repetitions.


### Run 1

Run script exit 0; `result: RESULT line seen after 7 trace copies`; host check `VERDICT PASS` (exit 0, 20 `ok` lines). Console lines of run 1 (the `trace: ` prefix removed; the `CLOCK` line is in the clock section, the `TIME` and `PMU span` lines are in the table below), observed 2026-12-12:

```
PMU enable pmcr 0x41151801 pmcntenset 0x80000000 pmovsr 0x00000000
PMU overhead pmccntr: pairs 1024 min 6 median 6 unit pmu_cycles
PMU overhead k_cycle_get_32: pairs 1024 min 6 median 6 unit ticks25
PMU calib 1: busy_wait_us 10000 ticks25 250029 pmu_cycles 8000676 f_core_hz 799974802 pmovsr 0x00000000
PMU calib 2: busy_wait_us 10000 ticks25 250023 pmu_cycles 8000539 f_core_hz 799980301 pmovsr 0x00000000
PMU calib 3: busy_wait_us 10000 ticks25 250023 pmu_cycles 8000507 f_core_hz 799977102 pmovsr 0x00000000
SCENE 1 start: cycle counter counts, engine with readiness ops, out-of-table tokens refused, first frame presented: ok
SCENE 2 ready-isr: flag set from a k_timer interrupt, reps 32, presented 32, plane writes in the signaller 0, flag cleared at latch: ok
SCENE 3 ready-thread: flag set from a second thread, reps 32, presented 32, plane writes in the signaller 0, flag cleared at latch: ok
SCENE 4 failed-isr: failure reported from a k_timer interrupt, reps 32, dropped 32, no plane written: ok
SCENE 5 failed-thread: failure reported from a second thread, reps 32, dropped 32, no plane written: ok
SCENE 6 timeout: no signal, readiness timeout 50 ms, reps 32, dropped 32, not before the timeout, at most 2 ms after it, no plane written: ok
SCENE 7 after: frame without a token written by the commit, presented: ok
STACK main unused 9464 of 16384
SUMMARY writes 67 isr_writes 0 vsyncs 322
RESULT PASS (scenes 1-7, reps 32, checks failed 0)
```

Timing, observed 2026-12-12 (cycles: PMCCNTR; ns: the app's conversion at assumed_hz 800000000; ticks25: k_cycle_get_32 at 25 MHz, 40 ns per tick):

| Case | Scene | Metric | Count | Cycles min | Cycles max | Cycles mean | ns min | ns max | ns mean | ticks25 min / max / mean | pmovsr | Tag |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| ready | 2 ready-isr | set-to-wake | 32 | 2515 | 2681 | 2528 | 3143 | 3351 | 3160 | 84 / 96 / 86 | 0x00000000 | observed 2026-12-12 |
| ready | 2 ready-isr | set-to-write | 32 | 3939 | 4852 | 4346 | 4923 | 6065 | 5432 | 129 / 165 / 143 | 0x00000000 | observed 2026-12-12 |
| ready | 3 ready-thread | set-to-wake | 32 | 1554 | 2472 | 2299 | 1942 | 3090 | 2873 | 57 / 84 / 80 | 0x00000000 | observed 2026-12-12 |
| ready | 3 ready-thread | set-to-write | 32 | 3447 | 4853 | 4023 | 4308 | 6066 | 5028 | 114 / 159 / 133 | 0x00000000 | observed 2026-12-12 |
| failed | 4 failed-isr | set-to-wake | 32 | 1930 | 2674 | 2469 | 2412 | 3342 | 3086 | 69 / 93 / 85 | 0x00000000 | observed 2026-12-12 |
| failed | 4 failed-isr | set-to-dropped | 32 | 13221 | 33087 | 15657 | 16526 | 41358 | 19571 | 423 / 1047 / 497 | 0x00000000 | observed 2026-12-12 |
| failed | 5 failed-thread | set-to-wake | 32 | 1383 | 2688 | 2289 | 1728 | 3360 | 2861 | 51 / 90 / 78 | 0x00000000 | observed 2026-12-12 |
| failed | 5 failed-thread | set-to-dropped | 32 | 11882 | 25773 | 14924 | 14852 | 32216 | 18655 | 378 / 813 / 473 | 0x00000000 | observed 2026-12-12 |
| timeout | 6 timeout | present-to-dropped | 32 | 188675 | 205576 | 195380 | 235843 | 256970 | 244225 | 1245492 / 1288458 / 1262038 | 0x00000000 | observed 2026-12-12 |

### Run 2

Run script exit 0; `result: RESULT line seen after 7 trace copies`; host check `VERDICT PASS` (exit 0, 20 `ok` lines). Console lines of run 2 (the `trace: ` prefix removed; the `CLOCK` line is in the clock section, the `TIME` and `PMU span` lines are in the table below), observed 2026-12-12:

```
PMU enable pmcr 0x41151801 pmcntenset 0x80000000 pmovsr 0x00000000
PMU overhead pmccntr: pairs 1024 min 6 median 6 unit pmu_cycles
PMU overhead k_cycle_get_32: pairs 1024 min 6 median 6 unit ticks25
PMU calib 1: busy_wait_us 10000 ticks25 250029 pmu_cycles 8000660 f_core_hz 799973203 pmovsr 0x00000000
PMU calib 2: busy_wait_us 10000 ticks25 250017 pmu_cycles 8000323 f_core_hz 799977901 pmovsr 0x00000000
PMU calib 3: busy_wait_us 10000 ticks25 250023 pmu_cycles 8000507 f_core_hz 799977102 pmovsr 0x00000000
SCENE 1 start: cycle counter counts, engine with readiness ops, out-of-table tokens refused, first frame presented: ok
SCENE 2 ready-isr: flag set from a k_timer interrupt, reps 32, presented 32, plane writes in the signaller 0, flag cleared at latch: ok
SCENE 3 ready-thread: flag set from a second thread, reps 32, presented 32, plane writes in the signaller 0, flag cleared at latch: ok
SCENE 4 failed-isr: failure reported from a k_timer interrupt, reps 32, dropped 32, no plane written: ok
SCENE 5 failed-thread: failure reported from a second thread, reps 32, dropped 32, no plane written: ok
SCENE 6 timeout: no signal, readiness timeout 50 ms, reps 32, dropped 32, not before the timeout, at most 2 ms after it, no plane written: ok
SCENE 7 after: frame without a token written by the commit, presented: ok
STACK main unused 9464 of 16384
SUMMARY writes 67 isr_writes 0 vsyncs 322
RESULT PASS (scenes 1-7, reps 32, checks failed 0)
```

Timing, observed 2026-12-12 (cycles: PMCCNTR; ns: the app's conversion at assumed_hz 800000000; ticks25: k_cycle_get_32 at 25 MHz, 40 ns per tick):

| Case | Scene | Metric | Count | Cycles min | Cycles max | Cycles mean | ns min | ns max | ns mean | ticks25 min / max / mean | pmovsr | Tag |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| ready | 2 ready-isr | set-to-wake | 32 | 2515 | 2994 | 2538 | 3143 | 3742 | 3172 | 84 / 108 / 86 | 0x00000000 | observed 2026-12-12 |
| ready | 2 ready-isr | set-to-write | 32 | 3945 | 4884 | 4403 | 4931 | 6105 | 5503 | 132 / 168 / 145 | 0x00000000 | observed 2026-12-12 |
| ready | 3 ready-thread | set-to-wake | 32 | 1578 | 2415 | 2308 | 1972 | 3018 | 2885 | 57 / 84 / 79 | 0x00000000 | observed 2026-12-12 |
| ready | 3 ready-thread | set-to-write | 32 | 3571 | 4629 | 4080 | 4463 | 5786 | 5100 | 120 / 153 / 135 | 0x00000000 | observed 2026-12-12 |
| failed | 4 failed-isr | set-to-wake | 32 | 1930 | 2682 | 2464 | 2412 | 3352 | 3080 | 66 / 90 / 84 | 0x00000000 | observed 2026-12-12 |
| failed | 4 failed-isr | set-to-dropped | 32 | 12996 | 32143 | 14944 | 16245 | 40178 | 18680 | 414 / 1017 / 475 | 0x00000000 | observed 2026-12-12 |
| failed | 5 failed-thread | set-to-wake | 32 | 1375 | 2592 | 2279 | 1718 | 3240 | 2848 | 51 / 90 / 78 | 0x00000000 | observed 2026-12-12 |
| failed | 5 failed-thread | set-to-dropped | 32 | 12296 | 21686 | 14212 | 15370 | 27107 | 17765 | 390 / 684 / 451 | 0x00000000 | observed 2026-12-12 |
| timeout | 6 timeout | present-to-dropped | 32 | 186839 | 205992 | 192774 | 233548 | 257490 | 240967 | 1247964 / 1288419 / 1262048 | 0x00000000 | observed 2026-12-12 |

### Run 3

Run script exit 0; `result: RESULT line seen after 7 trace copies`; host check `VERDICT PASS` (exit 0, 20 `ok` lines). Console lines of run 3 (the `trace: ` prefix removed; the `CLOCK` line is in the clock section, the `TIME` and `PMU span` lines are in the table below), observed 2026-12-12:

```
PMU enable pmcr 0x41151801 pmcntenset 0x80000000 pmovsr 0x00000000
PMU overhead pmccntr: pairs 1024 min 6 median 6 unit pmu_cycles
PMU overhead k_cycle_get_32: pairs 1024 min 6 median 6 unit ticks25
PMU calib 1: busy_wait_us 10000 ticks25 250026 pmu_cycles 8000640 f_core_hz 799980801 pmovsr 0x00000000
PMU calib 2: busy_wait_us 10000 ticks25 250017 pmu_cycles 8000299 f_core_hz 799975501 pmovsr 0x00000000
PMU calib 3: busy_wait_us 10000 ticks25 250023 pmu_cycles 8000491 f_core_hz 799975502 pmovsr 0x00000000
SCENE 1 start: cycle counter counts, engine with readiness ops, out-of-table tokens refused, first frame presented: ok
SCENE 2 ready-isr: flag set from a k_timer interrupt, reps 32, presented 32, plane writes in the signaller 0, flag cleared at latch: ok
SCENE 3 ready-thread: flag set from a second thread, reps 32, presented 32, plane writes in the signaller 0, flag cleared at latch: ok
SCENE 4 failed-isr: failure reported from a k_timer interrupt, reps 32, dropped 32, no plane written: ok
SCENE 5 failed-thread: failure reported from a second thread, reps 32, dropped 32, no plane written: ok
SCENE 6 timeout: no signal, readiness timeout 50 ms, reps 32, dropped 32, not before the timeout, at most 2 ms after it, no plane written: ok
SCENE 7 after: frame without a token written by the commit, presented: ok
STACK main unused 9464 of 16384
SUMMARY writes 67 isr_writes 0 vsyncs 322
RESULT PASS (scenes 1-7, reps 32, checks failed 0)
```

Timing, observed 2026-12-12 (cycles: PMCCNTR; ns: the app's conversion at assumed_hz 800000000; ticks25: k_cycle_get_32 at 25 MHz, 40 ns per tick):

| Case | Scene | Metric | Count | Cycles min | Cycles max | Cycles mean | ns min | ns max | ns mean | ticks25 min / max / mean | pmovsr | Tag |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| ready | 2 ready-isr | set-to-wake | 32 | 2515 | 2830 | 2533 | 3143 | 3537 | 3166 | 84 / 102 / 86 | 0x00000000 | observed 2026-12-12 |
| ready | 2 ready-isr | set-to-write | 32 | 3929 | 4848 | 4352 | 4911 | 6060 | 5440 | 129 / 168 / 144 | 0x00000000 | observed 2026-12-12 |
| ready | 3 ready-thread | set-to-wake | 32 | 1610 | 2528 | 2328 | 2012 | 3160 | 2910 | 57 / 87 / 80 | 0x00000000 | observed 2026-12-12 |
| ready | 3 ready-thread | set-to-write | 32 | 3623 | 4793 | 4103 | 4528 | 5991 | 5128 | 120 / 156 / 135 | 0x00000000 | observed 2026-12-12 |
| failed | 4 failed-isr | set-to-wake | 32 | 1930 | 2714 | 2465 | 2412 | 3392 | 3081 | 69 / 93 / 85 | 0x00000000 | observed 2026-12-12 |
| failed | 4 failed-isr | set-to-dropped | 32 | 13165 | 32028 | 14974 | 16456 | 40035 | 18717 | 420 / 1014 / 476 | 0x00000000 | observed 2026-12-12 |
| failed | 5 failed-thread | set-to-wake | 32 | 1184 | 2416 | 2186 | 1480 | 3020 | 2732 | 45 / 84 / 76 | 0x00000000 | observed 2026-12-12 |
| failed | 5 failed-thread | set-to-dropped | 32 | 10876 | 17666 | 13713 | 13595 | 22082 | 17141 | 348 / 558 / 436 | 0x00000000 | observed 2026-12-12 |
| timeout | 6 timeout | present-to-dropped | 32 | 185316 | 206642 | 192123 | 231645 | 258302 | 240153 | 1250496 / 1288446 / 1262123 | 0x00000000 | observed 2026-12-12 |

### Run 4

Run script exit 0; `result: RESULT line seen after 7 trace copies`; host check `VERDICT PASS` (exit 0, 20 `ok` lines). Console lines of run 4 (the `trace: ` prefix removed; the `CLOCK` line is in the clock section, the `TIME` and `PMU span` lines are in the table below), observed 2026-12-12:

```
PMU enable pmcr 0x41151801 pmcntenset 0x80000000 pmovsr 0x00000000
PMU overhead pmccntr: pairs 1024 min 6 median 6 unit pmu_cycles
PMU overhead k_cycle_get_32: pairs 1024 min 6 median 6 unit ticks25
PMU calib 1: busy_wait_us 10000 ticks25 250020 pmu_cycles 8000460 f_core_hz 799982001 pmovsr 0x00000000
PMU calib 2: busy_wait_us 10000 ticks25 250017 pmu_cycles 8000331 f_core_hz 799978701 pmovsr 0x00000000
PMU calib 3: busy_wait_us 10000 ticks25 250023 pmu_cycles 8000491 f_core_hz 799975502 pmovsr 0x00000000
SCENE 1 start: cycle counter counts, engine with readiness ops, out-of-table tokens refused, first frame presented: ok
SCENE 2 ready-isr: flag set from a k_timer interrupt, reps 32, presented 32, plane writes in the signaller 0, flag cleared at latch: ok
SCENE 3 ready-thread: flag set from a second thread, reps 32, presented 32, plane writes in the signaller 0, flag cleared at latch: ok
SCENE 4 failed-isr: failure reported from a k_timer interrupt, reps 32, dropped 32, no plane written: ok
SCENE 5 failed-thread: failure reported from a second thread, reps 32, dropped 32, no plane written: ok
SCENE 6 timeout: no signal, readiness timeout 50 ms, reps 32, dropped 32, not before the timeout, at most 2 ms after it, no plane written: ok
SCENE 7 after: frame without a token written by the commit, presented: ok
STACK main unused 9464 of 16384
SUMMARY writes 67 isr_writes 0 vsyncs 322
RESULT PASS (scenes 1-7, reps 32, checks failed 0)
```

Timing, observed 2026-12-12 (cycles: PMCCNTR; ns: the app's conversion at assumed_hz 800000000; ticks25: k_cycle_get_32 at 25 MHz, 40 ns per tick):

| Case | Scene | Metric | Count | Cycles min | Cycles max | Cycles mean | ns min | ns max | ns mean | ticks25 min / max / mean | pmovsr | Tag |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| ready | 2 ready-isr | set-to-wake | 32 | 2515 | 2784 | 2537 | 3143 | 3480 | 3171 | 84 / 99 / 86 | 0x00000000 | observed 2026-12-12 |
| ready | 2 ready-isr | set-to-write | 32 | 3970 | 4742 | 4340 | 4962 | 5927 | 5425 | 132 / 159 / 143 | 0x00000000 | observed 2026-12-12 |
| ready | 3 ready-thread | set-to-wake | 32 | 1570 | 2495 | 2321 | 1962 | 3118 | 2901 | 57 / 87 / 80 | 0x00000000 | observed 2026-12-12 |
| ready | 3 ready-thread | set-to-write | 32 | 3539 | 4941 | 4171 | 4423 | 6176 | 5213 | 120 / 162 / 138 | 0x00000000 | observed 2026-12-12 |
| failed | 4 failed-isr | set-to-wake | 32 | 1930 | 3026 | 2487 | 2412 | 3782 | 3108 | 69 / 102 / 85 | 0x00000000 | observed 2026-12-12 |
| failed | 4 failed-isr | set-to-dropped | 32 | 12837 | 40318 | 15407 | 16046 | 50397 | 19258 | 411 / 1272 / 489 | 0x00000000 | observed 2026-12-12 |
| failed | 5 failed-thread | set-to-wake | 32 | 1344 | 2576 | 2229 | 1680 | 3220 | 2786 | 48 / 87 / 77 | 0x00000000 | observed 2026-12-12 |
| failed | 5 failed-thread | set-to-dropped | 32 | 12372 | 15658 | 14010 | 15465 | 19572 | 17512 | 396 / 498 / 445 | 0x00000000 | observed 2026-12-12 |
| timeout | 6 timeout | present-to-dropped | 32 | 186849 | 210034 | 192870 | 233561 | 262542 | 241087 | 1250598 / 1288443 / 1262138 | 0x00000000 | observed 2026-12-12 |

## Over all runs

Over all 4 runs, observed 2026-12-12 (min of the runs' minima, max of the runs' maxima, mean of the runs' means; each run's mean is over its 32 repetitions, so the overall mean is over 128 repetitions):

| Case | Scene | Metric | Count | Cycles min | Cycles max | Cycles mean | ns min | ns max | ns mean | ticks25 min / max | Tag |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| ready | 2 ready-isr | set-to-wake | 128 | 2515 | 2994 | 2534 | 3143 | 3742 | 3167 | 84 / 108 | observed 2026-12-12 |
| ready | 2 ready-isr | set-to-write | 128 | 3929 | 4884 | 4360 | 4911 | 6105 | 5450 | 129 / 168 | observed 2026-12-12 |
| ready | 3 ready-thread | set-to-wake | 128 | 1554 | 2528 | 2314 | 1942 | 3160 | 2892 | 57 / 87 | observed 2026-12-12 |
| ready | 3 ready-thread | set-to-write | 128 | 3447 | 4941 | 4094 | 4308 | 6176 | 5117 | 114 / 162 | observed 2026-12-12 |
| failed | 4 failed-isr | set-to-wake | 128 | 1930 | 3026 | 2471 | 2412 | 3782 | 3089 | 66 / 102 | observed 2026-12-12 |
| failed | 4 failed-isr | set-to-dropped | 128 | 12837 | 40318 | 15246 | 16046 | 50397 | 19056 | 411 / 1272 | observed 2026-12-12 |
| failed | 5 failed-thread | set-to-wake | 128 | 1184 | 2688 | 2246 | 1480 | 3360 | 2807 | 45 / 90 | observed 2026-12-12 |
| failed | 5 failed-thread | set-to-dropped | 128 | 10876 | 25773 | 14215 | 13595 | 32216 | 17768 | 348 / 813 | observed 2026-12-12 |
| timeout | 6 timeout | present-to-dropped | 128 | 185316 | 210034 | 193287 | 231645 | 262542 | 241608 | 1245492 / 1288458 | observed 2026-12-12 |


## Reading (inferred from the figures observed 2026-12-12)

- **Flag set to wait return.** From the timer interrupt (ready-isr, failed-isr) the wait returned 1930 to 3026 cycles after the flag was set, 2.4 to 3.8 µs at the observed clock (observed 2026-12-12, over 256 repetitions); from the second thread (ready-thread, failed-thread) 1184 to 2688 cycles, 1.5 to 3.4 µs (observed 2026-12-12). The interrupt path includes the interrupt-to-thread hand-off; the timer's match to the interrupt's entry is outside the span; the thread path excludes the setter's own wake-up (inferred, [cycle counter source note](../am62p-r5f-cycle-counter-source.md) section 6 and [wake-path note](../am62p-r5f-readiness-wake-path-source.md)).
- **Spread across runs** is small for the ready and failed spans: the per-run means of ready-isr set-to-wake are 2528, 2538, 2533 and 2537 cycles (observed 2026-12-12). The maxima move more (2681 to 2994 cycles for the same span, observed 2026-12-12); the single large failed-isr set-to-dropped maxima (32028 to 40318 cycles, observed 2026-12-12) against means near 15000 cycles are one or a few repetitions, which the app's aggregates do not identify.
- **The timeout scene's cycle figures are not a duration.** Its `present-to-dropped` cycles (185316 to 210034, which the app converts to 231645 to 262542 ns, observed 2026-12-12) disagree with the 25 MHz counter over the same spans: ticks25 1245492 to 1288458, 49.8 to 51.5 ms at 40 ns per tick, means 1262038 to 1262138 ticks25, 50.5 ms (observed 2026-12-12), which agrees with the 50 ms readiness timeout and with the scene's own check (`not before the timeout, at most 2 ms after it`: ok in every run). The scene is the only one whose span holds idle time (the engine thread waits for 50 ms). So `PMCCNTR` stops while the core sits in `WFI` in the idle thread (inferred; the cycle counter source note's open point "counts through `WFI`" is answered no for this setup). Use the ticks25 column for that scene; its cycle and ns columns count only the cycles the core ran.
- **The other spans hold no idle time that matters.** Their ticks25 means agree with the cycle means once the extra counter reads at each end are allowed for: ready-isr set-to-wake mean 2528 cycles, 3160 ns, against mean 86 ticks25, 3440 ns, in run 1 (observed 2026-12-12); the difference is about one `k_cycle_get_32` read pair (240 ns, observed 2026-12-12). A span of a few µs is only a coarse cross-check at 40 ns per tick (inferred).
- Every run printed `STACK main unused 9464 of 16384` and `SUMMARY writes 67 isr_writes 0 vsyncs 322` (observed 2026-12-12): no plane write in any signaller.

## Host check verdicts (observed 2026-12-12)

| Run | Run script exit | `check-readiness-log.sh` | Exit |
| --- | --- | --- | --- |
| 1 | 0 | `VERDICT PASS` | 0 |
| 2 | 0 | `VERDICT PASS` | 0 |
| 3 | 0 | `VERDICT PASS` | 0 |
| 4 | 0 | `VERDICT PASS` | 0 |

The driver exited 0 (every run set up; final check `TORIZON UP`).

## Torizon check after the last action

Output of `scripts/am62p-torizon-check.sh`, run after the last action of the
session at 2026-12-12T16:23:41Z (after the driver's final reboot and its own
final check, which also printed `TORIZON UP`). The board is back on its
Torizon boot chain (owner rule) with the R5F core offline. The `BOOT_ID`
value is omitted; the address is not printed by the script.

```
DATE 2026-12-12T16:23:41Z
OS_ID torizon
OS_NAME Torizon OS
OS_VERSION_ID 7.6.1-build.38
OS_PRETTY_NAME Torizon OS 7.6.1+build.38 (scarthgap)
OS_VARIANT Docker
KERNEL 6.6.138-7.6.1
UPTIME  16:23:41 up 1 min,  1 user,  load average: 1.00, 0.41, 0.15
BOOT_ID <omitted>
PROC_UPTIME 98.51
OSTREE * torizon ea00696984e94a270419b6d2f7130a17db6c2feca21a498c101dee2d22536f1c.0
OSTREE     Version: 7.6.1+build.38-tcbuilder.20260708041001
OSTREE     origin refspec: torizon
SYSTEMD running
REMOTEPROC remoteproc0 name 79000000.r5f state offline firmware am62p-mcu-r5f0_0-fw
TORIZON UP
```

