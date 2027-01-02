# RT1170 cm7: how long after the frame event the engine should know of a latch, worked out before the measurement

Host-only page, 2027-01-02. **Nothing here is measured.** No board was used.

**Portability and timing evidence only.** This page never counts toward M1 to M3
and does not choose the M3-06 third target; that choice stays with the owner.

It says what [`rt1170_event_delay`](../tests/board/rt1170_event_delay/README.md)
should print, so that a wrong figure is noticed. The app is for the term `d` of
[`precomposition-latch-budget.md`](precomposition-latch-budget.md) §2. As in
[`rt1170-blend-expectation.md`](rt1170-blend-expectation.md) ("the blend page"):

- **Floor**: the core cannot be faster under the stated rules.
- **Question above**: a deliberately pessimistic estimate. A result above it
  needs an explanation first. It is not a proven maximum.

Tags: **[S]** read from source (file and function). **[C]** counted by running
the linked image in an emulator without timing (section 8). **[I]** inferred:
calculated or assumed. Every cycle count, time and statement without a tag is
**[I]**.

## 1. Check table

At 996 MHz, default options, 600 frames. "Any" is every one of min, median and
max.

| `case=` | `span=` | floor, cycles | floor, ns | question above, cycles | question above, us | applies to |
|---|---|---|---|---|---|---|
| `woken`, `poll` | `event_to_handler_at_most` | 33 | 33 | 21379 | 21.5 | floor: any. Question: median only (section 3) |
| `woken` | `handler_to_thread` | 315 | 316 | 79101 | 79.5 | any |
| | `thread_to_engine` | 279 | 280 | 66213 | 66.5 | any |
| | `handler_to_engine` | 594 | 596 | 142756 | 143.4 | any |
| `woken-blend` | the same three spans | as `woken` | as `woken` | as `woken` | as `woken` | any, but see section 6 |
| `poll` | `handler_to_thread` | 0 | 0 | 1082389 | 1086.8 | any |
| | `thread_to_engine` | 247 | 247 | 66213 | 66.5 | any |
| | `handler_to_engine` | 247 | 247 | 1146346 | 1151.0 | any |

What to expect inside those ranges:

- **`woken`:** the median of `handler_to_engine` nearer the floor than the
  question figure, because most of the question figure is cache misses (section 4).
- **`poll`:** `handler_to_engine` with a median near half the poll period, a
  minimum near 0 and a maximum near the period, 1000 us. With the older panel
  shield this can fail without any fault (section 5.3).
- **`woken-blend`:** slower than `woken`, mostly from data misses.
- **The counters:** `late=0` in every case. `empty_wakes=0` in both semaphore
  cases, about 9000 to 10000 in `poll` (section 5.4). `inside_poll=0` except
  perhaps a few in `poll`.

## 2. Rules used

**Clock:** 996 MHz **[S]** ([`rt1170-cm7-memory-source.md`](rt1170-cm7-memory-source.md)
section 4). ns = cycles / 0.996. `CYCCNT` and SysTick both count it: the SysTick
driver selects the processor clock unless the devicetree names an external one
**[S]** (`drivers/timer/cortex_m_systick.c`, `SYSTICK_CTRL_CLKSOURCE_MSK_GET`),
and the app prints the clock it uses.

**Formulas**, from the blend page (its sections 4 and 12.2), with **I**
instructions, **B** branches, **T** `it` instructions, **L** loads, **M**
multiplies, **X** and **Y** extra words of multi-word loads and stores:

```
floor           = (I - B - T) / 2
core, no miss   = I + 2 L + M + B + 3 X + Y
question above  = core, no miss
                + 747 per flash line + 301.8 per SDRAM line
                + 100 per device access + 50 per exception step
```

| term | value | tag |
|---|---|---|
| flash line of 32 bytes | 0.75 us = 747 cycles | **[I]**, assumed on the blend page, section 12.2 |
| SDRAM line of 32 bytes, read and one write-back | 2 x 151.5 ns = 301.8 cycles | **[I]**, assumed there too |
| device access (eLCDIF, SysTick, MPU, `SCB`, `CYCCNT`) | 100 cycles | **[I]**, assumed here without a source |
| exception entry or return | 50 cycles | **[I]**, assumed here without a source |

