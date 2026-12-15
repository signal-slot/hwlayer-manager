# Composition engine on the i.MX95 Cortex-M7 (Zephyr)

A Zephyr application that links the engine's C ABI, `libcomposition_engine.a` from `composition-ffi-staticlib` built for `thumbv7em-none-eabihf`, through `crates/composition-ffi/include/composition_engine.h`. It presents five fixed scenes to a backend that describes the stock Zephyr DPU driver, and prints each plan (or the reason there is none) on the console.

The backend matches the "i.MX95, Zephyr" section of `docs/platform-capabilities.md` (read from source, not measured): one output, one primary framebuffer plane, linear RGB565 / RGB888 / ARGB8888, opaque only, no plane alpha, no scaling, no rotation, a fixed zpos. The plane is marked full-output-only because the driver exposes a single framebuffer for the whole panel (inferred). The output is 1280x800, the size of the Verdin iMX95 setup's 10.1" LVDS panel. That is an assumption of this test: nothing reads the panel.

**No display access.** The backend's `check` accepts what the planner proposes, and its `commit` only prints the assignments and reports the latch at once. The program uses the console UART and nothing else. It is a test of the engine on the M7 toolchain and memory budget, not of scanout.

Upstream Zephyr only. Nothing here comes from the showcase.

## Target

`verdin_imx95/mimx9596/m7`, the board definition in `tests/board/boards/toradex/verdin_imx95` (pass `-DBOARD_ROOT=<repo>/tests/board`), and `imx95_evk/mimx9596/m7`, the upstream i.MX95 EVK M7 target (TCM, XIP). Both were host-built on Zephyr v4.5.0 on 2026-12-15 (see "Host build 2026-12-15"); nothing was run on any board. On Verdin this app builds with `CONFIG_OPENAMP_RSC_TABLE` unset, so it is console only. Loading on the Verdin (remoteproc, console UART, memory map) is not covered here; see `docs/imx95-zephyr-feasibility.md` once it exists.

## Zephyr version

The pin comes from `scripts/prepare-zephyr.sh`: upstream `zephyrproject-rtos/zephyr` tag `v4.5.0` and Zephyr SDK 1.0.1 (`arm-zephyr-eabi`), with the modules `hal_nxp`, `cmsis`, `cmsis_6`, `libmetal` and `open-amp` from that tag's `west.yml`. The 2026-11-28 results under "Status" were recorded on an earlier Zephyr `main` checkout (2026-11-27, Zephyr 4.5.99) and are kept as history. The current build record is the 2026-12-15 host build on Zephyr v4.5.0 below; the emulation output was not re-run at this pin.

## Build

Prerequisites: a Zephyr workspace (`west init` / `west update`, or at least `zephyr` plus the `hal_nxp` and `cmsis_6` modules), the Zephyr SDK with `arm-zephyr-eabi`, and Rust with the `thumbv7em-none-eabihf` target:

```sh
rustup target add thumbv7em-none-eabihf
```

### One step (CMake runs cargo)

From the repository root (`target/` is git-ignored; with `ZEPHYR_BASE` set, `west` does not need to run inside the workspace):

```sh
west build -b imx95_evk/mimx9596/m7 -d target/zephyr/imx95_m7_engine tests/board/imx95_m7_engine
```

The build runs, from the repository root and with `CARGO_TARGET_DIR` inside the build directory:

```sh
cargo build --locked -p composition-ffi-staticlib --no-default-features --features panic-handler --target thumbv7em-none-eabihf --release
```

and links the resulting `libcomposition_engine.a`. Cargo runs on every build and does nothing if nothing changed.

### Two steps (prebuilt library)

```sh
cargo build --locked -p composition-ffi-staticlib --no-default-features --features panic-handler --target thumbv7em-none-eabihf --release
west build -b imx95_evk/mimx9596/m7 -d target/zephyr/imx95_m7_engine tests/board/imx95_m7_engine -- \
  -DCOMPOSITION_ENGINE_LIB=$PWD/target/thumbv7em-none-eabihf/release/libcomposition_engine.a
```

### Configuration notes

