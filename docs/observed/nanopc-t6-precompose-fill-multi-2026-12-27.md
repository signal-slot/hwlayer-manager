# NanoPC-T6 (RK3588, first board): pre-composition rows A1-A6, `--max-compositions 2` and the fill row, over `--source master` and through a kernel lease, 2026-12-27

**Scope.** This is a **non-milestone CPU blend** run. Every composed frame on this page was flattened by the
engine's CPU blender into a dumb-buffer framebuffer. These are non-milestone CPU blends, not hardware composition. The page
claims **none of M1, M2 or M3**, ticks no porting-checklist item and makes no backend decision. Plan #498, item
`board-nanopc-t6`. It is the RK3588 evidence the second board could not give
([`nanopc-t6-2-precompose-fill-multi-2026-12-26.md`](nanopc-t6-2-precompose-fill-multi-2026-12-26.md): no connected
output). The four runs (a)-(d) are the ones on that page.

Tags: **observed 2026-12-27** (ssh) = printed on the board this date by the commands below, read over ssh;
**observed 2026-12-27 (KVM)** = seen in the HDMI capture of the board's KVM; **inferred** = drawn from tagged lines;
**not measured**. Host names, addresses, serial numbers, UART paths and credentials are left out.

Summary (observed 2026-12-27):

- Over `--source master` (runs (a)-(d) as on the nanopc-t6-2 page) every A row and FILL **FAILed** with
  `not composed`. The harness's own VERDICT was PASS each time, but VOP2 has enough planes: the frames fit the planes,
  so nothing was blended.
- Over a one-plane kernel lease (the rpi4 wrapper, primary plane only) every row **FAILed** at validate with
  `NoPlane { layer: 1, reasons: IN_USE }`. The primary plane is a Cluster plane, and in the engine's listing it holds
  only AFBC formats, so it cannot take the harness's linear dumb buffers.
- Over a kernel lease of the primary plane plus **one Esmart plane (57)**, through the same wrapper with `--planes=57`,
  every row of (a)-(d) and both FILL runs **PASSed**, composed (runner exit 0 four times).

## Setup

