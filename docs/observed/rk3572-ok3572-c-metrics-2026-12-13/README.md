# Raw logs: OK3572-C (RK3572) board-metrics session, 2026-12-13

Page: [../rk3572-ok3572-c-metrics-2026-12-13.md](../rk3572-ok3572-c-metrics-2026-12-13.md).
These files sit outside the milestones; nothing here counts toward M1, M2 or M3.

Kept as [docs/board-raw-log-hygiene.md](../../board-raw-log-hygiene.md) asks:
plain text only, no addresses, host names, serials, MACs, UART paths, ssh
user names or session directory names. Every file was read once before the
commit; nothing needed removing (the board-side scripts print none of these,
and no `uname -a`, `dmesg` text, prompt or KMS dump was kept), so
`scripts/scrub-kms-dump.py` had nothing to work on.

**How these files were copied back (finding of the session).** The copy-back
command (`scp` with a brace pattern) failed under the SFTP mode of `scp`, and
the same command line then removed the session directory, so no file was
copied by `scp`. Every file below had been printed in full with `cat` over
ssh during the session; the files here were rebuilt from that printed output.
The three files whose size the board listed match it byte for byte
(`run-1.log` 469, `run-1.proc` 35, `summary.txt` 55 bytes). `sampler.sh` is
the host original that was copied to the board (compared with the board copy
before the removal: identical).

| File | What it is | Where it came from |
|------|------------|--------------------|
| `before.txt` | `sh display-state.sh snapshot` at step 2 | board, 18:13:22Z |
| `holders-before.txt` | `sh drm-holders.sh` at step 2 | board, 18:13:28Z |
| `drm-info.txt` | `sh drm-info.sh` at step 2 | board, 18:13:31Z |
| `context.txt` | `sh cpu-clock-context.sh` at step 4 | board, 18:13:31Z |
| `sampler.sh` | the step-5 sampler adapter (passed with `-s`) | host, copied to the session directory |
| `run-1.log` | log of run 1 written by `board-metrics-run.sh` (exit 2) | board, 18:13:39Z |
| `run-1.proc` | adapter output for run 1: only the adapter line, the process was gone before `proc-sample.sh` started | board |
| `run-1.hwm` | VmHWM samples of run 1: empty, same reason | board |
| `summary.txt` | `board-metrics-run.sh` summary plus the `exit=` line of the runbook | board |
| `after.txt` | `sh display-state.sh snapshot` at step 10 | board, 18:13:52Z |
| `compare.txt` | `sh display-state.sh compare before.txt after.txt` output (none) and its exit code | board |
| `holders-after.txt` | `sh drm-holders.sh` at step 10 | board, 18:13:57Z |
| `restore.log` | step 10 commands and their printed outputs | board, 18:13:52Z to 18:14:51Z |
| `kernel-messages.log` | serial console bytes received (read only) and `dmesg` line counts | console and board |
| `run-1.check-cetrace.log` | `sh scripts/check-cetrace-log.sh run-1.log 300` | host |

Only `run-1.log` is an `m2scene` run log; run 1 exited 2 and
`board-metrics-run.sh` stopped there, so there is no run 2 or 3. The other two
`*.log` files are session logs (console and restore). No `.metrics.txt`,
`.extra.txt` or `.interval.txt` file exists: the log failed the CETRACE check
and was not converted (runbook step 8).
