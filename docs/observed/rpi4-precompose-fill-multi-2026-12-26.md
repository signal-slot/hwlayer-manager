# Raspberry Pi 4 (vc4): pre-composition rows A1-A6, `--max-compositions 2` and the stopped-producer fill row, 2026-12-26

**Scope.** This is a **non-milestone CPU blend** run: every composed frame on this page was flattened by the
engine's CPU blender into a framebuffer, which is **not hardware composition**. The page claims **none of M1, M2 or M3**,
ticks no porting-checklist item and makes no backend decision. Plan #497, item `board-rpi4`.

Tags: **observed 2026-12-26** (ssh) = printed on the board this date by the commands below, read over ssh;
**inferred** = drawn from tagged lines; **not measured**. Host names, addresses, serial numbers, UART paths and
credentials are left out.

## Setup

| Item | Value | Tag |
| --- | --- | --- |
| Source | `drm-harness` built from integration commit `0d0a37e4` (main tip at the start of the item; contains `a6023444 drm: drm-harness --max-compositions and a stopped-producer fill row`, `09477b25 engine: trace the fill of a spare` and `97207848 ffi: ce_fill_buffer`) | observed 2026-12-26 |
| Build | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` on the task machine (`cargo build --release --target aarch64-unknown-linux-musl`): static aarch64 musl binary, 2560888 bytes, sha256 `b858c2ca…eaac0de`, equal on host and board | observed 2026-12-26 |
| Board | Raspberry Pi 4 Model B, Debian 13 (Raspberry Pi OS), kernel `6.12.62+rpt-rpi-v8`, 64-bit userland; not rebooted | observed 2026-12-26 |
| Device | `/dev/dri/card1` (driver `vc4-drm`), passed as `--device /dev/dri/card1`; `card0` is `v3d` (no display) and was not used | observed 2026-12-26 |
| Output | `HDMI-A-1` (connector 33, CRTC 100), 1080x1080@60, its only mode; `HDMI-A-2` disconnected | observed 2026-12-26 |
| Planes on the CRTC | primary 89, 16 overlays (125, 136, ..., 290) per the A1 kernel-lease record | observed 2026-12-26 |
| Copied to a scratch directory under the board's `/tmp` | `drm-harness`, `board-scenarios.sh`, `linux-board-preflight.sh`, `display-guard.sh` (no script sources another file); removed after the runs | observed 2026-12-26 |
| Palette | `harness` (default) | observed 2026-12-26 |

Preflight (`sh linux-board-preflight.sh --harness <scratch>/drm-harness --guard <scratch>/display-guard.sh`, exit 0),
observed 2026-12-26:

```
preflight: cards=card0,card1
preflight: connector.card1-HDMI-A-1=connected modes=1
preflight: a5_second_mode.card1-HDMI-A-1=no (modeset needs a second mode; not blocking)
preflight: connector.card1-HDMI-A-2=disconnected modes=0
preflight: connector.card1-Writeback-1=unknown modes=0
preflight: connected_connectors=1
preflight: display_unit=none
preflight: harness=ok scenarios=modeset,recovery
preflight: tmp_free_kb=3999564
preflight: VERDICT=ok
```

Display setup: `display_unit=none`, `systemctl is-active display-manager` `inactive`, and no weston, labwc,
wayfire, Xorg, sway, cage or drm-harness process before or after the runs. Nothing was stopped, so nothing had to be
restored; after the runs the state was the same (`display-guard.sh detect` empty, `display-manager` inactive, no
`drm-harness` process). observed 2026-12-26.

## Commands

All on the board, from the scratch directory (`H` = the harness path there), each into its own OUT directory:

| Run | Command |
| --- | --- |
| (a) | `sh board-scenarios.sh --out out-a --device /dev/dri/card1 --precompose $H` |
| (b) | `sh board-scenarios.sh --out out-b --device /dev/dri/card1 --precompose --max-compositions 2 $H` |
| (c) | `sh board-scenarios.sh --out out-c --device /dev/dri/card1 --precompose --precompose-fill --fill-frames 120 --trace $H` |
| (d) | `sh board-scenarios.sh --out out-d --device /dev/dri/card1 --precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace $H` |
| (e1) | `./drm-harness --device /dev/dri/card1 --source kernel-lease --planes= --seconds 3 --frames 120 --trace out-e/fill.trace precompose-fill` (direct, see [below](#direct-composing-runs-e1-e2)) |
| (e2) | `./drm-harness --device /dev/dri/card1 --source kernel-lease --planes= --seconds 3 --frames 120 --max-compositions 2 --trace out-e/fill2.trace precompose-fill` |

Runs (a)-(d) 18:03:05-18:07:37 UTC, (e1)/(e2) 18:07:52-18:09:26 UTC.

## Verdict lines as printed

Every runner exit status was 1; (e1) and (e2) exited 0. observed 2026-12-26.

### (a) `--precompose`

```
A1 startup FAIL host_start=2026-12-26T18:03:05Z host_end=2026-12-26T18:03:12Z host_seconds=7
A2 steady-state FAIL host_start=2026-12-26T18:03:12Z host_end=2026-12-26T18:03:22Z host_seconds=10
A3 stop-restart FAIL host_start=2026-12-26T18:03:22Z host_end=2026-12-26T18:03:41Z host_seconds=19
A4 lease-loss FAIL host_start=2026-12-26T18:03:41Z host_end=2026-12-26T18:03:45Z host_seconds=4
A5 modeset BLOCKED host_start=2026-12-26T18:03:45Z host_end=2026-12-26T18:03:45Z host_seconds=0
A6 display-recovery FAIL host_start=2026-12-26T18:03:45Z host_end=2026-12-26T18:03:51Z host_seconds=6
```

### (b) `--precompose --max-compositions 2`

```
A1 startup FAIL host_start=2026-12-26T18:04:00Z host_end=2026-12-26T18:04:06Z host_seconds=6
A2 steady-state FAIL host_start=2026-12-26T18:04:06Z host_end=2026-12-26T18:04:16Z host_seconds=10
A3 stop-restart FAIL host_start=2026-12-26T18:04:16Z host_end=2026-12-26T18:04:35Z host_seconds=19
A4 lease-loss FAIL host_start=2026-12-26T18:04:35Z host_end=2026-12-26T18:04:39Z host_seconds=4
A5 modeset BLOCKED host_start=2026-12-26T18:04:39Z host_end=2026-12-26T18:04:39Z host_seconds=0
A6 display-recovery FAIL host_start=2026-12-26T18:04:39Z host_end=2026-12-26T18:04:46Z host_seconds=7
```

### (c) `--precompose --precompose-fill --fill-frames 120 --trace`

```
A1 startup FAIL host_start=2026-12-26T18:04:46Z host_end=2026-12-26T18:04:52Z host_seconds=6
A2 steady-state FAIL host_start=2026-12-26T18:04:52Z host_end=2026-12-26T18:05:02Z host_seconds=10
A3 stop-restart FAIL host_start=2026-12-26T18:05:02Z host_end=2026-12-26T18:05:21Z host_seconds=19
A4 lease-loss FAIL host_start=2026-12-26T18:05:21Z host_end=2026-12-26T18:05:26Z host_seconds=5
A5 modeset BLOCKED host_start=2026-12-26T18:05:26Z host_end=2026-12-26T18:05:26Z host_seconds=0
A6 display-recovery FAIL host_start=2026-12-26T18:05:26Z host_end=2026-12-26T18:05:32Z host_seconds=6
FILL precompose-fill FAIL host_start=2026-12-26T18:05:32Z host_end=2026-12-26T18:06:11Z host_seconds=39
```

### (d) `--precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace`

```
A1 startup FAIL host_start=2026-12-26T18:06:11Z host_end=2026-12-26T18:06:18Z host_seconds=7
A2 steady-state FAIL host_start=2026-12-26T18:06:18Z host_end=2026-12-26T18:06:28Z host_seconds=10
A3 stop-restart FAIL host_start=2026-12-26T18:06:28Z host_end=2026-12-26T18:06:47Z host_seconds=19
A4 lease-loss FAIL host_start=2026-12-26T18:06:47Z host_end=2026-12-26T18:06:52Z host_seconds=5
A5 modeset BLOCKED host_start=2026-12-26T18:06:52Z host_end=2026-12-26T18:06:52Z host_seconds=0
A6 display-recovery FAIL host_start=2026-12-26T18:06:52Z host_end=2026-12-26T18:06:58Z host_seconds=6
FILL precompose-fill FAIL host_start=2026-12-26T18:06:58Z host_end=2026-12-26T18:07:37Z host_seconds=39
```

Rows as a list, for the page checker (from the blocks above):

- A1 startup: VERDICT FAIL in (a)-(d), `not composed`.
- A2 steady-state: VERDICT FAIL in (a)-(d), `not composed`.
- A3 stop-restart: VERDICT FAIL in (a)-(d), `not composed`.
- A4 lease-loss: VERDICT FAIL in (a)-(d), `not composed`.
- A5 modeset: VERDICT BLOCKED in (a)-(d), the connector offers one mode.
- A6 display-recovery: VERDICT FAIL in (a)-(d), `not composed`.
- fill (stopped-producer, row FILL): VERDICT FAIL in (c) and (d), `not composed`; (a) and (b) not run (no `--precompose-fill`).

## Why the rows FAIL: `not composed` (§6.5); why A5 is BLOCKED

The vc4 CRTC has a primary and 16 overlays, so with `--source master` the two layers of every scenario got their own
planes (89 and 125) and the engine composed nothing. Every harness run of A1-A4 and A6 itself ended `VERDICT ... PASS`;
the rows FAIL only on the §6.5 pre-composition evidence (`precompose: composed=none`). This is the outcome
`docs/board-scenarios.md` §6.5 and the harness-multi-fill item predicted for an output with enough planes.
A5 is BLOCKED (harness exit 3) because HDMI-A-1 offers only 1080x1080@60, as the preflight's
`a5_second_mode.card1-HDMI-A-1=no` said. observed 2026-12-26.

Harness `VERDICT` lines of run (a) and the runner's evidence (`OUT/A*/result.txt`):

```
A1  VERDICT two-planes PASS 2 buffers on planes 89,125 (bottom,top); precompose: no composition, the frames fit the planes   (master and kernel-lease)
    kernel-lease: lease route=kernel device=/dev/dri/card1 lessee=1 connector=33 connector_name=HDMI-A-1 crtc=100 primary=89 overlays=125,136,147,158,169,180,191,202,213,224,235,246,257,268,279,290 objects=19