- **The question figure assumes that every line the path touches misses once.**
  The code is in flash, and kernel data, engine state and stacks are in SDRAM
  **[S]** (the memory page, section 1).
- **The last two assumptions carry little.** In `handler_to_engine` of `woken`
  they are 3950 of 142756 cycles.
- **The floors charge nothing** for misses, device accesses or exceptions.

**What gets no number, because no source read here gives one:**

- the time from the eLCDIF setting its flag to the core taking the interrupt;
- the time of one eLCDIF register access, and of exception entry and return;
- the wait for SDRAM while the eLCDIF scans out or a blend's writes are queued.
  It is in no figure on this page.

## 3. Common to all paths: frame event to handler

The app cannot see the event itself. It prints an upper bound: the handler's time
minus the time just before the last flag read that found the flag clear **[S]**
(`watch_flag` and `on_event` in `tests/board/rt1170_event_delay/src/main.c`).

| # | step | where | tag |
|---|---|---|---|
| 1 | The background thread reads `CYCCNT`, then `CTRL1`, finds the flag clear and stores the time | `watch_flag` | [S] |
| 2 | The eLCDIF sets the frame-done flag and raises IRQ 54 | hardware | [I], no number |
| 3 | The core finishes or abandons the current instruction, stacks 8 words and enters the vector | hardware | [I], no number |
| 4 | The wrapper looks up the handler in the interrupt table | `arch/arm/core/cortex_m/isr_wrapper.c`, `_isr_wrapper` | [S] |
| 5 | The driver reads and clears the flags, compares `CUR_BUF`, disables the interrupt and gives its own semaphore, on which nobody waits here | `drivers/display/display_mcux_elcdif.c`, `mcux_elcdif_isr` | [S] |
| 6 | The driver takes its callback semaphore and calls the callback, which reads `CYCCNT` first | `mcux_elcdif_isr`, `on_event` | [S] |

| | I | B | T | L | M | X | Y | flash lines | SDRAM lines | device accesses | exception steps |
|---|---|---|---|---|---|---|---|---|---|---|---|
| shortest **[C]** | 86 | 18 | 1 | 24 | 0 | 6 | 15 | 20 | 8 | 6 | 1 |
| longest **[C]** | 107 | 22 | 1 | 34 | 0 | 6 | 15 | 23 | 10 | 9 | 1 |

- **Floor:** (86 - 18 - 1) / 2 = 33.5 cycles, rounded down. The shortest run is 86
  instructions if the VSYNC flag is not pending with the frame-done flag, 89 if
  it is, because the driver then also disables that interrupt **[C]**.
- **Question above:** 230 + 23 x 747 + 10 x 301.8 + 9 x 100 + 50 = 21379 cycles.
  **For the median only.** A maximum has no figure: the timer interrupt has the
  same priority (section 5.1), so the handler waits for it if it is running. In
  `poll` it runs every 1 ms, so some events should meet it.
- **Spread:** one turn of the flag loop, 19 instructions **[C]**, at least 7.5
  cycles. The turn really lasts as long as its eLCDIF read, which has no number.
  The run gives it: mean turn = 604 x `frame_interval` / `rounds`, in cycles.
  Above about 1.4e9 `rounds` the loop would be faster than its floor.
- **If nothing misses,** core time is at most 230 cycles. A median far above that
  is mostly the eLCDIF register accesses or misses, which this span cannot separate.

`woken-blend` prints "not visible" for this span, so nothing bounds it there. The
path is the same, but the handler's stack and data lines have probably been
evicted by the blend.

## 4. Path `woken`: the handler wakes the client

The client waits in `k_sem_take` with a timeout of 1000 ms **[S]** (`client_wait`).

