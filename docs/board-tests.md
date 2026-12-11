# Writing and running a board-test Zephyr app

How to add a board test to this repository and how to run it on a board
without breaking the board for the next person. Board verification here is a
Zephyr application (or a small program) kept in the repository, as
[`CONTRIBUTING.md`](../CONTRIBUTING.md) requires. Nothing in this page is a
hardware result; results are reported as described under "Reporting a result".

## Where an app lives and what it contains

An app is a directory `tests/board/<name>/` (or `tests/zephyr/<name>/` for
apps that run in QEMU or `native_sim`). `scripts/check-zephyr-apps.sh` lints
every directory below those two parents:

```sh
sh scripts/check-zephyr-apps.sh
```

It prints `ok <dir>` or `fail <dir>: <reason>` per app and exits 1 on any
failure. Each app needs:

- `CMakeLists.txt`
- `prj.conf`
- `src/` with at least one `.c`, `.cpp`, `.cc`, `.S` or `.rs` file
- `README.md` that contains a `west build` command

The script also fails an app whose files contain an IPv4 address, a serial
device path or the word "password". Keep those out of sources, devicetree
overlays and the README. Optional pieces such as `Kconfig`, `boards/` overlays
and extra `.conf` files are not checked.

The README of an app should say, in this order: what the app proves, what
board it is meant for, the exact `west build` command, how to run it, and the
status. Until the app has been run on the board the status says "not run on
hardware" and every timing or scanout claim says "not measured". Use the
evidence tags `observed` / `read from source` / `inferred` with a date such as 2026-11-28, as in
the other hardware docs.

An app at HEAD that shows the layout: `tests/board/imx95_m7_scanout/`
(upstream Zephyr only; a `Kconfig` option guards the part that touches the
DPU; host builds only so far).

If an app can damage state it does not own (it programs a display controller
that Linux may own, for example), make that opt-in through a Kconfig option
that defaults to off, and say in the README when it is safe to turn on.

## i.MX95 M7 apps and the out-of-tree board at HEAD

Status as the READMEs record it (2026-11-28): none of these has been run on
a board. Each purpose line is taken from the app's README.

| Directory | Purpose | Run status per README |
| --- | --- | --- |
| [`tests/board/imx95_m7/`](../tests/board/imx95_m7/README.md) | Hello and optional read-only DPU register probe; first M2 (WP3) board program, meant to be started by Linux remoteproc. | host build only |
| [`tests/board/imx95_m7_engine/`](../tests/board/imx95_m7_engine/README.md) | Links the engine's C ABI static library and prints the plan for five fixed scenes against a backend that describes the stock Zephyr DPU driver; no display access. | host build, plus a QEMU run on `mps2/an386` (emulation of another core, not hardware) |
| [`tests/board/imx95_m7_scanout/`](../tests/board/imx95_m7_scanout/README.md) | Framebuffer scanout through Zephyr's generic display API with per-frame `display_write` timing; the DPU is untouched unless a Kconfig option (default off) is set. | host build only; scanout and timing not measured |
| [`tests/board/imx95_m7_scmi_probe/`](../tests/board/imx95_m7_scmi_probe/README.md) | Read-only SCMI queries of the clocks and power domains of the display pipeline; reads no display register. | host build only |

The out-of-tree board
[`tests/board/boards/toradex/verdin_imx95/`](../tests/board/boards/toradex/verdin_imx95/)
(target `verdin_imx95/mimx9596/m7`, Cortex-M7 from TCM) is described in
[`tests/board/boards/README.md`](../tests/board/boards/README.md). That
README records a host build only; the board has not been loaded on a Verdin
iMX95. The apps above build for `imx95_evk/mimx9596/m7`, except
`imx95_m7_scanout`, whose README builds `imx95_evk/mimx9596/m7/ddr`.

## Environment names

Builds use three environment variables. This repository never records their
values; set them in your shell.

| Variable | Meaning |
| --- | --- |
| `ZEPHYR_WORKSPACE` | A west workspace (`<ws>/zephyr`, `<ws>/modules/...`). Upstream Zephyr only. |
| `ZEPHYR_SDK_INSTALL_DIR` | A Zephyr SDK with the `arm-zephyr-eabi` toolchain. |
| `YAKOGL_DIR` | A checkout of yakogl's `main` (public, <https://github.com/signal-slot/yakogl>), for the AM62P apps only. Its `driver/` directory is the Zephyr module that holds the Verdin AM62P board and the AM62P54 SoC. |

`scripts/prepare-zephyr.sh` builds the first two at a pinned Zephyr tag and
prints the export lines; [`zephyr-workspace.md`](zephyr-workspace.md)
describes what it fetches and how to build an app from the workspace. The
i.MX95 apps use upstream Zephyr only and need no `YAKOGL_DIR`.

