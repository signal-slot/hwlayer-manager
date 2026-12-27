# SL1680 (Luna): pre-composition rows A1-A6, `--max-compositions 2` and the fill row, 2026-12-27

**Scope.** This is a **non-milestone CPU blend** run. Every composed frame on this page was flattened into a
framebuffer by the engine's CPU blender. These are non-milestone CPU blends, not hardware composition. The SL1680
(Synaptics) is **not listed in SoW §5.4**. The page claims **none of M1, M2 or M3**, ticks no item of the porting
checklist and makes no backend decision. Plan #498, item `board-sl1680`. The four runs (a)-(d) are the ones of
[`nanopc-t6-2-precompose-fill-multi-2026-12-26.md`](nanopc-t6-2-precompose-fill-multi-2026-12-26.md). The board state
before this session is on [`sl1680-board-scenarios-2026-12-26.md`](sl1680-board-scenarios-2026-12-26.md).

Tags: **observed 2026-12-27 (ssh)** = printed on the board this date by the commands below and read over ssh;
**observed 2026-12-27 (KVM)** = HDMI capture through the board's NanoKVM; **inferred** = drawn from tagged lines;
**not measured**. Host names, addresses, serial numbers, UART paths, user names and credentials are left out. Times
are the board's UTC.

## Setup