| Item | Value | Tag |
| --- | --- | --- |
| Source | workspace at main `538d475a` (holds the runner opt-ins `--precompose`, `--max-compositions`, `--precompose-fill`, `--fill-frames` and the runner-fix/runner-followups commits); no code changed | observed 2026-12-27 |
| Build | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` on the task machine (`toolchain: rustup, target: aarch64-unknown-linux-musl`, rustc 1.100.1): static aarch64 musl `drm-harness`, 2560888 bytes, sha256 `b858c2caf77b63d8a3a90b05acae3b818049570293454625565f025dfeaac0de` on the host and on the board (the same bytes as the rpi4 2026-12-27 page's binary) | observed 2026-12-27 |
| Board | FriendlyElec NanoPC-T6 (RK3588), Armbian 26.8.10 trixie, kernel `6.18.55-current-rockchip64`; not rebooted, no module loaded or unloaded | observed 2026-12-27 |
| Device | `/dev/dri/card0` (`rockchip-drm`), passed as `--device /dev/dri/card0`; `card1` (`panthor`, render only) not used | observed 2026-12-27 |
| Output | `HDMI-A-1` connected (connector 84, CRTC 81), 1920x1080@60, 19 modes; `HDMI-A-2` disconnected | observed 2026-12-27 |
| Planes reaching CRTC 81 | 33 (primary), 45, 51: Cluster, every format pair the harness lists is AFBC (32 pairs kept, none linear); 57, 63, 69, 75: Esmart, 21 linear formats | observed 2026-12-27 (harness `plane` records) |
| Display before and after | fbcon on tty1 (KMS state: plane 33 `fb` allocated by `[fbcon]`), no display unit (`display_unit=none`, `display-manager` inactive), no compositor and no `drm-harness` process | observed 2026-12-27 |
| Copied to a scratch directory under the board's `/tmp` | `drm-harness`, `board-scenarios.sh`, `linux-board-preflight.sh`, `display-guard.sh`, the two lease wrappers (below) and small run scripts; all removed after the runs | observed 2026-12-27 |

Preflight (`sh linux-board-preflight.sh --harness <scratch>/drm-harness --guard <scratch>/display-guard.sh`, exit 0),
observed 2026-12-27:

```
preflight: cards=card0,card1
preflight: connector.card0-HDMI-A-1=connected modes=19
preflight: connector.card0-HDMI-A-2=disconnected modes=0
preflight: connected_connectors=1
preflight: display_unit=none
preflight: harness=ok scenarios=modeset,recovery
preflight: tmp_free_kb=3847036
preflight: VERDICT=ok
```

`display-guard.sh detect` printed nothing (exit 0): nothing was stopped, so nothing had to be restored. observed 2026-12-27.

## Commands

On the board, from the scratch directory, `BOARD_SCENARIOS_START_WAIT=60` in the environment. `H` = the harness's
path, `W` = a wrapper's path:

| Run | Command |
| --- | --- |
| (a) | `sh board-scenarios.sh --out OUT --device /dev/dri/card0 [--loss disable] --precompose H\|W` |
| (b) | `sh board-scenarios.sh --out OUT --device /dev/dri/card0 [--loss disable] --precompose --max-compositions 2 H\|W` |
| (c) | `sh board-scenarios.sh --out OUT --device /dev/dri/card0 [--loss disable] --precompose --precompose-fill --fill-frames 120 --trace H\|W` |
| (d) | `sh board-scenarios.sh --out OUT --device /dev/dri/card0 [--loss disable] --precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace H\|W` |

Three sets, one after the other (observed 2026-12-27):

1. **master**: HARNESS = `H`, no `--loss` (the harness's default, master). 03:11:24-03:16:59 UTC.
2. **lease, primary only**: HARNESS = `lease1.sh`, `--loss disable`. 03:17:08-03:17:15 UTC.
3. **lease, primary + plane 57**: HARNESS = `lease57.sh`, `--loss disable`. 03:18:16-03:30:13 UTC.

### The kernel-lease wrappers

`board-scenarios.sh` has no option for a lease of chosen planes, and no code was changed. As on
[`rpi4-lease-precompose-fill-multi-2026-12-27.md`](rpi4-lease-precompose-fill-multi-2026-12-27.md), the runner was given a
scratch wrapper as its HARNESS. It rewrites every `--source X` into `--source kernel-lease --planes=<list>` and `exec`s
`drm-harness` with the other arguments unchanged. `lease1.sh` is the rpi4 wrapper verbatim (`--planes=`, an empty
overlay list: CRTC, connector and primary plane only). `lease57.sh` differs only in `--planes=57`:

```sh
#!/bin/sh
h="$(dirname "$0")/drm-harness"
n=$#; i=0; skip=0
while [ "$i" -lt "$n" ]; do
	a=$1; shift; i=$((i+1))
	if [ "$skip" = 1 ]; then skip=0; continue; fi
	case $a in
	--source) skip=1; set -- "$@" --source kernel-lease --planes=57 ;;
	--source=*) set -- "$@" --source kernel-lease --planes=57 ;;
	*) set -- "$@" "$a" ;;
	esac
done
exec "$h" "$@"
```

The runner's labels `-- two-planes --source master` and `-- precompose-fill --source master` in `result.txt` name
the arguments the runner passed, not the source used: every lease log has the `lease` record below. A6 ran with
`--loss disable`, because the harness refuses `recovery --loss master` on a lease (as on the rpi4 page). observed 2026-12-27.

Lease records (observed 2026-12-27):

```
lease1.sh:  lease route=kernel device=/dev/dri/card0 lessee=1 connector=84 connector_name=HDMI-A-1 crtc=81 primary=33 overlays=- objects=3
lease57.sh: lease route=kernel device=/dev/dri/card0 lessee=1 connector=84 connector_name=HDMI-A-1 crtc=81 primary=33 overlays=57 objects=4
            lease_check leased_planes=33,57 engine_planes=33,57 not_leased=- leased_not_seen=- outputs=1
