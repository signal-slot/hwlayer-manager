# Board regression run: Raspberry Pi 5 (BCM2712, vc4), KVM capture, observed 2026-12-11

This is the second X-05 board regression run on the Raspberry Pi 5. It reruns rows
A1-A6 of [`board-scenarios.md`](board-scenarios.md) on current `main`, because the only
earlier baseline ([`rpi5-2026-11-29.baseline`](board-regression/rpi5-2026-11-29.baseline),
page [`board-regression-rpi5-2026-11-29.md`](board-regression-rpi5-2026-11-29.md)) was
made before later changes to `scripts/board-scenarios.sh`: the A6 `not_released` rule,
the A3 TERM verdict and A1 lease evidence, the A4 `before-revoke` phase and
`--pre-revoke-ms` hold, the KILL trace check, and the opt-in provoke runs. The run used
`scripts/board-scenarios.sh --trace` over `tools/drm-harness` on the board; pictures came
from the KVM on the HDMI output, taken from the host at the board's markers; the wrapper
[`scripts/board-regression.sh`](../scripts/board-regression.sh) judged the fetched result
on the host (method and pass rule: [`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)).

## Portability evidence only

This run is portability evidence (SoW §5.4: the HVS backend is a portability target;
SoW §10: hardware integration scenarios, structured traces and camera verification).
These runs never count toward M1, M2 or M3. M1 is the i.MX95 Linux run, M2 the i.MX95
Zephyr comparison and M3 the AM62P run. No row of this page satisfies an acceptance
condition of those milestones.

Tags: **observed 2026-12-11** (seen in this run; board `date -u`, which agreed with the
host to the second), **observed 2026-11-29** (quoted from the 2026-11-29 page or its
directory), **read from source** (file named), **inferred** (a conclusion, not seen),
**not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `a36eab4` (`a36eab4db9d3`, tip of `main` that this item started from) | observed 2026-12-11 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, 1640960 bytes | observed 2026-12-11 |
| Board | Raspberry Pi 5 Model B Rev 1.1 (`/proc/device-tree/model`), Raspberry Pi OS Lite (Debian 13) | observed 2026-12-11 |
| Kernel | `6.18.50+rpt-rpi-2712` (`uname -r` on the board), the same kernel as on 2026-11-29 | observed 2026-12-11 |
| DRM device | `/dev/dri/card1`, `vc4`; `card0` present as well (not used) | observed 2026-12-11 |
| Output | connector 35 `HDMI-A-1`, CRTC 94, 1920x1080@60, 20 modes listed | observed 2026-12-11 |
| Planes | primary 83, overlays 107-272 (step 11). Every two-planes, rotate, revoke and recovery run used planes 83 (bottom) and 107 (top), as on 2026-11-29 | observed 2026-12-11 |
| User | an ordinary user in the `video` group; no sudo was used | observed 2026-12-11 |
| Capture | the NanoKVM on the HDMI output, screenshots through its MCP tool at JPEG quality 51 then 52 (two shots back to back, the second judged), 1920x1080 | observed 2026-12-11 |
| Board time of the run of record | 20:36:41 (guard stop) to 21:06 UTC (work directory removed); rows 20:47:00 to 21:05:47 | observed 2026-12-11 |
| Board files | harness, `board-scenarios.sh`, `display-guard.sh` and a marker hook were copied to one `mktemp -d` directory under `/tmp` and removed at the end. `/tmp` was listed before the run and afterwards held exactly the same entries ([`board-after.txt`](board-regression/rpi5-2026-12-11/board-after.txt)) | observed 2026-12-11 |

No package was installed and no module was loaded. The board was not rebooted. No
DRM, udev, seat or boot configuration was changed, on the board or on any farm node,
and vkms was not loaded. — observed 2026-12-11 (the commands of this run, listed under
"Method").

## Display state before and after

The board runs no display manager or compositor. `display-guard.sh detect` printed
nothing (exit 0); `stop` found nothing to stop and `restore` had nothing to restore.
Verbatim except that the unit lines are folded (noted in brackets) and the getty unit name is written out, observed 2026-12-11
([`display-stop.txt`](board-regression/rpi5-2026-12-11/display-stop.txt),
[`display-restore.txt`](board-regression/rpi5-2026-12-11/display-restore.txt); the
board's `date` prints local time, the UTC equivalents are 20:36:41 and 21:05:53):

```
before: display-manager inactive   (and lightdm, gdm, gdm3, sddm, lxdm, xdm, greetd,
                                    weston, cage, cog, sway, plasma-kiosk, kiosk: inactive)
DISPLAY-GUARD none
stop exit 0
state file bytes: 0
```

```
DISPLAY-GUARD none
restore exit 0
after: display-manager inactive    (and the other 13 units: inactive)
(tty1 getty unit) active
HDMI-A-1 connected
harness processes: 0
dmesg lines: 589
```

The display-guard restore verdict is **`DISPLAY-GUARD none`, `restore exit 0`**. No unit
was stopped, so there is no `DISPLAY-GUARD restored <unit> active` line: the state file
was empty. `systemctl is-active` showed all 14 candidate units inactive before and after,
and the tty1 getty active after. dmesg had 589 lines before and after. A KVM screenshot
after the restore showed the tty1 login console again. The display state after the run
matches the state as found. — observed 2026-12-11.

## Method

Read from source: `scripts/board-regression-README.md`, `scripts/board-scenarios.sh`,
`scripts/display-guard-README.md`, `scripts/picture-hook-README.md`. The commands, with
the ssh destination written as `<board>` and the board work directory as `$W`:

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'          # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh mark-hook.sh <board>:$W/
ssh <board> -- 'ls -la /tmp; sh $W/display-guard.sh detect'
ssh <board> -- 'systemctl is-active ...; sh $W/display-guard.sh stop $W/display.state'
ssh <board> -- 'cd $W; setsid -f sh -c "sh ./board-scenarios.sh --out $W/scen --trace \
    --hold 100 --seconds 100 --pause 10 --device /dev/dri/card1 --hook $W/mark-hook.sh \
    ./drm-harness > runner.txt 2>&1; ..."'
# host, at each SHOOT marker: two KVM screenshots back to back, the second kept as
#   pictures/ROW-PHASE-K.jpg and one pictures.log line written (picture-hook format)
ssh <board> -- 'sh $W/display-guard.sh restore $W/display.state; systemctl is-active ...'
scp -r <board>:$W/scen ...;  ssh <board> -- 'rm -rf $W; ls -a /tmp'
sh scripts/board-regression.sh judge RUNDIR --board rpi5 --commit a36eab4 --date 2026-12-11 \
    --source board --capture kvm --evidence EV --out summary.txt
sh scripts/board-regression.sh compare summary.txt docs/board-regression/rpi5-2026-11-29.baseline
BOARD_RUN_BUNDLE_DATE=2026-12-11 sh scripts/board-regression.sh bundle RUNDIR --soc bcm2712 \
    --out docs/board-regression/rpi5-2026-12-11/ --hostname <name>
sh scripts/board-regression.sh compare summary.txt docs/board-regression/rpi5-2026-12-11.baseline
# every committed file through scripts/redact-board-log.sh (no file changed)
```

- **Marker hook.** `mark-hook.sh` only appended `MARK <utc> ROW PHASE [LABEL]` to
  `marks.log` and, at `hold-start` and `restart-start`, a `SHOOT` line 50 s later and a
  `LATE` line 90 s later ([`marks.log`](board-regression/rpi5-2026-12-11/marks.log)).
  It took no picture and judged nothing. — observed 2026-12-11.
- **Holds and KVM timing.** Every hold was 100 s (`--seconds 100`; A2 `--hold 100`, 6000
  frames), and the pictures were taken 50-56 s into each hold (the `pictures.log` times
  against the `MARK` times), as [`board-regression.md`](board-regression.md) §3 asks
  (hold 60 s or more, picture about 50 s in, two shots, judge the second). Only one
  `LATE` screenshot was taken (A1 master, 90 s in, kept out of the judged set); the
  others were skipped because each judged picture already showed the scene of its own
  row where the scene differs from the row before (A2 rotate bars, A4 frozen revoke
  frame with the bar at the left edge, A6 after-recovery green and yellow). — observed
  2026-12-11.
- **Rows, A4 hook.** With `--hook` set, A4's revoke run got `--pre-revoke-ms 3000`
  (default of `A4_PRE_REVOKE_MS`); the hook ignored the `before-revoke` phase, so the
  judged A4 picture is the `hold-start` one after the revoke. — read from source
  (`scripts/board-scenarios.sh`) and observed 2026-12-11 (A4 trace commit count 240 =
  60 frames plus the 180 of the hold). (observed 2026-12-11)
- **Run 1 (not of record).** A first run started 20:36:41Z with the same options. The
  host's ssh session that started it did not return (the background job kept the
  session open), so the A1, A2 and A3-TERM pictures were missed. The run was stopped
  by the operator at 20:46:53Z during A3 (KILL, post-stop), with A1 and A2 PASS
  (its `runner.txt`, not committed, had two lines: `A1 startup PASS` and
  `A2 steady-state PASS`). No harness process was left; the next run started at
  20:47:00Z with `setsid -f`. Run 1 was not judged. This was an operator mistake, not a
  fault of the board or the scripts. — observed 2026-12-11.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/rpi5-2026-12-11/summary.txt).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 83,107 (bottom,top)`, 1 commit / 1 latched; lease evidence `lessee=1 connector=35 crtc=94 primary=83 objects=19`, observed 2026-12-11 | PASS: 2 pictures (two-planes frame with yellow border), observed 2026-12-11 | PASS: 2 trace files ok, 5 lines each, validate/commit/latched seen, observed 2026-12-11 | PASS (observed 2026-12-11) |
| A2 steady-state | PASS: 6000 frames, 3 buffers per plane, 11998 releases in order, 0 dropped, 0 missed vblanks, observed 2026-12-11 | PASS: 1 picture, rotate scene with a white bar outside the blue sample region; blue distance 21.1, red 36.3, tolerance 48.0, observed 2026-12-11 | PASS: 1 trace file, 35999 lines, commit 6000 latched 6000 released 11998, observed 2026-12-11 | PASS (observed 2026-12-11) |
| A3 stop-restart | PASS: TERM exit 0 with `VERDICT two-planes PASS ...; stopped by SIGTERM or SIGINT during the hold, buffers released`; KILL exit 137 after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-11 | PASS: 4 pictures (two TERM/KILL holds, two restarts), observed 2026-12-11 | PASS: 4 trace files ok; all four have 5 lines, commit 1 latched 1 (KILL included), observed 2026-12-11 | PASS (observed 2026-12-11) |
| A4 lease-loss | PASS: 60 frames on planes 83,107, then revoked; `first_attempt=Err(Backend(DeviceLost))`, `device_lost_events=1`, buffers 3,6 released, `still_busy=-`, outputs/planes after 0, observed 2026-12-11 | PASS: 1 picture, frozen revoke frame with the bar at the left edge; blue distance 38.9, red 32.0, "no white frame" and "no yellow frame" edge checks PASS, observed 2026-12-11 | PASS: 1 trace file, 1445 lines, commit 240 latched 240 released 480 device_lost 1, observed 2026-12-11 | PASS (observed 2026-12-11) |
| A5 modeset | PASS: `1920x1080@60 -> 1920x1080@50: 61 commits latched before, 5001 after the switch; 1920x1080@60 restored`, 20 modes listed, observed 2026-12-11 | PASS: 1 picture (two-planes drawing, `--modeset-compare drawing` EXPECT), observed 2026-12-11 | PASS: 1 trace file, 30369 lines, commit 5062 latched 5062, observed 2026-12-11 | PASS (observed 2026-12-11) |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=5,6 last_shown=5,6 not_released=-`; new run `relatched=6001`, `crtc_active_end=true`, observed 2026-12-11 | PASS: 2 pictures, before (blue/red) and after the recovery (green bottom, yellow top), observed 2026-12-11 | PASS: 1 trace file, 72014 lines, commit 12002 latched 12002 released 24000, observed 2026-12-11 | PASS (observed 2026-12-11) |

