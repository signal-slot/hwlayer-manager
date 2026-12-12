# Two-plane readiness hooks in QEMU (qemu_engine), 2026-12-12

**This is a QEMU result, not a hardware result.** It runs the two-plane
backend's C code on an emulated Cortex-M4 (`mps2/an386`) behind a fake
driver. It says nothing about timing (the `uptime_ms` values come from QEMU
with `-icount` and are not measurements), nothing about interrupt latency,
and nothing about any display controller (not the AM62P DSS, not the i.MX 95
DPU) or any real DMA-done interrupt. It counts toward no M1, M2 or M3.

- Date: 2026-12-12 (10:22 UTC)
- Commit: `9e7270ff` (tip of `main` when the item started, which has the
  backend's flag table, commit `9ebc4d32`) plus the readiness scenario in
  `tests/zephyr/qemu_engine` (`src/twoplane_ready.c`, `src/twoplane_ready.h`,
  the `CMakeLists.txt` and `src/main.c` changes) of this change
- App: `tests/zephyr/qemu_engine`; scenario described in its README,
  section "Readiness scenario"
- Zephyr v4.5.0 (`41d10b59730406bbab4ca9f1fbbe9e96aafb4966`), Zephyr SDK
  1.0.1 (`arm-zephyr-eabi`), `qemu-system-arm` 10.0.2 from the SDK's host
  tools (`hosttools/zephyr-sdk-x86_64-hosttools-standalone-0.10.sh`,
  unpacked into the machine's dependency cache), board `mps2/an386`
  (QEMU `-cpu cortex-m4 -machine mps2-an386`), `rustc 1.100.1 (20ddd0171
  2026-11-25)`, library built for `thumbv7em-none-eabihf`
- Result: `PASS`; `west build -t run` returned 0 (QEMU exited with status 0
  through semihosting `SYS_EXIT`)
- Image size: 89400 B flash, 96856 B RAM

## Commands

From the west workspace (`/opt/zephyrproject` on the machine used), with
the SDK host tools' `usr/bin` on `PATH` for `qemu-system-arm`:

```
west build -p always -b mps2/an386 -d $TMPDIR/b_qe <repo>/tests/zephyr/qemu_engine \
    -- -DZEPHYR_SDK_INSTALL_DIR=/opt/zephyr-sdk-1.0.1
west build -d $TMPDIR/b_qe -t run
```

The build compiles `backends/twoplane/ce_twoplane.c` unchanged into the app
(no compiler warning in the build).

## What was run

The readiness hooks of the two-plane backend (`ce_twoplane_readiness_ops`,
registered with `CE_SET_READINESS_OPS` right after `ce_engine_init`), with
the backend's state (its flag table included) as the engine's `ctx`. A
`k_timer` every 16 ms is the vsync; it latches the fake driver's shadow
registers and calls the backend's vsync callback. A one-shot `k_timer`
stands in for a producer's DMA-done interrupt and calls
`ce_twoplane_token_ready`. The engine thread waits on the backend's wake-up
(a `k_sem`), feeds `k_uptime_get()` to `ce_advance_time` and polls.

- `ready`: `ce_finish_write_ready` (token 3), present: held, no plane
  written while three vsyncs went by. The DMA-done timer set the flag (no
  plane written in the interrupt), the next poll wrote the application
  plane, the next vsync latched it: `presented`, the old buffer `released`,
  the flag cleared.
- `failed`: `ce_finish_write_ready` (token 5), present: held.
  `ce_readiness_failed` returned 1: `dropped`, its two buffers `released`,
  no plane written (no flip either).
- `timeout`: `ce_set_readiness_timeout(engine, 50)`, `ce_finish_write_ready`
  (token 7, never set), present: held. With `ce_advance_time` fed from
  `k_uptime_get`, the engine reported `dropped` (and the buffer `released`)
  after the timeout; no plane written.
- Then a frame without a token: written by the commit, `presented`.

The `dma_done` line is printed after the poll loop returned, so it follows
the event it led to; the `set_app_buffer` write at `uptime_ms=200` is the
poll's write after the flag was set.

## Verdict lines

```
ce: readiness case=ready verdict=presented on_screen=B flag_cleared=1
ce: readiness case=failed verdict=dropped writes=0 on_screen=B
ce: readiness case=timeout verdict=dropped writes=0 on_screen=B
ce: readiness after verdict=presented on_screen=A
ce: readiness summary writes=4 isr_writes=0 vsyncs=20 dma_done=1
PASS
```

## Full output

From `west build -d $TMPDIR/b_qe -t run` (the lines before the banner are
cargo's and QEMU's):

```
*** Booting Zephyr OS build v4.5.0 ***
ce: start board=mps2/an386
ce: abi_check ok engine_size=28672
ce: buffers registered count=3
ce: commit submission=1 layer=0 buffer=1 plane=10 zpos=0 src=0,0,800x480 dst=0,0,800x480
ce: commit submission=1 layer=1 buffer=3 plane=11 zpos=1 src=0,0,320x80 dst=464,384,320x80
ce: present submission=1 status=0 layers=2
ce: event kind=presented output=0 submission=1 buffer=0 uptime_ms=40
ce: commit submission=2 layer=0 buffer=2 plane=10 zpos=0 src=0,0,800x480 dst=0,0,800x480
ce: commit submission=2 layer=1 buffer=3 plane=11 zpos=1 src=0,0,320x80 dst=464,384,320x80
ce: present submission=2 status=0 layers=2
ce: event kind=presented output=0 submission=2 buffer=0 uptime_ms=60
ce: event kind=released output=0 submission=0 buffer=1 uptime_ms=60
ce: reuse buffer=1 ok
ce: commit submission=3 layer=0 buffer=1 plane=10 zpos=0 src=0,0,800x480 dst=0,0,800x480
ce: commit submission=3 layer=1 buffer=3 plane=11 zpos=1 src=0,0,320x80 dst=464,384,320x80
ce: present submission=3 status=0 layers=2
ce: event kind=presented output=0 submission=3 buffer=0 uptime_ms=80
ce: event kind=released output=0 submission=0 buffer=2 uptime_ms=80
ce: summary commits=3 vblanks=3
ce: readiness start slots=16 buffers=4 tokens_in_table=1..15
ce: readiness write set_app_buffer buffer=A uptime_ms=80
ce: readiness write enable_app_plane on=1
ce: readiness event kind=presented submission=1 buffer=0 uptime_ms=110
ce: readiness case=ready present submission=2 token=3 held=1 writes=0
ce: readiness case=ready waiting vsyncs=3 writes=0 on_screen=A
ce: readiness write set_app_buffer buffer=B uptime_ms=200
ce: readiness event kind=presented submission=2 buffer=0 uptime_ms=210
ce: readiness case=ready dma_done token=3 rc=0 writes_in_isr=0
ce: readiness event kind=released submission=0 buffer=1 uptime_ms=210
ce: readiness case=ready verdict=presented on_screen=B flag_cleared=1
ce: readiness case=failed present submission=3 token=5 held=1 writes=0
ce: readiness case=failed readiness_failed token=5 buffers=1
ce: readiness event kind=dropped submission=3 buffer=0 uptime_ms=290
ce: readiness event kind=released submission=0 buffer=1 uptime_ms=290
ce: readiness event kind=released submission=0 buffer=11 uptime_ms=290
ce: readiness case=failed verdict=dropped writes=0 on_screen=B
ce: readiness case=timeout present submission=4 token=7 held=1 readiness_timeout_ms=50 uptime_ms=330
ce: readiness event kind=dropped submission=4 buffer=0 uptime_ms=390
ce: readiness event kind=released submission=0 buffer=1 uptime_ms=390
ce: readiness case=timeout verdict=dropped writes=0 on_screen=B
ce: readiness write set_app_buffer buffer=A uptime_ms=430
ce: readiness event kind=presented submission=5 buffer=0 uptime_ms=450
ce: readiness event kind=released submission=0 buffer=2 uptime_ms=450
ce: readiness after verdict=presented on_screen=A
ce: readiness summary writes=4 isr_writes=0 vsyncs=20 dma_done=1
ce: stack size=32768 unused=26080
PASS
```

The lines before `ce: readiness start` are the app's earlier scenario
(plan, commit, latch, release with a fake backend in `src/main.c`); it still
passes. Before this change it failed at `ce_engine_init` (`FAIL ... engine
!= NULL`): the app passed a NULL `ctx`, which the engine refuses. The app
now passes the fake controller's state.

A failing check was also tried once on purpose (`CHECK(n == 1)` in the
`failed` case changed to `n == 2`): the run printed `FAIL 528 n == 2` and
`FAIL`, and `west build -t run` failed with `command exited with status 1`.
The change was reverted before the run above.

## What this does not show

- Any hardware: no board was used, no display controller, no real
  DMA-done interrupt. The fake driver latches every commit at the next
  timer tick.
- Timing of any kind: `uptime_ms`, the vsync count and the 50 ms readiness
  timeout are QEMU's `-icount` time.
- The cases `token_reused_after_release` and `failed_after_flag_set` of the
  host tests (`backends/twoplane/tests/twoplane_readiness.rs`); they were
  not run here.
- The Cortex-M7 or the Cortex-R5F the backend is meant for: QEMU emulates
  a Cortex-M4 (see the app's README, "Board and float ABI").
