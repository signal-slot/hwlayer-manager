# stm32mp257-session-run.sh

One-pass session runner for the STM32MP257F-DK, modelled on
`rk3588-session-run.sh`. It stops the Weston session only for the run and
always starts it again.

```sh
BOARD_SSH=<ssh target> scripts/stm32mp257-session-run.sh --out DIR \
    --bin target/aarch64-unknown-linux-gnu/release/examples/twoplane \
    --cmd "./twoplane /dev/dri/card0 --swap-z" \
    --cmd "./probe /dev/dri/card0"
scripts/stm32mp257-session-run.sh --dry-run --out DIR --bin FILE --cmd "..."
```

Options: `--bin FILE` (repeatable), `--cmd "LINE"` / `--cmds FILE` (repeatable;
one command per line, `#` comments and blank lines skipped), `--out DIR`,
`--dry-run` (prints the plan; no ssh, no files written).

Environment: `BOARD_SSH` (required unless `--dry-run`; never printed or
written), `BOARD_SUDO` (optional prefix such as `sudo -n`, used for
`systemctl` and the commands), `RESTORE_TRIES` / `RESTORE_WAIT`
(is-active retries, default 5 and 1 s).

## Flow

1. Host UTC start time is written to `DIR/session.txt` (the board clock is not
   NTP-synchronised, so only host times are recorded).
2. The binaries are copied into a fresh `/tmp/stm32-session.*` directory.
3. `weston-graphical-session` and `seatd-weston` are stopped.
4. Each command runs in that directory; its stdout, stderr and `CMD-EXIT=` go
   to `DIR/NN-cmd.txt` under host-UTC headers. A failing command does not stop
   the rest; the script then exits non-zero.
5. On every exit (an `EXIT`/`INT`/`TERM` trap, also after a failed copy, a
   failed stop or a failed command) both services are started again and
   `systemctl is-active` must print `active` twice. The last line is
   `RESTORE: OK` or `RESTORE: FAIL` (also appended to `session.txt`).
6. The board directory with the binaries is removed.

Exit status is 0 only if all commands and the restore succeeded.

## Device rules encoded

No reboot, flashing, module load, or DRM, udev, seat or U-Boot change. Commands
mentioning `reboot`, `poweroff`, `modprobe`, `insmod`, `rmmod`, `udevadm`,
`fw_setenv`, `dd`, `mount`, `systemctl`, `rm`, `mv`, `/boot`, `/etc/udev`,
`/etc/seatd`, `/dev/mmcblk*`, `/sys/module` or the debugfs `crc/` files are
refused before anything runs. The runner is the only thing that touches the
two services.

After a run, check `RESTORE: OK`; on `RESTORE: FAIL` look at the board by hand.
No addresses or ids are written to any file.

## Test

`bash scripts/stm32mp257-session-run.test.sh` is offline: `ssh` is a PATH stub.
It checks the dry-run plan, the stop/start/remove order, collection of output,
that restore and cleanup run when a command fails, the `RESTORE: FAIL` case,
the refused commands and that `BOARD_SSH` is never written.
