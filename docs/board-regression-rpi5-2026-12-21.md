# Board regression run: Raspberry Pi 5 (BCM2712, vc4), KVM capture, observed 2026-12-21

This is the fifth X-05 board regression run on the Raspberry Pi 5. It reruns rows
A1-A6 of [`board-scenarios.md`](board-scenarios.md) at the tip of `main` and compares
the result with the latest RPi5 baseline,
[`rpi5-2026-12-14.baseline`](board-regression/rpi5-2026-12-14.baseline) (page
[`board-regression-rpi5-2026-12-14.md`](board-regression-rpi5-2026-12-14.md): A1-A6 all
PASS, capture kvm, at `f8f5f753`). The method is the one of 2026-12-14:
`scripts/board-scenarios.sh --trace` over `tools/drm-harness` on the board, pictures
from the KVM on the HDMI output during the holds, and
[`scripts/board-regression.sh`](../scripts/board-regression.sh) judging the fetched run
on the host (method and pass rule: [`board-regression.md`](board-regression.md);
wrapper: [`scripts/board-regression-README.md`](../scripts/board-regression-README.md)).

**Result: 23 of 24 legs PASS. One leg is FAIL: the A2 picture (row A2 therefore FAIL).**
The log and trace legs of all six rows PASS and the log verdicts and every harness count
are the same as on 2026-12-14. `compare` against the 2026-12-14 baseline prints two
changes, `A2 picture: baseline=PASS run=FAIL` and `A2 row: baseline=PASS run=FAIL`. The A2
picture leg is known to depend on where the moving bar is when the picture is taken
(the 2026-12-14 baseline says so); an A2-only rerun the same day gave one FAIL and one
PASS picture (section "A2 picture and the A2-only rerun"). The run does not show a
regression of the engine (inferred from the log and trace legs and the unchanged counts).
— observed 2026-12-21; the last sentence is inferred.

## Portability evidence only

This run is portability evidence (SoW §5.4: the HVS backend is a portability target;
SoW §10: hardware integration scenarios, structured traces and camera verification).
These runs never count toward M1, M2 or M3. M1 is the i.MX95 Linux run, M2 the i.MX95
Zephyr comparison and M3 the AM62P run. No row of this page satisfies an acceptance
condition of those milestones.

