# Host-built size of the ten i.MX95 M7 programs on Zephyr v4.5.0 vs the M7 memory map

**Nothing in this file ran on any board.** Every number is the output of a
cross-build on a development host (a "host build"); no Verdin iMX95, no EVK and
no other hardware was used, and the images were not loaded, booted or run. The
numbers say how big each image is, not that it works. No timing or hardware
claim is made.

Tags: **observed (host build, 2026-12-15)** = produced by the build commands
below on 2026-12-15; **read from source** = taken from a file named in the row.

## 1. What was built

| Item | Value | Tag |
|---|---|---|
| Repository | `signal-slot/hwlayer-manager`, integration tip at commit `8121790b` | observed (host build, 2026-12-15) |
| Zephyr | `git -C /opt/zephyrproject/zephyr describe --tags` = `v4.5.0` | observed (host build, 2026-12-15) |
| Zephyr commit | `git -C /opt/zephyrproject/zephyr rev-parse HEAD` = `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` | observed (host build, 2026-12-15) |
| Zephyr SDK | 1.0.1 (`/opt/zephyr-sdk-1.0.1`, `arm-zephyr-eabi`) | observed (host build, 2026-12-15) |
| west | `/opt/zephyr-venv/bin/west` | observed (host build, 2026-12-15) |
| Rust (engine, scene) | `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1`, target `thumbv7em-none-eabihf` installed | observed (host build, 2026-12-15) |
| Board | `verdin_imx95/mimx9596/m7`, out of tree from `tests/board/boards/toradex/verdin_imx95` (`-DBOARD_ROOT=<repo>/tests/board`) | observed (host build, 2026-12-15) |
| yakogl | not needed: none of the ten apps references it (grep of the apps' `CMakeLists.txt` and READMEs; scene's README says it is not used) | observed (host build, 2026-12-15) |

Command, per program `<P>` with name `<name>` (build directories under
`$TMPDIR`, outside `/tmp` and outside the tracked tree):

```
cd /opt/zephyrproject
ZEPHYR_SDK_INSTALL_DIR=/opt/zephyr-sdk-1.0.1 /opt/zephyr-venv/bin/west build -p always \
  -b verdin_imx95/mimx9596/m7 -d $TMPDIR/build-<name> <repo>/<P> -- -DBOARD_ROOT=<repo>/tests/board
```

For `zephyr-drivers/imx95_ldb/samples/probe` the extra argument
`-DZEPHYR_EXTRA_MODULES=<repo>/zephyr-drivers/imx95_ldb` was added. For engine
and scene, CMake itself runs `cargo build --locked -p composition-ffi-staticlib
--no-default-features --features panic-handler --target thumbv7em-none-eabihf
--release` (as their READMEs say), so no separate crate build was run. Sizes
come from `arm-zephyr-eabi-size zephyr/zephyr.elf` of the SDK.

## 2. Result per program (all observed (host build, 2026-12-15))

All ten builds exited 0 (`west build` rc=0). Linker region map: the board
defines `FLASH` (the ITCM window), `RAM` (the DTCM window), `ITCM` and
`IDT_LIST`; each region is 256 KB, except `IDT_LIST` 32 KB. `ITCM` and
`IDT_LIST` used 0 B in every build.

| Program | Build | FLASH used (of 256 KB) | RAM used (of 256 KB) | size text | data | bss | dec |
|---|---|---|---|---|---|---|---|
| `tests/board/imx95_m7` | ok | 26,640 B (10.16 %) | 9,340 B (3.56 %) | 25,728 | 912 | 8,430 | 35,070 |
| `tests/board/imx95_m7_scanout` | ok | 23,396 B (8.92 %) | 5,160 B (1.97 %) | 22,504 | 892 | 4,269 | 27,665 |
| `tests/board/imx95_m7_dpu_probe` | ok | 30,704 B (11.71 %) | 6,160 B (2.35 %) | 29,836 | 868 | 5,293 | 35,997 |
| `tests/board/imx95_m7_engine` (Rust staticlib) | ok | 78,360 B (29.89 %) | 57,616 B (21.98 %) | 77,468 | 892 | 56,726 | 135,086 |
| `tests/board/imx95_m7_latch` | ok | 23,464 B (8.95 %) | 5,160 B (1.97 %) | 22,572 | 892 | 4,269 | 27,733 |
| `tests/board/imx95_m7_overlay` | ok | 23,392 B (8.92 %) | 5,160 B (1.97 %) | 22,500 | 892 | 4,269 | 27,661 |
| `tests/board/imx95_m7_scene` (Rust staticlib) | ok | 88,172 B (33.63 %) | 51,528 B (19.66 %) | 87,280 | 892 | 50,641 | 138,813 |
| `tests/board/imx95_m7_rpmsg_echo` | ok | 30,880 B (11.78 %) | 8,644 B (3.30 %) | 29,812 | 1,068 | 7,669 | 38,549 |
| `tests/board/imx95_m7_scmi_probe` | ok | 25,980 B (9.91 %) | 8,248 B (3.15 %) | 25,088 | 892 | 7,361 | 33,341 |
| `zephyr-drivers/imx95_ldb/samples/probe` | ok | 27,592 B (10.53 %) | 5,224 B (1.99 %) | 26,696 | 896 | 4,329 | 31,921 |

