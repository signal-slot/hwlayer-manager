# am62p-tidss-rebind

`am62p-tidss-rebind.sh` tests, from the host over ssh, whether a tidss
unbind/bind on the A53 of a Verdin AM62P (Torizon, Linux tidss) brings the
display back without a reboot. It is for the board session "does an
unbind/bind bring the display back". It has not been run on a board.

```sh
AM62P_SSH_DEST=<destination from the lease> sh scripts/am62p-tidss-rebind.sh --dry-run
AM62P_SSH_DEST=<destination from the lease> sh scripts/am62p-tidss-rebind.sh -o <dir> [--stop-unit UNIT]...
```

Options: `--dry-run` prints every remote command as `DRYRUN [name] ...` and runs
none (no ssh, no destination needed); `-o DIR` saves the raw output of each
remote step as `DIR/<step>.txt`; `--stop-unit UNIT` (repeatable) runs
`systemctl stop UNIT` before the unbind, for the display user (for example the
Torizon weston container's service). Nothing is stopped by default and
nothing is restarted afterwards; the session does that. `--timeout SEC`
(default 15) limits each write to the driver files (uses `timeout` on the
board if present); `--wait SEC` (default 2) is the pause between unbind and
bind and after bind. `SSH` overrides the ssh command (default `ssh`, with
`BatchMode` and a connect timeout added).

The destination comes from the lease (argument or `AM62P_SSH_DEST`); it is
never stored in a file and never printed.

Steps: (1) list `/sys/bus/platform/drivers/tidss/` and take the one device
link (not `module`; no bus address is hard-coded; zero or several is a
failure); (2) record dmesg tail, `/sys/class/drm/card*-*/status` and
`enabled`, `modetest -c/-p` if present, and the holders of `/dev/dri/card*`
(`fuser`, else `lsof`); (3) the optional stops; (4) write the name to
`unbind`, wait, write it to `bind`; (5) record the same state again and the
dmesg lines since the unbind; (6) print the verdict lines:

```
REBIND UNBIND ok|FAIL
REBIND BIND ok|FAIL
REBIND CONNECTOR <name> <status>      one per connector after the bind
```

plus `REBIND DMESG <line>` (first 80 lines since the unbind). Exit 0 if both
steps succeeded (or on a dry run), 1 otherwise, 2 on usage errors.

Guards: it never reboots, never touches the boot chain or bootloader, and
never loads or unloads a module; the only writes are the two driver files.
A connector status of `connected` after the bind is the evidence of
recovery; a photo and the DSS registers (`am62p-dss-regdump.sh`) are still
needed to say the picture is back. If it does not recover, the session
decides about the reboot, then confirms with `am62p-torizon-check.sh`.
Raw output (dmesg) is not scrubbed: run `check-no-board-secrets.sh` before
quoting it in a page.

Test: `sh scripts/am62p-tidss-rebind.test.sh` (host only, stub ssh).
