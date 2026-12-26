# OK3572-C (RK3572): pre-composition rows A1-A6, `--max-compositions 2` and the stopped-producer fill row, 2026-12-26

**Scope.** This is a **non-milestone CPU blend** run: every composed frame on this page was flattened by the
engine's CPU blender into a framebuffer, which is **not hardware composition**. The page claims **none of M1, M2 or M3**,
ticks no porting-checklist item and makes no backend decision. Plan #497, item `board-ok3572`.

Tags: **observed (2026-12-26, ssh)** = printed on the board this date by the commands below, read over ssh;
**observed (2026-12-26, KVM)** = HDMI capture through the board's NanoKVM; **inferred** = drawn from tagged lines.
Host names, addresses, serial numbers, UART paths and credentials are left out.

## Setup

| Item | Value | Tag |
| --- | --- | --- |
| Source | `drm-harness` built from integration commit `4f46499d` (main tip at the start of the item; contains `09477b25 engine: trace the fill of a spare` and `a6023444 drm: drm-harness --max-compositions and a stopped-producer fill row`) | observed (2026-12-26) |
| Build | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` on the task machine: static aarch64 musl binary | observed (2026-12-26) |
| Board | Forlinx OK3572-C, factory Buildroot image, Linux 6.12.58, driver `rockchip`, `/dev/dri/card0` | observed (2026-12-26, ssh) |
| Output | `HDMI-A-1` (connector 230, CRTC 94), 1920x1080@60, the harness's first output; `DSI-1` 1024x600 also connected (no panel fitted), not used | observed (2026-12-26, ssh) |
| Planes on the HDMI CRTC | primary 59, overlays 149, 167, 184, cursor 77 | observed (2026-12-26, ssh) |
| Copied to `/tmp` | `drm-harness`, `board-scenarios.sh`, `linux-board-preflight.sh`, `display-guard.sh` | observed (2026-12-26, ssh) |
| Palette | `harness` (default) | observed (2026-12-26, ssh) |

Preflight (`sh /tmp/linux-board-preflight.sh --harness /tmp/drm-harness`, weston still running), observed (2026-12-26, ssh):

```
preflight: cards=card0
preflight: connector.card0-DSI-1=connected modes=1
preflight: a5_second_mode.card0-DSI-1=no (modeset needs a second mode; not blocking)
preflight: connector.card0-HDMI-A-1=connected modes=20
preflight: connector.card0-Writeback-1=connected modes=2
preflight: connected_connectors=3
preflight: display_unit=init.d/S49weston
preflight: harness=ok scenarios=modeset,recovery
preflight: tmp_free_kb=1990916
preflight: VERDICT=ok
```

Then `/etc/init.d/S49weston stop` (16:45 UTC). After the last run, `/etc/init.d/S49weston start` (16:54 UTC);
`weston`, `weston-keyboard` and `weston-desktop-shell` were running again and the KVM showed weston's grey
patterned desktop at 16:56 UTC (observed (2026-12-26, ssh and KVM)).

## Commands

All on the board, from `/tmp`, each into its own OUT directory:

| Run | Command |
| --- | --- |
| (a) | `sh board-scenarios.sh --out /tmp/out-a --precompose /tmp/drm-harness` |
| (b) | `sh board-scenarios.sh --out /tmp/out-b --precompose --max-compositions 2 /tmp/drm-harness` |
| (c) | `sh board-scenarios.sh --out /tmp/out-c --precompose --precompose-fill --fill-frames 120 --trace /tmp/drm-harness` |
| (d) | `sh board-scenarios.sh --out /tmp/out-d --precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace /tmp/drm-harness` |
| (e1) | `./drm-harness --source kernel-lease --planes= --seconds 3 --frames 120 --trace /tmp/out-e/fill.trace precompose-fill` (direct, see [below](#direct-composing-runs-e1-e2)) |
| (e2) | `./drm-harness --source kernel-lease --planes= --seconds 3 --frames 120 --max-compositions 2 --trace /tmp/out-e/fill2.trace precompose-fill` |

## Verdict lines as printed

Every runner exit status was 1. observed (2026-12-26, ssh).

### (a) `--precompose`

```
A1 startup FAIL host_start=2026-12-26T16:45:29Z host_end=2026-12-26T16:45:35Z host_seconds=6
A2 steady-state FAIL host_start=2026-12-26T16:45:35Z host_end=2026-12-26T16:45:45Z host_seconds=10
A3 stop-restart FAIL host_start=2026-12-26T16:45:45Z host_end=2026-12-26T16:46:04Z host_seconds=19
A4 lease-loss FAIL host_start=2026-12-26T16:46:04Z host_end=2026-12-26T16:46:08Z host_seconds=4
A5 modeset FAIL host_start=2026-12-26T16:46:08Z host_end=2026-12-26T16:46:11Z host_seconds=3
A6 display-recovery FAIL host_start=2026-12-26T16:46:11Z host_end=2026-12-26T16:46:17Z host_seconds=6
```

### (b) `--precompose --max-compositions 2`

```
A1 startup FAIL host_start=2026-12-26T16:46:28Z host_end=2026-12-26T16:46:34Z host_seconds=6
A2 steady-state FAIL host_start=2026-12-26T16:46:34Z host_end=2026-12-26T16:46:44Z host_seconds=10
A3 stop-restart FAIL host_start=2026-12-26T16:46:44Z host_end=2026-12-26T16:47:03Z host_seconds=19
A4 lease-loss FAIL host_start=2026-12-26T16:47:03Z host_end=2026-12-26T16:47:07Z host_seconds=4
A5 modeset FAIL host_start=2026-12-26T16:47:07Z host_end=2026-12-26T16:47:09Z host_seconds=2
A6 display-recovery FAIL host_start=2026-12-26T16:47:10Z host_end=2026-12-26T16:47:16Z host_seconds=6
```

### (c) `--precompose --precompose-fill --fill-frames 120 --trace`

```
A1 startup FAIL host_start=2026-12-26T16:47:20Z host_end=2026-12-26T16:47:26Z host_seconds=6
A2 steady-state FAIL host_start=2026-12-26T16:47:26Z host_end=2026-12-26T16:47:36Z host_seconds=10
A3 stop-restart FAIL host_start=2026-12-26T16:47:36Z host_end=2026-12-26T16:47:55Z host_seconds=19
A4 lease-loss FAIL host_start=2026-12-26T16:47:55Z host_end=2026-12-26T16:48:00Z host_seconds=5
A5 modeset FAIL host_start=2026-12-26T16:48:00Z host_end=2026-12-26T16:48:02Z host_seconds=2
A6 display-recovery FAIL host_start=2026-12-26T16:48:02Z host_end=2026-12-26T16:48:09Z host_seconds=7
FILL precompose-fill FAIL host_start=2026-12-26T16:48:09Z host_end=2026-12-26T16:49:13Z host_seconds=64
```

### (d) `--precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace`

```
A1 startup FAIL host_start=2026-12-26T16:49:21Z host_end=2026-12-26T16:49:28Z host_seconds=7
A2 steady-state FAIL host_start=2026-12-26T16:49:28Z host_end=2026-12-26T16:49:38Z host_seconds=10
A3 stop-restart FAIL host_start=2026-12-26T16:49:38Z host_end=2026-12-26T16:49:57Z host_seconds=19
A4 lease-loss FAIL host_start=2026-12-26T16:49:57Z host_end=2026-12-26T16:50:01Z host_seconds=4
A5 modeset FAIL host_start=2026-12-26T16:50:01Z host_end=2026-12-26T16:50:04Z host_seconds=3
A6 display-recovery FAIL host_start=2026-12-26T16:50:04Z host_end=2026-12-26T16:50:10Z host_seconds=6
FILL precompose-fill FAIL host_start=2026-12-26T16:50:10Z host_end=2026-12-26T16:51:10Z host_seconds=60
```

Every A3 run also printed the shell's `Killed` line for the SIGKILLed harness (the row's intended KILL leg), e.g.
`/tmp/board-scenarios.sh: line 697:  2830 Killed                  "$harness" $common --source master --seconds 600 $(pcarg) $ta two-planes > "$log" 2>&1`.

## Why every row FAILs: `not composed` (§6.5)

The HDMI CRTC has a primary and three overlays, so with `--source master` the two layers of every scenario got
their own planes (59 and 149) and the engine composed nothing. Every harness run itself ended `VERDICT ... PASS`,
and every check of the rows other than the §6.5 pre-composition checks held; the rows FAIL only on the
pre-composition evidence. This is the outcome the runner README and `docs/board-scenarios.md` §6.5 predict for an
output with enough planes, and the one the harness-multi-fill item predicted for this board. observed (2026-12-26, ssh).

The harness `VERDICT` lines of run (a) and the runner's reasons (`OUT/A*/result.txt`):

```
A1  VERDICT two-planes PASS 2 buffers on planes 59,149 (bottom,top); precompose: no composition, the frames fit the planes   (master and kernel-lease)
    kernel-lease: lease route=kernel device=/dev/dri/card0 lessee=1 connector=230 connector_name=HDMI-A-1 crtc=94 primary=59 overlays=149,167,184 objects=6
