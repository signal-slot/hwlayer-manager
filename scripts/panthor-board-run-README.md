# panthor-board-run.sh

One board session for the drm-harness panthor producer fence. Runs ON the
board (POSIX sh, busybox-compatible) from a directory holding the
`drm-harness` binary; every output goes to the output directory.

    HOLD_MS=3000 DEVICE=/dev/dri/cardN \
      sh panthor-board-run.sh ./drm-harness /tmp/panthor-out

`HOLD_MS` is the hold of the fence runs, default 3000. **Above 4000 (or not a
whole number, or 0) it is refused with exit 2 before anything runs**: the
harness's panthor hold limit is 4000 ms. `DEVICE` (optional) is passed as
`--device` to `fence-caps` and the scenario runs. `DISPLAY_GUARD` defaults to
`display-guard.sh` next to the script. `DRY_RUN=1` prints the steps and
touches nothing.

## Steps

1. `environment.txt`: `uname -r`, driver of each `/sys/class/drm` card and
   renderD node, connector status, `dmesg` lines matching panthor (read only). With no
   connected connector it adds a line saying the harness scenarios print
   `FAIL no connected output` and the run summary counts that as BLOCKED.
2. `drm-harness fence-caps` into `fence-caps.txt`.
3. `drm-harness panthor-probe` into `panthor-probe.txt` (the probe itself ends
   with the timeout hold). Display not stopped.
4. `display-guard.sh stop` (state file `display-guard-state` inside the output
   directory; `restore` runs once on EXIT, INT and TERM).
5. `fences --fence-source panthor --hold-ms $HOLD_MS --trace fences-trace.txt`
   into `fences.txt` (F1, F2, F3a, F3b, F4).
6. `fences --fence-source panthor --hold-ms 5000` into `fences-hold5000.txt`:
   records the hold-limit BLOCKED.
7. `implicit-sync --fence-source panthor --hold-ms $HOLD_MS` into
   `implicit-sync.txt` (implicit-hold, implicit-override).
8. `display-guard.sh restore`.
9. `dmesg-panthor.txt` (panthor lines new since step 1), and
   `check-fence-order.sh` into `fence-order.txt` when it sits next to the
   script and awk exists; otherwise run it on the host.

`exit-status.txt` holds one `<name> <status>` line per step. A harness status
or a BLOCKED scenario is data, not a script failure. Exit status: 0 when the
steps ran and the restore worked, 1 if the display stop failed (no scenario
runs, restore still tried), 2 for usage or a refused `HOLD_MS`, 70 if only the
restore failed, 130/143 after INT/TERM.

The script loads no modules, touches no udev or seat configuration, and
writes only to the output directory. The caller removes it.

## Procedure

1. On the host: `scripts/cross-aarch64.sh` to build `drm-harness` for the
   board.
2. Copy `drm-harness`, `panthor-board-run.sh`, `display-guard.sh` and
   `check-fence-order.sh` into one directory on the board.
3. On the board: `HOLD_MS=3000 sh panthor-board-run.sh ./drm-harness /tmp/panthor-out`.
4. Fetch `/tmp/panthor-out` to the host, then remove it on the board.
5. On the host: `scripts/panthor-run-summary.py` on the fetched directory;
   run `scripts/check-fence-order.sh` there if `fence-order.txt` says skipped.
6. Confirm the display is active again (the restore line in the run output).

Test: `bash scripts/panthor-board-run.test.sh` (fake harness and guard: call
order, files, refusal of `HOLD_MS` above 4000, restore after failure, dry run).
