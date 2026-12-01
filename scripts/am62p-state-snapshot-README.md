# am62p-state-snapshot

Read-only snapshot and compare of the Verdin AM62P state, for the M3 restore
check (owner rule: after a session that stops or unbinds things, restore them
and reboot into the Torizon boot chain). Run on the board; POSIX sh.

    sh am62p-state-snapshot.sh snapshot FILE
    sh am62p-state-snapshot.sh compare BEFORE AFTER   # prints SAME, or a diff and exits 1

Records, sorted, one line per fact (no serials, addresses or host names):

| Line | Format and meaning |
|---|---|
| `m4boot VALUE` | U-Boot variable `m4boot`, read with `fw_printenv` (read only; the `m4boot=` prefix is dropped). `m4boot unavailable` if the tool is missing or fails. An unset variable also gives `unavailable` (fw_printenv fails), so the line does not tell unset from unreadable. |
| `fwpath VALUE` | The `firmware_class` path parameter (`/sys/module/firmware_class/parameters/path`); `fwpath empty` if unset or unreadable. |
| `fwfile PATH SIZE SHA256` | A file in `/lib/firmware` or in the `fwpath` directory (top level only) whose name matches `STATE_FW_GLOBS` (default `*am62p*r5f* *r5f* *zephyr*`) or that a remoteproc instance names as its firmware. Size in bytes and sha256 of content. A left-behind or changed image shows as an added, removed or altered line. |
| `remoteproc name=N state=S firmware=F` | One line per remoteproc instance; `?` for an unreadable attribute. |
| `driver NAME bound DEV` | Device bound to a driver under `/sys/bus/platform/drivers` whose name matches tidss, dss, panel, bridge, lvds, dsi, remoteproc or rproc; the leading unit address is dropped. `driver NAME bound none` if nothing is bound. |
| `unit NAME STATE` | Service units matching docker, weston, portainer, display, tidss, wayland or cog, with the active state. |
| `container NAME` | Running container name; `container none`, or `container docker-unreachable` if docker does not answer. |
| `connector NAME STATUS` | DRM connector status (`card*-` prefix dropped). |
| `boot ostree=...` | The `ostree=` word of `/proc/cmdline`. |
| `os KEY=VALUE` | ID, VARIANT_ID, VERSION_ID and BUILD_ID from `/etc/os-release`. |

Any difference in any line makes `compare` print a diff and exit 1.

Not captured: the files outside `/lib/firmware` and the `fwpath` directory, files whose names match no glob and no remoteproc `firmware` value, subdirectories of those directories, and the rest of the U-Boot environment. These are tool capabilities, not board observations.

Options: `--root DIR` reads `/sys`, `/proc`, `/etc` below DIR;
`STATE_SYSTEMCTL` and `STATE_DOCKER` replace the `systemctl` and `docker`
commands (tests). Self-test: `sh scripts/am62p-state-snapshot.test.sh`.

The board item takes a snapshot before the session (before stopping or
unbinding anything) and compares it with a snapshot taken after the Torizon
reboot. A difference in `ostree=` alone may be a legitimate slot change;
judge it, do not hide it.