A2  VERDICT rotate PASS 600 frames, 3 buffers per plane, 1198 releases in order, 0 dropped, 0 missed vblanks; precompose: no composition, the frames fit the planes
    frames=600 presented=600 dropped=0 releases=1198 order_violations=0
A3  VERDICT two-planes PASS 2 buffers on planes 59,149 (bottom,top); stopped by SIGTERM or SIGINT during the hold, buffers released; precompose: no composition, the frames fit the planes
    TERM: exit=0 after commits=1; KILL: exit=137 after commits=1; both restarts VERDICT two-planes PASS
A4  VERDICT revoke PASS 60 frames on planes 59,149, then revoked: DeviceLost once, buffers 3,6 released; precompose: no composition, the frames fit the planes
A5  VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 61 commits latched before, 51 after the switch; 1920x1080@60 restored; precompose: no composition, the frames fit the planes
A6  VERDICT recovery PASS master loss reported as error:commit:Backend(Rejected) after 0 ms; no buffer held beyond the last latched frame (5,6); a new run latched 180 commits; precompose: no composition, the frames fit the planes
every run:  precompose: composed=none
            failed: <scenario>: not composed (no `composed N` with N >= 1 in the VERDICT line)
```

Run (b): the same `VERDICT` lines with `; max-compositions 2: no frame composed` appended, and the evidence line
`precompose: max-compositions=2 one=0 two=0` in every row (8 lines over A1-A6). Runs (c) and (d): as (a) and (b),
plus per run `trace: compose=0` and the second reason `failed: trace: compose=0 but the harness's records say `
(empty value: the `VERDICT` carries no `composed N`, so the runner has nothing to compare; it follows from the
`not composed` failure). The strict trace parse passed in every row, e.g. A2 `trace: commit=600 latched=600
released=1198 dropped=0 device_lost=0 lines=3599`, A4 `trace: commit=60 latched=60 released=120 dropped=0
device_lost=1 lines=365`.

