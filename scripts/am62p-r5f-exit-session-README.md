# am62p-r5f-exit-session.sh

Host-side driver for the board cases that trigger the exits of
`scripts/am62p-r5f-run.sh` not yet seen on the Verdin AM62P: HUP (exit 129),
INT (130) and TERM (143) during a run, a stop file whose unbind fails, and a
short `--timeout`. It is POSIX sh. It was only run against a fake ssh
(`scripts/am62p-r5f-exit-session.test.sh`); no board run exists.

```
sh scripts/am62p-r5f-exit-session.sh --image ELF --remoteproc N \
    [--fail-stopfile FILE] [--stopfile FILE] [--signal-after SECS] \
    [--run-secs SECS] [--out DIR] [--cases hup,int,term,unbind-fail,timeout] [DEST]
```

- The board address is the `DEST` argument or `AM62P_SSH_DEST`. It is never
  printed and never written to a file.
- `SSH` and `SCP` (defaults `ssh`, `scp`) can carry options. After a reboot
  the driver polls `scripts/am62p-torizon-check.sh` (`EXIT_SESSION_TRIES`,
  default 40, every `EXIT_SESSION_SLEEP` seconds, default 10) with
  `--boot-id-before`, so only a new boot counts.
- Per case: reboot (not before the first case), scp of the run script, image
  and stop file to the board's `/tmp/am62p-exit-session`, the run started as
  `ssh DEST -- sudo -n sh -c '... exec sh am62p-r5f-run.sh ...'`, the signal
  sent by a second ssh after `--signal-after` seconds (default 15; the run
  uses `--run-secs` 120 so it is still going), then `CASE.rc` (exit code of
  the run) and `CASE.out` (its output lines) in the results directory below
  `$TMPDIR`.
- `unbind-fail` runs only with `--fail-stopfile`, a stop file you chose so
  that its `unbind` is expected to fail (this driver does not invent one).
  The `timeout` case uses `--timeout 1`. Exit codes that differ from the
  expected one are printed as `DIFF`; they are findings, not driver errors.
- The driver always ends with a reboot and `am62p-torizon-check.sh`; its last
  line is that verdict, also when a case failed or the driver got a signal.
  Exit 0 only on `TORIZON UP`, 1 otherwise, 2 usage. This is the owner rule
  for board sessions (see `docs/am62p-torizon-recovery.md`).
