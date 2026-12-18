# Board test: the engine on the Verdin AM62P's MCU R5F

`tests/board/am62p_r5f/` is a Zephyr application for the MCU Cortex-R5F of a Toradex Verdin AM62P. It drives the board's display through the engine's C API (`composition_engine.h`) and the two-plane backend (`backends/twoplane/ce_twoplane.c`, compiled from this repository). It uses no Slint and none of the demo's application code.

**Status (2026-12-15): the image builds and was run on the board; not passed** ([am62p-display-r5f-run-report-2026-12-15.md](am62p-display-r5f-run-report-2026-12-15.md)). Linux's `tidss` and the R5F's driver share the DSS `common` interrupt registers; with Linux's display container stopped, Linux cleared the R5F's VSYNC enable and the commits stopped latching, and with it running both cores drove the DSS. The panel never showed the scenes. The application takes its R5F board target from this repository (`tests/board`) and the display path from `zephyr-drivers/am62p_display`, yakogl's drivers copied into this repository and made 32-bit; `tests/board/am62p_r5f/README.md` ("Build record (2026-12-13)") has the record. From 2026-12-11 to 2026-12-12 it did not build, because yakogl builds its own display drivers for the Cortex-A53 only. `src/hw_am62p.c` was rewritten for that driver. The records below are of the image built before that change, with the showcase's board target and drivers.

