# Board regression run: NanoPC-T6 (RK3588, rockchip VOP2), KVM capture, observed 2026-12-19

This is the fourth X-05 board regression run on the FriendlyElec NanoPC-T6, a rerun at
the integration tip `7c8763015f25` after the run of 2026-12-15 at `b62f140`
([`board-regression-nanopc-t6-2026-12-15.md`](board-regression-nanopc-t6-2026-12-15.md),
not edited). It is regression evidence for X-02: A1-A6 with `--trace` and KVM capture at
the tip, judged with the harness colours (the default palette, no colours file). It was
made with [`scripts/board-regression.sh`](../scripts/board-regression.sh) (method and
pass rule: [`board-regression.md`](board-regression.md)) on rows A1-A6 of
[`board-scenarios.md`](board-scenarios.md), with `scripts/board-scenarios.sh --trace`
over `tools/drm-harness` on the board. Pictures came from the leased NanoKVM on the HDMI
output, taken from the host at the board's markers. The wrapper judged the fetched result
on the host.

**Every leg of every row passed (judge exit 0), and the compare against the 2026-12-15
baseline printed `SAME`.** No log, trace or picture leg changed, so no regression is
recorded. The new baseline has no known not-PASS leg.

## Portability evidence only

This run is portability evidence (SoW §5.4, §10).
These runs never count toward M1, M2 or M3.
M1 is the i.MX95 Linux run, M2 the i.MX95 Zephyr comparison and M3 the AM62P run. No
row of this page satisfies an acceptance condition of those milestones, and none should be
cited as doing so.

Tags: **observed 2026-12-19** (seen in this run), **observed 2026-12-15** (quoted from
the named earlier page or its bundle), **read from source** (file named), **inferred**
(a conclusion, not seen), **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `7c8763015f25` (the integration tip this item started from) | observed 2026-12-19 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, 2157928 bytes (1941632 on 2026-12-15), sha256 `01cd6ccae51ac28334063883acbc0d77a1a3d95efa05ee1a5a15f7762e212b95`; the copy on the board had the same sha256 | observed 2026-12-19 |
| Board | `FriendlyElec NanoPC-T6` (`/proc/device-tree/model`), Armbian; uptime 4 h 01 min at the first check ([`board-before.txt`](board-regression/nanopc-t6-2026-12-19/board-before.txt)) | observed 2026-12-19 |
| Kernel | `6.18.55-current-rockchip64` (`uname -r`), the same as on 2026-12-15 | observed 2026-12-19 |
| DRM device | `/dev/dri/card0`, `rockchip-drm`; `card1` is `panthor` (GPU only), not used. Planes 57 (bottom) and 63 (top) in every two-planes, rotate, revoke and recovery run; the kernel lease held primary 33 and overlays 45, 51, 57, 63, 69, 75 (`objects=9`) | observed 2026-12-19 |
| Output | connector 84 `HDMI-A-1` connected, CRTC 81, 1920x1080@60, 19 modes; `HDMI-A-2` disconnected | observed 2026-12-19 |
| Palette | harness colours (the default), no colours file, no `--corners`; EXPECT from the wrapper's own `scenario-expect.py` set (A5 with `--modeset-compare drawing`) | read from source, observed 2026-12-19 |
| Capture | the leased NanoKVM on HDMI-A-1, two screenshots back to back through its MCP tool (`cube_screenshot`, JPEG quality 51 then 52), the second kept and judged, 1920x1080 | observed 2026-12-19 |
| Board time of the run of record | 11:05:49 (guard stop) to 11:24:45 UTC (guard restore); rows 11:05:50 to 11:24:39 | observed 2026-12-19 |
| Board files | harness, `board-scenarios.sh`, `display-guard.sh` and a marker hook in one `mktemp -d` directory under `/tmp`, removed at 11:25 UTC; `ls /tmp` afterwards shows no `rg.*` directory ([`board-after.txt`](board-regression/nanopc-t6-2026-12-19/board-after.txt)) | observed 2026-12-19 |

No package was installed and no module was loaded. The board was not rebooted. No DRM,
udev, seat or boot configuration was changed, and vkms was not loaded. Serial console and
power plug were not used. — observed 2026-12-19.

## Display state before and after

