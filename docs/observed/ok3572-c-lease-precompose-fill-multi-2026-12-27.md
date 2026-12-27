# OK3572-C (RK3572): pre-composition rows A1-A6, `--max-compositions 2` and the stopped-producer fill row through a one-plane kernel lease, 2026-12-27

**Scope.** Every composed frame on this page is a **non-milestone CPU blend**: the engine's CPU blender flattened
it into a framebuffer. That is **not hardware composition**: these are non-milestone CPU blends, not hardware composition.
The page claims none of M1, M2 or M3. It ticks no porting-checklist item and makes no backend decision.
Plan #497, item `board-ok3572-lease`.

This is the second run of the same rows on this board. The first run,
[ok3572-c-precompose-fill-multi-2026-12-26.md](ok3572-c-precompose-fill-multi-2026-12-26.md), used
`--source master`. Its HDMI CRTC gave each layer its own plane, so every row FAILed as `not composed`. That page
remains the record of the master-source failure. This run puts every harness call on a kernel lease of the
primary plane only (`--source kernel-lease --planes=`), as the direct runs (e1)/(e2) of that page did.
With one plane, the engine has to compose.

All runs on this page: observed 2026-12-27. The file name puts `lease` before `precompose-fill-multi` because
`scripts/check-precompose-observed-page.sh` requires names ending in `-precompose-fill-multi-YYYY-MM-DD.md`.

Tags: **observed (2026-12-27, ssh)** = printed on the board on this date and read over ssh;
**observed (2026-12-27, KVM)** = HDMI capture through the board's NanoKVM; **inferred** = drawn from tagged lines.
Host names, addresses, serial numbers, UART paths and credentials are left out.

## Setup

| Item | Value | Tag |
| --- | --- | --- |
| Source | `drm-harness` and `scripts/board-scenarios.sh` from integration commit `f555dd25` (main tip at item start; contains the runner fixes of items runner-fix and runner-followups) | observed (2026-12-27) |
| Build | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` on the task machine (musl target already installed): static aarch64 musl binary | observed (2026-12-27) |
| Board | Forlinx OK3572-C, factory Buildroot image, Linux 6.12.58, `/dev/dri/card0` | observed (2026-12-27, ssh) |
| Output | `HDMI-A-1` (connector 230, CRTC 94), 1920x1080@60 | observed (2026-12-27, ssh) |
| Lease | `lease route=kernel device=/dev/dri/card0 lessee=1 connector=230 connector_name=HDMI-A-1 crtc=94 primary=59 overlays=- objects=3` (A1 evidence line) | observed (2026-12-27, ssh) |
| Copied to `/tmp` | `drm-harness`, `board-scenarios.sh`, `linux-board-preflight.sh`, `display-guard.sh`, and the wrapper `drm-harness-lease` (below) | observed (2026-12-27, ssh) |
| Palette | `harness` (default) | observed (2026-12-27, ssh) |

### How the lease was forced: a board-side wrapper

`board-scenarios.sh` has no option for a one-plane lease. It calls the harness with `--source master` for A1-A3, A5,
A6 and FILL, and with `--source kernel-lease` for the second A1 run and A4. Code changes were out of scope for this
item, so the runner got a small shell wrapper as its HARNESS argument instead of `/tmp/drm-harness`. The wrapper
lives in the board's `/tmp` and is not in the repository. It rewrites every `--source master` and every
`--source kernel-lease` to `--source kernel-lease --planes=`, logs the result and `exec`s `/tmp/drm-harness`, so
the runner's signals still reach the harness:

```sh
#!/bin/sh
h=/tmp/drm-harness
n=$#; i=0; prev=
while [ "$i" -lt "$n" ]; do
	a=$1; shift; i=$((i + 1))
	if [ "$prev" = --source ] && { [ "$a" = master ] || [ "$a" = kernel-lease ]; }; then
		set -- "$@" kernel-lease --planes=
	else
		set -- "$@" "$a"
	fi
	prev=$a