No program failed, so no error is recorded. The only CMake message seen was a
warning in the scanout build ("No SOURCES given to Zephyr library:
drivers__display", from Zephyr's top-level `CMakeLists.txt`); the build
completed.

## 3. Against the M7 memory map

Regions in [`imx95-m7-memory-map.md`](imx95-m7-memory-map.md) (lines 72-73, 77,
98): ITCM `0x00000000`, 256 KiB; DTCM `0x20000000`, 256 KiB (read from source:
Zephyr `nxp_imx95_m7.dtsi`). The Verdin board definition sets
`zephyr,flash = &itcm` and `zephyr,sram = &dtcm` (read from source:
`tests/board/boards/toradex/verdin_imx95/verdin_imx95_mimx9596_m7.dts`), which
is why the linker's FLASH is 256 KB at the ITCM window and RAM is 256 KB at the
DTCM window. The map also lists the DDR window from `0x80000000` (the
`m7_reserved` 16 MiB region on the Verdin DT, lines 121-123; read from source).

| Region (memory map) | Size (read from source) | Smallest use | Largest use | Fits? |
|---|---|---|---|---|
| ITCM = linker FLASH | 256 KiB | 23,392 B (`overlay`) | 88,172 B (`scene`, 33.63 %) | yes, for all ten (observed, host build, 2026-12-15) |
| DTCM = linker RAM | 256 KiB | 5,160 B (`scanout`, `latch`, `overlay`) | 57,616 B (`engine`, 21.98 %) | yes, for all ten (observed, host build, 2026-12-15) |
| DDR (`0x80000000`) | 16 MiB `m7_reserved` | 0 B: no program links into DDR | | n/a (observed, host build, 2026-12-15: board links only FLASH/RAM) |

Free space of the largest program (scene): 256 KiB - 88,172 B = 173,972 B of
ITCM and 256 KiB - 51,528 B = 210,616 B of DTCM (arithmetic on observed
figures). These are link-time figures only: stack and heap use at run time,
and whether the Linux remoteproc loader places the images, were not examined
(the map's lines 91 and 142 describe the loader; read from source).

Scanout, latch, overlay and scene work on display memory, but this table covers
only what the linker placed: no framebuffer in these images is counted unless
it is in `.bss`/`.noinit` (included in RAM above). The map (lines 83, 201-202,
read from source) says a 1280x800 frame does not fit a TCM; this build does not
settle where those apps' buffers live.

## 4. Comparison with `imx95-m7-engine-app-size.md` (2026-11-29)

[`imx95-m7-engine-app-size.md`](imx95-m7-engine-app-size.md) recorded for the
engine on board `imx95_evk/mimx9596/m7`: FLASH 82,332 B, RAM 59,268 B,
`size` text 81,260 / data 1,068 / bss 58,290 (that document's own
observed 2026-11-29 figures, Rust 1.99.0).

| | 2026-11-29 (that doc) | 2026-12-15 (this doc) | Difference |
|---|---|---|---|
| Board | `imx95_evk/mimx9596/m7` (EVK) | `verdin_imx95/mimx9596/m7` (out of tree) | different board |
| FLASH used | 82,332 B | 78,360 B | -3,972 B |
| RAM used | 59,268 B | 57,616 B | -1,652 B |
| text / data / bss | 81,260 / 1,068 / 58,290 | 77,468 / 892 / 56,726 | -3,792 / -176 / -1,564 |
| rustc | 1.99.0 | 1.100.1 | different compiler |

Differences to keep in mind:

- The board differs. The Verdin definition drops the EVK carrier peripherals
  (see its `.dts` header; read from source), which plausibly explains the
  smaller image (inferred, not isolated by a build that changes only one
  factor). The Rust compiler also differs (1.99.0 vs 1.100.1) and may account
  for part of the change.
- The task description of this plan says the 2026-11-28..30 builds used a
  Zephyr main commit (`e53873cbd0ef`, VERSION 4.5.99), as recorded in
  `tests/board/boards/README.md` and `tests/board/imx95_m7/README.md`. The
  engine-size document itself, however, records Zephyr tag `v4.5.0` (commit
  `41d10b59...`, the same commit as today's workspace) for its 2026-11-29
  figures, with the EVK board. So for that document the Zephyr version is the
  same as now and the board is what differs; the app READMEs' main-commit
  records are not contradicted by this file but it does not re-verify them.

## 5. Not covered

No board run, no `imx95-m7-elf-check.sh` run, no run-time stack/heap or timing
measurement, and no change to any app, board definition, script or other
document. Build directories were under `$TMPDIR` and are not kept.