The wrapper's per-row verdicts, verbatim (stdout of `judge`), observed 2026-12-11:

```
ROW A1 log=PASS picture=PASS trace=PASS row=PASS
ROW A2 log=PASS picture=PASS trace=PASS row=PASS
ROW A3 log=PASS picture=PASS trace=PASS row=PASS
ROW A4 log=PASS picture=PASS trace=PASS row=PASS
ROW A5 log=PASS picture=PASS trace=PASS row=PASS
ROW A6 log=PASS picture=PASS trace=PASS row=PASS
judge exit 0
```

The runner summary, verbatim
([`runner.txt`](board-regression/rpi5-2026-12-11/runner.txt)), observed 2026-12-11:

```
A1 startup PASS host_start=2026-12-11T20:47:00Z host_end=2026-12-11T20:50:20Z host_seconds=200
A2 steady-state PASS host_start=2026-12-11T20:50:20Z host_end=2026-12-11T20:52:00Z host_seconds=100
A3 stop-restart PASS host_start=2026-12-11T20:52:00Z host_end=2026-12-11T20:59:01Z host_seconds=421
A4 lease-loss PASS host_start=2026-12-11T20:59:01Z host_end=2026-12-11T21:00:45Z host_seconds=104
A5 modeset PASS host_start=2026-12-11T21:00:45Z host_end=2026-12-11T21:02:27Z host_seconds=102
A6 display-recovery PASS host_start=2026-12-11T21:02:27Z host_end=2026-12-11T21:05:47Z host_seconds=200
runner exit status: 0
```