A2  VERDICT rotate PASS 600 frames, 3 buffers per plane, 1198 releases in order, 0 dropped, 0 missed vblanks; precompose: no composition, the frames fit the planes
    frames=600 presented=600 dropped=0 releases=1198 order_violations=0
A3  VERDICT two-planes PASS 2 buffers on planes 89,125 (bottom,top); stopped by SIGTERM or SIGINT during the hold, buffers released; precompose: no composition, the frames fit the planes
    TERM: exit=0 after commits=1; KILL: exit=137 after commits=1; both restarts VERDICT two-planes PASS
A4  VERDICT revoke PASS 60 frames on planes 89,125, then revoked: DeviceLost once, buffers 3,6 released; precompose: no composition, the frames fit the planes
    lease_revoked=1 first_attempt=Err(Backend(DeviceLost)) device_lost_events=1 still_busy=- outputs_after=0 planes_after=0
A5  VERDICT modeset BLOCKED the connector offers only one mode (1080x1080@60, 1 listed); precompose: no composition, the frames fit the planes
A6  VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; no buffer held beyond the last latched frame (7,8); a new run latched 181 commits; precompose: no composition, the frames fit the planes
every run except A5:  precompose: composed=none
                      failed: <scenario>: not composed (no `composed N` with N >= 1 in the VERDICT line)
