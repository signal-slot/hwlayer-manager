# reTerminal CM4 (vc4): pre-composition rows A1-A6, `--max-compositions 2` and the fill row, over `--source master` and through a one-plane kernel lease, 2026-12-27

**Scope.** This is a **non-milestone CPU blend** run: every composed frame on this page was flattened by the
engine's CPU blender into a framebuffer. These are non-milestone CPU blends, not hardware composition. The page claims
**none of M1, M2 or M3**, ticks no porting-checklist item and makes no backend decision. Plan #498, item
`board-reterminal`. It runs the runner opt-ins of [docs/board-scenarios.md](../board-scenarios.md) §6.7 as
[`nanopc-t6-2-precompose-fill-multi-2026-12-26.md`](nanopc-t6-2-precompose-fill-multi-2026-12-26.md) did. Over
`--source master` every row reported `not composed` (17 planes, the two layers fit two planes), as on the Pi 4
([`rpi4-precompose-fill-multi-2026-12-26.md`](rpi4-precompose-fill-multi-2026-12-26.md)), so (a)-(d) were repeated
through the one-plane kernel-lease wrapper of
[`rpi4-lease-precompose-fill-multi-2026-12-27.md`](rpi4-lease-precompose-fill-multi-2026-12-27.md). Both sets are
recorded below.

Tags: **observed 2026-12-27** (ssh) = printed on the board this date by the commands below, read over ssh;
**inferred** = drawn from tagged lines; **not measured**. The picture is **not measured (KVM away)**: this page holds
log verdicts only. Host names, addresses, serial numbers, UART paths and credentials are left out.

## Setup