`YAKOGL_DIR` matters only for AM62P apps. Their R5F board target
(`verdin_am62p/am62p54/mcu_r5f0_0`), its device tree and the R5F SoC boot
code are in this repository, under the board root `tests/board`
([`tests/board/boards/README.md`](../tests/board/boards/README.md)); they
extend yakogl's Verdin AM62P board and AM62P54 SoC, and the display path uses
yakogl's bindings and drivers. Clone yakogl outside this repository and pass
`$YAKOGL_DIR/driver` in `-DZEPHYR_EXTRA_MODULES`, with `-DBOARD_ROOT`,
`-DSOC_ROOT` and `-DDTS_ROOT` set to `<repo>/tests/board`; each app's README
has the command. No other repository is needed. The AM62P apps are not part
of any CI.

A build looks like this (use the README of the app for the real board name and
options):

```sh
cd "$ZEPHYR_WORKSPACE"
west build -p -b <board> <repo>/tests/board/<name> -d <build dir outside the repo and outside /tmp>
```

Keep build directories out of the repository and out of `/tmp`, which is
memory on some machines.

## Linking the engine

An app that exercises the engine links the C ABI static library, not Rust
sources. The library is the one CI already builds for the bare-metal target
(see [`ci.md`](ci.md)):

```sh
cargo build --locked -p composition-ffi-staticlib \
  --no-default-features --features panic-handler \
  --target thumbv7em-none-eabihf --release
```

- Output: `target/thumbv7em-none-eabihf/release/libcomposition_engine.a`
  (the name is set in `crates/composition-ffi-staticlib/Cargo.toml`).
- Header: `include/composition_engine.h`, which moves in the same commit as
  `crates/composition-ffi/src/lib.rs`.
- `--no-default-features` drops `std`, so the library is `no_std`. The
  `panic-handler` feature supplies a panic handler that halts; use it when the
  final program contains no other Rust code. Without it the program must
  provide its own panic handler.
- `thumbv7em-none-eabihf` is the Cortex-M4/M7 hard-float target, which fits
  the i.MX95 M7. It needs `rustup target add thumbv7em-none-eabihf`. Other
  cores need other targets and are not covered by CI.

The app's `CMakeLists.txt` adds the include directory and links the `.a`
(for example as an imported static library). Pass the library path in with a
CMake variable or environment variable instead of writing an absolute path
into the file. At HEAD no app in `tests/board/` links the library; add the
exact CMake lines to the README of the first one that does.

## Board rules

The full rules for the i.MX95 board are in
[`imx95-board.md`](imx95-board.md); read it before you touch that board, and
do not edit it as part of an app change. In short, and for every board:

- Write only under `/tmp` on the board. Do not modify the root filesystem.
- Install no packages.
- Do not change the U-Boot environment (no `fw_setenv`, no `saveenv`).
- Never write the eMMC boot areas (`mmcblk0boot0`, `mmcblk0boot1`).
- If you stop Weston to take the display, restore it before you leave and
  confirm it is active again. If you cannot restore it, say so in the report.
  Do not stop Weston for a test that does not need the display.
- If a test boots a board into anything other than its normal boot chain, put
  the board back on that chain and confirm over ssh before you finish.
- Keep leases short: take the board, run, restore, release. Build on the host
  first and do not hold the board while you edit; other runs may need it.
- Files, commits and reports contain no board addresses, host names, users,
  serial numbers, UART or device paths, or credentials. Write `<board>` or the
  resource name. `scripts/check-no-board-secrets.sh` scans for them, and
  `scripts/check-zephyr-apps.sh` checks a subset inside the app directories.

## Reporting a result

Open an issue from the template `.github/ISSUE_TEMPLATE/board-result.md`
(label `board-result`). Fill in:

- board, carrier, image and kernel version, and the **date of the measurement**
  (YYYY-MM-DD);
- the repository commit and the path of the test under `tests/board` or
  `tools`;
- the exact command with board addresses and paths removed, and the verdict
  lines copied verbatim;
- the tag, with its date (for example 2026-11-28): `observed`, `read from source` or `inferred`. Anything not measured
  is written "not measured";
- what was changed on the board and how it was restored and confirmed.

A superseded result is not edited: add a new dated result.

## What does not count as a hardware result

Host unit tests, CI runs, `native_sim` or QEMU runs, vkms runs, and a Zephyr
image that only builds are **never** hardware results. They show that code
compiles or that logic holds against a fake. Label them as such ("host test",
"QEMU, not hardware") and do not use them to meet a milestone that names a
board. A result from one SoC also says nothing about another: do not claim
parity from a different board.

## Checklist before opening the PR

1. `sh scripts/check-zephyr-apps.sh` reports `ok` for your app.
2. `sh scripts/check-doc-links.sh` and `sh scripts/check-no-board-secrets.sh`
   pass.
3. The app's README has the `west build` command and an honest status.
4. The PR goes to `main` and passes the CI in [`ci.md`](ci.md), as
   [`CONTRIBUTING.md`](../CONTRIBUTING.md) describes.
