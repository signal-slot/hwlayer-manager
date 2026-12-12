# am62p-r5f-exit-session.sh

Host-side driver for the board cases that trigger the exits of
`scripts/am62p-r5f-run.sh` not yet seen on the Verdin AM62P. The case order
is the safe order of `docs/am62p-r5f-exit-paths-source.md`. It is POSIX sh. It
was only run against a fake ssh (`scripts/am62p-r5f-exit-session.test.sh`); no
board run exists.

```
sh scripts/am62p-r5f-exit-session.sh --image ELF --remoteproc N \
    [--fail-stopfile FILE] [--stopfile FILE] [--signal-after SECS] \
    [--run-secs SECS] [--out DIR] \
    [--cases unbind-fail,bad-image,hup,int,term,exit4] [DEST]
```

## Cases, in the default order

| Case | What it does | Expected | After it |
|---|---|---|---|
| `unbind-fail` | run with `--fail-stopfile` (a stop file you chose whose `unbind` fails, e.g. `unbind <driver> uevent`; the driver invents none). Skipped without it | exit non-zero (1 or 4) | core stays offline: the run script's `restore`, no reboot |
| `bad-image` | image is a text file made under a `mktemp` directory (never a file of the repository) | exit 1 and `start: write failed` in the output | core stays offline: `restore`, no reboot |
| `hup`, `int`, `term` | a normal run (`--run-secs`, default 120), the signal sent to the script's `sh` by a second ssh after `--signal-after` seconds (default 15) | 129, 130, 143 | **reboot and Torizon check**, so one signal per boot |
| `exit4` | during the run, after `--signal-after` seconds, a read-only bind mount of a small `/tmp` file over the `firmware_class` path attribute (the injection of the note) | 4 | reboot and Torizon check |
| `timeout` (opt-in) | `--timeout 1`; expects **0**, labelled `timeout not reachable with an image that starts at once`; the expiry itself is covered only by the host test `scripts/am62p-r5f-run-signals.test.sh` | 0 | reboot and Torizon check |

Why `timeout` cannot expire: the run script waits for the remote core to read
`running` after `start`, and `--timeout` bounds only that wait. A successful
`start` write returns after `running`, so with an image that starts at once
(the hello image) the core reads `running` on the first poll and the script
ends 0. The exit-paths report of 2026-12-12 observed this on the board (exit
1 was not seen). Only an image that never reaches `running` could expire it,
and none is known that is safe. A non-zero exit here would be a DIFF.

`exit4` is a fault injection, not a natural run. If the mount is refused the
case prints `CASE exit4 EXIT <rc> NOT-CAUSED not caused: <reason>` and nothing
is claimed. Cases run in the order given in `--cases`; per case the summary
line is `MATCH` or `DIFF want ...` (a DIFF is a finding, not a driver error).

## Rules

- The board address is the `DEST` argument or `AM62P_SSH_DEST`. It is never
  printed and never written to a file.
- `SSH` and `SCP` (defaults `ssh`, `scp`) can carry options. After a reboot
  the driver polls `scripts/am62p-torizon-check.sh` (`EXIT_SESSION_TRIES`,
  default 40, every `EXIT_SESSION_SLEEP` seconds, default 10) with
  `--boot-id-before`, so only a new boot counts.
- Per case: scp of the run script, image and stop file to the board's
  `/tmp/am62p-exit-session`, the run started as
  `ssh DEST -- sudo -n sh -c '... exec sh am62p-r5f-run.sh ...'`, then
  `CASE.rc` and `CASE.out` in the results directory below `$TMPDIR`.
- The driver always ends with `am62p-torizon-check.sh` (after a reboot if the
  core may still be running); its last line is that verdict, `TORIZON UP`
  when the board is on Torizon, also when a case failed or the driver got a
  signal. Exit 0 only on `TORIZON UP`, 1 otherwise, 2 usage. This is the owner
  rule for board sessions (see `docs/am62p-torizon-recovery.md`).
