# drm-info.sh

Prints the kernel, DRM driver, connector, mode and refresh of a board as
dated lines, before a metrics run. POSIX sh, busybox-compatible, read-only.

    sh scripts/drm-info.sh
    sh scripts/drm-info.test.sh     # fixtures only, no real /sys, no /dev/dri

## Output

    # date: 2026-11-29T10:00:00Z                  (UTC, ISO 8601)
    INFO kernel=<uname -r>
    INFO card=cardN driver=<basename of readlink device/driver>
    INFO connector=<name> status=<s> enabled=<e> [mode=<first line of modes>]
    INFO active_mode=<WxH> vrefresh=<Hz>          (only if debugfs state is readable)
    INFO refresh=not available (no debugfs)       (otherwise; nothing is guessed)

`active_mode`/`vrefresh` come from the first active CRTC's `mode:` line in
`DEBUGFS_ROOT/dri/N/state` (N = card number).

## Environment

- `SYSFS_ROOT` (default `/sys`): `class/drm/card*` is read below it.
- `DEBUGFS_ROOT` (default `/sys/kernel/debug`): `dri/N/state` is read below it.

## Not done

Never opens `/dev/dri` nodes, writes, mounts debugfs or needs DRM master.
Does not print serials, EDID bytes or MAC addresses (`edid` is never read).
Does not report plane or property details, or the exact (fractional) refresh
rate; without debugfs the refresh is `not available`.
