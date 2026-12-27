# Raspberry Pi 5 (vc4): pre-composition rows A1-A6, `--max-compositions 2` and the fill row, over `--source master` and through a one-plane kernel lease, 2026-12-27

**Scope.** This is a **non-milestone CPU blend** run: every composed frame on this page was flattened by the
engine's CPU blender into a framebuffer. These are non-milestone CPU blends, not hardware composition. The page claims
**none of M1, M2 or M3**, ticks no porting-checklist item and makes no backend decision. Plan #498, item `board-rpi5`.
This board had no precompose runner row before (its only pre-composition page is the CPU timing bench
[`precompose-bench-rpi5-2026-12-26.md`](precompose-bench-rpi5-2026-12-26.md)).

Two sets of runs, both recorded: (a)-(d) over `--source master` as on
[`nanopc-t6-2-precompose-fill-multi-2026-12-26.md`](nanopc-t6-2-precompose-fill-multi-2026-12-26.md), where every
A row and FILL reported `not composed` (the frames fit the 17 planes, as on the Pi 4 in
[`rpi4-precompose-fill-multi-2026-12-26.md`](rpi4-precompose-fill-multi-2026-12-26.md)); then (a)-(d) again through
the one-plane kernel-lease wrapper of
[`rpi4-lease-precompose-fill-multi-2026-12-27.md`](rpi4-lease-precompose-fill-multi-2026-12-27.md), where every row
composed and passed.

Tags: **observed 2026-12-27** (ssh) = printed on the board this date by the commands below, read over ssh;
**observed 2026-12-27 (KVM)** = seen in a screenshot of the board's HDMI output; **inferred** = drawn from tagged
lines; **not measured**. Host names, addresses, serial numbers, UART paths and credentials are left out.

## Setup

