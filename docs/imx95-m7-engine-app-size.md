# Host-built size of the `imx95_m7_engine` Zephyr app vs the i.MX95 M7 memory map

Status: **host measurement, 2026-11-29. Not measured on the board.** Nothing in
this file ran on a Verdin iMX95 or any other hardware; it is the output of a
cross-build on a development host. It says how big the image is, not that it
loads or runs on the M7.

It completes [`imx95-m7-engine-size.md`](imx95-m7-engine-size.md), which
measured the engine crates alone and noted that the Zephyr app
`tests/board/imx95_m7_engine/` was not measured. Tags below: **observed**
(measured here, dated), **read from source**, **inferred**.

## 1. What was built

| Item | Value | Tag |
|---|---|---|
| Date | 2026-11-29 | observed |
| App | `tests/board/imx95_m7_engine` at repository commit `0c8a8bf` (unchanged) | observed 2026-11-29 |
| Board target | `imx95_evk/mimx9596/m7` (the first `west build -b` of the app's README) | observed 2026-11-29 |
| Zephyr | tag `v4.5.0`; the workspace's `zephyr` checkout is commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`, the commit the tag `v4.5.0` points to (read from the checkout's `packed-refs`) | observed 2026-11-29 |
| Zephyr SDK | 1.0.1, `arm-zephyr-eabi` GNU toolchain, `ZEPHYR_TOOLCHAIN_VARIANT=zephyr` | observed 2026-11-29 |
| west | from a Python venv in the dependency cache (not re-pinned here) | observed 2026-11-29 |
| Rust | `rustc 1.99.0 (b940084d7 2026-09-28)`, `cargo 1.99.0 (5f94df478 2026-08-27)`, target `thumbv7em-none-eabihf`; CMake runs `cargo build -p composition-ffi-staticlib --release` and links `libcomposition_engine.a` | observed 2026-11-29 |
| Modules present | `hal_nxp`, `cmsis`, `cmsis_6`, `open-amp`, `libmetal` from the same workspace | observed 2026-11-29 |

The workspace and SDK were reused from the project's dependency cache, which
was prepared earlier the way [`zephyr-workspace.md`](zephyr-workspace.md) and
`scripts/prepare-zephyr.sh` document; this item did not re-run the script.
Local paths are written as `<ZEPHYR_WORKSPACE>` and `<ZEPHYR_SDK>`.

Command (run from the repository root, with `ZEPHYR_BASE=<ZEPHYR_WORKSPACE>/zephyr`,
`ZEPHYR_SDK_INSTALL_DIR=<ZEPHYR_SDK>` and `ZEPHYR_TOOLCHAIN_VARIANT=zephyr`
exported, and `west` from the workspace venv):

```
west build -p always -b imx95_evk/mimx9596/m7 -d target/zephyr/imx95_m7_engine tests/board/imx95_m7_engine
```

Result: success, 218 build steps, no error. No app source, script or CMake file
was changed.

## 2. Link-time memory regions (observed, 2026-11-29)

As printed by the linker at the end of the build:

```
Memory region         Used Size  Region Size  %age Used
           FLASH:       82332 B       256 KB     31.41%
             RAM:       59268 B       256 KB     22.61%
            ITCM:           0 B       256 KB      0.00%
        IDT_LIST:           0 B        32 KB      0.00%
```

Build configuration read from `zephyr/.config` of the build directory:
`CONFIG_XIP=y`, `CONFIG_FLASH_BASE_ADDRESS=0x0`, `CONFIG_FLASH_SIZE=256`,
`CONFIG_SRAM_BASE_ADDRESS=0x20000000`, `CONFIG_SRAM_SIZE=256` (observed).

## 3. `arm-zephyr-eabi-size` (observed, 2026-11-29)

`arm-zephyr-eabi-size zephyr/zephyr.elf`:

```
   text	   data	    bss	    dec	    hex	filename
  81260	   1068	  58290	 140618	  2254a	zephyr/zephyr.elf
```

`arm-zephyr-eabi-size -A zephyr/zephyr.elf`, loadable sections only (the
`.debug_*` sections, about 1.46 MB in total, are not loaded):

