# Runbook: exit-paths session on the Verdin AM62P MCU R5F (`am62p-r5f-run.sh` exits not yet seen)

**This runbook is a procedure, not a result.** No board was used to write it, and nothing in it was run or measured. It says what to do in the one board session that triggers the exits of [`scripts/am62p-r5f-run.sh`](../scripts/am62p-r5f-run-README.md) that [the unbind run report](am62p-r5f-unbind-run-report-2026-12-12.md) lists as not caused, and how to write the report. Every statement of what a case "should" do is an expectation from [the exit-paths source note](am62p-r5f-exit-paths-source.md), where it is itself read from the script or inferred, and not measured. The report of the session writes the real date and the real outcome; this runbook is a procedure and has no observed figure of its own, with one exception: the paragraph on SIGINT to a backgrounded run carries observed figures, each dated 2026-12-12 and tagged as observed.

Tags: **read from source** = stated in the linked file; **inferred** = follows from the linked files, not shown by a run; **observed `<date>`** = shown by a run on the session date (only the report may use it); **not caused / not measured: `<reason>`** = not shown.

Sources, all merged: [exit-paths source note](am62p-r5f-exit-paths-source.md) (case order, how each exit is caused or why it is not); the driver [`am62p-r5f-exit-session.sh`](../scripts/am62p-r5f-exit-session-README.md); the run script [README](../scripts/am62p-r5f-run-README.md) (exit codes); [`check-am62p-r5f-exit-paths-report.sh`](../scripts/check-am62p-r5f-exit-paths-report-README.md); [`check-torizon-final.sh`](../scripts/check-torizon-final-README.md); [`am62p-torizon-check.sh`](../scripts/am62p-torizon-check-README.md); [Torizon recovery](am62p-torizon-recovery.md). Related runbooks: [readiness](am62p-r5f-readiness-runbook.md), [link-probe repeat](am62p-r5f-linkprobe-repeat-runbook.md).

## Rules for the session

- **Owner rule.** Before the session ends, the board is back on its Torizon boot chain and `scripts/am62p-torizon-check.sh` has printed **`TORIZON UP`** over ssh. This holds on every path out of the session: a case that failed, a reboot wait that ran out, a driver that got a signal. The driver ends with that check by itself and its last output line is the verdict; if that line is anything else, follow [Torizon recovery](am62p-torizon-recovery.md) (reboot with a plain `reboot`, poll the check) and report the board as not recovered rather than claim it.
- **No addresses in files.** The ssh destination comes from the lease as `$AM62P_SSH_DEST`. Never write an address, host name, IP, serial number or UART path into the report, a log excerpt or a commit message; write `<board>`. Look at everything you paste, including `CASE.out`, before it goes into a file.
- The board is used by this session alone; board sessions run one after another.
- No U-Boot environment change, no eMMC boot-area write, no package install (read from source: recovery page, "Limits of this task"). The cases write only under `/tmp`, process signals, sysfs files of the run script, and (exit 4) one mount (read from source: source note, "Common setup").
- Do not edit `am62p-r5f-run.sh` during the session. A bug found by a run is a finding for the report; the fix is a separate change with `scripts/am62p-r5f-run.test.sh`.
- If the image does not build or the board is not reachable, the result is `needs environment` with the exact error; never "no changes".

## What the session can and cannot show

| Exit | How it is caused | Expectation (not measured) |
|---|---|---|
| failed unbind, status 1 | a stop file `unbind <driver> uevent`: no device is unbound, the entry never goes away | status 1, `FAIL unbind: uevent still bound to <driver>`; **the core stays offline** |
| bad image (extra, status 1) | IMAGE is a text file | `start: write failed`, status 1; core stays offline |
| 129, 130, 143 | a signal to the script's `sh` during the trace loop of a run that does not end early | the trap sets the status, `cleanup` runs, `restored:` line; core running |
| exit 4 | **an injected fault**: a read-only bind mount over the `firmware_class` path attribute during the run | status 4 if sysfs accepts the mount; otherwise **not caused** |
| `--timeout` expiry (status 1) | **not causable on the board** (a successful `start` write returns after `running`) | not caused on the board; branch covered by the host test |

State these in the report as they happened: `exit 4` is an injected fault, **not** a natural one; `--timeout` is **not caused on the board, branch covered on the host** (opt-in case `timeout` expects exit 0, labelled `timeout not reachable with an image that starts at once`; a non-zero exit there is the only DIFF and would be a finding). Not covered by this driver, record only if you see them: a signal during the stop-file step before the traps are installed (skips `cleanup`), and an ssh client killed without a pty (`SIGPIPE`, status 141, no `cleanup`). Both are findings of the source note, not session goals.

