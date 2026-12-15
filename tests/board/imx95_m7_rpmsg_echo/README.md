# i.MX95 Cortex-M7 rpmsg echo (Zephyr)

A minimal Zephyr application for the Cortex-M7 of the i.MX95. It gives a
Linux-side helper, and the reduced-scope M7 bring-up, a peer to talk to over
rpmsg. It uses upstream Zephyr only. It contains no code from any private or
showcase repository.

Status (2026-12-15): **built on the host only (Zephyr v4.5.0). Not run on
any board.** Nothing below about run-time behaviour is a measurement; it is
read from source. The 2026-11-29 build used an older upstream main (below,
kept as history).

## What it does

1. At start it prints one line on the console UART: `M7R: ready`.
2. It carries a remoteproc resource table (`CONFIG_OPENAMP_RSC_TABLE`), so
   Linux `imx_rproc` can load the ELF and set up the rpmsg virtio device.
3. After Linux has brought up the virtio device it creates the rpmsg
   endpoint `rpmsg-tty`. The name service announcement makes the Linux
   `rpmsg_tty` driver create a `ttyRPMSG` device.
4. For every complete line it receives (terminated by `\n`; `\r` is dropped)
   it sends `M7R: echo <line>\n` back. A line may arrive split over several
   messages. A line longer than 400 bytes is echoed in pieces.

The endpoint cannot send first: the M7 learns the Linux address from the
first message. So Linux writes a line, then reads the answer. Errors are
printed on the console as `M7R: error: ...`.

## Board target and overlay

The primary target is `verdin_imx95/mimx9596/m7` (board root `tests/board`,
`-DBOARD_ROOT=<repo>/tests/board`). It uses
`boards/verdin_imx95_mimx9596_m7.overlay`. The NXP EVK target
`imx95_evk/mimx9596/m7` still builds and uses `../imx95_m7`'s
`boards/imx95_evk_mimx9596_m7.overlay` (mailbox, shared memory, resource table
address, disabled EVK peripherals); `CMakeLists.txt` selects it only for
`imx95_evk*` boards. The Verdin overlay's shared-memory (`0x88000000`) and
resource-table (`0x88220000`) addresses are the EVK values and are **not
verified for Verdin**; compare them with the Verdin Linux devicetree before
any load (see the other app's README). See the 2026-12-15 record below.

The Kconfig values in `prj.conf` follow upstream Zephyr's
`samples/subsys/ipc/openamp_rsc_table`.

## Pinned versions

The same pin as `../imx95_m7`: Zephyr v4.5.0 (`/opt/zephyrproject`,
`v4.5.0-0-g41d10b59730`), Zephyr SDK 1.0.1 (`arm-zephyr-eabi`, GCC 14.3.0).
History: the 2026-11-29 build used upstream main commit
`e53873cbd0ef45d63ef9ded1a45d10717e7c71d7` (`VERSION` 4.5.99); that is
upstream main, not the pin. The workspace is prepared as
[`docs/zephyr-workspace.md`](../../../docs/zephyr-workspace.md) and
`scripts/prepare-zephyr.sh` document.

## Build

Current command (Verdin, Zephyr v4.5.0): see "Host build 2026-12-15" below.
The EVK command, from inside the west workspace:

```sh
cd "$ZEPHYR_WORKSPACE"
west build -p always -b imx95_evk/mimx9596/m7 -d <build-dir> <repo>/tests/board/imx95_m7_rpmsg_echo \
    -- -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR"
```

The artefact for remoteproc is `<build-dir>/zephyr/zephyr.elf`.

Host build result (2026-11-29, upstream main 4.5.99, EVK; history, superseded by the 2026-12-15 record below): builds, no warnings.
Last lines of the build output:

```
[219/219] Linking C executable zephyr/zephyr.elf
Memory region         Used Size  Region Size  %age Used
           FLASH:       31544 B       256 KB     12.03%
             RAM:        8652 B       256 KB      3.30%
            ITCM:           0 B       256 KB      0.00%
        IDT_LIST:           0 B        32 KB      0.00%
```

`arm-zephyr-eabi-size` on the ELF: text 30476, data 1068, bss 7673 bytes. The
ELF has a `.resource_table` section of 88 bytes at `0x7ae0`. All `PT_LOAD`
segments are at addresses below `0x7b38` or in the `0x2000_0000` data region.

## Use (intended, not run)

Load the ELF through remoteproc as described in the load procedure of
[`../imx95_m7/README.md`](../imx95_m7/README.md), then, on Linux, write a line
to the `ttyRPMSG` device and read the answer:

    write:  hello
    answer: M7R: echo hello

The console shows `M7R: ready` once at start. This sequence has not been run.

## Host build 2026-12-15 (Zephyr v4.5.0, host build, not run on any board)

Host build only. Not run on any board; nothing here is a hardware result.

- Zephyr: `/opt/zephyrproject/zephyr`, `git describe --long` =
  `v4.5.0-0-g41d10b59730` (VERSION 4.5.0), with the workspace's open-amp and
  libmetal modules.
- Zephyr SDK 1.0.1 (`/opt/zephyr-sdk-1.0.1`), west `/opt/zephyr-venv/bin/west`.
- Build directories outside the repository and `/tmp`.

Verdin (primary target), from `/opt/zephyrproject`, `<repo>` is this repository:

```sh
west build -p always -b verdin_imx95/mimx9596/m7 -d <build-dir> <repo>/tests/board/imx95_m7_rpmsg_echo \
    -- -DBOARD_ROOT=<repo>/tests/board -DZEPHYR_SDK_INSTALL_DIR=/opt/zephyr-sdk-1.0.1
```

Result: exit 0, no warnings. FLASH 30880 B (11.78 %), RAM 8644 B (3.30 %).
`.resource_table` is 88 bytes in the ELF.

EVK (the command of the Build section, unchanged):

```sh
west build -p always -b imx95_evk/mimx9596/m7 -d <build-dir> <repo>/tests/board/imx95_m7_rpmsg_echo \
    -- -DZEPHYR_SDK_INSTALL_DIR=/opt/zephyr-sdk-1.0.1
```

Result: exit 0, no warnings. FLASH 30892 B (11.78 %), RAM 8644 B (3.30 %).

Fix needed for Verdin: before, `CMakeLists.txt` always set the EVK overlay of
`../imx95_m7`, which refers to EVK-only labels (`can_phy1`, ...) and fails on
the Verdin devicetree (`undefined node label 'can_phy1'`). Now the EVK overlay
is the default only for `imx95_evk*` boards, and
`boards/verdin_imx95_mimx9596_m7.overlay` supplies the rpmsg nodes (chosen
`zephyr,ipc_shm`, `zephyr,ipc_rsc_table`, `zephyr,ipc`, mailbox on `mu7`,
shared memory and resource table at the same EVK addresses; `mu7` enabled)
without the EVK peripheral-disable list. The addresses are EVK values and are
not checked against any Verdin Linux devicetree. The Verdin board definition
and `../imx95_m7` are unchanged.

The 2026-11-29 record above (Zephyr main `e53873cbd0ef`, 4.5.99) is kept.
