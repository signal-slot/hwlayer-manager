# i.MX95 M7 ELF check on Zephyr v4.5.0 host builds (2026-12-15)

**Nothing ran on any board.** Every ELF below is a host build; the Verdin iMX95 was not used, nothing was loaded through remoteproc, and no emulation was run. Tags: **observed (host build)** = produced by a command run on 2026-12-15 on the build machine; **read from source** = read from a file in the repository or Zephyr tree; **inferred** = a conclusion drawn from those, not a board result.

## Zephyr and tools (observed 2026-12-15, host build)

- `git -C /opt/zephyrproject/zephyr describe --tags` = `v4.5.0`
- `git -C /opt/zephyrproject/zephyr rev-parse HEAD` = `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`
- Zephyr SDK 1.0.1 (`/opt/zephyr-sdk-1.0.1`), west `/opt/zephyr-venv/bin/west`, readelf `GNU readelf (Zephyr SDK 1.0.1) 2.43.1`.

## Commands (observed 2026-12-15, host build)

Build directories were under `$TMPDIR`, not `/tmp` and not the tree. `<repo>` is the repository root.

```sh
cd /opt/zephyrproject
export ZEPHYR_SDK_INSTALL_DIR=/opt/zephyr-sdk-1.0.1
for a in imx95_m7 imx95_m7_scanout imx95_m7_engine; do
  /opt/zephyr-venv/bin/west build -p always -b verdin_imx95/mimx9596/m7 -d $TMPDIR/build-$a \
    <repo>/tests/board/$a -- -DBOARD_ROOT=<repo>/tests/board
done
```

All three builds exited 0. The engine's Rust staticlib was built by CMake (one-step build in `tests/board/imx95_m7_engine/README.md`), not by hand.

```sh
P=/opt/zephyr-sdk-1.0.1/gnu/arm-zephyr-eabi/bin/arm-zephyr-eabi
READELF=$P-readelf sh scripts/imx95-m7-elf-check.sh $TMPDIR/build-<app>/zephyr/zephyr.elf
$P-readelf -hlW <elf>; $P-readelf -SW <elf>; $P-nm <elf>; $P-objdump -s -j rom_start <elf>
```

## Script verdicts (observed 2026-12-15, host build)

| ELF | Verdict line | Exit |
| --- | --- | --- |
| `imx95_m7` | `M7ELF: fail no .resource_table section (imx_rproc needs it)` | 1 |
| `imx95_m7_scanout` | `M7ELF: fail no .resource_table section (imx_rproc needs it)` | 1 |
| `imx95_m7_engine` | `M7ELF: fail no .resource_table section (imx_rproc needs it)` | 1 |

The script reports only the first failure, so it did not get to the PT_LOAD range or entry-point checks. Checked by hand against `scripts/testdata/imx95-m7-elf-check/ranges.txt` (read from source), the PT_LOAD segments below would also have passed the range check for all three (see the segment tables): all are in ITCM `0x0-0x40000` or DTCM `0x20000000-0x20040000`. (inferred: this is my reading, the script did not print it.)

## Vector table, entry, header facts (observed 2026-12-15, host build)

All three: ELF32, Machine ARM, type EXEC, `.ARM.attributes` v5 EABI, no `.resource_table`, no `.interrupts` section, no PT_NOTE.

| ELF | Section holding `_vector_table` | `_vector_table` | Entry point | `z_arm_reset` / `__start` | Word 0 (initial SP) | Word 1 (reset vector) | ABI |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `imx95_m7` | `rom_start` (0x0, size 0x428) | `0x00000000` | `0xcb9` | `0xcb8` | `0x20002040` | `0xcb9` | soft-float |
| `imx95_m7_scanout` | `rom_start` | `0x00000000` | `0xb91` | `0xb90` | `0x20001428` | `0xb91` | soft-float |
| `imx95_m7_engine` | `rom_start` | `0x00000000` | `0x120d` | `0x120c` | `0x2000e110` | `0x120d` | hard-float |

The entry point equals the reset vector (Thumb bit set) in each ELF.

## PT_LOAD segments (observed 2026-12-15, host build)

`imx95_m7`:

| Offset | VirtAddr | PhysAddr | FileSiz | MemSiz | Flg |
| --- | --- | --- | --- | --- | --- |
| 0x0000f4 | 0x00000000 | 0x00000000 | 0x06480 | 0x06480 | RWE |
| 0x006578 | 0x20000000 | 0x00006480 | 0x0038c | 0x0038c | RW |
| 0x006904 | 0x0000680c | 0x0000680c | 0x00004 | 0x00004 | RW |
| 0x000000 | 0x20000390 | 0x20000390 | 0 | 0x020ec | RW |