```

Why plane 57: with the primary plane only, layer 0 (the full-screen linear dumb buffer *D*) takes no plane the engine
believes can scan it out, and the frame fails before a composition is planned. In the engine's listing plane 33 has
only AFBC format pairs (observed 2026-12-27, `plane id=33` record: 32 pairs, all AFBC modifiers), the cut that
[`crates/composition-drm/src/profile/rk3588.rs`](../../crates/composition-drm/src/profile/rk3588.rs) describes
(Cluster: 126 AFBC pairs, no linear, first 32 kept). With Esmart plane 57 added, layer 0 goes to plane 57 and layer 1
has no second linear plane, so it is blended into layer 0: one usable plane for linear buffers (inferred). The KMS
state read after the runs shows fbcon's own framebuffer on plane 33 as linear XR24 (`modifier=0x0`, observed
2026-12-27). So the kernel scans out a linear buffer on that plane, and the primary-only failure comes from the
engine's view of the plane's formats, not from the kernel (inferred). Nothing about that was changed here.

## Verdict lines as printed

### Set 1: `--source master` (runs (a)-(d) exactly as on the nanopc-t6-2 page, plus `--device`)

Runner exit status 1 in all four runs. observed 2026-12-27.

```
(a) A1 startup FAIL host_start=2026-12-27T03:11:24Z host_end=2026-12-27T03:11:31Z host_seconds=7
(a) A2 steady-state FAIL host_start=2026-12-27T03:11:31Z host_end=2026-12-27T03:11:41Z host_seconds=10
(a) A3 stop-restart FAIL host_start=2026-12-27T03:11:41Z host_end=2026-12-27T03:12:00Z host_seconds=19
(a) A4 lease-loss FAIL host_start=2026-12-27T03:12:00Z host_end=2026-12-27T03:12:04Z host_seconds=4
(a) A5 modeset FAIL host_start=2026-12-27T03:12:04Z host_end=2026-12-27T03:12:07Z host_seconds=3
(a) A6 display-recovery FAIL host_start=2026-12-27T03:12:07Z host_end=2026-12-27T03:12:13Z host_seconds=6
(b) A1-A6: FAIL, 03:12:13-03:13:02
(c) A1-A6: FAIL, 03:13:02-03:13:51
(c) FILL precompose-fill FAIL host_start=2026-12-27T03:13:51Z host_end=2026-12-27T03:15:01Z host_seconds=70
(d) A1-A6: FAIL, 03:15:01-03:15:50
(d) FILL precompose-fill FAIL host_start=2026-12-27T03:15:50Z host_end=2026-12-27T03:16:59Z host_seconds=69
```

Harness `VERDICT` lines of run (a) (the same in (c), which adds the trace lines):

```
A1  VERDICT two-planes PASS 2 buffers on planes 57,63 (bottom,top); precompose: no composition, the frames fit the planes   (master and kernel-lease runs)
A2  VERDICT rotate PASS 600 frames, 3 buffers per plane, 1198 releases in order, 0 dropped, 8 missed vblanks; precompose: no composition, the frames fit the planes
A3  VERDICT two-planes PASS 2 buffers on planes 57,63 (bottom,top); stopped by SIGTERM or SIGINT during the hold, buffers released; precompose: no composition, the frames fit the planes
A4  VERDICT revoke PASS 60 frames on planes 57,63, then revoked: DeviceLost once, buffers 3,6 released; precompose: no composition, the frames fit the planes
A5  VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 61 commits latched before, 51 after the switch; 1920x1080@60 restored; precompose: no composition, the frames fit the planes
A6  VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; no buffer held beyond the last latched frame (5,6); a new run latched 181 commits; precompose: no composition, the frames fit the planes
    precompose: composed=none                                   (every row)
    failed: <scenario>: not composed (no `composed N` with N >= 1 in the VERDICT line)