The board runs no display manager or compositor (the first KVM shot, before the run,
showed the kernel console on HDMI-A-1). `display-guard.sh detect` printed nothing
(exit 0), `stop` stopped nothing and `restore` had nothing to restore. Verbatim, observed
2026-12-19 ([`display-stop.txt`](board-regression/nanopc-t6-2026-12-19/display-stop.txt),
[`display-restore.txt`](board-regression/nanopc-t6-2026-12-19/display-restore.txt)):

```
Sat Dec 19 11:05:49 AM UTC 2026
DISPLAY-GUARD none
stop exit 0
```

```
Sat Dec 19 11:24:45 AM UTC 2026
DISPLAY-GUARD none
restore exit 0
```

The display-guard restore verdict is **`DISPLAY-GUARD none`, `restore exit 0`**. The five
candidate units queried (display-manager, gdm, lightdm, sddm, weston) were inactive before
and after; no harness process was left (`pgrep -c` 0); `dmesg` had 892 lines before and
after the run (the run added no kernel log line); connector state after: `HDMI-A-1`
connected, enabled, 19 modes, `HDMI-A-2` disconnected. — observed 2026-12-19. A screenshot
after the restore was not taken. — not measured.

## Method

Read from source: `docs/board-regression.md`, `scripts/board-regression-README.md` and the
2026-12-15 page's method, which this run repeats. The commands, with the ssh destination
written as `<board>` and the board work directory as `$W`:

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'          # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh mark-hook.sh <board>:$W/
ssh <board> -- 'sh $W/display-guard.sh detect; sh $W/display-guard.sh stop $W/display.state'
ssh <board> -- 'cd $W; setsid -f sh -c "sh ./board-scenarios.sh --out $W/scen --trace \
    --hold 100 --seconds 100 --pause 10 --modeset-compare drawing --device /dev/dri/card0 \
    --hook $W/mark-hook.sh $W/drm-harness > runner.txt 2>&1; ..."'
# host, at each SHOOT marker: two KVM screenshots back to back, the second kept as
#   pictures/ROW-PHASE-K.jpg and one pictures.log line written (picture-hook format)
ssh <board> -- 'sh $W/display-guard.sh restore $W/display.state'
scp -r <board>:$W/scen RUNDIR/scenarios;  ssh <board> -- 'uname -r' > RUNDIR/kernel
ssh <board> -- 'rm -rf $W; ls -la /tmp'
sh scripts/board-regression.sh judge RUNDIR --board nanopc-t6 --commit 7c8763015f25 \
    --date 2026-12-19 --source board --capture kvm --width 1920 --height 1080 \
    --evidence EV --out summary.txt
BOARD_RUN_BUNDLE_DATE=2026-12-19 sh scripts/board-regression.sh bundle RUNDIR --soc rk3588 \
    --name regression-rk3588 --hostname <name> --out docs/board-regression/nanopc-t6-2026-12-19/
sh scripts/board-regression.sh compare docs/board-regression/nanopc-t6-2026-12-19/summary.txt \
    docs/board-regression/nanopc-t6-2026-12-15.baseline