```

Run (b): the same `VERDICT` lines with `; max-compositions 2: no frame composed` appended, and the evidence line
`precompose: max-compositions=2 one=0 two=0` 8 times over A1-A6. Run (d) likewise. Runs (c) and (d): as (a) and
(b), plus `trace: compose=0` (10 times) and the dependent reason `failed: trace: compose=0 but the harness's records
say ` (8 times, empty value, as on the OK3572-C page: the `VERDICT` has no `composed N` to compare). The strict trace
parse passed in every traced row, e.g. A2 `trace: commit=600 latched=600 released=1198 dropped=0 device_lost=0
lines=3599`, A4 `trace: commit=60 latched=60 released=120 dropped=0 device_lost=1 lines=365`. Run (d) A2 reported
`1 missed vblanks` (0 in (a)-(c)); A2 has `allow_drops=0` for drops, and the row failed only on `not composed`.
observed 2026-12-26.

## FILL row (runs (c) and (d))

`OUT/FILL/result.txt` of run (c), observed 2026-12-26:

```
SCENARIO precompose-fill FAIL
host_start=2026-12-26T18:05:32Z
host_end=2026-12-26T18:06:11Z
host_seconds=39
FILL: no start record in 10s, hook hold-start fired on the timeout
-- precompose-fill --source master
exit=0
VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (139968000 pixels); composed 0 frames (0 compositions); precompose: no composition, the frames fit the planes
precompose: composed=0
fill: frames=120 fills=120 composed=0 compositions=0
commits=121 latched=121
trace: compose=0 lines=845
failed: precompose-fill: not composed (no `composed N` with N >= 1 in the VERDICT line)
```

`OUT/FILL/result.txt` of run (d), observed 2026-12-26:

```
SCENARIO precompose-fill FAIL
host_start=2026-12-26T18:06:58Z
host_end=2026-12-26T18:07:37Z
host_seconds=39
FILL: no start record in 10s, hook hold-start fired on the timeout
-- precompose-fill --source master
exit=0
VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (139968000 pixels); composed 0 frames (0 compositions); precompose: no composition, the frames fit the planes; max-compositions 2: no frame composed
precompose: composed=0
precompose: max-compositions=2 one=0 two=0
fill: frames=120 fills=120 composed=0 compositions=0
commits=121 latched=121
trace: compose=0 lines=845
failed: precompose-fill: not composed (no `composed N` with N >= 1 in the VERDICT line)
```

The fill itself worked: 120 `fill ... result=ok` records (1166400 pixels each, the 1080x1080 output), 120 `ev=fill`
trace lines, every commit latched. The row FAILs only because the spare and the overlay went to planes 89 and 125
and nothing was blended. `FILL: no start record in 10s` is the runner's start wait running out before the
`hold step=precompose-fill` record, which comes only after the 120 frames (about 35 s here); no `--hook` was given,
so it had no effect on the result. inferred.

## Direct composing runs (e1, e2)

The runner has no option for a one-plane lease, so, as the harness-multi-fill item suggests for multi-plane outputs,
the fill row was also run directly on a kernel lease of the primary plane only (`--planes=` empty). These runs are
not rows of `board-scenarios.sh`; they show the composed path on this board. observed 2026-12-26.

```
(e1) exit=0
lease route=kernel device=/dev/dri/card1 lessee=1 connector=33 connector_name=HDMI-A-1 crtc=100 primary=89 overlays=- objects=3
lease_check leased_planes=89 engine_planes=89 not_leased=- leased_not_seen=- outputs=1
plan step=precompose-fill layers=2 assigned=1 planes=89
precompose-fill frames=120 fills=120 fill_pixels=139968000 composed=120 compositions=120 planes_last=89
VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (139968000 pixels); composed 120 frames (120 compositions); composed 121 (layer 1 into layer 0, 35283600 pixels)

