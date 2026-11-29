# am62p_r5f_scenes: the AM62P board test's scenes in upstream Zephyr, in QEMU

A Zephyr application for the upstream board `qemu_cortex_r5`. It runs the
scene sequence of the AM62P board test (`tests/board/am62p_r5f/`) through the
engine's C API and the two-plane backend, on a fake display driver.

**This is QEMU emulation. It is not an AM62P observation.** Nothing here ran
on a Verdin AM62P, on an R5F of an AM62P, or on a DSS. No number below is a
measurement of hardware.

## What it is for (M3-05)

`docs/open-issues.md` M3-05 asks for the engine linked into a real firmware
build. The board test's own image needs a board and a DSS driver from a
private repository. This app needs nothing private:

- the board, the SoC and the start-up code are upstream Zephyr's
  (`boards/qemu/cortex_r5`, an emulated Cortex-R5 of a Xilinx ZynqMP);
- the toolchain is the Zephyr SDK's `arm-zephyr-eabi`;
- the engine is `libcomposition_engine.a` of `crates/composition-ffi-staticlib`,
  built by cargo for `armv7r-none-eabihf` with the same command as in
  `tests/board/am62p_r5f/CMakeLists.txt`.

What a PASS shows: the static library links into a Zephyr image for a
Cortex-R5 with the hard-float ABI, and the C API works there with a real
interrupt (the timer's) calling the backend's vsync callback.

What it does not show: anything about the AM62P DSS, its GO bit, its real
vsync, the remoteproc route, memory carve-outs, caches, or timing.

## What is shared with the board test and what is not

| Part | Here | Board test |
|---|---|---|
| Scene sequence | `tests/board/am62p_r5f/src/scenes.c`, `scenes.h` (same files, by relative path) | the same |
| Backend | `backends/twoplane/ce_twoplane.c` (same file) | the same |
| Engine library | cargo, `armv7r-none-eabihf`, `--no-default-features --features panic-handler --release` | the same |
| Port (lock, wake, wait) | `src/main.c`: `irq_lock`, `k_sem_give`, `k_sem_take` | `src/main.c`, the same calls |
| Display driver | `src/hw_qemu.c`: a fake in RAM | `src/hw_am62p.c` on the DSS driver |
| Panel | `src/hw_qemu.c`: a fake, 96x48, looked at by code | a real panel, photographed |
| Console | the emulated UART | the remoteproc trace buffer |
| Scene hold time | 100 ms | 5000 ms |

`src/hw_qemu.c` is the Zephyr form of the host fake
`tests/board/am62p_r5f/host/fake_panel.c`: the same shadow and active
registers, the same commit and latched counters, the same panel check and
the same table of expected colours. The host file itself is not compiled
here because it has its own `main` and uses `stdio`.

## Vsyncs are simulated

There is no display hardware in this run. **The vsync is a `k_timer`** with a
period of 20 ms of emulated time (two ticks of the board's 100 Hz system
clock). In its interrupt the fake driver copies the shadow registers to the
active ones, makes the latched count equal the commit count, and calls the
backend's vsync callback. The 20 ms is a choice, not the refresh period of
any panel. QEMU runs with `-icount`, so the emulated time is not wall-clock
time. The vsync count in the `RESULT` line is therefore not compared with
anything.

## Console

The lines of `scenes.c` (`BEGIN`, `SETUP`, `SCENE`, `RESULT`), one `PANEL`
line after each scene (what the fake panel shows at a corner and in the
middle of the left and right rectangles), then:

```
QEMU-R5-APP: simulated vsyncs <n> (period 20 ms), latches <n>, wakes <n>, flushes <n>, scenes held <n>, panel failures <n>
QEMU-R5-APP PASS
```

or `QEMU-R5-APP FAIL`. The app then ends QEMU with a semihosting `SYS_EXIT`
(`CONFIG_SEMIHOST=y`): exit status 0 on PASS and 1 on FAIL, so
`west build -t run` returns.

## Build and run

Needs:

- A west workspace of upstream Zephyr v4.5.0 and the Zephyr SDK 1.0.1 with
  `arm-zephyr-eabi`: `scripts/prepare-zephyr.sh <dest>` makes both
  (`docs/zephyr-workspace.md`). Export `ZEPHYR_WORKSPACE` and
  `ZEPHYR_SDK_INSTALL_DIR` as it prints. No further west module is needed.
- Rust with the target: `rustup target add armv7r-none-eabihf`.
- To run: `qemu-system-xilinx-aarch64`. **A plain `qemu-system-arm` does not
  work.** `boards/qemu/cortex_r5/board.cmake` at v4.5.0 sets
  `QEMU_BINARY_SUFFIX xilinx-aarch64` and `-machine arm-generic-fdt`, which
  is Xilinx's QEMU. The Zephyr SDK's host tools provide it. The minimal SDK
  bundle carries their installer:

  ```sh
  "$ZEPHYR_SDK_INSTALL_DIR"/hosttools/zephyr-sdk-x86_64-hosttools-standalone-0.10.sh -y -d <dir>
  export QEMU_BIN_PATH=<dir>/sysroots/x86_64-pokysdk-linux/usr/bin
  ```

  (`setup.sh -h` of the SDK installs them inside the SDK instead; the script
  below finds them there without `QEMU_BIN_PATH`.)

One command does the build, the run and the comparison:

```sh
sh scripts/run-qemu-r5-scenes.sh
```

It prints `QEMU-R5 PASS`, `QEMU-R5 FAIL: <reason>`, or
`QEMU-R5 SKIP: <what is missing>` (exit 0) when the workspace, the SDK, the
Rust target or QEMU is missing. PASS means: the build linked, the run ended
by itself with status 0, the app printed `QEMU-R5-APP PASS`, and the `SCENE`
and `RESULT` lines equal `scripts/testdata/am62p-console/host-run.txt` (the
host run of the same scenes) except for the vsync count.
`sh scripts/run-qemu-r5-scenes.test.sh` tests the SKIP paths with fake
environments.

By hand, from the west workspace:

```sh
west build -p always -b qemu_cortex_r5 -d <build-dir> <repo>/tests/qemu/am62p_r5f_scenes
west build -d <build-dir> -t run
```

Use a build directory outside the repository and outside `/tmp`. CI does not
build or run this app.

## Record: 2026-11-29, QEMU emulation, not an AM62P observation

Repository at `3e14e20` plus this directory and the script. Command:
`sh scripts/run-qemu-r5-scenes.sh` with `QEMU_BIN_PATH` set to the SDK host
tools as above. Result: `QEMU-R5 PASS`, exit status 0.

| What | Value |
|---|---|
| Date | 2026-11-29 |
| Zephyr | v4.5.0 (upstream, from `scripts/prepare-zephyr.sh`) |
| Board | `qemu_cortex_r5` (`boards/qemu/cortex_r5` exists at v4.5.0) |
| Zephyr SDK | 1.0.1, `arm-zephyr-eabi`, GCC 14.3.0 |
| QEMU | `qemu-system-xilinx-aarch64` from the SDK 1.0.1 host tools (installer 0.10); its version string was not read |
| Rust | `rustc 1.98.0-nightly (4c9d2bfe4 2026-07-01)`, target `armv7r-none-eabihf` |
| Host | x86_64 Linux |

Size of `zephyr.elf` (`arm-zephyr-eabi-size`), host build output, 2026-11-29:

```
   text	   data	    bss	    dec	    hex	filename
 131064	    176	 104670	 235910	  39986	zephyr/zephyr.elf
```

The linker's table for the same build (the image is not XIP, so all of it is
in RAM):

