# display-guard

Stop a display manager or compositor only for a board run, then show it
active again. It serves the board rule that Weston (or another display client
stopped to take DRM master) is started again and confirmed active before a
task ends; see `docs/imx95-board.md` and `CONTRIBUTING.md`. Run it on the
board; POSIX sh. It manages systemd units with `systemctl`; on a board without
`systemctl` it manages a fixed list of SysV init scripts instead (see
[Without systemd](#without-systemd)).

    sh display-guard.sh [--wait N] detect
    sh display-guard.sh [--wait N] stop STATEFILE
    sh display-guard.sh [--wait N] restore STATEFILE
    sh display-guard.sh [--wait N] run [--drm-master] STATEFILE -- CMD...

## Options and commands

- `--wait N`, `--wait=N`: seconds `restore` waits for each unit to become
  active after starting it (and, for an init script, `stop` waits for its
  process to end). Whole number, default 15. It must come before the
  command; a missing or non-numeric value is a usage error (exit 2).
- `detect`: print each active display unit, one per line. With systemd the
  candidates are a fixed list: display-manager, gdm, gdm3, lightdm, sddm, lxdm, xdm, greetd,
  weston-graphical-session, weston, cage, cog, sway, plasma-kiosk, kiosk and
  seatd-weston (all `.service`). A unit
  counts when `systemctl is-active` says `active`.
STATEFILE must be an absolute path under `/tmp` (no `..` component); any other
path is refused with exit 2. Copying the script with `scp` drops the execute
bit: run it with `sh display-guard.sh ...` or `chmod +x` it first.

- `stop STATEFILE`: stop each active unit. STATEFILE is named by the caller
  (under `/tmp` on the board). Each unit is written to STATEFILE before it is
  stopped, so a half-failed stop is still restored. Prints
  `DISPLAY-GUARD stopped <unit>` or `DISPLAY-GUARD stop-failed <unit>` per
  unit, or `DISPLAY-GUARD none` (with an empty STATEFILE) when nothing was
  active. Units are stopped in list order, so `weston-graphical-session` and
  `weston` go before the seat daemon `seatd-weston`.
- `restore STATEFILE`: `systemctl start` every recorded unit, in the reverse
  of the stop order (`seatd-weston` before the compositor), then wait up to
  `--wait` seconds for each to be active. Prints
  `DISPLAY-GUARD restored <unit> active` or
  `DISPLAY-GUARD restore-failed <unit> <state>` per unit. An empty STATEFILE
  prints `DISPLAY-GUARD none`. A missing STATEFILE prints
  `DISPLAY-GUARD no-state-file`. Without `systemctl`, init scripts are started
  instead, and an empty or missing STATEFILE prints the `no-systemd` line (see
  [Without systemd](#without-systemd)).

- `run [--drm-master] STATEFILE -- CMD...`: run CMD. `--` and a command are
  required (usage error, exit 2, otherwise). Without `--drm-master` nothing is
  stopped or written: CMD runs and its exit status is returned. With
  `--drm-master` the active units are recorded in STATEFILE and stopped (as
  `stop`, same `DISPLAY-GUARD stopped` / `none` lines), CMD runs, and on every
  exit path (CMD succeeds or fails, a failed stop, SIGINT, SIGTERM, SIGHUP;
  a CMD still running is killed first) the units are started again as `restore`
  does, printing the `restored` / `restore-failed` lines. The exit status is
  CMD's, 128+signal after a signal, 1 if the stop failed, and 70 (with
  `display-guard: FAILED: display not restored; ...` on stderr) if a unit did
  not come back, whatever CMD returned. As with `restore`, `restored ... active`
  means only that the unit is active, not that the display works.

## Without systemd

If `systemctl` is not on `PATH` (a board without systemd), the guard looks
at a second fixed list of SysV init scripts in `/etc/init.d`, each with the
process it starts. Today it holds one entry, `S49weston` (process `weston`),
the Forlinx OK3572-C Buildroot image's compositor. An entry is active when
the script is executable and `pidof weston` finds the process. It is
recorded as `init.d/S49weston`, stopped with `S49weston stop` (then the guard
waits up to `--wait` seconds for the process to end, else `stop-failed`) and
restored with `S49weston start`, detached with `setsid` and its output sent to
`/dev/null`; restore waits for the process, checks it again a second later,
and prints the same `restored` / `restore-failed` lines as for units.

Restore acts only on listed names. A STATEFILE line is started and checked
only when it is exactly one of the systemd candidates or `init.d/<script>`
with `<script>` in the init-script list; any other line (an unlisted unit, an
unlisted script, a name with `/` or `..`) is skipped with
`display-guard: ignoring unlisted entry ...` on stderr. A STATEFILE under
`/tmp` can be written by any user, so its contents never choose what runs as
root.

If no listed init script is active either (none is installed and executable,
or its process is not running), `detect` prints nothing and `stop` prints
`DISPLAY-GUARD no-systemd: units not managed` instead of
`DISPLAY-GUARD none`, because `none` means "looked, nothing was active". It
still writes an empty STATEFILE. `restore` prints the same line whenever
STATEFILE records no listed `init.d/` entry, including an empty or missing
STATEFILE. A recorded entry is started and checked as above, and
`restore-failed` is printed when it does not come back. The `no-systemd` line
comes with exit status 0, so `board-scenarios.sh` and `board-run-bundle.sh`
carry on; `run --drm-master` prints it from both its stop and its restore step.
Read the line as "display state
not managed", not as "display confirmed active". Other init scripts and init
systems are not supported.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | `detect` finished; `stop` stopped everything or found nothing; `restore` found every unit active, or an empty STATEFILE; without `systemctl`, also the `no-systemd` cases above |
| 1 | `stop`: a stop command failed; `restore`: a unit was not active after the wait |
| 2 | usage error (bad or missing `--wait`, missing STATEFILE argument, unknown command, STATEFILE not writable) or `restore` with a missing STATEFILE (with `systemctl`) |

With `systemctl`, a missing state file is exit 2, not success: nothing can be
shown to be active again. Without `systemctl` it is the `no-systemd` line and
exit 0, which shows nothing about the display either.

## What it does and never does

On the board it runs only `systemctl is-active`, `stop` and `start`, on units
that were already active (without systemd: the listed init scripts' `stop` and
`start`, and `pidof`). It never enables, disables, masks or edits units,
and never touches DRM, udev or seat configuration. It does not decide that
restoring is enough: the board task still confirms the display is active
before it ends, and treats exit 1 or 2 from `restore` as a failure to report.

## Test

`sh scripts/display-guard.test.sh` runs the script on the host against a mock
`systemctl` on `PATH`, and for the init-script path against a stub
`S49weston` and `pidof` (`DISPLAY_GUARD_INITDIR` points the guard at the stub
directory; it is meant for the test only). It needs no systemd and no board.
