# Runbook: readiness-wait session on the Verdin AM62P MCU R5F (three or more runs)

**This runbook is a procedure, not a result.** No board was used to write it, and nothing in it was measured. It says what to do in the session that runs the two-plane readiness app ([`tests/board/am62p_r5f_readiness`](../tests/board/am62p_r5f_readiness/README.md)) three or more times through `scripts/am62p-r5f-run.sh`, and how to write the report. The app's hardware layer is a stub that draws nothing and its readiness signal comes from a `k_timer` interrupt or a second thread, so nothing in the session is a display result and nothing counts toward M3.

**Not measured, and the report must say so:** real DMA-done interrupts, the display, and anything that would count toward M3. Also not measured until a run shows it: everything about the board's readiness timing.

Tags: **read from source** = stated in the linked file; **inferred** = follows from the linked files, not shown by a run; **observed `<date>`** = shown by a run on the session date (the report writes the real date; this runbook has none); **not measured: `<reason>`** = not shown. This runbook contains no observed figure.

Sources, all merged: the app [README](../tests/board/am62p_r5f_readiness/README.md); [`am62p-r5f-repeat-runs.sh`](../scripts/am62p-r5f-repeat-runs-README.md); [`am62p-r5f-run.sh`](../scripts/am62p-r5f-run-README.md); [`am62p-r5f-board-report-skeleton.py`](../scripts/am62p-r5f-board-report-skeleton-README.md) (kind `readiness`); [`check-am62p-r5f-readiness-report.sh`](../scripts/check-am62p-r5f-readiness-report-README.md); [`check-torizon-final.sh`](../scripts/check-torizon-final-README.md); [`check-evidence-tags.sh`](../scripts/check-evidence-tags-README.md); [`am62p-r5f-pmu-calib.py`](../scripts/am62p-r5f-pmu-calib-README.md); the [cycle counter source note](am62p-r5f-cycle-counter-source.md); the [QEMU baseline](fences/qemu-twoplane-readiness-2026-12-12.md); [Torizon recovery](am62p-torizon-recovery.md). Related runbook: [link-probe repeat](am62p-r5f-linkprobe-repeat-runbook.md).

## Rules for the session

- **Owner rule.** Before the session ends, the board is back on its Torizon boot chain and `scripts/am62p-torizon-check.sh` has printed `TORIZON UP` over ssh. This holds on every path out of the session: a failed run, a failed reboot wait, an interrupted driver.
- **No addresses in files.** The ssh destination comes from the lease as `$AM62P_SSH_DEST`. Never write an address, host name, IP, serial number or UART path into a report, a log excerpt or a commit message; write `<board>`. `am62p-torizon-check.sh` redacts addresses and host names in its output; look at everything you paste anyway.
- Board sessions run one after another on the one board. No other session may use it meanwhile.
- No U-Boot environment change, no eMMC boot-area write, no package install (read from source: recovery page, "Limits of this task").
- Do not edit `backends/twoplane/ce_twoplane.c` or `.h`, and do not edit the app during the session. If the image does not build, the result is `needs environment` with the exact error; never "no changes".

## 1. Prepare (host)

1. Take the board lease; set `AM62P_SSH_DEST` to the destination it gives. Set `TMPDIR` to the task's own directory (the driver needs it).
2. Build the app with the console in the remoteproc trace buffer, build directory under `$TMPDIR` (outside `/tmp` and the tracked tree), as the app README's "Build" section says:
   ```sh
   cd "$ZEPHYR_WORKSPACE"
   west build -p always -b verdin_am62p/am62p54/mcu_r5f0_0 -d "$TMPDIR/readiness" <repo>/tests/board/am62p_r5f_readiness \
       -- -DBOARD_ROOT=<repo>/tests/board -DSOC_ROOT=<repo>/tests/board -DDTS_ROOT=<repo>/tests/board \
          -DZEPHYR_EXTRA_MODULES="$YAKOGL_DIR/driver" -DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR" \
          -DEXTRA_CONF_FILE=ram_console.conf
   ```
   Without `-DEXTRA_CONF_FILE=ram_console.conf` the console is the board's UART and the trace buffer stays empty, so the run script would copy nothing. Optional: `-DTEST_REPS=<n>`, `-DR5F_CORE_HZ=<Hz>` (the default 800 MHz is inferred, not known; see section 4).
3. Copy `$TMPDIR/readiness/zephyr/zephyr.elf` to a name such as `am62p-readiness.elf`. Record its sha256, the repository commit, and the Zephyr, SDK, rustc and yakogl versions in the report.

## 2. Run (board)

One command does the loop (read from source: the repeat-runs README):

