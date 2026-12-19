# Board regression run: OK3572-C (RK3572, VOP2), HDMI-A-1, KVM capture, observed 2026-12-19

This is the third board regression run on the Forlinx OK3572-C (SoC Rockchip
RK3572, display controller VOP2, DRM driver `rockchip`, Forlinx vendor kernel), plan
#471 item `ok3572-c-run`. It follows the runs of 2026-12-12 (no capture path) and
2026-12-13 (plan #435 item `x05-ok3572`, the first with a picture leg;
[`board-regression-ok3572-c-2026-12-13.md`](board-regression-ok3572-c-2026-12-13.md),
not edited). The 2026-12-13 run was at `57676de`; this run is at `4a83c44a`, 424
commits after that baseline. It is the first run on this board with one screenshot per
mark. The run was made with [`scripts/board-regression.sh`](../scripts/board-regression.sh)
(method and pass rule: [`board-regression.md`](board-regression.md); wrapper:
[`scripts/board-regression-README.md`](../scripts/board-regression-README.md)) on rows
A1-A6 of [`board-scenarios.md`](board-scenarios.md). The board ran
`scripts/board-scenarios.sh --trace` over `tools/drm-harness`. Pictures came from the
leased NanoKVM on the board's HDMI output, taken from the host at the board's markers as
on the NanoPC-T6 pages. The wrapper judged the fetched result on the host with
`--soc rk3572` (bundle) and `--capture kvm`. The board ran the Forlinx factory image,
kernel 6.12.58.

**Not every leg passed (`judge exit 1`).** Rows A1, A2, A3 and A5 passed every leg.
Rows A4 and A6 passed their log and trace legs and failed their picture leg, so those
two rows are FAIL. The compare against the 2026-12-13 baseline printed `DIFFERENT` with
4 changes: A4 and A6 picture and row `PASS -> FAIL`; no log or trace leg changed. The
cause is the capture path, not the board: the one KVM shot of each failed row shows the
framed two-planes scene that the row's own scene cannot draw, and post-run probes showed
the KVM still delivering harness-era frames 13 and 19 minutes after the harness had
exited, the second probe showing a scene nothing on the board could draw again. The
board's own state after the run is healthy: weston running with its outputs enabled per
its log, no new kernel messages, no errors. See "The picture after the restore", "How
strong the picture evidence is" and "Defects seen".

## Portability evidence only

This run is portability evidence (SoW §10: hardware integration scenarios, structured
traces and camera verification). These runs never count toward M1, M2 or M3. M1 is the
i.MX95 Linux run, M2 the i.MX95 Zephyr comparison and M3 the AM62P run. No row of this
page satisfies an acceptance condition of those milestones, and none should be cited as
doing so.