(e2) exit=0
precompose-fill frames=120 fills=120 fill_pixels=139968000 composed=120 compositions=120 planes_last=89
VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (139968000 pixels); composed 120 frames (120 compositions); composed 121 (layer 1 into layer 0, 35283600 pixels); max-compositions 2: 1 composition in 121 frames, 2 in 0 frames
```

`2 in 0 frames` is the expected outcome (inferred): the fill row has one engine-writable layer, so a frame gets at
most one composition. Each composed commit is a CPU-flattened framebuffer, **not hardware composition**.

## Trace: `ev=fill` before compose and commit

Trace counts (`drm-harness trace-check` on the board), observed 2026-12-26:

| Run | lines | commit | compose | fill | latched | released |
| --- | --- | --- | --- | --- | --- | --- |
| (c) FILL | 845 | 121 | 0 | 120 | 121 | 240 |
| (d) FILL | 845 | 121 | 0 | 120 | 121 | 240 |
| (e1) | 967 | 121 | 121 | 120 | 121 | 241 |
| (e2) | 967 | 121 | 121 | 120 | 121 | 241 |

Order check on the task machine (awk over the copied traces): in all four traces every commit after the first (120
each) is preceded by an `ev=fill` since the previous commit (0 exceptions); in (e1) and (e2) each of those commits is
preceded by an `ev=fill` and then an `ev=compose`, in that order (0 exceptions). The only `ev=compose` without a fill
before it is the live first frame (`sub=1`), as expected. All 120 fill lines in each trace are
`result=ok pixels=1166400`. observed 2026-12-26.

Excerpt of (e1) (first frame, then one frame: Fill, Compose, Commit):

```
CETRACE v=1 ev=compose seq=4 t=24258282972925 at=51 out=100 sub=1 dst=0 blended=1 pixels=291600 blend_dur=0
CETRACE v=1 ev=latched seq=5 t=24258282985647 at=51 out=100 sub=1
CETRACE v=1 ev=commit seq=6 t=24258282989462 at=51 out=100 result=ok sub=1
CETRACE v=1 ev=fill seq=7 t=24258572909368 at=130 spare=3 bg=2 result=ok pixels=1166400 blend_dur=0
CETRACE v=1 ev=check seq=8 t=24258575077792 at=422 out=100 n=1 assign=0:89:0:0:0,0,1080,1080:0,0,1080,1080 result=ok
CETRACE v=1 ev=validate seq=9 t=24258575093422 at=422 out=100 layers=2 n=1 assign=0:89:0:0:0,0,1080,1080:0,0,1080,1080 result=ok
CETRACE v=1 ev=released seq=10 t=24258637196746 at=422 buf=5 sub=-
CETRACE v=1 ev=compose seq=11 t=24258637330689 at=422 out=100 sub=2 dst=0 blended=1 pixels=291600 blend_dur=0
CETRACE v=1 ev=commit seq=12 t=24258637339930 at=422 out=100 result=ok sub=2
CETRACE v=1 ev=latched seq=13 t=24258647150097 at=494 out=100 sub=2
```

Excerpt of (c) (one frame: Fill, Commit, no compose):

```
CETRACE v=1 ev=commit seq=4 t=24118217084964 at=42 out=100 result=ok sub=1
CETRACE v=1 ev=fill seq=5 t=24118504903534 at=51 spare=3 bg=2 result=ok pixels=1166400 blend_dur=0
CETRACE v=1 ev=check seq=6 t=24118507037606 at=340 out=100 n=2 assign=0:89:0:0:0,0,1080,1080:0,0,1080,1080;1:125:1:1:0,0,540,540:270,270,540,540 result=ok
CETRACE v=1 ev=validate seq=7 t=24118507051384 at=340 out=100 layers=2 n=2 assign=0:89:0:0:0,0,1080,1080:0,0,1080,1080;1:125:1:1:0,0,540,540:270,270,540,540 result=ok
CETRACE v=1 ev=commit seq=8 t=24118507204531 at=340 out=100 result=ok sub=2
CETRACE v=1 ev=latched seq=9 t=24118514673887 at=348 out=100 sub=2
```

Two things the excerpts show (observed 2026-12-26; causes not investigated):

- `blend_dur=0` on every `fill` and `compose` line although the harness measured tens to hundreds of ms (below):
  the trace's duration comes from the engine clock (`at`, ms, set by the harness's `advance_time`), which does not
  move during the blend (inferred from the `at` values, as on the OK3572-C page).
- For the first (live) frame, `ev=latched sub=1` has a lower `seq` than `ev=commit sub=1` in all four traces; for
  every later frame commit comes before latched.

Repository checks on the task machine, observed 2026-12-26:

- `scripts/trace-events.sh` on the four traces, exit 0: (c) and (d) `validate=121 commit=121 latched=121
  released=240 dropped=0 other=242`; (e1) and (e2) `validate=121 commit=121 latched=121 released=241 dropped=0
  other=363`; `SEEN validate,commit,latched,released`, `MISSING dropped` (no drops in these runs). The fill lines
  are counted under `other`.
- `scripts/check-trace-log.sh` on the raw traces: `fail ...:1: no "# date: YYYY-MM-DD" comment line` (the harness
  writes no header comments; the rule is for committed logs). On copies with a `# date: 2026-12-26` and a `# board:`
  line prepended: `ok` for all four.