done
echo "$*" >> /tmp/lease-wrapper.log
exec "$h" "$@"
```

The wrapper's log shows that every harness run of every row, FILL included, ran as `--source kernel-lease --planes=`.
`trace-check` calls passed through unchanged. The runner's notes still say `-- two-planes --source master` and
`-- precompose-fill --source master`, because the runner prints the argument it passed and cannot see the
rewrite. A1's "master" and "kernel-lease" legs therefore both ran on the lease. observed (2026-12-27, ssh).

A6 needs `--loss disable` (a documented runner option). The runner's default `--loss master` is refused by the
harness on a lease (see run (a) below). Runs (b)-(d) and the A6 rerun (a') pass `--loss disable`.

### Preflight and weston

Preflight ran with weston still running (`sh /tmp/linux-board-preflight.sh --harness /tmp/drm-harness`).
observed (2026-12-27, ssh):

```
preflight: cards=card0
preflight: connector.card0-DSI-1=connected modes=1
preflight: a5_second_mode.card0-DSI-1=no (modeset needs a second mode; not blocking)
preflight: connector.card0-HDMI-A-1=connected modes=20
preflight: connector.card0-Writeback-1=connected modes=2
preflight: connected_connectors=3
preflight: display_unit=init.d/S49weston
preflight: harness=ok scenarios=modeset,recovery
preflight: tmp_free_kb=1990900
preflight: VERDICT=ok
```

`/etc/init.d/S49weston stop` ran at 00:13 UTC. `/etc/init.d/S49weston start` ran at 00:27 UTC, after the last run.
`weston`, `weston-keyboard` and `weston-desktop-shell` were still running at 00:30 UTC. The files copied to the board's `/tmp` and the OUT directories were then removed.
observed (2026-12-27, ssh). The KVM showed weston's desktop at 00:32 UTC. observed (2026-12-27, KVM).

## Commands

All runs were on the board, from `/tmp`, each writing to its own OUT directory:

| Run | Command |
| --- | --- |
| (a) | `sh board-scenarios.sh --out /tmp/out-a --precompose /tmp/drm-harness-lease` |
| (a') | `sh board-scenarios.sh --out /tmp/out-a6 --rows A6 --loss disable --precompose /tmp/drm-harness-lease` |
| (b) | `sh board-scenarios.sh --out /tmp/out-b --precompose --max-compositions 2 --loss disable /tmp/drm-harness-lease` |
| (c) | `sh board-scenarios.sh --out /tmp/out-c --precompose --precompose-fill --fill-frames 120 --trace --loss disable /tmp/drm-harness-lease` |
| (d) | `sh board-scenarios.sh --out /tmp/out-d --precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace --loss disable /tmp/drm-harness-lease` |

## Verdict lines as printed

These are the runner's row lines, verbatim. observed (2026-12-27, ssh).

### (a) `--precompose` (runner exit 1)

```
A1 startup PASS host_start=2026-12-27T00:13:15Z host_end=2026-12-27T00:13:22Z host_seconds=7
A2 steady-state PASS host_start=2026-12-27T00:13:22Z host_end=2026-12-27T00:14:52Z host_seconds=90
board-scenarios.sh: line 704:  2371 Killed                  "$harness" $common --source master --seconds 600 $(pcarg) $ta two-planes > "$log" 2>&1
A3 stop-restart PASS host_start=2026-12-27T00:14:52Z host_end=2026-12-27T00:15:11Z host_seconds=19
A4 lease-loss PASS host_start=2026-12-27T00:15:11Z host_end=2026-12-27T00:15:23Z host_seconds=12
A5 modeset PASS host_start=2026-12-27T00:15:23Z host_end=2026-12-27T00:15:26Z host_seconds=3
A6 display-recovery FAIL host_start=2026-12-27T00:15:26Z host_end=2026-12-27T00:15:26Z host_seconds=0
```

A6 FAILs because the harness refuses its default loss on a lease. The harness VERDICT in `OUT/A6/result.txt` is:
`VERDICT recovery FAIL recovery --loss master needs --source master: the engine's descriptor must be the DRM master that is lost; precompose: no composition, the frames fit the planes`.
This is a limit of the lease route, not a pre-composition failure. inferred.

### (a') A6 only, `--precompose --loss disable` (runner exit 0)