Tags: **observed 2026-12-19** (seen in this run; all times are UTC), **observed 2026-12-13**
(quoted from the earlier page), **read from source** (file named), **inferred** (a
conclusion, not seen), **not measured**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `4a83c44a` (`4a83c44a9ae3170b5afd176e75635249502022d4`, the snapshot of `main` this item ran at; the tracked tree was clean; 424 commits after the 2026-12-13 baseline's `57676de`). The two tip commits are `4a83c44a` ("engine: pin Q-07 refused commit after loss") and `7c876301` ("docs: Q-07 decision, keep buffers Scanning after a refused commit following loss") | observed 2026-12-19; read from source (`git log`, `git rev-parse`) |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` at that commit, static `aarch64-unknown-linux-musl`, 2157928 bytes (1895240 on 2026-12-13), sha256 `01cd6ccae51ac28334063883acbc0d77a1a3d95efa05ee1a5a15f7762e212b95` on the host; the board copy was not re-hashed (the work directory was removed at the end). `file(1)`: "ELF 64-bit LSB executable, ARM aarch64, version 1 (SYSV), statically linked, not stripped" | observed 2026-12-19 |
| Board | Forlinx OK3572-C, factory Buildroot 2025.02.7 image, the same as on 2026-12-12 and 2026-12-13; uptime 3 days 6 h 37 min at 13:22:23 UTC, so the board booted 2026-12-16 06:45 UTC, before this session: no reboot during or after the run | observed 2026-12-19 |
| Kernel | `6.12.58` (`uname -r` on the board), the Forlinx vendor kernel, the same as on 2026-12-12 and 2026-12-13 | observed 2026-12-19 |
| DRM device | `/dev/dri/card0`, driver `rockchip` (harness `session scenario=two-planes source=master device=/dev/dri/card0 driver=rockchip master=yes profile=generic producers=local`, `A1/master.log`); the guard's stop output lists the debugfs clients `dri=0`, `dri=128` and `dri=display-subsystem`, no second card | observed 2026-12-19 |
| Output | `--connector HDMI-A-1` (connector 230), CRTC 94, 1920x1080@60, 20 modes listed (`A5/result.txt`). `display-stop.txt` says `HDMI-A-1 connected` at the stop; `DSI-1` (CRTC 141, per weston's log) and a `Writeback-1` connector also said `connected` and were not selected | observed 2026-12-19 |
| Planes | Every two-planes, rotate, revoke, modeset and recovery run used planes 59 (primary, bottom) and 149 (overlay, top). The A1 kernel lease held primary 59 and overlays 149, 167, 184 (`objects=6`), as on 2026-12-13 | observed 2026-12-19 |
| User | root (the only login of the factory image), over ssh | observed 2026-12-19 |
| Capture | **kvm**: the leased NanoKVM on HDMI-A-1, reached through its own MCP tool server (`cube_screenshot`), one screenshot per mark at JPEG quality 51, each 1920x1080; the shot taken is the judged one (`pictures.log`, one line per mark). Shots were taken 74-116 s after the matching marker (see "Method"). The KVM answered every call; there was no failed capture and no blank picture. Its power control was not needed and not used. Post-run probes showed the capture path delivering frames with a lag of many minutes (see "The picture after the restore" and "Defects seen") | observed 2026-12-19 |
| DRM holders | After weston stopped: `HOLDER none` and empty `CLIENT` tables (`display-stop.txt`). A separate pre-run `drm-holders.sh` listing was not recorded in this session; weston and its two clients were running before the stop (`display-stop.txt` "before:" lines). After the restore: weston running (pid 2336, started 13:06:43 UTC, checked over ssh at 13:22-13:24). No other process held card0, and nothing was killed | observed 2026-12-19 |
| Serial console | not leased for this item and not used; ssh held throughout | observed 2026-12-19 |
| Board time of the run | weston stopped 11:15:06 UTC (`display-stop.txt`); the run of record's rows 12:43:35 to 13:06:04 (`runner.txt`); weston restored 13:06:43 (its log and `/proc`); work directory removed by 13:08:27 (`board-after.txt`). Four starts of the six rows in the session, 11:16:34 to 12:43:35 (see "Method") | observed 2026-12-19 |
| Board files | harness, `board-scenarios.sh`, `display-guard.sh`, `drm-holders.sh` and a marker hook were copied to one `mktemp -d` directory under `/tmp` and removed at the end. Afterwards `/tmp` held 5 entries ([`board-after.txt`](board-regression/ok3572-c-2026-12-19/board-after.txt)); at a later check (13:22:23) 4 — `.rkaiq_3A`, a transient runtime directory of the factory camera stack, had disappeared on its own. No session file remained. A pre-session `/tmp` listing was not recorded in this session | observed 2026-12-19 |

No package was installed, nothing was mounted, and the board was not rebooted (uptime
above). No DRM, udev, seat or boot configuration was changed, on the board or on any farm
node. As on 2026-12-12 and 2026-12-13, starting weston again through its init script
rewrites `/var/log/weston.log` (the script tees weston's output there; read from source,
`/etc/init.d/S49weston`); no other file outside the work directory was written. —
observed 2026-12-19.

## Display state before and after

The factory image has no systemd. Weston is started by `/etc/init.d/S49weston`. On
2026-12-13 `display-guard.sh` printed `no-systemd: units not managed` and weston was
stopped and started by hand. The guard has had one change since `57676de`: `f48bd84a`
(2026-12-14), which added the init.d handling (read from source, `git log
57676de..4a83c44a -- scripts/display-guard.sh`). Today the guard stopped and restored
weston itself. Verbatim, observed 2026-12-19
([`display-stop.txt`](board-regression/ok3572-c-2026-12-19/display-stop.txt),
[`display-restore.txt`](board-regression/ok3572-c-2026-12-19/display-restore.txt)):

```
Sat Dec 19 11:15:06 UTC 2026
before: weston processes: 1
before: weston
before: weston-keyboard
before: weston-desktop-
DSI-1 connected
HDMI-A-1 connected
Writeback-1 connected
dmesg lines: 2244
init.d/S49weston
detect exit 0
stoping weston... done.
S49weston stop exit 0
DISPLAY-GUARD stopped init.d/S49weston
stop exit 0
state file bytes: 17
after stop: weston pids: 0
HOLDER none
CLIENT dri=0              command  tgid dev master a   uid      magic
CLIENT dri=128              command  tgid dev master a   uid      magic
CLIENT dri=display-subsystem              command  tgid dev master a   uid      magic
```

```
DISPLAY-GUARD restored init.d/S49weston active
guard-exit=0
weston-running
```

The restore file carries no timestamp and no holder line (the guard's output format
changed with `f48bd84a`); the restore was confirmed by other means. The guard's
`restored ... active` line is not by itself evidence that a display is active again
([`board-regression.md`](board-regression.md) §5). The evidence is: weston's log,
rewritten at 13:06:44 UTC, says `Output 'HDMI-A-1' changed to mirror output`, `Output
'HDMI-A-1' enabled with head(s) HDMI-A-1`, `Output DSI-1 (crtc 141) video modes:
1024x600@56.1, preferred, current` and `Output 'DSI-1' enabled with head(s) DSI-1` (its
timestamps are board-local, +0800: `21:06:43.976` = 13:06:43 UTC); sysfs at 13:24:44 UTC
says `HDMI-A-1 enabled` and `DSI-1 enabled`, both connected; the DRM debugfs state shows
the vp0 primary plane carrying a weston framebuffer (`allocated by = weston`, 1024x600,
`crtc-pos=1844x1080+38+0` — the factory `WESTON_DRM_MIRROR=1` and `WESTON_DRM_KEEP_RATIO=1`
from `/etc/profile.d/weston.sh`, read from source); weston, its `tee`, weston-keyboard
and weston-desktop-shell running (pid 2336 and its children); and dmesg with no new
message after 13:06:51. — observed 2026-12-19.

**The picture after the restore.** The KVM did not show weston's desktop after the
restore. A probe at 13:19:44 UTC on the host (13 min after weston started at 13:06:43 on
the board, and 13 min after the harness exited at 13:06:04) still showed the harness's
framed two-planes scene: blue (20, 41, 124) at the corners, red (196, 10, 31) at the
centre, the yellow plane edge (218, 223, 17). A second probe at 13:25:21 showed the
recovered scene — green (40, 209, 32) background with the yellow (222, 220, 21)
rectangle — which the harness had drawn only during A6's after-recovery hold (13:04:03 to
13:06:03) and which nothing on the board could draw again: no harness process ran, weston
had been idle since 13:06:43 and dmesg had no new message after 13:06:51. Both probes are
1920x1080, answered normally, and their sha256 differ from the 11 run shots and from each
other. The content changed between the two probes with no actor on the board able to
cause it, which puts the lag in the capture path rather than in the board's output
(inferred); what the HDMI wire actually carried at 13:19-13:25 was not measured. On
2026-12-13 the same staleness resolved within 60-90 s (weston's desktop appeared at
13:11:04, 87 s after its start); today the capture path was still delivering harness-era
frames 13 and 19 minutes after the fact. The probe times are the host's clock and the
board times the board's; clock agreement was not re-verified in this session, and the
argument holds for any small skew (a frame drawn before 13:06:03 on the board reached the
host's screen at 13:25:21 on the host's clock). — observed 2026-12-19.

**State as found compared with the state after the run.** Before: weston and its two
clients running, `DSI-1`, `HDMI-A-1` and `Writeback-1` connected, dmesg 2244 lines
(`display-stop.txt`). After: the same processes and connectors (checked 13:22-13:24),
dmesg 24 lines added during the session
([`dmesg-new.txt`](board-regression/ok3572-c-2026-12-19/dmesg-new.txt)): the A6 relatch
(`vp0 post enable` at 13:02:09), the A6 loss disable and re-enable of vp0 at 1080p60
(13:04:10), and the DSI `1024x600p56` on vp1 when weston came back (13:06:51). None of
them is a WARNING, BUG or error line (`grep -ciE 'warn|bug|error|fail'` printed 0).
`/tmp` held 5 entries after cleanup, 4 at the later check (the transient `.rkaiq_3A`).
The KVM picture showed harness-era frames, not weston's desktop (above) — unlike
2026-12-13, where weston's desktop appeared after the 60-90 s delay. — observed 2026-12-19.

## Method

Read from source: `scripts/board-regression-README.md`,
`scripts/board-scenarios-README.md`, `scripts/board-scenarios.sh`,
`scripts/picture-hook-README.md`, `scripts/display-guard.sh`,
`scripts/drm-holders-README.md`, [`board-regression.md`](board-regression.md),
`tools/drm-harness/src/scenarios.rs`, and the board files `/etc/init.d/S49weston`,
`/etc/profile.d/weston.sh` and `/var/log/weston.log`.
`scripts/board-regression-rk3572-kvm.test.sh` (the host self-test of this board and
capture kind, added since `57676de`) was not read in this session. The commands, with the
ssh destination written as `<board>` and the board work directory as `$W`:

```
# host
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
ssh <board> -- 'mktemp -d /tmp/rg.XXXXXX'          # -> $W
scp drm-harness scripts/board-scenarios.sh scripts/display-guard.sh scripts/drm-holders.sh \
    board-hook-marker.sh <board>:$W/
ssh <board> -- 'sh $W/display-guard.sh stop $W/display.state'   # stops init.d/S49weston, records display-stop.txt
# board, under setsid with stdout to runner.txt:
sh ./board-scenarios.sh --out $W/scen --trace --hold 120 --seconds 120 --pause 10 \
    --modeset-compare drawing --device /dev/dri/card0 --connector HDMI-A-1 \
    --rows A1,A2,A3,A4,A5,A6 --hook "sh ./board-hook-marker.sh" $W/drm-harness
# host, at each new line of $W/markers.log (polled over ssh): one KVM screenshot
#   (MCP cube_screenshot, JPEG quality 51), camera-check against the row's EXPECT,
#   save as pictures/ROW-PHASE-K.jpg, one pictures.log line appended
ssh <board> -- 'sh $W/display-guard.sh restore $W/display.state'
scp -r <board>:$W/scen RUNDIR/scenarios;  ssh <board> -- 'uname -r' > RUNDIR/kernel
ssh <board> -- 'rm -rf $W; date -u; ls -la /tmp'
# host: every fetched file through scripts/redact-board-log.sh (58 files, none changed)
sh scripts/board-regression.sh judge RUNDIR --board ok3572-c --commit 4a83c44a --date 2026-12-19 \
    --source board --capture kvm --width 1920 --height 1080 --evidence EV --out summary.txt
BOARD_RUN_BUNDLE_DATE=2026-12-19 sh scripts/board-regression.sh bundle RUNDIR --soc rk3572 \
    --name regression-rk3572 --hostname <name> --out docs/board-regression/ok3572-c-2026-12-19
sh scripts/board-regression.sh compare docs/board-regression/ok3572-c-2026-12-19/summary.txt \
    docs/board-regression/ok3572-c-2026-12-13.baseline
```

- **Marker hook.** `board-hook-marker.sh` (not committed) appended one line per marker,
  `UTC ROW PHASE LABEL`, to `$W/markers.log` via `HWL_MARKER_FILE`
  ([`marks.log`](board-regression/ok3572-c-2026-12-19/marks.log), 27 lines, e.g.
  `2026-12-19T12:43:35Z A1 hold-start master`). Unlike the 2026-12-13 and NanoPC-T6 hooks
  it wrote no `SHOOT` line: the host polled `markers.log` over ssh and took the one
  screenshot per new line itself (a host script, session scratch, not committed). The hook
  takes no picture itself, because a hook on the board cannot reach the KVM (read from
  source, `scripts/board-regression-README.md`). — observed 2026-12-19.
- **One shot per mark.** The 2026-12-13 and NanoPC-T6 runs took two screenshots back to
  back and judged the second. After two starts with missed or stale pictures, this
  session restructured the cycle into one chained shot per mark: screenshot, camera-check,
  save, one `pictures.log` line. [`board-regression.md`](board-regression.md) §3 asks for
  a hold of 60 s or more, the picture about 50 s in, two shots, and the second judged:
  this run took one shot, 74-116 s into the 120 s holds. The lag measured after the run
  (many minutes) exceeds any shot placement inside a 120 s hold, so no shot timing would
  have avoided the two FAILs on this board today. — observed 2026-12-19; read from source
  ([`board-regression.md`](board-regression.md) §3).
- **Shot timing and clocks.** `pictures.log` times are 74-116 s after the matching
  `marks.log` line (A4 +74 s, A1 +76 s, A3-restart-start-1 +89 s, A3-hold-start-2
  +116 s). The `marks.log` times are the board's clock and the `pictures.log` times the
  host's; board-host clock agreement was not re-verified in this session (the 2026-12-13
  run verified it to the second), so the offsets carry any skew. — observed 2026-12-19.