`imx95_m7_scanout`:

| Offset | VirtAddr | PhysAddr | FileSiz | MemSiz | Flg |
| --- | --- | --- | --- | --- | --- |
| 0x0000f4 | 0x00000000 | 0x00000000 | 0x057e8 | 0x057e8 | RWE |
| 0x0058e0 | 0x20000000 | 0x000057e8 | 0x00378 | 0x00378 | RW |
| 0x005c58 | 0x00005b60 | 0x00005b60 | 0x00004 | 0x00004 | RW |
| 0x000000 | 0x20000378 | 0x20000378 | 0 | 0x010b0 | RW |

`imx95_m7_engine` (also an `ARM_EXIDX` segment at 0xe16c, size 8, R):

| Offset | VirtAddr | PhysAddr | FileSiz | MemSiz | Flg |
| --- | --- | --- | --- | --- | --- |
| 0x000118 | 0x00000000 | 0x00000000 | 0x12e9c | 0x12e9c | RWE |
| 0x012fb8 | 0x20000000 | 0x00012e9c | 0x00378 | 0x00378 | RW |
| 0x013330 | 0x00013214 | 0x00013214 | 0x00004 | 0x00004 | RW |
| 0x000000 | 0x20000378 | 0x20000378 | 0 | 0x0dd98 | RW |

Each ELF also has a `TLS` (4 bytes) and a `GNU_STACK` header. Section headers (the `.debug_*` ones omitted) are in the shared layout: `rom_start`, `text`, (`.ARM.exidx` in the engine), `initlevel`, `device_area`, `sw_isr_table`, `device_api_area`, `intc_table_area`, `rodata` in the first segment; `datas`, `scmi_protocol_area`, `device_states` (and `log_const_area`, `k_heap_area` in `imx95_m7`) at 0x20000000 loaded from flash-like addresses just after the ITCM image; `.last_section` at the end of the ITCM image; `bss`, `noinit` in DTCM. Full `readelf -S` output was captured during the run but is not reproduced here.

Odd points (observed 2026-12-15): the first segment is flagged RWE and its end address (e.g. `0x6480`) is also the load address of the `.data` segment, i.e. the image is linked as ITCM text with initialised data stored right after it, then copied by Zephyr at boot (inferred from Zephyr's usual startup, not read from this ELF's code). The `.last_section` segment sits at ITCM after the data copy source; it is a Zephyr marker.

## What this means for M2-12 (inferred; not a board result)

M2-12 (`docs/open-issues.md`): the boot address `imx_rproc` takes for a Zephyr ELF is unknown, because Zephyr's vector table section is not named `.interrupts`.

- Observed (host build): in v4.5.0 builds for `verdin_imx95/mimx9596/m7` the vector table is the start of section `rom_start`, symbol `_vector_table`, at address `0x00000000`; the ELF entry point is `z_arm_reset` + 1 (`0xcb9`, `0xb91`, `0x120d`), the same as vector word 1. There is no section named `.interrupts`.
- Inferred: if `imx_rproc` takes the ELF entry point as the boot address, the value would be a Thumb address inside ITCM, not the vector table base; if it instead takes the vector table (as a Cortex-M start requires: initial SP and reset vector at the boot address), the address would be `0x00000000`, the start of the first PT_LOAD. Which of the two the kernel uses is **not** settled by this check. It needs the `imx_rproc` source for the kernel on the board (not read here) and, in the end, the gated M7 run (M2-08). This document claims no load.
- Inferred: all three images, as built for this board, would have no `.resource_table`, so the script fails them; the script's own rule (README: Linux `imx_rproc` needs the section) points at the missing resource table, not at addresses. The board overlay of the rpmsg app is separate (`tests/board/imx95_m7_rpmsg_echo`), and the engine's README notes that the Verdin build is console only without `CONFIG_OPENAMP_RSC_TABLE`. These three apps would need a resource table before they pass the script. That is a finding for the planner; no app or script was changed.
- Inferred: the segments are placed at ITCM/DTCM addresses (`0x0`, `0x20000000`), which are within the script's allowed ranges; whether `imx_rproc` maps those M7-view addresses onto the right SoC addresses is again not shown here.