| Item | Value | Tag |
| --- | --- | --- |
| Source | workspace at main `538d475a` (contains the runner opt-ins `--precompose`, `--max-compositions`, `--precompose-fill`, `--fill-frames` of `scripts/board-scenarios.sh`) | observed 2026-12-27 |
| Build | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` on the task machine: static aarch64 musl `drm-harness`, 2560888 bytes, sha256 `b858c2caf77b63d8a3a90b05acae3b818049570293454625565f025dfeaac0de`, equal on host and board (the same bytes as the binaries of the 2026-12-26 and 2026-12-27 Pi 4 pages) | observed 2026-12-27 |
| Board | Raspberry Pi 5 Model B Rev 1.1, Debian 13 (Raspberry Pi OS), kernel `6.18.50+rpt-rpi-2712`, 64-bit userland; not rebooted | observed 2026-12-27 |
| Device | `/dev/dri/card1` (driver `vc4-drm`), passed as `--device /dev/dri/card1`; `card0` is `v3d` (no display) and was not used | observed 2026-12-27 |
| Output | `HDMI-A-1` (connector 35, CRTC 94) connected, 1920x1080@60 current, 20 modes; `HDMI-A-2` disconnected; `Writeback-1`, `Writeback-2` unknown | observed 2026-12-27 |
| Planes on the CRTC | primary 83, 16 overlays (107, 118, ..., 272) per the A1 kernel-lease record of the master runs; the engine saw 83 and 107-261 (`leased_not_seen=272`) | observed 2026-12-27 |
| Lease (wrapper runs) | every harness log of run (c): `lease route=kernel device=/dev/dri/card1 lessee=1 connector=35 connector_name=HDMI-A-1 crtc=94 primary=83 overlays=- objects=3` and `lease_check leased_planes=83 engine_planes=83 not_leased=- leased_not_seen=- outputs=1` (12 logs, all identical) | observed 2026-12-27 |
| Copied to a scratch directory under the board's `/tmp` | `drm-harness`, `board-scenarios.sh`, `linux-board-preflight.sh`, `display-guard.sh`, and for the second set the wrapper `lease1.sh`; removed after the runs | observed 2026-12-27 |
| Palette | `harness` (default) | observed 2026-12-27 |

Preflight (`sh linux-board-preflight.sh --harness <scratch>/drm-harness --guard <scratch>/display-guard.sh`, exit 0),
observed 2026-12-27:

```
preflight: cards=card0,card1
preflight: connector.card1-HDMI-A-1=connected modes=20
preflight: connector.card1-HDMI-A-2=disconnected modes=0
preflight: connector.card1-Writeback-1=unknown modes=0
preflight: connector.card1-Writeback-2=unknown modes=0
preflight: connected_connectors=1
preflight: display_unit=none
preflight: harness=ok scenarios=modeset,recovery
preflight: tmp_free_kb=4123264
preflight: VERDICT=ok
```

Display setup: `display_unit=none`, `systemctl is-active display-manager` `inactive`, `display-guard.sh detect` empty,
and no weston, labwc, wayfire, Xorg, sway, cage or drm-harness process before or after the runs; tty1 (fbcon) showed
the login prompt before and after. Nothing was stopped, so nothing had to be restored. After the runs the kernel's
DRM state had fbcon's framebuffer (allocated by `[fbcon]`, RG16 1920x1080) back on plane 83 and no DRM client open.
observed 2026-12-27.

### How the second set was put on a one-plane lease

`board-scenarios.sh` has no option for a one-plane lease, and no code was changed. As on the Pi 4 lease page, the
runner was given, as its HARNESS, a scratch wrapper `lease1.sh` next to `drm-harness` that rewrites every `--source X`
into `--source kernel-lease --planes=` (an empty overlay list: the in-process lessor leases the CRTC, the connector and
the primary plane only) and then `exec`s `drm-harness` with the other arguments unchanged. The wrapper is byte for byte
the one printed on [`rpi4-lease-precompose-fill-multi-2026-12-27.md`](rpi4-lease-precompose-fill-multi-2026-12-27.md)
(compared with `diff` on the task machine, no difference). observed 2026-12-27.

So in the second set the runner's labels `-- two-planes --source master` and `-- precompose-fill --source master` in
`result.txt` name the arguments the runner passed, not the source used: every log has the one-plane `lease` record
above. A6 was run with `--loss disable`, because the harness refuses `recovery --loss master` on a lease; the CRTC is
turned off on the lease's own descriptor instead. observed 2026-12-27.

## Commands

On the board, from the scratch directory, `H` = the harness path, `W` = the wrapper path,
`BOARD_SCENARIOS_START_WAIT=60` in the environment for both sets:

| Run | Command |
| --- | --- |
| (a) master | `sh board-scenarios.sh --out out-a --device /dev/dri/card1 --precompose $H` |
| (b) master | `sh board-scenarios.sh --out out-b --device /dev/dri/card1 --precompose --max-compositions 2 $H` |
| (c) master | `sh board-scenarios.sh --out out-c --device /dev/dri/card1 --precompose --precompose-fill --fill-frames 120 --trace $H` |
| (d) master | `sh board-scenarios.sh --out out-d --device /dev/dri/card1 --precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace $H` |
| (a) lease | `sh board-scenarios.sh --out lout-a --device /dev/dri/card1 --loss disable --precompose $W` |
| (b) lease | `sh board-scenarios.sh --out lout-b --device /dev/dri/card1 --loss disable --precompose --max-compositions 2 $W` |
| (c) lease | `sh board-scenarios.sh --out lout-c --device /dev/dri/card1 --loss disable --precompose --precompose-fill --fill-frames 120 --trace $W` |
| (d) lease | `sh board-scenarios.sh --out lout-d --device /dev/dri/card1 --loss disable --precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace $W` |

Master runs 03:13:27-03:18:36 UTC, lease runs 03:19:07-03:29:07 UTC.

## Verdict lines as printed: master runs

Every runner exit status was 1 (every row FAIL, only for `not composed`). observed 2026-12-27.

### (a) master `--precompose`

```
A1 startup FAIL host_start=2026-12-27T03:13:27Z host_end=2026-12-27T03:13:33Z host_seconds=6
A2 steady-state FAIL host_start=2026-12-27T03:13:33Z host_end=2026-12-27T03:13:43Z host_seconds=10
A3 stop-restart FAIL host_start=2026-12-27T03:13:43Z host_end=2026-12-27T03:14:02Z host_seconds=19
A4 lease-loss FAIL host_start=2026-12-27T03:14:02Z host_end=2026-12-27T03:14:06Z host_seconds=4
A5 modeset FAIL host_start=2026-12-27T03:14:06Z host_end=2026-12-27T03:14:08Z host_seconds=2
A6 display-recovery FAIL host_start=2026-12-27T03:14:08Z host_end=2026-12-27T03:14:15Z host_seconds=7
exit_a=1
```

### (b) master `--precompose --max-compositions 2`

```
A1 startup FAIL host_start=2026-12-27T03:14:15Z host_end=2026-12-27T03:14:21Z host_seconds=6
A2 steady-state FAIL host_start=2026-12-27T03:14:21Z host_end=2026-12-27T03:14:31Z host_seconds=10
A3 stop-restart FAIL host_start=2026-12-27T03:14:31Z host_end=2026-12-27T03:14:50Z host_seconds=19
A4 lease-loss FAIL host_start=2026-12-27T03:14:50Z host_end=2026-12-27T03:14:54Z host_seconds=4
A5 modeset FAIL host_start=2026-12-27T03:14:54Z host_end=2026-12-27T03:14:56Z host_seconds=2
A6 display-recovery FAIL host_start=2026-12-27T03:14:56Z host_end=2026-12-27T03:15:02Z host_seconds=6
exit_b=1
```

### (c) master `--precompose --precompose-fill --fill-frames 120 --trace`

```
A1 startup FAIL host_start=2026-12-27T03:15:02Z host_end=2026-12-27T03:15:08Z host_seconds=6
A2 steady-state FAIL host_start=2026-12-27T03:15:08Z host_end=2026-12-27T03:15:18Z host_seconds=10
A3 stop-restart FAIL host_start=2026-12-27T03:15:18Z host_end=2026-12-27T03:15:37Z host_seconds=19
A4 lease-loss FAIL host_start=2026-12-27T03:15:37Z host_end=2026-12-27T03:15:41Z host_seconds=4
A5 modeset FAIL host_start=2026-12-27T03:15:41Z host_end=2026-12-27T03:15:44Z host_seconds=3
A6 display-recovery FAIL host_start=2026-12-27T03:15:44Z host_end=2026-12-27T03:15:50Z host_seconds=6
FILL precompose-fill FAIL host_start=2026-12-27T03:15:50Z host_end=2026-12-27T03:16:49Z host_seconds=59
exit_c=1
```

### (d) master `--precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace`

```
A1 startup FAIL host_start=2026-12-27T03:16:49Z host_end=2026-12-27T03:16:55Z host_seconds=6
A2 steady-state FAIL host_start=2026-12-27T03:16:55Z host_end=2026-12-27T03:17:05Z host_seconds=10
A3 stop-restart FAIL host_start=2026-12-27T03:17:05Z host_end=2026-12-27T03:17:24Z host_seconds=19
A4 lease-loss FAIL host_start=2026-12-27T03:17:24Z host_end=2026-12-27T03:17:28Z host_seconds=4
A5 modeset FAIL host_start=2026-12-27T03:17:28Z host_end=2026-12-27T03:17:30Z host_seconds=2
A6 display-recovery FAIL host_start=2026-12-27T03:17:30Z host_end=2026-12-27T03:17:37Z host_seconds=7
FILL precompose-fill FAIL host_start=2026-12-27T03:17:37Z host_end=2026-12-27T03:18:36Z host_seconds=59
exit_d=1
```

### Harness VERDICT lines of the master runs

Every harness run exited 0 with a `PASS` verdict; the runner FAILed each row only because no frame was composed. From
`out-c/*/result.txt`, observed 2026-12-27:

```
A1  VERDICT two-planes PASS 2 buffers on planes 83,107 (bottom,top); precompose: no composition, the frames fit the planes   (master and kernel-lease runs)
    precompose: composed=none
    failed: two-planes: not composed (no `composed N` with N >= 1 in the VERDICT line)   (twice)
    failed: trace: compose=0 but the harness's records say no composed record   (twice)
A2  VERDICT rotate PASS 600 frames, 3 buffers per plane, 1198 releases in order, 0 dropped, 0 missed vblanks; precompose: no composition, the frames fit the planes
    failed: rotate: not composed (no `composed N` with N >= 1 in the VERDICT line)
A3  VERDICT two-planes PASS 2 buffers on planes 83,107 (bottom,top); stopped by SIGTERM or SIGINT during the hold, buffers released; precompose: no composition, the frames fit the planes
    both restarts: VERDICT two-planes PASS 2 buffers on planes 83,107 (bottom,top); precompose: no composition, the frames fit the planes
    failed: two-planes: not composed (no `composed N` with N >= 1 in the VERDICT line)   (three times)
A4  VERDICT revoke PASS 60 frames on planes 83,107, then revoked: DeviceLost once, buffers 3,6 released; precompose: no composition, the frames fit the planes
    failed: revoke: not composed (no `composed N` with N >= 1 in the VERDICT line)
A5  VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 61 commits latched before, 51 after the switch; 1920x1080@60 restored; precompose: no composition, the frames fit the planes
    failed: modeset: not composed (no `composed N` with N >= 1 in the VERDICT line)
A6  VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; no buffer held beyond the last latched frame (5,6); a new run latched 181 commits; precompose: no composition, the frames fit the planes
    failed: recovery: not composed (no `composed N` with N >= 1 in the VERDICT line)
FILL VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (248832000 pixels); composed 0 frames (0 compositions); precompose: no composition, the frames fit the planes
    fill: frames=120 fills=120 composed=0 compositions=0
    trace: fill=120
    failed: precompose-fill: not composed (no `composed N` with N >= 1 in the VERDICT line)
```

In (c) every A row also carries `failed: trace: compose=0 but the harness's records say no composed record`. Runs (a)
and (b) printed the same `VERDICT` lines without the trace lines; (b) and (d) append the max-compositions note
`max-compositions 2: no frame composed` to every `VERDICT` line, and the runner's evidence line
`precompose: max-compositions=2 one=0 two=0`, e.g. (d) FILL:

```
VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (248832000 pixels); composed 0 frames (0 compositions); precompose: no composition, the frames fit the planes; max-compositions 2: no frame composed
precompose: max-compositions=2 one=0 two=0
```

So over `--source master` the engine put the overlay of every row on its own plane (83 and 107) and never blended:
`not composed`, the same failure the Pi 4 showed on 2026-12-26. observed 2026-12-27.

## Verdict lines as printed: one-plane lease runs

Every runner exit status was 0 (all rows PASS; A5 runs here, the monitor offers a second mode). observed 2026-12-27.

### (a) lease `--precompose`

```
A1 startup PASS host_start=2026-12-27T03:19:07Z host_end=2026-12-27T03:19:14Z host_seconds=7
A2 steady-state PASS host_start=2026-12-27T03:19:14Z host_end=2026-12-27T03:20:24Z host_seconds=70
A3 stop-restart PASS host_start=2026-12-27T03:20:24Z host_end=2026-12-27T03:20:43Z host_seconds=19
A4 lease-loss PASS host_start=2026-12-27T03:20:43Z host_end=2026-12-27T03:20:53Z host_seconds=10
A5 modeset PASS host_start=2026-12-27T03:20:53Z host_end=2026-12-27T03:20:55Z host_seconds=2
A6 display-recovery PASS host_start=2026-12-27T03:20:55Z host_end=2026-12-27T03:21:02Z host_seconds=7
exit_a=0
```

### (b) lease `--precompose --max-compositions 2`

```
A1 startup PASS host_start=2026-12-27T03:21:02Z host_end=2026-12-27T03:21:08Z host_seconds=6
A2 steady-state PASS host_start=2026-12-27T03:21:08Z host_end=2026-12-27T03:22:18Z host_seconds=70
A3 stop-restart PASS host_start=2026-12-27T03:22:18Z host_end=2026-12-27T03:22:37Z host_seconds=19
A4 lease-loss PASS host_start=2026-12-27T03:22:37Z host_end=2026-12-27T03:22:47Z host_seconds=10
A5 modeset PASS host_start=2026-12-27T03:22:47Z host_end=2026-12-27T03:22:49Z host_seconds=2
A6 display-recovery PASS host_start=2026-12-27T03:22:49Z host_end=2026-12-27T03:22:56Z host_seconds=7
exit_b=0
```

### (c) lease `--precompose --precompose-fill --fill-frames 120 --trace`

```
A1 startup PASS host_start=2026-12-27T03:22:56Z host_end=2026-12-27T03:23:02Z host_seconds=6
A2 steady-state PASS host_start=2026-12-27T03:23:02Z host_end=2026-12-27T03:24:12Z host_seconds=70
A3 stop-restart PASS host_start=2026-12-27T03:24:12Z host_end=2026-12-27T03:24:31Z host_seconds=19
A4 lease-loss PASS host_start=2026-12-27T03:24:31Z host_end=2026-12-27T03:24:41Z host_seconds=10
A5 modeset PASS host_start=2026-12-27T03:24:41Z host_end=2026-12-27T03:24:44Z host_seconds=3
A6 display-recovery PASS host_start=2026-12-27T03:24:44Z host_end=2026-12-27T03:24:50Z host_seconds=6
FILL precompose-fill PASS host_start=2026-12-27T03:24:50Z host_end=2026-12-27T03:26:01Z host_seconds=71
exit_c=0
```

### (d) lease `--precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace`

```
A1 startup PASS host_start=2026-12-27T03:26:01Z host_end=2026-12-27T03:26:08Z host_seconds=7
A2 steady-state PASS host_start=2026-12-27T03:26:08Z host_end=2026-12-27T03:27:18Z host_seconds=70
A3 stop-restart PASS host_start=2026-12-27T03:27:18Z host_end=2026-12-27T03:27:37Z host_seconds=19
A4 lease-loss PASS host_start=2026-12-27T03:27:37Z host_end=2026-12-27T03:27:47Z host_seconds=10
A5 modeset PASS host_start=2026-12-27T03:27:47Z host_end=2026-12-27T03:27:49Z host_seconds=2
A6 display-recovery PASS host_start=2026-12-27T03:27:49Z host_end=2026-12-27T03:27:56Z host_seconds=7
FILL precompose-fill PASS host_start=2026-12-27T03:27:56Z host_end=2026-12-27T03:29:07Z host_seconds=71
exit_d=0
```

### Harness VERDICT lines of the lease runs

`lout-c/*/result.txt`, harness `VERDICT` lines and the evidence lines, observed 2026-12-27:

```
A1  VERDICT two-planes PASS 2 buffers on planes 83 (bottom,top); composed 1 (layer 1 into layer 0, 518400 pixels)   (both runs)
    precompose: composed=1  trace: commit=1 latched=1 released=1 dropped=0 device_lost=0 lines=7  trace: compose=1