| Item | Value | Tag |
| --- | --- | --- |
| Source | workspace at main `538d475a` (contains the runner commits `db336ddf` runner-fix and `f555dd25` runner-followups) | observed 2026-12-27 |
| Build | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` on the task machine (`toolchain: active, target: aarch64-unknown-linux-musl, rustc 1.100.1 (20ddd0171 2026-11-25)`): static aarch64 musl `drm-harness`, 2560888 bytes, sha256 `b858c2caf77b63d8a3a90b05acae3b818049570293454625565f025dfeaac0de`, equal on host and board (the same bytes as the Pi 4 pages' binary) | observed 2026-12-27 |
| Board | Seeed reTerminal, Raspberry Pi Compute Module 4 Rev 1.0 (BCM2711), Raspberry Pi OS arm64 (Debian 13), kernel `6.12.47+rpt-rpi-v8`; not rebooted (uptime about 2.4 h at the end); CPU governor `ondemand` | observed 2026-12-27 |
| Cards | `card0` and `card1` (and `renderD128`); `card0` is `vc4-drm` (the connectors below), `card1` is v3d (not used) | observed 2026-12-27 |
| Device | `/dev/dri/card0`, passed as `--device /dev/dri/card0` | observed 2026-12-27 |
| Connectors | `DSI-1` connected (built-in panel, 720x1280, 1 mode); `HDMI-A-1` connected (20 modes); `HDMI-A-2` disconnected; `Writeback-1` unknown | observed 2026-12-27 |
| Output used | `HDMI-A-1` (connector 33, CRTC 102), 1920x1080@60: the harness's output 0 (`output index=0 id=102 connector=HDMI-A-1 ... selected=yes`, `output index=1 id=90 connector=DSI-1 ... selected=no`), so no output option was needed (the runner has none) | observed 2026-12-27 |
| Planes over master | the A1 kernel-lease run of the master set: `lease route=kernel device=/dev/dri/card0 lessee=1 connector=33 connector_name=HDMI-A-1 crtc=102 primary=91 overlays=127,138,149,160,171,182,193,204,215,226,237,248,259,270,281,292 objects=19` (1 primary + 16 overlays) | observed 2026-12-27 |
| Lease (wrapper runs) | every harness run: `lease route=kernel device=/dev/dri/card0 lessee=1 connector=33 connector_name=HDMI-A-1 crtc=102 primary=91 overlays=- objects=3`; `lease_check leased_planes=91 engine_planes=91 not_leased=- leased_not_seen=- outputs=1` | observed 2026-12-27 |
| Copied to a scratch directory under the board's `/tmp` | `drm-harness`, `board-scenarios.sh`, `linux-board-preflight.sh`, `display-guard.sh`, and for the lease set the wrapper `lease1.sh` (sha256 `2405f88f…81dfdece`, byte for byte the wrapper of the Pi 4 lease page); removed after the runs | observed 2026-12-27 |
| Picture | not measured (KVM away) | not measured |

Preflight (`sh linux-board-preflight.sh --harness ./drm-harness --guard ./display-guard.sh`, exit 0),
observed 2026-12-27:

```
preflight: cards=card0,card1
preflight: connector.card0-DSI-1=connected modes=1
preflight: a5_second_mode.card0-DSI-1=no (modeset needs a second mode; not blocking)
preflight: connector.card0-HDMI-A-1=connected modes=20
preflight: connector.card0-HDMI-A-2=disconnected modes=0
preflight: connector.card0-Writeback-1=unknown modes=0
preflight: connected_connectors=2
preflight: display_unit=none
preflight: harness=ok scenarios=modeset,recovery
preflight: tmp_free_kb=1936236
preflight: VERDICT=ok
```

Display setup: `display_unit=none`, `display-guard.sh detect` empty, `systemctl is-active display-manager`
`inactive`, the Slint demo launcher unit `inactive` and `disabled`, and no weston, labwc, wayfire, Xorg, sway, cage or
drm-harness process before or after the runs; the only logins were this ssh session and the console login on
seat0/tty1. Nobody held the DRM master, so nothing was stopped and nothing had to be restored. After the runs `DSI-1`
and `HDMI-A-1` were `connected enabled` again (the text console back on them), `/tmp` held the same entries as
before. observed 2026-12-27.

### The one-plane lease wrapper

`board-scenarios.sh` has no option for a one-plane lease, and no code was changed. As on the Pi 4 lease page, the
runner was given as its HARNESS the scratch wrapper `lease1.sh` next to `drm-harness`; it rewrites every `--source X`
into `--source kernel-lease --planes=` (an empty overlay list: the in-process lessor leases the CRTC, the connector
and the primary plane only) and `exec`s `drm-harness` with the other arguments unchanged:

```sh
#!/bin/sh
h="$(dirname "$0")/drm-harness"
n=$#; i=0; skip=0
while [ "$i" -lt "$n" ]; do
	a=$1; shift; i=$((i+1))
	if [ "$skip" = 1 ]; then skip=0; continue; fi
	case $a in
	--source) skip=1; set -- "$@" --source kernel-lease --planes= ;;
	--source=*) set -- "$@" --source kernel-lease --planes= ;;
	*) set -- "$@" "$a" ;;
	esac