```
Memory region         Used Size  Region Size  %age Used
           FLASH:           0 B        32 MB      0.00%
             RAM:      235936 B        64 MB      0.35%
             OCM:           0 B       256 KB      0.00%
        IDT_LIST:           0 B        32 KB      0.00%
```

The `bss` holds the engine's storage (28672 B, `CE_ENGINE_SIZE`), the main
stack (16384 B), the two fake safety buffers (36864 B) and the two
application buffers (18432 B). These sizes belong to this QEMU image. They
are not the size of the AM62P image, whose buffers are the panel's size.

Run output (the script's output from its `west build -t run` step on;
QEMU emulation):

```
== west build -t run (QEMU emulation, at most 120 s)
BEGIN hwlayer-manager board test am62p_r5f
SETUP: panel 96x48, safety stride 384, commits 0 latched 0
SCENE 1 safety-only: status 0 (expected 0), commits 1 latched 1 (+1, expected +1), presented yes, released 0 (expected 0): ok
PANEL 1: corner red, left red, right red
SCENE 2 app-under-safety: status 0 (expected 0), commits 4 latched 4 (+3, expected +3), presented yes, released 1 (expected 1): ok
PANEL 2: corner blue, left red, right blue
SCENE 3 app-replaced: status 0 (expected 0), commits 5 latched 5 (+1, expected +1), presented yes, released 1 (expected 1): ok
PANEL 3: corner green, left red, right green
SCENE 4 safety-flipped: status 0 (expected 0), commits 6 latched 6 (+1, expected +1), presented yes, released 1 (expected 1): ok
PANEL 4: corner green, left green, right red
SCENE 5 app-off: status 0 (expected 0), commits 7 latched 7 (+1, expected +1), presented yes, released 1 (expected 1): ok
PANEL 5: corner black, left black, right red
SCENE 6 refused-no-safety: status -16 (expected -16), commits 7 latched 7 (+0, expected +0), presented -, released 0 (expected 0): ok
PANEL 6: corner black, left black, right red
SCENE 7 refused-blank: status -16 (expected -16), commits 7 latched 7 (+0, expected +0), presented -, released 0 (expected 0): ok
PANEL 7: corner black, left black, right red
SCENE 8 refused-foreign-safety: status -16 (expected -16), commits 7 latched 7 (+0, expected +0), presented -, released 0 (expected 0): ok
PANEL 8: corner black, left black, right red
RESULT PASS (8 scenes, vsyncs 49)
QEMU-R5-APP: simulated vsyncs 49 (period 20 ms), latches 5, wakes 49, flushes 5, scenes held 8, panel failures 0
QEMU-R5-APP PASS
== SCENE/RESULT lines equal the host reference (vsync count ignored)
QEMU-R5 PASS
```