```
A1 startup NOT-RUN host_start=2026-12-27T00:15:35Z host_end=2026-12-27T00:15:35Z host_seconds=0
A2 steady-state NOT-RUN host_start=2026-12-27T00:15:35Z host_end=2026-12-27T00:15:35Z host_seconds=0
A3 stop-restart NOT-RUN host_start=2026-12-27T00:15:35Z host_end=2026-12-27T00:15:35Z host_seconds=0
A4 lease-loss NOT-RUN host_start=2026-12-27T00:15:35Z host_end=2026-12-27T00:15:35Z host_seconds=0
A5 modeset NOT-RUN host_start=2026-12-27T00:15:35Z host_end=2026-12-27T00:15:35Z host_seconds=0
A6 display-recovery PASS host_start=2026-12-27T00:15:35Z host_end=2026-12-27T00:15:41Z host_seconds=6
```

### (b) `--precompose --max-compositions 2 --loss disable` (runner exit 0)

```
A1 startup PASS host_start=2026-12-27T00:15:47Z host_end=2026-12-27T00:15:53Z host_seconds=6
A2 steady-state PASS host_start=2026-12-27T00:15:53Z host_end=2026-12-27T00:17:23Z host_seconds=90
board-scenarios.sh: line 704:  3149 Killed                  "$harness" $common --source master --seconds 600 $(pcarg) $ta two-planes > "$log" 2>&1
A3 stop-restart PASS host_start=2026-12-27T00:17:23Z host_end=2026-12-27T00:17:43Z host_seconds=20
A4 lease-loss PASS host_start=2026-12-27T00:17:43Z host_end=2026-12-27T00:17:55Z host_seconds=12
A5 modeset PASS host_start=2026-12-27T00:17:55Z host_end=2026-12-27T00:17:58Z host_seconds=3
A6 display-recovery PASS host_start=2026-12-27T00:17:58Z host_end=2026-12-27T00:18:04Z host_seconds=6
```

### (c) `--precompose --precompose-fill --fill-frames 120 --trace --loss disable` (runner exit 0)

```
A1 startup PASS host_start=2026-12-27T00:18:08Z host_end=2026-12-27T00:18:15Z host_seconds=7
A2 steady-state PASS host_start=2026-12-27T00:18:15Z host_end=2026-12-27T00:19:45Z host_seconds=90
board-scenarios.sh: line 704:  3913 Killed                  "$harness" $common --source master --seconds 600 $(pcarg) $ta two-planes > "$log" 2>&1
A3 stop-restart PASS host_start=2026-12-27T00:19:45Z host_end=2026-12-27T00:20:05Z host_seconds=20
A4 lease-loss PASS host_start=2026-12-27T00:20:05Z host_end=2026-12-27T00:20:17Z host_seconds=12
A5 modeset PASS host_start=2026-12-27T00:20:17Z host_end=2026-12-27T00:20:19Z host_seconds=2
A6 display-recovery PASS host_start=2026-12-27T00:20:19Z host_end=2026-12-27T00:20:26Z host_seconds=7
FILL precompose-fill PASS host_start=2026-12-27T00:20:26Z host_end=2026-12-27T00:21:39Z host_seconds=73
```

### (d) `--precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace --loss disable` (runner exit 0)

```
A1 startup PASS host_start=2026-12-27T00:22:53Z host_end=2026-12-27T00:22:59Z host_seconds=6
A2 steady-state PASS host_start=2026-12-27T00:22:59Z host_end=2026-12-27T00:24:30Z host_seconds=91
board-scenarios.sh: line 704:  7756 Killed                  "$harness" $common --source master --seconds 600 $(pcarg) $ta two-planes > "$log" 2>&1
A3 stop-restart PASS host_start=2026-12-27T00:24:30Z host_end=2026-12-27T00:24:49Z host_seconds=19
A4 lease-loss PASS host_start=2026-12-27T00:24:49Z host_end=2026-12-27T00:25:01Z host_seconds=12
A5 modeset PASS host_start=2026-12-27T00:25:01Z host_end=2026-12-27T00:25:04Z host_seconds=3
A6 display-recovery PASS host_start=2026-12-27T00:25:04Z host_end=2026-12-27T00:25:11Z host_seconds=7
FILL precompose-fill PASS host_start=2026-12-27T00:25:11Z host_end=2026-12-27T00:26:24Z host_seconds=73
```

