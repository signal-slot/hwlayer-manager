# liftoff-board-run.sh

One-pass session runner for the real-device libliftoff cross-check (`tools/liftoff-crosscheck`, `real` mode). It copies the two static aarch64 binaries and a frame file to the board, runs libliftoff's TEST_ONLY allocation (`driver_real`) and then `liftoff-crosscheck real` against the real DRM device, fetches the outputs and puts the display back as found. Style and safety rules follow `scripts/vc4-hvs-session-run.sh`.

## Usage

```sh
BOARD_SSH='<ssh options and target>' [BOARD_SUDO='sudo -n'] \
scripts/liftoff-board-run.sh [--dry-run] --bin-dir DIR --frames FILE.xcheck \
    --device /dev/dri/cardN --out DIR [--iterations N] [--display-unit NAME] \
    [--timeout-ns N]
```

- `BOARD_SSH` (environment, not needed for `--dry-run`): the ssh target and options, split on whitespace. It is never written to the output files; every word of it (and the host part of `user@host`) is replaced by `<board>`; the user part of `user@host` is replaced only where it stands alone (bounded by line ends or by characters outside `[A-Za-z0-9_.-]`), so a short user name never rewrites part of a longer token such as `alpha-pixel`. The captured text also goes through `scripts/redact-board-log.sh` (IP, MAC, serial, tty, host). Check the outputs with `scripts/check-no-board-secrets.sh` before committing anything.
- `BOARD_SUDO` (optional): prefix for the DRM commands and for the unit stop/start when the login is not root.
- `SSH_BIN` (optional): the ssh program, default `ssh`; the host test sets it to a fake.
- `LIFTOFF_BOARD_WAIT` (optional): seconds to wait for the unit to be active again, default 15.
- `--bin-dir DIR`: must hold `driver_real` and `liftoff-crosscheck`, both static aarch64.
- `--frames FILE.xcheck`: the frame list; copied to the board as `frames.xcheck`.
- `--device /dev/dri/cardN`: the DRM device on the board; any other form is refused with exit 2.
- `--iterations N`: timing repetitions passed to `liftoff-crosscheck`, default 10.
- `--display-unit NAME`: the systemd unit of the board's compositor (for example `weston`; `.service` is added when there is no suffix). Optional. Without it nothing is stopped; the run then needs a device that is not held by a DRM master.
- `--timeout-ns N`: optional, decimal and positive; anything else is refused with exit 2. Passed unchanged to `driver_real` as `--timeout-ns N` (libliftoff's per-frame TEST_ONLY time limit, `tools/liftoff-crosscheck/c/real/PROTOCOL-real.md`; without it driver_real's default of 60 s applies). It is not given to `liftoff-crosscheck`. It shows in the `--dry-run` command line and in `header.txt`.
- `--out DIR`: result directory.
- `--dry-run`: validates the arguments and prints the commands with `ssh <board>`; runs no ssh, creates nothing.

## What it does

1. `mktemp -d /tmp/liftoff-board.XXXXXX` on the board; copies the binaries, the frames and `display-guard.sh` there with `tar` over ssh.
2. Records the display state: `uname -r`, the units `display-guard.sh detect` lists, `systemctl is-active` of the given unit and the first mode line of every connected connector from sysfs (read only).
3. Stops the display unit only if it was given and active.
4. `driver_real --device D frames.xcheck > liftoff.out`, then `liftoff-crosscheck real frames.xcheck --device D --liftoff liftoff.out --iterations N --out result.txt`. The second step runs only if the first exited 0.
5. Fetches `result.txt`, `liftoff.out`, `driver.err` and `crosscheck.err` into `OUT`, redacted, plus `header.txt` (host-UTC date, kernel, device, iterations, and `timeout_ns=<N>` or `timeout_ns=default`) and `summary.txt`.
6. Starts the unit again if the runner stopped it and confirms it with `systemctl is-active`; removes the `/tmp` directory and checks it is gone. An `EXIT` trap does this on every failure and on INT/TERM/HUP too.

The last lines are verdicts:

```
restore: ok|FAILED     the unit is active again (if it was stopped) and the work directory is gone
run: ok|FAILED         both programs exited 0 and result.txt and liftoff.out were fetched
```

Exit status: 0 both ok; 1 the run failed (restore ok); 2 usage error; 3 restore failed or the copy failed.

## What it never does

No reboot, no module loading, no change to DRM, udev, seat or boot configuration, no touch of M7 or SM. The only remote commands are `mktemp`, `tar`, `chmod` of the two binaries, `uname -r`, `display-guard.sh detect`, `systemctl is-active|stop|start` of the single given unit, sysfs reads, the two programs, `cat` of the four output files and `rm -rf` of its own directory. Whether a display unit may be stopped on a given board is decided by that board's rules (for the i.MX95 `docs/imx95-board.md`); the runner stops nothing unless `--display-unit` is passed.

## Tags

The host test (`scripts/liftoff-board-run.test.sh`) runs the script against a fake ssh only, including the failure paths (driver failure, crosscheck failure, SIGTERM, unit that does not come back). The runner has not been run on a board; anything it captures becomes *observed* only in the dated report that quotes it.
