# i.MX95 Cortex-M7: read-only DPU identification / status register probe (Zephyr)

A small upstream-Zephyr application for the Cortex-M7 of the i.MX95. It reads
a fixed set of eight 32-bit registers of the DPU's ComCtrl unit from the M7
and prints each value. It is the "minimal DPU register/ownership probe" that
item (4) of the M2 plan names (SoW §5.1, WP3: establish which core owns the
DPU before any scanout work).

Status (2026-11-29): **host build only. It is not run on the board in this
item.** A run belongs to a separate, gated board item (load through Linux
remoteproc from `/tmp`, capture the M7 console, stop the core, restore every
setting). No result below is a measurement; everything about run-time
behaviour is read from source or inferred.

It uses upstream Zephyr only and contains no code from any private or
showcase repository.

## What it does

- Takes the DPU base address from the upstream devicetree node `dpu`
  (`compatible = "socionext,dpu"`, `dts/arm/nxp/imx/nxp_imx95_m7.dtsi:1054-1061`
  at Zephyr `v4.5.0`) with `DT_REG_ADDR()`. No address literal is in the
  source. The node stays `status = "disabled"`, so the Zephyr DPU display
  driver is not built (`CONFIG_DISPLAY` is off in the generated `.config`).
- Reads, with `sys_read32()` only, these registers (offsets from the NXP MCUX
  DPU HAL that Zephyr builds for the i.MX95, `dpu_1/fsl_dpu.c:19-30`
  `DPU_COMCTRL_Type`, and `dpu_1/fsl_dpu.h:140` `DPU_COMCTRL_OFFSET 0x0000U`;
  the same lines [docs/imx95-m7-dpu-driver.md](../../../docs/imx95-m7-dpu-driver.md)
  cites):

  | Name printed | Offset | HAL field |
  |---|---|---|
  | `comctrl_ipidentifier` | `0x0000` | `COMCTRL_IPIDENTIFIER` (`fsl_dpu.c:21`) |
  | `irq_lockstatus` | `0x1004` | `IRQ_LOCKSTATUS` (`:24`) |
  | `irq_interruptenable0..2` | `0x1008`, `0x100C`, `0x1010` | `IRQ_INTERRUPTENABLE[3]` (`:25`) |
  | `irq_interruptstatus0..2` | `0x102C`, `0x1030`, `0x1034` | `IRQ_INTERRUPTSTATUS[3]` (`:28`) |

  `IRQ_LOCKUNLOCK`, `IRQ_INTERRUPTPRESET` and `IRQ_INTERRUPTCLEAR` are not
  touched.
- Writes nothing: no DPU, LDB, clock, power or reset register, and no SCMI
  request of its own. `grep -nE 'sys_write|write32' src/main.c` finds
  nothing, and every `=` assignment in `src/main.c` targets a local or
  static C variable (the register table, the loop variable, the read value
  and the name of the register being read), never a pointer into the DPU.
- Installs `k_sys_fatal_error_handler()` (the weak hook in
  `include/zephyr/fatal.h:68`). If a read faults (for example a BusFault
  because the TRDC denies the M7 access to the DPU), it prints
  `DPUP: fault reason=<n> reg=<name>` and calls `k_fatal_halt()`. A data
  barrier after each read makes an imprecise BusFault arrive before the
  register name moves on. `CONFIG_EXTRA_EXCEPTION_INFO=y` lets the kernel's
  own fault dump, printed just before that line, name the fault type and
  address.

Access path (read from source, not checked on hardware): the soc enables the
ARM MPU (`soc/nxp/imx/imx9/imx95/Kconfig:12-13`) with only the default flash
and SRAM regions (`arch/arm/core/mpu/arm_mpu_regions.c:18-40`). The DPU window
is reached through the ARMv7-M background map as device memory from the
privileged main thread.

## Output

Expected verdict lines:

```
DPUP: start hwlm-imx95-m7-dpu-probe read-only, Zephyr <version>, imx95_evk/mimx9596/m7, regs=8
DPUP: reg comctrl_ipidentifier 0x<value>
DPUP: reg irq_lockstatus 0x<value>
DPUP: reg irq_interruptenable0 0x<value>
DPUP: reg irq_interruptenable1 0x<value>
DPUP: reg irq_interruptenable2 0x<value>
DPUP: reg irq_interruptstatus0 0x<value>
DPUP: reg irq_interruptstatus1 0x<value>
DPUP: reg irq_interruptstatus2 0x<value>
DPUP: done
```

or, if a read faults (after Zephyr's own fault dump):

```
DPUP: fault reason=<n> reg=<name>
```

How to read it (inferred; no reference manual was read and nothing is
observed):

- All lines through `DPUP: done`: the M7 can read the DPU block. A nonzero
  `irq_interruptenable*` word suggests Linux's driver has programmed the
  interrupts. A value of `0x00000000` everywhere may also mean that the block
  is unclocked or powered off, or that the read was silently blocked.
- `DPUP: fault ... reg=comctrl_ipidentifier`: the first access is denied
  (TRDC or the bus). That is evidence for the blocker report, not a bug of
  this program.
- A fault at `irq_lockstatus` only: offset `0x1000..` lies past the
  devicetree `reg` size (`0x1000`) of the node, while the HAL addresses it
  from the same base. A fault there points to the HAL layout or the window
  size, not to ownership.
- No output at all: the console or the image start failed. See the board
  target limits below.

## SCMI traffic that is not from this program

Same as [../imx95_m7_scmi_probe](../imx95_m7_scmi_probe/README.md) (read from
source at the pinned tag; not observed): SCMI protocol version negotiation at
boot, and the console UART's clock and pin mux requests (`LPUART3`) sent by
the upstream clock and pin control drivers. They touch no display resource.
`boards/imx95_evk_mimx9596_m7.overlay` is the same peripheral-disable list as
that app, so `soc_init()` sets no FlexCAN, SAI or NETC clock.
`CONFIG_NXP_SCMI_CPU_DOMAIN_HELPERS`, `CONFIG_POWER_DOMAIN`, `CONFIG_PM` and
`CONFIG_PM_DEVICE` are off.

## Board target and limits

Upstream Zephyr has no Verdin iMX95 board. This repository has its own
out-of-tree board definition `verdin_imx95/mimx9596/m7`
(`tests/board/boards/toradex/verdin_imx95`, used with
`-DBOARD_ROOT=<repo>/tests/board`; see
[../boards/README.md](../boards/README.md)), and this app builds for it with
no overlay of its own (host build, see "Host build 2026-12-15" below; not run
on any board). The app's `boards/imx95_evk_mimx9596_m7.overlay` applies only
to the NXP EVK target `imx95_evk/mimx9596/m7` (code in ITCM, data in DTCM).
The limits recorded in [../imx95_m7/README.md](../imx95_m7/README.md)
apply (console on `LPUART3`; no resource table, no rpmsg; output on the UART
only).

Related open point: the upstream driver's ISR uses a hard-coded ComCtrl base
that differs from the devicetree base
([docs/imx95-m7-dpu-driver.md](../../../docs/imx95-m7-dpu-driver.md),
"Base-address discrepancy"). This program reads only from the devicetree base.

## Pinned versions

| Item | Value |
|---|---|
| Zephyr | <https://github.com/zephyrproject-rtos/zephyr>, tag `v4.5.0`, commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966` (the pin `scripts/prepare-zephyr.sh` fetches) |
| hal_nxp | <https://github.com/zephyrproject-rtos/hal_nxp>, commit `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b` (pinned by Zephyr `v4.5.0` `west.yml:215-216`) |
| Zephyr SDK | 1.0.1, toolchain `arm-zephyr-eabi` |
| west | 1.5.0 |
| Board target | `imx95_evk/mimx9596/m7` (EVK, upstream); `verdin_imx95/mimx9596/m7` (this repository's board definition) |

The HAL line numbers above are identical at the hal_nxp commit
`1a8937f3f8dfe5c68f59cc2a0c0c0fccdb096650` that
[docs/imx95-m7-dpu-driver.md](../../../docs/imx95-m7-dpu-driver.md) read
(compared 2026-11-29 against that doc's citations).

## Build

Prepare the workspace and SDK with `scripts/prepare-zephyr.sh` as
[docs/zephyr-workspace.md](../../../docs/zephyr-workspace.md) describes, then:

```sh
cd "$ZEPHYR_WORKSPACE"
west build -p always -b imx95_evk/mimx9596/m7 -d <build-dir> <repo>/tests/board/imx95_m7_dpu_probe \
    -- -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR"
```

To build for the Verdin iMX95 board definition
(`tests/board/boards/toradex/verdin_imx95`, no overlay of this app needed):

```sh
cd "$ZEPHYR_WORKSPACE"
west build -p always -b verdin_imx95/mimx9596/m7 -d <build-dir> <repo>/tests/board/imx95_m7_dpu_probe \
    -- -DBOARD_ROOT=<repo>/tests/board -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR"
```

Use a build directory outside the repository's tracked tree and outside
`/tmp` (for example `<repo>/target/`, which is ignored). The artefact is
`<build-dir>/zephyr/zephyr.elf`.

Host build result (2026-11-29, pinned versions above, x86_64 Linux host):
builds with no compiler warning; `FLASH` (ITCM) 30 KB of 256 KB (`zephyr.bin`
30,720 B), `RAM` (DTCM) 6,160 B of 256 KB. CI does not build this program.

### Host build 2026-12-15 (Zephyr v4.5.0, host build, not run on any board)

Host build only; **not run on any board** (no device was used). Workspace
`/opt/zephyrproject` of the project image: Zephyr `v4.5.0-0-g41d10b59730`
(`git describe --long`, VERSION 4.5.0), Zephyr SDK 1.0.1 (`arm-zephyr-eabi`),
west from `/opt/zephyr-venv`. Both commands were run from the workspace root.
This replaces the earlier 2026-11 builds only as a compatibility check; the
records above stay as they were.

| Target | Command | Result |
|---|---|---|
| `verdin_imx95/mimx9596/m7` | `west build -p always -b verdin_imx95/mimx9596/m7 -d <repo>/target/dpup-verdin <repo>/tests/board/imx95_m7_dpu_probe -- -DBOARD_ROOT=<repo>/tests/board -DZEPHYR_SDK_INSTALL_DIR=/opt/zephyr-sdk-1.0.1` | exit 0, 181 steps, no warning; `FLASH` 30,704 B of 256 KB, `RAM` 6,160 B of 256 KB |
| `imx95_evk/mimx9596/m7` (README EVK command) | `west build -p always -b imx95_evk/mimx9596/m7 -d <repo>/target/dpup-evk <repo>/tests/board/imx95_m7_dpu_probe -- -DZEPHYR_SDK_INSTALL_DIR=/opt/zephyr-sdk-1.0.1` | exit 0, 183 steps, no warning; `FLASH` 30 KB of 256 KB, `RAM` 6,160 B of 256 KB |

No source, overlay or board change was needed. The app's
`boards/imx95_evk_mimx9596_m7.overlay` is selected only for the EVK target;
the Verdin build does not use it and links without an overlay of its own.

## Running it (not done here)

Not run in this item. A separate, gated board item would load `zephyr.elf`
through Linux remoteproc from `/tmp` and restore every setting afterwards, as
[docs/imx95-m7-runbook.md](../../../docs/imx95-m7-runbook.md) describes, and
capture the M7 console. The program prints its lines once and then idles;
stop the core with remoteproc after `DPUP: done` or `DPUP: fault`. Whether
Linux may start the M7 on this board at all depends on the SM configuration;
see [docs/imx95-zephyr-feasibility.md](../../../docs/imx95-zephyr-feasibility.md).