done
exec "$h" "$@"
```

So in the lease set the runner's labels `-- two-planes --source master` and `-- precompose-fill --source master` name
the arguments the runner passed, not the source used: every log has the one-plane `lease` record above. A6 was run
with `--loss disable` (the harness refuses `recovery --loss master` on a lease). observed 2026-12-27.

## Commands

On the board, from the scratch directory. `H` = `./drm-harness`, `W` = the wrapper's absolute path. Runs (b)-(d) of
the master set and all lease runs had `BOARD_SCENARIOS_START_WAIT=60` in the environment; master run (a) had not (its
rows have no FILL hold).

| Run | Master set (`--source master`, the runner's default) | Lease set (one-plane kernel lease) |
| --- | --- | --- |
| (a) | `sh board-scenarios.sh --out out-a --device /dev/dri/card0 --precompose $H` | `sh board-scenarios.sh --out lout-a --device /dev/dri/card0 --loss disable --precompose $W` |
| (b) | `... --out out-b --device /dev/dri/card0 --precompose --max-compositions 2 $H` | `... --out lout-b --device /dev/dri/card0 --loss disable --precompose --max-compositions 2 $W` |
| (c) | `... --out out-c --device /dev/dri/card0 --precompose --precompose-fill --fill-frames 120 --trace $H` | `... --out lout-c --device /dev/dri/card0 --loss disable --precompose --precompose-fill --fill-frames 120 --trace $W` |
| (d) | `... --out out-d --device /dev/dri/card0 --precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace $H` | `... --out lout-d --device /dev/dri/card0 --loss disable --precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace $W` |

Master set 03:29:26-03:35:07 UTC, lease set 03:35:21-03:46:33 UTC (board clock).

## Summary

| Set | Run | A1 | A2 | A3 | A4 | A5 | A6 | FILL precompose-fill | exit |
|---|---|---|---|---|---|---|---|---|---|
| master | (a) | FAIL | FAIL | FAIL | FAIL | FAIL | FAIL | not run | 1 |
| master | (b) | FAIL | FAIL | FAIL | FAIL | FAIL | FAIL | not run | 1 |
| master | (c) | FAIL | FAIL | FAIL | FAIL | FAIL | FAIL | FAIL | 1 |
| master | (d) | FAIL | FAIL | FAIL | FAIL | FAIL | FAIL | FAIL | 1 |
| lease | (a) | PASS | PASS | PASS | PASS | PASS | PASS | not run | 0 |
| lease | (b) | PASS | PASS | PASS | PASS | PASS | PASS | not run | 0 |
| lease | (c) | PASS | PASS | PASS | PASS | PASS | PASS | PASS | 0 |
| lease | (d) | PASS | PASS | PASS | PASS | PASS | PASS | PASS | 0 |

observed 2026-12-27. Every master FAIL is the runner's `not composed` judgement (plus, with `--trace`, the matching
`trace: compose=0` note): the harness itself printed `VERDICT ... PASS` with `precompose: no composition, the frames
fit the planes` on every run, because the vc4 CRTC offers enough planes for both layers. Unlike the Pi 4 (one mode),
A5 PASSes here on the lease: `HDMI-A-1` offers 20 modes and the switch 1920x1080@60 -> 1920x1080@50 was made through
the lease.

Rows as a list, for the page checker (from the blocks below):

- A1 startup: master VERDICT FAIL in (a)-(d) (`not composed`, harness `VERDICT two-planes PASS` on planes 91,127); lease VERDICT PASS in (a)-(d), composed 1 in both runs.
- A2 steady-state: master VERDICT FAIL in (a)-(d) (`not composed`, 0 missed vblanks); lease VERDICT PASS in (a)-(d), composed 600 of 600 presented.
- A3 stop-restart: master VERDICT FAIL in (a)-(d) (`not composed`); lease VERDICT PASS in (a)-(d), composed 1 in the TERM run and both restarts.
- A4 lease-loss: master VERDICT FAIL in (a)-(d) (`not composed`); lease VERDICT PASS in (a)-(d), composed 60, DeviceLost once.
- A5 modeset: master VERDICT FAIL in (a)-(d) (`not composed`); lease VERDICT PASS in (a)-(d), composed 16 or 17 across the mode switch.
- A6 display-recovery: master VERDICT FAIL in (a)-(d) (`not composed`, `--loss master`); lease VERDICT PASS in (a)-(d), `--loss disable`, composed 46.
- fill (stopped-producer, row FILL): master VERDICT FAIL in (c) and (d) (`composed 0 frames`); lease VERDICT PASS in (c) and (d), 120 fills, 120 composed frames; (a) and (b) not run (no `--precompose-fill`).

## Master set: verdict lines as printed

observed 2026-12-27.

### (a) `--precompose`

```
A1 startup FAIL host_start=2026-12-27T03:29:26Z host_end=2026-12-27T03:29:32Z host_seconds=6
A2 steady-state FAIL host_start=2026-12-27T03:29:32Z host_end=2026-12-27T03:29:42Z host_seconds=10
A3 stop-restart FAIL host_start=2026-12-27T03:29:42Z host_end=2026-12-27T03:30:01Z host_seconds=19
A4 lease-loss FAIL host_start=2026-12-27T03:30:01Z host_end=2026-12-27T03:30:05Z host_seconds=4
A5 modeset FAIL host_start=2026-12-27T03:30:05Z host_end=2026-12-27T03:30:08Z host_seconds=3
A6 display-recovery FAIL host_start=2026-12-27T03:30:08Z host_end=2026-12-27T03:30:14Z host_seconds=6
exit(a)=1
```

### (b) `--precompose --max-compositions 2`

```
A1 startup FAIL host_start=2026-12-27T03:30:23Z host_end=2026-12-27T03:30:29Z host_seconds=6
A2 steady-state FAIL host_start=2026-12-27T03:30:29Z host_end=2026-12-27T03:30:39Z host_seconds=10
A3 stop-restart FAIL host_start=2026-12-27T03:30:39Z host_end=2026-12-27T03:30:58Z host_seconds=19
A4 lease-loss FAIL host_start=2026-12-27T03:30:58Z host_end=2026-12-27T03:31:02Z host_seconds=4
A5 modeset FAIL host_start=2026-12-27T03:31:02Z host_end=2026-12-27T03:31:05Z host_seconds=3
A6 display-recovery FAIL host_start=2026-12-27T03:31:05Z host_end=2026-12-27T03:31:11Z host_seconds=6
exit(b)=1
```

### (c) `--precompose --precompose-fill --fill-frames 120 --trace`

```
A1 startup FAIL host_start=2026-12-27T03:31:11Z host_end=2026-12-27T03:31:17Z host_seconds=6
A2 steady-state FAIL host_start=2026-12-27T03:31:17Z host_end=2026-12-27T03:31:28Z host_seconds=11
A3 stop-restart FAIL host_start=2026-12-27T03:31:28Z host_end=2026-12-27T03:31:47Z host_seconds=19
A4 lease-loss FAIL host_start=2026-12-27T03:31:47Z host_end=2026-12-27T03:31:51Z host_seconds=4
A5 modeset FAIL host_start=2026-12-27T03:31:51Z host_end=2026-12-27T03:31:53Z host_seconds=2
A6 display-recovery FAIL host_start=2026-12-27T03:31:53Z host_end=2026-12-27T03:32:00Z host_seconds=7
FILL precompose-fill FAIL host_start=2026-12-27T03:32:00Z host_end=2026-12-27T03:33:09Z host_seconds=69
exit(c)=1
```

### (d) `--precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace`

```
A1 startup FAIL host_start=2026-12-27T03:33:09Z host_end=2026-12-27T03:33:15Z host_seconds=6
A2 steady-state FAIL host_start=2026-12-27T03:33:15Z host_end=2026-12-27T03:33:26Z host_seconds=11
A3 stop-restart FAIL host_start=2026-12-27T03:33:26Z host_end=2026-12-27T03:33:45Z host_seconds=19
A4 lease-loss FAIL host_start=2026-12-27T03:33:45Z host_end=2026-12-27T03:33:49Z host_seconds=4
A5 modeset FAIL host_start=2026-12-27T03:33:49Z host_end=2026-12-27T03:33:51Z host_seconds=2
A6 display-recovery FAIL host_start=2026-12-27T03:33:51Z host_end=2026-12-27T03:33:58Z host_seconds=7
FILL precompose-fill FAIL host_start=2026-12-27T03:33:58Z host_end=2026-12-27T03:35:07Z host_seconds=69
exit(d)=1
```

### Master set: harness VERDICT lines and runner notes

`OUT/*/result.txt` of master run (b), harness `VERDICT` lines (with the max-compositions note) and the runner's
failure lines, observed 2026-12-27:

```
A1  VERDICT two-planes PASS 2 buffers on planes 91,127 (bottom,top); precompose: no composition, the frames fit the planes; max-compositions 2: no frame composed   (master and kernel-lease run)
    precompose: max-compositions=2 one=0 two=0
    failed: two-planes: not composed (no `composed N` with N >= 1 in the VERDICT line)
A2  VERDICT rotate PASS 600 frames, 3 buffers per plane, 1198 releases in order, 0 dropped, 0 missed vblanks; precompose: no composition, the frames fit the planes; max-compositions 2: no frame composed
    failed: rotate: not composed (no `composed N` with N >= 1 in the VERDICT line)
A3  VERDICT two-planes PASS 2 buffers on planes 91,127 (bottom,top); stopped by SIGTERM or SIGINT during the hold, buffers released; precompose: no composition, the frames fit the planes; max-compositions 2: no frame composed
    TERM: exit=0 after commits=1; KILL: exit=137 after commits=1; both restarts the same VERDICT, not composed
A4  VERDICT revoke PASS 60 frames on planes 91,127, then revoked: DeviceLost once, buffers 3,6 released; precompose: no composition, the frames fit the planes; max-compositions 2: no frame composed
    failed: revoke: not composed (no `composed N` with N >= 1 in the VERDICT line)
A5  VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 61 commits latched before, 51 after the switch; 1920x1080@60 restored; precompose: no composition, the frames fit the planes; max-compositions 2: no frame composed
    failed: modeset: not composed (no `composed N` with N >= 1 in the VERDICT line)
A6  VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; no buffer held beyond the last latched frame (5,6); a new run latched 181 commits; precompose: no composition, the frames fit the planes; max-compositions 2: no frame composed
    failed: recovery: not composed (no `composed N` with N >= 1 in the VERDICT line)
```

Run (a) printed the same `VERDICT` lines without the max-compositions note. Runs (c) and (d) printed them too
(A6 of (c): `no buffer held beyond the last latched frame (7,8)`), with `trace: compose=0` and the extra note
`failed: trace: compose=0 but the harness's records say no composed record` on A2, A4, A5 and A6. The FILL rows of
(c) and (d), `OUT/FILL/result.txt`:

```
-- precompose-fill --source master
VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (248832000 pixels); composed 0 frames (0 compositions); precompose: no composition, the frames fit the planes
fill: frames=120 fills=120 composed=0 compositions=0
commits=121 latched=121
trace: compose=0 lines=845
trace: fill=120
failed: precompose-fill: not composed (no `composed N` with N >= 1 in the VERDICT line)
```

(d) is the same with `; max-compositions 2: no frame composed` appended to the VERDICT and
`precompose: max-compositions=2 one=0 two=0`. The fills ran (120 of 1920x1080 each) but every frame fitted the
planes, so nothing was blended. observed 2026-12-27.

## Lease set: verdict lines as printed

Every runner exit status was 0. observed 2026-12-27.

### (a) `--precompose`

```
A1 startup PASS host_start=2026-12-27T03:35:21Z host_end=2026-12-27T03:35:28Z host_seconds=7
A2 steady-state PASS host_start=2026-12-27T03:35:28Z host_end=2026-12-27T03:36:48Z host_seconds=80
A3 stop-restart PASS host_start=2026-12-27T03:36:48Z host_end=2026-12-27T03:37:07Z host_seconds=19
A4 lease-loss PASS host_start=2026-12-27T03:37:07Z host_end=2026-12-27T03:37:18Z host_seconds=11
A5 modeset PASS host_start=2026-12-27T03:37:18Z host_end=2026-12-27T03:37:21Z host_seconds=3
A6 display-recovery PASS host_start=2026-12-27T03:37:21Z host_end=2026-12-27T03:37:27Z host_seconds=6
exit(a)=0
```

### (b) `--precompose --max-compositions 2`

```
A1 startup PASS host_start=2026-12-27T03:37:27Z host_end=2026-12-27T03:37:34Z host_seconds=7
A2 steady-state PASS host_start=2026-12-27T03:37:34Z host_end=2026-12-27T03:38:54Z host_seconds=80
A3 stop-restart PASS host_start=2026-12-27T03:38:54Z host_end=2026-12-27T03:39:13Z host_seconds=19
A4 lease-loss PASS host_start=2026-12-27T03:39:13Z host_end=2026-12-27T03:39:24Z host_seconds=11
A5 modeset PASS host_start=2026-12-27T03:39:24Z host_end=2026-12-27T03:39:27Z host_seconds=3
A6 display-recovery PASS host_start=2026-12-27T03:39:27Z host_end=2026-12-27T03:39:33Z host_seconds=6
exit(b)=0
```

### (c) `--precompose --precompose-fill --fill-frames 120 --trace`

```
A1 startup PASS host_start=2026-12-27T03:39:33Z host_end=2026-12-27T03:39:40Z host_seconds=7
A2 steady-state PASS host_start=2026-12-27T03:39:40Z host_end=2026-12-27T03:41:00Z host_seconds=80
A3 stop-restart PASS host_start=2026-12-27T03:41:00Z host_end=2026-12-27T03:41:20Z host_seconds=20
A4 lease-loss PASS host_start=2026-12-27T03:41:20Z host_end=2026-12-27T03:41:31Z host_seconds=11
A5 modeset PASS host_start=2026-12-27T03:41:31Z host_end=2026-12-27T03:41:33Z host_seconds=2
A6 display-recovery PASS host_start=2026-12-27T03:41:33Z host_end=2026-12-27T03:41:40Z host_seconds=7
FILL precompose-fill PASS host_start=2026-12-27T03:41:40Z host_end=2026-12-27T03:43:03Z host_seconds=83
exit(c)=0
```

### (d) `--precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace`

```
A1 startup PASS host_start=2026-12-27T03:43:03Z host_end=2026-12-27T03:43:10Z host_seconds=7
A2 steady-state PASS host_start=2026-12-27T03:43:10Z host_end=2026-12-27T03:44:30Z host_seconds=80
A3 stop-restart PASS host_start=2026-12-27T03:44:30Z host_end=2026-12-27T03:44:50Z host_seconds=20
A4 lease-loss PASS host_start=2026-12-27T03:44:50Z host_end=2026-12-27T03:45:01Z host_seconds=11
A5 modeset PASS host_start=2026-12-27T03:45:01Z host_end=2026-12-27T03:45:03Z host_seconds=2
A6 display-recovery PASS host_start=2026-12-27T03:45:03Z host_end=2026-12-27T03:45:10Z host_seconds=7
FILL precompose-fill PASS host_start=2026-12-27T03:45:10Z host_end=2026-12-27T03:46:33Z host_seconds=83
exit(d)=0
```

### Lease set: harness VERDICT lines and runner evidence

`OUT/*/result.txt` of lease run (c), harness `VERDICT` lines and the evidence lines, observed 2026-12-27:

```
A1  VERDICT two-planes PASS 2 buffers on planes 91 (bottom,top); composed 1 (layer 1 into layer 0, 518400 pixels)   (both runs)
    precompose: composed=1  trace: commit=1 latched=1 released=1 dropped=0 device_lost=0 lines=7  trace: compose=1