Every `Killed` line comes from the intended SIGKILL leg of A3 (`KILL: exit=137 after commits=1`). The `--source
master` in it is the runner's own text. The wrapper rewrote it.

## Harness VERDICT lines per row

These are copied from `OUT/<row>/result.txt`. Run (a) A1-A5 and run (c) A1-A6 printed the same VERDICT text, apart
from the `after N ms` and buffer number in A6. observed (2026-12-27, ssh).

| Row | Harness VERDICT (run (c)) |
| --- | --- |
| A1 | `VERDICT two-planes PASS 2 buffers on planes 59 (bottom,top); composed 1 (layer 1 into layer 0, 518400 pixels)` (both legs) |
| A2 | `VERDICT rotate PASS 600 frames, 3 buffers per plane, 1199 releases in order, 0 dropped, 4784 missed vblanks; composed 600 (layer 1 into layer 0, 311040000 pixels)` |
| A3 | `VERDICT two-planes PASS 2 buffers on planes 59 (bottom,top); stopped by SIGTERM or SIGINT during the hold, buffers released; composed 1 (layer 1 into layer 0, 518400 pixels)` (TERM run), and A1's VERDICT on both restarts |
| A4 | `VERDICT revoke PASS 60 frames on planes 59, then revoked: DeviceLost once, buffers 3 released; composed 60 (layer 1 into layer 0, 31104000 pixels)` |
| A5 | `VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 7 commits latched before, 7 after the switch; 1920x1080@60 restored; composed 14 (layer 1 into layer 0, 7257600 pixels)` |
| A6 | `VERDICT recovery PASS disable loss reported as error:commit:Backend(Rejected) after 142 ms; no buffer held beyond the last latched frame (5); a new run latched 20 commits; composed 41 (layer 1 into layer 0, 21254400 pixels)` |
| FILL | `VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (248832000 pixels); composed 120 frames (120 compositions); composed 121 (layer 1 into layer 0, 62726400 pixels)` |

Runs (b) and (d) printed the same VERDICT lines with the max-compositions note added. For example, in A2 of (b):
`VERDICT rotate PASS 600 frames, 3 buffers per plane, 1199 releases in order, 0 dropped, 4784 missed vblanks; composed 600 (layer 1 into layer 0, 311040000 pixels); max-compositions 2: 1 composition in 600 frames, 2 in 0 frames`.
The A5 row now checks for this note (runner-followups), and every row had it. The evidence lines in run (d) were:
`precompose: max-compositions=2 one=1 two=0` (5 runs: A1 ×2, A3 TERM and both restarts),
`one=600 two=0` (A2), `one=60 two=0` (A4), `one=14 two=0` (A5) and `one=41 two=0` (A6). Run (b) matched, with A6 at
`one=40`. `two=0` is the expected result here: rows A1-A6 and FILL have one engine-writable layer, so a frame gets at most one
composition. inferred.

A2 composed every frame (`composed=600 blend_releases=600`). It lasted about 90 s instead of 10 s and reports 4784 missed
vblanks: each composed commit blends the 960x540 overlay on the CPU inside the commit (about 140 ms per blend on the
earlier page). The row does not judge missed vblanks. inferred.

## FILL row (runs (c) and (d))

`OUT/FILL/result.txt` of run (c), observed (2026-12-27, ssh):

```
SCENARIO precompose-fill PASS
host_start=2026-12-27T00:20:26Z
host_end=2026-12-27T00:21:39Z
host_seconds=73
-- precompose-fill --source master
exit=0
VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (248832000 pixels); composed 120 frames (120 compositions); composed 121 (layer 1 into layer 0, 62726400 pixels)
precompose: composed=121
fill: frames=120 fills=120 composed=120 compositions=120
commits=121 latched=121
trace: compose=121 lines=967
trace: fill=120
```

`OUT/FILL/result.txt` of run (d), observed (2026-12-27, ssh):

