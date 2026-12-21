# AM62P MCU R5F board test: M3-03 scenes 9 to 12 (Zephyr, draft)

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

The image does not build from yakogl main (see [Build](#build)); not run on a
board; no hardware result.

This is a Zephyr application for the MCU Cortex-R5F of a Verdin AM62P. It
implements scenes 9 to 12 of
[docs/m3-03-board-test-design.md](../../../docs/m3-03-board-test-design.md):
the safety layer and the producer's failure behaviour under real R5F and DSS
concurrency (`docs/open-issues.md` M3-03). Like the eight-scene app in
[tests/board/am62p_r5f](../am62p_r5f/README.md), it uses only the engine's C
API (`crates/composition-ffi/include/composition_engine.h`) and the two-plane
backend (`backends/twoplane`). It prints `SCENE` lines and one `RESULT`
line.

Status (2026-11-28): the sequence has run on the host behind the fake panel
only, with `scripts/check-am62p-m3-03-c.sh`. The result was `RESULT PASS`,
with scene 12b skipped on the host. That is a check of the scenes' logic, not
a board result. (At that date the image had never been built.)

Status (2026-12-11): the build was tried and stops in yakogl's `driver/`
module ([Build](#build)).

Status (2026-12-11, board session): the build stops in the same place on the
session's machine, so scenes 9 to 12 were not run on the board and the
parameters are still the host placeholders. The session measured the GO bit
under Torizon instead (frame period, set duration, latch within one frame):
[docs/m3-03-am62p-report-2026-12-11.md](../../../docs/m3-03-am62p-report-2026-12-11.md).

Status (2026-12-11, link probe and yakogl gap): the scenes, the two-plane
backend and the engine link for the R5F in the link probe
([../am62p_r5f_m3_03_link/README.md](../am62p_r5f_m3_03_link/README.md));
observed, with a stub hardware layer, not run. The image itself is still
blocked by yakogl's display drivers, as detailed in
[docs/am62p-r5f-yakogl-gap.md](../../../docs/am62p-r5f-yakogl-gap.md).
`scripts/am62p-r5f-run.sh` had a trace0 bug, recorded in
`docs/am62p-r5f-run-report-2026-12-11.md`.

Status (2026-12-12): the image stays unbuildable from yakogl main (observed;
recheck section of
[docs/am62p-r5f-yakogl-gap.md](../../../docs/am62p-r5f-yakogl-gap.md)). The
blockers, in short:

- B1 is the build guard (see [Build](#build)); it is multi-line aware.
- B2 (float ABI) is closed on `armv7r-none-eabihf`
  ([docs/am62p-r5f-float-abi-source.md](../../../docs/am62p-r5f-float-abi-source.md)).
- B5 is the TISCI blocker. A scratch build with B1 to B5 patched in a copy of
  yakogl links (observed, host, scratch copy, not for the board; the B5 patch
  is a link-only stub that answers nothing about B5; section 9.2 of
  [docs/m3-03-session-procedure.md](../../../docs/m3-03-session-procedure.md)).
  Earlier trial with B1 to B4 patched, which stopped at B5:
  [docs/am62p-r5f-yakogl-patch-trial.md](../../../docs/am62p-r5f-yakogl-patch-trial.md).
- B6 (MMIO barriers) and B7 (the buffer address against the DSS bus address)
  do not stop the build, but each needs an answer before a run means
  anything; they are described in
  [docs/am62p-r5f-yakogl-issue-drafts.md](../../../docs/am62p-r5f-yakogl-issue-drafts.md).

Candidate parameters for the first board run are in
[docs/m3-03-param-candidates-2026-12-12.md](../../../docs/m3-03-param-candidates-2026-12-12.md)
(inferred from the 2026-12-11 Torizon figures; not chosen, not measured on
the board). The run script's stop-file path is now observed on the board:
[docs/am62p-r5f-stop-run-report-2026-12-12.md](../../../docs/am62p-r5f-stop-run-report-2026-12-12.md).
Scenes 9 to 12 have still not run on the board.
Further source studies (read from source or inferred, not measured on the
board): the latch-to-callback time D, as an inferred range, in
[docs/m3-03-latch-callback-source.md](../../../docs/m3-03-latch-callback-source.md);
the link of the image with the blockers patched in a scratch yakogl copy (not
for the board) in
[docs/am62p-r5f-patch-trial-link-2026-12-12.md](../../../docs/am62p-r5f-patch-trial-link-2026-12-12.md);
and the float ABI for yakogl's Rust drivers in
[docs/am62p-r5f-float-abi-source.md](../../../docs/am62p-r5f-float-abi-source.md).

## Scenes

| Scene | Steps | The firmware judges | The photograph shows |
| --- | --- | --- | --- |
| 9 producer-stop | start; (a) stop between `ce_begin_write` and `ce_finish_write`, restart; (b) stop after `ce_finish_write` with no present; (c) stop after a present for longer than the latch timeout, restart | (a) present refused with `CE_ERR_BUFFER_NOT_READY` and no commit; no commit and no event while stopped; one commit per change after a restart; releases | the last frame stays during each stop: no magenta (half drawn), no yellow (finished, not presented) |
| 10 flip-sweep | an application commit, then a safety flip at an offset from the vsync: coarse offsets over one frame period, fine offsets around the next frame start | one end (presented or dropped) per submission, the second always presented; 2 releases per run; latched = commits; buffer states; a histogram per offset of "before", "mid-write" and "dropped" | the end state only |
| 11 burst | `M3_BURST_N` presents right after a frame start (application buffers X, Y, X, ..., one flip), repeated; then a long burst against the busy and queue-full refusals | within one frame: N-1 dropped, the last presented, the releases the engine owes, commits = writes; a burst that crossed a frame start is counted apart | the last frame of the burst; the other application colour must not stay on |
| 12 cache | 12a: draw, clean the cache, present; 12b: draw white without the cache clean, present | 12a: the clean's return value, and whether its start and length are cache-line aligned; counts as other scenes. No coherence claim | 12a: the new colour. 12b: all white means no difference; the old colour or bands of it mean the buffer is cached and the clean is needed |

Before every photographed state the firmware prints a `HOLD` line with what
the panel should show: the application colour and the side of the red
rectangle. The colours and the rectangle are those of scenes 1 to 8
(`../am62p_r5f/src/scenes.h`), plus `M3_APP_YELLOW`, `M3_APP_MAGENTA` and
`M3_APP_WHITE` in `src/m3_03.h`.

## Parameters

Every timing, sweep and burst parameter is a named constant at the top of
`src/m3_03_scenes.c`. Each is marked "to be chosen on the board" and can be
overridden with `-D` (for example
`west build ... -- -DEXTRA_CFLAGS=-DM3_SWEEP_REPS=10`). The values in the file
are placeholders that suit the host run. The M3 test plan sets the pass
criteria. `prj.conf` sets a 16 KB console buffer; its size is to be chosen on
the board as well.
Candidate values for the first board run are in
[docs/m3-03-param-candidates-2026-12-12.md](../../../docs/m3-03-param-candidates-2026-12-12.md).

## Files

- `src/m3_03.h`, `src/m3_03_scenes.c`: the sequence. It needs no operating
  system and no C library.
- `src/main.c`: the Zephyr port (printk, `k_busy_wait`, the uptime clock,
  `sys_cache_data_flush_range`).
- `host/m3_03_host.c`: the host program. It includes
  `../am62p_r5f/host/fake_panel.c` for its fake driver. It adds a fake clock
  (a frame start every 16 ms, each driver write takes 50 us) and checks every
  pixel of the panel at each hold.
- `CMakeLists.txt` uses `../am62p_r5f/src/hw_am62p.c` (the DSS driver
  binding) and `backends/twoplane/ce_twoplane.c` by path. Nothing is copied.

## Build

The same command as the eight-scene app, with this directory
([../am62p_r5f/README.md](../am62p_r5f/README.md)):

```sh
cd "$ZEPHYR_WORKSPACE"
west build -p always -b verdin_am62p/am62p54/mcu_r5f0_0 -d <build-dir> <repo>/tests/board/am62p_r5f_m3_03 \
    -- -DBOARD_ROOT=<repo>/tests/board -DSOC_ROOT=<repo>/tests/board -DDTS_ROOT=<repo>/tests/board \
       -DZEPHYR_EXTRA_MODULES="$YAKOGL_DIR/driver" -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR"
```

Result (2026-12-11; Zephyr `v4.5.0`, Zephyr SDK 1.0.1, yakogl
`cff840fa56bc`): **it does not build.** The configuration stops where the
eight-scene app's stops, in yakogl's `driver/` module:

```
CMake Error at <yakogl>/driver/zephyr/CMakeLists.txt:185 (message):
  yakogl-drivers: libyakogl_drivers.a is built for aarch64 only
```

The reasons, and what the driver binding does about the three calls yakogl's
header lacks, are in that app's README ("What does not build", "What
`src/hw_am62p.c` takes from yakogl's driver"). The same diagnostic was made
for this app: `src/main.c` and `src/m3_03_scenes.c` compile for the R5F with
no warning against yakogl's header; nothing was linked.

Latest, Recheck 6 (observed 2026-12-19): the image still does not build. yakogl
`main` at `b3d5a3c0877b` still has B1 to B5; configuration stops on B1 at this
app's build guard (`CMakeLists.txt:37`, `depends on ARM64` at
`driver/zephyr/Kconfig.am62p:58`); B5 is not settled in yakogl. See
[Recheck 6](../../../docs/am62p-r5f-yakogl-recheck-6-2026-12-19.md) and its
[gap-page section](../../../docs/am62p-r5f-yakogl-gap.md#recheck-6-2026-12-19). No board session ran.

Recheck 3 (2026-12-12): the image still does not build. yakogl `main` at
`8e808cf7ffaa` still has the blockers B1 to B5, with unchanged line numbers
(observed); see
[Recheck 3 (2026-12-12)](../../../docs/am62p-r5f-yakogl-gap.md#recheck-3-2026-12-12)
in the gap study. The earlier results (`92196679aba0`, `cff840fa56bc`) are kept
as history.

The study of what yakogl lacks, with the lines it cites, is
[../../../docs/am62p-r5f-yakogl-gap.md](../../../docs/am62p-r5f-yakogl-gap.md);
its base is `cff840fa56bc`, and its latest recheck is
[Recheck 6 (2026-12-19)](../../../docs/am62p-r5f-yakogl-gap.md#recheck-6-2026-12-19)
at `b3d5a3c0877b`. To recheck against a newer yakogl
checkout, run `scripts/check-yakogl-r5f-ready.sh`.

`CMakeLists.txt` has a build guard: while yakogl's
`driver/zephyr/Kconfig.am62p` still has a `depends on ... ARM64` line, the
configuration stops early with `needs environment: yakogl display drivers are
64-bit only`, instead of failing deep inside yakogl's module. The guard stops
only when a dependency of the `YAKOGL_DRV_DSS_AM62P` or
`YAKOGL_DRV_DSI_CDNS_J721E` config names `ARM64` and has no `||`. A
dependency is a `depends on` line, written on one line or over several with a
trailing backslash, or an enclosing `if <expr>` ... `endif` block. Helper
symbols are not followed. A fix such as `ARM64 || CPU_CORTEX_R5` passes. The
rule is in `cmake/yakogl_kconfig_guard.cmake` and is the same as B1 in
`scripts/check-yakogl-r5f-ready.sh`; the two must stay in step, and
`scripts/check-yakogl-r5f-ready-guard.test.sh` checks both.
`scripts/check-all.sh` runs that test; it needs `cmake`.

`boards/verdin_am62p_am62p54_mcu_r5f0_0.overlay` includes the eight-scene
app's overlay, which enables the display path.

## What the host run cannot show

The host's fake panel latches only at its own frame starts and reads memory
directly. It cannot show real concurrency, the GO bit, or caches. So 12b
prints `SCENE 12 skipped (host): ...` there. The mid-write case of scene 10
appears on the host only because the fake clock lets a frame start fall
inside a driver write.