A2  VERDICT rotate PASS 600 frames, 3 buffers per plane, 1199 releases in order, 0 dropped, 4191 missed vblanks; composed 600 (layer 1 into layer 0, 311040000 pixels)
    precompose: composed=600
    trace: commit=600 latched=600 released=1199 dropped=0 device_lost=0 lines=4200
    trace: compose=600
    frames=600 presented=600 dropped=0 releases=1199 order_violations=0
    composed=600 blend_releases=600
A3  VERDICT two-planes PASS 2 buffers on planes 91 (bottom,top); stopped by SIGTERM or SIGINT during the hold, buffers released; composed 1 (layer 1 into layer 0, 518400 pixels)
    TERM: exit=0 after commits=1; KILL: exit=137 after commits=1; both restarts VERDICT two-planes PASS ... composed 1
A4  VERDICT revoke PASS 60 frames on planes 91, then revoked: DeviceLost once, buffers 3 released; composed 60 (layer 1 into layer 0, 31104000 pixels)
    trace: commit=60 latched=60 released=120 dropped=0 device_lost=1 lines=425
    trace: compose=60
    lease_revoked=1 first_attempt=Err(Backend(DeviceLost)) device_lost_events=1 still_busy=- outputs_after=0 planes_after=0
A5  VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 8 commits latched before, 8 after the switch; 1920x1080@60 restored; composed 16 (layer 1 into layer 0, 8294400 pixels)
    trace: commit=16 latched=16 released=30 dropped=0 device_lost=0 lines=111
    trace: compose=16
