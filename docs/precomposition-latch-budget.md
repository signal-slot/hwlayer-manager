# Pre-composition: the time a CPU blend has before the next latch

Written 2026-12-29. Host-only: from source and from figures already in this
repository. No board was run and no new timing is claimed.

[`precomposition-design.md`](precomposition-design.md) §9.4 compares the blend
with a whole 60 Hz frame and leaves out the latch window, the producer's frame
time and the time before the next latch. This page sets out that budget. The
blend figures are not repeated in full; see §9.1 to §9.4 there. The nearest
existing analysis is [`imx95-m7-frame-budget.md`](imx95-m7-frame-budget.md)
§3.2 (the inequality `P1 + P2 + P3 < T - latch lead`, i.MX95 M7, no
pre-composition); this page extends it with the blend and the cache
maintenance.

**A CPU blend is a timing only. It is not hardware composition and never counts
toward M1, M2 or M3. This page does not choose the M3-06 third target; that
stays the owner's decision.**

Tags: **observed <date>** (a bench or board page, linked), **read from source**
(file:line in this tree, or the named page's citation), **inferred**
(arithmetic or reasoning), **not measured**. Line numbers are those of the tree
this page was written against.

## 1. From "buffer ready" to the latch

*D* is the destination buffer (the producer's, engine-writable), *U1..Un* the
blended layers.

| # | Step | Where | Tag |
|---|---|---|---|
| 1 | The producer draws the whole of *D* (again for every frame: a blended buffer cannot be blended a second time). `begin_write` / `finish_write`, or `finish_write_pending` and later `readiness_signalled` | design §3.1, §5; `crates/composition-core/src/engine.rs:299`, `:307`, `:320`, `:347` | read from source |
| 2 | The client calls `commit_with_blender` (after `validate_with`) | `engine.rs:669` | read from source |
| 3 | The engine takes the backend's queued events, so that a latch that has arrived is recorded | `engine.rs:715` | read from source |
| 4 | `check_submit_with`: with a submission still pending and `replace_pending == false` (every profile today, see [`composition-drm-latch-path.md`](composition-drm-latch-path.md) §4) the commit returns `Busy` **here, before any blend** | `engine.rs:729`; `crates/composition-core/src/presentation.rs:826` | read from source |
| 5 | `check_compose`: *D* and every *Ui* ready (a pending readiness token refuses), *D* not already blended for another plan | `engine.rs:754`; `presentation.rs:478` | read from source |
| 6 | `Blender::blend`, synchronous, inside the commit call. **Cache or coherency work before the blend and after it belongs inside this call** (invalidate what a non-coherent master wrote; clean what the display will read) | `engine.rs:809`; design §6.1, §6.2 | read from source (the place); the need for each operation depends on the platform (inferred) |
| 7 | The engine marks *D* blended and releases *U1..Un* | `engine.rs:814`; design §5 | read from source |
| 8 | `backend.commit` hands the new state to the hardware | `engine.rs:859` | read from source |
| 9 | The latch: the hardware takes the new state at a frame boundary; the backend reports `Latched` | see §1.1 | per platform |

The consequence of step 4 (inferred): with today's `replace_pending == false`,
the blend for frame *k+1* cannot start until the latch of frame *k* has
happened **and** reached the engine, even if the buffers were ready earlier.
The budget therefore starts at the previous latch, not at "buffer ready".

### 1.1 What the blend and the latch are on each path

| Path | Cache / coherency work around the blend | Commit and latch | Tag |
|---|---|---|---|
| Linux, `DrmBlender` over DMA-BUF | `SYNC_START` on *D* and on each source, then `SYNC_END` (`crates/composition-drm/src/blend.rs:494`, `:511`, `:526`, `:532`) | `NONBLOCK \| PAGE_FLIP_EVENT` atomic commit (`crates/composition-drm/src/lib.rs:1421`, `:1423`); latch = the page-flip event (latch-path §3) | read from source |
| Linux, `DrmBlender` over dumb buffers (what the harness's `--precompose` binds, `tools/drm-harness/src/precompose.rs:288`) | no sync ioctl; the buffer is **mapped again for every blend** and unmapped after (`blend.rs:144`) | as above | read from source |
| RT1170, eLCDIF (Zephyr default), no engine backend exists | clean of the written rows after the blend; the bench times it as `blend+sync` (`tests/board/rt1170_blend_bench/src/main.c:291`, `:310`) | Zephyr `display_write` queues the next buffer address and waits for frame done ([`rt1170-rk055-frame-period-source.md`](rt1170-rk055-frame-period-source.md) §8) | read from source; a backend that does this is inferred |
| RT1170, LCDIFv2 (if switched), no engine backend exists | as above | shadow load, taken at the next VSYNC ([`rt1170-lcdifv2-source.md`](rt1170-lcdifv2-source.md) §4) | read from source (that page) |
| i.MX95 M7, DPU, no pre-composition backend | clean only, for a scanout-only CPU producer ([`imx95-m7-fb-cache.md`](imx95-m7-fb-cache.md)) | ExtDst0 shadow load; **where it falls in the frame is not established** ([`imx95-m7-latch-measure.md`](imx95-m7-latch-measure.md) §2) | read from source (those pages) |

## 2. The formula

Take the latch of frame *k* at time `L`, the next boundary at `L + T`. For the
blend of frame *k+1* to latch at `L + T`:

```
t_blend  <=  T - g - max(d, r) - e - m_pre - m_post - c
```

| Term | Meaning |
|---|---|
| `T` | frame period of the mode |
| `g` | latch window: how long before the boundary the new state must be in the hardware to be taken at it |
| `d` | delay from the latch to the engine learning of it (interrupt or event, wake-up, the client's poll) |
| `r` | time after `L` at which *D* and every *Ui* are ready |
| `e` | engine work in the client and in `commit` before the blend (planning, checks) |
| `m_pre` | invalidate, `SYNC_START`, mapping, before the blend |
| `m_post` | clean, `SYNC_END`, unmap, after the blend |
| `c` | from the blend's return until the hardware holds the new state (backend `commit` call plus any kernel work after it returns) |

(All inferred, from the sequence in §1.) The form of `r` depends on the
producer (inferred):

- **The producer draws into the buffer that the latch at `L` released** (two
  buffers, one CPU, serial): `r = d + p`, where `p` is the producer's time to
  redraw *D*. Then `max(d, r) = d + p`.
- **A buffer drawn in advance** (three or more, or the producer on another
  core or engine): `r` can be below `d`, and `p` drops out of this window.

To keep every refresh on **one** CPU, `p + e + m_pre + t_blend + m_post + c`
must also be at most `T`, however many buffers there are (inferred): the
producer redraws the whole of *D* each frame (design §3.1). If the inequality
fails the frame latches one or more periods later; the earlier picture stays on
screen (inferred; the drop and timeout events are in
[`trace-format.md`](trace-format.md)).

## 3. Status of each term

| Term | What exists | Status |
|---|---|---|
| `T`, Linux boards | 1920x1080@60.000: Pi 5, NanoPC-T6, STM32MP257F-DK, OK3572-C; Pi 4 1080x1080@60.069 (16.647 ms); X2 1920x1080@60 | observed: Pi 5 2026-11-29, Pi 4 2026-12-21, STM32 2026-12-29, OK3572 2026-12-29, T6 2026-12-29 ([`board-metrics.md`](board-metrics.md) "Setup per board"); X2 [2026-12-24](board-regression-armadillo-x2-precompose-2026-12-24.md) (A5 row). These are other sessions' modes, not re-read by the 2026-12-26 bench runs (inferred that they are the same) |
| `T`, RT1170 | 16.035 ms or 17.041 ms, 720x1280 | inferred from source ([RK055 page](rt1170-rk055-frame-period-source.md) §4); which one the hardware runs: not measured |
| `T`, i.MX95 M7 | about 16.67 ms | inferred ([frame budget](imx95-m7-frame-budget.md) §1); not measured |
| `g` | where the latch is taken is read from source for some controllers (§1.1); no duration | **not measured** on any board |
| `d` | none as a term. The committed "latched to released" figures are about one period and measure something else (the wait for the *next* latch) | **not measured** |
| `p` | none: no page times a producer redrawing a full frame into *D*. The bench holds its buffers fixed | **not measured** |
| `e` | `validate` call, median: OK3572-C 93.7 to 95.8 µs, STM32MP257F-DK 97.8 to 99.9 µs, NanoPC-T6 90.4 µs, AM62P 141.5 µs. Two-plane `m2scene` scene, no composition | observed: [OK3572 2026-12-14](observed/rk3572-ok3572-c-metrics-2026-12-14.md) and [2026-12-29](observed/rk3572-ok3572-c-metrics-2026-12-29.md), [STM32 2026-12-14](observed/stm32mp257-metrics-2026-12-14.md) and [2026-12-29](observed/stm32mp257-stm32mp257f-dk-metrics-2026-12-29.md), [T6 2026-12-29](observed/rk3588-nanopc-t6-metrics-2026-12-29.md), [AM62P 2026-12-14](observed/am62p-tidss-metrics-2026-12-14.md). A one-plane composed frame: not measured. MCU: not measured |
| `m_pre + m_post`, Linux DMA-BUF sync | inside the `blend+sync` figures; at most 0.5 % of the large blends (design §9.3) | observed (dates in §9.3); the cacheable-mapping case is not measured |
| `m` (mapping), Linux dumb buffers | the per-blend map and unmap of the harness path is not separated. X2 rows measured 123.7 to 124.3 ms through it against 122.9 ms scaled from the bench | observed 2026-12-24 (design §9.4); the difference as mapping cost is inferred and not separated |
| `m`, MCU clean and invalidate | the bench times the clean as `blend+sync`; no board run | **not measured** |
| `c` | `commit` call, median: OK3572-C 107.3 to 110.7 µs, STM32MP257F-DK 123.7 to 126.8 µs, NanoPC-T6 113.2 µs, AM62P 167.1 µs (same scene and pages as `e`). This is the call of `Engine::commit` in a scene without a blend | observed (dates as for `e`); the kernel's work after a nonblocking commit returns, and a composed frame: not measured |

The "commit to latched" figures (about 16 to 17 ms,
[`board-metrics.md`](board-metrics.md)) are **not** `c` or `g`: they include
the wait for the boundary (inferred).

## 4. Applied to the boards of §9.4: A1-A6 overlay, 518400 covered pixels

Overlay 960x540 on 1920x1080 ([overlay sizes](precompose-overlay-sizes-source.md);
read from source). `T - t_blend` is **what is left for all the open terms
together**, `g + max(d, r) + e + m_pre + m_post + c`, with the terms in §3.
The open terms are not filled in. A negative value means the blend alone
exceeds the period, so no value of the other terms (none can be negative) makes
it fit a single frame.

The `t_blend` values are design §9.4's (ns per covered pixel of the 1920x1080
opaque figures times 518400: **inferred** from observed numbers, mostly
2026-12-26; OK3572-C and Pi 4 mapped and heap are single runs of 2026-12-25).
The shadow plus copy values of the OK3572-C and the Pi 4 are not in the §9.4
table; they are scaled here the same way from §9.1a (143.2, 140.7 and 152.7
ns/px, observed 2026-12-27). Time in ms; all remainders inferred.

| board / core | `T` | mapped in place (`blend+sync`): `t_blend` / left | shadow plus copy: `t_blend` / left | heap blend only (not a scanout path): `t_blend` / left |
|---|---|---|---|---|
| Raspberry Pi 5, A76 | 16.667 | 110.2 / -93.5 | 33.2 / -16.5 | 4.3 / 12.4 |
| Armadillo-X2, A53 | 16.667 | 123.6 / -106.9 | 69.9 / -53.2 | 14.9 / 1.8 |
| NanoPC-T6, A76 | 16.667 | 146.8 / -130.1 | 39.8 / -23.1 | 4.7 / 12.0 |
| NanoPC-T6, A55 | 16.667 | 106.8 / -90.1 | 57.4 / -40.7 | 12.8 / 3.9 |
| STM32MP257F-DK, A35 | 16.667 | 186.2 / -169.5 | 92.2 / -75.5 | 23.2 / -6.5 |
| OK3572-C, A53 | 16.667 | 148.1 / -131.4 | 74.2 / -57.5 | 11.5 / 5.2 |
| OK3572-C, A73 | 16.667 | 168.3 / -151.6 | 72.9 / -56.2 | 10.4 / 6.3 |
| Raspberry Pi 4, A72 (bench output was 1080x1080; scaled by ns/px, its sink offers no 1920x1080) | 16.647 | 122.1 / -105.5 | 79.2 / -62.6 | 9.2 / 7.4 |
| RT1170, cm7 (see §5) | 16.035 or 17.041 | **not measured** | **not measured** | **not measured** |

So the in-place mapped blend and the shadow path do not fit this window on any
board in this table that has a figure, whatever `g`, `d`, `p`, `e` and `c` turn out to be
(inferred). The heap column leaves room on seven of the eight Linux rows (not the A35), but a
heap result still has to reach the scanout buffer, which that column does not
include.

**Shadow with the overlay in cacheable memory** (`shadow-heapsrc`, design
Table 9.1c, scaled by 1/4; observed 2026-12-27, scaling inferred). For the
boards of this table that ran it: X2 about 15.8 ms (0.9 left), T6 A76 about
5.3 ms (11.4 left), T6 A55 about 12.8 ms (3.9 left). It assumes the shadow
already holds the base. The producer redraws *D* every frame, so the shadow has
to be refreshed from it under the overlay (inferred). Adding `shadow-refresh`
of the same area (X2 about 14.9 ms, A76 2.2 ms, A55 11.8 ms; same table and
scaling) gives about 30.7, 7.5 and 24.6 ms, so among the boards of this table
**only the T6 A76 would leave room, about 9.2 ms** (inferred: a sum of
separately timed runs; no pipeline that does both in one frame has been
measured).

Table 9.1c also measures both paths on the Luna SL1680 (A73 cpu3,
`schedutil`, governor not pinned; observed 2026-12-29), which is not in the
§9.4 table. Scaled the same way (inferred): `shadow-heapsrc` about 11.4 ms (5.2
left) and `shadow-refresh` about 4.5 ms, together about 15.9 ms, which leaves
only about **0.7 ms** of 16.667 ms for all the open terms (its mode is
1920x1080@60.000, observed 2026-12-29,
[`board-metrics.md`](board-metrics.md)).

This route needs the producer's overlay in cacheable memory. The Pi 5, the A35,
the OK3572-C, the Pi 4 and the AM62P were not run with these paths (design §9,
"Not measured, still"), and the i.MX 8M Nano EVK has only the mapped path
(design §9.1).

## 5. RT1170 cm7

| Case | `T` | Blend and clean | Left for the open terms | Tag |
|---|---|---|---|---|
| RK055 panel, devicetree clock | 16.035 ms | not measured | not measured | `T` inferred from source; rest **not measured** |
| RK055 panel, root divider 9 | 17.041 ms | not measured | not measured | `T` inferred from source; rest **not measured** |

The panel is 720x1280, so the A1-A6 overlay scaled to it would be 360x640,
230400 pixels, not 518400 (inferred from the (w/2) x (h/2) rule). Which panel
and which clock the farm board has are board facts, not taken from this page.
The RK055 page's other caveat applies: its shield scans out RGB565 by default,
while the blend works on 32-bit pixels (read from source there, §6).

## 6. Measurements that would close the open terms, in order of value

The order is a judgement (inferred). All are **not measured** today.

1. **`t_blend` and the clean (`blend`, `blend+sync`) on the RT1170**, at the
   A1-A6 size for both outputs. No MCU blend figure exists, and this one says
   whether the other terms matter there at all. It is the board run of plan #490;
   the bench does not yet have the (w/2) x (h/2) case.
2. **A one-frame pipeline on a Linux board: shadow refresh, blend into the
   shadow with a cacheable overlay, copy**, timed together. Of the routes above
   that end in the scanout buffer and include the refresh, this is the one with
   room left, on the T6 A76 and barely on the SL1680, and only as a sum of
   separate runs.
3. **`p`: the producer's full redraw of *D*** (into the mapped buffer and into
   cacheable memory). It is the term that can be large on every board, and no
   page has it.
4. **`g`: the latch window.** On one target, issue a commit at known offsets
   before the boundary and record which boundary latches it (from the page-flip
   time, or on an MCU the vsync interrupt and DWT). On the RT1170 the same run
   gives `T`, settling 16.035 against 17.041 ms.
5. **`c` for a composed one-plane frame**, including the time from the commit
   call to the hardware write (a kernel trace on Linux).
6. **`d`**: from the flip time (`tev`) to the client's `commit` call for the
   next frame, from the existing trace fields on a paced scene.
7. **`e` and the mapping part of `m`**, on the composed path (map and unmap per
   blend against a mapping held open). Small against a 16.7 ms window on the
   figures in §3 (inferred).

Where the mapped or shadow remainder is already negative, items 3 to 7 do not
change the verdict for one refresh; they matter for heap-like or cacheable
paths, and for how many refreshes a late blend costs.
