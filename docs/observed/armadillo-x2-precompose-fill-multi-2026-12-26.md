# Armadillo-X2: precompose fill and multi rows, A1-A6 with --precompose, observed 2026-12-26

`scripts/board-scenarios.sh` with `--precompose`, `--max-compositions 2` and the stopped-producer row
`--precompose-fill` on the Armadillo-X2 (i.MX8M Plus, 4x Cortex-A53, LCDIFv3, HDMI to a 1920x1080 capture sink).
Plan #497, item `board-armadillo-x2` (optional board, free when the item started).

Tags: **observed 2026-12-26**, **non-milestone CPU blend**, **not hardware composition**. Every composed frame and
every fill here is a CPU write into a mapped dumb buffer. Nothing on this page counts toward M1, M2 or M3, and no
M1-M3 claim is made.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Commit | `main` 3eb081dc0143 (includes the `Fill` trace event, the harness `--max-compositions` opt-in and the `precompose-fill` row) | observed 2026-12-26 |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (aarch64-unknown-linux-musl, static, rust-lld); sha256 `b858c2ca…eac0de`, equal on the host and on the board | observed 2026-12-26 |
| Board | kernel `6.12.105-0-at`; devicetree compatible `atmark,yakushima-es1 fsl,imx8mp`; 4 CPUs; cpufreq governor `ondemand` | observed 2026-12-26 |
| Preflight | `linux-board-preflight.sh --harness ./drm-harness`: `cards=card0,card1`, `connector.card1-HDMI-A-1=connected modes=15`, `connector.card1-LVDS-1=disconnected`, `connected_connectors=1`, `display_unit=none`, `harness=ok scenarios=modeset,recovery`, `VERDICT=ok` (exit 0) | observed 2026-12-26 |
| DRM card | `/dev/dri/card1` (driver `imx-drm`), HDMI-A-1, 1920x1080@60; one plane (35) on CRTC 37 | observed 2026-12-26 |
| Display client | none: no compositor service, no container running, nothing held `card1`; nothing stopped, nothing to restore | observed 2026-12-26 |
| Scratch | a directory under the board's tmpfs `/tmp`, removed after the runs; no install, reboot, module load or setting change | observed 2026-12-26 |

## Commands

Run on the board from the scratch directory, one after the other (`--out` and `--device /dev/dri/card1` added to each):

| Run | Command | UTC start-end | Exit |
| --- | --- | --- | --- |
| (a) | `board-scenarios.sh --precompose ./drm-harness` | 18:17:06-18:19:12 | 0 |
| (b) | `board-scenarios.sh --precompose --max-compositions 2 ./drm-harness` | 18:19:26-18:21:32 | 0 |
| (c) | `board-scenarios.sh --precompose --precompose-fill --fill-frames 120 --trace ./drm-harness` | 18:21:54-18:25:20 | 0 |
| (d) | `board-scenarios.sh --precompose --max-compositions 2 --precompose-fill --fill-frames 120 --trace ./drm-harness` | 18:25:34-18:29:00 | 0 |

No `--hook` was given; the KVM pictures below were taken by hand during the runs.

## Verdict lines

Every row of every run passed. Runner lines:

```
(a) A1 startup PASS host_start=2026-12-26T18:17:06Z host_end=2026-12-26T18:17:12Z host_seconds=6
(a) A2 steady-state PASS host_start=2026-12-26T18:17:12Z host_end=2026-12-26T18:18:33Z host_seconds=81
(a) A3 stop-restart PASS host_start=2026-12-26T18:18:33Z host_end=2026-12-26T18:18:52Z host_seconds=19
(a) A4 lease-loss PASS host_start=2026-12-26T18:18:52Z host_end=2026-12-26T18:19:03Z host_seconds=11
(a) A5 modeset PASS host_start=2026-12-26T18:19:03Z host_end=2026-12-26T18:19:05Z host_seconds=2
(a) A6 display-recovery PASS host_start=2026-12-26T18:19:05Z host_end=2026-12-26T18:19:12Z host_seconds=7
(b) A1 startup PASS host_start=2026-12-26T18:19:26Z host_end=2026-12-26T18:19:32Z host_seconds=6
(b) A2 steady-state PASS host_start=2026-12-26T18:19:32Z host_end=2026-12-26T18:20:53Z host_seconds=81
(b) A3 stop-restart PASS host_start=2026-12-26T18:20:53Z host_end=2026-12-26T18:21:12Z host_seconds=19
(b) A4 lease-loss PASS host_start=2026-12-26T18:21:12Z host_end=2026-12-26T18:21:23Z host_seconds=11
(b) A5 modeset PASS host_start=2026-12-26T18:21:23Z host_end=2026-12-26T18:21:26Z host_seconds=3
(b) A6 display-recovery PASS host_start=2026-12-26T18:21:26Z host_end=2026-12-26T18:21:32Z host_seconds=6
(c) A1 startup PASS host_start=2026-12-26T18:21:54Z host_end=2026-12-26T18:22:01Z host_seconds=7
(c) A2 steady-state PASS host_start=2026-12-26T18:22:01Z host_end=2026-12-26T18:23:21Z host_seconds=80
(c) A3 stop-restart PASS host_start=2026-12-26T18:23:21Z host_end=2026-12-26T18:23:41Z host_seconds=20
(c) A4 lease-loss PASS host_start=2026-12-26T18:23:41Z host_end=2026-12-26T18:23:52Z host_seconds=11
(c) A5 modeset PASS host_start=2026-12-26T18:23:52Z host_end=2026-12-26T18:23:54Z host_seconds=2
(c) A6 display-recovery PASS host_start=2026-12-26T18:23:54Z host_end=2026-12-26T18:24:01Z host_seconds=7
(c) FILL precompose-fill PASS host_start=2026-12-26T18:24:01Z host_end=2026-12-26T18:25:20Z host_seconds=79
(d) A1 startup PASS host_start=2026-12-26T18:25:34Z host_end=2026-12-26T18:25:41Z host_seconds=7
(d) A2 steady-state PASS host_start=2026-12-26T18:25:41Z host_end=2026-12-26T18:27:01Z host_seconds=80
(d) A3 stop-restart PASS host_start=2026-12-26T18:27:01Z host_end=2026-12-26T18:27:21Z host_seconds=20
(d) A4 lease-loss PASS host_start=2026-12-26T18:27:21Z host_end=2026-12-26T18:27:32Z host_seconds=11
(d) A5 modeset PASS host_start=2026-12-26T18:27:32Z host_end=2026-12-26T18:27:34Z host_seconds=2
(d) A6 display-recovery PASS host_start=2026-12-26T18:27:34Z host_end=2026-12-26T18:27:41Z host_seconds=7
(d) FILL precompose-fill PASS host_start=2026-12-26T18:27:41Z host_end=2026-12-26T18:29:00Z host_seconds=79
```

Harness VERDICT lines of run (d) (run (b) printed the same, with 4189 missed vblanks in A2; runs (a) and (c) the same
without the `max-compositions 2:` note, 4187 missed vblanks in A2):

```
VERDICT two-planes PASS 2 buffers on planes 35 (bottom,top); composed 1 (layer 1 into layer 0, 518400 pixels); max-compositions 2: 1 composition in 1 frames, 2 in 0 frames
VERDICT rotate PASS 600 frames, 3 buffers per plane, 1199 releases in order, 0 dropped, 4186 missed vblanks; composed 600 (layer 1 into layer 0, 311040000 pixels); max-compositions 2: 1 composition in 600 frames, 2 in 0 frames
VERDICT two-planes PASS 2 buffers on planes 35 (bottom,top); stopped by SIGTERM or SIGINT during the hold, buffers released; composed 1 (layer 1 into layer 0, 518400 pixels); max-compositions 2: 1 composition in 1 frames, 2 in 0 frames
VERDICT revoke PASS 60 frames on planes 35, then revoked: DeviceLost once, buffers 3 released; composed 60 (layer 1 into layer 0, 31104000 pixels); max-compositions 2: 1 composition in 60 frames, 2 in 0 frames
VERDICT modeset PASS 1920x1080@60 -> 1920x1080@50: 8 commits latched before, 8 after the switch; 1920x1080@60 restored; composed 16 (layer 1 into layer 0, 8294400 pixels); max-compositions 2: 1 composition in 16 frames, 2 in 0 frames
VERDICT recovery PASS master loss reported as error:validate:Backend(Platform(13)) after 0 ms; no buffer held beyond the last latched frame (5); a new run latched 23 commits; composed 46 (layer 1 into layer 0, 23846400 pixels); max-compositions 2: 1 composition in 46 frames, 2 in 0 frames
VERDICT precompose-fill PASS stopped producer: 120 frames from filled spares 3,4 (background 2); fills 120 (248832000 pixels); composed 120 frames (120 compositions); composed 121 (layer 1 into layer 0, 62726400 pixels); max-compositions 2: 1 composition in 121 frames, 2 in 0 frames
```

The X2's output has one plane, so every `--precompose` run over `--source master` composed (the two-or-more-plane
"not composed" case of docs/board-scenarios.md §6.5 does not arise here).

## Evidence lines

`precompose:` lines (the same in all four runs; `max-compositions=` only in (b) and (d)):