### Compare against the new baseline

[`rpi5-2026-12-11.baseline`](board-regression/rpi5-2026-12-11.baseline) is this run's
summary with a header of notes. Verbatim, observed 2026-12-11:

```
$ sh scripts/board-regression.sh compare docs/board-regression/rpi5-2026-12-11/summary.txt docs/board-regression/rpi5-2026-12-11.baseline
SAME: the summary matches the baseline
compare exit 0
```

Known not-PASS legs in the new baseline: **none**. Notes kept in its header (none
changes a verdict):

- **A6 passes the log leg with `still_busy=5,6`.** The row judges buffer release by
  `not_released` (commit `5c8ccd6`, read from source `scripts/board-scenarios.sh`), and
  `not_released=-`. The engine still leaves the two on-screen buffers `Scanning` after
  the master loss; that is the behaviour plan #454 is about, and A6 no longer detects
  it. — observed 2026-12-11.
- **A2 picture depends on the bar position.** The rotate EXPECT samples fixed regions
  while the bars move. This time no bar lay in the blue sample region. — observed
  2026-12-11; read from source (the EXPECT `scenario-expect.py --scenario rotate` wrote).
- **Weak picture evidence for A1, A3, A5 and A6-before.** See "Notes" below. A4 is
  not in this list: its EXPECT rejects the two-planes frame (commit `f06c8dfe`, read
  from source).