```

FILL over master, run (c) and run (d):

```
(c) VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (248832000 pixels); composed 0 frames (0 compositions); precompose: no composition, the frames fit the planes
    precompose: composed=0
    fill: frames=120 fills=120 composed=0 compositions=0
    commits=121 latched=121
    trace: compose=0 lines=845
    trace: fill=120
    failed: precompose-fill: not composed (no `composed N` with N >= 1 in the VERDICT line)
(d) VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (248832000 pixels); composed 0 frames (0 compositions); precompose: no composition, the frames fit the planes; max-compositions 2: no frame composed
    precompose: max-compositions=2 one=0 two=0
```

Runs (b) and (d): every row's VERDICT ends `; max-compositions 2: no frame composed`, with the runner's note
`precompose: max-compositions=2 one=0 two=0`. In (c) and (d) the A rows also carry
`failed: trace: compose=0 but the harness's records say no composed record`. observed 2026-12-27.

So over master the fill itself ran (120 fills, `trace: fill=120`) but nothing was composed: the overlay had its own
plane. The runner's §6.5 rule (`composed N` with N >= 1) fails each row, as on the Pi 4 over master. observed 2026-12-27.

### Set 2: one-plane kernel lease, primary plane only (`lease1.sh`)

Runner exit status 1 in all four runs, every row and both FILL runs FAIL in 0-1 s, 03:17:08-03:17:15 UTC.
Harness `VERDICT` lines (run (a); (c) FILL; (d) FILL), observed 2026-12-27:

```
A1, A3  VERDICT two-planes FAIL validate: Plan(NoPlane { layer: 1, reasons: IN_USE }); precompose: no composition, the frames fit the planes
A2      VERDICT rotate FAIL frame 0: validate: Plan(NoPlane { layer: 1, reasons: IN_USE }); 0 of 600 frames presented; precompose: no composition, the frames fit the planes
A4      VERDICT revoke FAIL validate: Plan(NoPlane { layer: 1, reasons: IN_USE }); precompose: no composition, the frames fit the planes
A5      VERDICT modeset FAIL modeset-before: frame 0: validate: Plan(NoPlane { layer: 1, reasons: IN_USE }); precompose: no composition, the frames fit the planes
A6      VERDICT recovery FAIL recovery-before: frame 0: validate: Plan(NoPlane { layer: 1, reasons: IN_USE }); precompose: no composition, the frames fit the planes
FILL    VERDICT precompose-fill FAIL validate: Plan(NoPlane { layer: 1, reasons: IN_USE }); precompose: no composition, the frames fit the planes   (c)
FILL    VERDICT precompose-fill FAIL validate: Plan(NoPlane { layer: 1, reasons: IN_USE }); precompose: no composition, the frames fit the planes; max-compositions 2: no frame composed   (d)
```

### Set 3: kernel lease of the primary plane and Esmart plane 57 (`lease57.sh`)

Every runner exit status was 0 (no FAIL, no BLOCKED). observed 2026-12-27.

#### (a) `--precompose`

```
A1 startup PASS host_start=2026-12-27T03:18:16Z host_end=2026-12-27T03:18:23Z host_seconds=7
A2 steady-state PASS host_start=2026-12-27T03:18:23Z host_end=2026-12-27T03:19:53Z host_seconds=90
A3 stop-restart PASS host_start=2026-12-27T03:19:53Z host_end=2026-12-27T03:20:12Z host_seconds=19
A4 lease-loss PASS host_start=2026-12-27T03:20:12Z host_end=2026-12-27T03:20:23Z host_seconds=11
A5 modeset PASS host_start=2026-12-27T03:20:23Z host_end=2026-12-27T03:20:26Z host_seconds=3
A6 display-recovery PASS host_start=2026-12-27T03:20:26Z host_end=2026-12-27T03:20:32Z host_seconds=6
exit(a)=0
```