```

- **Marker hook.** `mark-hook.sh` (not committed; the same few lines as on 2026-12-15,
  this time copied with the execute bit) appended `MARK <utc> ROW PHASE [LABEL]` to
  `marks.log` and, at `hold-start` and `restart-start`, a `SHOOT` line written by a
  background `sleep 50` ([`marks.log`](board-regression/nanopc-t6-2026-12-19/marks.log)).
  The host polled over ssh for each `SHOOT` line and then took the two screenshots.
  — observed 2026-12-19.
- **Holds and KVM timing.** Every hold was 100 s (A2 `--hold 100`, 6000 frames; A3
  `--pause 10`). The `pictures.log` times are 5-7 s after the matching `SHOOT` line, so
  56-59 s after the `MARK`. — observed 2026-12-19.
- **KVM frames.** The KVM gave a frame on every call; eleven pairs of shots were taken and
  the second of each kept. No retry was needed. — observed 2026-12-19.
- **A4 hook.** With `--hook` set, A4's revoke run got `--pre-revoke-ms 3000`; the hook
  ignored `before-revoke`, so the judged A4 picture is the `hold-start` one after the
  revoke, as on 2026-12-15. — read from source (`scripts/board-scenarios.sh`).
- **No failed start.** The run of record was the first start. — observed 2026-12-19.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/nanopc-t6-2026-12-19/summary.txt). Picture distances are
from [`pictures/`](board-regression/nanopc-t6-2026-12-19/pictures/).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 57,63 (bottom,top)`, 1 commit / 1 latched; `lessee=1 connector=84 crtc=81 primary=33 ... objects=9`, observed 2026-12-19 | PASS: 2 pictures; blue distance 3.2, red 21.4, tolerance 40, observed 2026-12-19 | PASS: 2 trace files ok, 5 lines each, observed 2026-12-19 | PASS (observed 2026-12-19) |
| A2 steady-state | PASS: 6000 frames, 3 buffers per plane, 11998 releases in order, 0 dropped, 12 missed vblanks, `order_violations=0`, observed 2026-12-19 | PASS: 1 picture, rotate scene with the white bar right of the top plane's middle; blue 3.2, red 17.2, tolerance 48, observed 2026-12-19 | PASS: 1 trace file, 35999 lines, commit 6000 latched 6000 released 11998, observed 2026-12-19 | PASS (observed 2026-12-19) |
| A3 stop-restart | PASS: TERM exit 0 with `stopped by SIGTERM or SIGINT during the hold, buffers released`; KILL exit 137 after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-19 | PASS: 4 pictures; blue 3.2, red 21.4 each, observed 2026-12-19 | PASS: 4 trace files ok, 5 lines each, commit 1 latched 1, observed 2026-12-19 | PASS (observed 2026-12-19) |
| A4 lease-loss | PASS: 60 frames on planes 57,63, then revoked; `first_attempt=Err(Backend(DeviceLost))`, `device_lost_events=1`, buffers 1,4 released, `still_busy=-`, outputs/planes after 0, no commit after `before_revoke`, observed 2026-12-19 | PASS: 1 picture, frozen revoke frame with the bar at the left edge; blue 19.9, red 21.4, "no white frame" 3.2 and "no yellow frame" 22.3 edge checks PASS, tolerance 48, observed 2026-12-19 | PASS: 1 trace file, 1451 lines, commit 241 latched 241 released 482 device_lost 1, observed 2026-12-19 | PASS (observed 2026-12-19) |
| A5 modeset | PASS: `1920x1080@60 -> 1920x1080@50: 61 commits latched before, 5001 after the switch; 1920x1080@60 restored`, 19 modes, observed 2026-12-19 | PASS: 1 picture (two-planes drawing); blue 3.2, red 21.4, observed 2026-12-19 | PASS: 1 trace file, 30369 lines, commit 5062 latched 5062, observed 2026-12-19 | PASS (observed 2026-12-19) |
| A6 display-recovery | PASS: master loss reported as `error:validate:Backend(Platform(13))` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `still_busy=5,6 last_shown=5,6 not_released=-`; `relatched=6001`, `crtc_active_end=true`, observed 2026-12-19 | PASS: 2 pictures, before (blue 3.2, red 21.4) and after the recovery (green bottom 33.5, yellow top 15.7, tolerance 40), observed 2026-12-19 | PASS: 1 trace file, 72014 lines, commit 12002 latched 12002 released 24000, observed 2026-12-19 | PASS (observed 2026-12-19) |

The wrapper's per-row verdicts, verbatim (stdout of `judge`), observed 2026-12-19:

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
([`runner.txt`](board-regression/nanopc-t6-2026-12-19/runner.txt)), observed 2026-12-19:

```
A1 startup PASS host_start=2026-12-19T11:05:50Z host_end=2026-12-19T11:09:10Z host_seconds=200
A2 steady-state PASS host_start=2026-12-19T11:09:10Z host_end=2026-12-19T11:10:51Z host_seconds=101
A3 stop-restart PASS host_start=2026-12-19T11:10:51Z host_end=2026-12-19T11:17:52Z host_seconds=421
A4 lease-loss PASS host_start=2026-12-19T11:17:52Z host_end=2026-12-19T11:19:36Z host_seconds=104
A5 modeset PASS host_start=2026-12-19T11:19:36Z host_end=2026-12-19T11:21:18Z host_seconds=102
A6 display-recovery PASS host_start=2026-12-19T11:21:18Z host_end=2026-12-19T11:24:39Z host_seconds=201
runner exit status: 0
```

### Compared with the 2026-12-15 baseline

Verbatim, observed 2026-12-19:

```
$ sh scripts/board-regression.sh compare docs/board-regression/nanopc-t6-2026-12-19/summary.txt docs/board-regression/nanopc-t6-2026-12-15.baseline
SAME: the summary matches the baseline
compare exit 0
```