| Item | Value | Tag |
| --- | --- | --- |
| Source | workspace at main `538d475a`. The runner `scripts/board-scenarios.sh` is the one already merged there, unchanged | observed 2026-12-27 |
| Build | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` on the task machine: static aarch64 musl ELF `drm-harness`, 2560888 bytes, sha256 `b858c2caf77b63d8a3a90b05acae3b818049570293454625565f025dfeaac0de`. Size and sha256 are equal on the host and on the board, and equal to the binary of the 2026-12-27 Pi 4 lease page | observed 2026-12-27 (ssh) |
| Board | Toradex Luna SL1680, Common Torizon OS, kernel `6.12.11`. Up since 2026-12-25 04:18:40 UTC both before and after the session, so not rebooted | observed 2026-12-27 (ssh) |
| DRM device | `card0` = `synaptics` (default `/dev/dri/card0`, no `--device` given); `card1` = `pvrsrvkm` (GPU, not used). The board user is in the `video` group, so the harness ran as that user without sudo or a container | observed 2026-12-27 (ssh) |
| Output | `HDMI-A-1` connected (connector 47, CRTC 45), 5 modes, 1920x1080@60 current; `DSI-1` disconnected | observed 2026-12-27 (ssh) |
| Planes the harness saw | 40 primary XR24/AR24/XB24/AB24 on the output; 32 overlay, YUV formats only (NV12, NV21, UYVY, VYUY, YUYV, YVYU), on the output; 37 primary, not on this output (DSI) | observed 2026-12-27 (ssh), harness `plane` records |
| Copied to the board | `drm-harness`, `board-scenarios.sh`, `linux-board-preflight.sh`, `display-guard.sh` into a scratch directory under `/tmp`. The directory was removed after the runs | observed 2026-12-27 (ssh) |
| Display client `keyhole-app` | **before:** unit `disabled`, `inactive`. Container `keyhole` `exited` at 2026-12-26 11:00:55 UTC, restart policy `on-failure`. **after:** exactly the same. Nothing was stopped, started, enabled or disabled, because nothing held the display (`display_unit=none`) | observed 2026-12-27 (ssh) |
| Other containers | `tailscale` and `usbmuxd` up, the others exited, the same before and after. None touched | observed 2026-12-27 (ssh) |
| Source of the runs | `--source master` (the runner's default) composed on every row, so the one-plane kernel-lease wrapper of [`rpi4-lease-precompose-fill-multi-2026-12-27.md`](rpi4-lease-precompose-fill-multi-2026-12-27.md) was **not needed and not run** | observed 2026-12-27 (ssh) |

Why master composes here (inferred, from the `assign` and `plan` records): the only overlay on the output (32) takes
YUV formats only. So the engine cannot put the ARGB top layer on a plane of its own. It blends layer 1 into layer 0
and scans out the result on plane 40 alone (`plan ... assigned=1 planes=40`).

Preflight: `sh linux-board-preflight.sh --harness <scratch>/drm-harness --guard <scratch>/display-guard.sh` exited 0,
observed 2026-12-27 (ssh):

```
preflight: cards=card0,card1
preflight: connector.card0-DSI-1=disconnected modes=0
preflight: connector.card0-HDMI-A-1=connected modes=5
preflight: connected_connectors=1
preflight: display_unit=none
preflight: harness=ok scenarios=modeset,recovery
preflight: tmp_free_kb=1725964
preflight: VERDICT=ok
```

## Commands

Run on the board from the scratch directory, with `H` = `<scratch>/drm-harness` and every output directory under the
scratch directory:

| Run | Command |
| --- | --- |
| (a) | `sh board-scenarios.sh --out out-a --precompose $H` |
| (b) | `sh board-scenarios.sh --out out-b --precompose --max-compositions 2 $H` |
| (c) | `sh board-scenarios.sh --out out-c --precompose --precompose-fill --fill-frames 120 --trace $H` |
| (d) | `sh board-scenarios.sh --out out-d --precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace $H` |

The runs took place from 03:20:25 to 03:32:46 UTC. `BOARD_SCENARIOS_START_WAIT` was not set. No `no start record`
note was printed.

## Runner RESULT lines as printed

Every runner exit status was 0: no FAIL, no BLOCKED. observed 2026-12-27 (ssh). The `Killed` line in A3 is the
runner's intended SIGKILL of the harness (`KILL: exit=137`).

### (a) `--precompose`

```
A1 startup PASS host_start=2026-12-27T03:20:25Z host_end=2026-12-27T03:20:32Z host_seconds=7
A2 steady-state PASS host_start=2026-12-27T03:20:32Z host_end=2026-12-27T03:21:52Z host_seconds=80
board-scenarios.sh: line 704: 137899 Killed                  "$harness" $common --source master --seconds 600 $(pcarg) $ta two-planes > "$log" 2>&1
A3 stop-restart PASS host_start=2026-12-27T03:21:52Z host_end=2026-12-27T03:22:11Z host_seconds=19
A4 lease-loss PASS host_start=2026-12-27T03:22:11Z host_end=2026-12-27T03:22:22Z host_seconds=11
A5 modeset PASS host_start=2026-12-27T03:22:22Z host_end=2026-12-27T03:22:25Z host_seconds=3
A6 display-recovery PASS host_start=2026-12-27T03:22:25Z host_end=2026-12-27T03:22:31Z host_seconds=6
exit(a)=0
```

### (b) `--precompose --max-compositions 2`

```
A1 startup PASS host_start=2026-12-27T03:23:33Z host_end=2026-12-27T03:23:39Z host_seconds=6
A2 steady-state PASS host_start=2026-12-27T03:23:39Z host_end=2026-12-27T03:25:00Z host_seconds=81
board-scenarios.sh: line 704: 138713 Killed                  "$harness" $common --source master --seconds 600 $(pcarg) $ta two-planes > "$log" 2>&1
A3 stop-restart PASS host_start=2026-12-27T03:25:00Z host_end=2026-12-27T03:25:19Z host_seconds=19
A4 lease-loss PASS host_start=2026-12-27T03:25:19Z host_end=2026-12-27T03:25:30Z host_seconds=11
A5 modeset PASS host_start=2026-12-27T03:25:30Z host_end=2026-12-27T03:25:32Z host_seconds=2
A6 display-recovery PASS host_start=2026-12-27T03:25:32Z host_end=2026-12-27T03:25:39Z host_seconds=7
exit(b)=0
```

### (c) `--precompose --precompose-fill --fill-frames 120 --trace`

```
A1 startup PASS host_start=2026-12-27T03:25:39Z host_end=2026-12-27T03:25:45Z host_seconds=6
A2 steady-state PASS host_start=2026-12-27T03:25:45Z host_end=2026-12-27T03:27:06Z host_seconds=81
board-scenarios.sh: line 704: 139517 Killed                  "$harness" $common --source master --seconds 600 $(pcarg) $ta two-planes > "$log" 2>&1
A3 stop-restart PASS host_start=2026-12-27T03:27:06Z host_end=2026-12-27T03:27:25Z host_seconds=19
A4 lease-loss PASS host_start=2026-12-27T03:27:25Z host_end=2026-12-27T03:27:36Z host_seconds=11
A5 modeset PASS host_start=2026-12-27T03:27:36Z host_end=2026-12-27T03:27:39Z host_seconds=3
A6 display-recovery PASS host_start=2026-12-27T03:27:39Z host_end=2026-12-27T03:27:45Z host_seconds=6
FILL precompose-fill PASS host_start=2026-12-27T03:27:45Z host_end=2026-12-27T03:29:12Z host_seconds=87
exit(c)=0
```

### (d) `--precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace`

```
A1 startup PASS host_start=2026-12-27T03:29:12Z host_end=2026-12-27T03:29:19Z host_seconds=7
A2 steady-state PASS host_start=2026-12-27T03:29:19Z host_end=2026-12-27T03:30:39Z host_seconds=80
board-scenarios.sh: line 704: 144410 Killed                  "$harness" $common --source master --seconds 600 $(pcarg) $ta two-planes > "$log" 2>&1
A3 stop-restart PASS host_start=2026-12-27T03:30:39Z host_end=2026-12-27T03:30:59Z host_seconds=20
A4 lease-loss PASS host_start=2026-12-27T03:30:59Z host_end=2026-12-27T03:31:10Z host_seconds=11
A5 modeset PASS host_start=2026-12-27T03:31:10Z host_end=2026-12-27T03:31:12Z host_seconds=2
A6 display-recovery PASS host_start=2026-12-27T03:31:12Z host_end=2026-12-27T03:31:19Z host_seconds=7
FILL precompose-fill PASS host_start=2026-12-27T03:31:19Z host_end=2026-12-27T03:32:46Z host_seconds=87
exit(d)=0
```

The rows as a list, taken from the blocks above and the harness lines below:

- A1 startup: VERDICT PASS in (a)-(d), composed 1 over master and composed 1 over kernel-lease.
- A2 steady-state: VERDICT PASS in (a)-(d), composed 600 of 600 presented, 0 dropped.
- A3 stop-restart: VERDICT PASS in (a)-(d), composed 1 in the TERM run and in both restarts.
- A4 lease-loss: VERDICT PASS in (a)-(d), composed 60, DeviceLost once.
- A5 modeset: VERDICT PASS in (a)-(d), 1920x1080@60 -> @50 -> @60, composed 16.
- A6 display-recovery: VERDICT PASS in (a)-(d), `--loss master`, composed 46.
- fill (stopped-producer, row FILL): VERDICT PASS in (c) and (d), 120 fills, 120 composed frames. Not run in (a) and (b), which have no `--precompose-fill`.

## Harness VERDICT lines and runner evidence

From `out-c/*/result.txt` (run (c)): the harness `VERDICT` lines and the runner's evidence lines. observed 2026-12-27 (ssh):

```
A1  VERDICT two-planes PASS 2 buffers on planes 40 (bottom,top); composed 1 (layer 1 into layer 0, 518400 pixels)   (master and kernel-lease)
    precompose: composed=1  commits=1 latched=1  trace: commit=1 latched=1 released=1 dropped=0 device_lost=0 lines=7  trace: compose=1
    kernel-lease: lease route=kernel device=/dev/dri/card0 lessee=1 connector=47 connector_name=HDMI-A-1 crtc=45 primary=40 overlays=32 objects=4
A2  VERDICT rotate PASS 600 frames, 3 buffers per plane, 1199 releases in order, 0 dropped, 4186 missed vblanks; composed 600 (layer 1 into layer 0, 311040000 pixels)
    precompose: composed=600
    trace: commit=600 latched=600 released=1199 dropped=0 device_lost=0 lines=4200
    trace: compose=600
A3  TERM: exit=0 after commits=1
    VERDICT two-planes PASS 2 buffers on planes 40 (bottom,top); stopped by SIGTERM or SIGINT during the hold, buffers released; composed 1 (layer 1 into layer 0, 518400 pixels)
    KILL: exit=137 after commits=1
    both restarts: VERDICT two-planes PASS 2 buffers on planes 40 (bottom,top); composed 1 (layer 1 into layer 0, 518400 pixels)
A4  VERDICT revoke PASS 60 frames on planes 40, then revoked: DeviceLost once, buffers 3 released; composed 60 (layer 1 into layer 0, 31104000 pixels)
    trace: commit=60 latched=60 released=120 dropped=0 device_lost=1 lines=425
    trace: compose=60
A5  VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 8 commits latched before, 8 after the switch; 1920x1080@60 restored; composed 16 (layer 1 into layer 0, 8294400 pixels)
    trace: commit=16 latched=16 released=30 dropped=0 device_lost=0 lines=111
    trace: compose=16
A6  VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; no buffer held beyond the last latched frame (5); a new run latched 23 commits; composed 46 (layer 1 into layer 0, 23846400 pixels)
    trace: commit=46 latched=46 released=91 dropped=0 device_lost=0 lines=327
    trace: compose=46
```

Run (a) printed the same `VERDICT` lines without the trace evidence, including the same `4186 missed vblanks` in A2.
From (a), observed 2026-12-27 (ssh):

```
A4  lease_revoked=1 first_attempt=Err(Backend(DeviceLost)) device_lost_events=1 still_busy=- outputs_after=0 planes_after=0
A5  modes=5 1920x1080@60 1920x1080@60 1920x1080@50 1280x720@60 1280x720@60
A6  loss=master made=ok crtc_active_after_loss=false
    first=error:validate:Backend(Platform(13)) first_ms=0 second=error:commit:Backend(Rejected) master_back=ok
    reported=true still_busy=5 last_shown=5 not_released=- relatched=23 crtc_active_end=true
```

### max-compositions notes (runs (b) and (d))

Runs (b) and (d) printed the same `VERDICT` lines, each with the harness's max-compositions note appended, plus the
runner's evidence line. From (b), observed 2026-12-27 (ssh):

```
A1  VERDICT two-planes PASS 2 buffers on planes 40 (bottom,top); composed 1 (layer 1 into layer 0, 518400 pixels); max-compositions 2: 1 composition in 1 frames, 2 in 0 frames
    precompose: max-compositions=2 one=1 two=0
A2  VERDICT rotate PASS 600 frames, 3 buffers per plane, 1199 releases in order, 0 dropped, 4186 missed vblanks; composed 600 (layer 1 into layer 0, 311040000 pixels); max-compositions 2: 1 composition in 600 frames, 2 in 0 frames
    precompose: max-compositions=2 one=600 two=0
A3  VERDICT two-planes PASS 2 buffers on planes 40 (bottom,top); stopped by SIGTERM or SIGINT during the hold, buffers released; composed 1 (layer 1 into layer 0, 518400 pixels); max-compositions 2: 1 composition in 1 frames, 2 in 0 frames
    precompose: max-compositions=2 one=1 two=0   (TERM run and both restarts)
A4  VERDICT revoke PASS 60 frames on planes 40, then revoked: DeviceLost once, buffers 3 released; composed 60 (layer 1 into layer 0, 31104000 pixels); max-compositions 2: 1 composition in 60 frames, 2 in 0 frames
    precompose: max-compositions=2 one=60 two=0
A5  VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 8 commits latched before, 8 after the switch; 1920x1080@60 restored; composed 16 (layer 1 into layer 0, 8294400 pixels); max-compositions 2: 1 composition in 16 frames, 2 in 0 frames
    precompose: max-compositions=2 one=16 two=0
A6  VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; no buffer held beyond the last latched frame (5); a new run latched 23 commits; composed 46 (layer 1 into layer 0, 23846400 pixels); max-compositions 2: 1 composition in 46 frames, 2 in 0 frames
    precompose: max-compositions=2 one=46 two=0
```

Run (d) printed the same A1, A2, A4, A5 and A6 `VERDICT` lines as (b), character for character. observed 2026-12-27 (ssh).

Every frame shows `2 in 0 frames`. Rows A1-A6 and FILL have one engine-writable layer, so no frame can get two
compositions (inferred, as the runner's usage text says). So `--max-compositions 2` changed nothing on this board
except the notes.

The `missed vblanks` of A2 (4186 for 600 frames, the same in all four runs) follow from the blend inside each commit.
The blend takes about 118-120 ms for the 960x540 layer (`compose ... blend_us=118073` to `120383` in the logs), so
600 frames take about 80 s (inferred). The harness's `resources` line for A2 of (c) says `wall_ms=80022 cpu_pct=91.6`.
The runner judges dropped frames (`allow_drops=0`, 0 dropped), not missed vblanks.

## FILL row (runs (c) and (d))

`out-c/FILL/result.txt`, observed 2026-12-27 (ssh):

```
SCENARIO precompose-fill PASS
host_start=2026-12-27T03:27:45Z
host_end=2026-12-27T03:29:12Z
host_seconds=87
-- precompose-fill --source master
exit=0
VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (248832000 pixels); composed 120 frames (120 compositions); composed 121 (layer 1 into layer 0, 62726400 pixels)
precompose: composed=121
fill: frames=120 fills=120 composed=120 compositions=120
commits=121 latched=121
trace: compose=121 lines=967
trace: fill=120
```

`out-d/FILL/result.txt`, observed 2026-12-27 (ssh):

```
SCENARIO precompose-fill PASS
host_start=2026-12-27T03:31:19Z
host_end=2026-12-27T03:32:46Z
host_seconds=87
-- precompose-fill --source master
exit=0
VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (248832000 pixels); composed 120 frames (120 compositions); composed 121 (layer 1 into layer 0, 62726400 pixels); max-compositions 2: 1 composition in 121 frames, 2 in 0 frames
precompose: composed=121
precompose: max-compositions=2 one=121 two=0
fill: frames=120 fills=120 composed=120 compositions=120
commits=121 latched=121
trace: compose=121 lines=967
trace: fill=120
```

Each fill of a 1920x1080 spare took about 0.57 s (`fill spare=3 background=2 pixels=2073600 fill_us=570904`, and
568643 to 570904 for the first six). Each fill is followed by a ~0.12 s blend, which accounts for the 87 s of the row
(inferred). The harness's `resources` line for FILL of (c) says `wall_ms=87187 cpu_pct=95.0`.

`drm-harness trace-check` on the FILL trace of (c), run on the board, observed 2026-12-27 (ssh):

```
TRACE lines 967
TRACE hdr 1
TRACE check 121
TRACE validate 121
TRACE commit 121
TRACE commit_ok 121
TRACE commit_err 0
TRACE compose 121
TRACE fill 120
TRACE latched 121
TRACE released 241
TRACE dropped 0
TRACE dropped_replaced 0
TRACE dropped_device_lost 0
TRACE latch_timeout 0
TRACE device_lost 0
TRACE caps_changed 0
```

Order check on the task machine, with awk over the two FILL traces copied from the board. Each trace has 121
commits. Every commit after the first (120 of them) is preceded, since the previous commit, by an `ev=fill` and then
an `ev=compose`, with 0 exceptions. Each trace has 120 `ev=fill ... result=ok` lines. observed 2026-12-27. The copies
were deleted afterwards.

## Picture

All screenshots were taken through the board's NanoKVM at 1920x1080. The NanoKVM delivered stale frames: right after a scene
changed, the first one or two screenshots still showed the previous picture. Up to about 3 minutes after the last
run ended, it still returned FILL frames in which the bar advanced 8 px per request. So a screenshot's time is not
the time its frame was shown. Each picture below is judged only against what it shows, not against when it was taken.

- Before the runs: **black**, two screenshots. observed 2026-12-27 (KVM).
- During A2 of (a): a dark blue full screen with a light vertical bar, and a red rectangle at 480,270 960x540 with its
  own light vertical bar. Two screenshots in a row show both bars at different positions. This matches the rotate
  scene: the overlay rectangle is blended into the full-screen layer and scanned out as one picture. observed
  2026-12-27 (KVM).
- During and after FILL of (c): green with a light edge around the screen, the red rectangle with a yellow edge in the
  middle, and a light band in the rectangle that moves to the right from one screenshot to the next (x about 504, 512,
  520 ... 576). This matches the harness's `expect` line for the fill row: "green with white edge (the filled spares)
  under the red rectangle, a white band sweeping across it". observed 2026-12-27 (KVM). The first blue frame of the
  fill row was not caught (not measured).
- After the runs and the stale frames: **black**, the same as before. observed 2026-12-27 (KVM).
- Colours were not measured. Neither were z-order or alpha on the output, nor the pictures of A1, A3-A6 and of runs
  (b) and (d) (not measured).

## Kernel messages

`dmesg` was read over ssh after the runs. The `syna_drm` driver logs its modeset (`Reset planes`, `Set mode:
1920x1080`, timing lines) and, at each mode change, `[drm:syna_tmds_encoder_helper_mode_set [syna_drm]] *ERROR* skip
hdmi modeset to (0), handled internally`. That `*ERROR*` line appears 8 times in total, which equals A5's two mode
switches times four runs (inferred). Every A5 still latched 8 commits after the switch and restored @60. There was
no oops, `BUG:` or call trace. The other lines in the same window are Wi-Fi driver lines with no link to these runs.
observed 2026-12-27 (ssh). The serial console was not captured: no console is leased for this board (not measured).

## Failures

None. No row FAILed or was BLOCKED in (a)-(d), and both FILL runs passed. The only non-zero harness exits were the
intended SIGKILL in A3 (`exit=137`), once per run.

## Clean-up and board state at the end

- The scratch directory, with the harness, the scripts and the `out-*` result directories, was removed. `/tmp`
  holds only what it held before. No `drm-harness` process is left. observed 2026-12-27 (ssh).
- `keyhole-app`: `disabled` / `inactive` before and after; container `keyhole` `exited` (2026-12-26 11:00:55 UTC,
  restart `on-failure`) before and after. **Equal; nothing restored, because nothing was changed.** observed 2026-12-27 (ssh).
- No reboot (same boot time before and after). No package, unit, boot or display configuration was changed. No
  container was started or stopped. observed 2026-12-27 (ssh).
- Plane properties (zpos, alpha) after the runs: not read, because `debugfs` is not readable without sudo and the
  `props` tool was not deployed this time (not measured). A5 restored 1920x1080@60 in every run (observed). Plane 40
  shows the black console picture again (observed 2026-12-27 (KVM)).

## Not done

- One-plane kernel-lease runs: not needed, because master composed on every row.
- A frame with two compositions: no current row has two engine-writable layers.
- `ce_fill_buffer` (C entry point): not exercised. These runs drive the Rust engine only.
- Serial console, colour measurement, fill and blend timing beyond the log lines above, CPU frequency, pinning,
  repeat runs: not measured.