| Row | `precompose: composed=` | `precompose: max-compositions=2 one= two=` ((b), (d)) | `trace: compose=` ((c), (d)) |
| --- | --- | --- | --- |
| A1 master / kernel-lease | 1 / 1 | one=1 two=0 / one=1 two=0 | 1 / 1 |
| A2 | 600 (`composed=600 blend_releases=600`) | one=600 two=0 | 600 |
| A3 TERM, restart; KILL, restart | 1, 1; -, 1 | one=1 two=0 for each run with a VERDICT | 1 per run |
| A4 | 60 | one=60 two=0 | 60 |
| A5 | 16 | not printed (see Failures and gaps) | 16 |
| A6 | 46 | one=46 two=0 | 46 |
| FILL | 121 | (d): one=121 two=0 | 121 |

`fill:` evidence lines of the FILL row:

```
(c) fill: frames=120 fills=120 composed=120 compositions=120
(c) commits=121 latched=121
(c) trace: compose=121 lines=967
(d) precompose: max-compositions=2 one=121 two=0
(d) fill: frames=120 fills=120 composed=120 compositions=120
(d) commits=121 latched=121
(d) trace: compose=121 lines=967
```

`drm-harness trace-check` of the FILL trace, both runs: `TRACE lines 967`, `TRACE commit 121`, `TRACE commit_ok 121`,
`TRACE compose 121`, `TRACE fill 120`, `TRACE latched 121`, `TRACE released 241`, `TRACE dropped 0`,
`TRACE device_lost 0`; the harness's `trace lines=967 failed=0`. So the trace holds one `ev=fill` line per
`fill_buffer` call (120 = fills). Each frame of the row is recorded as `fill`, then `check`, `validate`, `released`,
`compose`, `latched`, `commit`, for example:

```
CETRACE v=1 ev=fill seq=7 t=... at=156 spare=3 bg=2 result=ok pixels=2073600 blend_dur=0
CETRACE v=1 ev=compose seq=11 t=... at=657 out=37 sub=2 dst=0 blended=1 pixels=518400 blend_dur=0
```

Fill cost, from the harness's `fill ... fill_us=` records (one full 1920x1080 copy into a mapped dumb buffer per frame):
run (c) min 496.7 ms, median 497.8 ms, max 508.1 ms; run (d) min 496.7 ms, median 497.9 ms, max 503.9 ms (120 fills each).
The overlay blend of the same frames took about 125 ms (`blend_us=` 124488-126516 in the samples read). That is about
0.63 s per frame, which is why each FILL row took 79 s for 120 frames. It agrees with the mapped-buffer cost of
[`precompose-bench-armadillo-x2-2026-12-25.md`](precompose-bench-armadillo-x2-2026-12-25.md) (237 ns per pixel). These
figures come from one run each and are not a benchmark.

## Picture (HDMI capture through the board's KVM, 1920x1080)

- During the FILL row of run (c), three screenshots a few seconds apart: a green full screen with a thin white edge,
  a red rectangle with a yellow edge in the centre (about x 480-1440, y 270-810), and a white vertical band about 32 px
  wide inside the red rectangle. The band moved from x≈600 to x≈704 between two screenshots. This matches the row's
  `step ... expect=` text ("green with white edge (the filled spares) under the red rectangle, a white band sweeping
  across it"). — observed.
- During the FILL row of run (d), the same picture, with the band at x≈776 and then at x≈880 (after the run, see
  below). — observed.
- The one-frame first picture of the row (blue full screen with white edge, red rectangle with yellow edge) was not
  caught. A screenshot taken around the A6-to-FILL change of run (c) showed a blue screen with no white edge, a white
  vertical band at the screen centre, and the red rectangle without a yellow edge, with its own white band near the
  left. That screenshot is not attributed to a specific frame. — observed, not attributed.
- After run (d) the harness's last frame (green, band at x≈880) stayed on HDMI. Before the runs the screen showed the
  Linux framebuffer console (boot log). Nothing was done to bring the console back. — observed.

## Failures and gaps

- No row failed in any of the four runs.
- `two=0` everywhere: rows A1-A6 and FILL have one engine-writable layer, so `--max-compositions 2` never produced a
  frame with two compositions. This was expected (see docs/precomposition-q10-multi.md). It shows the opt-in is
  accepted and reported on this board, not that two compositions per frame work on it.
- Row A5 with `--max-compositions 2`: its result has no `precompose: max-compositions=2 ...` evidence line, although
  the harness VERDICT carries the `max-compositions 2:` note. `row_a5` in `scripts/board-scenarios.sh` calls
  `check_composed` but not `check_max_comp`, so the runner does not check that note on A5. This is a runner gap, not
  a board failure. — read from source.
- In the trace, `ev=fill` has `blend_dur=0`, and so does `ev=compose`. The engine's trace time is the time last given
  to `advance_time`, and the harness does not advance it within a frame. The harness's own `fill_us=` is the measured
  cost. — observed (values), read from the trace-fill notes (cause).
- FILL result note `FILL: no start record in 10s, hook hold-start fired on the timeout`: the row's 120 frames take
  about 76 s before its `hold` record. No hook was set, so this is only a note.
- Not measured: temperature, CPU clock during the runs, a picture of every A row.