A2  VERDICT rotate PASS 600 frames, 3 buffers per plane, 1199 releases in order, 0 dropped, 3588 missed vblanks; composed 600 (layer 1 into layer 0, 311040000 pixels)
    precompose: composed=600
    trace: commit=600 latched=600 released=1199 dropped=0 device_lost=0 lines=4200
    trace: compose=600
    frames=600 presented=600 dropped=0 releases=1199 order_violations=0
    composed=600 blend_releases=600
A3  VERDICT two-planes PASS 2 buffers on planes 83 (bottom,top); stopped by SIGTERM or SIGINT during the hold, buffers released; composed 1 (layer 1 into layer 0, 518400 pixels)
    TERM: exit=0 after commits=1; KILL: exit=137 after commits=1; both restarts VERDICT two-planes PASS ... composed 1
A4  VERDICT revoke PASS 60 frames on planes 83, then revoked: DeviceLost once, buffers 3 released; composed 60 (layer 1 into layer 0, 31104000 pixels)
    trace: commit=60 latched=60 released=120 dropped=0 device_lost=1 lines=425
    lease_revoked=1 first_attempt=Err(Backend(DeviceLost)) device_lost_events=1 still_busy=- outputs_after=0 planes_after=0
A5  VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 9 commits latched before, 9 after the switch; 1920x1080@60 restored; composed 18 (layer 1 into layer 0, 9331200 pixels)
    from=1920x1080@60 to=1920x1080@50 restored=1920x1080@60
    trace: commit=18 latched=18 released=34 dropped=0 device_lost=0 lines=125
