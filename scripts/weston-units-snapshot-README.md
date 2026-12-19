# weston-units-snapshot

Read-only before/after snapshot of the Weston systemd units, for the restore
check of the WP5 compositor trial (`docs/wp5-compositor-trial-plan.md` §5.B.6-7, §7).
Runs ON the board; POSIX sh. It starts and stops nothing.

    sh weston-units-snapshot.sh snapshot FILE [UNIT...]
    sh weston-units-snapshot.sh compare BEFORE AFTER

Default units: `weston seatd-weston weston-graphical-session greetd`.
`compare` prints `SAME` and exits 0, or prints a unified diff and exits 1.
`--root DIR` (before the command) prefixes `/proc` and `/run`; the test uses it.

## Snapshot lines (sorted, one fact per line)

| line | source |
|---|---|
| `unit <name> ActiveState <v>` / `SubState` / `UnitFileState` | `systemctl show -p P --value` |
| `unit <name> missing` | `LoadState=not-found` |
| `default-target <v>` | `systemctl get-default` |
| `dri-holder <comm>` | `/proc/*/fd` links to `/dev/dri/card*`, `renderD*`; names only, de-duplicated; `none` if no holder |
| `run-user <name>` | `wayland-*` and `*weston*` entries under `/run/user/*/`; names only; `none` if empty |

No host names, addresses, serials, PIDs or paths are written. A command or
directory that is missing gives `<key> unavailable` (for units: `unit <name> unavailable`
when `systemctl` is absent), never a failure.

## Use

Take a snapshot before the trial starts any unit and another after the units are
put back, then `compare`. Any diff is a restore failure. Note: a snapshot taken
while `weston` runs differs by design (state, holders, socket).

## Test

`sh scripts/weston-units-snapshot.test.sh` fakes `systemctl` and `/proc` with a
PATH stub and a fixture root: SAME, changed unit state, missing unit, new DRM
holder, vanished socket, missing `systemctl`, missing root.