## FILL row (runs (c) and (d))

`OUT/FILL/result.txt` of run (c), observed (2026-12-26, ssh):

```
SCENARIO precompose-fill FAIL
host_start=2026-12-26T16:48:09Z
host_end=2026-12-26T16:49:13Z
host_seconds=64
FILL: no start record in 10s, hook hold-start fired on the timeout
-- precompose-fill --source master
exit=0
VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (248832000 pixels); composed 0 frames (0 compositions); precompose: no composition, the frames fit the planes
precompose: composed=0
fill: frames=120 fills=120 composed=0 compositions=0
commits=121 latched=121
trace: compose=0 lines=845
failed: precompose-fill: not composed (no `composed N` with N >= 1 in the VERDICT line)
```

`OUT/FILL/result.txt` of run (d), observed (2026-12-26, ssh):

```
SCENARIO precompose-fill FAIL
host_start=2026-12-26T16:50:10Z
host_end=2026-12-26T16:51:10Z
host_seconds=60
FILL: no start record in 10s, hook hold-start fired on the timeout
-- precompose-fill --source master
exit=0
VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (248832000 pixels); composed 0 frames (0 compositions); precompose: no composition, the frames fit the planes; max-compositions 2: no frame composed
precompose: composed=0
precompose: max-compositions=2 one=0 two=0
fill: frames=120 fills=120 composed=0 compositions=0
commits=121 latched=121
trace: compose=0 lines=845
failed: precompose-fill: not composed (no `composed N` with N >= 1 in the VERDICT line)
```

The fill itself worked: 120 `fill ... result=ok` records, 120 `ev=fill` trace lines, every commit latched. The row
FAILs only because the spare and the overlay went to planes 59 and 149 and nothing was blended. The line `FILL: no
start record in 10s` is the runner's start wait (10 s, read from source) running out before the `hold step=precompose-fill` record,
which comes only after the 120 frames (about 60 s here, observed 2026-12-26, see the fill times below);
no `--hook` was given, so it had no effect on the result. inferred.

## Direct composing runs (e1, e2)

The runner has no option for a one-plane lease, so, as the harness-multi-fill item suggests for multi-plane
outputs, the fill row was also run directly on a kernel lease of the primary plane only (`--planes=` empty):
`lease_check leased_planes=59 engine_planes=59`, `plan step=precompose-fill layers=2 assigned=1 planes=59`.
These runs are not rows of `board-scenarios.sh`; they show the composed path on this board. observed (2026-12-26, ssh).