| # | step | where | span | tag |
|---|---|---|---|---|
| 1 | Store the event record, enable the eLCDIF interrupt again | `on_event`, `ELCDIF_EnableInterrupts` | `handler_to_thread` | [S] |
| 2 | `k_sem_give` finds the client waiting, cancels its 1000 ms timeout and makes it ready | `kernel/sem.c`, `z_impl_k_sem_give` | | [S] |
| 3 | The time slice is reset for the new thread: the old 20 ms slice timeout is removed and SysTick programmed | `slice_reset`, `z_try_abort_timeout`, `timer_core_arm` | | [C] |
| 4 | A new slice timeout is added and SysTick programmed again | `slice_reset`, `z_add_timeout`, `timer_core_arm` | | [C] |
| 5 | The driver gives its callback semaphore back, the wrapper pends PendSV | `mcux_elcdif_isr`, `arch/arm/core/cortex_m/exc_exit.c`, `z_arm_exc_exit` | | [S] |
| 6 | PendSV saves the background thread, loads the client and programs its MPU stack guard | `arch/arm/core/cortex_m/swap_helper.S`, `z_arm_pendsv`; `z_arm_configure_dynamic_mpu_regions` | | [S] |
| 7 | `k_sem_take` returns, the client reads `CYCCNT` | `run_frame` | end | [S] |
| 8 | `ce_poll_event` looks for vanished outputs, then asks the backend, which compares the event count | `ce_poll_event`, `be_poll_event` | `thread_to_engine` | [S], order [C] |
| 9 | The engine applies the latch: the presentation state is updated with six copies through `memcpy`, and the event is returned | `Presentation::latched` in `composition-core` | | [C] |
| 10 | The client reads `CYCCNT` | `run_frame` | end | [S] |

Highest counts over 603 frames of the 600-frame image **[C]**:

| span | I | B | T | L | M | X | Y | flash lines | SDRAM lines | device accesses | exception steps |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `handler_to_thread` | 842 | 178 | 33 | 252 | 3 | 105 | 83 | 82 | 40 | 37 | 3 |
| `thread_to_engine` | 743 | 153 | 31 | 133 | 6 | 180 | 187 | 69 | 42 | 1 | 0 |
| `handler_to_engine` | 1585 | 331 | 64 | 385 | 9 | 285 | 270 | 150 | 76 | 38 | 3 |

| span | floor | core, no miss | question above | arithmetic of the last one |
|---|---|---|---|---|
| `handler_to_thread` | 315.5 | 1925 | 79101 | 1925 + 82 x 747 + 40 x 301.8 + 37 x 100 + 3 x 50 |
| `thread_to_engine` | 279 | 1895 | 66213 | 1895 + 69 x 747 + 42 x 301.8 + 1 x 100 |
| `handler_to_engine` | 594.5 | 3820 | 142756 | 3820 + 150 x 747 + 76 x 301.8 + 38 x 100 + 3 x 50 |

- **The counts do not vary:** the same 842 instructions in every frame, and 742
  or 743. The floors use the lower count. A spread on the board is therefore
  memory, the bus or another interrupt, not a different path.
- **The sum's question figure is below the sum of the parts'.** Lines used in
  both parts are counted once.
- **Misses are 94 % of the question figure.** The code of one frame may well stay
  in the 32 KiB I-cache (size inferred, memory page section 3): the blend page
  counts at least 548 flash lines, 17.5 KB, for a composed present, and this path
  adds 150. Neither page shows which lines evict each other. If nothing misses,
  the core part is at most 3820 cycles = 3.9 us, plus 38 device accesses and 3
  exception steps that have no sourced cost.
- **Steps 3 and 4 are 514 of the 842 instructions [C]** of `handler_to_thread`.
  They come from `CONFIG_TIMESLICING`, which the app leaves at its default, not
  from the display path. A build without it should be clearly faster here.
