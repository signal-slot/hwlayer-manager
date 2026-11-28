# Verdin AM62P under Torizon: where a session reads board, BSP, kernel and panel identifiers

Desk study for the M3 report (acceptance c2: board, BSP and kernel versions, and
the panel). No board was accessed. Tags: **read from source** means the line is
taken from a repository document or script that is cited (those in turn cite
public Toradex pages); **inferred** means it follows from general Linux or
OSTree behaviour and was not read from a Torizon source or a board. Everything
below is read-only and is run on the board over ssh.

The collector `scripts/am62p-board-info.sh` already reads most of these (it is
not changed here); its table is the primary way to record them. The "busybox"
column says whether the command is expected in Torizon's busybox-style shell;
it was not checked on a board.

## Values, commands and redaction

| Value | Command or file | What it reveals | Identifier risk | Write instead | busybox |
| --- | --- | --- | --- | --- | --- |
| Torizon OS name and version | `cat /etc/os-release` (fallback `/usr/lib/os-release`) | `NAME`, `VERSION`, `VERSION_ID`, `BUILD_ID`, `PRETTY_NAME`; the OS/BSP release. **read from source** for the fields the collector prints (`scripts/am62p-board-info.sh`); Torizon's exact field set is **inferred** | Low. Do not copy a build line that embeds a host name | The printed fields only | `cat`: yes (**inferred**) |
| Booted OSTree deployment (BSP image identity) | `ostree admin status`; if that needs root, `cat /proc/cmdline` (carries `ostree=/ostree/boot.N/...`) | Deployment checksum, `*` booted, `(pending)`/`(rollback)` marks. **read from source** that the repository plans both (`docs/am62p-torizon-boot-source.md`, boot-check table, tagged inferred there) | The checksum is an image hash, not a device id. `/proc/cmdline` may also hold `root=` UUIDs, an Ethernet address or a serial: do not paste it whole | The checksum (first 12 hex digits) and the marks; from `/proc/cmdline` only the `ostree=` path | `ostree` is not busybox (**inferred**); `cat`: yes |
| Kernel release | `uname -r` or `/proc/sys/kernel/osrelease` | The TI-based kernel version string. **read from source** (collector reads the proc file; boot-check table lists `uname -r`) | Low | As printed | `uname`: yes (**inferred**) |
| Kernel build string | `uname -v` or `/proc/sys/kernel/version` | Build number, `PREEMPT`/`RT` flags, date. **read from source** (collector) | Some kernels embed build user and host (**inferred**) | Keep the `#N`, `SMP`, `PREEMPT*` and date tokens; drop `user@host` | `uname`: yes |
| Board model | `cat /proc/device-tree/model` (NUL-terminated) | The Toradex module/carrier string. **read from source** (collector) | Low, a product name | As printed | `cat`: yes; `tr '\000' ' '` hides the NUL |
| Board compatible list | `tr '\000' ';' < /proc/device-tree/compatible` | Module, carrier and SoC compatibles. **read from source** (collector) | Low | As printed | `tr`: yes (**inferred**) |
| Board serial | `/proc/device-tree/serial-number` | Module serial. **read from source** that the collector never reads it | **Identifier: must not go into the repository** | Do not read it. Write "serial: withheld" | `cat`: yes |
| Base device tree | U-Boot `fdtfile` default and the booted deployment's boot files. **read from source** that the `fdtfile` default comes from the Toradex U-Boot environment (`docs/am62p-torizon-boot-source.md`); which `.dtb` was loaded is not exposed by one stable command (**inferred**) | Which `.dtb` was loaded | Low | File name only | `ls`, `cat`: yes |
| Active overlays | The `fdt_overlays=` line of `overlays.txt` beside the deployment's boot files; the effect is visible under `/proc/device-tree`. **read from source** (Toradex page on device-tree overlays, cited in `docs/am62p-torizon-boot-source.md`); that doc names the default overlays `verdin-am62p_dsi-to-hdmi_overlay.dtbo` and `verdin-am62p_spidev_overlay.dtbo`. The file's exact location on a deployment is not settled there | Which display/R5F overlays are active (a DSI-to-HDMI overlay changes the display route) | Low | The `fdt_overlays=` value | `cat`: yes |
| R5F reserved memory | `/proc/iomem` or `/proc/device-tree/reserved-memory/*` (binary `reg`) | Carve-outs for the remote cores (see `docs/am62p-dt-source.md`) | Low | Region names and ranges | `od -An -tx1`: usually (**inferred**) |
| DRM connectors | `cat /sys/class/drm/card*-*/status` | Connector names (`DSI-1`, `HDMI-A-1`, ...) and connection state. **read from source** (collector) | Low | As printed | `cat`: yes |
| Modes | `head -n 3 /sys/class/drm/card*-*/modes` (or `modetest -c`) | `WxH` modes, first is preferred. **read from source** (collector) | Low | As printed | `head`: yes. `modetest` is from `libdrm-tests`; whether Torizon ships it is **not known**, treat as absent |
| Active mode | `cat /sys/kernel/debug/dri/*/state` (root, debugfs) | Atomic state: CRTC mode, plane to CRTC binding | Low | Relevant lines | `cat`: yes; debugfs mount **inferred** |
| Panel name (EDID) | `/sys/class/drm/<connector>/edid`, decoded for monitor-name descriptor 0xFC | Panel name on an EDID display (HDMI, DSI-to-HDMI bridge). The collector keeps 0xFC and ignores 0xFF. **read from source** (collector) | **EDID holds a serial** (descriptor 0xFF and the base-block serial) plus manufacture week and year. Never commit the raw blob | "edid name: <name>" with the connector | The collector's decoder uses awk `strtonum`, absent in busybox awk (item board-info-busybox); alternative `od -An -tx1` and shell (**inferred**) |
| Panel without EDID | `compatible` of the panel node found with `find /proc/device-tree -name compatible` and `tr '\000' ' '` | The panel driver compatible and the bridge. **inferred** (standard panel binding; node path not read) | Low | The compatible string, not `reg` values | `find`, `tr`: yes (**inferred**) |
| DSS driver bind | `ls /sys/bus/platform/drivers/tidss/`; `dmesg` filtered with `grep -i tidss` | Whether Linux's DSS driver is bound (relevant to `docs/am62p-dss-sharing-source.md`) | `dmesg` may print addresses elsewhere: filter first | Matching lines only | `ls`, `dmesg`, `grep`: yes |
| R5F remoteproc | `cat /sys/class/remoteproc/remoteproc*/name`, `state`, `firmware` | Which R5F is which, state, loaded firmware. **read from source** (collector; `docs/am62p-r5f-remoteproc-source.md`) | Low | As printed | `cat`: yes |
| Host and network identity | `hostname`, `/etc/hostname`, `/etc/machine-id`, `ip addr` | Host name, machine id, MAC and IP | **Identifiers: must not go into the repository.** The collector scrubs MAC/IP-shaped text, 32-hex ids, `serial` tokens and the host name (**read from source**) | "withheld"; never the board's address or login | not needed |

## Recording rules

1. Put the output of `scripts/am62p-board-info.sh` in the report; run the raw
   commands only for what it does not print (deployment checksum, overlays).
2. Before committing pasted text, run `sh scripts/check-no-board-secrets.sh`.
3. Photograph metadata is handled by the photo-metadata items, not here.
4. Panel entry for the report: connector, preferred mode, and the EDID monitor
   name or the panel `compatible` string.

## Gaps

- Where `overlays.txt` sits on a Torizon deployment, and whether `modetest`,
  `ostree` and `od` exist on the board, are not settled by any source read
  here; the first board session should record them.
- Torizon's os-release field set is inferred, not read.

## Sources

- `docs/am62p-torizon-boot-source.md` (boot chain, overlays, boot-check table)
- `docs/am62p-dt-source.md`, `docs/am62p-r5f-remoteproc-source.md`,
  `docs/am62p-dss-sharing-source.md`
- `scripts/am62p-board-info.sh`
- Toradex, device tree overlays: https://developer.toradex.com/knowledge-base/device-tree-overlays