```
(e1) exit=0
precompose-fill frames=120 fills=120 fill_pixels=248832000 composed=120 compositions=120 planes_last=59
VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (248832000 pixels); composed 120 frames (120 compositions); composed 121 (layer 1 into layer 0, 62726400 pixels)
trace lines=967 failed=0
trace-check: TRACE commit 121, TRACE compose 121, TRACE fill 120

(e2) exit=0
precompose-fill frames=120 fills=120 fill_pixels=248832000 composed=120 compositions=120 planes_last=59
VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (248832000 pixels); composed 120 frames (120 compositions); composed 121 (layer 1 into layer 0, 62726400 pixels); max-compositions 2: 1 composition in 121 frames, 2 in 0 frames
trace lines=967 failed=0
trace-check: TRACE commit 121, TRACE compose 121, TRACE fill 120
```

`two=0` / `2 in 0 frames` is the expected outcome (inferred): the fill row has one engine-writable layer, so a frame
gets at most one composition. Each composed commit is a CPU-flattened framebuffer, **not hardware composition**.

## Trace: `ev=fill` before compose and commit

Trace counts (`drm-harness trace-check` on the board), observed (2026-12-26, ssh):

| Run | lines | commit | compose | fill | latched | released |
| --- | --- | --- | --- | --- | --- | --- |
| (c) FILL | 845 | 121 | 0 | 120 | 121 | 240 |
| (d) FILL | 845 | 121 | 0 | 120 | 121 | 240 |
| (e1) | 967 | 121 | 121 | 120 | — | — |
| (e2) | 967 | 121 | 121 | 120 | — | — |

Order check on the task machine (awk over the copied traces): in (c) and (d) every commit after the first
(120 each) is preceded by an `ev=fill` since the previous commit; in (e1) and (e2) every commit after the first is
preceded by an `ev=fill` and then an `ev=compose`, in that order (0 exceptions in each). All 120 fill lines in each
trace are `result=ok pixels=2073600`. observed (2026-12-26).

Excerpt of (e1) (one frame: Fill, Compose, Commit):

```
CETRACE v=1 ev=commit seq=6 t=13803606156384 at=33 out=94 result=ok sub=1
CETRACE v=1 ev=fill seq=7 t=13804029661515 at=184 spare=3 bg=2 result=ok pixels=2073600 blend_dur=0
CETRACE v=1 ev=check seq=8 t=13804030887563 at=609 out=94 n=1 assign=0:59:0:0:0,0,1920,1080:0,0,1920,1080 result=ok
CETRACE v=1 ev=validate seq=9 t=13804030906105 at=609 out=94 layers=2 n=1 assign=0:59:0:0:0,0,1920,1080:0,0,1920,1080 result=ok
CETRACE v=1 ev=released seq=10 t=13804172653083 at=609 buf=5 sub=-
CETRACE v=1 ev=compose seq=11 t=13804172814250 at=609 out=94 sub=2 dst=0 blended=1 pixels=518400 blend_dur=0
CETRACE v=1 ev=commit seq=12 t=13804172828334 at=609 out=94 result=ok sub=2
CETRACE v=1 ev=latched seq=13 t=13804189434637 at=768 out=94 sub=2
```

Excerpt of (c) (one frame: Fill, Commit, no compose):

```
CETRACE v=1 ev=commit seq=4 t=13586585872288 at=32 out=94 result=ok sub=1
CETRACE v=1 ev=fill seq=5 t=13587023809293 at=38 spare=3 bg=2 result=ok pixels=2073600 blend_dur=0
CETRACE v=1 ev=check seq=6 t=13587025081092 at=477 out=94 n=2 assign=0:59:0:0:0,0,1920,1080:0,0,1920,1080;1:149:2:1:0,0,960,540:480,270,960,540 result=ok
CETRACE v=1 ev=validate seq=7 t=13587025101176 at=477 out=94 layers=2 n=2 assign=0:59:0:0:0,0,1920,1080:0,0,1920,1080;1:149:2:1:0,0,960,540:480,270,960,540 result=ok
CETRACE v=1 ev=commit seq=8 t=13587025209885 at=477 out=94 result=ok sub=2
CETRACE v=1 ev=latched seq=9 t=13587035713153 at=488 out=94 sub=2
```