| Section | Size (B) | Address |
|---|---|---|
| `rom_start` | 1064 | 0x0 |
| `text` | 59452 | 0x428 |
| `.ARM.exidx` | 8 | 60516 |
| `initlevel` | 120 | 60524 |
| `device_area` | 224 | 60644 |
| `sw_isr_table` | 2000 | 60868 |
| `device_api_area` | 144 | 62868 |
| `intc_table_area` | 160 | 63012 |
| `tbss` | 4 | 63172 |
| `rodata` | 18088 | 63176 |
| `datas` | 784 | 0x20000000 |
| `scmi_protocol_area` | 140 | 0x20000310 |
| `device_states` | 16 | 0x2000039c |
| `k_heap_area` | 20 | 0x200003ac |
| `k_sem_area` | 16 | 0x200003c0 |
| `bss` | 38450 | 0x200003d0 |
| `noinit` | 19836 | 0x20009a08 |
| `.last_section` | 4 | 82240 |
| `.resource_table` | 88 | 82244 |

Reading (inferred from the XIP layout): FLASH (the ITCM window, 82332 B) is
`rom_start` through `.resource_table` plus the load image of the initialised
data; RAM (the DTCM window, 59268 B) is `datas`, `bss` and `noinit`. The
88-byte `.resource_table` is part of the loaded image.

## 4. Share of the engine library (observed, 2026-11-29)

The static library `libcomposition_engine.a` is 8,577,690 B on disk, but that
is an archive with symbols and unused code; the link keeps only what the app
reaches. The share that survives is read from the linker map
(`zephyr/zephyr.map`) by summing input sections whose object comes from that
archive:

| Part | Engine library | Share of that region |
|---|---|---|
| Code (`.text*`) | 29,816 B | of the 59,452 B `text` section: 50.2 % |
| Read-only data (`.rodata*`) | 12,697 B | of the 18,088 B `rodata` section: 70.2 % |
| Data, bss, noinit | 0 B | none of the RAM comes from the library |
| Code plus read-only data | 42,513 B | of the 82,332 B FLASH figure: about 51.6 % |

The engine therefore costs about 42.5 KB of the 256 KB ITCM window and no
DTCM at link time. Its run-time stack and heap use were not measured (the
engine has no dependencies and, per
[`imx95-m7-engine-size.md`](imx95-m7-engine-size.md), the crates' own data is
small; this file does not repeat that measurement). The rest of the RAM
(`bss` 38,450 B and `noinit` 19,836 B) belongs to Zephyr, its drivers (SCMI,
`open-amp`, `libmetal`, UART) and the app's buffers.

## 5. Against the M7 memory map

Compared with [`imx95-m7-memory-map.md`](imx95-m7-memory-map.md); the line
numbers are those of the file at commit `0c8a8bf`.

| Region | Size in the map | Image use (2026-11-29) | Map reference | Tag |
|---|---|---|---|---|
| ITCM (M7 `0x0`), the board's `zephyr,flash` | 256 KiB | 82,332 B, 31.4 % | lines 72 and 77 (`itcm@0`, 256 KiB; board `zephyr,flash = &itcm`) | observed use; size read from source |
| DTCM (M7 `0x20000000`), the board's `zephyr,sram` | 256 KiB | 59,268 B, 22.6 % | lines 73 and 77 (`dtcm@20000000`, 256 KiB) and the table at line 201 | observed use; size read from source |
| DDR, `m7_reserved` window (`0x80000000`, 16 MiB) | 16 MiB | 0 B: this target links nothing into DDR | section 2 and the Verdin DT region table that follows it; the `m7/ddr` window of 42 MiB is line 78 | observed (nothing in DDR); sizes read from source |

Free space on this target: 256 KiB − 82,332 B = 179,812 B of ITCM and
256 KiB − 59,268 B = 202,876 B of DTCM, so the engine app alone fits in the
TCMs with room to spare. Two limits remain outside this measurement:

- This image contains no framebuffer. The 1280x800 frames of the board's panel
  do not fit in either TCM (the map's own table at lines 201-202 says "no");
  scanout memory is a DDR question and is not addressed by this build.
- The map (lines 91, 142) says the Linux remoteproc loader only places ELF
  segments in the TCM windows and the named DDR regions, so a TCM-only image
  like this one is the case the loader can place. Whether the Verdin iMX95
  actually starts it was not tested here.

Caveat: the item `memmap-fix2` may still correct the memory-map document
(its resource-table size claims). The 88 B `.resource_table` measured here is
the number to compare against once that fix lands. The TCM and DDR sizes used
above are the devicetree and linker-region sizes, which that item does not
change.

## 6. What this is not

- Not a board result: no load, no boot, no console output, no timing.
- Not the Verdin target: the board is the upstream EVK M7 target. The
  out-of-tree Verdin board uses a different build and is not measured here.
- Not a speed or latency claim; sizes only, from one build with Rust 1.99.0
  and the SDK GNU toolchain named above, and they change with either.
