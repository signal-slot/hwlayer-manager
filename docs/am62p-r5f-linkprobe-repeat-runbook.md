# Runbook: link-probe repeat session on the Verdin AM62P MCU R5F (five or more runs)

**This runbook is a procedure, not a result.** No board was used to write it, and nothing in it was measured. It says what to do in the session that repeats the M3-03 link probe ([`tests/board/am62p_r5f_m3_03_link`](../tests/board/am62p_r5f_m3_03_link/README.md)) five or more times, and what to check the logs against. The probe's hardware layer is a stub that draws nothing, so nothing in the session is a display result and nothing counts toward M3. Not measured: everything about the repeats until the session has run.

Tags: **read from source** = stated in the linked file; **inferred** = follows from the linked files, not shown by a run; **observed 2026-12-12** = quoted from the [2026-12-12 link-probe report](am62p-r5f-link-probe-run-report-2026-12-12.md) (one run); **not measured: <reason>** = not shown.

Sources, all merged: the probe [README](../tests/board/am62p_r5f_m3_03_link/README.md), the [2026-12-12 report](am62p-r5f-link-probe-run-report-2026-12-12.md), [`am62p-r5f-repeat-runs.sh`](../scripts/am62p-r5f-repeat-runs-README.md), [`am62p-sweep-summary.py`](../scripts/am62p-sweep-summary-README.md), [scene 10 source note](am62p-r5f-scene10-mid-write-source.md), [`check-torizon-final.sh`](../scripts/check-torizon-final-README.md), [Torizon recovery](am62p-torizon-recovery.md).

## Rules for the session

- **Owner rule.** Before the session ends, the board is back on its Torizon boot chain and `scripts/am62p-torizon-check.sh` has printed `TORIZON UP` over ssh. This holds on every path out of the session, including a failed run, a failed reboot wait and an interrupted driver.
- **No addresses in files.** The board's ssh destination comes from the lease as `$AM62P_SSH_DEST`. Never write an address, host name, IP, serial number or UART path into a report, a log excerpt or a commit message. Use `<board>` in text. `am62p-torizon-check.sh` redacts addresses and host names in its output; look at everything you paste anyway.
- Board sessions run one after another on the one board. No other session may use it while this one runs.
- No U-Boot environment change, no write to the eMMC boot areas, no package install (read from source: the recovery page, "Limits of this task").

## 1. Prepare (host)

1. Take the board lease and set `AM62P_SSH_DEST` to the destination the lease gives. `TMPDIR` must be set to the task's own directory (the driver needs it).
2. Build the probe as the probe README's "Build" section says, from the Zephyr v4.5.0 workspace of the image, with yakogl's `driver/` as the extra module and no display driver enabled. The command, with your paths:
   ```sh
   cd "$ZEPHYR_WORKSPACE"
   west build -p always -b verdin_am62p/am62p54/mcu_r5f0_0 -d "$TMPDIR/probe" <repo>/tests/board/am62p_r5f_m3_03_link \
       -- -DBOARD_ROOT=<repo>/tests/board -DSOC_ROOT=<repo>/tests/board -DDTS_ROOT=<repo>/tests/board \
          -DZEPHYR_EXTRA_MODULES="$YAKOGL_DIR/driver" -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR"
   ```
   The build directory is outside `/tmp` and outside the tracked tree. If the build fails, stop: the session result is `needs environment`, with the exact error. Do not report "no changes".