A6  VERDICT recovery PASS disable loss reported as error:commit:Backend(Rejected) after 99 ms; no buffer held beyond the last latched frame (7); a new run latched 26 commits; composed 52 (layer 1 into layer 0, 26956800 pixels)
    trace: commit=52 latched=52 released=103 dropped=0 device_lost=0 lines=367
    loss=disable made=ok crtc_active_after_loss=false
    reported=true still_busy=7 last_shown=7 not_released=- relatched=26 crtc_active_end=true
```

Run (a) printed the same `VERDICT` lines without the trace evidence (A6 also `after 99 ms`). Runs (b) and (d) printed
the same `VERDICT` lines with the harness's max-compositions note appended, and the runner's evidence line; (d):

```
VERDICT two-planes PASS 2 buffers on planes 83 (bottom,top); composed 1 (layer 1 into layer 0, 518400 pixels); max-compositions 2: 1 composition in 1 frames, 2 in 0 frames
precompose: max-compositions=2 one=1 two=0
VERDICT rotate PASS 600 frames, 3 buffers per plane, 1199 releases in order, 0 dropped, 3588 missed vblanks; composed 600 (layer 1 into layer 0, 311040000 pixels); max-compositions 2: 1 composition in 600 frames, 2 in 0 frames
precompose: max-compositions=2 one=600 two=0
VERDICT revoke PASS 60 frames on planes 83, then revoked: DeviceLost once, buffers 3 released; composed 60 (layer 1 into layer 0, 31104000 pixels); max-compositions 2: 1 composition in 60 frames, 2 in 0 frames
precompose: max-compositions=2 one=60 two=0
VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 9 commits latched before, 9 after the switch; 1920x1080@60 restored; composed 18 (layer 1 into layer 0, 9331200 pixels); max-compositions 2: 1 composition in 18 frames, 2 in 0 frames
precompose: max-compositions=2 one=18 two=0
VERDICT recovery PASS disable loss reported as error:commit:Backend(Rejected) after 100 ms; no buffer held beyond the last latched frame (7); a new run latched 26 commits; composed 52 (layer 1 into layer 0, 26956800 pixels); max-compositions 2: 1 composition in 52 frames, 2 in 0 frames
precompose: max-compositions=2 one=52 two=0
```

Run (b) printed the same, its A6 `after 99 ms`. `2 in 0 frames` everywhere: rows A1-A6 and FILL have one
engine-writable layer, so no frame can get two compositions (inferred, as the runner's usage text says).
observed 2026-12-27.

The `missed vblanks` count of A2 (3588 in 600 frames, about 6 per frame) fits the CPU blend of the 960x540 overlay
into the mapped buffer inside each commit: 518400 covered pixels at about 212 ns per pixel on the 2026-12-26 bench is
about 110 ms per frame, so the 600 frames take about 60 s of the row's 70 s (inferred). The runner judges drops
(`allow_drops=0`, 0 dropped), not missed vblanks.

Rows as a list, for the page checker (from the blocks above):

- A1 startup: VERDICT FAIL in master (a)-(d) (harness PASS, `not composed`); VERDICT PASS in lease (a)-(d), composed 1 in both runs.
- A2 steady-state: VERDICT FAIL in master (a)-(d) (`not composed`, 0 missed vblanks); VERDICT PASS in lease (a)-(d), composed 600 of 600 presented.
- A3 stop-restart: VERDICT FAIL in master (a)-(d) (`not composed`); VERDICT PASS in lease (a)-(d), composed 1 in the TERM run and both restarts.
- A4 lease-loss: VERDICT FAIL in master (a)-(d) (`not composed`); VERDICT PASS in lease (a)-(d), composed 60, DeviceLost once.
- A5 modeset: VERDICT FAIL in master (a)-(d) (harness PASS 60 -> 50 Hz, `not composed`); VERDICT PASS in lease (a)-(d), composed 18 across the 60 -> 50 Hz switch.
- A6 display-recovery: VERDICT FAIL in master (a)-(d) (`--loss master`, `not composed`); VERDICT PASS in lease (a)-(d), `--loss disable`, composed 52.
- fill (stopped-producer, row FILL): VERDICT FAIL in master (c) and (d) (120 fills, composed 0); VERDICT PASS in lease (c) and (d), 120 fills, 120 composed frames; (a) and (b) not run (no `--precompose-fill`).

## FILL row (lease runs (c) and (d))

`lout-c/FILL/result.txt`, observed 2026-12-27:

```
SCENARIO precompose-fill PASS
host_start=2026-12-27T03:24:50Z
host_end=2026-12-27T03:26:01Z
host_seconds=71
-- precompose-fill --source master
exit=0
VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (248832000 pixels); composed 120 frames (120 compositions); composed 121 (layer 1 into layer 0, 62726400 pixels)
precompose: composed=121
fill: frames=120 fills=120 composed=120 compositions=120
commits=121 latched=121
trace: compose=121 lines=967
trace: fill=120
```

`lout-d/FILL/result.txt`, observed 2026-12-27:

```
SCENARIO precompose-fill PASS
host_start=2026-12-27T03:27:56Z
host_end=2026-12-27T03:29:07Z
host_seconds=71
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