`blend_dur=0` on every `fill` and `compose` line although the harness measured hundreds of ms (below): the trace's
duration is taken from the engine clock (`at`, ms, set by the harness's `advance_time`), which does not move during
the blend. inferred from the `at` values.

Repository checks on the task machine, observed (2026-12-26):

- `scripts/trace-events.sh` on the four traces: (c) and (d) `validate=121 commit=121 latched=121 released=240
  dropped=0 other=242`; (e1) and (e2) `validate=121 commit=121 latched=121 released=241 dropped=0 other=363`;
  `SEEN validate,commit,latched,released`, `MISSING dropped` (no drops in these runs). Exit 0. The fill lines are
  counted under `other`.
- `scripts/check-trace-log.sh` on the raw traces: `fail ...:1: no "# date: YYYY-MM-DD" comment line` (the harness
  writes no header comments; the rule is for committed logs). On copies with a `# date: 2026-12-26` line and a
  `# board:` line prepended: `ok` for all four.
- `scripts/check-precompose-observed-page.sh` is not on the tip this page was written against; not run.

## Fill and blend times

Table 1: fill and blend times from the harness's records, 1920x1080 XR24 dumb buffers, observed 2026-12-26.
One run each; weston stopped; no CPU pinning; frequency not recorded.

| Run | fill spare 3, µs (min / median / max, n=60) | fill spare 4, µs (min / median / max, n=60) | blend (overlay 960x540 = 518400 pixels), µs (min / median / max) |
| --- | --- | --- | --- |
| (c) | 429645 / 429854 / 437815 | 580547 / 580804 / 584829 | — (not composed) |
| (d) | 426191 / 426459 / 431025 | 500780 / 500961 / 505199 | — (not composed) |
| (e1) | 423251 / 423480 / 427043 | 415998 / 416218 / 418067 | 141432 / 141702 / 142866 (n=121) |
| (e2) | 423294 / 423523 / 424089 | 416019 / 416209 / 416980 | 140642 / 141652 / 142242 (n=121) |

A full-screen fill (2073600 pixels) took 0.42-0.58 s here (observed 2026-12-26).
So a 120-frame fill run lasted about 60 s instead of 2 s at 60 Hz (observed 2026-12-26).
Why spare 4 was slower in (c) and (d) (on planes 59/149) but not in (e1)/(e2) was not investigated. These
are CPU blend times of the engine's portable blender into dumb (likely uncached) buffers, not a fill-cost
measurement in the sense of plan #492.
Commit times (observed 2026-12-26): (c)/(d) `commit_us` about 100-110 µs.
Commit times (observed 2026-12-26): (e1)/(e2) `commit_us` about 142000 µs, as the blend runs inside the commit.

## What the KVM picture showed

observed (2026-12-26, KVM). Screenshots through the NanoKVM on HDMI-A-1 during run (c)'s FILL step and run (e1):

- Run (c), first frame: blue full screen with a thin white edge and a centred red rectangle with a yellow edge
  (the live first frame).
- Run (c), about 20 s into the fill: green full screen with a white edge (the filled spare), the red rectangle with
  the yellow edge on top, and a vertical white band inside the red rectangle near its left edge.
- Run (e1), composed: the same green/red picture with the white band further right; on later screenshots the band
  was at other positions (sweeping across the rectangle).

This matches the harness's `expect=` text. The composed (e1) and the two-plane (c) pictures looked the same, as
expected: the picture cannot tell a flattened frame from a two-plane one; the log and trace can. The KVM capture lagged
behind the board by roughly one to two minutes: screenshots taken while rows A1-A6 ran still showed weston's grey
desktop (weston was already stopped), and screenshots taken right after weston was restarted still showed the
harness picture; weston's desktop appeared about two minutes later.

## Failures

All 24 row results of runs (a)-(d) are FAIL, and both FILL rows are FAIL, for the single reason `not composed`
(plus, in the traced runs, the dependent `trace: compose=0 but the harness's records say ` with no value). No harness
run failed, crashed or exited non-zero apart from the intended SIGKILL of A3 (`exit=137`). The logs are excerpted
above (`OUT/*/result.txt`); the full OUT directories stayed on the board's `/tmp` (tmpfs) and are not committed.

## Not done

- A composing run of rows A1-A6: the runner has no option for a one-plane lease (`--source kernel-lease --planes=`).
- A frame with two compositions: no current row has two engine-writable layers.
- `ce_fill_buffer` (C entry point): not exercised; these runs drive the Rust engine only.
- CPU frequency, pinning, repeat runs: not measured.
