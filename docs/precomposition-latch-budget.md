# Pre-composition: the time a CPU blend has before the next latch

Written 2026-12-29. Host-only: from source and from figures already in this
repository. No board was run and no new timing is claimed. Section 4 was updated
with the one-frame figures of the 2026-12-30 and 2026-12-31 bench pages it links.

[`precomposition-design.md`](precomposition-design.md) §9.4 compares the blend
with a whole 60 Hz frame (read from source, that section) and leaves out the latch window, the producer's frame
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
this page was written against; those into the RT1170 bench's `src/main.c` were
updated on 2026-12-30.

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
| RT1170, eLCDIF (Zephyr default), no engine backend exists | clean of the written rows after the blend; the bench times it as `blend+sync` (`tests/board/rt1170_blend_bench/src/main.c:360`, `:379`) | Zephyr `display_write` queues the next buffer address and waits for frame done ([`rt1170-rk055-frame-period-source.md`](rt1170-rk055-frame-period-source.md) §8) | read from source; a backend that does this is inferred |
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
| `m_pre + m_post`, Linux DMA-BUF sync | inside the `blend+sync` figures. `blend+sync` minus `blend` at 1920x1080, all three kinds, over the sessions with two or more runs on the eight boards that have both lines (ten core types): -0.5 to +1.5 % of `blend`, the largest on the OK3572-C A73 (`premul25`, 334.736 to 339.786 ms, [2026-12-28](observed/precompose-bench-ok3572-c-2026-12-28.md)). Above 0.1 % only on the T6 A76 and the OK3572-C, where each difference is smaller than the run-to-run spread of its session; the OK3572-C ones are all positive, so a small cost there is not excluded. | observed 2026-12-26 to 2026-12-30 (the bench pages' raw logs); differences and percentages inferred; the cacheable-mapping case is not measured |
| `m` (mapping), Linux dumb buffers | the bench's `map-unmap` line, nine cores of seven boards: 0.095 to 2.47 ms with a 960x540 overlay (0.6 to 14.8 % of 16.667 ms), 0.127 to 3.92 ms with a 1920x1080 overlay (0.8 to 23.5 %); limits in §6 item 7. X2 rows measured 123.7 to 124.3 ms through the harness path against 122.9 ms scaled from the bench; the X2 `map-unmap` at 960x540, 0.20 ms, is too small to explain that difference | `map-unmap`: observed 2026-12-30 ([Pi 5](observed/precompose-bench-map-direct-rpi5-2026-12-30.md), [OK3572-C](observed/precompose-bench-map-direct-ok3572-c-2026-12-30.md), [Pi 4](observed/precompose-bench-map-direct-rpi4-2026-12-30.md), [AM62P](observed/precompose-bench-map-direct-verdin-am62p-2026-12-30.md), [X2](observed/precompose-bench-map-direct-armadillo-x2-2026-12-30.md), [T6](observed/precompose-bench-map-direct-nanopc-t6-2026-12-30.md), [SL1680](observed/precompose-bench-map-direct-sl1680-2026-12-30.md)), in the bench and **not in a presented frame**; X2 rows: observed 2026-12-24 (design §9.4); shares and the X2 comparison inferred. Inside a composed frame: **not measured** |
| `m`, MCU clean and invalidate | the bench times the clean as `blend+sync`; no board run | **not measured** |
| `c` | `commit` call, median: OK3572-C 107.3 to 110.7 µs, STM32MP257F-DK 123.7 to 126.8 µs, NanoPC-T6 113.2 µs, AM62P 167.1 µs (same scene and pages as `e`). This is the call of `Engine::commit` in a scene without a blend | observed (dates as for `e`); the kernel's work after a nonblocking commit returns, and a composed frame: not measured |

The "commit to latched" figures (about 16 to 17 ms, observed 2026-11-28 to
2026-12-30, [`board-metrics.md`](board-metrics.md)) are **not** `c` or `g`: they include
the wait for the boundary (inferred).

## 4. Applied to the boards of §9.4: A1-A6 overlay, 518400 covered pixels

Overlay 960x540 on 1920x1080 ([overlay sizes](precompose-overlay-sizes-source.md);
read from source). `T - t_blend` is **what is left for all the open terms
together**, `g + max(d, r) + e + m_pre + m_post + c`, with the terms in §3.
The open terms are not filled in. A negative value means the blend alone
exceeds the period, so no value of the other terms (none can be negative) makes
it fit a single frame.

A `t_blend` value with a link is a median timed directly at 960x540 `opaque`
(**observed** on the date shown). A value without a link is **inferred**: ns per
covered pixel of the 1920x1080 opaque figures times 518400, as in design §9.4,
mostly from 2026-12-26; the OK3572-C and Pi 4 heap values are from single runs of
2026-12-25. Time in ms; all remainders inferred.
None of these paths includes a refresh of the shadow; the one-frame table below
does. The linked values are under the `performance` governor, except on the Pi 4
(`ondemand`).

| board / core | `T` | mapped in place (`blend+sync`): `t_blend` / left | shadow plus copy: `t_blend` / left | heap blend only (not a scanout path): `t_blend` / left |
|---|---|---|---|---|
| Raspberry Pi 5, A76 | 16.667 | 98.113 / -81.4 ([observed 2026-12-30](observed/precompose-bench-fit-bounds-rpi5-2026-12-30.md)) | 33.084 / -16.4 ([observed 2026-12-30](observed/precompose-bench-rpi5-2026-12-30.md)) | 4.3 / 12.3 |
| Armadillo-X2, A53 | 16.667 | 122.012 / -105.3 ([observed 2026-12-30](observed/precompose-bench-fit-bounds-armadillo-x2-2026-12-30.md)) | 70.252 / -53.6 ([observed 2026-12-30](observed/precompose-bench-armadillo-x2-2026-12-30.md)) | 14.9 / 1.7 |
| NanoPC-T6, A76 | 16.667 | 138.705 / -122.0 ([observed 2026-12-30](observed/precompose-bench-fit-bounds-nanopc-t6-2026-12-30.md)) | 40.342 / -23.7 ([observed 2026-12-30](observed/precompose-bench-nanopc-t6-2026-12-30.md)) | 4.7 / 11.9 |
| NanoPC-T6, A55 | 16.667 | 108.595 / -91.9 ([observed 2026-12-30](observed/precompose-bench-fit-bounds-nanopc-t6-2026-12-30.md)) | 58.929 / -42.3 ([observed 2026-12-30](observed/precompose-bench-nanopc-t6-2026-12-30.md)) | 12.8 / 3.8 |
| STM32MP257F-DK, A35 | 16.667 | 186.2 / -169.6 | 92.2 / -75.5 | 23.2 / -6.5 |
| OK3572-C, A53 | 16.667 | 146.734 / -130.1 ([observed 2026-12-30](observed/precompose-bench-fit-bounds-ok3572-c-2026-12-30.md)) | 74.484 / -57.8 ([observed 2026-12-30](observed/precompose-bench-ok3572-c-2026-12-30.md)) | 11.5 / 5.2 |
| OK3572-C, A73 | 16.667 | 141.965 / -125.3 ([observed 2026-12-30](observed/precompose-bench-fit-bounds-ok3572-c-2026-12-30.md)) | 72.910 / -56.2 ([observed 2026-12-30](observed/precompose-bench-ok3572-c-2026-12-30.md)) | 10.4 / 6.3 |
| Raspberry Pi 4, A72 (bench output 1080x1080, where 960x540 is not clipped; its sink offers no 1920x1080; heap scaled by ns/px; mapped: 1920x1080 buffers, `ondemand`, **not displayed**) | 16.647 | 107.292 / -90.6 ([observed 2026-12-30](observed/precompose-bench-fit-bounds-rpi4-2026-12-30.md), full-size buffers) | 78.673 / -62.0 ([observed 2026-12-30](observed/precompose-bench-rpi4-2026-12-30.md), `ondemand`) | 9.2 / 7.5 |
| RT1170, cm7 (see §5) | 16.035 or 17.041 | **not measured** | **not measured** | **not measured** |

So the in-place mapped blend and the shadow path do not fit this window on any
board in this table that has a figure, whatever `g`, `d`, `p`, `e` and `c` turn out to be
(inferred). The heap column leaves room on seven of the eight Linux rows (not the A35), but a
heap result still has to reach the scanout buffer, which that column does not
include.

Where the measured values differ from the scaled ones this table held before
(inferred): the in-place blend is 16 % lower on the OK3572-C A73, 11 % lower on
the Pi 5, 5.5 % lower on the T6 A76 and 12 % lower on the Pi 4 (measured with
full-size buffers), and within 2 % on the X2, the T6 A55 and the OK3572-C A53.
Shadow plus copy is 2.7 % higher on the T6 A55 and within 1.5 %
on the others. No sign of a remainder changes. A scaled in-place value that is
left can be off by as much.

**One frame, timed directly: refresh, blend and copy.** The bench's one-frame
path refreshes the overlay's rectangle of a heap shadow from a mapped, unblended
base, blends into the shadow and copies the rectangle to the mapped buffer, in
one timed iteration (design Table 9.1e). The values are medians for 960x540
`opaque`, 100 iterations per run, 5 runs (6 on the X2 and the T6), all observed
2026-12-30; "left" (`T` minus the total), the fits and the differences are
inferred. The governor is `performance` unless the row says otherwise. 960x540
is not clipped on any output here; the 1920x1080 cases of the Pi 4 at 1080x1080
and of the AM62P at 1024x600 are, and are not used. "Repeat" is the same case in
the fit-bounds session of the same day (5 runs). The last difference sets the total
against a quarter of the 1920x1080 total of the same runs, the scaling this page
would otherwise use. Time in ms.

| board / core | `T` | mapped overlay: total / left | heap overlay: total / left | heap overlay: largest single iteration | repeat: mapped / heap | against the scaled total, mapped / heap (%) | page |
|---|---|---|---|---|---|---|---|
| Raspberry Pi 5, A76 | 16.667 | 34.374 / -17.7 | 6.031 / 10.6 | 6.616 | 34.367 / 6.033 ([observed 2026-12-30](observed/precompose-bench-fit-bounds-rpi5-2026-12-30.md)) | -0.2 / +1.6 | [observed 2026-12-30](observed/precompose-bench-rpi5-2026-12-30.md) |
| OK3572-C, A53, Weston running | 16.667 | 90.773 / -74.1 | 29.393 / -12.7 | 29.940 | 90.726 / 29.321 ([observed 2026-12-30](observed/precompose-bench-fit-bounds-ok3572-c-2026-12-30.md)) | +0.7 / +3.5 | [observed 2026-12-30](observed/precompose-bench-ok3572-c-2026-12-30.md) |
| OK3572-C, A73, Weston running | 16.667 | 77.488 / -60.8 | 14.946 / 1.7 | 15.302 (repeat: 15.986) | 77.207 / 15.553 ([observed 2026-12-30](observed/precompose-bench-fit-bounds-ok3572-c-2026-12-30.md)) | +0.5 / +3.4 | [observed 2026-12-30](observed/precompose-bench-ok3572-c-2026-12-30.md) |
| Armadillo-X2, A53, unpinned | 16.667 | 85.068 / -68.4 | 30.961 / -14.3 | 32.020 | 84.400 / 30.592 ([observed 2026-12-30](observed/precompose-bench-fit-bounds-armadillo-x2-2026-12-30.md)) | +0.5 / +1.5 | [observed 2026-12-30](observed/precompose-bench-armadillo-x2-2026-12-30.md) |
| NanoPC-T6, A76 | 16.667 | 42.618 / -26.0 | 7.742 / 8.9 | 9.070 | 42.697 / 7.650 ([observed 2026-12-30](observed/precompose-bench-fit-bounds-nanopc-t6-2026-12-30.md)) | -4.4 / +3.4 | [observed 2026-12-30](observed/precompose-bench-nanopc-t6-2026-12-30.md) |
| NanoPC-T6, A55 | 16.667 | 70.439 / -53.8 | 25.156 / -8.5 | 34.769 | 70.170 / 25.034 ([observed 2026-12-30](observed/precompose-bench-fit-bounds-nanopc-t6-2026-12-30.md)) | +0.4 / +1.4 | [observed 2026-12-30](observed/precompose-bench-nanopc-t6-2026-12-30.md) |
| Raspberry Pi 4, A72, `ondemand`; 1920x1080 buffers, **not displayed** | 16.667 (what-if) | 82.506 / -65.8 | 14.390 / 2.3 | 17.057, **over `T`** in 1 of 5 runs (repeat: 16.485) | 82.627 / 14.478 ([observed 2026-12-30](observed/precompose-bench-fit-bounds-rpi4-2026-12-30.md)) | +0.5 / +2.0 | [observed 2026-12-30](observed/precompose-bench-rpi4-2026-12-30.md) |
| Raspberry Pi 4, A72, `ondemand`; 1080x1080 output | 16.647 | 82.743 / -66.1 | 14.567 / 2.1 | 16.635 | none | n/a (its 1920x1080 case is clipped) | [observed 2026-12-30](observed/precompose-bench-rpi4-2026-12-30.md) |
| Verdin AM62P, A53, display demo on the other cores; 1920x1080 buffers, **not displayed** | 16.667 (what-if) | 127.214 / -110.5 | 41.963 / -25.3 | 45.166 | none | +0.7 / +2.9 | [observed 2026-12-30](observed/precompose-bench-verdin-am62p-2026-12-30.md) |
| Verdin AM62P, A53, same load; 1024x600 panel | 16.994 | 125.906 / -108.9 | 41.399 / -24.4 | 44.284 | none | n/a (its 1920x1080 case is clipped) | [observed 2026-12-30](observed/precompose-bench-verdin-am62p-2026-12-30.md) |
| Luna SL1680, A73, `schedutil` | 16.667 | 75.581 / -58.9 | 15.713 / 0.95 | 16.631 (repeat: 17.234, **over `T`** in 2 of 5 runs) | 75.762 / 15.873 ([observed 2026-12-30](observed/precompose-bench-fit-bounds-sl1680-2026-12-30.md)) | -0.1 / -0.5 | [observed 2026-12-30](observed/precompose-bench-sl1680-2026-12-30.md) |

**The total contains no commit, latch wait, producer or mapping cost**, so a
positive remainder says that the blend alone fits, not that a frame can be
presented in time. It has to hold all the open terms of §3, among them `g`, `d`
and `p`, which are not measured. (inferred)

- **Mapped overlay:** the blend alone does not fit on any of the nine cores; it
  takes 2.1 to 7.6 times the period.
- **Heap overlay:** the blend alone fits by median on five of the nine cores. The
  T6 A76 (8.9 ms left) and the Pi 5 (10.6 ms) are the only ones with more than 2.3 ms left (inferred).
- **The other three fits are narrow.** The SL1680 has 0.95 ms left, and 0.036 ms in its largest iteration; in the repeat 0.79 ms is left by median and the largest iteration misses the period in two of five runs. The OK3572-C A73 has 1.7 ms, and 1.1 ms in the repeat. The Pi 4 has 2.1 ms at 1080x1080, and 0.012 ms in its largest iteration, which comes from one of five runs (the other four leave more than 0.9 ms); with the full-size buffers its largest iteration misses the period in one of five runs of the first session and in none of the five of the repeat (16.485 ms; all remainders and run counts here inferred from the observed runs of 2026-12-30).
- The X2, the T6 A55, the OK3572-C A53 and the AM62P do not fit with either
  overlay source.

(Fits, remainders and ratios inferred from the figures above; the run counts are
inferred from the observed runs of 2026-12-30.) The runs behind
this table were back to back. A start after an idle gap is timed below.

**After an idle gap.** The one-frame paths were also run with `--gap-us 16667`, a
sleep before each iteration. The gap is a minimum sleep and not a display-locked
schedule, the bench does not prove that the core was idle, and no frame was
presented. The rows are 960x540 `opaque` with the heap overlay, under the
**governor as found**, against back to back under the same governor in the same
session. Most cores in the table above ran under `performance`, so compare within
a row here, not across the two tables. Cells are median / largest single
iteration (observed 2026-12-30); "left" is 16.667 ms minus each of them
(inferred). Time in ms.

| board / core, governor | back to back | paced | left, back to back | left, paced | page |
|---|---|---|---|---|---|
| Raspberry Pi 5, A76, `ondemand` | 6.099 / 6.371 | 8.419 / 9.748 | 10.6 / 10.3 | 8.2 / 6.9 | [observed 2026-12-30](observed/precompose-bench-paced-rpi5-2026-12-30.md) |
| Raspberry Pi 5, A76, `ondemand`, later session | 6.093 / 6.606 | 6.122 / 6.471 | 10.6 / 10.1 | 10.5 / 10.2 | [observed 2026-12-30](observed/precompose-bench-gap-sweep-rpi5-2026-12-30.md) |
| NanoPC-T6, A76, `ondemand` | 7.661 / 9.059 | 7.817 / 9.108 | 9.0 / 7.6 | 8.9 / 7.6 | [observed 2026-12-30](observed/precompose-bench-paced-nanopc-t6-2026-12-30.md) |
| Raspberry Pi 4, A72, `ondemand`; 1920x1080 buffers, not displayed | 14.595 / 17.154 | 14.603 / 17.100 | 2.1 / -0.5 | 2.1 / -0.4 | [observed 2026-12-30](observed/precompose-bench-paced-rpi4-2026-12-30.md) |
| OK3572-C, A73, `schedutil`, Weston running | 15.510 / 16.185 | 16.464 / 18.476 | 1.2 / 0.48 | 0.20 / -1.8 | [observed 2026-12-30](observed/precompose-bench-paced-ok3572-c-2026-12-30.md) |
| SL1680, A73, `schedutil` | 15.904 / 25.853 | 15.906 / 28.186 | 0.76 / -9.2 | 0.76 / -11.5 | [observed 2026-12-30](observed/precompose-bench-paced-sl1680-2026-12-30.md) |
| NanoPC-T6, A55, `ondemand` | 25.669 / 26.217 | 25.755 / 26.188 | -9.0 / -9.6 | -9.1 / -9.5 | [observed 2026-12-30](observed/precompose-bench-paced-nanopc-t6-2026-12-30.md) |
| OK3572-C, A53, `schedutil`, Weston running | 29.465 / 30.397 | 29.419 / 30.493 | -12.8 / -13.7 | -12.8 / -13.8 | [observed 2026-12-30](observed/precompose-bench-paced-ok3572-c-2026-12-30.md) |
| Armadillo-X2, A53, `ondemand`, unpinned | 30.690 / 33.844 | 31.068 / 33.348 | -14.0 / -17.2 | -14.4 / -16.7 | [observed 2026-12-30](observed/precompose-bench-paced-armadillo-x2-2026-12-30.md) |
| Verdin AM62P, A53, `schedutil`, display demo on the other cores; 1920x1080 buffers, not displayed | 41.792 / 44.265 | 41.671 / 46.324 | -25.1 / -27.6 | -25.0 / -29.7 | [observed 2026-12-30](observed/precompose-bench-paced-verdin-am62p-2026-12-30.md) |

(Fits inferred from the rows above.)

- **By median, the same five cores fit when paced as in the table above:** the
  Pi 5, the T6 A76 and the Pi 4 (all `ondemand`), and the OK3572-C A73 and the
  SL1680 (both `schedutil`). The OK3572-C A73 keeps only 0.20 ms (inferred). Its
  later session under `schedutil` has 15.551 ms back to back and 16.593 ms paced ([observed 2026-12-30](observed/precompose-bench-gap-sweep-ok3572-c-2026-12-30.md)), which leaves 1.1 and 0.07 ms (inferred).
- **By largest iteration, only the Pi 5 and the T6 A76 (both `ondemand`) fit
  when paced.** The OK3572-C A73 (`schedutil`) goes from fitting to missing. The
  Pi 4 (`ondemand`) and the SL1680 (`schedutil`) miss back to back as well in
  these sessions: the largest back-to-back iteration misses the period in two of
  five runs on the Pi 4 and in four of five runs on the SL1680 (inferred from the
  observed runs of 2026-12-30).
- The Pi 5 rise of the first session did not recur in the later one, so it is not
  a fixed cost of the gap; both are `ondemand`.
- Mapped overlay: paced, under the governors as found, the blend alone still does
  not fit by median on any of the nine cores (the same paced pages).

With shorter gaps (the same size, kind, source and governors as found; gap
sweeps, observed 2026-12-30, the X2 one 2026-12-31):
the Pi 5 (`ondemand`) median stays at 6.093 to 6.111 ms up to 8000 us ([observed 2026-12-30](observed/precompose-bench-gap-sweep-rpi5-2026-12-30.md));
the OK3572-C A73 (`schedutil`) stays at 15.568 to 15.611 ms up to 8000 us and rises only at 16667 us ([observed 2026-12-30](observed/precompose-bench-gap-sweep-ok3572-c-2026-12-30.md));
the T6 A76 (`ondemand`) is at 7.571 to 7.673 ms from 1000 to 16667 us against 7.678 ms back to back ([observed 2026-12-30](observed/precompose-bench-gap-sweep-nanopc-t6-2026-12-30.md));
the Pi 4 (`ondemand`) is at 14.543 to 14.618 ms from 1000 to 16667 us against 14.504 ms ([observed 2026-12-30](observed/precompose-bench-gap-sweep-rpi4-2026-12-30.md));
the X2 (`ondemand`, unpinned) is at 30.874 to 30.894 ms back to back and at 1000 and 4000 us, then 31.827 ms at 8000 us, 31.397 ms at 12000 us and 31.219 ms at 16667 us ([observed 2026-12-31](observed/precompose-bench-gap-sweep-armadillo-x2-2026-12-31.md)),
so it does not rise steadily with the gap and misses the period at every one.
For the SL1680 and the AM62P this page has the 16667 us gap only (observed 2026-12-30).

Before these runs, this page added `shadow-heapsrc` and `shadow-refresh`, each
scaled from 1920x1080, for four cores. The measured heap totals differ from those
sums as follows (all inferred): +0.9 % on the X2 (30.7 ms before), +3.2 % on the
T6 A76 (7.5), +2.3 % on the T6 A55 (24.6) and -1.2 % on the SL1680 (15.9). The verdicts for
these four stay; the T6 A76 is no longer the only board of the first table with
room, because the Pi 5, the OK3572-C A73 and the Pi 4 had not been run.

**Without the refresh** (`shadow-heapsrc`: the shadow already holds the base),
960x540 `opaque` with the heap overlay takes, measured directly:
4.774 ms on the Pi 5 ([observed 2026-12-30](observed/precompose-bench-rpi5-2026-12-30.md)),
16.235 ms on the X2 ([observed 2026-12-30](observed/precompose-bench-armadillo-x2-2026-12-30.md)),
5.403 ms on the T6 A76 and 13.696 ms on its A55 ([observed 2026-12-30](observed/precompose-bench-nanopc-t6-2026-12-30.md)),
13.014 ms on the OK3572-C A53 and 10.638 ms on its A73 ([observed 2026-12-30](observed/precompose-bench-ok3572-c-2026-12-30.md)),
10.476 ms on the Pi 4 with full-size buffers, not displayed ([observed 2026-12-30](observed/precompose-bench-rpi4-2026-12-30.md)),
19.811 ms on the AM62P with full-size buffers, not displayed ([observed 2026-12-30](observed/precompose-bench-verdin-am62p-2026-12-30.md), [runs table](observed/precompose-bench-verdin-am62p-2026-12-30/bench-a53-full-runs.md)), and
12.021 ms on the SL1680 ([observed 2026-12-30](observed/precompose-bench-sl1680-2026-12-30.md)).
The X2 median leaves only 0.4 ms (inferred), and its largest single iteration,
17.610 ms (observed 2026-12-30, design §9.4), misses the period, as does the
largest iteration of each of the other five of the six runs (inferred from the
observed runs of 2026-12-30). The producer redraws *D* every
frame, so the shadow has to be refreshed from it under the overlay (inferred);
the one-frame totals above are therefore the ones to use.

This route needs the producer's overlay in cacheable memory. Of the Linux rows
of the first table, only the A35 was not run with these paths (design §9.5,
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

The order is a judgement (inferred). Item 2 has been measured as a CPU timing
(2026-12-30, §4); as a presented frame it is **not measured**, like the others.

1. **`t_blend` and the clean (`blend`, `blend+sync`) on the RT1170**, at the
   A1-A6 size for both outputs. No MCU blend figure exists, and this one says
   whether the other terms matter there at all. It is the board run of plan #490.
   The bench has the (w/2) x (h/2) case for both outputs, 960x540 and 360x640,
   in SDRAM, `opaque`, `premul100` and `premul25`, on both paths (read from
   source, `tests/board/rt1170_blend_bench/src/main.c:158`, and its `README.md`,
   "What is timed"); its timing is **not measured**.
2. **A one-frame pipeline on a Linux board: shadow refresh, blend into the
   shadow with a cacheable overlay, copy**, timed together. Done on seven boards
   (§4; timed 2026-12-30): the blend alone fits on five of nine cores, with
   more than 2.3 ms left only on the Pi 5 and the T6 A76 (fits and remainders inferred from the observed runs of 2026-12-30).
   Also timed after an
   idle gap of at least 16667 us (observed 2026-12-30), under the governor as found, on those seven
   boards, and after shorter gaps on five of them (observed 2026-12-30 and
   2026-12-31, §4, which links the pages): at 16667 us by median the same five
   cores fit (inferred; `ondemand` or `schedutil`, named per core in §4), and by largest
   iteration only the Pi 5 (`ondemand`) and the T6 A76 (`ondemand`). The gap is a
   minimum sleep and not a display-locked schedule, and the bench does not prove
   that the core was idle. Still **not measured**: the same frame presented, with
   its commit and latch.
3. **`p`: the producer's full redraw of *D*** (into the mapped buffer and into
   cacheable memory). It is the term that can be large on every board, and no
   page has it.
4. **`g`: the latch window.** On one target, issue a commit at known offsets
   before the boundary and record which boundary latches it (from the page-flip
   time, or on an MCU the vsync interrupt and DWT). On the RT1170 the same run
   gives `T`, settling 16.035 against 17.041 ms (both inferred from source, §3).
5. **`c` for a composed one-plane frame**, including the time from the commit
   call to the hardware write (a kernel trace on Linux).
6. **`d`**: from the flip time (`tev`) to the client's `commit` call for the
   next frame, from the existing trace fields on a paced scene.
7. **`e` and the mapping part of `m`**, on the composed path (map and unmap per
   blend against a mapping held open). On the live path, `e` for a composed frame
   and the mapping cost inside a composed frame are **not measured**. `e` is small
   against a 16.7 ms window on the figures in §3 (inferred); the mapping cost is
   not small on every core.

   The bench does time the mapping, as the `map-unmap` line of
   `drm-harness precompose-bench` (observed 2026-12-30:
   [Pi 5](observed/precompose-bench-map-direct-rpi5-2026-12-30.md),
   [OK3572-C](observed/precompose-bench-map-direct-ok3572-c-2026-12-30.md),
   [Pi 4](observed/precompose-bench-map-direct-rpi4-2026-12-30.md),
   [AM62P](observed/precompose-bench-map-direct-verdin-am62p-2026-12-30.md),
   [X2](observed/precompose-bench-map-direct-armadillo-x2-2026-12-30.md),
   [T6](observed/precompose-bench-map-direct-nanopc-t6-2026-12-30.md),
   [SL1680](observed/precompose-bench-map-direct-sl1680-2026-12-30.md)). Over the
   nine cores and three overlay kinds
   (ranges and shares of a 16.667 ms period inferred from the pages' medians):

   | overlay | `map-unmap` | of the period | smallest | largest | next largest | tag |
   |---|---|---|---|---|---|---|
   | 960x540 | 0.095 to 2.47 ms | 0.6 to 14.8 % | SL1680, A73 | T6, A55 | 1.05 ms (OK3572-C, A53) | inferred from medians observed 2026-12-30 |
   | 1920x1080 | 0.127 to 3.92 ms | 0.8 to 23.5 % | SL1680, A73 | T6, A55 | 1.79 ms (OK3572-C, A53) | inferred from medians observed 2026-12-30 |

   The governor was `performance`, except on the Pi 4 (`ondemand`) and the
   SL1680 (`schedutil`); the X2 runs were not pinned to a core. Limits of these
   figures:

   - They come from the bench, **not from inside a presented composed frame**,
     with one destination of 1920x1080 and one overlay. The size in the table is
     the overlay's.
   - `map-unmap` includes tearing down the pages that the bench touched between
     the map and the unmap. It does not time the touch itself.
   - `map-touch`, the touch, is **only an upper bound** on the page-fault cost,
     because it includes the accesses.
   - The cost applies to dumb-buffer bindings, which are mapped for each blend
     (§1.1), and not to DMA-BUFs, which are mapped once. The `blend+sync` figures
     and the totals of §4 do not contain it.

   **The X2 difference** (§3): 123.7 to 124.3 ms through the harness path (observed 2026-12-24, design §9.4) against 122.9 ms scaled from the bench (inferred) is 0.8 to
   1.4 ms. The X2 `map-unmap` at 960x540, 0.20 ms (observed 2026-12-30), is not
   large enough to explain it. The whole `map` line, with the touch, is 1.29 ms (observed 2026-12-30),
   within that range, so mapping with its page faults is not ruled out. It is not
   established either: the sessions differ, and
   against the 122.012 ms timed directly at 960x540 on 2026-12-30 (§4) the difference is 1.7 to 2.3 ms,
   more than the `map` line. (All inferred.)

Where the mapped or shadow remainder is already negative, items 3 to 7 do not
change the verdict for one refresh; they matter for heap-like or cacheable
paths, and for how many refreshes a late blend costs.
