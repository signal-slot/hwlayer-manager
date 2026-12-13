# am62p-a53-producer-session

`am62p-a53-producer-session.sh` runs the board session of the A53 producer
test (design `docs/m3-03-a53-producer-design.md`, section 10 step 3) from the
host: an R5F image runs through `am62p-r5f-run.sh` while a static aarch64
producer runs on the A53. The session never touches DRM, udev, seat, the
device tree or U-Boot, and leaves nothing on the board outside `/tmp`.

```sh
export AM62P_SSH=<destination from the lease>
sh scripts/am62p-a53-producer-session.sh run [--delay S] [--out DIR] \
    [--remoteproc N] [--run-secs S] [--stopfile FILE] IMAGE PRODUCER -- ADDR ARGS...
sh scripts/am62p-a53-producer-session.sh restore
```

The ssh destination comes only from `AM62P_SSH`; it is never read from a
file, printed or written. `SSH` and `SCP` override the commands (defaults
`ssh`, `scp`; the script adds `-o BatchMode=yes`).

## run

1. Make `/tmp/am62p-a53-producer-session` (override with `AM62P_SESSION_DIR`,
   which must be under `/tmp`), mode 700, replacing an older one.
2. Copy into it: the image (under its own name), `PRODUCER` (as `producer`,
   made executable), `scripts/am62p-r5f-run.sh` and, with `--stopfile`, the
   stop file.
3. Start `sudo -n sh .../am62p-r5f-run.sh --run-secs S --log .../run.log IMAGE N [STOPFILE]`
   in the background on the board (`--run-secs` default 60, `--remoteproc`
   default 0); its output goes to `run.out` and its exit status to `run.exit`.
   The ssh that starts it stays open in the background on the host until the
   run ends, because Torizon's logind kills a session's processes when the
   session closes (observed 2026-12-13: a remote `&`, also under `setsid`,
   did not survive). The script waits until `run.out` exists before step 4.
4. Wait `--delay` seconds (default 5), then run `sudo -n .../producer` with
   everything after `--` passed verbatim (each argument quoted for the remote
   shell); stdout and stderr go to `producer.out`.
5. Poll until `run.exit` exists (`SESSION_POLLS` polls of `SESSION_SLEEP`
   seconds, defaults 120 and 2), then copy `run.log`, `run.out`, `run.exit`,
   `producer.out` and `producer.exit` into the output directory
   (`--out`, default a new directory below `$TMPDIR`; it is printed as `OUT`).
   The producer's exit status is also saved as `producer.status`.
6. Print `RUN-EXIT <n>` (`timeout` if the run script had not ended) and
   `PRODUCER-EXIT <n>`. Exit 0 only if both are 0, else 1; 2 is usage.

The run script leaves the core running after the image started, so the
board needs a reboot before the next image. `run` does not reboot.

## restore

Run it at the end of every session, also after a failed run. It runs
`am62p-r5f-run.sh restore` on the recorded state file if one exists, removes
the session directory and the run script's state directory under `/tmp`,
reboots with `sudo -n systemctl reboot`, then loops
`scripts/am62p-torizon-check.sh --boot-id-before` until it prints
`TORIZON UP` (at most `SESSION_POLLS` polls). Exit 0 and a last line
`TORIZON UP` on success; exit 1 after the timeout, in which case recover
per `docs/am62p-torizon-recovery.md`. This is the owner's rule: the board is
back on its Torizon chain, confirmed over ssh, before the task ends.

## Test

```sh
sh scripts/am62p-a53-producer-session-dryrun.test.sh
```

A fake `ssh` and `scp` on `PATH` check the command sequence (setup, copies,
background run, producer with verbatim arguments, collection), the exit
statuses, the restore path including a Torizon that does not come back, that
the destination is not in any output or file, and that every board path in a
command is under `/tmp` and no command names DRM, udev, seat, device-tree or
U-Boot tools. It tests no board behaviour. `scripts/check-all.sh` has an
explicit list of script tests and does not pick this one up; run it by hand.