- **The timer interrupt should not meet the event in this path.** SysTick is last
  programmed in the handler of the previous event **[C]**, for at most 2^24 - 1
  cycles **[S]** (`COUNTER_MAX`), 16.845 ms. With a frame of 17.041 ms it fires
  before the next event, by 195712 cycles less the time to step 4, so by at least
  195712 - 79101 = 116611 cycles = 117 us. With 16.035 ms it is programmed again
  before it fires.

## 5. Path `poll`: the client wakes on a periodic timer

### 5.1 Steps

| # | step | where | span | tag |
|---|---|---|---|---|
| 1 | The handler stores the event record and returns to the background thread. It wakes nobody (`client_waits` is false) | `on_event`, `run_case` | `handler_to_thread` | [S] |
| 2 | Wait for the next expiry of the timer | | | 0 to one period |
| 3 | SysTick interrupt: account the time, run the expired timer, start its next period on the tick grid, wake the client, reset the time slice, program SysTick | `sys_clock_isr`, `sys_clock_announce_locked`, `kernel/timer.c`, `z_timer_expiration_handler` | | [S] |
| 4 | PendSV switches to the client, as in `woken` | `z_arm_pendsv` | | [S] |
| 5 | `k_timer_status_sync` returns, the client reads `CYCCNT` | `run_frame` | end | [S] |
| 6 | `ce_poll_event`, as in `woken` | `run_frame` | `thread_to_engine` | [S] |

The eLCDIF and SysTick interrupts have the same priority, so neither interrupts
the other **[S]**: the devicetree gives IRQ 54 priority 0
(`dts/arm/nxp/imxrt/imxrt11xx/nxp_rt11xx.dtsi`),
`CONFIG_CORTEX_M_SYSTICK_INTERRUPT_PRIORITY` is 0 in the build, and
`z_arm_irq_priority_set` and `SYSTICK_IRQ_PRIO` add the same offset. Both run
before PendSV, so an event during step 3 is still found by that wake-up.

### 5.2 Bounds

Counts **[C]**, from the SysTick entry to the two reads, and for the handler's
own end (step 1):

| part | I | B | T | L | M | X | Y | flash lines | SDRAM lines | device accesses | exception steps | floor | question above |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| timer to thread | 909 | 184 | 31 | 244 | 3 | 124 | 105 | 95 | 35 | 26 | 4 | 347 | 86389 |
| timer to engine | 1652 | 337 | 62 | 377 | 9 | 304 | 292 | 163 | 72 | 27 | 4 | 626 | 150346 |
| end of the handler | 54 | 13 | 1 | 19 | 0 | 13 | 3 | 14 | 11 | 1 | 1 | 20 | 14075 |

- **The period is 996000 cycles, 1 ms.** The app asks for 1000 us, which is 10
  ticks of 99600 cycles at `CONFIG_SYS_CLOCK_TICKS_PER_SEC=10000` **[S]**. The
  timer keeps the grid even when one expiry is handled late **[S]**
  (`z_timer_expiration_handler`), so the grid does not drift.
- **Question above** = one period + the timer part: 996000 + 86389 = 1082389 for
  `handler_to_thread`, 996000 + 150346 = 1146346 for `handler_to_engine`.
- **Floor of `handler_to_thread`: 0.** The app counts 0 for an event that comes
  after the client has read its time (`inside_poll`) **[S]**.
- **Floor of the other two: 247 cycles.** The latest event that still counts
  comes just before `be_poll_event` loads the event count. Then follow the end of
  the handler, 20, and the rest of `ce_poll_event`, 227 (611 instructions
  **[C]**). Without an event `inside_poll` the floor of `thread_to_engine` is
  279, as in `woken`.

### 5.3 The range the period causes, and when a run misses part of it

The wait is the distance from the event to the next expiry. From frame to frame
it moves by **r** = `frame_interval` modulo the period. Core, timer and pixel
clocks all come from the board's 24 MHz crystal, so r should stay constant over a run.

Waits over 600 frames for every starting phase in steps of 5 us, without the
processing time of section 5.2. Frame periods are the inferred ones of
[`rt1170-rk055-frame-period-source.md`](rt1170-rk055-frame-period-source.md) §4.