## Fill and blend times

Table 1: fill and blend times from the harness's records (`fill_us`, `blend_us`, `commit_us`), 1080x1080 XR24 dumb
buffers on vc4, observed 2026-12-26. One run each; no display client; no CPU pinning; CPU frequency not recorded
(not measured).

| Run | fill spare 3, µs (min / median / max, n=60) | fill spare 4, µs (min / median / max, n=60) | blend (overlay 540x540 = 291600 pixels), µs (min / median / max) | `commit_us` of the 120 filled frames (min / median / max) |
| --- | --- | --- | --- | --- |
| (c) | 287783 / 292272 / 296222 | 287508 / 292281 / 306657 | — (not composed) | 97 / 145 / 216 |
| (d) | 291458 / 292274 / 297693 | 291441 / 292400 / 302929 | — (not composed) | 99 / 145 / 205 |
| (e1) | 289368 / 289577 / 293118 | 289307 / 289597 / 298518 | 61851 / 61955 / 69101 (n=121) | 61995 / 62178 / 63675 |
| (e2) | 289334 / 289689 / 292028 | 289379 / 289632 / 299582 | 61148 / 61956 / 65516 (n=121) | 61999 / 62182 / 65856 |

A full-screen fill (1166400 pixels) took about 0.29 s (about 250 ns per pixel), so a 120-frame fill run lasted about
35 s instead of 2 s at 60 Hz. In (e1)/(e2) the blend runs inside the commit, so `commit_us` is about 62 ms. These are
CPU blend times of the engine's portable blender into vc4 dumb buffers, consistent with the mapped-buffer cost on
[`precompose-bench-rpi4-2026-12-25.md`](precompose-bench-rpi4-2026-12-25.md) (inferred); they are not a fill-cost
measurement in the sense of plan #492. observed 2026-12-26.