#### (b) `--precompose --max-compositions 2`

```
A1 startup PASS host_start=2026-12-27T03:20:32Z host_end=2026-12-27T03:20:39Z host_seconds=7
A2 steady-state PASS host_start=2026-12-27T03:20:39Z host_end=2026-12-27T03:22:10Z host_seconds=91
A3 stop-restart PASS host_start=2026-12-27T03:22:10Z host_end=2026-12-27T03:22:29Z host_seconds=19
A4 lease-loss PASS host_start=2026-12-27T03:22:29Z host_end=2026-12-27T03:22:40Z host_seconds=11
A5 modeset PASS host_start=2026-12-27T03:22:40Z host_end=2026-12-27T03:22:43Z host_seconds=3
A6 display-recovery PASS host_start=2026-12-27T03:22:43Z host_end=2026-12-27T03:22:49Z host_seconds=6
exit(b)=0
```

#### (c) `--precompose --precompose-fill --fill-frames 120 --trace`

```
A1 startup PASS host_start=2026-12-27T03:22:49Z host_end=2026-12-27T03:22:56Z host_seconds=7
A2 steady-state PASS host_start=2026-12-27T03:22:56Z host_end=2026-12-27T03:24:26Z host_seconds=90
A3 stop-restart PASS host_start=2026-12-27T03:24:26Z host_end=2026-12-27T03:24:46Z host_seconds=20
A4 lease-loss PASS host_start=2026-12-27T03:24:46Z host_end=2026-12-27T03:24:57Z host_seconds=11
A5 modeset PASS host_start=2026-12-27T03:24:57Z host_end=2026-12-27T03:24:59Z host_seconds=2
A6 display-recovery PASS host_start=2026-12-27T03:24:59Z host_end=2026-12-27T03:25:06Z host_seconds=7
FILL precompose-fill PASS host_start=2026-12-27T03:25:06Z host_end=2026-12-27T03:26:30Z host_seconds=84
exit(c)=0
```

#### (d) `--precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace`

```
A1 startup PASS host_start=2026-12-27T03:26:30Z host_end=2026-12-27T03:26:37Z host_seconds=7
A2 steady-state PASS host_start=2026-12-27T03:26:37Z host_end=2026-12-27T03:28:08Z host_seconds=91
A3 stop-restart PASS host_start=2026-12-27T03:28:08Z host_end=2026-12-27T03:28:28Z host_seconds=20
A4 lease-loss PASS host_start=2026-12-27T03:28:28Z host_end=2026-12-27T03:28:39Z host_seconds=11
A5 modeset PASS host_start=2026-12-27T03:28:39Z host_end=2026-12-27T03:28:42Z host_seconds=3
A6 display-recovery PASS host_start=2026-12-27T03:28:42Z host_end=2026-12-27T03:28:48Z host_seconds=6
FILL precompose-fill PASS host_start=2026-12-27T03:28:48Z host_end=2026-12-27T03:30:13Z host_seconds=85
exit(d)=0
```

Rows as a list, for the page checker (from the blocks above, all observed 2026-12-27):