**Status (2026-11-30), of that earlier image: run on a Verdin AM62P through the remoteproc route; all eight scenes `ok`, `RESULT PASS (8 scenes, vsyncs 14156)`, in two runs of the same image.** The eight photographs pass `camera-check`, and the board was put back on Torizon. No file of this test or of the backend needed a fix. The record is [m3-am62p-report.md](m3-am62p-report.md); see also [What was checked (2026-11-30, board run)](#what-was-checked-2026-11-30-board-run). The image build of 2026-11-28 is under [What was checked (2026-11-28, image build)](#what-was-checked-2026-11-28-image-build), and the host run behind a fake panel under [What was checked](#what-was-checked-2026-11-27).

## Layout

| File | What it is |
| --- | --- |
| `src/scenes.c`, `src/scenes.h` | The test: the scene sequence and what the firmware judges by itself. Uses only `<stdbool.h>`, `<stddef.h>`, `<stdint.h>`, the engine and the backend. The system and the driver come through `struct scenes_env`. |
| `src/main.c` | Zephyr: the port (`irq_lock`, `k_sem_give` at every vsync, `device_is_ready`), the display device (`DT_CHOSEN(zephyr_display)`), the two application buffers, `printk` as the console. After the sequence it idles with the last scene on the panel. |
| `src/hw_am62p.c` | `struct ce_twoplane_hw` bound to the DSS driver of `zephyr-drivers/am62p_display` (`<hwlayer_am62p/am62p_dss.h>`, copied from yakogl). It counts commits itself and derives the latched count and the front buffer from what that header has (`tests/board/am62p_r5f/README.md`). Until 2026-12-11 it was bound to the showcase's driver, which is the binding that ran on the board. |
| `boards/verdin_am62p_am62p54_mcu_r5f0_0.overlay` | Enables the display path (DSS1, the DSI host, the bridge), which the board leaves disabled, and chooses the display. |
| `CMakeLists.txt` | Builds the engine and the display drivers' Rust code with Cargo (one static library) and compiles the backend from `backends/twoplane`. |
| `prj.conf` | Configuration for the remoteproc route. |
| `host/fake_panel.c` | The same sequence on the host, behind a fake driver and a fake panel (see below). |

### The engine: why the static library

The application links `libcomposition_engine.a` of `composition-ffi-staticlib`. It is built for `armv7r-none-eabihf` without `std` and with `panic-handler`, the same build as the `thumbv7em` build in CI. The firmware has no Rust of its own, so the static library is the simpler route. It needs only stable Rust and the target's prebuilt `core` (`rustup target add armv7r-none-eabihf`): no nightly, no `rust-src`, and no Rust crate or Cargo workspace in the application. The demo builds `composition-ffi` as an rlib into its own Rust UI crate, because it already has Rust code (Slint). That reason does not apply here. The target is hard-float, so `prj.conf` sets `CONFIG_FPU=y` and `CONFIG_FP_HARDABI=y`. If the demo's R5F configuration uses the soft-float ABI, use `armv7r-none-eabi` in `CMakeLists.txt` instead.

## The scenes

The colours are flat. The safety plane uses ARGB8888, premultiplied: red, or fully transparent. The application plane uses RGB565: blue or green. The rectangle is a third of the panel's width and half its height, centred vertically, at 1/12 of the width from the left or right edge. Each scene is held for `TEST_HOLD_MS` (5000 ms by default, read from source) after its line is printed.

| # | Name | Frame | Firmware expects | The photograph should show |
| --- | --- | --- | --- | --- |
| 1 | `safety-only` | safety B, red all over | `CE_OK`, 1 commit (flip), presented | red everywhere |
| 2 | `app-under-safety` | safety A (clear, red rectangle left) over app 1 (blue) | `CE_OK`, 3 commits (buffer, enable, flip), presented, 1 release | blue, red rectangle on the left, on top |
| 3 | `app-replaced` | app 2 (green, frame number 2) | `CE_OK`, 1 commit, presented, 1 release | green, the red rectangle still on the left |
| 4 | `safety-flipped` | safety B again (clear, rectangle right) | `CE_OK`, 1 commit (flip), presented, 1 release | green, red rectangle on the right |
| 5 | `app-off` | safety B alone | `CE_OK`, 1 commit (plane off), presented, 1 release | the controller's background (black expected), red rectangle on the right |
| 6 | `refused-no-safety` | app 1 alone | `CE_ERR_BACKEND_REJECTED` (-16), 0 commits | unchanged from 5 |
| 7 | `refused-blank` | no layer | `CE_ERR_BACKEND_REJECTED`, 0 commits | unchanged from 5 |
| 8 | `refused-foreign-safety` | an ARGB8888 buffer that is not one of the driver's two | `CE_ERR_BACKEND_REJECTED`, 0 commits | unchanged from 5 |

Every scene also checks that the latched count equals the commit count after the frame was presented, and that the commit count did not change while the scene was held. A presented frame must be reported by `ce_poll_event` within 1000 ms (a target, not measured). Each scene prints one line:

```
SCENE <n> <name>: status <s> (expected <s>), commits <c> latched <l> (+<d>, expected +<d>), presented yes|NO|-, released <r> (expected <r>): ok|FAIL
```

The sequence ends with `RESULT PASS (...)` or `RESULT FAIL (...)`. Only the photographs can judge what the panel shows.

## Build

The command below builds the image as of 2026-12-13 (`tests/board/am62p_r5f/README.md`, "Build record (2026-12-13)").

It needs:

- `YAKOGL_DIR`: a checkout of yakogl's `main` (public, <https://github.com/signal-slot/yakogl>), outside this repository. Its `driver/` Zephyr module has the board `verdin_am62p` and the AM62P54 SoC that this repository's R5F target extends. The display drivers come from this repository (`zephyr-drivers/am62p_display`).
- `ZEPHYR_WORKSPACE`: the west workspace of `docs/zephyr-workspace.md` (Zephyr `v4.5.0`), with `hal_ti` among its modules.
- `ZEPHYR_SDK_INSTALL_DIR`: the Zephyr SDK. `$ZEPHYR_SDK_INSTALL_DIR/gnu/arm-zephyr-eabi` must exist.
- Rust: `rustup target add armv7r-none-eabihf`.

The R5F target `verdin_am62p/am62p54/mcu_r5f0_0`, its device tree and the R5F SoC boot code are in this repository, under the board root `tests/board` (`tests/board/boards/README.md`).

```sh
cd "$ZEPHYR_WORKSPACE"   # west must run inside the workspace
west build -p always -b verdin_am62p/am62p54/mcu_r5f0_0 \
  -d <build directory> <this repository>/tests/board/am62p_r5f -- \
  -DBOARD_ROOT=<this repository>/tests/board -DSOC_ROOT=<this repository>/tests/board \
  -DDTS_ROOT=<this repository>/tests/board \
  -DZEPHYR_EXTRA_MODULES="$YAKOGL_DIR/driver;<this repository>/zephyr-drivers/am62p_display" \
  -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR"
```

Optional: `-DTEST_HOLD_MS=<ms>`, and `-DTEST_APP_MAX_WIDTH=<px> -DTEST_APP_MAX_HEIGHT=<px>`. The default of 1280×800 is the largest panel that the two application buffers in `.bss` fit, 2 MB each. A larger panel ends the run with `SETUP: panel ... needs ...` and `RESULT FAIL (setup)`.

The builds recorded further down (2026-11-28, 2026-11-30) used another command: an explicit `-DZEPHYR_MODULES` list that ended with yakogl's two modules and the showcase, which then provided the R5F board target and the drivers.

CMake runs `cargo build --locked --release -p composition-ffi-staticlib --no-default-features --features panic-handler --target armv7r-none-eabihf` in this repository, with the target directory inside the build directory.

For the earlier image, the three points that were open before the first build were closed: `src/hw_am62p.c` was written; `prj.conf` gave a display, the DSI bridge, the resource table and the RAM console that work on the board; and the board run showed that the R5F's addresses of `.bss` are the addresses the DSS reads (the application plane's base-address register held `app_mem`'s addresses).

## Run

Use the remoteproc route, as the session of 2026-11-30 ran it (below, and `docs/m3-am62p-report.md`). Install the image as the R5F's firmware and stop or unbind what the R5F's drivers need before it takes the display (that session unbound `20010000.i2c` from `omap_i2c`; with other drivers the list is to be checked again on the board). Start the remote processor and read the console from its trace buffer. Photograph each scene: the lines are printed when a scene starts, then the scene holds for `TEST_HOLD_MS`. Then restore what was stopped or unbound and reboot into Torizon. A second stop of the remote processor fails, so a second image needs a reboot. This route leaves the boot chain alone.

## Display-less board sessions (2026-12-12)

Three board sessions of 2026-12-12 ran display-less images on the MCU R5F through `scripts/am62p-r5f-run.sh`. **None of them is a display result, and none counts toward M3.** The images use a stub hardware layer that touches no display register and draws nothing. Every board session ends with the board back on its Torizon boot chain and `TORIZON UP` confirmed over ssh, as [am62p-torizon-recovery.md](am62p-torizon-recovery.md) describes.

| Date | Report | Observed result (copied from the report) | Runbook |
| --- | --- | --- | --- |
| 2026-12-12 | [Readiness app runs](fences/am62p-r5f-readiness-2026-12-12.md) | Two-plane readiness wait on the R5F, flag set from a timer interrupt or a second thread: four runs, each on a fresh boot, all `RESULT PASS`. | [am62p-r5f-readiness-runbook.md](am62p-r5f-readiness-runbook.md) |
| 2026-12-12 | [Exit paths of `am62p-r5f-run.sh`](am62p-r5f-exit-paths-run-report-2026-12-12.md) | Statuses 129, 130 and 143 caused by signals; a failing unbind gave status 1; status 4 only through an injected read-only bind mount; a `--timeout` expiry was not caused. One script bug found and fixed. The board ended with `TORIZON UP`. | [am62p-r5f-exit-paths-runbook.md](am62p-r5f-exit-paths-runbook.md) |
| 2026-12-12 | [M3-03 link probe, repeat addendum](am62p-r5f-link-probe-repeat-run-report-2026-12-12.md) | Six more runs, all `RESULT PASS`; all six had a scene 10 mid-write: 14 mid-write frames in total, at offsets 15930 to 15950 us. | [am62p-r5f-linkprobe-repeat-runbook.md](am62p-r5f-linkprobe-repeat-runbook.md) |

## The host run

`cargo test --workspace` includes `board_scenes_behind_a_fake_panel` in `backends/twoplane/tests/twoplane.rs`, which is also part of CI. It compiles `src/scenes.c`, the backend and `host/fake_panel.c` with the host's C compiler and links them with the engine. Then it runs the sequence on a 96×48 fake panel. At every frame start the fake driver latches its shadow registers. At every hold the fake panel composes the active planes at a corner and at the middle of each rectangle position, and compares them with the "should show" column above. This checks the sequence and its own judgement. It cannot check the driver, the timing or the caches.

## What was checked (2026-11-30, board run)

Full record: [m3-am62p-report.md](m3-am62p-report.md).

- **Board:** Toradex Verdin AM62P WB on a Dahlia carrier, Torizon OS 7.6.1+build.38, kernel 6.6.138-7.6.1, 7 inch DSI display (SN65DSI83 bridge, 1024x600).
- **Image:** built with the command of that date (the note at the end of [Build](#build)) with `-DTEST_HOLD_MS=30000` from commit `0f4cca01cfed`; 1308480 bytes. A photograph takes about 15 s with the farm's camera, so the default hold of 5000 ms is too short for it.
- **Route:** the firmware file in a directory under `/tmp`, `/sys/module/firmware_class/parameters/path` pointed at it, `20010000.i2c` unbound from `omap_i2c`, `echo start`. No display container was running, and `tidss` stayed bound. The console was read from `trace0`; the serial console was not used.
- **Result:** the eight `SCENE` lines `ok` with commits and latched 1, 4, 5, 6, 7, 7, 7, 7, and `RESULT PASS (8 scenes, vsyncs 14156)`, the same in both runs and the same counts as the host run. The GO bit read clear in every hold. The photographs show what the table under [The scenes](#the-scenes) says, including the black background in scenes 5 to 8.
- **Restore:** `echo stop` (the image has no mailbox handler: the driver times out after a few seconds and then stops the core), bind `20010000.i2c` again, reboot. Linux's display bridge comes back only with the reboot. The state snapshot after the reboot equals the one before.
- **Not checked:** the default hold; the GO bit right after a commit; SYNC_LOST and underflow counts from the R5F's driver (the test does not print them); the serial console.

## What was checked (2026-11-28, image build)

- **Command:** the one this section had on that date (the note at the end of [Build](#build)), run as written with `ZEPHYR_TOOLCHAIN_VARIANT=zephyr` from inside `$ZEPHYR_WORKSPACE`, a build directory under `$TMPDIR`, and the module list exactly as given. `YAKOGL_DIR` was a read-only checkout of yakogl `main` beside the demo (a new clone was not possible in that session). No file of the demo or of yakogl was written or copied.
- **Result:** success. `west build` exited 0 (157 of 157 steps) and `zephyr/zephyr.elf` exists. No file of `tests/board/am62p_r5f` needed a fix.
- **Versions:** Zephyr 4.5.0 (the workspace's `VERSION`; revision 41d10b597304), Zephyr SDK 1.0.1 with `gnu/arm-zephyr-eabi`, `ZEPHYR_TOOLCHAIN_VARIANT=zephyr`, stable rustc 1.99.0 (2026-09-28) with the `armv7r-none-eabihf` target, west in the workspace's Python virtual environment.
- **Image size** (from the ELF section headers, in bytes; `arm-zephyr-eabi-size` itself was not run): text 80412 (code 0xeec8 + vector/boot + rodata + ISR tables, 0x376c of rodata), data 192, bss 4093336 + noinit 4936256 + RAM_CONSOLE 65536. The linker's own report: RAM 9142656 B of 12 MB (72.66%), ATCM 288 B of 32 KB, RSC_TABLE 68 B of 64 KB, RAM_CONSOLE 64 KB of 64 KB. The `.bss` is dominated by the two application buffers (2 MB each for the default 1280×800 limit) plus the `noinit` area.
- **Link (M3-05 evidence):** the final link of `zephyr.elf` succeeded with no unresolved symbol. That includes the engine's static library `libcomposition_engine.a` built for `armv7r-none-eabihf`, `ce_twoplane.c` and `scenes.c`, and `__aeabi_memclr4`, which the engine needs. Which object supplied `__aeabi_memclr4` (the library's weak copy from compiler_builtins or the C library) was not looked at; the map file was not inspected.
- **Not checked:** anything on a board; the image's behaviour; the host test and CI checks are in the report of the same change.

## What was checked (2026-11-27)

- **Host run:** `cargo test -p composition-twoplane board_scenes`. All eight scenes were `ok`, with commit and latched counts 1, 4, 5, 6, 7, 7, 7, 7, and the result was `RESULT PASS (8 scenes, vsyncs 61)`. Every `PANEL` line matched the expected colours.
- **Engine library for the R5F:** `cargo build --locked -p composition-ffi-staticlib --no-default-features --features panic-handler --target armv7r-none-eabihf --release` built with stable rustc 1.99.0. Only `rustup target add armv7r-none-eabihf` was needed. The library defines every engine symbol the test calls. It also defines `__aeabi_memclr4` and `memcpy` as weak symbols, from compiler_builtins.
- **C for the R5F:** `src/scenes.c` and `backends/twoplane/ce_twoplane.c` compiled without warnings with clang 23. The flags were `--target=armv7r-none-eabihf -mcpu=cortex-r5 -mfpu=vfpv3-d16 -mfloat-abi=hard -std=c11 -Wall -Wextra -Werror -pedantic -ffreestanding -nostdinc -O2`, with clang's own headers. The objects need nothing beyond the engine, the backend and `__aeabi_memclr4`. They were not linked: there was no Arm linker that could be run.
- **Not checked:**
  - The Zephyr build from this repository's `main`: not run (the owner's commit `361e31f` reports that the image builds; that is not a result of this repository's checks).
  - `arm-zephyr-eabi-gcc`: present in the SDK, but not run.
  - Anything on the board or the panel: no scene was run there, so there are no photographs and no console lines from hardware.