Notes on this run, all QEMU emulation, 2026-11-29:

- The eight `SCENE` lines and the `RESULT` line equal the host reference
  (`host-run.txt`, vsyncs 61) except for the vsync count (49 here). Both
  counts are simulated.
- `latches 5` for 7 commits: the three commits of scene 2 (buffer, enable,
  flip) were written between two timer interrupts and latched together.
  This is the fake driver's behaviour. It says nothing about how the DSS
  latches.
- The same script on the same node without `QEMU_BIN_PATH` (only a plain
  `qemu-system-arm` on `PATH`) printed
  `QEMU-R5 SKIP: qemu-system-xilinx-aarch64 not found (QEMU_BIN_PATH, the SDK's host tools, PATH)`
  and returned 0.
- Negative checks, each made by a temporary change that was reverted: with
  one expected panel colour changed, the app printed `QEMU-R5-APP FAIL` and
  the script `QEMU-R5 FAIL: the app did not print QEMU-R5-APP PASS`; with
  the semihosting exit removed, the script printed
  `QEMU-R5 FAIL: the QEMU run did not end within 10 s`
  (`QEMU_R5_TIMEOUT=10`) and no QEMU process stayed behind.

## Limits

- An emulated Cortex-R5 of a ZynqMP is not the AM62P's MCU R5F. The CPU
  architecture (Armv7-R, VFPv3-D16, hard-float ABI) and the Rust target are
  the same; the SoC, the interrupt controller wiring, the memory map and the
  boot route are not.
- The display driver and the panel are fakes. The colours in the `PANEL`
  lines are read from RAM, not from a display.
- The link in the AM62P firmware build itself, and its run on the board, are
  the board test's (`docs/board-test-am62p-r5f.md`).