A6  VERDICT recovery PASS disable loss reported as error:commit:Backend(Rejected) after 111 ms; no buffer held beyond the last latched frame (5); a new run latched 23 commits; composed 46 (layer 1 into layer 0, 23846400 pixels)
    trace: commit=46 latched=46 released=91 dropped=0 device_lost=0 lines=325
    trace: compose=46
    loss=disable made=ok crtc_active_after_loss=false
    reported=true still_busy=5 last_shown=5 not_released=- relatched=23 crtc_active_end=true
```

Lease run (a) printed the same lines without the trace evidence; its A2 said `4187 missed vblanks`, its A5
`8 commits latched before, 9 after the switch; 1920x1080@60 restored; composed 17 (layer 1 into layer 0, 8812800
pixels)`, its A6 `after 110 ms`. Lease runs (b) and (d) printed the same `VERDICT` lines with the harness's
max-compositions note appended, and the runner's evidence line, e.g. (b):

```
VERDICT two-planes PASS 2 buffers on planes 91 (bottom,top); composed 1 (layer 1 into layer 0, 518400 pixels); max-compositions 2: 1 composition in 1 frames, 2 in 0 frames
VERDICT rotate PASS 600 frames, 3 buffers per plane, 1199 releases in order, 0 dropped, 4190 missed vblanks; composed 600 (layer 1 into layer 0, 311040000 pixels); max-compositions 2: 1 composition in 600 frames, 2 in 0 frames
VERDICT revoke PASS 60 frames on planes 91, then revoked: DeviceLost once, buffers 3 released; composed 60 (layer 1 into layer 0, 31104000 pixels); max-compositions 2: 1 composition in 60 frames, 2 in 0 frames
VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 8 commits latched before, 8 after the switch; 1920x1080@60 restored; composed 16 (layer 1 into layer 0, 8294400 pixels); max-compositions 2: 1 composition in 16 frames, 2 in 0 frames
VERDICT recovery PASS disable loss reported as error:commit:Backend(Rejected) after 110 ms; no buffer held beyond the last latched frame (5); a new run latched 23 commits; composed 46 (layer 1 into layer 0, 23846400 pixels); max-compositions 2: 1 composition in 46 frames, 2 in 0 frames
```

with `precompose: max-compositions=2 one=N two=0` in every row (`one=600 two=0` in A2). `2 in 0 frames` everywhere:
rows A1-A6 and FILL have one engine-writable layer, so no frame can get two compositions (inferred, as the runner's
usage text says).

The `missed vblanks` count of A2 (4187-4191 in 600 frames, about 7 per frame) and A2's 80 s against 10 s over master
follow from the CPU blend of the overlay (518400 pixels per frame) into the 1920x1080 primary inside each commit
(inferred; blend times not measured). The runner judges drops (`allow_drops=0`, 0 dropped), not missed vblanks.

## FILL row (lease runs (c) and (d))

`OUT/FILL/result.txt` of lease run (c), observed 2026-12-27:

```
SCENARIO precompose-fill PASS
-- precompose-fill --source master
exit=0
VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (248832000 pixels); composed 120 frames (120 compositions); composed 121 (layer 1 into layer 0, 62726400 pixels)
precompose: composed=121
fill: frames=120 fills=120 composed=120 compositions=120
commits=121 latched=121
trace: compose=121 lines=967
trace: fill=120
```

`OUT/FILL/result.txt` of lease run (d), observed 2026-12-27:

```
SCENARIO precompose-fill PASS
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