No `FILL: no start record` note in either run (`BOARD_SCENARIOS_START_WAIT=60`). `trace: fill=120` equals `fills=120`.
The `-- precompose-fill --source master` label is the runner's; the log's `lease` record shows the one-plane lease
(see Setup). The trace-check of (c) printed `TRACE commit 121`, `commit_err 0`, `compose 121`, `fill 120`,
`latched 121`, `released 241`, `dropped 0`, `device_lost 0`. observed 2026-12-27.

Order check on the task machine (awk over the two FILL traces copied from the board): 121 commits each; every commit
after the first (120) is preceded, since the previous commit, by an `ev=fill` and then an `ev=compose` (0
exceptions); 120 `ev=fill ... result=ok` lines in each, each `pixels=2073600`. observed 2026-12-27. The mean time from
one `ev=fill` to the next in (c) is 566.7 ms (119 intervals, from the trace timestamps), so the 120 fills take about
68 s of the row's 71 s; the full-screen fill and the 960x540 blend both go into mapped vc4 buffers (inferred cause;
fill and blend times on their own not measured).

## Kernel messages and picture

- Serial console: **not captured.** The serial MCP server reported the adapter as
  `unavailable: ... Connection reset by peer` at the start of the session. Instead, `sudo dmesg` was read over ssh
  before and after the runs: 715 lines both times, **no new kernel messages** (`diff` empty). observed 2026-12-27.