[`nanopc-t6-2026-12-19.baseline`](board-regression/nanopc-t6-2026-12-19.baseline) is this
run's summary with a header of notes. It compares `SAME` with the stored summary and with
the 2026-12-15 baseline. Known not-PASS legs: **none**.

Small differences in counts, none a verdict change and none seen by `compare` (which
compares only verdict lines), observed 2026-12-19 against observed 2026-12-15:

| Item | 2026-12-15 | 2026-12-19 | Reading |
| --- | --- | --- | --- |
| missed vblanks in A2 | 3 | 12 | reported, not judged (0, 6, 3 and 12 on the four runs); cause not measured |
| commits latched (A5) before the switch | 60 | 61 | one more commit in the pre-switch phase; trace 30363 to 30369 lines |
| commits per hold, `relatched` (A6) | 6002, 6002 | 6001, 6001 | trace 72026 to 72014 lines, released 24004 to 24000 |
| `still_busy` / `last_shown` (A6) | 7,8 | 5,6 | as on 2026-12-11 and 12; `not_released=-` on all |
| harness binary | 1941632 bytes | 2157928 bytes | more commits to the harness since (not diffed here; not measured) |

Everything else (plane ids, A4 buffers 1 and 4, picture distances 3.2/21.4, A4
19.9/21.4/3.2/22.3, A6-after 33.5/15.7, A2 17.2) matches the 2026-12-15 values.

## Notes

- **Stale pictures can still pass.** The two-planes, modeset-drawing and A6-before scenes
  share the blue and red colours, and the judged JPEGs of A1 (both), A3 (all four), A5 and
  A6-before are byte-identical (sha256 `7f05462e...` in
  [`omitted-files.sha256.txt`](board-regression/nanopc-t6-2026-12-19/omitted-files.sha256.txt)),
  and identical to the 2026-12-15 first shot of A1. So those PASS verdicts say the colours
  were right, not that the frame was this row's own. A2, A4 and A6-after show scenes of
  their own row. — observed 2026-12-19.
- **Smallest picture margin: A6-after green**, distance 33.5 against tolerance 40, the
  same as on 2026-12-11, 12 and 15. — observed 2026-12-19.
- **KVM frame border.** The two-planes and A6 screenshots show a light grey border about
  8 px wide; the A2 and A4 ones do not. Cause not measured. — observed 2026-12-19.
- **A6 passes the log leg with `still_busy=5,6`.** The row judges release by
  `not_released`; the on-screen buffers are still reported busy after the master loss.
  — read from source (`scripts/board-scenarios.sh`), observed 2026-12-19.
- **Colours.** These are harness colours judged against the wrapper's EXPECT; the
  camera palette of the X-02 plan was not used on this board. Whether the KVM path needs
  it is not measured (all pictures pass with the default palette). — observed 2026-12-19.
- **Frames came from the MCP tool, not a host helper.** The screenshot tool returned each
  JPEG as a file on the host; the `pictures.log` lines were written by a host helper that
  is not in the repository. — observed 2026-12-19.

## Result directory

[`board-regression/nanopc-t6-2026-12-19/`](board-regression/nanopc-t6-2026-12-19/) holds:

- for each row, `result.txt`, the harness logs, the traces and `*.trace-check` (the
  `*.trace-check.err` files are empty);
- `summary.txt`, `runner.txt`, `marks.log`;
- `board-before.txt`, `display-stop.txt`, `display-restore.txt`, `board-after.txt`;
- `pictures/pictures.log` and the camera-check output of each picture (`*.check.txt`);
- the bundle `scenarios-2026-12-19-regression-rk3588.txt`, kernel
  `6.18.55-current-rockchip64` (`board-regression.sh bundle --soc rk3588`, exit 0).

Not committed because of their size: `A2/rotate.trace`, `A5/modeset.log`,
`A5/modeset.trace`, `A6/recovery.log` and `A6/recovery.trace`, and the 11 judged KVM
JPEGs; their sha256, sizes and line counts are in `omitted-files.sha256.txt`. The first
and last 40 lines of the A6 log are in `A6/recovery.log.excerpt.txt`. The
`*.trace-check` counts are those of the full files. — observed 2026-12-19.

## Defects seen (described, not fixed)

- None in the board, the harness or the library in this run; no row regressed.
  — observed 2026-12-19.
- **A2 `missed vblanks` is reported but not judged by any leg** (12 here). Reported for the
  planner, not changed. — read from source (`scripts/board-scenarios.sh`), observed
  2026-12-19.
