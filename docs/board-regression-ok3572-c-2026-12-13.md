# Board regression run: OK3572-C (RK3572, VOP2), HDMI-A-1, KVM capture, observed 2026-12-13

This is the second X-05 board regression run on the Forlinx OK3572-C (SoC Rockchip
RK3572, display controller VOP2, DRM driver `rockchip`, Forlinx vendor kernel), plan
#435 item `x05-ok3572`. It is the first run on this board with a picture leg. The
first run, of 2026-12-12, had no capture path
([`board-regression-ok3572-c-2026-12-12.md`](board-regression-ok3572-c-2026-12-12.md),
not edited). The run was made with [`scripts/board-regression.sh`](../scripts/board-regression.sh)
(method and pass rule: [`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)) on rows
A1-A6 of [`board-scenarios.md`](board-scenarios.md). The board ran
`scripts/board-scenarios.sh --trace` over `tools/drm-harness`. Pictures came from the
leased NanoKVM on the board's HDMI output, taken from the host at the board's markers
as on the NanoPC-T6 page
([`board-regression-nanopc-t6-2026-12-12.md`](board-regression-nanopc-t6-2026-12-12.md)).
The wrapper judged the fetched result on the host with `--soc rk3572` (bundle) and
`--capture kvm`.

**Every leg of every row passed (`judge exit 0`).** The compare against the 2026-12-12
baseline printed `DIFFERENT` with 13 changes. All 13 are the expected effect of the new
picture leg: `CAPTURE none -> kvm`, and picture and row `NOT-RUN -> PASS` on A1-A6. No
log or trace leg changed. See "Compared with the 2026-12-12 baseline" for each row.

## Portability evidence only

This run is portability evidence (SoW §10: hardware integration scenarios, structured
traces and camera verification). These runs never count toward M1, M2 or M3. M1 is the
i.MX95 Linux run, M2 the i.MX95 Zephyr comparison and M3 the AM62P run. No row of this
page satisfies an acceptance condition of those milestones, and none should be cited
as doing so.

Tags: **observed 2026-12-13** (seen in this run; board `date -u` and the host's
`date -u` agreed to the second when the run ended), **observed 2026-12-12** (quoted
from the earlier page), **read from source** (file named), **inferred** (a conclusion,
not seen), **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `57676de` (`57676de0fd0f`, tip of `main` that this item started from; the working tree was clean; 195 commits after the baseline's `2764c8a`) | observed 2026-12-13 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, 1895240 bytes (1743624 on 2026-12-12), sha256 `c8e9de9dfa567dec476dea5f6e51984ef0eee0113e46caa89b89398d6a96057e` (the same on the board after the copy). `file(1)`: "ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked, not stripped" | observed 2026-12-13 |
| Board | Forlinx OK3572-C, factory Buildroot 2025.02.7 image, the same as on 2026-12-12; uptime 23 h 18 min at the first ssh, so no reboot during this run | observed 2026-12-13 |
| Kernel | `6.12.58` (`uname -r` on the board), the Forlinx vendor kernel, the same as on 2026-12-12 | observed 2026-12-13 |
| DRM device | `/dev/dri/card0`, driver `rockchip` (harness `session ... driver=rockchip profile=generic`); `renderD128` too, no second card | observed 2026-12-13 |
| Output | `--connector HDMI-A-1` (connector 230), CRTC 94, 1920x1080@60, 20 modes listed. Before the run sysfs said `HDMI-A-1 connected`; the sink is the NanoKVM (weston's log names its EDID model `NanoKVM`). `DSI-1` (CRTC 141) and a `Writeback-1` connector also said `connected` and were not selected. `Writeback-1` is not named on the 2026-12-12 page; whether it was there then is not measured | observed 2026-12-13 |
| Planes | Every two-planes, rotate, revoke, modeset and recovery run used planes 59 (primary, bottom) and 149 (overlay, top). The A1 kernel lease held primary 59 and overlays 149, 167, 184 (`objects=6`), as on 2026-12-12 | observed 2026-12-13 |
| User | root (the only login of the factory image), over ssh | observed 2026-12-13 |
| Capture | **kvm**: the leased NanoKVM on HDMI-A-1, reached through its own MCP tool server (`cube_screenshot`). Two screenshots back to back at JPEG quality 51, then 52; the second was kept and judged. Each was 1920x1080. The KVM answered every call; there was no failed capture, no missing frame and no blank picture. Its power control was not needed and not used | observed 2026-12-13 |
| DRM holders | `scripts/drm-holders.sh` before the run: `HOLDER ... node=card0 ... comm=weston` and nothing else (weston was DRM master on card0, renderD128 and the display subsystem). After weston stopped: `HOLDER none`. After the restore: weston only. No other process held card0, and nothing was killed | observed 2026-12-13 |
| Serial console | not leased for this item and not used; ssh held throughout | observed 2026-12-13 |
| Board time of the run | 12:46:47 (weston stopped) to 13:09:37 UTC (restore); rows 12:46:56 to 13:09:25; work directory removed 13:10:44 | observed 2026-12-13 |
| Board files | harness, `board-scenarios.sh`, `display-guard.sh`, `drm-holders.sh` and a marker hook were copied to one `mktemp -d` directory under `/tmp` and removed at the end. Afterwards `/tmp` held the same 5 entries (besides `.` and `..`) as before the session ([`board-after.txt`](board-regression/ok3572-c-2026-12-13/board-after.txt)) | observed 2026-12-13 |

No package was installed and no module was loaded: `lsmod` listed the same five
modules (`hci_uart`, `btrtl`, `btbcm`, `moal`, `mlan`) before and after, and vgem and
vkms were not loaded. Nothing was mounted. The board was not rebooted. No DRM, udev,
seat or boot configuration was changed, on the board or on any farm node. As on
2026-12-12, starting weston again through its init script rewrites
`/var/log/weston.log`; no other file outside `/tmp` was written. — observed 2026-12-13.

## Display state before and after

As on 2026-12-12 the factory image has no systemd. Weston is started by
`/etc/init.d/S49weston`, so `display-guard.sh` printed `DISPLAY-GUARD no-systemd:
units not managed` and stopped nothing (read from source, `scripts/display-guard.sh`
header). Weston was stopped and started by hand with its init script. Verbatim,
observed 2026-12-13
([`display-stop.txt`](board-regression/ok3572-c-2026-12-13/display-stop.txt),
[`display-restore.txt`](board-regression/ok3572-c-2026-12-13/display-restore.txt)):

```
Sun Dec 13 12:46:47 UTC 2026
before: weston processes: 1
before: /usr/bin/weston
before: tee /var/log/weston.log
before: /usr/libexec/weston-keyboard
before: /usr/libexec/weston-desktop-shell
DSI-1 connected
HDMI-A-1 connected
Writeback-1 connected
dmesg lines: 1717
detect exit 0
stoping weston... done.
S49weston stop exit 0
DISPLAY-GUARD no-systemd: units not managed
stop exit 0
state file bytes: 0
after stop: weston pids: 0
HOLDER none
```

(Then the empty header rows of the debugfs `clients` tables.)

```
Sun Dec 13 13:09:37 UTC 2026
DISPLAY-GUARD no-systemd: units not managed
restore exit 0
S49weston start exit 0
after: weston running
after: weston-keyboard running
after: weston-desktop-shell running
DSI-1 connected
HDMI-A-1 connected
Writeback-1 connected
harness processes: 0
dmesg lines: 1769
HOLDER date=2026-12-13T13:09:42Z node=card0 pid=15007 comm=weston
```

The display-guard restore line is **`DISPLAY-GUARD no-systemd: units not managed`,
`restore exit 0`**. That line is not evidence that a display is active again
([`board-regression.md`](board-regression.md) §5). The evidence is the hand check:
weston, weston-keyboard and weston-desktop-shell running again, all three connectors
connected, no harness process, and weston the only DRM holder. Weston's log says
`Output 'HDMI-A-1' enabled` (as a mirror output) and `Output 'DSI-1' enabled`. —
observed 2026-12-13.

**The picture after the restore.** The KVM still showed the A6 after-recovery frame
(green and yellow) in screenshots taken at about 13:09:45 and 13:10:45 UTC, after weston
had started at 13:09:37. The next screenshot, at about 13:11:04, showed weston's grey
desktop background, the same picture as before the run (taken 12:43 UTC). — observed
2026-12-13. dmesg shows no new vp0 (HDMI) mode-set after weston started, only the DSI
`1024x600p56` on vp1. So weston took over HDMI in the mode the harness had left
(1920x1080p60), with no new mode-set (observed 2026-12-13, dmesg). Two causes for the
60-90 s delay are possible, and they were not told apart: KVM lag of the kind §3 of
[`board-regression.md`](board-regression.md) records for the RPi5 (0-56 s), or weston's
first repaint of the mirror output coming late (inferred). The delay does not touch
any row: every judged picture was taken during a hold, 57-67 s after the hold began.

**State as found compared with the state after the run.** Before: weston and its two
clients running, `DSI-1`, `HDMI-A-1` and `Writeback-1` connected, weston the only DRM
holder, dmesg 1717 lines, `/tmp` 5 entries. After: the same processes, connectors and
holder, `/tmp` the same, weston's desktop on the HDMI picture. dmesg had 1769 lines. The
52 new lines
([`dmesg-new.txt`](board-regression/ok3572-c-2026-12-13/dmesg-new.txt)) are VOP2, HDMI
PHY and DSI mode-set messages: CRTC disable and enable, `1920x1080p60` and
`1920x1080p50` on vp0, and the DSI `1024x600p56` on vp1 when weston came back. None of
them is a WARNING, BUG or error line (`grep -ciE 'warn|bug|error|fail'` printed 0). —
observed 2026-12-13.

## Method

Read from source: `scripts/board-regression-README.md`, `scripts/board-scenarios-README.md`,
`scripts/board-scenarios.sh`, `scripts/picture-hook-README.md`,
`scripts/display-guard.sh`, `scripts/drm-holders-README.md`, and the methods of the
2026-12-12 OK3572-C and NanoPC-T6 pages. `scripts/board-regression-rk3572-kvm.test.sh`
(the host self-test of another item) was not yet on `main` at `57676de`, so it was not
read. The commands, with the ssh destination written as `<board>` and the board work
directory as `$W`:

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'date -u; for c in /sys/class/drm/card0-*; do ...status; done; ls -la /tmp; lsmod'
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'          # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh scripts/drm-holders.sh \
    mark-hook.sh <board>:$W/
ssh <board> -- 'sh $W/drm-holders.sh; sh $W/display-guard.sh detect; /etc/init.d/S49weston stop;
    sh $W/display-guard.sh stop $W/display.state; sh $W/drm-holders.sh'
ssh <board> -- 'cd $W; setsid sh -c "sh ./board-scenarios.sh --out $W/scen --trace \
    --hold 120 --seconds 120 --pause 10 --modeset-compare drawing --device /dev/dri/card0 \
    --connector HDMI-A-1 --rows A1,A2,A3,A4,A5,A6 --hook $W/mark-hook.sh $W/drm-harness \
    > runner.txt 2>&1; echo runner exit status: $? >> runner.txt" &'
# host, at each SHOOT marker: two KVM screenshots (MCP cube_screenshot) back to back,
#   the second kept as pictures/ROW-PHASE-K.jpg, one pictures.log line written
#   (picture-hook format: ROW PHASE UTC-TIME FILE VERDICT)
ssh <board> -- 'sh $W/display-guard.sh restore $W/display.state;
    setsid /etc/init.d/S49weston start </dev/null >/dev/null 2>&1; sleep 5; pidof ...; drm-holders.sh'
scp -r <board>:$W/scen RUNDIR/scenarios;  ssh <board> -- 'uname -r' > RUNDIR/kernel
ssh <board> -- 'rm -rf $W; date -u; ls -la /tmp'
# host: every fetched file through scripts/redact-board-log.sh (no file changed)
sh scripts/board-regression.sh judge RUNDIR --board ok3572-c --commit 57676de --date 2026-12-13 \
    --source board --capture kvm --width 1920 --height 1080 --evidence EV --out summary.txt
BOARD_RUN_BUNDLE_DATE=2026-12-13 sh scripts/board-regression.sh bundle RUNDIR --soc rk3572 \
    --name regression-rk3572 --hostname <name> --out docs/board-regression/ok3572-c-2026-12-13
sh scripts/board-regression.sh compare docs/board-regression/ok3572-c-2026-12-13/summary.txt \
    docs/board-regression/ok3572-c-2026-12-12.baseline
```

- **Marker hook.** `mark-hook.sh` (not committed; the same few lines as the NanoPC-T6
  runs) only appended `MARK <utc> ROW PHASE [LABEL]` to `marks.log`. At `hold-start`
  and `restart-start` it also started a background `sleep 50` that then wrote a `SHOOT`
  line ([`marks.log`](board-regression/ok3572-c-2026-12-13/marks.log)). The host polled
  over ssh for each `SHOOT` line and then took the two screenshots. The hook takes no
  picture itself, because a hook on the board cannot reach the KVM (read from source,
  `scripts/board-regression-README.md`). — observed 2026-12-13.
- **Holds and KVM timing.** Every hold was 120 s (A2 `--hold 120`: 7200 frames at the (observed 2026-12-13)
  runner's assumed 60 fps; A3 `--pause 10`). This is longer than the 100 s of the (observed 2026-12-13)
  NanoPC-T6 runs, so that the host had time to answer each marker. The `pictures.log`
  times are 57-67 s after the matching `MARK`: the `SHOOT` line comes at +50 s, then
  the poll, the two screenshots and the copy. [`board-regression.md`](board-regression.md)
  §3 asks for a hold of 60 s or more, the picture about 50 s in, two shots, and the
  second judged. — observed 2026-12-13.
- **A4 hook.** With `--hook` set, A4's revoke run got `--pre-revoke-ms 3000`
  (`pre_revoke_hold ms=3000 frames=180`). The hook ignored `before-revoke`, so the (observed 2026-12-13)
  judged A4 picture is the `hold-start` one after the revoke, as on the NanoPC-T6. —
  read from source (`scripts/board-scenarios.sh`) and observed 2026-12-13.
- **A5 picture.** It was taken 63 s into the hold, after the switch to `1920x1080@50`
  (the runner says the second mode shows 20 s in when `--seconds` is 25 or more; read
  from source, `scripts/board-scenarios.sh`). It was judged with the `--modeset-compare
  drawing` EXPECT, which the wrapper writes for A5. — observed 2026-12-13.
- **One start.** The run of record is the first and only start of this session. —
  observed 2026-12-13.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/ok3572-c-2026-12-13/summary.txt). Picture distances are
from the camera-check output in
[`pictures/`](board-regression/ok3572-c-2026-12-13/pictures/).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 59,149 (bottom,top)`, 1 commit / 1 latched; lease connector 230, CRTC 94, `objects=6`, observed 2026-12-13 | PASS: 2 pictures, two-planes frame (blue bottom plane, red top plane with a yellow border); blue distance 21.1, red 30.6, tolerance 40, observed 2026-12-13 | PASS: 2 trace files ok, 5 lines each, validate/commit/latched seen, observed 2026-12-13 | PASS (observed 2026-12-13) |
| A2 steady-state | PASS: 7200 frames, 3 buffers per plane, 14398 releases in order, 0 dropped, 0 missed vblanks, observed 2026-12-13 | PASS: 1 picture, rotate scene with the white bars (full-height bar at the left of the bottom plane, bar near the right of the top plane); blue 39.2, red 36.6, tolerance 48, observed 2026-12-13 | PASS: 1 trace file, 43199 lines, commit 7200 latched 7200 released 14398, observed 2026-12-13 | PASS (observed 2026-12-13) |
| A3 stop-restart | PASS: TERM exit 0 (`stopped by SIGTERM or SIGINT during the hold, buffers released`), KILL exit 137, each after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-13 | PASS: 4 pictures (TERM and KILL holds, two restarts), each blue 21.1, red 30.6, tolerance 40, observed 2026-12-13 | PASS: 4 trace files ok (KILL's needs shape only); all four have 5 lines, commit 1 latched 1, observed 2026-12-13 | PASS (observed 2026-12-13) |
| A4 lease-loss | PASS: 60 frames on planes 59,149, then revoked; `first_attempt=Err(Backend(DeviceLost))`, `device_lost_events=1`, buffers 3,6 released, `still_busy=-`, outputs/planes after 0, no commit after `before_revoke`, observed 2026-12-13 | PASS: 1 picture, frozen revoke frame (bars near the left edge); blue 38.9, red 30.6, "no white frame" 21.1 and "no yellow frame" 29.6 edge checks, tolerance 48, observed 2026-12-13 | PASS: 1 trace file, 1445 lines, commit 240 latched 240 released 480 device_lost 1, observed 2026-12-13 | PASS (observed 2026-12-13) |
| A5 modeset | PASS: 20 modes listed; `1920x1080@60 -> 1920x1080@50`, 61 commits latched before, 6001 after the switch, `1920x1080@60` restored; no kernel WARNING, observed 2026-12-13 | PASS: 1 picture (two-planes drawing in the 50 Hz mode, `--modeset-compare drawing` EXPECT); blue 21.1, red 30.6, tolerance 40, observed 2026-12-13 | PASS: 1 trace file, 36369 lines, commit 6062 latched 6062 released 12120, observed 2026-12-13 | PASS (observed 2026-12-13) |
| A6 display-recovery | PASS: master loss reported as `error:commit:Backend(Rejected)` after 0 ms, second attempt `error:commit:Backend(Rejected)`; `crtc_active_after_loss=false`; `still_busy=5,6 last_shown=5,6 not_released=-`; new run `relatched=7200`, `crtc_active_end=true`, observed 2026-12-13 | PASS: 2 pictures, before the loss (blue 21.1, red 30.6) and after the recovery (green bottom 32.4, yellow top 29.3), tolerance 40, observed 2026-12-13 | PASS: 1 trace file, 86409 lines, commit 14403 (ok 14401, err 2), latched 14401, released 28798, observed 2026-12-13 | PASS (observed 2026-12-13) |

The wrapper's per-row verdicts, verbatim (stdout of `judge`), observed 2026-12-13:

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
([`runner.txt`](board-regression/ok3572-c-2026-12-13/runner.txt)), observed 2026-12-13.
Unlike on 2026-12-12, no shell `Killed` line was printed for A3's intended SIGKILL run.
The likely reason is that this time the runner ran under `setsid` with its output sent
to a file (inferred). The KILL run's `exit=137` is in `A3/result.txt`.

```
A1 startup PASS host_start=2026-12-13T12:46:56Z host_end=2026-12-13T12:50:56Z host_seconds=240
A2 steady-state PASS host_start=2026-12-13T12:50:56Z host_end=2026-12-13T12:52:56Z host_seconds=120
A3 stop-restart PASS host_start=2026-12-13T12:52:56Z host_end=2026-12-13T13:01:17Z host_seconds=501
A4 lease-loss PASS host_start=2026-12-13T13:01:17Z host_end=2026-12-13T13:03:21Z host_seconds=124
A5 modeset PASS host_start=2026-12-13T13:03:21Z host_end=2026-12-13T13:05:23Z host_seconds=122
A6 display-recovery PASS host_start=2026-12-13T13:05:23Z host_end=2026-12-13T13:09:25Z host_seconds=242
runner exit status: 0
```

**How strong the picture evidence is.** A1, A3, A5 and A6-before show the same scene
colours (blue bottom, red top). Some of their judged screenshots are byte-identical:
A1-hold-start-1 and A3-hold-start-1 have the same sha256, and so do A1-hold-start-2 and
A5-hold-start-1
([`omitted-files.sha256.txt`](board-regression/ok3572-c-2026-12-13/omitted-files.sha256.txt)).
A PASS there says that the right colours were on the screen at that moment. It does
not by itself prove that the frame was drawn by that row's run. A2 (moving rotate
bars, at a different place in each shot), A4 (the frozen revoke frame) and A6-after
(green and yellow, a scene only that hold draws) show their own row's scene. The same
point is made on the NanoPC-T6 page. — observed 2026-12-13.

**Colour margins.** The KVM shifts the harness colours: blue measured (19, 41, 126)
against the expected (0, 32, 128), red (197, 10, 29) against (224, 16, 16). The
closest margins are A6-after green 32.4 against tolerance 40 and A2 blue 39.2 against
48. No colours file was used. — observed 2026-12-13.

### Compared with the 2026-12-12 baseline

Verbatim, observed 2026-12-13:

```
$ sh scripts/board-regression.sh compare docs/board-regression/ok3572-c-2026-12-13/summary.txt docs/board-regression/ok3572-c-2026-12-12.baseline
CHANGED CAPTURE: baseline=none run=kvm
CHANGED A1 picture: baseline=NOT-RUN run=PASS
CHANGED A1 row: baseline=NOT-RUN run=PASS
CHANGED A2 picture: baseline=NOT-RUN run=PASS
CHANGED A2 row: baseline=NOT-RUN run=PASS
CHANGED A3 picture: baseline=NOT-RUN run=PASS
CHANGED A3 row: baseline=NOT-RUN run=PASS
CHANGED A4 picture: baseline=NOT-RUN run=PASS
CHANGED A4 row: baseline=NOT-RUN run=PASS
CHANGED A5 picture: baseline=NOT-RUN run=PASS
CHANGED A5 row: baseline=NOT-RUN run=PASS
CHANGED A6 picture: baseline=NOT-RUN run=PASS
CHANGED A6 row: baseline=NOT-RUN run=PASS
DIFFERENT: 13 change(s) against the baseline
compare exit 1
```

Each CHANGED line, explained:

| Change | Cause | Tag |
| --- | --- | --- |
| `CAPTURE: none -> kvm` | the board now has a capture path: the leased NanoKVM on HDMI-A-1 (added 2026-12-12 in place of a DSI panel). On 2026-12-12 no KVM or camera was attached, so that run used `--capture none` | observed 2026-12-13; observed 2026-12-12 |
| row A1: picture and row `NOT-RUN -> PASS` | `--capture none` sets every picture leg to `NOT-RUN` ("no capture path on this board"), and a row with a `NOT-RUN` leg is `NOT-RUN` (read from source, `scripts/board-regression-README.md`). Now 2 pictures were judged PASS and log and trace still pass, so the row is PASS | observed 2026-12-13 |
| row A2: picture and row `NOT-RUN -> PASS` | the same cause; 1 rotate picture judged PASS | observed 2026-12-13 |
| row A3: picture and row `NOT-RUN -> PASS` | the same cause; 4 pictures (two holds, two restarts) judged PASS | observed 2026-12-13 |
| row A4: picture and row `NOT-RUN -> PASS` | the same cause; 1 frozen revoke frame judged PASS with the edge checks | observed 2026-12-13 |
| row A5: picture and row `NOT-RUN -> PASS` | the same cause; 1 picture in the 50 Hz mode judged PASS | observed 2026-12-13 |
| row A6: picture and row `NOT-RUN -> PASS` | the same cause; 2 pictures (before the loss, after the recovery) judged PASS | observed 2026-12-13 |

**No log or trace leg changed**, and the baseline's known notes still hold. A6 still
reports the master loss at the commit (`error:commit:Backend(Rejected)` twice), and it
still passes with `still_busy=5,6`. Some counts changed only because the holds are
longer (120 s against 25-30 s): A2 1800 -> 7200 frames, A5 1251 -> 6001 commits after
the switch, A6 relatched 1500 -> 7200, A4 trace commits 60 -> 240 (the `--pre-revoke-ms
3000` hold that `--hook` adds). — observed 2026-12-13, compared with observed
2026-12-12.

**Commits since `2764c8a`.** There are 195 of them. Four touch `tools/drm-harness`:
`544243a2`, `e2fd51c6`, `bdb5ed9e`, `decdc7df` (release sync_file through the Released
path, implicit-sync scenarios, out-fence timing, `--early-release`). That is why the
binary grew from 1743624 to 1895240 bytes. None touches `scripts/board-scenarios.sh`,
`scripts/board-regression.sh`, `scripts/scenario-report.py`,
`scripts/scenario-expect.py` or `scripts/camera-check.py` (`git log 2764c8a..HEAD --` on
those paths lists only the four harness commits). The log and trace legs passed with
the same planes, events and verdict lines as before, so no effect of those commits on
A1-A6 was seen. — read from source (`git log`), observed 2026-12-13.

**New baseline.**
[`ok3572-c-2026-12-13.baseline`](board-regression/ok3572-c-2026-12-13.baseline) is this
run's summary under a header of notes, for later runs with `--capture kvm`. Verbatim,
observed 2026-12-13:

```
$ sh scripts/board-regression.sh compare docs/board-regression/ok3572-c-2026-12-13/summary.txt docs/board-regression/ok3572-c-2026-12-13.baseline
SAME: the summary matches the baseline
```

Known not-PASS legs: **none**. The 2026-12-12 baseline stays as it is, for any later
run on this board with `--capture none`.

## Comparison with other boards

Against the other VOP2 board with a KVM,
[`board-regression-nanopc-t6-2026-12-12.md`](board-regression-nanopc-t6-2026-12-12.md)
(RK3588, Armbian kernel `6.18.55-current-rockchip64`, observed 2026-12-12), every leg
agrees: all PASS on both boards. Three differences are worth recording:

- A6 reports the master loss at the commit here and at validate there. This was already
  recorded on 2026-12-12 and is unchanged. — observed 2026-12-13, compared with
  observed 2026-12-12.
- The KVM colours are further from the EXPECT here: blue 21.1 against 3.2, red 30.6
  against 21.4. Both NanoKVMs are of the same kind, so the shift may come from the
  RK3572's HDMI output or from this KVM unit (inferred). All values stay within the
  tolerance. — observed 2026-12-13, compared with observed 2026-12-12.
- Missed vblanks in A2: 0 here, 6 on the NanoPC-T6 (6000 frames). — observed 2026-12-13,
  compared with observed 2026-12-12.

## Result directory

[`board-regression/ok3572-c-2026-12-13/`](board-regression/ok3572-c-2026-12-13/) holds:

- for each row, `result.txt`, the harness logs, the traces, `*.trace-check` and the
  (empty) `*.trace-check.err`;
- `summary.txt` (the wrapper's summary), `runner.txt` (the runner's stdout and exit
  status), `marks.log` (the marker hook's lines);
- `pictures/pictures.log` (picture-hook format) and one `*.check.txt` per judged
  picture (the camera-check output the wrapper kept with `--evidence`);
- `display-stop.txt`, `display-restore.txt`, `dmesg-new.txt` (the 52 dmesg lines added
  during the run) and `board-after.txt` (`date -u` and `ls -la /tmp` after cleanup);
- the bundle
  [`scenarios-2026-12-13-regression-rk3572.txt`](board-regression/ok3572-c-2026-12-13/scenarios-2026-12-13-regression-rk3572.txt),
  with every row's `result.txt`, kernel `6.12.58` and a relative command line, written
  by `board-regression.sh bundle --soc rk3572`; the bundle step ran its own secrets
  check and passed.

Every file was passed through `scripts/redact-board-log.sh`, which changed none of
them. Five files are not committed because of their size: `A2/rotate.trace`
(4602896 bytes), `A5/modeset.log` (542941), `A5/modeset.trace` (3872479),
`A6/recovery.log` (1308169) and `A6/recovery.trace` (9218259). The 11 KVM JPEGs (about
50 kB each) are not committed either, as on the NanoPC-T6 pages. Their sha256, sizes
(and line counts for the text files) are in
[`omitted-files.sha256.txt`](board-regression/ok3572-c-2026-12-13/omitted-files.sha256.txt).
The first and last 40 lines of the A5 and A6 logs are in
[`A5/modeset.log.excerpt.txt`](board-regression/ok3572-c-2026-12-13/A5/modeset.log.excerpt.txt)
and
[`A6/recovery.log.excerpt.txt`](board-regression/ok3572-c-2026-12-13/A6/recovery.log.excerpt.txt).
The `*.trace-check` counts are those of the full files. — observed 2026-12-13.

## Defects seen (described, not fixed)

- **`display-guard.sh` cannot manage this board's compositor** (already recorded on
  2026-12-12). The guard printed `no-systemd: units not managed`, and weston was
  stopped and started by hand. — observed 2026-12-13.
- **The `trace:` line of `result.txt` hides refused commits** (already recorded). In
  A6 it says `commit=14401`, but the trace has 14403 commits (`commit_ok 14401`,
  `commit_err 2`, `A6/recovery.trace-check`). — observed 2026-12-13.
- **A6 passes with the on-screen buffers still busy** (already recorded). This is the
  rule, not a script bug. — observed 2026-12-13.
- **The HDMI picture lagged by 60-90 s after the restore** (see "Display state before
  and after"). It is not a defect of the scripts. It is one more reason to take
  pictures late in a long hold. — observed 2026-12-13; the cause is not measured.

## Not measured

- The cause of the 60-90 s delay before weston's desktop showed on the KVM after the
  restore (KVM lag or weston's first repaint): not measured.
- The DSI-1 panel output and the `Writeback-1` connector: not used, not measured.
- `--provoke`, `--provoke-replaced`, `--provoke-caps-changed`: not run (not part of
  rows A1-A6 of the wrapper).
- A `colours` file for this KVM: not made. The default EXPECT colours passed.