The 120-frame FILL row took 83 s (69 s over master, where nothing was blended). No `FILL: no start record` note
(`BOARD_SCENARIOS_START_WAIT=60`). `trace: fill=120` equals `fills=120`. The `-- precompose-fill --source master`
label is the runner's; the log's `lease` record shows the one-plane lease. observed 2026-12-27.

Order check on the task machine (awk over the two FILL traces copied from the board): 121 commits each; every commit
after the first (120) is preceded, since the previous commit, by an `ev=fill` and then an `ev=compose` (0
exceptions); 120 `ev=fill ... result=ok` lines in each. observed 2026-12-27.

## Kernel messages, console and picture

- `sudo dmesg` over ssh: 729 lines before the runs, 772 after the master set, 772 after the lease set and the
  clean-up. The 43 new lines are one kernel warning, raised by `drm-harness` (UID 1000) at about 03:30:06 UTC, i.e.
  in master run (a)'s A5 modeset row (03:30:05-03:30:08): `WARNING: CPU: 1 PID: 10001 at
  drivers/gpu/drm/vc4/vc4_hvs.c:1064 __vc4_hvs_stop_channel+0x158/0x180 [vc4]`, call trace through
  `vc4_crtc_atomic_disable` / `vc4_crtc_disable` / `vc4_atomic_commit_tail` from an ioctl. It did not repeat in the
  three later master A5 rows or in any lease run, and the row's harness VERDICT was PASS (`1920x1080@60 restored`).
  observed 2026-12-27 (time inferred from the dmesg timestamp and the board's uptime).
- Serial console: attached for the whole session (115200 8N1); it received 0 bytes (no kernel message reached the
  console; `kernel.printk` is `3 4 1 3`, so a level-4 warning is not printed there). Used for observation only; nothing
  was typed into it. observed 2026-12-27.
- Picture: not measured (KVM away). No claim is made about what `HDMI-A-1` showed.

## Failures

- Master set: every row of (a)-(d) and both FILL rows FAILed with `not composed`; the harness runs themselves
  printed `VERDICT ... PASS` (the layers fit the planes, so nothing is pre-composed over `--source master` on this
  CRTC). No other runner failure note besides the matching `trace: compose=0` notes.
- Lease set: none. The only non-zero harness exit was the intended SIGKILL of A3 (`exit=137`).
- The OUT directories were read on the board and the FILL traces copied to the task machine; nothing of them is
  committed, and the board's scratch directory was removed.

## Not done

- The picture: not measured (KVM away).
- `DSI-1`: not run (the harness's output 0 is `HDMI-A-1`, which was connected).
- A6 with `--loss master` on the lease: not possible (harness refusal); A6 ran with `--loss disable`.
- A frame with two compositions: no current row has two engine-writable layers.
- A one-plane lease option in the runner itself: not added (no code changes in this item); the wrapper stands in.
- `ce_fill_buffer` (C entry point): not exercised; these runs drive the Rust engine only.
- Fill and blend times, CPU frequency during the runs, pinning, repeat runs: not measured.