- **A4 hook.** With `--hook` set, A4's revoke run got `--pre-revoke-ms 3000`; `marks.log`
  shows `A4 before-revoke` at 12:57:57 and `hold-start` at 12:58:00. The capture cycle
  shot at `hold-start` only, so the judged A4 picture is the one at 12:59:14, 74 s into
  the hold, after the revoke — as on 2026-12-13. — observed 2026-12-19
  ([`marks.log`](board-regression/ok3572-c-2026-12-19/marks.log)); read from source
  (`scripts/board-scenarios.sh`).
- **A5 picture.** It was taken 92 s into the hold, after the switch to `1920x1080@50`
  (the runner says the second mode shows 20 s in when `--seconds` is 25 or more; read
  from source, `scripts/board-scenarios.sh`). It was judged with the
  `--modeset-compare drawing` EXPECT, which the wrapper writes for A5. — observed
  2026-12-19.
- **Four starts.** Weston was stopped once (11:15:06, before the first start) and stayed
  stopped across all four starts; it was restored once (13:06:43, after the run of
  record).
  - Attempt 1, launched 11:16:34: all six rows PASS, runner exit 0 by 11:39:03 (its
    `runner.txt` is session scratch, not committed). Its pictures were unusable and were
    deleted.
  - Run 2, launched 11:39:56: the run finished with valid logs, but its `runner.txt` and
    `marks.log` were overwritten by the run-3 launch, so its per-row verdicts were not
    kept. Its pictures were stale or missed; two were set aside (sha256 `142c01fb…` and
    `f5a727ea…`, session scratch, not committed). Its first picture (11:41:20) showed
    weston's desktop, which is ambiguous — the HDMI had been frozen since the 11:15:06
    stop — so it is cited as evidence of nothing.
  - Run 3, 12:20:33 to 12:43:02: all six rows PASS, runner exit 0; the capture cycle
    produced 0 of 11 pictures. One ad-hoc screenshot at 12:40:48 matched the scene then on
    air, so the capture path answered, but a single sample does not bound its lag.
  - Run 4 (the run of record), 12:43:35 to 13:06:04: all six rows PASS per the runner, 11
    of 11 marks captured with the verified cycle; 9 pictures judged PASS, 2 FAIL. —
    observed 2026-12-19.

