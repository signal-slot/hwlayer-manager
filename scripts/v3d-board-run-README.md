# v3d-board-run.sh

One board session for the drm-harness v3d producer fence (Raspberry Pi 5 and
Pi 4). Modelled on `panthor-board-run.sh`. Runs ON the board (POSIX sh,
busybox-compatible) from a directory holding the `drm-harness` binary; every
output goes to the output directory. Portability evidence only; it claims
nothing about M1, M2 or M3. The design is
`docs/fences/v3d-producer-design.md`.

    HOLD_MS=5000 DEVICE=/dev/dri/cardN RENDER_NODE=/dev/dri/renderDN \
      sh v3d-board-run.sh ./drm-harness /tmp/v3d-out

`HOLD_MS` is the hold of the fence runs, default 5000. **Above 10000 (or not a
whole number, or 0) it is refused with exit 2 before anything runs**: 10000 ms
is the design's v3d hold limit (`V3D_HOLD_LIMIT_MS`). `DEVICE` (optional, the
display card) is passed as `--device` to `fence-caps` and the scenario runs;
`RENDER_NODE` (optional) as `--render-node` to `v3d-probe`. `DISPLAY_GUARD`
defaults to `display-guard.sh` next to the script. `DRY_RUN=1` prints the
steps and touches nothing.

## Steps

1. `environment.txt`: `uname -r`, driver of each `/sys/class/drm` card and
   renderD node, connector status, `dmesg` lines matching v3d or
   `Resetting GPU for hang` (read only). With no connected connector it adds a
   line saying the harness scenarios print `FAIL no connected output` and the
   run summary counts that as BLOCKED (same wording as the panthor script).
2. `drm-harness fence-caps` into `fence-caps.txt`.
3. `drm-harness v3d-probe --hold-ms $HOLD_MS` into `v3d-probe.txt` (design
   section 6; opens only the render node, display not stopped). The probe's
   `stall-status` check causes one v3d GPU reset by design.
4. `display-guard.sh stop` (state file `display-guard-state` inside the output
   directory; `restore` runs once on EXIT, INT and TERM).
5. `fences --fence-source v3d --hold-ms $HOLD_MS --trace fences-trace.txt`
   into `fences.txt` (F1, F2, F3a, F3b, F4). F3a causes one more reset.
6. `fences --fence-source v3d --hold-ms 12000` into `fences-hold12000.txt`:
   records the hold-limit BLOCKED.
7. `implicit --fence-source v3d --hold-ms $HOLD_MS` into `implicit-sync.txt`
   (implicit-hold, implicit-override).
8. `display-guard.sh restore`.
9. `dmesg-diff.txt` (v3d and `Resetting GPU for hang.` lines new since step
   1; on the Pi 4 this is the only reset evidence, the reset counter exists
   on the Pi 5 only and shows as `resets=` in the probe lines), and
   `check-fence-order.sh` into `fence-order.txt` when it sits next to the
   script and awk exists; otherwise run it on the host.

`exit-status.txt` holds one `<name> <status>` line per step. A harness status
or a BLOCKED scenario is data, not a script failure. Exit status as for the
panthor script: 0 when the steps ran and the restore worked, 1 if the display
stop failed (no scenario runs, restore still tried), 2 for usage or a refused
`HOLD_MS`, 70 if only the restore failed, 130/143 after INT/TERM.

The script loads no modules, touches no udev or seat configuration, forces no
connector, and writes only to the output directory. The caller removes it.

## Procedure

1. On the host: `scripts/cross-aarch64.sh` for the board's `drm-harness`.
2. Copy `drm-harness`, `v3d-board-run.sh`, `display-guard.sh` and
   `check-fence-order.sh` into one directory on the board. `scp` drops the
   execute bit, so run the scripts with `sh` (or `chmod +x` them first).
3. On the board: `sh v3d-board-run.sh ./drm-harness /tmp/v3d-out`.
   Any display-guard STATEFILE path must be absolute and under `/tmp`
   (display-guard.sh refuses anything else).
4. Fetch the directory to the host, then remove it on the board.
5. On the host: `scripts/v3d-run-summary.py --probe v3d-probe.txt --fences
   fences.txt --implicit implicit-sync.txt`; `scripts/check-fence-order.sh`
   if `fence-order.txt` says skipped; write the page
   `docs/fences/v3d-producer-run-<board>-YYYY-MM-DD.md` and run
   `scripts/check-fence-board-page.sh` on it.
6. Confirm the display is active again.

Test: `bash scripts/v3d-board-run.test.sh` (fake harness and guard: call
order, files, refusal of `HOLD_MS` above 10000, restore after failure, dry run).