Tags: **observed 2026-12-21** (seen in this run; the board's `date -u` agreed with the
host's `date -u` to within a second), **observed 2026-12-14** (quoted from the
2026-12-14 page or its directory), **read from source** (file or commit named),
**inferred** (a conclusion, not seen), **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `8d052963` (`8d052963e746ecee2d44fe927ff94955b35cc7cd`, tip of `main` this item started from). Nothing under `crates/composition-drm`, `tools/drm-harness` or the regression scripts changed after `2048e55a` | observed 2026-12-21 (commit); read from source (`git log`) for the last-change statement |
| Harness | `scripts/cross-aarch64.sh` at that commit (rustc 1.100.1), static `aarch64-unknown-linux-musl` ELF, 2184216 bytes, sha256 `7bd7fd3cd85d5e75f386ec145652881414867c46c9e71fbb8a35bc1d5bd4ff45` on the host; copied to the board with scp and made executable there with `chmod +x` (scp drops the execute bit). The sha256 depends on the checkout path | observed 2026-12-21 |
| Board | Raspberry Pi 5 Model B, Raspberry Pi OS Lite (Debian 13) (the tty1 banner) | observed 2026-12-21 |
| Kernel | `6.18.50+rpt-rpi-2712` (`uname -r` on the board), the same kernel as on 2026-12-12 and 2026-12-14 | observed 2026-12-21 |
| DRM device | `/dev/dri/card1`, `vc4`; `card0` and `renderD128` present (not used) | observed 2026-12-21 |
| Output | connector 35 `HDMI-A-1`, CRTC 94, 1920x1080@60, 20 modes listed (the run's own log) | observed 2026-12-21 |
| Planes | every two-planes, rotate, revoke and recovery run used planes 83 (bottom) and 107 (top), as on 2026-12-14 | observed 2026-12-21 |
| User | an ordinary user; no sudo was used | observed 2026-12-21 |
| Capture | the NanoKVM on the HDMI output, screenshots through its MCP tool, 1920x1080 JPEG, one shot per call | observed 2026-12-21 |
| Board time of the run of record | 06:41:27 (A1 first hold-start) to 07:00:14 UTC (A6 end) | observed 2026-12-21 |
| Board files | harness, `board-scenarios.sh`, `display-guard.sh` and `board-hook-marker.sh` copied to one `mktemp -d` directory under `/tmp`, removed at the end. The display-guard state file was given as an absolute path under `/tmp`. `/tmp` listed before ([`board-before.txt`](board-regression/rpi5-2026-12-21/board-before.txt)) and after the removal ([`board-after.txt`](board-regression/rpi5-2026-12-21/board-after.txt)); the entries are the same | observed 2026-12-21 |

No package was installed and no module was loaded. The board was not rebooted. No
DRM, udev, seat or boot configuration was changed, and no process was left running
(`pgrep drm-harness` counted 0 after each run). The serial console was not used. —
observed 2026-12-21.

**An earlier attempt of this task was interrupted and left a work directory on the
board.** At the first probe (06:41:02 UTC) `/tmp` held one more `rg.*` directory than
the 2026-12-21 before-listing. Its `runner.txt` and `m.log` showed A1-A6 PASS and DONE,
no harness process ran, but none of its KVM pictures reached the host, so it is not a
run of record and nothing from it is judged. I removed the directory before
`board-before.txt` was taken. See
[`board-first-probe.txt`](board-regression/rpi5-2026-12-21/board-first-probe.txt). —
observed 2026-12-21.

## Display state before and after

The board runs no display manager or compositor. `display-guard.sh detect` printed
nothing (exit 0), `stop` printed `DISPLAY-GUARD none` (exit 0, empty state file) and
`restore` printed `DISPLAY-GUARD none` (exit 0), so no unit was stopped and none needed
restoring, in the run and in the A2-only rerun. `dmesg` had 596 lines at the first probe and
596 after both runs (no new kernel message). After the runs `HDMI-A-1` was `connected` and
`enabled`, and `/sys/kernel/debug/dri/1/state` showed CRTC 94 active with the primary plane
83 holding an fb allocated by `fbcon` (observed 2026-12-21 07:18 UTC). Files:
[`display-stop.txt`](board-regression/rpi5-2026-12-21/display-stop.txt),
[`display-restore.txt`](board-regression/rpi5-2026-12-21/display-restore.txt). — observed
2026-12-21.

**KVM check of the restored display: late.** The KVM kept returning frames of the A2
rotate scene (bar at changing positions) for at least 15 minutes after the last harness
exit (07:03:24 UTC); shots at 07:03:50 and 07:18 still showed it, while the board's DRM
state already belonged to fbcon. A shot at about 07:19 UTC showed the tty1 console again,
with the same login banner and boot messages as before the run. The console picture shows
the board's address, so it is not committed. — observed 2026-12-21. That the KVM output
lags the board by minutes after a mode/scene change is observed here; its cause and size
are not measured.

## Method

Read from source: `scripts/board-regression-README.md`, `scripts/board-scenarios.sh`,
`scripts/board-hook-marker-README.md`, `scripts/display-guard-README.md`,
`docs/kvm-picture-check.md`. Commands, with the ssh destination written as `<board>` and
the board work directory as `$W`:

```
scripts/cross-aarch64.sh                                          # drm-harness, probe
ssh <board> -- 'date -u; ls -la /tmp'                              # board-before.txt
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'                           # -> $W
scp drm-harness board-scenarios.sh display-guard.sh board-hook-marker.sh <board>:$W/
ssh <board> -- 'cd $W; chmod +x drm-harness *.sh; sh ./display-guard.sh detect; \
    sh ./display-guard.sh stop $W/display.state'
ssh <board> -- 'cd $W; HWL_MARKER_FILE=$W/m.log setsid -f sh -c "sh ./board-scenarios.sh \
    --out $W/scen --trace --hold 100 --seconds 100 --pause 10 --device /dev/dri/card1 \
    --hook \"sh $W/board-hook-marker.sh\" ./drm-harness > runner.txt 2>&1; echo DONE >> m.log"'
# host: poll m.log; take KVM shots late in each hold, keep the first one that shows the row's own scene
ssh <board> -- 'sh ./display-guard.sh restore $W/display.state'
scp -r <board>:$W/scen RUNDIR/scenarios; scp <board>:$W/runner.txt <board>:$W/m.log RUNDIR/
ssh <board> -- 'rm -rf $W; date -u; ls -la /tmp'                    # board-after.txt
sh scripts/board-regression.sh judge RUNDIR --board rpi5 --commit 8d052963 --date 2026-12-21 \
    --source board --capture kvm --evidence EV --out RUNDIR/summary.txt
sh scripts/board-regression.sh compare RUNDIR/summary.txt docs/board-regression/rpi5-2026-12-14.baseline
BOARD_RUN_BUNDLE_DATE=2026-12-21 sh scripts/board-regression.sh bundle RUNDIR --soc bcm2712 \
    --out docs/board-regression/rpi5-2026-12-21/ --hostname <name>
```

- **No script was changed.** — observed 2026-12-21.
- **Marker hook.** `board-hook-marker.sh` only appended `UTC ROW PHASE LABEL` lines
  ([`marks.log`](board-regression/rpi5-2026-12-21/marks.log)); it took no picture and judged
  nothing. The host polled that file and took the screenshots by hand through the KVM
  tool (no KVM URL or credential is held on this machine, so `kvm-marker-watch.sh` could
  not be used). — observed 2026-12-21.
- **Holds.** Every hold was 100 s (`--seconds 100`; A2 `--hold 100`, 6000 frames). —
  observed 2026-12-21.
- **A4 hook.** With `--hook` set, A4's revoke run got `--pre-revoke-ms 3000`; the hook has
  no `before-revoke` action, so the judged A4 picture is the one after the revoke (trace
  commit count 240 = 60 frames plus the 180 of the hold). — read from source
  (`scripts/board-scenarios.sh`) and observed 2026-12-21.
- **One run of record.** The full run was started once. The A2-only rerun is a second,
  separate run (see below), kept in its own directory; it does not replace any leg of the
  run of record. — observed 2026-12-21.

## KVM deviations

The 2026-12-14 method asks for two shots about 50 s into a hold and judges the second.
This KVM was slower this time, so the shots were taken 55-100 s into the hold and a shot
was kept only after an earlier one showed a stale frame. The picture times are in
[`pictures.log`](board-regression/rpi5-2026-12-21/pictures/pictures.log).

- **Stale frames.** 12 shots of the run (and 2 of the A2-only rerun) were not judged because they showed the scene of the row
  before (or, for the first two A1 shots, the tty1 console). They are not committed
  (the console ones print the board's address); their sha256 are in
  [`files.sha256.txt`](board-regression/rpi5-2026-12-21/files.sha256.txt). By row: A1
  2 (console), A2 2, A3 TERM hold 2 (the A2 bar scene, still moving, 64-68 s after the A3
  hold-start), A4 2, A5 2 (the A4 frozen revoke frame, 98 s and 101 s into the A5 hold),
  A6 second hold 2 (the first-hold two-planes scene); the rerun's two were the A6 after-recovery scene. — observed 2026-12-21.
- **A5 picture is not clearly the A5 scene.** The A5 hold ran 06:55:12-06:56:53 UTC. Its
  shots at 06:56:50 and :53 still showed the A4 frame, and the judged shot at 06:57:00
  came 7 s after the A5 hold-end, with the A6 first hold (the same two-planes scene) already
  running. The picture shows the two-planes colours, which A5 and A6-before both draw.
  So its PASS says only that the colours are right (inferred), not that the frame is
  from A5's mode switch. — observed 2026-12-21; the reading is inferred.
- **A3 restart pictures** were taken at 06:49:07 (50 s into the TERM restart hold) and
  06:52:47 (about 59 s into the KILL restart hold). Their scene is the same as the hold
  before it, so they do not separate "this run" from "the one before". — observed
  2026-12-21; the last sentence is inferred.
- **Not measured:** the KVM lag itself and its cause. It was 0-100 s during the run and
  minutes after the last hold.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/rpi5-2026-12-21/summary.txt).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 83,107 (bottom,top)`, 1 commit / 1 latched; lease `lessee=1 connector=35 crtc=94 primary=83 objects=19`, observed 2026-12-21 | PASS: 2 pictures (two-planes frame with yellow border, shot 06:42:22 and 06:43:59), blue distance 21.1, red 32.2, tolerance 40.0, observed 2026-12-21 | PASS: 2 trace files ok, 5 lines each, validate/commit/latched seen, observed 2026-12-21 | PASS (observed 2026-12-21) |
| A2 steady-state | PASS: 6000 frames, 3 buffers per plane, 11998 releases in order, 0 dropped, 0 missed vblanks, observed 2026-12-21 | **FAIL**: 1 picture (rotate scene, white bar at x about 0.026-0.042, inside the blue sample region x 0.02-0.24); blue distance 58.1 against tolerance 48.0, red 32.1; the leg depends on the bar position, see below, observed 2026-12-21 | PASS: 1 trace file, 35999 lines, commit 6000 latched 6000 released 11998, observed 2026-12-21 | **FAIL** (picture leg; observed 2026-12-21) |
| A3 stop-restart | PASS: TERM exit 0 with `VERDICT two-planes PASS ...; stopped by SIGTERM or SIGINT during the hold, buffers released`; KILL exit 137 after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-21 | PASS: 4 pictures (two TERM/KILL holds, two restarts), blue 21.1, red 32.2 in all four, observed 2026-12-21 | PASS: 4 trace files ok, all 5 lines, commit 1 latched 1 (KILL included), observed 2026-12-21 | PASS (observed 2026-12-21) |
| A4 lease-loss | PASS: 60 frames on planes 83,107, then revoked; `first_attempt=Err(Backend(DeviceLost))`, `device_lost_events=1`, buffers 3,6 released, `still_busy=-`, outputs/planes after 0, observed 2026-12-21 | PASS: 1 picture, frozen revoke frame with the bar near the left edge; blue distance 38.5, red 32.2, "no white frame" 21.1 and "no yellow frame" 32.7 edge checks PASS, tolerance 48.0, observed 2026-12-21 | PASS: 1 trace file, 1445 lines, commit 240 latched 240 released 480 device_lost 1, observed 2026-12-21 | PASS (observed 2026-12-21) |
| A5 modeset | PASS: `1920x1080@60 -> 1920x1080@50: 61 commits latched before, 5001 after the switch; 1920x1080@60 restored`, 20 modes listed, observed 2026-12-21 | PASS: 1 picture (two-planes colours, `--modeset-compare drawing`), blue 21.1, red 32.2, tolerance 40.0; weak, taken after the row's hold-end (see "KVM deviations"), observed 2026-12-21 | PASS: 1 trace file, 30369 lines, commit 5062 latched 5062, observed 2026-12-21 | PASS (observed 2026-12-21) |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=5,6 last_shown=5,6 not_released=-`; new run `relatched=6001`, `crtc_active_end=true`, observed 2026-12-21 | PASS: 2 pictures, before (blue/red, 21.1/32.2) and after the recovery (green bottom distance 32.0, yellow top 29.2, tolerance 40.0), observed 2026-12-21 | PASS: 1 trace file, 72014 lines, commit 12002 latched 12002 released 24000, observed 2026-12-21 | PASS (observed 2026-12-21) |

The wrapper's per-row verdicts, verbatim (stdout of `judge`), observed 2026-12-21:

```
ROW A1 log=PASS picture=PASS trace=PASS row=PASS
ROW A2 log=PASS picture=FAIL trace=PASS row=FAIL
ROW A3 log=PASS picture=PASS trace=PASS row=PASS
ROW A4 log=PASS picture=PASS trace=PASS row=PASS
ROW A5 log=PASS picture=PASS trace=PASS row=PASS
ROW A6 log=PASS picture=PASS trace=PASS row=PASS
```

The runner summary, verbatim
([`runner.txt`](board-regression/rpi5-2026-12-21/runner.txt)), observed 2026-12-21:

```
A1 startup PASS host_start=2026-12-21T06:41:27Z host_end=2026-12-21T06:44:47Z host_seconds=200
A2 steady-state PASS host_start=2026-12-21T06:44:47Z host_end=2026-12-21T06:46:27Z host_seconds=100
A3 stop-restart PASS host_start=2026-12-21T06:46:27Z host_end=2026-12-21T06:53:28Z host_seconds=421
A4 lease-loss PASS host_start=2026-12-21T06:53:28Z host_end=2026-12-21T06:55:12Z host_seconds=104
A5 modeset PASS host_start=2026-12-21T06:55:12Z host_end=2026-12-21T06:56:53Z host_seconds=101
A6 display-recovery PASS host_start=2026-12-21T06:56:53Z host_end=2026-12-21T07:00:14Z host_seconds=201
```

### A2 picture and the A2-only rerun

The A2 scene is a white bar moving over a blue bottom plane and a red top plane. The
`camera-check` blue region (x 0.02-0.24) is sampled on a 16 x 16 grid, so a 32-pixel bar
inside it weighs one or two of 16 sample columns. This is the same effect the 2026-12-14
baseline notes record (blue distance 38.9 on 2026-12-14, 39.0 on 2026-12-12, 21.1 on
2026-12-11, tolerance 48.0). On 2026-12-21 the judged picture (bar at x about 0.026-0.042)
measured blue (45.9, 65.4, 140.0), distance 58.1. — observed 2026-12-21; the sampling
explanation is inferred.

To see whether this is the picture or the run, row A2 was run once more by itself
(`board-scenarios.sh --rows A2`, same options and harness, 07:01:44-07:03:24 UTC, display
guard stop and restore as before, board files removed afterwards). Its log verdict is
`VERDICT rotate PASS` with the same counts as the run of record. Two shots were kept
([`rerun-A2/`](board-regression/rpi5-2026-12-21/rerun-A2/)); `camera-check` gives:

| Shot | Bar at | blue distance | red distance | verdict |
| --- | --- | --- | --- | --- |
| 07:03:02 | x about 0.04-0.057 | 58.6 | 36.7 | FAIL (tolerance 48.0) |
| 07:03:18 | x about 0.123-0.14 | 39.3 | 36.7 | PASS |

`board-regression.sh judge` on the rerun directory (A2 only, both shots in
`pictures.log`) gives `ROW A2 log=PASS picture=FAIL trace=PASS row=FAIL`, because the wrapper
judges every picture of a row; the A2 picture leg of the rerun is therefore also FAIL
by the wrapper's rule. — observed 2026-12-21. The two shots of one hold, 16 s apart, give
opposite verdicts, so the A2 picture leg judges the bar position, not the engine
(inferred). Not measured: the pass rate over more shots.

The rerun is **not** merged into the run of record: the baseline and `compare` below
use the run of record as it was judged. — observed 2026-12-21.

**Note 2026-12-22 (the text above stays the record of 2026-12-21).** The A2 picture leg
is now judged by the per-channel median (`"stat": "median"`), which the bar position
cannot move. The run of record's A2 picture moves from FAIL (blue 58.1) to PASS (blue 21.1),
and the rerun's two shots from FAIL/PASS (58.6, 39.3) to PASS/PASS (21.1 both) — observed
2026-12-22. [`baseline`](board-regression/rpi5-2026-12-21.baseline) and `summary.txt` carry
the new A2 lines with a dated note; the lines as judged that day are in
`summary-as-run.txt`. Details: [`a2-passrate/rejudge.md`](a2-passrate/rejudge.md).

### Compare against the 2026-12-14 baseline

Verbatim ([`compare-2026-12-14.txt`](board-regression/rpi5-2026-12-21/compare-2026-12-14.txt)),
observed 2026-12-21:

```
$ sh scripts/board-regression.sh compare docs/board-regression/rpi5-2026-12-21/summary.txt docs/board-regression/rpi5-2026-12-14.baseline
CHANGED A2 picture: baseline=PASS run=FAIL
CHANGED A2 row: baseline=PASS run=FAIL
DIFFERENT: 2 change(s) against the baseline
compare exit 1
```

`BOARD rpi5`, `CAPTURE kvm`, `SOURCE board`, `PALETTE harness` and the other 22 legs match
the 2026-12-14 baseline. — observed 2026-12-21.

### The new baseline

[`rpi5-2026-12-21.baseline`](board-regression/rpi5-2026-12-21.baseline) is this run's
summary with a header of notes; it replaces nothing and the 2026-12-14 baseline stays as
the record of that run. `compare` of the summary against it prints `SAME: the summary
matches the baseline`. Known not-PASS legs: **A2 picture** (and so the A2 row). A later
run that passes the A2 picture will print `CHANGED A2 picture`, as the notes in the
baseline say. — observed 2026-12-21.

## What did not change since 2026-12-14

| Item | 2026-12-14 at `f8f5f753` (observed 2026-12-14) | 2026-12-21 at `8d052963` (observed 2026-12-21) | Note |
| --- | --- | --- | --- |
| Harness counts | A1/A3 `commit=1 latched=1 lines=5`; A2 `35999` lines, commit 6000; A4 `commit=240 ... lines=1445`; A5 `commit=5062 ... lines=30369`; A6 `commit=12002 ... lines=72014`, `still_busy=5,6 not_released=-` | identical | no library behaviour moved in A1-A6 (inferred from the identical counts) |
| Harness binary | 1902232 bytes | 2184216 bytes | grew (fence sources, palette and probe code added since; read from source: `git log f8f5f753..HEAD -- tools/drm-harness crates/composition-drm`) |
| Runner time of A1..A6 | 201, 100, 421, 104, 101, 200 s | 200, 100, 421, 104, 101, 201 s | — |
| dmesg lines before/after | 588 / 588 | 596 / 596 (the board has been up longer) | no kernel message during the runs |
| Picture of A4 | blue 38.9, red 32.0 | blue 38.5, red 32.2 | frozen revoke frame, bar near the left edge, both dates |
| After-recovery picture of A6 | green 30.2, yellow 29.3 | green 32.0, yellow 29.2 | same verdict |
| Pictures of A1, A3, A5, A6-before | blue 21.1, red 32.0 | blue 21.1, red 32.2 | JPEG bytes differ from 2026-12-14 (53507/51067 bytes against 49632); the measured colours are the same to within 0.2 |

## Notes

- **Stale pictures can still pass.** The two-planes, modeset-drawing and A6-before
  scenes share the blue bottom and red top colours of the scene before them, so the A1,
  A3, A5 and A6-before PASS verdicts say the colours were right, not that the frame was
  this row's. This run produced more stale frames than 2026-12-14 (12 against 3). A2
  (bars), A4 (edge strips) and A6-after (green/yellow) show their own row. — observed
  2026-12-21; the weak-evidence reading is inferred.
- **A6 still passes with `still_busy=5,6`** (the behaviour plan #454 is about); the
  runner judges `not_released=-`. Unchanged since 2026-11-29. — observed 2026-12-21.
- **Trace `commit=` counts only committed frames.** In A6 one refused commit after the
  loss is counted as `commit_err`. — observed 2026-12-21.

## Result directory

[`board-regression/rpi5-2026-12-21/`](board-regression/rpi5-2026-12-21/) holds, for
each row, `result.txt`, the harness logs, traces, `*.trace-check` and `*.trace-check.err`;
`summary.txt`, `compare-2026-12-14.txt`, `runner.txt`, `marks.log`, `palette`,
`display-stop.txt`, `display-restore.txt`, `board-before.txt`, `board-after.txt`,
`board-first-probe.txt`; `pictures/` with the 11 judged KVM JPEGs (1920x1080, scene frames
only, no console text), `pictures.log` and the `camera-check` output of each
(`*.check.txt`); `rerun-A2/` (the A2-only rerun: result, log, trace-check, two pictures and
their checks, summary, runner, marks); the bundle
[`scenarios-2026-12-21-regression-bcm2712.txt`](board-regression/rpi5-2026-12-21/scenarios-2026-12-21-regression-bcm2712.txt)
(kernel `6.18.50+rpt-rpi-2712`, `board-regression.sh bundle --soc bcm2712`, exit 0); and
[`files.sha256.txt`](board-regression/rpi5-2026-12-21/files.sha256.txt).

Not committed for size: `A2/rotate.trace`, `A5/modeset.log`, `A5/modeset.trace`,
`A6/recovery.log` and `A6/recovery.trace` of the run, and `rerun-A2/A2/rotate.trace` (each
over 300 kB). Their sha256, sizes and line counts are in `files.sha256.txt`; the five
logs and traces of the run pass through `scripts/redact-board-log.sh` unchanged. The
first and last 40 lines of the A6 log are in `A6/recovery.log.excerpt.txt`. The 14
stale or console KVM shots (12 of the run, 2 of the rerun) are not committed either (the two console shots print the
board's address). Pictures were checked for identifying content: the committed JPEGs are
the harness scenes only. — observed 2026-12-21.

## Defects seen (described, not fixed)

- **A2 picture leg depends on the bar position** (see "A2 picture and the A2-only
  rerun"): the 16 x 16 sample grid over the blue region weighs the white bar by one or two
  columns, and the margin to the tolerance of 48.0 is small. Not fixed here (no script
  change in this item). — observed 2026-12-21.
- **KVM frame lag** was larger than on 2026-12-14: after most row changes the first shot
  or two showed the row before, and after the run the rotate scene was still returned for
  15 minutes. — observed 2026-12-21.
- **`kvm-marker-watch.sh` needs a KVM URL** this task machine does not hold, so the
  pictures were taken by hand from the marker file. — observed 2026-12-21.

## Not measured

- The KVM lag itself and its cause; whether the A5 picture would show the mode switch if
  taken inside the A5 hold.
- The A2 picture pass rate over more shots of the hold.
- Any fence scenario (F1-F4): `board-scenarios.sh` does not run them.

## End state of the board

Checked over ssh at 2026-12-21 07:19:52 UTC, after both runs, the `/tmp` cleanup and the
display restore:

- `uname -r` `6.18.50+rpt-rpi-2712`, up 18 h 30 min (not rebooted), no failed systemd unit,
  `pgrep drm-harness` 0.
- `/tmp` holds only the entries it held before the run (`.font-unix`, `.ICE-unix`,
  `.X11-unix`, `.XIM-unix` and the two root-owned `systemd-private-*` directories); no
  `rg.*` work directory is left.
- `HDMI-A-1` `connected` and `enabled`, active VT `tty1`, `dmesg` 596 lines (same as at
  the first probe).
- A KVM shot at about 07:19 UTC showed the tty1 console again (see "Display state before
  and after"; the KVM had lagged for 15 minutes before that).
- The serial console was not used and the board was not power-cycled.

The board is as found. — observed 2026-12-21.