- `CONFIG_FPU` and `CONFIG_FP_HARDABI`: the Rust target uses the hard-float calling convention, so Zephyr has to as well, or the link fails on mismatched VFP attributes. The upstream M7 defconfig does not enable the FPU itself.
- `CONFIG_MAIN_STACK_SIZE=16384`: the planner runs on `main`'s stack. The size is a margin, not a measurement.
- The engine needs `CE_ENGINE_SIZE` (28672) bytes of statically allocated storage.

### Emulation

`mps2/an386` (Cortex-M4F, QEMU) can run the same program, because `thumbv7em-none-eabihf` code runs on an M4 with a single-precision FPU:

```sh
west build -b mps2/an386 -d target/zephyr/imx95_m7_engine_an386 tests/board/imx95_m7_engine -t run
```

That is emulation of a different core, not the i.MX95. QEMU comes with the Zephyr SDK host tools (`setup.sh -h`). `mps2/an385` (Cortex-M3) cannot run thumbv7em code. `mps2/an500` (Cortex-M7) declares no FPU and is not a QEMU target in upstream Zephyr.

## Expected output

The lines below come from compiling `src/main.c` for the host against stand-in Zephyr headers (`printk` as `printf`) and the hosted build of the same library (2026-11-28). The `mps2/an386` emulation run printed the same lines (see "Status"). The banner names the board target on Zephyr. The plan lines do not depend on the target.

```
hwlayer-manager composition engine on imx95_evk/mimx9596/m7
capabilities: 1 output 1280x800, 1 primary framebuffer plane (RGB565/RGB888/ARGB8888, linear, opaque, no scaling, full output only)
scene: XRGB8888 primary (1 layer(s))
  not planned: CE_ERR_NO_PLANE (-15), layer 0
    reasons 0x2: format
  -> as expected
scene: primary only (1 layer(s))
  plan: submission 1, 1 assignment(s) for 1 layer(s)
    layer 0 (buffer 4) -> plane 0 (index 0) zpos 0 src 0,0 1280x800 dst 0,0 1280x800
  event: presented submission 1 buffer 0
  -> as expected
scene: primary + overlay (2 layer(s))
  not planned: CE_ERR_NO_PLANE (-15), layer 1
    reasons 0x400: in-use
  -> as expected
scene: scaled window (1 layer(s))
  not planned: CE_ERR_NO_PLANE (-15), layer 0
    reasons 0x84: scaling full-output
  -> as expected
scene: primary again (1 layer(s))
  plan: submission 2, 1 assignment(s) for 1 layer(s)
    layer 0 (buffer 4) -> plane 0 (index 0) zpos 0 src 0,0 1280x800 dst 0,0 1280x800
  event: presented submission 2 buffer 0
  -> as expected
checks 2, commits 2
RESULT: PASS
```

What the scenes show:

1. An XRGB8888 layer is refused: the plane lists no XRGB8888 (`format`).
2. A full-screen ARGB8888 layer gets the only plane.
3. Primary plus one overlay window: the overlay finds the only plane taken (`in-use`). With the stock driver, a second layer has to be composed in software before the engine sees the frame. That is the M2 overlay gap.
4. A window scaled from 640x360 to 1280x720 is refused (`scaling`, and `full-output` because it does not cover the panel).
5. The primary again: still plannable. There is no `released` event because the same buffer stays on screen.

Zephyr's boot banner (`*** Booting Zephyr OS ... ***`) comes before these lines.

## Status

Historical record, as of 2026-11-28, on an earlier Zephyr `main` checkout (Zephyr 4.5.99), not on v4.5.0. For the current build state see "Host build 2026-12-15" below:

- Done (2026-11-28, Zephyr main 4.5.99): the one-step `west build -p always -b imx95_evk/mimx9596/m7` above, with the Zephyr checkout and SDK then in use. CMake ran cargo and linked the library with no warnings. `zephyr.elf`: 64864 B text, 888 B data, 48537 B bss. In the linker's region map, FLASH used 65756 B of 256 KiB and RAM 49424 B of 256 KiB.
- Done: `west build -p always -b mps2/an386` of the same application. It links too: 56080 B text, 180 B data, 50330 B bss.
- Done: `src/main.c` compiled without warnings for the host (gcc, `-Wall -Wextra`) and ran with the output above, against the hosted library.
- Done (emulation, not hardware): `west build -b mps2/an386 ... -t run` under the SDK's QEMU (Cortex-M4F). After the Zephyr boot banner it printed exactly the lines above, with `mps2/an386` in the banner, and ended with `RESULT: PASS`. QEMU keeps running after `main` returns: leave it with `Ctrl+a x`, or wrap the command in `timeout`.
- Not done: any run on hardware.

## Host build 2026-12-15 (Zephyr v4.5.0, host build, not run on any board)

Date 2026-12-15. A host build only: nothing was loaded or run on any board, and no emulation was run (QEMU is not installed in this image; `west build -t run` stops with `QEMU-NOTFOUND`).

- Zephyr: `/opt/zephyrproject/zephyr`, `git describe --long` = `v4.5.0-0-g41d10b59730` (VERSION 4.5.0). Zephyr SDK 1.0.1 (`/opt/zephyr-sdk-1.0.1`), west `/opt/zephyr-venv/bin/west`.
- Rust: rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1 (3acc79c0c 2026-11-05), target `thumbv7em-none-eabihf`.
- No source change was needed. No `boards/verdin_imx95_mimx9596_m7.*` was added: the program links without it. Without that file the Verdin build has `CONFIG_OPENAMP_RSC_TABLE` unset, so it is console only (no rpmsg log path), unlike the EVK build.
- Build directories under `target/hb-engine/` (git-ignored). Each build ran from `/opt/zephyrproject` with `ZEPHYR_BASE=/opt/zephyrproject/zephyr` and `ZEPHYR_SDK_INSTALL_DIR=/opt/zephyr-sdk-1.0.1`; `<repo>` is the repository root. No compiler warnings in any of the four logs.

| Build | Result | FLASH | RAM |
| --- | --- | --- | --- |
| one step, `verdin_imx95/mimx9596/m7` | exit 0 | 78360 B (29.89% of 256 KB) | 57616 B (21.98% of 256 KB) |
| two steps, `verdin_imx95/mimx9596/m7` | exit 0 | 78360 B | 57616 B |
| one step, `imx95_evk/mimx9596/m7` | exit 0 | 86264 B (32.91%) | 59268 B (22.61%) |
| one step, `mps2/an386` | exit 0 | 69424 B (1.66% of 4 MB) | 58696 B (1.40% of 4 MB) |

Verdin, one step (CMake runs cargo and links `libcomposition_engine.a`, 8835368 B):

```sh
cd /opt/zephyrproject
west build -p always -b verdin_imx95/mimx9596/m7 -d <repo>/target/hb-engine/verdin <repo>/tests/board/imx95_m7_engine -- \
  -DBOARD_ROOT=<repo>/tests/board -DZEPHYR_SDK_INSTALL_DIR=$ZEPHYR_SDK_INSTALL_DIR
```

Verdin, two steps (the check built first, finished, then its `.a` passed in; the image is the same size):

```sh
cargo build --locked -p composition-ffi-staticlib --no-default-features --features panic-handler --target thumbv7em-none-eabihf --release
west build -p always -b verdin_imx95/mimx9596/m7 -d <repo>/target/hb-engine/verdin2 <repo>/tests/board/imx95_m7_engine -- \
  -DBOARD_ROOT=<repo>/tests/board -DZEPHYR_SDK_INSTALL_DIR=$ZEPHYR_SDK_INSTALL_DIR \
  -DCOMPOSITION_ENGINE_LIB=<repo>/target/thumbv7em-none-eabihf/release/libcomposition_engine.a
```

EVK and an386 (no BOARD_ROOT):

```sh
west build -p always -b imx95_evk/mimx9596/m7 -d <repo>/target/hb-engine/evk <repo>/tests/board/imx95_m7_engine
west build -p always -b mps2/an386 -d <repo>/target/hb-engine/an386 <repo>/tests/board/imx95_m7_engine
```

The older records above (2026-11-28, Zephyr main 4.5.99) stay as they were. The expected console output was not re-observed.