- A1 startup: VERDICT FAIL in (a)-(d) over master (not composed) and over the primary-only lease (NoPlane IN_USE); VERDICT PASS in (a)-(d) over the 33+57 lease, composed 1 in both runs.
- A2 steady-state: VERDICT FAIL in (a)-(d) over master and the primary-only lease; VERDICT PASS in (a)-(d) over the 33+57 lease, composed 600 of 600 presented.
- A3 stop-restart: VERDICT FAIL in (a)-(d) over master and the primary-only lease; VERDICT PASS in (a)-(d) over the 33+57 lease, composed 1 in the TERM run and both restarts.
- A4 lease-loss: VERDICT FAIL in (a)-(d) over master and the primary-only lease; VERDICT PASS in (a)-(d) over the 33+57 lease, composed 60, DeviceLost once.
- A5 modeset: VERDICT FAIL in (a)-(d) over master and the primary-only lease; VERDICT PASS in (a)-(d) over the 33+57 lease, 1920x1080@60 -> @50 and back, composed 21 or 22.
- A6 display-recovery: VERDICT FAIL in (a)-(d) over master (`--loss master`) and the primary-only lease; VERDICT PASS in (a)-(d) over the 33+57 lease (`--loss disable`), composed 50-52.
- fill (stopped-producer, row FILL): VERDICT FAIL in (c) and (d) over master (composed 0) and the primary-only lease; VERDICT PASS in (c) and (d) over the 33+57 lease, 120 fills, 120 composed frames; (a) and (b) not run (no `--precompose-fill`).

## Harness VERDICT lines and runner evidence (set 3)

`OUT/*/result.txt` of run (c), harness `VERDICT` lines and the evidence lines, observed 2026-12-27:

```
A1  VERDICT two-planes PASS 2 buffers on planes 57 (bottom,top); composed 1 (layer 1 into layer 0, 518400 pixels)   (both runs)
    precompose: composed=1  trace: commit=1 latched=1 released=1 dropped=0 device_lost=0 lines=7  trace: compose=1
A2  VERDICT rotate PASS 600 frames, 3 buffers per plane, 1199 releases in order, 0 dropped, 4777 missed vblanks; composed 600 (layer 1 into layer 0, 311040000 pixels)
    precompose: composed=600
    trace: commit=600 latched=600 released=1199 dropped=0 device_lost=0 lines=4200
    trace: compose=600
A3  VERDICT two-planes PASS 2 buffers on planes 57 (bottom,top); stopped by SIGTERM or SIGINT during the hold, buffers released; composed 1 (layer 1 into layer 0, 518400 pixels)
    TERM: exit=0 after commits=1; KILL: exit=137 after commits=1; both restarts VERDICT two-planes PASS ... composed 1
A4  VERDICT revoke PASS 60 frames on planes 57, then revoked: DeviceLost once, buffers 3 released; composed 60 (layer 1 into layer 0, 31104000 pixels)
    trace: commit=60 latched=60 released=120 dropped=0 device_lost=1 lines=425
    trace: compose=60
    lease_revoked=1 first_attempt=Err(Backend(DeviceLost)) device_lost_events=1 still_busy=- outputs_after=0 planes_after=0
A5  VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 12 commits latched before, 9 after the switch; 1920x1080@60 restored; composed 21 (layer 1 into layer 0, 10886400 pixels)
    trace: commit=21 latched=21 released=40 dropped=0 device_lost=0 lines=146
    trace: compose=21
A6  VERDICT recovery PASS disable loss reported as error:commit:Backend(Rejected) after 130 ms; no buffer held beyond the last latched frame (5); a new run latched 20 commits; composed 51 (layer 1 into layer 0, 26438400 pixels)
    trace: commit=51 latched=51 released=101 dropped=0 device_lost=0 lines=360
    trace: compose=51
```

Run (a) printed the same lines without the trace evidence; its A2 said `4756 missed vblanks`, its A5 `12 commits latched
before, 10 after the switch; ... composed 22`, its A6 `a new run latched 21 commits; composed 52`. Runs (b) and (d)
printed the same `VERDICT` lines with the harness's max-compositions note appended, and the runner's evidence line.
Run (d), each row:

```
A1  VERDICT two-planes PASS 2 buffers on planes 57 (bottom,top); composed 1 (layer 1 into layer 0, 518400 pixels); max-compositions 2: 1 composition in 1 frames, 2 in 0 frames
    precompose: max-compositions=2 one=1 two=0
A2  VERDICT rotate PASS 600 frames, 3 buffers per plane, 1199 releases in order, 0 dropped, 4811 missed vblanks; composed 600 (layer 1 into layer 0, 311040000 pixels); max-compositions 2: 1 composition in 600 frames, 2 in 0 frames
    precompose: max-compositions=2 one=600 two=0
A3  VERDICT two-planes PASS 2 buffers on planes 57 (bottom,top); stopped by SIGTERM or SIGINT during the hold, buffers released; composed 1 (layer 1 into layer 0, 518400 pixels); max-compositions 2: 1 composition in 1 frames, 2 in 0 frames
    precompose: max-compositions=2 one=1 two=0
A4  VERDICT revoke PASS 60 frames on planes 57, then revoked: DeviceLost once, buffers 3 released; composed 60 (layer 1 into layer 0, 31104000 pixels); max-compositions 2: 1 composition in 60 frames, 2 in 0 frames
    precompose: max-compositions=2 one=60 two=0
A5  VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 12 commits latched before, 9 after the switch; 1920x1080@60 restored; composed 21 (layer 1 into layer 0, 10886400 pixels); max-compositions 2: 1 composition in 21 frames, 2 in 0 frames
    precompose: max-compositions=2 one=21 two=0
A6  VERDICT recovery PASS disable loss reported as error:commit:Backend(Rejected) after 130 ms; no buffer held beyond the last latched frame (5); a new run latched 22 commits; composed 51 (layer 1 into layer 0, 26438400 pixels); max-compositions 2: 1 composition in 51 frames, 2 in 0 frames
    precompose: max-compositions=2 one=51 two=0
```

