# Board regression run: Raspberry Pi 5 (BCM2712, vc4), 2026-11-29

Written 2026-11-30 (JST). This page records one run of rows A1-A6 on a Raspberry Pi 5, judged by [`scripts/board-regression.sh`](../scripts/board-regression.sh) for the log, the picture and the trace of each row. The method is in [`board-regression.md`](board-regression.md) and [`scripts/board-regression-README.md`](../scripts/board-regression-README.md) and is not repeated here. The board times are UTC; the run took place on 2026-11-29 UTC, so the page, the baseline and the summary carry that date.

These runs are portability evidence and never count toward M1, M2 or M3. M1 is the i.MX95 Linux run, M2 the i.MX95 Zephyr comparison and M3 the AM62P run; a PASS here satisfies no acceptance condition of those milestones.

Tags: **observed 2026-11-29** (this run on the board), **observed 2026-11-28** (quoted from an earlier page), **read from source** (a repository file, named), **inferred** (a conclusion from the above), **not measured** (not run, or not in the source quoted).

## Run facts

- Tested commit: `ea7eb76` (`git rev-parse --short HEAD` of the workspace, the main tip it started from). The harness was built from it with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (static aarch64 musl). The runner `scripts/board-scenarios.sh` and the display guard `scripts/display-guard.sh` were copied from the same commit. observed 2026-11-29.
- Board: Raspberry Pi 5 Model B, Raspberry Pi OS Lite (Debian 13), kernel `6.18.50+rpt-rpi-2712` (`uname -r`). DRM card1 (`vc4`), connector HDMI-A-1 at 1920x1080@60, 20 modes listed, planes 83 (primary) and 107 (overlay). observed 2026-11-29.
- Capture: the HDMI output through a NanoKVM, pictures taken from the host and judged with `camera-check.py --panel full --rotation 0` (the wrapper's `--capture kvm`). observed 2026-11-29.
- No A1-A6 result for the RPi5 at `ea7eb76` was committed before this run (checked in `git log` and `docs/`), so no row is left out. observed 2026-11-29.
- Run of record (run 2), on the board, files only under a temporary directory below `/tmp` (removed afterwards):

  ```
  sh board-scenarios.sh --out OUT --trace --hold 80 --seconds 80 --pause 10 \
      --device /dev/dri/card1 --hook MARKER_HOOK ./drm-harness
  ```

  `MARKER_HOOK` only appended `MARK <utc> ROW PHASE [LABEL]` to a marker file and, at `hold-start` and `restart-start`, a `SHOOT` line 68 s later. At each `SHOOT` the host took two KVM pictures back to back and the second was judged. Run time 17:16:25Z-17:31:28Z, script exit status 1 (A6 FAIL). observed 2026-11-29.
- Judge, on the host:

  ```
  sh scripts/board-regression.sh judge RUNDIR --board rpi5 --commit ea7eb76 --date 2026-11-29 \
      --source board --capture kvm --scenarios RUNDIR/scenarios --pictures RUNDIR/pictures \
      --evidence RUNDIR/evidence --out summary.txt
  ```

  Exit status 1 (a row FAIL). The EXPECT files are the wrapper's own `kvm` set (`scripts/scenario-expect.py`, 1920x1080). observed 2026-11-29.
- Bundle: `scripts/board-regression.sh bundle RUNDIR --soc bcm2712` (that is, `scripts/board-run-bundle.sh --kind scenarios --name regression-bcm2712`), header kernel and date set to the board's (`BOARD_RUN_BUNDLE_UNAME`, `BOARD_RUN_BUNDLE_DATE`), exit 0, scrub and secrets check passed. observed 2026-11-29.

## Display state

- Before the run: `display-guard.sh detect` printed nothing and `stop` printed `DISPLAY-GUARD none`: none of display-manager, gdm, gdm3, lightdm, sddm, lxdm, xdm, greetd, weston, cage, cog, sway, plasma-kiosk or kiosk was active, so nothing was stopped. observed 2026-11-29.
- After the run: `display-guard.sh restore` printed `DISPLAY-GUARD none` (exit 0); `systemctl is-active` showed every unit of that list still inactive and the tty1 getty unit active. The KVM picture at 17:35:34Z shows the tty1 login console again. No display stack was active before the run, none is needed after it, and the board is back as found. observed 2026-11-29.
- dmesg had 1592 lines before and after both runs; the last lines are a `vc4_plane.c:681` WARNING at uptime 23981 s, about 18 hours before the run, not from it. No DRM, udev or seat change was made; only `--source master` and `kernel-lease` were used; no package was installed. observed 2026-11-29.

## Board: rpi5

One table holds both layouts: the first five columns are the layout of `scripts/check-board-results.sh` (Verdict = the wrapper's `row=`, Host time = the row's `host_end`), the next three are the wrapper's three legs, and the last quotes 2026-11-28. That column quotes [`linux-board-scenarios-2026-11-28.md`](linux-board-scenarios-2026-11-28.md) (RPi5 section, taken at commit `a49d6ae`), which gives "not measured" for every RPi5 row but A6, and, where that page has nothing, the detailed RPi5 table of [`linux-board-scenarios.md`](linux-board-scenarios.md) (same board, same commit `a49d6ae`, run 08:33-08:38Z without `--trace` and without A6).

| Row | Verdict | Host time | Tag | Detail | Log | Picture | Trace | 2026-11-28 / a49d6ae |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A1 | PASS | 2026-11-29T17:19:05Z | observed | master and kernel-lease: 1 commit, 1 latched each; `VERDICT two-planes PASS 2 buffers on planes 83,107 (bottom,top)` twice | PASS, observed 2026-11-29 | PASS, 2 pictures, observed 2026-11-29 | PASS, 2 trace files (commit=1 latched=1 each), observed 2026-11-29 | log: not measured on the 11-28 page; PASS in `linux-board-scenarios.md` (observed 2026-11-28). Picture: not measured on the 11-28 page; PASS there. Trace: not measured |
| A2 | FAIL | 2026-11-29T17:20:25Z | observed | 4800 frames presented, 0 dropped, 9598 releases, 0 order violations; picture FAIL (see the notes) | PASS, observed 2026-11-29 | FAIL, 1 picture, observed 2026-11-29 | PASS, 1 trace file (commit=4800 latched=4800 released=9598), observed 2026-11-29 | log: not measured on the 11-28 page; PASS in `linux-board-scenarios.md` (observed 2026-11-28). Picture: not measured on the 11-28 page; PASS there. Trace: not measured |
| A3 | PASS | 2026-11-29T17:26:06Z | observed | TERM exit 0 after 1 commit, KILL exit 137 after 1 commit, both restarts 1/1 with `VERDICT two-planes PASS` | PASS, observed 2026-11-29 | PASS, 4 pictures, observed 2026-11-29 | PASS, 4 trace files, observed 2026-11-29 | log: not measured on the 11-28 page; PASS in `linux-board-scenarios.md` (observed 2026-11-28). Picture: not measured on the 11-28 page; PASS there. Trace: not measured |
| A4 | PASS | 2026-11-29T17:27:27Z | observed | 60 frames, then `first_attempt=Err(Backend(DeviceLost))`, `device_lost_events=1`, `still_busy=-`, outputs/planes after 0, buffers 3,6 released | PASS, observed 2026-11-29 | PASS, 1 picture, observed 2026-11-29 | PASS, 1 trace file (device_lost=1), observed 2026-11-29 | log: not measured on the 11-28 page; PASS in `linux-board-scenarios.md` (observed 2026-11-28). Picture: not measured on the 11-28 page; PASS there. Trace: not measured |
| A5 | PASS | 2026-11-29T17:28:48Z | observed | `1920x1080@60 -> 1920x1080@50: 61 commits latched before, 4001 after the switch; 1920x1080@60 restored` | PASS, observed 2026-11-29 | PASS, 1 picture, observed 2026-11-29 | PASS, 1 trace file, observed 2026-11-29 | log: not measured on the 11-28 page; PASS in `linux-board-scenarios.md` (observed 2026-11-28). Picture: not measured on the 11-28 page; PASS there (pattern only). Trace: not measured |
| A6 | FAIL | 2026-11-29T17:31:28Z | observed | `reported=true still_busy=5,6 relatched=4801 crtc_active_end=true`; before and after 4801/4801 latched; `failed: buffers still held after the loss: 5,6` | FAIL (buffers still held after the loss: 5,6), observed 2026-11-29 | PASS, 2 pictures, observed 2026-11-29 | PASS, 1 trace file, observed 2026-11-29 | log: FAIL for the same buffer-release reason (observed 2026-11-28, 11-28 page; not run in `linux-board-scenarios.md`). Picture: not measured. Trace: not measured |

Summary lines of the run, verbatim (observed 2026-11-29):

```
ROW A1 log=PASS picture=PASS trace=PASS row=PASS
ROW A2 log=PASS picture=FAIL trace=PASS row=FAIL
ROW A3 log=PASS picture=PASS trace=PASS row=PASS
ROW A4 log=PASS picture=PASS trace=PASS row=PASS
ROW A5 log=PASS picture=PASS trace=PASS row=PASS
ROW A6 log=FAIL picture=PASS trace=PASS row=FAIL
```

Compare against the committed baseline [`board-regression/rpi5-2026-11-29.baseline`](board-regression/rpi5-2026-11-29.baseline), verbatim, exit status 0 (observed 2026-11-29):

```
$ sh scripts/board-regression.sh compare docs/board-regression/rpi5-2026-11-29/summary.txt docs/board-regression/rpi5-2026-11-29.baseline
SAME: the summary matches the baseline
```

The baseline is the reviewed summary of this run, as the wrapper README says. It records the two known failures as FAIL: A6 log and A2 picture.

## Notes on the legs

- **A6 is the expected FAIL.** observed 2026-11-29: the engine reports the master loss (`first=error:validate:Backend(Platform(13))`) and a new run latches 4801 commits, but buffers 5 and 6, on screen at the loss, are still held, so `scripts/board-scenarios.sh` fails the row. This is the same buffer-release failure as observed 2026-11-28 on this board; the fix belongs to `composition-drm` and another plan (#454) and is not made here. inferred: the harness's own line is `VERDICT recovery PASS ... no buffer held beyond the last latched frame (5,6)`, so the harness and the runner apply different rules to the same `still_busy=5,6`; the runner's rule decides the row.
- **A2 picture FAIL is an EXPECT artefact, not a screen fault.** observed 2026-11-29: camera-check measured the blue bottom plane at (42.3, 63.7, 139.1), distance 54.0 against tolerance 48.0; the picture shows the rotate scene, live, with one moving white bar inside the region x 0.02-0.24 of the `scenario-expect.py --scenario rotate` EXPECT. read from source (the EXPECT JSON the wrapper wrote with `scripts/scenario-expect.py`): that region is fixed while the bars move, so whether the leg passes depends on where the bar is when the picture is taken. The baseline keeps it as FAIL; a later run may differ, and `compare` will then show it.
- **KVM lag was longer than 56 s.** observed 2026-11-29, pictures taken 72-76 s into each 80 s hold: the A3 TERM-hold picture (17:21:38Z) still showed the A2 rotate scene, which ended 17:20:25Z (lag over 73 s); the A5 picture (17:28:41Z) showed the A4 frozen revoke frame, which ended 17:27:27Z (lag over 74 s); the A4 picture showed a plain two-planes frame with no bars, inferred to be the A3 restart. In run 1 (below) the A6 after-recovery scene reached the KVM 52-63 s after it began on screen. The 0-56 s of 2026-11-28 is therefore not an upper bound on this capture path; the lag is a capture-path property and is not fixed here.
- **Stale pictures can still pass.** inferred from the above: the two-planes, revoke and A6-before scenes all show a blue bottom plane and a red top plane in the sample regions, so a picture of the previous row passes the next row's EXPECT. The A3, A4, A5 and A6-before picture PASS verdicts are therefore weak evidence: they say the screen showed the expected colours, not that it showed this row's frame. Only the A6 after-recovery picture (green and yellow, 17:31:22Z) and the A2 rotate picture show a scene that no earlier row draws. The log and trace legs are not affected.
- **KVM screenshot freshness.** observed 2026-11-29: screenshots taken without a quality argument returned the same bytes over several minutes (sizes repeating exactly) and, for the first A1 picture, showed the scene of the previous run. With a quality argument the KVM returned new frames. All judged pictures of run 2 except the first A1 shots were taken that way; the A1 master picture judged is the third shot (17:17:44Z), the first two being stale frames of run 1.
- **Hook timing for A2 and A4.** observed 2026-11-29: the markers show A2 `hold-start` at 17:19:05Z and A4 `hold-start` at 17:26:06Z, each at the end of the previous row; the `--stop-wait` delay observed 2026-11-28 for A2 and A4 did not recur at `ea7eb76`.
- **Trace leg.** observed 2026-11-29: every run has a non-empty trace, `check-trace-log.sh` printed `ok` for each dated copy and `trace-events.sh` saw the required kinds (`validate,commit,latched`, and `released` for A2). The A3 KILL trace has only its header line (shape check only, as the wrapper requires).

## Run 1 (not of record)

observed 2026-11-29: a first run with `--hold 70 --seconds 70` (17:02:35Z-17:15:49Z) gave the same log results (A1-A5 PASS, A6 FAIL with `still_busy=5,6`). Its pictures of A1-A4 were missed because the host was blocked in a command while the shots were due (an operator mistake, not a fault of the board or the scripts); A5 and A6 pictures were taken but too early for the lag. It was not judged. Run 2 is the single retry the procedure allows and is the run of record.

## Evidence

In [`board-regression/rpi5-2026-11-29/`](board-regression/rpi5-2026-11-29/):

- `summary.txt`: the wrapper's summary (the source of the baseline).
- `A1/` ... `A6/`: each row's `result.txt` and `*.trace-check`, and under `trace/` the dated trace copies the wrapper checked (A1, A3, A4 in full; A2, A5 and A6 traces are 2.5-6 MB and only their `*.events` output is kept) and the `trace-events.sh` output of every run.
- `pictures/`: `pictures.log` (one line per judged picture, the hook's format) and the camera-check output of each picture. The JPEG pictures themselves are not committed.
- `board/`: the runner's stdout, the marker file and the display-guard output.
- `scenarios-2026-11-29-regression-bcm2712.txt`: the scrubbed bundle of all `result.txt` files from `board-run-bundle.sh`.

## Differences from 2026-11-28

- inferred: all six rows were run, with `--trace`, at `ea7eb76`; the 11-28 runs used `a49d6ae` without `--trace` and, in `linux-board-scenarios.md`, without A6.
- observed 2026-11-29: A1, A3, A4 and A5 keep their log PASS and picture PASS of 2026-11-28 (observed 2026-11-28 in `linux-board-scenarios.md`); A2 keeps its log PASS but its picture FAILs, for the EXPECT reason above; A6 keeps its log FAIL.
- observed 2026-11-29: the A2 hold was 80 s (4800 frames, 9598 releases) and the A5 hold 80 s (4001 commits after the switch), against 30 s and 25 s on 2026-11-28; no frame was dropped.

## What is left

- inferred: a capture that is not behind the screen (or holds of 120 s or more), and EXPECT regions that differ per row, are needed before a KVM picture PASS on this board says more than "the colours were right". Both are outside this item.