| shield | pixel clock | frame, cycles | r, us | different phases in 600 frames | shortest wait, us | median wait, us | longest wait, us |
|---|---|---|---|---|---|---|---|
| `rk055hdmipi4ma0` (default) | (a) devicetree | 15971212 | 35.4 | 198 | 0 to 5 | 490 to 505 | 995 to 1000 |
| | (b) divider 9 | 16972927 | 41.1 | 600 | 0 to 11 | 482 to 507 | 988 to 1000 |
| `rk055hdmipi4m` | (a) devicetree | 16600000 | 666.7 | **3** | 0 to 332 | 333 to 665 | 666 to 999 |
| | (b) divider 9 | 17641152 | 712.0 | 125 | 0 to 7 | 488 to 503 | 992 to 999 |

- **Default shield:** the run sweeps the whole range about 21 (a) or 25 (b)
  times. The median of `handler_to_engine` should lie between 482 us and
  507 + 151 = 658 us.
- **Older shield at clock (a):** the frame is exactly 16 2/3 periods, so only
  three phases occur, a third of a period apart. The minimum and maximum then
  depend on where the timer started. They must not be read as the range of the path.

**Close to a multiple of the period.** Let δ be the distance of `frame_interval`
from the nearest multiple of 996000 cycles. Over 600 frames the phase moves
600 |δ|. Below |δ| = 1660 cycles (1.67 us) that is less than one period, and the
run sees only that part:

| example | δ, cycles | part of the range seen | median wait, us | longest wait, us |
|---|---|---|---|---|
| | 100 | about 6 % | 30 to 970 | 65 to 1000 |
| | 500 | about 30 % | 150 to 850 | 300 to 1000 |
| | 1000 | about 60 % | 300 to 699 | 605 to 1000 |

The printed median is then an accident of the start, and a second run can give a
very different one. The same happens near any simple fraction p/q of a period,
where only q phases occur. **Check first:** take `cycles_median` of
`frame_interval` modulo 996000. If it is within 1660 of 0 or of 996000, or close
to a third or a half, run again with another `CONFIG_EVENT_DELAY_POLL_PERIOD_US`.

For a budget use the longest possible wait, one period, and not the measured
maximum: the phase of a real client is not under control.

### 5.4 Wake-ups without a result

One wake-up per frame finds the latch, so `empty_wakes` = 600 x (frame / period
- 1), to within about 1:

| shield | (a) | (b) |
|---|---|---|
| `rk055hdmipi4ma0` | 9021 | 9625 |
| `rk055hdmipi4m` | 9400 | 10027 |

This number alone tells (a) from (b).

## 6. Path `woken-blend`: the handler wakes the client out of a blend

The steps, counts, floors and question figures are those of section 4: the
emulator counted the same instructions when the interrupt came inside `ce_blend`
**[C]**. Differences:

- **Data:** the blend streams megabytes through the D-cache (32 KiB, inferred), so
  the 76 SDRAM lines of the path have probably been evicted. With these missing
  and the code still cached: 3820 + 76 x 301.8 + 3800 + 150 = 30706 cycles =
  30.9 us for `handler_to_engine`. A median above that suggests that code misses
  too, or that the SDRAM is busy.
- **Code:** the blend's loop is small, so the I-cache may keep the path's code.
- **SDRAM contention has no number.** The path's misses queue behind the blend's
  own line transfers and the scanout. The question figure is for an idle bus.
- **The FPU adds the same as in `woken`.** The client has used FPU registers, so
  each switch to it restores them; the background thread has not, in either case
  **[C]**.
- **The time before the handler is not visible** (section 3).

## 7. Reading a result outside the range

Check in this order: `status=ok` and no `EVENT-DELAY-ERROR`; both caches `on` in
the `CACHE` line; `hz=996000000`; then the table.