## Kernel messages and picture

- Serial console: **not captured.** The serial console of this board was held by another client outside the farm
  during the whole session (the adapter refused the connection as busy at 18:02 and again after the runs). Instead,
  `sudo dmesg` was read over ssh before and after runs (a)-(d) and (e1)/(e2): **no new kernel messages** in either
  window. observed 2026-12-26.
- Picture: no capture device on this board; the picture was not observed (not measured).

## Failures

All 20 FAIL row results of runs (a)-(d) and both FILL rows FAIL for the single reason `not composed` (plus, in the
traced runs, the dependent `trace: compose=0 but the harness's records say ` with no value); the four A5 results are
BLOCKED (one mode). No harness run failed, crashed or exited non-zero apart from the intended SIGKILL of A3
(`exit=137`) and A5's BLOCKED exit 3. The logs are excerpted above (`OUT/*/result.txt`); the OUT directories were
copied to the task machine for the checks and are not committed; the board's scratch directory was removed.

## Not done

- A composing run of rows A1-A6: the runner has no option for a one-plane lease (`--source kernel-lease --planes=`).
- A5 on this board: the monitor offers one mode.
- A frame with two compositions: no current row has two engine-writable layers.
- `ce_fill_buffer` (C entry point): not exercised; these runs drive the Rust engine only.
- Serial console capture, picture, CPU frequency, pinning, repeat runs: not measured.
