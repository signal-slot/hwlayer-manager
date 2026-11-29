# AM62P session: board, BSP, kernel and panel identifiers (Torizon, read-only)

Desk list, 2026-11-29. Nothing is measured; no board was accessed. Tags: **[src]** = read from source (the merged
script, its README, the report template); **[inf]** = inferred (standard Linux/Torizon behaviour, not checked
here, to be confirmed in the session).

Run on the board over ssh, read-only. **[src]** `scripts/am62p-board-info.sh` already collects most values
(`ssh <board> sh -s < scripts/am62p-board-info.sh`, README: `scripts/am62p-board-info-README.md`). Its markdown
table goes into `docs/m3-am62p-report.md`. It redacts MAC/IP, 32-hex ids and `serial` tokens and never reads the
device-tree serial number. Rows marked "script" need no extra command; rows marked "extra" are what it lacks.

## Board

| What | Command | Expected kind of output | Report section |
| --- | --- | --- | --- |
| Model string | script row `device-tree model` (reads `/proc/device-tree/model`) **[src]** | one text line naming the Verdin AM62P module and carrier **[inf]** | Board |
| Compatible list | script row `device-tree compatible` **[src]** | `;`-separated vendor,board strings, module then SoC **[inf]** | Board |
| Carrier / revision | nothing read-only beyond the two rows above; carrier from the model string, revision from the physical label by hand **[inf]** | free text | Board |

## BSP (Torizon OS)

| What | Command | Expected kind of output | Report section |
| --- | --- | --- | --- |
| OS name, version, build id | script rows `os-release PRETTY_NAME/NAME/VERSION/VERSION_ID/BUILD_ID` **[src]** | Torizon OS name and version string, build id if present **[inf]** | BSP |
| Other os-release keys | extra: `grep -E '^(VARIANT\|VARIANT_ID\|ID\|ID_LIKE)=' /etc/os-release` (script prints only the five keys above) **[src]** | key=value lines, e.g. a variant id **[inf]** | BSP |
| Deployed OSTree commit | extra: `ostree admin status` (may need privileges) **[inf]** | deployment entries with a commit hash, a build id and not a secret **[inf]** | BSP |
| Boot chain still Torizon | not this list: the restore check, `scripts/am62p-state-snapshot.sh` **[src]** | n/a | Restore and Torizon confirmation |

## Kernel

| What | Command | Expected kind of output | Report section |
| --- | --- | --- | --- |
| Release | script row `kernel release (uname -r)` (reads `/proc/sys/kernel/osrelease`) **[src]** | version string with a vendor or `-rt` style suffix **[inf]** | Kernel |
| Build string and date | script row `kernel version (uname -v)` **[src]** | `#N SMP ... <build date>` **[inf]** | Kernel |
| `/proc/version` | extra: `cat /proc/version` (adds compiler and builder user@host) **[inf]** | one line; the builder user@host can identify a machine, so drop it before committing **[inf]** | Kernel (optional) |
| Architecture | extra: `uname -m` **[inf]** | `aarch64` **[inf]** | Kernel |

## Panel

| What | Command | Expected kind of output | Report section |
| --- | --- | --- | --- |
| Connector, status, first three modes, EDID monitor name | script rows `drm cardN-<connector>` (status, first `modes` lines, EDID descriptor 0xFC name) **[src]** | one row per connector; `connected` or `disconnected`, `WxH` modes; `edid name: none` for a fixed panel without EDID **[inf]** | Panel |
| Modes in full, with refresh | extra: `cat /sys/class/drm/card*-*/modes` (script keeps 3 lines, no Hz) **[src]**; Hz from `modetest -c` if installed **[inf]** | `WxH` lines; Hz only from the drm tool **[inf]** | Panel |
| DT panel compatible | extra: `grep -a . /proc/device-tree/panel*/compatible` (node names depend on the DT) **[inf]** | compatible string such as a `panel-lvds` style entry, or no match if the display is a bridge or an overlay **[inf]** | Panel |
| DSS output used | extra: `cat /sys/kernel/debug/dri/*/state` (debugfs, root) **[inf]**; else the connector index from the script rows | CRTC and connector pairing | Panel |
| Enabled state | extra: `cat /sys/class/drm/card*-*/enabled` **[inf]** | `enabled` or `disabled` | Panel |

## Notes

- The report template (`docs/m3-am62p-report-template.md`) names the script as the filler for all four sections
  **[src]**; the extra rows are session notes pasted next to the script's table.
- Keep the host name, addresses, serial numbers, UART paths and the DT `serial-number` node out of the report
  **[src]** (`scripts/check-no-board-secrets.sh` enforces it).
- All extra commands only read; `debugfs` must already be mounted **[inf]**.
