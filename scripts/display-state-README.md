# display-state.sh

Snapshot a Linux board's display stack before a session and compare it with
the state after, to show the board was left as found.

**It only observes. It never stops, starts, signals or reconfigures anything**
(no `systemctl stop/start`, no udev, seat or DRM changes). It needs no root
and installs nothing; POSIX sh plus `readlink`, `sort`, `diff`, `date`.

## Usage

    scripts/display-state.sh snapshot > before.txt
    ... session ...
    scripts/display-state.sh snapshot > after.txt
    scripts/display-state.sh compare before.txt after.txt   # 0 match, 1 diff

## Snapshot lines

- `# date: <ISO 8601 UTC>` (first line), `# sampler_pid:`, `# format:`
- `# skipped_unreadable: N`: processes whose `/proc/PID/fd` could not be
  read (not root); skipped and counted.
- `holder: count=N cardX|renderDX <comm>`: processes holding a DRM node open,
  by command name only (never the full command line, which may hold secrets;
  PIDs are not recorded either).
- `unit: <name> <state>` for weston, kmscube, Xorg, labwc, wayfire,
  display-manager, gdm, sddm, lightdm, lxdm, greetd: `systemctl is-active`
  output, or `unknown` without systemctl.

Without root, holders owned by other users are invisible; only the count of
skipped processes shows it. Run as the same user in both snapshots.

No host name, IP or serial is printed.

## Compare

Exit 0 when the lines not starting with `#` are identical (so date, sampler
PID and the unreadable count are ignored), exit 1 with a unified diff
otherwise, 2 on usage error.

## Test

    sh scripts/display-state.test.sh
