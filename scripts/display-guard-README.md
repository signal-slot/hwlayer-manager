# display-guard

POSIX `sh` helper that stops a display manager or compositor only for a board
run and shows it active again afterwards. Claims below are *read from source*
(`display-guard.sh`, `display-guard.test.sh`) unless marked otherwise; nothing
here is a board observation.

```
sh scripts/display-guard.sh [--wait N] detect
sh scripts/display-guard.sh [--wait N] stop STATEFILE
sh scripts/display-guard.sh [--wait N] restore STATEFILE
sh scripts/display-guard.test.sh
```

It runs on the board (it calls `systemctl`). The caller names STATEFILE, for
example a file under the run's scratch directory on the board.

## Typical use

```
sh display-guard.sh stop "$STATE"       # before the run
# ... board run that needs DRM master ...
sh display-guard.sh restore "$STATE"    # after the run, also on failure
```

Always call `restore` and read its output and exit code; a run is not finished
until it reports every unit `active`.

## Which services it handles

A fixed candidate list (read from source): `display-manager.service`,
`gdm.service`, `gdm3.service`, `lightdm.service`, `sddm.service`,
`lxdm.service`, `xdm.service`, `greetd.service`, `weston.service`,
`cage.service`, `cog.service`, `sway.service`, `plasma-kiosk.service`,
`kiosk.service`. A unit counts only when `systemctl is-active` prints
`active`. Anything else, including units not in the list, is left alone.

## Commands

- `detect`: print each active candidate, one per line. Always exits 0.
- `stop STATEFILE`: truncate STATEFILE, then for each active unit append its
  name to STATEFILE *before* running `systemctl stop`, so a half-failed stop is
  still restored. Prints `DISPLAY-GUARD stopped <unit>` or
  `DISPLAY-GUARD stop-failed <unit>` per unit. If nothing was active it prints
  `DISPLAY-GUARD none` and leaves an empty STATEFILE.
- `restore STATEFILE`: `systemctl start` every recorded unit, then poll
  `systemctl is-active` once a second per unit, for up to `--wait` seconds
  (default 15, whole number). Prints `DISPLAY-GUARD restored <unit> active` or
  `DISPLAY-GUARD restore-failed <unit> <state>` (`unknown` if no state was
  printed). An empty STATEFILE prints `DISPLAY-GUARD none`.

## How it proves the service is back

Only by asking systemd: after the start, `systemctl is-active <unit>` must
print `active` within the wait. The `restored ... active` line is that proof.
It does not check that a picture is on the screen; judge that separately (for
example with a KVM picture). `restore-failed` carries the last state seen.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | `detect` done; `stop` stopped every unit or found none; `restore` found every unit active, or the STATEFILE was empty |
| 1 | `stop`: at least one `systemctl stop` failed; `restore`: at least one unit not active within the wait |
| 2 | usage error (missing STATEFILE, bad `--wait`, unknown command, STATEFILE not writable) or `restore` with a missing STATEFILE (`DISPLAY-GUARD no-state-file`) |

A missing STATEFILE is exit 2, not success, because nothing can then be shown
to be active again. Diagnostics for exit 2 go to stderr as `display-guard: ...`.

## What it never does

It only runs `systemctl is-active`, `stop` and `start`, and only on units that
were active before. It never enables, disables, masks or edits units, and it
never changes DRM, udev or seat configuration. The test asserts that no other
`systemctl` verb is used (mocked).

## Test

`display-guard.test.sh` puts a mocked `systemctl` on `PATH` (one state file per
unit; no systemd, no board) and covers: nothing active, two active plus one
inactive, a unit that never comes back (`restore-failed`, other units still
restored), missing and empty STATEFILE, and bad usage. It prints
`display-guard tests passed`.

## Board use

Dated observations of `stop` and `restore` on a board are in the board
reports (for example `docs/imx8mp-x2-board.md`, 2026-11-28), not here. This
README makes no claim about how any particular board's display stack behaves.