- Picture, observed 2026-12-27 (KVM), screenshots at 1920x1080 through the HDMI capture:
  - before the runs: the tty1 login prompt.
  - during the lease runs: a blue full screen with a white edge and a red rectangle with a yellow edge in the middle
    (the A1-A6 picture, `expect="blue full screen with white edge, red rectangle with yellow edge on top in the
    middle"`); a green full screen with a white edge under the red rectangle with its yellow edge and a white band
    (the FILL row's filled spares, as its `expect` says); and two frames with a blue background, the red rectangle
    without its yellow edge, and white vertical bands both inside the rectangle and in the background to its right.
    The last kind does not match either `expect` string; its cause was not looked into (not measured).
  - after the runs: the tty1 login prompt again.
  - Caveat: the capture lags the board. A screenshot taken at 03:30 UTC, after every run had ended, still showed a
    FILL frame, and the next one showed tty1. So which run and frame each screenshot belongs to is not known exactly
    (inferred from the lag); the pictures show that composed frames were scanned out during the lease runs, not which
    row produced which frame. No picture was taken during the master runs' holds.

## Failures

- Master (a)-(d): every A row and FILL FAIL `not composed`. The harness passed each run (exit 0, `PASS` verdicts)
  with the overlay on plane 107, so nothing was blended. This is the expected vc4 outcome with 17 planes, not a
  harness fault. In (c) and (d) the runner's trace check adds `trace: compose=0 but the harness's records say no
  composed record`, which follows from the same missing composition (inferred).
- Lease (a)-(d): none. No row FAILed and none was BLOCKED. No harness run failed apart from the intended SIGKILL of A3
  (`exit=137`).

The OUT directories were read on the board and copied to the task machine; nothing of them is committed. The board's
scratch directory was removed afterwards: `/tmp` holds only the systemd-private directories it held before, and no
`drm-harness` process is left. observed 2026-12-27.

## Not done

- A6 with `--loss master` on the one-plane lease: not possible (harness refusal); it ran over master in the first
  set, where it was `not composed`.
- A frame with two compositions: no current row has two engine-writable layers.
- A one-plane lease option in the runner itself: not added (no code changes in this item); the wrapper stands in for
  it.
- `ce_fill_buffer` (C entry point): not exercised; these runs drive the Rust engine only.
- Serial console capture, a picture tied to a given row or frame, fill and blend times on their own, CPU frequency,
  pinning, repeat runs: not measured.