```
SCENARIO precompose-fill PASS
host_start=2026-12-27T00:25:11Z
host_end=2026-12-27T00:26:24Z
host_seconds=73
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

Neither run printed a `FILL: no start record` note, so the runner-fix start wait held. `trace: fill=120` equals
`fills=120`, so the runner-followups check passed.

## Trace

`drm-harness trace-check` printed the same output for both FILL traces (c) and (d). observed (2026-12-27, ssh):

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

The two traces were copied to the task machine and checked there, observed (2026-12-27):

- Order: an awk pass checked each commit after the first. In both traces, every one of the 120 is preceded, since
  the previous commit, by an `ev=fill` and then an `ev=compose`, in that order (0 exceptions).
- Fill lines: all 120 are `result=ok pixels=2073600`.
- `scripts/trace-events.sh` on (c): `validate=121 commit=121 latched=121 released=241 dropped=0 other=363`,
  `SEEN validate,commit,latched,released`, `MISSING dropped`, exit 0.

Excerpt of (c), one frame (Fill, Compose, Commit):

```
CETRACE v=1 ev=fill seq=7 t=15848681600821 at=179 spare=3 bg=2 result=ok pixels=2073600 blend_dur=0
CETRACE v=1 ev=check seq=8 t=15848682806327 at=612 out=94 n=1 assign=0:59:0:0:0,0,1920,1080:0,0,1920,1080 result=ok
CETRACE v=1 ev=validate seq=9 t=15848682824452 at=612 out=94 layers=2 n=1 assign=0:59:0:0:0,0,1920,1080:0,0,1920,1080 result=ok
CETRACE v=1 ev=released seq=10 t=15848826575655 at=612 buf=5 sub=-
CETRACE v=1 ev=compose seq=11 t=15848826731490 at=612 out=94 sub=2 dst=0 blended=1 pixels=518400 blend_dur=0
CETRACE v=1 ev=commit seq=12 t=15848826743948 at=612 out=94 result=ok sub=2
CETRACE v=1 ev=latched seq=13 t=15848832943063 at=762 out=94 sub=2
```

`n=1` with one plane (59) assigned: both layers went to the primary plane through the blend. Each composed commit is a CPU-flattened
framebuffer, not hardware composition.

## What the KVM picture showed

observed (2026-12-27, KVM). Screenshots through the NanoKVM on HDMI-A-1:

- 00:13 UTC, before the runs: weston's grey patterned desktop.
- 00:19 UTC (A2 of run (c) running on the board): still weston's grey desktop, because the capture lagged.
- 00:20:4x UTC: blue full screen with a thin white edge and a centred red rectangle with a yellow edge (the A1/A3
  two-layer picture, here as one flattened framebuffer).
- 00:21:2x UTC: blue full screen with a vertical white band on the left, and a red rectangle (no yellow edge) with
  its own white band (a rotate frame of A2).
- 00:22:4x UTC, after run (c) had ended at 00:21:39: green full screen with a white edge (the filled spare), the red
  rectangle with the yellow edge, and a vertical white band inside the rectangle near its left edge (the FILL picture).
- 00:29 UTC, after weston had been restarted at 00:27: still the FILL picture, with the band near the rectangle's
  right edge (run (d)'s FILL, lagged).
- 00:30:4x UTC: a black screen. 00:32 UTC: weston's grey patterned desktop again.

The pictures match the harness's scenes. The capture lagged the board by one to two minutes or more, as the earlier page
also saw, so the screenshots cannot be tied to rows by time. A flattened frame and a two-plane frame look the same on
screen. The `planes 59` VERDICTs, `composed N` and the trace show the difference. inferred.

## Failures

- Run (a) A6: `--loss master` refused on a lease (harness VERDICT quoted above). Rerun as (a') with `--loss disable`:
  PASS. Every other row of runs (a)-(d), and both FILL rows, PASSed.
- No harness run crashed. The only non-zero exit was A3's intended SIGKILL (`exit=137`).
- The logs are excerpted above. The OUT directories were removed from the board's `/tmp` after the run and are not
  committed.

## Not done

- A frame with two compositions: no current row has two engine-writable layers (`two=0` everywhere).
- A6 with `--loss master` on a lease: the harness does not support it, by design.
- A runner option for a one-plane lease: this run used a board-side wrapper. Adding the option would be a code
  change (left to the planner).
- `ce_fill_buffer` (C entry point): not exercised. These runs drive the Rust engine only.
- CPU frequency, pinning and repeat runs: not measured.