3. Copy `zephyr/zephyr.elf` out of the build directory under the name the driver will install, for example `am62p-m3-03-link.elf` (the report's 2026-12-12 run used that name; the driver copies the image to `/tmp` on the board under its base name, and the run script takes the firmware name from it). Record the sha256 and the repository commit in the report. The 2026-12-12 build gave sha256 `de474137046312672fe07d4c419027cbe10b1950afd9ed42bf8ab43c8bddcec0` (observed 2026-12-12); a different sha256 now is expected if the repository, the toolchain or the yakogl pin changed, and must be reported, not hidden.
4. Check that the stub fix is in the tree you built: `stub.latched` set in `hw_stub_vsync()` (read from source: the probe README, "Burst release count"). A build without it ends `RESULT FAIL` on the four `BURST 11` lines and cannot be compared with the 2026-12-12 run.

## 2. Run (board)

One command does the loop, N times: reboot, wait for Torizon, copy and check, run, collect (read from source: the repeat-runs README).

```sh
sh scripts/am62p-r5f-repeat-runs.sh --board "$AM62P_SSH_DEST" \
    "$TMPDIR/am62p-m3-03-link.elf" 6 0 -- --run-secs 240
```

- `N` is 6 here: at least five more runs are wanted, and one spare is cheap. Use the number the plan item says if it differs. `0` is the remoteproc index of the MCU R5F, as in the 2026-12-12 run. `--run-secs 240` is the value that run used; it stops at the `RESULT` line, which came after 55 s of host time there (observed 2026-12-12).
- The driver reboots the board before each run (not before run 1 when the initial check shows the core offline), waits for `am62p-torizon-check.sh --boot-id-before` to print `TORIZON UP`, copies the script and the image to the board's `/tmp`, compares the sha256 on both sides, and runs `sudo -n sh /tmp/am62p-r5f-run.sh`. A reboot per run is needed because a second image start needs a fresh core (read from source: the 2026-12-12 report and the run script README).
- It prints `RESULTS DIR`, a directory under `$TMPDIR`: `run-<i>.log`, `run-<i>.exit`, `initial-check.log`, `boot-<i>.log`, `final-check.log`. **Copy what the report needs out of it before the task ends.**
- Exit code of the driver: 0 only if every run was set up and the final check printed `TORIZON UP`; 1 otherwise; 2 usage. A run exit code other than 125 does not change the driver's exit. Read every `run-<i>.exit`: 0 is the run script's success; 125 means the reboot wait or the copy/sha256 check failed for that run (read from source: the repeat-runs README).
- Do not start the driver in the background and end the turn; wait for it.

## 3. Collect and summarize (host)

For each run keep the `run-<i>.log` (the script output with its `trace:` lines) and note the exit code. Then build the scene 10 table:

```sh
python3 -I scripts/am62p-sweep-summary.py "$RESULTS_DIR"/run-*.log
```

It prints one row per log (the file, the `RESULT` text, scene 10 `before`, `mid-write` and `dropped` totals, and the offsets whose `SWEEP` line had `mid-write` above 0), a total row (runs, runs with any mid-write, total mid-write frames) and a histogram of mid-write frames per offset. Exit 0 needs a `RESULT` line and a `SCENE 10` line in every log; exit 1 names the log that lacks one, and the table is still printed. A run without them is a result too: report it, with its exit code, instead of dropping it (read from source: the sweep-summary README).

Say what the table covers: the logs it was given, no more. It says nothing about how often a mid-write happens beyond them.

## 4. What to check the logs against

The explanation to test is in the [scene 10 source note](am62p-r5f-scene10-mid-write-source.md). It is inferred from one run (observed 2026-12-12: offset 15950 us read `mid-write 1`, with `before 24 mid-write 1 dropped 23` for the 48 offsets). For each run, state whether the following holds (all inferred there):

- The three outcomes are ordered by rising offset: `dropped`, then at most a `mid-write`, then `before`.
- `mid-write` sits in the fine range (15800 to 15990 us), within about 20 us of where `before` starts, and not at a coarse offset (0 to 14000 us). (inferred)
- At most two `mid-write` offsets per run, adjacent on the 10 us grid. (inferred)
- Every `mid-write` line ends `ok`.

The source note lists what would contradict it: a hit at a coarse offset or far from the boundary; more than two or non-adjacent hits; a hit in a run with no `dropped`-to-`before` change or out of order; a hit with a `FAIL`; the same hit offset in every run (weak: it cannot tell the two causes apart). Report any of these as found, with the run and offset.

Also report, per run: the `RESULT` line, `flush errors`, `vsyncs`, and whether all four `BURST 11` lines end `ok` with `released 3 (expected 3)` (the 2026-12-12 run did, observed 2026-12-12).

The repeats would tell how often a run has `mid-write` above 0, where the hit sits, and how far the `dropped`/`before` boundary moves between runs. They would not tell the length of the window, the wake-up latency, a probability per real-time offset, anything about the real DSS (the stub latches at its own `k_timer`), or whether the mid-write is harmful (the scene accepts it as `ok`). Those stay **not measured**. A report that says "scene 10 mid-write happens in X of N runs" must also say that N is small and that the runs are not independent samples (the boot state may differ).

Other not measured items, to state in the report: serial console output (unless a serial resource is leased), the display, real DMA-done or vsync interrupts, and anything that would count toward M3.

## 5. End of session: back on Torizon

The driver's last step is a reboot and a final Torizon check (`final-check.log`). The session is not over until `scripts/am62p-torizon-check.sh` has printed `TORIZON UP` after the last run.

1. If the driver exited 0, take the verdict from `final-check.log`.
2. If it exited 1, or was interrupted, or the final check did not print `TORIZON UP`: reboot with a plain `ssh "$AM62P_SSH_DEST" -- sudo -n systemctl reboot`, poll `am62p-torizon-check.sh --boot-id-before <id read before the reboot>` until it prints `TORIZON UP`, and keep a log of the poll.
3. If Torizon does not come back, follow [`am62p-torizon-recovery.md`](am62p-torizon-recovery.md): section 2 steps 1 to 7 as far as the board answers, and section 3 for what a reboot does not restore (a firmware file left in `/lib/firmware` runs at the next boot; this session writes none, so one found there is a finding). There is no remote power control, so a board that does not answer is reported with the exact check output, not recovered by other means (read from source: the recovery page, "Limits of this task"). Never end the session with the board in another boot chain without saying so in the report.
4. Confirm the snapshot comparison if one was taken before the session: `sh scripts/am62p-state-snapshot.sh compare BEFORE AFTER` prints `SAME` or a diff. Judge a difference; do not hide it.

## 6. The report

Write the dated addendum report with the session date in its name. Content: the build (commit, tool versions, sha256), the run table (run, exit code, `RESULT` line, scene 10 totals, mid-write offsets), the summary table from section 3, the checks from section 4 with the result of each, and the not-measured list. Tag each figure with its date. Keep out any address, host name, serial number and UART path; write `<board>`.

The report **ends on a bare `TORIZON UP` line**: the final line of the last `am62p-torizon-check.sh` output, copied verbatim, with the `BOOT_ID` line shown as `BOOT_ID <omitted>` (a boot id value in the file makes the check fail). Check the file before it is committed:

```sh
sh scripts/check-torizon-final.sh docs/<the report>.md
sh scripts/check-no-board-secrets.sh
sh scripts/check-no-farm-ids.sh
sh scripts/check-md-links.sh
sh scripts/check-doc-tags.sh docs/<the report>.md
```

`check-torizon-final.sh` fails when there is no `TORIZON UP` line, when a `TORIZON NOT-UP` line follows the last one, or when a `BOOT_ID` line carries a value.

## Not covered here

This runbook does not say what the repeats found. It does not change the probe, the stub, the scripts, `docs/open-issues.md`, `docs/fences/status.md` or `docs/m3-remaining-roadmap.md`; citing the finished report there is the traceability item's work.