```sh
sh scripts/am62p-r5f-repeat-runs.sh --board "$AM62P_SSH_DEST" \
    "$TMPDIR/am62p-readiness.elf" 4 0 -- --run-secs 60
```

- `4` is the run count: three are required, one is spare; use the plan item's number if it differs. `0` is the remoteproc index of the MCU R5F (as in the link-probe session). `--run-secs 60` is the value the app README gives; the run script stops copying at the first line starting `RESULT`. The app takes about 6 s of board time (inferred in the app README from its delays).
- Per run the driver reboots (not before run 1 if the initial check shows the core offline), waits for `am62p-torizon-check.sh --boot-id-before` to print `TORIZON UP`, copies the run script and the image to the board's `/tmp`, compares sha256, and runs `sudo -n sh /tmp/am62p-r5f-run.sh --run-secs 60 /tmp/<image> 0`. A reboot per run is needed because a second image needs a fresh core (read from source: run-script README).
- It prints `RESULTS DIR` (under `$TMPDIR`): `run-<i>.log`, `run-<i>.exit`, `initial-check.log`, `boot-<i>.log`, `final-check.log`. **Copy what the report needs out of it before the task ends.**
- Driver exit: 0 only if every run was set up and the final check printed `TORIZON UP`; 1 otherwise; 2 usage. Read each `run-<i>.exit`: 0 is success, 125 means the reboot wait or the copy/sha256 check failed. Run script exits 1 to 5 are listed in the run-script README (for example 1 includes a trace buffer that never appeared).
- Wait for the driver to finish; do not background it and end the turn. A run that gave no `RESULT` line is a result: report it with its exit code.

## 3. Check each log (host)

