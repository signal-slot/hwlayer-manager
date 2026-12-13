# AM62P MCU R5F readiness app: the code between "flag set" and "wait returned"

Source study, 2026-12-12, **read from source**. No board, no build, no timing: this note gives no time figure, because none
is measured yet. It says what the readiness app's cycle figure (`d_wake`, flag set to the wait returning) contains, what
would make it vary, and which parts the app can and cannot separate. Tags per claim: **read from source** (file and line
given), **inferred** (reasoning, or a configuration that was not read from a build's `.config`).

Pins (read from source): Zephyr `v4.5.0` (`41d10b59730406bbab4ca9f1fbbe9e96aafb4966`, `$ZEPHYR_WORKSPACE/zephyr`); this
repository at `7597663c440f90ad8164f58c4a2955003b544303`. `backends/twoplane/ce_twoplane.c` and `.h` were only read.
Paths under `kernel/`, `arch/`, `drivers/`, `dts/` are in the Zephyr tree; `tests/...` and `backends/...` in this repository.
The app was read as it is at that HEAD; the item `readiness-pmu` is changing `tests/board/am62p_r5f_readiness/` and may move
the line numbers below.

## 1. What the app does around the signal

| Step | What happens | Source | Tag |
|---|---|---|---|
| Wait | The engine thread (`main`) loops `ce_advance_time`, `ce_poll_event`, then `wake_wait(2)` = `k_sem_take(&wake_sem, K_MSEC(2))` | `tests/board/am62p_r5f_readiness/src/main.c:288-308,236-247` | read from source |
| The wait primitive | A `k_sem` with initial 0 and limit 1. No `k_poll`, `k_event`, `k_condvar` or busy polling is involved | `main.c:72` (`K_SEM_DEFINE(wake_sem, 0, 1)`), `kernel/sem.c:116-136,149-176` | read from source |
| The ready flag | `ce_twoplane_token_ready` checks the token, writes `b->ready[token] = 1` through a `volatile uint8_t *`, then calls `port->wake` and returns 0. No lock, no driver call | `backends/twoplane/ce_twoplane.c:359-367` (flag accessor `:186-188`); declaration and contract `backends/twoplane/ce_twoplane.h:199-207` | read from source |
| The wake | The app's `port_wake` is `k_sem_give(wake_sem)` | `main.c:86-89`, wired at `main.c:107-116` | read from source |
| Stamps | `signal_now` stores `sig.t_set = ccnt_read()` then `set_done = true`, a compiler barrier, then the signal. `wake_wait` reads `set_done`, a compiler barrier, then `ccnt_read()` into `sig.t_wake` | `main.c:162-176,236-247` | read from source |
| The figure | `d_wake = sig.t_wake - sig.t_set` (32-bit unsigned PMCCNTR difference) | `main.c:498-499` | read from source |
| PMU read | `mrc p15,0,r,c9,c13,0` with a `"memory"` clobber; no `isb` or `dsb` around it | `tests/board/am62p_r5f_readiness/src/ccnt.h:53-59` | read from source |
| PMU enable | `PMCR` E and C set, D cleared; `PMOVSR` and `PMCNTENSET` written; `isb` at the end | `src/ccnt.c:17-28` | read from source |

The flag is set before the wake. What `d_wake` ends at is the first return of `k_sem_take` after `set_done` was seen true;
the engine's consumption of the flag (`poll_event` writing the plane, `d_write`) comes after that and is outside this note.
`ready_rep` also computes `d_write` from `hw_stub.last_app_write_ccnt` (`main.c:498-499`, `src/hw_stub.c:56`); that figure
adds the engine's poll, which this note does not cover.

## 2. Setter A: the `k_timer` interrupt (`from_isr`)

`sig_start` calls `k_timer_start(&set_timer, K_MSEC(delay), K_NO_WAIT)` (`main.c:221-226`); `set_timer`'s expiry function
`set_timer_isr` calls `signal_now` (`main.c:181-187`). Order of what runs from the stamp to the stamp:

1. **Before the stamp (not in `d_wake`).** The system timer match interrupt, VIM dispatch and `_isr_wrapper` entry up to the
   timeout callback (read from source: `drivers/timer/ti_dmtimer.c:74-105`; `arch/arm/core/cortex_a_r/isr_wrapper.S:84-147,
   182,231-245`; `kernel/timeout.c:343-403`; `kernel/timer.c:72-129`). `signal_now` is entered from
   `z_timer_expiration_handler`, with `timer_lock` released around the expiry function (`kernel/timer.c:121-129`) and
   `timeout_lock` released around handlers (`kernel/timeout.c:398-402`). All of that precedes `t_set`.
2. **`t_set`**: `ccnt_read()` is the first thing in the measured span (`main.c:165`).
3. `signal_now` remainder: stores to `sig`, `ce_twoplane_token_ready` (flag store, `port_wake`) (`main.c:166-176`;
   `ce_twoplane.c:359-367`).
4. `k_sem_give`: takes the semaphore spinlock, `z_sched_wake` unpends the engine thread (blocked in `k_sem_take`),
   marks it ready and runs `update_cache(0)` (`kernel/sem.c:116-136`; `kernel/include/ksched.h:293-309`;
   `kernel/sched.c:218-235,167-185`). `reschedule` does not swap, because `resched()` is false while in an ISR
   (`kernel/sched.c:376-380,403-411`). The thread is only queued: *read from source*. (If the engine thread were not
   blocked, the give would only raise the count to the limit 1, `kernel/sem.c:126-128`: that path has no wake.)
5. Return from `signal_now`, back into `z_timer_expiration_handler` (re-arm bookkeeping, `kernel/timer.c:106-121`), then
   `sys_clock_announce`'s loop continues: **any other timeout due in the same announce** runs before the loop ends
   (`kernel/timeout.c:394-403`; whether one is due is inferred: the 16 ms `vsync_timer` can coincide, `main.c:124-130,453`).
6. Tail of `sys_clock_announce`: `reprogram_next(0)` (programs the next match, `ti_dmtimer.c:108-130` when tickless),
   spinlock release, `z_time_slice()` if time slicing is configured (`kernel/timeout.c:405-414`). Then the driver ISR
   returns (`ti_dmtimer.c:105`).
7. **ISR exit.** `_isr_wrapper`: `cpsid i`, VIM end-of-interrupt `z_soc_irq_eoi` (custom controller, `isr_wrapper.S:245-260`),
   `bx z_arm_int_exit` (`isr_wrapper.S:270`). `z_arm_int_exit` skips the swap if nested, else compares
   `_kernel.ready_q.cache` with the current thread and calls `z_arm_do_swap` if they differ (`exc_exit.S:140-153`).
   Here the cache holds the engine thread, because step 4 made it ready and the interrupted thread was idle or lower.
   (Which thread was interrupted is inferred: it is normally the idle thread while `main` waits.)
8. **Context switch**: `z_arm_do_swap` stores `r4-r11,sp` of the outgoing thread (`swap_helper.S:44-68`), saves VFP state
   if the thread uses it, loads `ready_q.cache` as current (`swap_helper.S:115-118`), restores `r4-r11,sp`, and may call
   MPU and instrumentation hooks only when configured (`swap_helper.S:46-51,176,183`: the MPU call is inferred absent,
   `CONFIG_ARM_MPU=n` in `tests/board/boards/toradex/verdin_am62p/verdin_am62p_am62p54_mcu_r5f0_0_defconfig:6-10`). Then
   `z_arm_int_exit` pops the frame and `rfeia sp!` returns into the engine thread (`exc_exit.S:153-190`).
9. The engine thread resumes inside `z_pend_curr`/`z_swap` in `k_sem_take`, returns 0, `wake_wait` reads `set_done` and
   stamps (`kernel/sem.c:176-180`; `main.c:236-247`). That `ccnt_read()` is the end of the span.

The first return after `set_done` is also what the app counts as the wake (`wake_seen`, `main.c:241-245`). A return
caused by the 16 ms vsync give (`vsync_cb` -> `port->wake`, `ce_twoplane.c:77-86`, read from source) or by the 2 ms timeout before the
signal does not count (`post` is false then); one after it does, whichever give caused it (inferred: a vsync wake just after
the signal would stamp the same way, so the stamp cannot say which give woke the thread).

## 3. Setter B: the second thread

`setter_entry` blocks on `setter_go`, then `k_msleep(delay)`, then `signal_now` (`main.c:195-205`). The thread is
cooperative at `K_PRIO_COOP(CONFIG_NUM_COOP_PRIORITIES - 1)` (`main.c:207-208`), `main` runs at `CONFIG_MAIN_THREAD_PRIORITY`
(default 0, `kernel/Kconfig:69-72`). Both facts are read from source; that a cooperative priority outranks priority 0 is
inferred from Zephyr's priority convention (negative = cooperative).

1. The setter's `k_msleep` ends through the system timer interrupt and `z_thread_timeout` readying the setter
   (`kernel/sched.c:502-519`), then the interrupt exit and swap as in steps 7-8 above. This is **before** `t_set`.
2. `t_set` (`main.c:165`), then the same steps 3 and 4 as above, but in thread context: `k_sem_give` now has
   `resched()` true, but `need_swap()` is false: the engine thread has lower priority than the running cooperative setter,
   so `ready_q.cache` stays the setter (`kernel/sched.c:376-411`). The give returns without a switch (inferred from the
   priorities).
3. `signal_now` returns; the setter loops to `k_sem_take(&setter_go, K_FOREVER)`, which blocks: `z_pend_curr`,
   `z_swap_locked`, `arch_swap` -> SVC -> `_context_switch` -> `z_arm_do_swap` -> `z_arm_int_exit` (`kernel/sem.c:149-176`;
   `kernel/sched.c:522-552`; `arch/arm/include/cortex_a_r/kernel_arch_func.h:39-46`; `swap_helper.S:295-335`).
   That `arch_swap` form is used when `CONFIG_USE_SWITCH` is off; the option has no default and needs
   `USE_SWITCH_SUPPORTED` (`kernel/Kconfig:1085-1087`), and no file read selects it for the Cortex-R5 (read from source;
   that the built image has it off is inferred, `.config` not read).
4. The engine thread resumes in `k_sem_take`, `wake_wait` stamps.

So the thread case includes the setter's own block-and-switch (step 3), which the ISR case does not have; the ISR case
includes the whole interrupt exit path. These are different paths: their cycle counts are not comparable as one quantity.
(Inferred from steps above.)

## 4. What the cycle figure includes

| Item | In `d_wake`, ISR setter | In `d_wake`, thread setter | Tag |
|---|---|---|---|
| Interrupt entry (VIM, `_isr_wrapper` register save, IRQ stack switch) | No: all before `t_set` | No for the signal; the setter's own wake used a timer interrupt before `t_set` | read from source (`isr_wrapper.S:84-147`; `main.c:165`) |
| Interrupt exit (`cpsid`, EOI, `z_arm_int_exit`, frame pop, `rfeia`) | Yes | Not on the signal path; the later swap goes through the SVC handler's `z_arm_int_exit` (`swap_helper.S:333-335`) | read from source |
| ISR body: `signal_now`, `ce_twoplane_token_ready`, `k_sem_give` | Yes | Same code in thread context | read from source |
| Rest of the timer ISR after the callback (other due timeouts, `reprogram_next`, `z_time_slice`) | Yes | No | read from source (`timeout.c:394-414`) |
| Scheduler | `update_cache` in `k_sem_give`; the `ready_q.cache` compare at exit | `update_cache`; then the setter's `z_pend_curr` and `next_up` | read from source (`sched.c:167-185,218-235,522-552`) |
| Context switch | One: interrupted thread to engine thread (`z_arm_do_swap`) | One: setter to engine thread via SVC | read from source |
| Return through `k_sem_take` and the PMU read | Yes: return path, `set_done` read, `ccnt_read` | Same | read from source |
| The PMU reads' own cost (two `mrc`, no `isb`) | Yes, twice, not subtracted | Same | read from source (`ccnt.h:53-59`); the cost in cycles is not known: not measured |
| Idle exit / `WFI` wake of the core (engine thread idle between give and interrupt) | Not in the span if the core was awake at `t_set`: it is, since `t_set` is read by running code | Same | inferred |
| Spinlock cost | `k_spin_lock` on this build: interrupt masking only (uniprocessor, no spin validation unless `CONFIG_SPIN_VALIDATE`) | Same | inferred (not read from the build's `.config`) |

Two side notes. First, `isr_wrapper.S:244-245` enables interrupts (`cpsie i`) while the registered ISR runs, so another
interrupt (the 16 ms vsync timer, or the system timer itself) can nest inside the span in the ISR case (read from source);
whether it does depends on VIM priorities, which were not read: inferred. Second, `port_irq_lock`/`unlock` are not
called by `ce_twoplane_token_ready` (read from source, `ce_twoplane.c:359-367`); they are not in this span.

## 5. What would make it vary

| Factor | Why | Tag |
|---|---|---|
| Tick rate and tickless | The image has `CONFIG_SYS_CLOCK_TICKS_PER_SEC=10000` (`tests/board/am62p_r5f_readiness/README.md:152`), which is the Kconfig default `if TICKLESS_KERNEL` (`kernel/Kconfig:728-732`); `ti_dm_timer` selects `TICKLESS_CAPABLE` (`drivers/timer/Kconfig.ti_dm_timer:14`) and `TICKLESS_KERNEL` defaults on for capable drivers (`kernel/Kconfig:1105-1107`). So tickless is inferred, tick = 100 us = 2500 counts of the 25 MHz timer (`ti_dmtimer.c:38`). The tick does **not** shift `t_set`-to-wake directly; it decides when the match interrupt fires (`K_MSEC` rounds to ticks) and how many other timeouts share an announce (step 5) | read from source (values); inferred (tickless, 100 us) |
| Other due timeouts | The 16 ms `vsync_timer`, the 2 ms `k_sem_take` timeout of the engine thread, and `z_time_slice` can add work in the same announce or in a nested interrupt | inferred |
| Instruction and data cache | The kernel and the app are in cacheable DDR; `CONFIG_CACHE_MANAGEMENT=y` enables the caches at SoC init (defconfig comment, `tests/board/boards/toradex/verdin_am62p/verdin_am62p_am62p54_mcu_r5f0_0_defconfig:3-5`; the R5 has both, `arch/arm/core/cortex_a_r/Kconfig:166-172`). First pass after a state change runs cold, later passes warmer; the app's reps are not shaped to separate cold from warm | read from source (cache enabled); inferred (effect) |
| TCM placement | Nothing in the app places code or data in ATCM/BTCM: `README.md:143-144` shows ATCM 288 B, BTCM 0 B used. Kernel text, the ISR table, the scheduler state, the stacks and `sig` all sit in DDR RAM, so every miss goes to DDR. Moving the hot path to TCM would change the figure | read from source (usage); inferred (effect) |
| Interrupted context | In the ISR case the interrupted thread is probably idle (`WFI` loop); if `main` is running between polls the interrupt arrives at a different point and the same exit does a swap from a different state | inferred |
| FPU state | `CONFIG_FPU=y`, `FP_HARDABI=y` (`prj.conf`); whether `FPU_SHARING` is set was not read. If it is, `_isr_wrapper` and `z_arm_do_swap` save and restore VFP registers (`isr_wrapper.S:89-117`; `exc_exit.S:66-107`; `swap_helper.S:71-`), adding cycles that depend on whether VFP was used | read from source (the code); inferred (whether built in) |
| Core clock | The cycle count is in core cycles; converting to ns needs the actual core clock, which is not read from the board (`docs/am62p-r5f-cycle-counter-source.md`) | read from source |
| PMU read placement | No `isb`, so the `mrc` can be reordered by the core relative to neighbouring instructions: the two stamps are not strict bounds | inferred (ARM architecture, not in this workspace) |

## 6. What the app can and cannot separate

Counting from the source: the app has two stamps and one subtraction per rep (`main.c:165,242,498-499`), plus the
`CLOCK` window and PMU sanity lines (`main.c:384-424`).

- **Can separate (read from source):** the two setters, by running them in different scenes (`scene_names`,
  `main.c:656`; `run_ready(..., from_isr)`, `main.c:673-690`), and `sig.in_isr` confirming which context ran the signal
  (`main.c:164,489`). The distribution over reps (min, max, mean: `main.c:259-283` (`stat_add`, `stat_print` at 271)) and the `d_wake` against `d_write`
  difference (the engine's poll and plane write, `main.c:498-499`).
- **Can separate with the readiness-pmu additions (inferred):** the PMU against the 25 MHz `k_cycle_get_32` delta for the
  clock, the counter's read overhead, and the overflow bit; they depend on that item landing.
- **Cannot separate (inferred from the code above):** interrupt exit vs scheduler vs context switch vs return through
  `k_sem_take`; one rep has no stamp between them. The cost of the PMU reads from the rest. Cache cold vs warm within a
  rep. A nested interrupt from a `d_wake` without one. Which give caused the wake (the vsync one or the signal's). The
  interrupt entry (before `t_set`) is out of the figure and the app has no stamp that includes it.
- **Not what a display path would add:** this is the stub hardware layer; real DMA-done interrupts, VIM latency for a
  peripheral and the display are not in this code at all (not measured).

To split the pieces, the app would need extra stamps (for instance one at `z_arm_int_exit`, which needs a hook in
Zephyr, or a second timer-compare read for the entry): that is a change to the app, not done here. (Inferred.)

## 7. Not measured

No cycle count, no time, no core clock, no interrupt latency, no cache or TCM effect is given or implied in this note. The
first board figures come from `readiness-run`; they count as board results only when a dated board report tags them so.