## Results

Verdicts are from the wrapper's
[`summary.txt`](board-regression/ok3572-c-2026-12-19/summary.txt). Picture distances are
from the camera-check output in
[`pictures/`](board-regression/ok3572-c-2026-12-19/pictures/).

| Row | log | picture | trace | row |
| --- | --- | --- | --- | --- |
| A1 startup | PASS: master and kernel-lease each `VERDICT two-planes PASS 2 buffers on planes 59,149 (bottom,top)`, `commits=1 latched=1`; lease `connector=230 connector_name=HDMI-A-1 crtc=94 primary=59 overlays=149,167,184 objects=6`, observed 2026-12-19 | PASS: 2 pictures, two-planes frame (blue bottom plane, red top plane); blue distance 22.3, red 32.3, tolerance 40, observed 2026-12-19 | PASS: 2 trace files ok, 5 lines each (`A1/*.trace-check`), observed 2026-12-19 | PASS (observed 2026-12-19) |
| A2 steady-state | PASS: 7200 frames, 3 buffers per plane, 14398 releases in order, 0 dropped, 0 missed vblanks, observed 2026-12-19 | PASS: 1 picture; blue distance 22.3, red 32.3, tolerance 48; the EXPECT tests the shared blue and red regions only, so it cannot tell the rotate scene from the two-planes frame ("How strong the picture evidence is"), observed 2026-12-19 | PASS: 1 trace file, 43199 lines, commit 7200 latched 7200 released 14398, observed 2026-12-19 | PASS (observed 2026-12-19) |
| A3 stop-restart | PASS: TERM exit 0 (`stopped by SIGTERM or SIGINT during the hold, buffers released`), KILL exit 137, each after 1 commit; both restarts `VERDICT two-planes PASS`, observed 2026-12-19 | PASS: 4 pictures (two holds, two restarts); blue 22.3 in all four, red 32.3 in three and 38.6 in restart-start-1, tolerance 40, observed 2026-12-19 | PASS: 4 trace files ok (KILL's needs shape only); all four have 5 lines, commit 1 latched 1, observed 2026-12-19 | PASS (observed 2026-12-19) |
| A4 lease-loss | PASS: 60 frames on planes 59,149, then revoked: `DeviceLost once, buffers 1,4 released`; `lease_revoked=1 first_attempt=Err(Backend(DeviceLost)) device_lost_events=1 still_busy=- outputs_after=0 planes_after=0`; no commit-like record after `before_revoke`, observed 2026-12-19 | FAIL: 1 picture. Blue 22.3 and red 32.3 passed (tolerance 48), but the "no white frame" edge check measured (241.4, 233.0, 236.6), distance 332.4, and the "no yellow frame" edge check (220.9, 221.2, 23.5), distance 205.3: the shot shows the framed two-planes scene, which the revoke run cannot draw — its frozen frame is a plain base fill and one white band, no frame and no yellow (read from source, `tools/drm-harness/src/scenarios.rs`). It is a late frame of an earlier hold (inferred), a capture artifact, not a board defect, observed 2026-12-19 | PASS: 1 trace file, 1451 lines, commit 241 latched 241 released 482 device_lost 1, observed 2026-12-19 | FAIL (observed 2026-12-19) |
| A5 modeset | PASS: 20 modes listed; `1920x1080@60 -> 1920x1080@50`, 61 commits latched before, 6001 after the switch, `1920x1080@60` restored; no kernel WARNING, observed 2026-12-19 | PASS: 1 picture (two-planes drawing in the 50 Hz mode, `--modeset-compare drawing` EXPECT); blue 22.3, red 32.3, tolerance 40, observed 2026-12-19 | PASS: 1 trace file, 36369 lines, commit 6062 latched 6062 released 12120, observed 2026-12-19 | PASS (observed 2026-12-19) |
| A6 display-recovery | PASS: master loss reported as `error:commit:Backend(Rejected)` after 0 ms, second attempt the same; `crtc_active_after_loss=false`; `still_busy=5,6 last_shown=5,6 not_released=-`; new run `relatched=7200`, `crtc_active_end=true`, observed 2026-12-19 | FAIL: 2 pictures. hold-start-1 PASS (blue 22.3, red 32.3, tolerance 40). hold-start-2 FAIL: where the recovered scene's green bottom was expected the shot measured blue (20.0, 41.0, 124.0), distance 185.7, and where its yellow top was expected, red (196.0, 10.0, 31.0), distance 220.7 (tolerance 40): again the framed two-planes scene, not the green-and-yellow recovered scene that hold draws (read from source; a late frame, inferred), observed 2026-12-19 | PASS: 1 trace file, 86409 lines, commit 14403 (ok 14401, err 2 — the `result.txt` trace line says 14401, the known defect), latched 14401, released 28798, observed 2026-12-19 | FAIL (observed 2026-12-19) |

The wrapper's per-row verdicts, verbatim (stdout of `judge`), observed 2026-12-19:

```
ROW A1 log=PASS picture=PASS trace=PASS row=PASS
ROW A2 log=PASS picture=PASS trace=PASS row=PASS
ROW A3 log=PASS picture=PASS trace=PASS row=PASS
ROW A4 log=PASS picture=FAIL trace=PASS row=FAIL
ROW A5 log=PASS picture=PASS trace=PASS row=PASS
ROW A6 log=PASS picture=FAIL trace=PASS row=FAIL
judge exit 1
```

The runner summary, verbatim
([`runner.txt`](board-regression/ok3572-c-2026-12-19/runner.txt)), observed 2026-12-19.
The runner's per-row status is the log leg's verdict; the judge then failed A4 and A6 on
their picture legs.

```
A1 startup PASS host_start=2026-12-19T12:43:35Z host_end=2026-12-19T12:47:35Z host_seconds=240
A2 steady-state PASS host_start=2026-12-19T12:47:35Z host_end=2026-12-19T12:49:35Z host_seconds=120
A3 stop-restart PASS host_start=2026-12-19T12:49:35Z host_end=2026-12-19T12:57:56Z host_seconds=501
A4 lease-loss PASS host_start=2026-12-19T12:57:56Z host_end=2026-12-19T13:00:01Z host_seconds=125
A5 modeset PASS host_start=2026-12-19T13:00:01Z host_end=2026-12-19T13:02:02Z host_seconds=121
A6 display-recovery PASS host_start=2026-12-19T13:02:02Z host_end=2026-12-19T13:06:04Z host_seconds=242
runner exit status: 0
```

**How strong the picture evidence is.** Every one of the 11 shots has a distinct sha256
([`omitted-files.sha256.txt`](board-regression/ok3572-c-2026-12-19/omitted-files.sha256.txt));
on 2026-12-13 some pairs were byte-identical (A1-hold-start-1 = A3-hold-start-1, and
A1-hold-start-2 = A5-hold-start-1). The two A1 shots, 2.5 min apart in the same static
scene, differ: either the capture path varies per frame or the two shots delivered frames
of different moments — not told apart (inferred). A1, A2, A3, A5 and A6-before expect only
the shared blue and red colours, and the same scene sequence ran in all four starts of the
session: a late frame from an earlier start or an earlier row passes those checks. With
the capture lag measured after the run (the probes), a PASS picture leg on this board
today does not prove that the live scanout showed that scene at shot time; the log and
trace legs carry the rows' evidence, and the picture legs corroborate where they can. The
two FAILs are the shots where staleness is detectable: the scene in them cannot be drawn
by the row that was live. — observed 2026-12-19.

**Colour margins.** The KVM shifts the harness colours: blue measured (20, 41, 124)
against the expected (0, 32, 128), distance 22.3; red (196, 10, 31) against (224, 16,
16), distance 32.3 (2026-12-13: blue 21.1, red 30.6). The closest margin of the run is
A3-restart-start-1's red, 38.6 against tolerance 40; then the shared blue 22.3 and red
32.3 against 40. No colours file was used. — observed 2026-12-19.

### Compared with the 2026-12-13 baseline

Verbatim, observed 2026-12-19:

```
$ sh scripts/board-regression.sh compare docs/board-regression/ok3572-c-2026-12-19/summary.txt docs/board-regression/ok3572-c-2026-12-13.baseline
CHANGED A4 picture: baseline=PASS run=FAIL
CHANGED A4 row: baseline=PASS run=FAIL
CHANGED A6 picture: baseline=PASS run=FAIL
CHANGED A6 row: baseline=PASS run=FAIL
DIFFERENT: 4 change(s) against the baseline
compare exit 1
```

Each CHANGED line, explained:

| Change | Cause | Tag |
| --- | --- | --- |
| row A4: picture and row `PASS -> FAIL` | the one A4 shot shows the framed two-planes scene; the revoke run's frozen frame is a plain base fill and one white band and cannot show the white and yellow edges the check measured (read from source, `tools/drm-harness/src/scenarios.rs`). The shot is a late frame of an earlier hold: the capture path lagged by many minutes (the probes). The row's log and trace legs PASS, so the FAIL is a capture artifact, not a board display defect (inferred) | observed 2026-12-19 |
| row A6: picture and row `PASS -> FAIL` | the A6-after shot shows the framed scene; the recovered scene is green and yellow (read from source, `tools/drm-harness/src/scenarios.rs`). Same cause: a late frame (the probes). The row's log and trace legs PASS, so the FAIL is a capture artifact (inferred) | observed 2026-12-19 |

**No log or trace leg changed**, and the baseline's known notes still hold. A6 still
reports the master loss at the commit (`error:commit:Backend(Rejected)` twice) and still
passes with `still_busy=5,6`: the shape the Q-07 decision keeps — buffers stay Scanning
after a refused commit following loss
([`stm32mp257-q07-refused-commit-decision.md`](stm32mp257-q07-refused-commit-decision.md),
commit `7c876301`; the engine test is pinned at `4a83c44a`; read from source) — observed
here on RK3572 (observed 2026-12-19). The trace counts that the design fixes are
identical to 2026-12-13: A2 7200/14398/43199 lines, A5 6062/12120/36369, A6
14403/28798/86409; A4 differs slightly (241 commits, 482 releases, 1451 lines against
240/480/1445) with the hook timing. `scripts/board-scenarios.sh` itself did not change
since `57676de` (`git log`). — observed 2026-12-19, compared with observed 2026-12-13.

**Commits since `57676de`.** There are 424 of them. Nine touch `tools/drm-harness`:
`794dd538`, `695042f0`, `25d3c496`, `c568b99d` (the panthor and v3d fence sources behind
`--fence-source`), `ffb05dea`, `6033f0b8`, `4c765bd5` (the `panthor-probe` subcommand and
its flags), `09e989ea` (the replaced-gate dropped reason) and `ece6c6e9` (`fence-hold
--hold-after-signal-ms`). That is why the binary grew from 1895240 to 2157928 bytes. None
of them touches the scene drawing used by rows A1-A6 (read from source, the commit diffs).
`f48bd84a` (2026-12-14) is the only change to `scripts/display-guard.sh` and added the
init.d handling seen in today's guard output; `cf245db1` is the only change to
`scripts/board-regression.sh` (the AM62P R5F path and its host self-test);
`scripts/board-scenarios.sh` did not change. The log and trace legs passed with the same
planes, events and verdict lines as on 2026-12-13, so no effect of those commits on A1-A6
was seen. — read from source (`git log`), observed 2026-12-19.

**New baseline.**
[`ok3572-c-2026-12-19.baseline`](board-regression/ok3572-c-2026-12-19.baseline) is this
run's summary under a header of notes, for later runs with `--capture kvm`. Verbatim,
observed 2026-12-19:

```
$ sh scripts/board-regression.sh compare docs/board-regression/ok3572-c-2026-12-19/summary.txt docs/board-regression/ok3572-c-2026-12-19.baseline
SAME: the summary matches the baseline
compare exit 0
```

Known not-PASS legs: **A4 picture, A6 picture** (rows A4 and A6 FAIL), both capture-path
artifacts as explained above. The 2026-12-13 baseline stays as the record of that run.

## Comparison with other boards

Against the 2026-12-13 run on this board (same kernel, same KVM kind, six days apart):
every log and trace count that the design fixes is identical (A2, A5, A6 above), the A6
loss shows at the commit on both, and the planes are the same. The picture legs are the
difference: on 2026-12-13 all 11 judged shots were consistent with their rows' scenes and
the capture lag was measured at 60-90 s after the restore; today's lag reached 13-19+
minutes after the fact and two shots show frames their rows cannot draw. — observed
2026-12-19, compared with observed 2026-12-13.

Against the NanoPC-T6 (RK3588) run of 2026-12-15
([`board-regression-nanopc-t6-2026-12-15.md`](board-regression-nanopc-t6-2026-12-15.md)),
every leg passed with KVM capture (`judge exit 0`); that page records only its first shot
of the run as stale and does not record a capture lag of this kind. Today's two FAILs are
on this board's KVM path, not in the rows: the same rows passed on both boards' log and
trace legs. — observed 2026-12-19, compared with observed 2026-12-15.

## Result directory

[`board-regression/ok3572-c-2026-12-19/`](board-regression/ok3572-c-2026-12-19/) holds 64
files:

- A1: `result.txt`, both runs' logs, traces, `*.trace-check` and the (empty)
  `*.trace-check.err` (9 files);
- A2: `result.txt`, `rotate.log`, `rotate.trace-check`, `rotate.trace-check.err`
  (`rotate.trace` omitted, 4646080 bytes);
- A3: `result.txt` and all four runs' logs, traces, checks and errs (17 files);
- A4: `result.txt`, `revoke.log`, `revoke.trace` (150728 bytes), `revoke.trace-check`,
  `revoke.trace-check.err`;
- A5: `result.txt`, `modeset.log.excerpt.txt`, `modeset.trace-check`,
  `modeset.trace-check.err` (`modeset.log` and `modeset.trace` omitted);
- A6: `result.txt`, `recovery.log.excerpt.txt`, `recovery.trace-check`,
  `recovery.trace-check.err` (`recovery.log` and `recovery.trace` omitted);
- `summary.txt` (the wrapper's summary), `runner.txt` (the runner's stdout and exit
  status), `marks.log` (the marker hook's 27 lines);
- `pictures/pictures.log` (picture-hook format) and one `*.check.txt` per judged picture
  (11, the camera-check output the wrapper kept with `--evidence`);
- `display-stop.txt`, `display-restore.txt`, `dmesg-new.txt` (the 24 dmesg lines added
  during the session) and `board-after.txt` (`date -u` and `ls -la /tmp` after cleanup);
- the bundle
  [`scenarios-2026-12-19-regression-rk3572.txt`](board-regression/ok3572-c-2026-12-19/scenarios-2026-12-19-regression-rk3572.txt),
  with every row's `result.txt`, kernel `6.12.58` and a relative command line, written by
  `board-regression.sh bundle --soc rk3572`; the bundle step ran its own secrets check and
  passed.

Every fetched board file was passed through `scripts/redact-board-log.sh`, which changed
none of them (58 files). Five text files are not committed because of their size:
`A2/rotate.trace` (4646080 bytes, 43199 lines), `A5/modeset.log` (542942, 6091),
`A5/modeset.trace` (3908863, 36369), `A6/recovery.log` (1308202, 14444) and
`A6/recovery.trace` (9304668, 86409). The 11 KVM JPEGs (about 50 kB each) are not
committed either, as on the 2026-12-13 page. Their sha256 and sizes are in
[`omitted-files.sha256.txt`](board-regression/ok3572-c-2026-12-19/omitted-files.sha256.txt).
The first and last 40 lines of the A5 and A6 logs are in
[`A5/modeset.log.excerpt.txt`](board-regression/ok3572-c-2026-12-19/A5/modeset.log.excerpt.txt)
and
[`A6/recovery.log.excerpt.txt`](board-regression/ok3572-c-2026-12-19/A6/recovery.log.excerpt.txt)
(81 lines each). The `*.trace-check` counts are those of the full files. The attempt-1 and
run-2 trees and their pictures are session scratch and not committed; run 2's two
set-aside pictures are hashed in "Method". — observed 2026-12-19.

## Defects seen (described, not fixed)

- **The KVM capture path lags by many minutes on this board** (new today). The two probe
  screenshots after the run (13:19:44 and 13:25:21 UTC) showed harness-era frames, the
  second showing the recovered scene 19 min after the harness had exited; the content
  advanced between the probes with no board-side actor able to cause it. The two FAIL
  picture legs today are this defect's effect, not board display defects (inferred). It is
  not a defect of the scripts. It invalidates single-shot picture evidence on this board
  until its lag is bounded; the 2026-12-13 advice to take pictures late in a long hold is
  insufficient when the lag exceeds the hold. The cause inside the capture path is not
  measured. — observed 2026-12-19.
- **The `trace:` line of `result.txt` hides refused commits** (recorded 2026-12-13,
  persists). In A6 it says `commit=14401`, but the trace has 14403 commits (`commit_ok
  14401`, `commit_err 2`, `A6/recovery.trace-check`). — observed 2026-12-19.
- **A6 passes with the on-screen buffers still busy** (recorded; the rule, not a script
  bug). This is the Q-07 shape the decision keeps. — observed 2026-12-19.
- **`display-guard.sh` cannot manage this board's compositor** (recorded 2026-12-12 and
  2026-12-13) — **fixed**: `f48bd84a` added the init.d handling; today the guard stopped
  and restored `init.d/S49weston` itself. — observed 2026-12-19; read from source
  (`git log`).

## Not measured

- The cause of the KVM lag inside the capture path (buffering, encoding, or the tool
  server): not measured.
- What the HDMI wire actually carried at 13:19-13:25 UTC, and what the KVM showed after
  13:25:21 (no probe was taken after that): not measured.
- Whether the live scanout showed the correct scene during A4 and A6: not measured — the
  capture path cannot answer it on this board today.
- Board-host clock agreement: not re-verified in this session (the 2026-12-13 run
  verified it to the second).
- `lsmod` before and after: not recorded in this session.
- A pre-session `/tmp` listing and a separate pre-run `drm-holders.sh` listing: not
  recorded.
- The DSI-1 panel output and the `Writeback-1` connector: not used, not measured.
- `--provoke`, `--provoke-replaced`, `--provoke-caps-changed`: not run (not part of rows
  A1-A6 of the wrapper).
- A `colours` file for this KVM: not made. The default EXPECT colours passed on the nine
  PASS legs.
- The attempt-1 and run-2 per-row pictures and verdicts: not kept (deleted as invalid or
  overwritten); run 2's two set-aside pictures are hashed in "Method".