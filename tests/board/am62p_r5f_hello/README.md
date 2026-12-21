# AM62P MCU R5F hello (Zephyr)

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

A minimal Zephyr application for the MCU Cortex-R5F of a Toradex Verdin
AM62P: it prints `R5F: hello from <board target>`, then one line a second
with the uptime (`R5F: tick <n> uptime <ms> ms`, ten of them), then
`R5F: done`. It exercises the console, the system timer and the remoteproc
resource table of the board target `verdin_am62p/am62p54/mcu_r5f0_0`, and no
display.

Status (2026-12-11): **built, and run on a Verdin AM62P through remoteproc**
(with `ram_console.conf`), first by hand and then through
`scripts/am62p-r5f-run.sh` (exit 0, `--run-secs 15`, all twelve app lines in
the trace buffer: observed 2026-12-11; report
[docs/am62p-r5f-run-report-2026-12-11-b.md](../../../docs/am62p-r5f-run-report-2026-12-11-b.md)).
The app uses no display. See "Board runs". The host build section below is
from the build record.

## What it is built from

- This repository: the application, and the R5F target's files under the
  board root [`tests/board`](../boards/README.md) (board extension, device
  tree, SoC boot code).
- yakogl (public, <https://github.com/signal-slot/yakogl>): its `driver/`
  Zephyr module, which holds the Verdin AM62P board and the AM62P54 SoC that
  the files above extend. `YAKOGL_DIR` is a checkout of its `main`.
- Upstream Zephyr and the Zephyr SDK, as
  [docs/zephyr-workspace.md](../../../docs/zephyr-workspace.md) pins them.

## Build

```sh
cd "$ZEPHYR_WORKSPACE"
west build -p always -b verdin_am62p/am62p54/mcu_r5f0_0 -d <build-dir> <repo>/tests/board/am62p_r5f_hello \
    -- -DBOARD_ROOT=<repo>/tests/board -DSOC_ROOT=<repo>/tests/board -DDTS_ROOT=<repo>/tests/board \
       -DZEPHYR_EXTRA_MODULES="$YAKOGL_DIR/driver" -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR"
```

The console is the board's UART (`mcu_uart0`, Verdin UART_4). For the
remoteproc route, where Linux keeps the UART, add
`-DEXTRA_CONF_FILE=ram_console.conf`: the console is then a RAM buffer that
the resource table offers to Linux as the remote processor's trace buffer.

Use a build directory outside `/tmp` and outside the tracked tree (for
example `<repo>/target/...`, which is git-ignored, or `$TMPDIR`). The
artefact for Linux remoteproc is `<build-dir>/zephyr/zephyr.elf`.

## Host build result (2026-12-11)

Zephyr `v4.5.0` (`41d10b597304`), Zephyr SDK 1.0.1 (`arm-zephyr-eabi`, GCC
14.3.0), yakogl `31531fb448ba`, on an x86_64 Linux host. Both commands above
build with no compiler warning. The device tree step prints three notes of
the form `compatible 'yakogl,...' has unknown vendor prefix 'yakogl'` for the
board's disabled display nodes.

| Build | RAM | ATCM | RSC_TABLE | RAM_CONSOLE |
|---|---|---|---|---|
| default (UART console) | 28984 B of 12 MB | 288 B of 32 KB | 16 B of 64 KB | 0 B |
| `-DEXTRA_CONF_FILE=ram_console.conf` | 27216 B of 12 MB | 288 B of 32 KB | 68 B of 64 KB | 64 KB of 64 KB |

Read from the second ELF: `.resource_table` at `0x9b900000` (68 bytes: the
header and one trace entry), `ram_console_buf` at `0x9b910000`. From its
`.config`: `CONFIG_TI_DM_TIMER=y`, `CONFIG_SYS_CLOCK_HW_CYCLES_PER_SEC=25000000`,
`CONFIG_SOC_AM62PX_RSC_TABLE=y`, `CONFIG_RAM_CONSOLE_BUFFER_SIZE=65536`.

## Board runs

- 2026-12-11, Verdin AM62P, Torizon OS 7.6.1 (observed 2026-12-11):
  `docs/am62p-r5f-run-report-2026-12-11.md`.
  `scripts/am62p-r5f-run.sh` refused with exit 2 (`trace buffer missing`):
  it requires `trace0` before the start, but the kernel creates it only
  when it boots the core. The same steps done by hand loaded this image and
  showed all twelve app lines; the system timer runs. The board was
  rebooted into Torizon afterwards (`TORIZON UP`).
- 2026-12-11 (b), after the `trace0` fix (observed 2026-12-11): [docs/am62p-r5f-run-report-2026-12-11-b.md](../../../docs/am62p-r5f-run-report-2026-12-11-b.md), `scripts/am62p-r5f-run.sh --run-secs 15` exit 0 with all twelve app lines.
- 2026-12-12 (observed 2026-12-12): [docs/am62p-r5f-stop-run-report-2026-12-12.md](../../../docs/am62p-r5f-stop-run-report-2026-12-12.md), `scripts/am62p-r5f-run.sh --run-secs 15` with this image and a stop file of two `stop` lines, exit 0, all twelve app lines; `restore` exit 0.

## Not checked

- The run script's stop path with a non-empty stop file: the 2026-12-11 (b)
  run used an empty one. Now observed 2026-12-12 ([docs/am62p-r5f-stop-run-report-2026-12-12.md](../../../docs/am62p-r5f-stop-run-report-2026-12-12.md)):
  a stop file with two `stop` lines, both units stopped, this image run with
  exit 0, and `restore` started both units again (`active`). The `unbind`
  lines were not measured: no device was found that is safe to unbind and
  unrelated to the R5F.
- The UART console: the board runs used the trace buffer only.
- The timer question below was answered by the 2026-12-11 board run: the
  timer runs (ticks 1000 ms apart). The text is kept for the record. The board
  file this target was copied from
  asked the system firmware (TISCI) to switch on `MCU_TIMER0` at boot, through
  a client that is not in this repository or in yakogl; nothing asks now. See
  "Open points" in [../boards/README.md](../boards/README.md). If the timer is
  off, the first line appears and no `tick` line follows.