| result | most likely meaning | look at |
|---|---|---|
| any `woken` figure below its floor | the counter or the clock, or another image. No memory assumption is in the floor | the `DWT` line; count again if the app or the library changed |
| `woken` median above its question figure | a cache is off, or a device access costs far more than 100 cycles | the `CACHE` line; `handler_to_thread` has 37 device accesses, `thread_to_engine` one |
| only `handler_to_thread` high | the SysTick, MPU or eLCDIF accesses | the median of `event_to_handler_at_most`, which has few instructions and 9 device accesses |
| only the maximum high | another interrupt, or misses in a few frames | the spread; not a fault in itself |
| `event_to_handler_at_most` median above 21.5 us | the flag read is slow, or the interrupt is raised late | the mean turn from `rounds` (section 3) |
| its maximum tens of us above its median | the handler waited for the timer interrupt | expected now and then in `poll`; in `woken` it is not (section 4) |
| `poll` maximum well below 1000 us, or median far from 500 us | the phase covers only part of the range | `frame_interval` modulo 996000 (section 5.3), before anything else |
| `poll` `handler_to_engine` above 1151 us | a wake-up found nothing although the event had come, or a timer expiry was late | `late`, `empty_wakes` |
| `late` above 0 | the client needed more than a frame, or a frame event was delayed by one | the maximum of `handler_to_engine`; do not use the case for `d` |
| `inside_poll` above 0 in a semaphore case | the client woke without a new event | the app; not expected by any path here |
| `woken-blend` as fast as `woken` | the blend did not evict the path's data, or did not run | its `rounds` |
| `frame_interval` near neither 16.035 nor 17.041 ms (default shield) | another pixel clock or panel timing | [`rt1170_vsync_probe`](../tests/board/rt1170_vsync_probe/README.md); section 5.3 has to be calculated again |

A figure inside its range is plausible, not confirmed.

**What the figures do not say.** They start at the frame event, not at the latch.
The distance between the two is the latch probe's result, and the order of the two
is not in the source ([`rt1170-elcdif-latch-source.md`](rt1170-elcdif-latch-source.md)
§2.4). If the address is taken after the event, a real backend may learn of the
latch one frame period later than any figure here.

## 8. Method and limits

Repository commit `c534ade87154`, Zephyr v4.5.0 (`41d10b59730`), Zephyr SDK
1.0.1, board revision B, shield `rk055hdmipi4ma0`, default options:

```sh
cd $ZEPHYR_WORKSPACE
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 -d <build>/event_delay <repo>/tests/board/rt1170_event_delay
arm-zephyr-eabi-objdump -d --no-show-raw-insn <build>/event_delay/zephyr/zephyr.elf
```

- **The whole image ran** in an instruction emulator (unicorn 2.1.3): kernel,
  context switch, driver interrupt handler, app and engine. Clock, pin, console
  and other device set-up was skipped. A script supplied SysTick, the eLCDIF
  flags and exception entry and return. **Its time is a count of instructions and
  says nothing about cycles.**
- **Counting:** instructions between the app's own reads of `CYCCNT`, the first
  one excluded. Predicated instructions count even when their condition is false.
  Lines are the distinct 32-byte lines touched in a span.
- **Runs:** the 600-frame image completed `woken` and 201 counted frames of
  `poll` before the script's time limit. `woken-blend` was counted in a build with
  `CONFIG_EVENT_DELAY_FRAMES=100`, 103 frames, with and without a pending VSYNC
  flag. The instruction counts of the two builds agree. The flash lines do not,
  because the code is placed differently: there `handler_to_thread` has a question
  figure of 81040 instead of 79101. Treat a few per cent at that end as noise.
- **In the 100-frame build the app reported one error at the end of
  `woken-blend`**, that the background thread did not end. The script skips time
  that the blend would need to finish, so this is its own fault and not a finding
  about the app. The counted frames lie before it.
- The first frame of a case takes a shorter path, because no older frame leaves
  the screen. It is a warm-up frame and is not in the counts.
- **Not counted:** revision A, the older shield, and other option values. If the
  app's source changes, count again before blaming the board.
- The scripts are not committed.
