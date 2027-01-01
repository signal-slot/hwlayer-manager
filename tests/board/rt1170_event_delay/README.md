# From the frame event to the engine knowing of the latch, i.MX RT1170 (Zephyr)

A Zephyr v4.5.0 application for the Cortex-M7 of the i.MX RT1170. Once per
frame it times the way from the eLCDIF's frame-done event, through the interrupt
handler and a client thread, to the composition engine having reported the latch
through `ce_poll_event`. It is for the term `d` of
[`docs/precomposition-latch-budget.md`](../../../docs/precomposition-latch-budget.md)
§2, the delay from a latch to the engine learning of it.

**Status: host build only, not run on a board** (2027-01-01). **Nothing is
measured yet**; no number in this file is a board figure.

**Portability and timing evidence only.** It never counts toward M1 to M3 and
does not choose the M3-06 third target; that stays the owner's decision. The
engine's backend in this app writes no register and takes the frame event as the
latch. It is a measuring aid, not a display backend.

## What part of `d` this measures

**The figures count from the frame event. `d` counts from the latch.** The offset
between the two comes from [`../rt1170_latch_probe`](../rt1170_latch_probe/README.md).

| Part, in order | Here | `span=` |
|---|---|---|
| Latch to frame event | **not measured**; the latch probe's result | none |
| Frame event to handler | **an upper bound only**, and not in the blend case | `event_to_handler_at_most` |
| Handler to the client thread running | measured | `handler_to_thread` |
| Client thread running to `ce_poll_event` having returned the latch | measured | `thread_to_engine` |
| The last two together, added frame by frame | measured | `handler_to_engine` |

"Handler" is the first statement of the app's frame-done callback, where it
reads the cycle counter. The driver's own interrupt code runs before it and
belongs to the first two rows. The latch probe reads its `F1` at the same place.

**Why the event is only bounded.** No register the app reads records when the
frame-done flag was set. A background thread therefore reads the flag in a loop
and keeps the time just before the latest read that found it clear. The event
came after that time, so the handler's time minus it is never too short. It
includes up to one turn of the loop, and more if the client or the timer
interrupt was running. While a blend runs nothing reads the flag, so the app
prints "not visible" for that case.

**Also not measured:**

- what a real backend does to find out whether its buffer was taken, for example
  reading `CUR_BUF`;
- whether the address is taken before or after the frame event. If after, the
  event is no proof of the latch, and a backend that waits for the next event
  adds a frame period;
- a client that is itself busy (drawing or blending) when the event comes, or
  that has other threads or interrupts above it;
- the LCDIFv2.

### Combining it with the latch probe (inferred)

The probe's `w_ns` is relative to the same callback, negative before it. With
the latch between `last_all_next_w_ns` and `first_no_next_w_ns`, `d` lies between

```
handler_to_engine - first_no_next_w_ns - store_ns_max
handler_to_engine - last_all_next_w_ns
```

The interrupt latency cancels out.

**Do not count the offset twice.** `scripts/rt1170-budget-scenarios.py` measures
`g` back from the frame-done flag, so there the offset is already in `g`. With
that `g`, the matching `d` also starts at the flag: `handler_to_engine` plus
somewhere between 0 and `event_to_handler_at_most`. With a `d` that starts at
the latch, as above, `g` is 0.

## Cases

`main` is the client. In every frame it presents, waits, and calls
`ce_poll_event` once per wake-up until the engine reports that frame's latch.

| `case=` | The client waits for | Below it runs |
|---|---|---|
| `woken` | a semaphore that the handler gives | the thread that reads the flag |
| `poll` | a periodic kernel timer, `CONFIG_EVENT_DELAY_POLL_PERIOD_US`; the period used is in the `EVENT-DELAY-POLL` line | the same |
| `woken-blend` | the semaphore | a thread that calls `ce_blend` without a pause: 360x640 premultiplied ARGB8888 over 720x1280, both in SDRAM, without a coverage map |

- The scene is `composed` of [`../rt1170_engine_bench`](../rt1170_engine_bench/README.md):
  one plane, and a second layer that is blended into the first one's buffer. The
  engine's blender callback does nothing; the blend thread is unrelated to it.
- The release of the blended layer's buffer is taken before the wait, so the
  timed poll meets the latch. Presenting is not timed.