Run (b) gave the same notes (`one=1`, `one=600`, `one=1`, `one=60`, `one=21`, `one=50`, each `two=0`). `2 in 0 frames`
everywhere: rows A1-A6 and FILL have one engine-writable layer, so no frame can get two compositions (inferred, as the
runner's usage text says). observed 2026-12-27.

The `missed vblanks` count of A2 (4756-4830 in 600 frames) follows from the blend inside each commit: the `compose`
records of run (c)'s A2 give `blend_us` min 80889, median 134722, max 220237 for the 960x540 overlay into the
1920x1080 buffer, so 600 frames took about 80 s of the row's 90 s (inferred). The runner judges drops
(`allow_drops=0`, 0 dropped), not missed vblanks. Blend times are one session's log values, not a benchmark
(no pinning, no repeat).

## FILL row (runs (c) and (d), set 3)

`OUT/FILL/result.txt` of run (c), observed 2026-12-27:

```
SCENARIO precompose-fill PASS
host_start=2026-12-27T03:25:06Z
host_end=2026-12-27T03:26:30Z
host_seconds=84
-- precompose-fill --source master
exit=0
VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (248832000 pixels); composed 120 frames (120 compositions); composed 121 (layer 1 into layer 0, 62726400 pixels)
precompose: composed=121
fill: frames=120 fills=120 composed=120 compositions=120
commits=121 latched=121
trace: compose=121 lines=967
trace: fill=120
```

`OUT/FILL/result.txt` of run (d), observed 2026-12-27:

```
SCENARIO precompose-fill PASS
host_start=2026-12-27T03:28:48Z
host_end=2026-12-27T03:30:13Z
host_seconds=85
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

`trace-check` of run (c)'s FILL trace: `TRACE lines 967`, `commit 121`, `commit_ok 121`, `compose 121`, `fill 120`,
`latched 121`, `released 241`, `dropped 0`, `device_lost 0`. No `FILL: no start record` note in either run
(`BOARD_SCENARIOS_START_WAIT=60`). The `-- precompose-fill --source master` label is the runner's; the log's `lease`
record shows the 33+57 lease. observed 2026-12-27.

Order check on the task machine (awk over the two FILL traces copied from the board): 121 commits each. Every commit
after the first (120) is preceded, since the previous commit, by an `ev=fill` and then an `ev=compose`, with 0
exceptions. Each trace has 120 `ev=fill ... result=ok` lines. The `fill` records of run (c) give `fill_us` min 389408,
median 555807, max 614489 for a 1920x1080 spare (2073600 pixels). A FILL run of 120 frames therefore took 84-85 s here
(inferred from the fill and blend times). observed 2026-12-27.

## Picture, console and kernel messages

- Picture (KVM, HDMI-A-1). Observed 2026-12-27 (KVM):
  - Before the runs: the fbcon text console (old kernel messages).
  - During set 3: the blue full screen with white edge and the red rectangle with yellow edge in the middle (A1's `expect`).
  - Later: green with white edge under the red rectangle with yellow edge, with a white band at different x positions
    from shot to shot (the FILL `expect`: "green with white edge (the filled spares) under the red rectangle, a white
    band sweeping across it").
  - One shot during set 3 showed blue with white bars over the background and the red rectangle (A2/A4's `expect`,
    "white bars sweep across the blue background and the red rectangle").
  - About 3 minutes after the last harness exited (03:30:13 UTC; shot at about 03:33 UTC), the fbcon text console was
    back, unchanged from before the runs.
  - Caveat: **the KVM stream lagged the board by a minute or more**. Shots taken after the last harness had exited, while
    the KMS state already showed fbcon's framebuffer on plane 33 and plane 57 off, still showed the moving FILL picture.
    So the shots cannot be tied to a given run or row (inferred). The lag itself was not measured. The KVM shows that these pictures appeared, in this
    order. It does not show which run (master, set 3) drew each one. A master frame and a composed frame of the same
    row look the same by design.
- Serial console: watched only (no input). It printed **nothing** during the session (0 bytes from the start of the
  lease to the end). observed 2026-12-27.
- `dmesg` over ssh: 1884 lines before and after the runs, **no new kernel messages**. observed 2026-12-27.

## Failures

- Set 1 (master): every row and both FILL runs FAIL with `not composed`. The harness PASSed each scenario, but VOP2 put
  layer 1 on its own plane (57,63), so the `--precompose` rule (§6.5) has nothing to judge. This is the expected
  outcome on an output with enough planes, not a defect (inferred).
- Set 2 (primary-only lease): every row and both FILL runs FAIL at validate, `NoPlane { layer: 1, reasons: IN_USE }`,
  for the plane-format reason above. The engine's planner reports the reason of the plane search, not why the
  composition step did not apply (inferred from the line; not traced further).
- Set 3: none. No harness run failed apart from the intended SIGKILL of A3 (`exit=137`).

The OUT directories were read on the board, and the logs and FILL traces copied to the task machine. Nothing of them
is committed.

## Clean-up

The scratch directory (binaries, scripts, wrappers, OUT directories) was removed from the board's `/tmp`. Other
entries already in `/tmp` were left as they were. No `drm-harness`, `board-scenarios.sh` or run-script process was
left. No unit was stopped or started, no module was loaded or unloaded, and the board was not rebooted. Afterwards
`HDMI-A-1` was connected and enabled, CRTC 81 active, plane 33 holding fbcon's framebuffer, and the KVM showed the
fbcon text console as before. observed 2026-12-27.

## Not done

- A frame with two compositions: no current row has two engine-writable layers.
- A strict one-plane lease that composes on this board: the primary plane alone fails (set 2). The composing lease
  holds the primary plane, which the engine cannot use for linear buffers, plus one Esmart plane.
- A lease-plane option in the runner itself: not added (no code changes in this item); the wrappers above stand in for it.
- A6 with `--loss master` on a lease: refused by the harness; set 3 ran A6 with `--loss disable`. A6 over master
  (`--loss master`) is in set 1.
- `ce_fill_buffer` (C entry point): not exercised; these runs drive the Rust engine only.
- A picture tied to a row (KVM lag), CPU frequency, pinning, repeat runs: not measured.
