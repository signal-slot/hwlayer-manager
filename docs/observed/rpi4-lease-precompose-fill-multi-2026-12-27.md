# Raspberry Pi 4 (vc4): pre-composition rows A1-A6, `--max-compositions 2` and the fill row through a one-plane kernel lease, 2026-12-27

**Scope.** This is a **non-milestone CPU blend** run: every composed frame on this page was flattened by the
engine's CPU blender into a framebuffer. These are non-milestone CPU blends, not hardware composition. The page claims
**none of M1, M2 or M3**, ticks no porting-checklist item and makes no backend decision. Plan #497, item
`board-rpi4-lease`. It repeats the runner rows of
[`rpi4-precompose-fill-multi-2026-12-26.md`](rpi4-precompose-fill-multi-2026-12-26.md), where every A row and FILL
reported `not composed` over `--source master` (17 planes); that page stays the record of that failure.

Tags: **observed 2026-12-27** (ssh) = printed on the board this date by the commands below, read over ssh;
**inferred** = drawn from tagged lines; **not measured**. Host names, addresses, serial numbers, UART paths and
credentials are left out.

## Setup

| Item | Value | Tag |
| --- | --- | --- |
| Source | workspace at main `b75d19ee` (contains the runner commits `db336ddf` runner-fix and `f555dd25` runner-followups) | observed 2026-12-27 |
| Build | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` on the task machine: static aarch64 musl `drm-harness`, 2560888 bytes, sha256 `b858c2ca…eaac0de`, equal on host and board (the same bytes as the 2026-12-26 page's binary; the commits since touch tests and docs, not the harness) | observed 2026-12-27 |
| Board | Raspberry Pi 4 Model B, kernel `6.12.62+rpt-rpi-v8`, 64-bit userland; not rebooted | observed 2026-12-27 |
| Device | `/dev/dri/card1` (`vc4-drm`), passed as `--device /dev/dri/card1`; `card0` (`v3d`, no display) not used | observed 2026-12-27 |
| Output | `HDMI-A-1` (connector 33, CRTC 100), 1080x1080@60, its only mode | observed 2026-12-27 |
| Lease | every harness run: `lease route=kernel device=/dev/dri/card1 lessee=1 connector=33 connector_name=HDMI-A-1 crtc=100 primary=89 overlays=- objects=3` (one per log of run (c); A6 two, one per engine run); `lease_check leased_planes=89 engine_planes=89 not_leased=- leased_not_seen=- outputs=1` | observed 2026-12-27 |
| Copied to a scratch directory under the board's `/tmp` | `drm-harness`, `board-scenarios.sh`, `linux-board-preflight.sh`, `display-guard.sh`, the wrapper `lease1.sh` (below); removed after the runs | observed 2026-12-27 |

### How the runner was put on a one-plane lease

`board-scenarios.sh` has no option for a one-plane lease, and no code was changed. The runner was given, as its
HARNESS, a scratch wrapper next to `drm-harness` that rewrites every `--source X` into
`--source kernel-lease --planes=` (an empty overlay list: the in-process lessor leases the CRTC, the connector and the
primary plane only) and then `exec`s `drm-harness` with the other arguments unchanged. `trace-check` calls have no
`--source` and pass through as they are. Because of `exec`, the PID the runner signals in A3 is the harness itself
(`KILL: exit=137`, below). The wrapper:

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

So the runner's labels `-- two-planes --source master` and `-- precompose-fill --source master` in `result.txt` name
the arguments the runner passed, not the source used: every log has the one-plane `lease` record above. A6 was run
with `--loss disable`, because the harness refuses `recovery --loss master` on a lease ("needs --source master: the
engine's descriptor must be the DRM master that is lost"); the CRTC is turned off on the lease's own descriptor
instead. observed 2026-12-27.

Preflight (`sh linux-board-preflight.sh --harness <scratch>/drm-harness --guard <scratch>/display-guard.sh`, exit 0),
observed 2026-12-27:

```
preflight: cards=card0,card1
preflight: connector.card1-HDMI-A-1=connected modes=1
preflight: a5_second_mode.card1-HDMI-A-1=no (modeset needs a second mode; not blocking)
preflight: connector.card1-HDMI-A-2=disconnected modes=0
preflight: connector.card1-Writeback-1=unknown modes=0
preflight: connected_connectors=1
preflight: display_unit=none
preflight: harness=ok scenarios=modeset,recovery
preflight: tmp_free_kb=3999560
preflight: VERDICT=ok
```

Display setup: `display_unit=none`, `systemctl is-active display-manager` `inactive`, `display-guard.sh detect` empty,
and no weston, labwc, wayfire, Xorg, sway, cage or drm-harness process before or after the runs. Nothing was stopped,
so nothing had to be restored; the state after the runs was the same. observed 2026-12-27.

## Commands

On the board, from the scratch directory, `W` = the wrapper's path, `BOARD_SCENARIOS_START_WAIT=60` in the
environment (the FILL hold record comes after about 35 s of fills here):

| Run | Command |
| --- | --- |
| (a) | `sh board-scenarios.sh --out out-a --device /dev/dri/card1 --loss disable --precompose $W` |
| (b) | `sh board-scenarios.sh --out out-b --device /dev/dri/card1 --loss disable --precompose --max-compositions 2 $W` |
| (c) | `sh board-scenarios.sh --out out-c --device /dev/dri/card1 --loss disable --precompose --precompose-fill --fill-frames 120 --trace $W` |
| (d) | `sh board-scenarios.sh --out out-d --device /dev/dri/card1 --loss disable --precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace $W` |

Runs 00:35:39-00:43:16 UTC.

## Verdict lines as printed

Every runner exit status was 3 (no FAIL; A5 BLOCKED). observed 2026-12-27.

### (a) `--precompose`

```
A1 startup PASS host_start=2026-12-27T00:35:39Z host_end=2026-12-27T00:35:45Z host_seconds=6
A2 steady-state PASS host_start=2026-12-27T00:35:46Z host_end=2026-12-27T00:36:36Z host_seconds=50
A3 stop-restart PASS host_start=2026-12-27T00:36:36Z host_end=2026-12-27T00:36:55Z host_seconds=19
A4 lease-loss PASS host_start=2026-12-27T00:36:55Z host_end=2026-12-27T00:37:03Z host_seconds=8
A5 modeset BLOCKED host_start=2026-12-27T00:37:03Z host_end=2026-12-27T00:37:03Z host_seconds=0
A6 display-recovery PASS host_start=2026-12-27T00:37:03Z host_end=2026-12-27T00:37:09Z host_seconds=6
exit(a)=3
```

### (b) `--precompose --max-compositions 2`

```
A1 startup PASS host_start=2026-12-27T00:37:10Z host_end=2026-12-27T00:37:16Z host_seconds=6
A2 steady-state PASS host_start=2026-12-27T00:37:16Z host_end=2026-12-27T00:38:06Z host_seconds=50
A3 stop-restart PASS host_start=2026-12-27T00:38:06Z host_end=2026-12-27T00:38:25Z host_seconds=19
A4 lease-loss PASS host_start=2026-12-27T00:38:25Z host_end=2026-12-27T00:38:33Z host_seconds=8
A5 modeset BLOCKED host_start=2026-12-27T00:38:33Z host_end=2026-12-27T00:38:33Z host_seconds=0
A6 display-recovery PASS host_start=2026-12-27T00:38:33Z host_end=2026-12-27T00:38:40Z host_seconds=7
exit(b)=3
```

### (c) `--precompose --precompose-fill --fill-frames 120 --trace`

```
A1 startup PASS host_start=2026-12-27T00:38:40Z host_end=2026-12-27T00:38:46Z host_seconds=6
A2 steady-state PASS host_start=2026-12-27T00:38:46Z host_end=2026-12-27T00:39:37Z host_seconds=51
A3 stop-restart PASS host_start=2026-12-27T00:39:37Z host_end=2026-12-27T00:39:56Z host_seconds=19
A4 lease-loss PASS host_start=2026-12-27T00:39:56Z host_end=2026-12-27T00:40:04Z host_seconds=8
A5 modeset BLOCKED host_start=2026-12-27T00:40:04Z host_end=2026-12-27T00:40:04Z host_seconds=0
A6 display-recovery PASS host_start=2026-12-27T00:40:04Z host_end=2026-12-27T00:40:11Z host_seconds=7
FILL precompose-fill PASS host_start=2026-12-27T00:40:11Z host_end=2026-12-27T00:40:58Z host_seconds=47
exit(c)=3
```

### (d) `--precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace`

```
A1 startup PASS host_start=2026-12-27T00:40:58Z host_end=2026-12-27T00:41:04Z host_seconds=6
A2 steady-state PASS host_start=2026-12-27T00:41:04Z host_end=2026-12-27T00:41:55Z host_seconds=51
A3 stop-restart PASS host_start=2026-12-27T00:41:55Z host_end=2026-12-27T00:42:14Z host_seconds=19
A4 lease-loss PASS host_start=2026-12-27T00:42:14Z host_end=2026-12-27T00:42:22Z host_seconds=8
A5 modeset BLOCKED host_start=2026-12-27T00:42:22Z host_end=2026-12-27T00:42:22Z host_seconds=0
A6 display-recovery PASS host_start=2026-12-27T00:42:22Z host_end=2026-12-27T00:42:29Z host_seconds=7
FILL precompose-fill PASS host_start=2026-12-27T00:42:29Z host_end=2026-12-27T00:43:16Z host_seconds=47
exit(d)=3
```

Rows as a list, for the page checker (from the blocks above):

- A1 startup: VERDICT PASS in (a)-(d), composed 1 in both runs (both on the one-plane lease).
- A2 steady-state: VERDICT PASS in (a)-(d), composed 600 of 600 presented.
- A3 stop-restart: VERDICT PASS in (a)-(d), composed 1 in the TERM run and both restarts.
- A4 lease-loss: VERDICT PASS in (a)-(d), composed 60, DeviceLost once.
- A5 modeset: VERDICT BLOCKED in (a)-(d), the connector offers one mode.
- A6 display-recovery: VERDICT PASS in (a)-(d), `--loss disable`, composed 73 or 74.
- fill (stopped-producer, row FILL): VERDICT PASS in (c) and (d), 120 fills, 120 composed frames; (a) and (b) not run (no `--precompose-fill`).

## Harness VERDICT lines and runner evidence

`OUT/*/result.txt` of run (c), harness `VERDICT` lines and the evidence lines, observed 2026-12-27:

```
A1  VERDICT two-planes PASS 2 buffers on planes 89 (bottom,top); composed 1 (layer 1 into layer 0, 291600 pixels)   (both runs)
    precompose: composed=1  trace: commit=1 latched=1 released=1 dropped=0 device_lost=0 lines=7  trace: compose=1
A2  VERDICT rotate PASS 600 frames, 3 buffers per plane, 1199 releases in order, 0 dropped, 2399 missed vblanks; composed 600 (layer 1 into layer 0, 174960000 pixels)
    precompose: composed=600
    trace: commit=600 latched=600 released=1199 dropped=0 device_lost=0 lines=4200
    trace: compose=600
    frames=600 presented=600 dropped=0 releases=1199 order_violations=0
    composed=600 blend_releases=600
A3  VERDICT two-planes PASS 2 buffers on planes 89 (bottom,top); stopped by SIGTERM or SIGINT during the hold, buffers released; composed 1 (layer 1 into layer 0, 291600 pixels)
    TERM: exit=0 after commits=1; KILL: exit=137 after commits=1; both restarts VERDICT two-planes PASS ... composed 1
A4  VERDICT revoke PASS 60 frames on planes 89, then revoked: DeviceLost once, buffers 3 released; composed 60 (layer 1 into layer 0, 17496000 pixels)
    trace: commit=60 latched=60 released=120 dropped=0 device_lost=1 lines=425
    trace: compose=60
    lease_revoked=1 first_attempt=Err(Backend(DeviceLost)) device_lost_events=1 still_busy=- outputs_after=0 planes_after=0
A5  VERDICT modeset BLOCKED the connector offers only one mode (1080x1080@60, 1 listed); precompose: no composition, the frames fit the planes
A6  VERDICT recovery PASS disable loss reported as error:commit:Backend(Rejected) after 60 ms; no buffer held beyond the last latched frame (5); a new run latched 37 commits; composed 74 (layer 1 into layer 0, 21578400 pixels)
    trace: commit=74 latched=74 released=147 dropped=0 device_lost=0 lines=521
    trace: compose=74
    loss=disable made=ok crtc_active_after_loss=false
    reported=true still_busy=5 last_shown=5 not_released=- relatched=37 crtc_active_end=true
```

Run (a) printed the same lines without the trace evidence; its A2 said `2395 missed vblanks`, its A6 `after 62 ms`,
`a new run latched 36 commits; composed 73 (layer 1 into layer 0, 21286800 pixels)`. Runs (b) and (d) printed the same
`VERDICT` lines with the harness's max-compositions note appended, and the runner's evidence line, e.g. (b):

```
VERDICT rotate PASS 600 frames, 3 buffers per plane, 1199 releases in order, 0 dropped, 2392 missed vblanks; composed 600 (layer 1 into layer 0, 174960000 pixels); max-compositions 2: 1 composition in 600 frames, 2 in 0 frames
precompose: max-compositions=2 one=600 two=0
VERDICT revoke PASS 60 frames on planes 89, then revoked: DeviceLost once, buffers 3 released; composed 60 (layer 1 into layer 0, 17496000 pixels); max-compositions 2: 1 composition in 60 frames, 2 in 0 frames
VERDICT modeset BLOCKED the connector offers only one mode (1080x1080@60, 1 listed); precompose: no composition, the frames fit the planes; max-compositions 2: no frame composed
VERDICT recovery PASS disable loss reported as error:commit:Backend(Rejected) after 60 ms; no buffer held beyond the last latched frame (5); a new run latched 37 commits; composed 74 (layer 1 into layer 0, 21578400 pixels); max-compositions 2: 1 composition in 74 frames, 2 in 0 frames
precompose: max-compositions=2 one=74 two=0
```

`2 in 0 frames` everywhere: rows A1-A6 and FILL have one engine-writable layer, so no frame can get two compositions
(inferred, as the runner's usage text says). The A5 rows of (b) and (d) carry `max-compositions 2: no frame composed`,
the note the runner-followups check asks for. observed 2026-12-27.

The `missed vblanks` count of A2 (2392-2399 in 600 frames) follows from the blend inside each commit (about 62 ms
for the 540x540 overlay on the 2026-12-26 page): 600 frames took about 40 s of the row's 50 s (inferred). The runner
judges drops (`allow_drops=0`, 0 dropped), not missed vblanks.

## FILL row (runs (c) and (d))

`OUT/FILL/result.txt` of run (c), observed 2026-12-27:

```
SCENARIO precompose-fill PASS
host_start=2026-12-27T00:40:11Z
host_end=2026-12-27T00:40:58Z
host_seconds=47
-- precompose-fill --source master
exit=0
VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (139968000 pixels); composed 120 frames (120 compositions); composed 121 (layer 1 into layer 0, 35283600 pixels)
precompose: composed=121
fill: frames=120 fills=120 composed=120 compositions=120
commits=121 latched=121
trace: compose=121 lines=967
trace: fill=120
```

`OUT/FILL/result.txt` of run (d), observed 2026-12-27:

```
SCENARIO precompose-fill PASS
host_start=2026-12-27T00:42:29Z
host_end=2026-12-27T00:43:16Z
host_seconds=47
-- precompose-fill --source master
exit=0
VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (139968000 pixels); composed 120 frames (120 compositions); composed 121 (layer 1 into layer 0, 35283600 pixels); max-compositions 2: 1 composition in 121 frames, 2 in 0 frames
precompose: composed=121
precompose: max-compositions=2 one=121 two=0
fill: frames=120 fills=120 composed=120 compositions=120
commits=121 latched=121
trace: compose=121 lines=967
trace: fill=120
```

No `FILL: no start record` note in either run (`BOARD_SCENARIOS_START_WAIT=60`). `trace: fill=120` equals
`fills=120`, the check runner-followups added. The `-- precompose-fill --source master` label is the runner's; the
log's `lease` record shows the one-plane lease (see Setup). observed 2026-12-27.

Order check on the task machine (awk over the two FILL traces copied from the board): 121 commits each; every commit
after the first (120) is preceded, since the previous commit, by an `ev=fill` and then an `ev=compose` (0
exceptions); 120 `ev=fill ... result=ok` lines in each. observed 2026-12-27.

## Kernel messages and picture

- Serial console: **not captured.** The serial MCP server reported the adapter as `unavailable: the adapter closed
  the connection` at the start of the session. Instead, `sudo dmesg` was read over ssh before and after the runs:
  517 lines both times, **no new kernel messages**. observed 2026-12-27.
- Picture: no capture device on this board; the picture was not observed (not measured).

## Failures

None. No row FAILed in (a)-(d); the four A5 results are BLOCKED (one mode). No harness run failed apart from the
intended SIGKILL of A3 (`exit=137`) and A5's BLOCKED exit 3. The OUT directories were read on the board and the FILL
traces copied to the task machine; nothing of them is committed, and the board's scratch directory was removed.

## Not done

- A5 on this board: the monitor offers one mode.
- A6 with `--loss master`: not possible on a lease (harness refusal, above); A6 ran with `--loss disable`.
- A frame with two compositions: no current row has two engine-writable layers.
- A one-plane lease option in the runner itself: not added (no code changes in this item); the wrapper above stands
  in for it.
- `ce_fill_buffer` (C entry point): not exercised; these runs drive the Rust engine only.
- Serial console capture, picture, fill and blend times, CPU frequency, pinning, repeat runs: not measured.