- The background thread always has work, so the idle thread never runs: its WFI
  could stop the cycle counter. A system that sleeps between frames may take
  longer to wake; that is not measured.
- In `poll` the wait depends on where the event falls between two timer ticks.
  If the frame interval is close to a multiple of the period, the run sees only
  part of that range; compare `frame_interval` with `period_ns`. By reasoning,
  the longest wait is about one period.

## Build

Needs a Zephyr v4.5.0 workspace with `hal_nxp` and `cmsis_6`
(`scripts/prepare-zephyr.sh`), the Zephyr SDK with `arm-zephyr-eabi`, and Rust
with `thumbv7em-none-eabihf`; the build runs cargo itself. From the workspace
(`cd "$ZEPHYR_WORKSPACE"`), with `<repo>` the repository root:

```sh
west build -p always -b mimxrt1170_evk@B/mimxrt1176/cm7 -d <build>/event_delay_B <repo>/tests/board/rt1170_event_delay
west build -p always -b mimxrt1170_evk@A/mimxrt1176/cm7 -d <build>/event_delay_A <repo>/tests/board/rt1170_event_delay
```

Without `--shield`, `CMakeLists.txt` selects `rk055hdmipi4ma0`. For the older
panel add `--shield rk055hdmipi4m`. No overlay is needed. The display timings
come from the shield; whether a panel is attached should not matter (inferred,
see the latch probe's README). To link an engine library built beforehand, add
`-- -DCOMPOSITION_ENGINE_LIB=/path/to/libcomposition_engine.a`.

| Option (`-- -DCONFIG_...=...`) | Default | Meaning |
|---|---|---|
| `CONFIG_EVENT_DELAY_FRAMES` | 600 (100 to 2000) | Measured frames per case, after 4 untimed ones |
| `CONFIG_EVENT_DELAY_POLL_PERIOD_US` | 1000 (200 to 10000) | Period of the polling client, rounded up to whole kernel ticks (100 us in this build) |
| `CONFIG_BOOT_DELAY` | 45000 | ms of uptime before the header, to attach the console again after a power cycle. `main` waits for it itself, as in [`../rt1170_blend_bench`](../rt1170_blend_bench/README.md) ("Boot delay") |

### Host build 2027-01-01 (task image)

Zephyr v4.5.0, Zephyr SDK 1.0.1. All four builds exited 0 with no compiler
warning. With `rk055hdmipi4ma0`, Kconfig prints the upstream warning about
`LV_Z_VDB_SIZE` that `../rt1170_vsync_probe` describes.

| Shield | Revision | FLASH | RAM (SDRAM) |
|---|---|---|---|
| `rk055hdmipi4ma0` | A | 129340 B of 16 MB | 13905024 B of 64 MB |
| `rk055hdmipi4ma0` | B | 129540 B of 64 MB | 13905024 B of 64 MB |
| `rk055hdmipi4m` | A | 133596 B of 16 MB | 13905024 B of 64 MB |
| `rk055hdmipi4m` | B | 133792 B of 64 MB | 13905024 B of 64 MB |

## Capture

Not done yet. Flash as the other RT1170 apps
([`docs/rt1170-session-runbook.md`](../../../docs/rt1170-session-runbook.md)).
Start the capture from the repository root **before** the reset, and replace
`SERIAL_DEVICE`:

```sh
python3 -I scripts/board-console-capture.py --device SERIAL_DEVICE --out event-delay.log --done EVENT-DELAY-DONE --timeout 300
```

It exits 0 for `status=ok`. Expect about 80 s from reset to the last line
(inferred: 45 s of boot delay and 1812 frames of 16 to 17 ms). The log has no
date; note the host's UTC time.

## Log format

Angle brackets are placeholders.

```
EVENT-DELAY-BOOT app=rt1170_event_delay starting display drivers
EVENT-DELAY v1 board=<target> output=<WxH> overlay=<WxH> frames=<n> warmup=<n>
CLOCK m7_root_hz=<n> sys_clock_hw_cycles_per_sec=<n> lcdif_root_hz=<n>
CLOCK ns_from=<m7_root|sys_clock_hw_cycles_per_sec> hz=<n>
CACHE dcache=<on|off> icache=<on|off> ccr=<hex> (board default, not changed by the app)
DWT lsr=<hex> unlocked=<0|1> ctrl=<hex> count_check_cycles=<n> read_overhead_cycles=<n>
EVENT-DELAY-POLL period_us=<n> ticks=<n> tick_hz=<n> period_ns=<n>
EVENT-DELAY-INFO at=start uptime_ms=<n>
EVENT-DELAY-RUN case=<name> client=<semaphore|timer> background=<flag-reads|blend> rounds=<n> late=<n> empty_wakes=<n> inside_poll=<n> underflows=<n>
EVENT-DELAY-CASE case=<name> span=<name> count=<n> cycles_min=<n> cycles_median=<n> cycles_max=<n> ns_min=<n> ns_median=<n> ns_max=<n>
EVENT-DELAY-INFO case=woken-blend event_to_handler_at_most not visible: nothing reads the flag while the blend runs
EVENT-DELAY-INFO at=end uptime_ms=<n> main_stack_size=<n> main_stack_unused=<n>
EVENT-DELAY-DONE status=<ok|fail> cases=<n> errors=<n>
```

A good run has 3 `EVENT-DELAY-RUN` lines and 14 `EVENT-DELAY-CASE` lines: five
spans each for `woken` and `poll`, four for `woken-blend`. Other forms are
`EVENT-DELAY-INFO display_blanking_off returned <n>` and
`EVENT-DELAY-ERROR <text>`, which says why a run failed.

- **`span=frame_interval`** is the time between two frame events, to check that
  the display ran normally. It is no part of `d`.
- **The median** is the lower middle sample. Medians of parts need not add up;
  use `handler_to_engine` for the sum.
- **`rounds`:** flag reads, or finished blends.
- **`late`:** latches that were reported after a further event had come. Their
  times are in the figures.
- **`empty_wakes`:** wake-ups at which the engine had nothing to report. Normal
  for `poll`.
- **`inside_poll`:** events that came after the client was already running but
  before the engine asked. They count 0 for `handler_to_thread`, and
  `thread_to_engine` then starts at the handler.
- **`underflows`:** underflow events seen during the case. The interrupt is not
  enabled again, but the driver reports the flag with the next event. Distrust a
  case with a high count.

## Checks

- **A stopped cycle counter** ends the run with `status=fail` and an
  `EVENT-DELAY-ERROR` line: `DWT CYCCNT does not count` at the start, or
  `the cycle counter stopped, was changed or may have wrapped` later. Every 100
  frames the counter is compared with the uptime, to 2 ms, and its enable bits
  are read.
- A latch that is not reported within 1 s, and any unexpected status or event of
  the engine, end the run the same way.
- A case that fails prints no figures, and the cases after it are not run.
- ns come from the core clock in `CLOCK ns_from=`, a register reading. To check
  it, compare the host's arrival times of `at=start` and `at=end` with the
  uptimes.

## Limits

- Mostly warm caches in `woken` and `poll`: little else runs between two frames.
  `woken-blend` is the less favourable case for the caches.
- The flag reads are bus accesses that the interrupt may have to wait for.
- Thread switches keep the FPU registers (`CONFIG_FPU_SHARING`, which the
  hard-float library needs). A build without it may switch faster.
- The timer interrupt stays on; a tick that lands in a span shows in the maximum.

## Emulated run, 2027-01-01: function only

`src/main.c` was built for Zephyr's `mps2/an500` with a throwaway wrapper, not in
the repository, around the simulated eLCDIF and the counter stand-in of
[`../mps2_an500_latch_probe`](../mps2_an500_latch_probe/README.md), and run under
QEMU 8.2.2 with `-icount shift=3,sleep=off`. **Its times have no meaning and are
not recorded.**

- The default run ended `EVENT-DELAY-DONE status=ok cases=3 errors=0` with the
  line counts above and `main_stack_unused=9360`. A run with a 200 us poll period
  and simulated underflows also ended `ok`.
- Five runs with a fault ended `status=fail` with an `EVENT-DELAY-ERROR`: a
  counter that never counts, one that stops during a case, one whose enable bit
  is cleared during a case, and frame events that stop, in `woken` and in `poll`.
- No run had an event `inside_poll` or a `late` one, so that code has not run.