## Compared with 2026-11-29

The earlier run used the same board, kernel, DRM device and planes, at commit `ea7eb76`
with 80 s holds ([`board-regression-rpi5-2026-11-29.md`](board-regression-rpi5-2026-11-29.md)).
The compare output against its baseline, verbatim
([`compare-2026-11-29.txt`](board-regression/rpi5-2026-12-11/compare-2026-11-29.txt)),
observed 2026-12-11:

```
$ sh scripts/board-regression.sh compare docs/board-regression/rpi5-2026-12-11/summary.txt docs/board-regression/rpi5-2026-11-29.baseline
CHANGED A2 picture: baseline=FAIL run=PASS
CHANGED A2 row: baseline=FAIL run=PASS
CHANGED A6 log: baseline=FAIL run=PASS
CHANGED A6 row: baseline=FAIL run=PASS
DIFFERENT: 4 change(s) against the baseline
compare exit 1
```

Four changes, all FAIL to PASS, in two rows. Each is explained here; none is a
regression.

- **A6 log (and so A6 row), FAIL → PASS: a change of the rule, not of the engine.** On
  2026-11-29 the runner failed A6 with `failed: buffers still held after the loss: 5,6`
  because it judged `still_busy` (observed 2026-11-29, `A6/result.txt` of that run).
  Commit `5c8ccd6` ("board-scenarios.sh A6: judge buffer release by not_released, as
  recovery.rs does", after `ea7eb76`) changed the rule (read from source, `git log --
  scripts/board-scenarios.sh`). This run shows the same engine state, `still_busy=5,6
  last_shown=5,6`, with `not_released=-`, and so passes (observed 2026-12-11). The
  harness's own line is unchanged: `no buffer held beyond the last latched frame (5,6)`
  on both dates. The plan #454 behaviour is still present; only the runner no longer
  fails on it. — observed 2026-12-11 compared with observed 2026-11-29.
- **A2 picture (and so A2 row), FAIL → PASS: the bar was elsewhere.** On 2026-11-29 a
  moving white bar lay inside the blue sample region (x 0.02-0.24) of the rotate EXPECT,
  blue distance 54.0 against tolerance 48.0 (observed 2026-11-29). This time the judged
  picture had the bar near x 0.46 and the blue region measured distance 21.1 (observed
  2026-12-11). The EXPECT was not changed for rotate between the two commits (inferred
  from the git log of `scripts/scenario-expect.py`, whose later commits touch revoke,
  WP0 and other scenes), so the verdict change comes from the timing of the picture,
  as the 2026-11-29 baseline header predicted. The log and trace legs of A2 passed on
  both dates. — observed 2026-12-11 compared with observed 2026-11-29.

Other differences that change no verdict:

| Row | 2026-11-29 at `ea7eb76` (observed 2026-11-29) | 2026-12-11 at `a36eab4` (observed 2026-12-11) | Difference |
| --- | --- | --- | --- |
| row A1 | PASS / PASS / PASS; no lease evidence line | PASS / PASS / PASS; `kernel-lease: lease route=kernel ... connector=35 crtc=94 primary=83 ... objects=19` | the runner now writes the lease evidence (commit `4b9f8cd3`, read from source) |
| row A2 | 4800 frames (80 s), 9598 releases, 0 dropped | 6000 frames (100 s), 11998 releases, 0 dropped | longer hold chosen for this run; releases = 2*(frames-1)+0 on both dates |
| row A3 | TERM exit 0 with no `VERDICT` line in `result.txt`; KILL trace 1 line (header only) | TERM exit 0 with `VERDICT two-planes PASS ...; stopped by SIGTERM or SIGINT ...`; KILL trace 5 lines (commit 1, latched 1) | the TERM verdict is now judged (commit `4b9f8cd3`, read from source). The KILL trace now holds the commit and latch made before the kill; the trace leg needs only its shape. Cause not measured: kill timing or a sink flush change (inferred), as seen on the RPi4 on 2026-12-08 |
| row A4 | trace commit 60 latched 60 released 120, 365 lines; picture taken 73 s into the hold, judged against the revoke EXPECT of that commit | trace commit 240 latched 240 released 480, 1445 lines; picture 56 s in, after the revoke, judged with the edge-strip checks | the hook now gets a `before-revoke` phase and the revoke run a 3000 ms `--pre-revoke-ms` hold, whose 180 frames are traced (commits `2cd0f9c8`, `a778bfac`, `a8273ac4`, read from source). `VERDICT` still says 60 frames. The revoke EXPECT now has "no white frame" and "no yellow frame" edge strips that reject the two-planes frame (commit `f06c8dfe`, read from source), so the A4 picture PASS is no longer satisfied by a stale frame of the A3 restart |
| row A5 | 4001 commits after the switch (80 s) | 5001 after the switch (100 s) | longer hold |
| row A6 | relatched 4801, trace commit 9602 | relatched 6001, trace commit 12002 | longer hold; `first=error:validate:Backend(Platform(13))`, `still_busy=5,6` unchanged |

No log or trace verdict got worse. Kernel, connector, CRTC, planes and the A5 mode pair
are the same on both dates. — observed 2026-12-11 compared with observed 2026-11-29.

## Notes

- **KVM lag was below 50 s this time.** Every judged picture showed a scene consistent
  with its own row where that can be told apart: the A2 picture shows the rotate bars
  50 s after `hold-start`, the A4 picture the frozen revoke frame (the A3 restart before
  it drew no bars), and the second A6 picture the green/yellow after-recovery scene
  50 s after its `hold-start`. On 2026-11-29 the lag was over 73 s (observed
  2026-11-29). The lag is a property of the capture path and varies; it was not
  measured beyond this. — observed 2026-12-11.
- **Stale pictures can still pass.** The two-planes, modeset-drawing and A6-before
  scenes share the blue bottom and red top colours of the scene before them, so the A1,
  A3, A5 and A6-before picture PASS verdicts say the colours were right, not that the
  frame was this row's. The screenshots of these rows have the same byte sizes as each
  other (49634 then 49632), as expected of identical frames. — observed 2026-12-11;
  inferred for the weak-evidence reading, as on 2026-11-29.
- **Trace `commit=` counts only committed frames.** In A6 the `trace:` line says
  `commit=12002`; the harness also made one refused commit after the loss
  (`second=error:commit:Backend(Rejected)`), counted as `commit_err` in
  `recovery.trace-check` (already recorded on the RPi4 page of 2026-12-08). —
  observed 2026-12-11.

## Result directory

[`board-regression/rpi5-2026-12-11/`](board-regression/rpi5-2026-12-11/) holds:

- for each row, `result.txt`, the harness logs, the traces, `*.trace-check` and the
  (empty) `*.trace-check.err`;
- `summary.txt` (the wrapper's summary), `compare-2026-11-29.txt` (the compare against
  the 2026-11-29 baseline);
- `runner.txt` (runner stdout and exit status), `marks.log` (the marker hook's lines);
- `display-stop.txt`, `display-restore.txt`, `board-after.txt` (`/tmp` after cleanup);
- `pictures/pictures.log` (picture-hook format, one line per judged picture) and the
  camera-check output of each picture (`*.check.txt`);
- the bundle
  [`scenarios-2026-12-11-regression-bcm2712.txt`](board-regression/rpi5-2026-12-11/scenarios-2026-12-11-regression-bcm2712.txt),
  with every row's `result.txt`, kernel `6.18.50+rpt-rpi-2712` and a relative command
  line (`board-regression.sh bundle --soc bcm2712`, exit 0, its own scrub and secrets
  check passed).

Not committed for size: `A2/rotate.trace`, `A5/modeset.log`, `A5/modeset.trace`,
`A6/recovery.log` and `A6/recovery.trace` (each over 300 kB), and the 11 judged KVM
JPEGs. Their sha256, sizes and line counts are in
[`omitted-files.sha256.txt`](board-regression/rpi5-2026-12-11/omitted-files.sha256.txt).
The first and last 40 lines of the A6 log are in
[`A6/recovery.log.excerpt.txt`](board-regression/rpi5-2026-12-11/A6/recovery.log.excerpt.txt).
The `*.trace-check` counts are those of the full files. Every committed file passed
through `scripts/redact-board-log.sh` unchanged, and `scripts/check-no-board-secrets.sh`
over the files of the directory printed clean. — observed 2026-12-11.

## Defects seen (described, not fixed)

- **`board-regression.sh bundle` needs the `--out` directory to exist.** With a new
  directory it printed `board-run-bundle: no output directory` (exit 2); after
  `mkdir` it worked. The README says nothing about it. — observed 2026-12-11.
- **A4 `VERDICT` and trace counts differ by the pre-revoke hold.** `VERDICT revoke PASS
  60 frames ...` while the trace has 240 commits; the runner's comparison accounts for (observed 2026-12-11)
  the hold (read from source, `scripts/board-scenarios.sh` header), but a reader of
  `result.txt` alone may not. Not a fault; noted for the next reader. — observed
  2026-12-11.
- **A6 passes with the on-screen buffers still busy** (already recorded on 2026-12-03
  and 2026-12-08 for the RPi4). This is the rule, not a script bug. — observed
  2026-12-11.