For each `run-<i>.log` the lines of interest are the `trace:` lines (the app's console). Strip the prefix to get the app's own output, then run the app's log check:

```sh
sed -n 's/^trace: //p' "$RESULTS_DIR/run-1.log" > "$TMPDIR/readiness-1.log"
sh tests/board/am62p_r5f_readiness/host/check-readiness-log.sh "$TMPDIR/readiness-1.log"
```

It ends `VERDICT PASS` (exit 0), `VERDICT FAIL: ...` (1), `VERDICT INCOMPLETE: ...` (3, no `RESULT` line) or exit 2 on usage (read from source: app README, "Host check"). Report every verdict, including a failing one. A `FAIL <line> <condition>` line in the app's output is a finding, not something to rerun away.

Per run, copy into the report: the `RESULT` line, the seven `SCENE` lines, the `TIME` lines (`set-to-wake`, `set-to-write`, `set-to-dropped`, `present-to-dropped`), the `CLOCK` line, the `PMU` lines, the `STACK` line.

**Summary across runs.** `scripts/am62p-r5f-readiness-summary.py` is **pending**: it did not exist in the tree this runbook was written from (another plan item is writing it), so no summary tool is named here. If it has merged when the session starts, read its README and use it; otherwise build the per-run table by hand from the logs. Either way the table covers the logs it was given and says nothing beyond them.

## 4. Turning cycles into time

Read [the cycle counter source note](am62p-r5f-cycle-counter-source.md) first. What matters for the report:

- The app counts with the Cortex-R5 PMU `PMCCNTR`, enabled by the app (read from source: app README). `k_cycle_get_32()` is a separate 25 MHz counter (40 ns ticks), not the core clock.
- **Check the enable.** The `PMU enable` line shows `PMCR` and `PMCNTENSET`; bit 31 of `PMCNTENSET` clear means the enable was refused and the cycle figures are meaningless. A counter that does not advance, or a `pmu_cycles_mean` of 0, says the same. The register encodings are inferred from ARM manuals, not read from this workspace, so the first run is the test.
- **Check the clock before any ns figure.** `R5F_CORE_HZ` defaults to 800 MHz, which is inferred (a ceiling, not the operating clock). The three `PMU calib` lines give `f_core_hz = pmu_cycles * 25000000 / ticks25` over `k_busy_wait(10000)`, and the `CLOCK` line gives `measured_hz` over a 100 ms window. If `measured_hz` or the calibrations differ from `assumed_hz`, the ns columns of `TIME` lines are wrong by that ratio and the cycle figures stand. State `f_core` as observed on the session date, with the method, or as assumed; a figure converted with an assumed clock is not an observation.
- **Overflow.** `pmovsr` bit 31 set on a `PMU span` or `PMU calib` line means a wrap since the previous PMU line; exclude that line.
- **Overhead.** The `PMU overhead` lines are printed, never subtracted. Report raw cycles and the overhead beside them.
- **Cross-check.** The `ticks25` columns next to each PMU delta expose a stopped or mis-set counter (a counter that stops in `WFI` under-counts spans with idle time). At 40 ns per tick (inferred), a span of a few microseconds is only a coarse check.
- **What a span includes** (inferred, source note section 6): for a timer-interrupt setter the time from timer match to interrupt entry is excluded and the interrupt-to-thread hand-off is included; for a second-thread setter the setter's own wake-up is excluded. The `timeout` scene has no flag-set instant: it measures timeout accuracy and is labelled `present-to-dropped`, not a set-to-wait time. The first pass runs through cold caches: report run-to-run and first-versus-later differences as found. A separate read-from-source note on the code between the flag and the wake-up is another plan item's; cite it only if merged.
- `scripts/am62p-r5f-pmu-calib.py` converts hand-written `kind`, `pmu_delta`, `ref_delta`, `overflow` records and does not parse the app's console format (read from source: its README). Its use is optional; if used, say what was fed to it.

## 5. The QEMU baseline is not a board figure

The 2026-12-12 QEMU run ([fences page](fences/qemu-twoplane-readiness-2026-12-12.md)) was on an emulated Cortex-M4 with `-icount` time. Its logic result (all scenes ok) is a baseline for what the app should print; its timing is meaningless and no QEMU figure goes into the board report's tables. The same applies to the app README's QEMU smoke run on `qemu_cortex_r5` (its `measured_hz` of the emulator is not a clock). Say in the report that the cases are the same, and that nothing is compared numerically.

## 6. End of session: back on Torizon

The driver's last step is a reboot and a final check (`final-check.log`). The session is over only after `scripts/am62p-torizon-check.sh` has printed `TORIZON UP` after the last action:

1. If the driver exited 0, take the verdict from `final-check.log`.
2. If it exited 1 or was interrupted, or the final check did not print `TORIZON UP`: read the boot id first if you can, reboot with `ssh "$AM62P_SSH_DEST" -- sudo -n systemctl reboot`, then poll `sh scripts/am62p-torizon-check.sh --boot-id-before <id> "$AM62P_SSH_DEST"` until it prints `TORIZON UP`; keep the poll log.
3. If Torizon does not come back, follow [`am62p-torizon-recovery.md`](am62p-torizon-recovery.md): section 2 steps as far as the board answers, section 3 for what a reboot does not restore (this session writes no firmware file to `/lib/firmware`; one found there is a finding), section 5 if ssh stays down. There is no remote power control: report the exact check output and that the owner rule is **not** met; do not try a bootloader write or any other recovery.

## 7. The report

Generate the skeleton, fill it by hand, delete every line you did not observe:

```sh
python3 -I scripts/am62p-r5f-board-report-skeleton.py readiness --date <YYYY-MM-DD> --runs 3 \
    > docs/fences/am62p-r5f-readiness-<YYYY-MM-DD>.md
```

Use `--runs` equal to the number of runs you report (minimum 3). Every figure carries the observation tag and the session date; every placeholder `<FILL: ...>` is replaced. The report must:

- have, per run, a fenced console block with `SCENE ready`, `SCENE failed`, `SCENE timeout` and `RESULT` lines, and a cycle table;
- state **not measured**: real DMA-done interrupts, the display, anything that would count toward M3 (say "toward M3", never "M3 reached");
- hold no address, host name, IP, serial number, UART path or boot id value;
- **end on a bare `TORIZON UP` line**: the last line of the final `am62p-torizon-check.sh` output, copied verbatim, with its `BOOT_ID` line shown as `BOOT_ID <omitted>`.

Check before it is committed:

```sh
sh scripts/check-am62p-r5f-readiness-report.sh docs/fences/am62p-r5f-readiness-<date>.md
sh scripts/check-torizon-final.sh docs/fences/am62p-r5f-readiness-<date>.md
sh scripts/check-doc-tags.sh docs/fences/am62p-r5f-readiness-<date>.md
sh scripts/check-evidence-tags.sh docs/fences/am62p-r5f-readiness-<date>.md
sh scripts/check-no-board-secrets.sh
sh scripts/check-no-farm-ids.sh
sh scripts/check-md-links.sh
```

`check-am62p-r5f-readiness-report.sh` fails on fewer than three `RESULT` lines, a missing case, a cycle or ns figure without an observation tag, a `not measured` paragraph that lacks DMA-done interrupts, display or M3, a claimed milestone, or a last line other than `TORIZON UP`. `check-evidence-tags.sh` is a text check with a default file set of i.MX95 and M2 docs; it is run here on the named report only, and a finding is fixed by re-tagging honestly, never by inventing a date.

## Not covered here

This runbook does not say what the runs will show. It does not change the app, the scripts, `docs/open-issues.md`, `docs/fences/status.md` or `docs/m3-remaining-roadmap.md`; citing the finished report there is the traceability item's work.
