# am62p-r5f-repeat-runs.sh

Repeat-run driver for R5F images on the Verdin AM62P. It runs one image N
times, with a reboot and a Torizon check around each run, and ends with a
reboot and a final Torizon check. It serves the M3-03 link-probe repeat
(five or more runs) and the readiness runs (three or more).

```
sh scripts/am62p-r5f-repeat-runs.sh [--board DEST] [--stopfile FILE] \
    IMAGE N REMOTEPROC [-- RUN-SCRIPT-OPTIONS]
```

The board address comes from `--board` or `AM62P_SSH_DEST` (from the lease).
It is never printed and never written to a file. `SSH` and `SCP` override the
commands (options allowed, split on spaces); `REPEAT_SLEEP` (default 5) and
`REPEAT_POLLS` (default 60) set the boot-wait poll. `TMPDIR` must be set.

Per run: reboot (`ssh DEST -- sudo -n systemctl reboot`; skipped before run 1
when the initial check shows the core offline), wait for
`am62p-torizon-check.sh --boot-id-before` to print `TORIZON UP`, scp
`am62p-r5f-run.sh` and the image (and the stopfile) to `/tmp`, compare
sha256, run `sudo -n sh /tmp/am62p-r5f-run.sh [options] /tmp/IMAGE REMOTEPROC`.

Results go to `$TMPDIR/am62p-repeat.XXXXXX` (printed as `RESULTS DIR`):
`run-<i>.log`, `run-<i>.exit` (the run script's exit code; 125 when the
reboot wait or the copy/sha256 check failed), `initial-check.log`,
`boot-<i>.log`, `final-check.log`. Copy what a report needs out of that
directory before the task ends.

Exit: 0 only if every run was set up and the final check printed
`TORIZON UP`; 1 otherwise (recover per `docs/am62p-torizon-recovery.md`);
2 usage. Run exit codes other than 125 do not change the driver's exit.

Test: `sh scripts/am62p-r5f-repeat-runs.test.sh` (fake ssh and scp; no device).