**A signal sent to a backgrounded run is lost for `INT`.** In the [exit-paths run report](am62p-r5f-exit-paths-run-report-2026-12-12.md) (the one place in this runbook with an observed figure, taken from that report): a script started with `&` from a non-interactive shell ignored `kill -INT`; four seconds later it was still copying (run 15, observed 2026-12-12). `HUP` and `TERM` work in that form, and the `TERM` ended that run with status 143 (observed 2026-12-12). The cause is that POSIX makes asynchronous lists ignore `SIGINT` when job control is off (inferred). So `sh ... & pid=$!; kill -INT $pid` **cannot produce 130**. The form that produces 130 is the one the driver uses: the run script in the foreground, started with `exec` under `sudo`, so `SIGINT` keeps its default and the trap sees it (read from source: `scripts/am62p-r5f-exit-session.sh`; observed 2026-12-12, run 12, status 130). Do not rewrite the driver's `exec` into a background job.

## A failed unbind leaves the core offline

The `unbind-fail` and `bad-image` cases stop before the start (read from source: source note, "A failed unbind"). The core is still `offline` afterwards, so **no reboot is needed** for them; the driver does not reboot after them. But a failed unbind has two consequences you must handle:

1. **The state file stays.** It was written before the stop file was applied, so the next run script start is refused with **exit 5** ("previous run not restored") until `restore` ran (read from source: run README, exit codes; source note, "A failed unbind").
2. **What restores it:** `sh /tmp/am62p-r5f-run.sh restore /tmp/am62p-r5f-run/state` on the board. It rebinds what the state file recorded as bound (for the `uevent` entry it finds the entry still present and prints `OK rebind: uevent (still bound)`), starts what it recorded as active, and removes the state file. A reboot clears everything as well, because nothing persistent was written (inferred). Whichever you use, check afterwards over ssh that the state file is gone and the core reads `offline`.

If the failed unbind named a **real** device (it should not; see "Choose the stop file"), the device stays unbound and the core offline until `restore` or the reboot.

## 1. Prepare (host)

1. Take the board lease; set `AM62P_SSH_DEST` to the destination it gives. Set `TMPDIR` to the task's own directory and make sure it exists (the driver stops with a usage error otherwise). Results go below it.
2. **Image.** Use the hello image of [`tests/board/am62p_r5f_hello`](../tests/board/am62p_r5f_hello/README.md), built from the image's Zephyr workspace as that README says. Do **not** use the link probe: it prints `RESULT` and ends the capture early, which leaves no window for a signal. The hello image never prints `RESULT`, so with `--run-secs 60` or more the trace loop runs the whole time (read from source: source note, "Common setup"; the claim about `RESULT` was checked there on 2026-12-12 by `grep`).
3. **Remoteproc index** `N` of the MCU R5F: read it from the board's remoteproc `name` files, read-only, the way the earlier run reports did.
4. **Choose the stop file for the failed unbind.** Over ssh, list the drivers of a bus with `ls /sys/bus/*/drivers/` and pick `<driver>` that exists on the board. Check that `/sys/bus/*/drivers/<driver>/` has the `uevent` and `unbind` entries (`ls` over ssh). Write a one-line file on the host, in a directory you made, never in the repository and never naming a console, network, storage or ssh-login device:
   ```
   unbind <driver> uevent
   ```
   `uevent` is not a device, so nothing is unbound (inferred). Do not use a UART, Ethernet or USB-network device, eMMC or SD controller, or anything the ssh login depends on. If you also want a normal stop file for the other cases, pass it as `--stopfile`.
5. Run the driver's own host test first (no board): `TMPDIR=<existing dir> sh scripts/am62p-r5f-exit-session.test.sh` and `sh scripts/am62p-r5f-run.test.sh`.
6. Read `/proc/sys/kernel/random/boot_id` is done by the driver; you do not need to. Do not write the id into any file (`BOOT_ID` lines in the report carry only `<omitted>`).

## 2. Run the session (host drives the board)

One invocation, cases in the order of the source note (safe cases first; cases that start the core need a reboot after them and get one from the driver):

```sh
cd <repo>
TMPDIR=<existing dir> sh scripts/am62p-r5f-exit-session.sh \
    --image <hello.elf> --remoteproc <N> \
    --fail-stopfile <stopfile with unbind <driver> uevent> \
    --run-secs 60 --signal-after 15 \
    --cases unbind-fail,bad-image,hup,int,term,exit4 \
    "$AM62P_SSH_DEST"
```

- `--run-secs` must be 60 or more; `--signal-after` (default 15) must be well inside it so the signal or the mount lands in the trace loop, after the `trace:` line. The driver's own default `--run-secs` is 120.
- The destination may instead be given by `AM62P_SSH_DEST` alone. `SSH` and `SCP` can carry options. After a reboot the driver polls `am62p-torizon-check.sh` with `--boot-id-before` (`EXIT_SESSION_TRIES` times, default 40, every `EXIT_SESSION_SLEEP` s, default 10), so only a **new** boot counts.
- Add `timeout` to `--cases` only to record that `--timeout 1` is not reachable on the board: it expects exit 0 (labelled not reachable), and a non-zero exit is a DIFF and a finding. The expiry itself is host-covered.
- Do not start a second driver or run the script by hand while it runs.
- If a case needs a re-run (for instance the mount was refused), run the driver again with `--cases <that case>`; it reboots first as needed.

### Read the output

Per case the driver prints one summary line:

| Line | Meaning |
|---|---|
| `CASE <name> EXIT <rc> MATCH` | the status equals the expected one |
| `CASE <name> EXIT <rc> DIFF want <...>` | a different status: **a finding, not a driver error**; report it as seen |
| `CASE <name> EXIT <rc> NOT-CAUSED not caused: <reason>` | the cause could not be set up (e.g. the mount was refused); claim nothing |
| `CASE <name> SKIPPED <reason>` | not run (e.g. `unbind-fail` without `--fail-stopfile`) |

The first line of the output is `results: <dir>`. Per case the directory holds `CASE.rc`, `CASE.out`, `CASE.inject.txt` (the signal or mount command and its answer), `CASE.restore.txt` (the `restore` after a case that left state behind) and `check-after-CASE.txt` (the Torizon check after the case's reboot). **The last output line is the Torizon verdict**, and the driver exits 0 only on `TORIZON UP`.

Read, per case, from `CASE.out`: the status; for 129, 130, 143 the `restored: ... firmware_class.path=restored` and `after:` lines (the status alone cannot tell a trapped exit from a default kill: **look for the restore lines**); for `unbind-fail` the `FAIL unbind:` line; for `bad-image` the `start: write failed` line; for `exit4` whether the mount was accepted. Check also in `CASE.restore.txt` that the restore worked after the failed unbind.

## 3. Check the outcome (host)

1. Every case line is one of the four forms above, and the last line is `TORIZON UP`.
2. Statuses (read from source: report check README): `exit 4` → 4, `exit 129`, `exit 130`, `exit 143` → those, failed unbind → 1, `--timeout` → 1 when observed. Any other status is a DIFF to report, with what it means (for example a `unbind-fail` giving 4 or a `hup` giving 141).
3. Run the report check (when the report exists): `sh scripts/check-am62p-r5f-exit-paths-report.sh docs/am62p-r5f-exit-paths-run-report-<date>.md` and `sh scripts/check-torizon-final.sh` on it.

## 4. End of session: back on Torizon

1. If the driver's last line is `TORIZON UP`, the session ends on the Torizon boot chain. Keep that output.
2. Otherwise, or if the driver died without printing it: check by hand, `sh scripts/am62p-torizon-check.sh "$AM62P_SSH_DEST"`. If the board answers but the core or state is left over (failed unbind, a signalled run), run `restore` on the state file if it exists, then `sudo -n systemctl reboot` over ssh and poll the check until `TORIZON UP` (the check prints `TORIZON NOT-UP <reason>` and exits 1 until then; a system still `starting` is not up). The core stays running after a normal or signalled run, so a reboot is the way back (read from source: run README; source note).
3. If the board does not come back, report it as not on Torizon, with the exact `TORIZON NOT-UP` line. There is no remote power control (read from source: recovery page, section 5); do not claim recovery.
4. The report **ends** on the bare line `TORIZON UP`, the verdict line of the check, with no text after it (read from source: `check-torizon-final.sh`: a line that is exactly `TORIZON UP`, no `TORIZON NOT-UP` after the last one, no `BOOT_ID` carrying a value).

## 5. The report

File: `docs/am62p-r5f-exit-paths-run-report-<date>.md` (the date of the session, also in the title). Entries outside code blocks, **exactly one** each for `exit 4`, `exit 129`, `exit 130`, `exit 143`, `failed unbind` and `--timeout`, as list items or table rows. Each names one case and carries a tag:

- `observed YYYY-MM-DD` and the run script's status as `status N`; N must be 4, 129, 130, 143, 1 and 1 in that order; or
- `not caused` followed by a reason (for `exit 4`, the mount refused; for `--timeout`, `not caused on the board: host-covered` is also accepted).

Also in the report: `exit 4` stated as **an injected fault, not a natural one**; for each signal the `restored:` evidence; the failed unbind with the `restore` result and the core state afterwards; the bad-image extra case if run; any DIFF with the output that shows it; the findings of the source note that the driver does not cover; and the closing Torizon check output with `BOOT_ID` shown only as `<omitted>`. No IPv4 address, no `/dev/tty*` path, no host name. Say plainly that real DMA-done interrupts and the display are out of scope and nothing here counts toward M3.

Checks before the commit: `sh scripts/check-am62p-r5f-exit-paths-report.sh <report>`, `sh scripts/check-torizon-final.sh <report>`, `sh scripts/check-no-board-secrets.sh`, `sh scripts/check-no-farm-ids.sh`, `sh scripts/check-md-links.sh`, `sh scripts/check-doc-tags.sh`.

## Not covered here

- The traps-after-stop-file window and the `SIGPIPE` case are script findings of the source note; fixing them is a change to `am62p-r5f-run.sh` and its test, not a step of this session.
- Whether Torizon's `sudo` relays signals the way sudo(8) says, whether sysfs accepts the bind mount, and what the board's `sh` is, are **not measured**; the session is where they are first shown.
- Nothing in this runbook is a board result.
