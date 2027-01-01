# The blend time of a presented frame and of the bench's `blend` path, read from source

The presented-compose pages report `blend_us` of `drm-harness --precompose --frame-records rotate`. They set it against
the `path=blend` line of `drm-harness precompose-bench`, and on all six boards it is the longer one (inferred from their
figures observed 2026-12-31). This page says from
the code what each timer covers, then checks whether the measured cost of mapping the buffers is large enough to explain
the difference.

**A CPU blend is not hardware composition.** Nothing here counts toward M1, M2 or M3. No code was changed and no board
was run for this page. It takes no decision on a shadow buffer.

Tags: **read from source** (the code of this tree; line numbers are those of the tree this page was added to),
**observed DATE** (a figure of the linked page), **inferred** (a subtraction, a comparison or a conclusion), **not
measured**.

## Result

- The main difference in what is timed: `blend_us` includes mapping and unmapping both dumb buffers in every frame, and
  the bench's `blend` maps them once before its timer (read from source).
- Neither timer covers a cache or DMA-BUF sync call, a clear or copy of the background, or record printing (read from
  source).
- The measured mapping cost is large enough for the difference on the Luna SL1680 and on the NanoPC-T6's A55 core, both
  with little to spare. It is too small on the Raspberry Pi 5 under `performance`, on the NanoPC-T6's A76 core and on
  both OK3572-C cores (inferred). "Large enough" does not show that mapping is the cause: the split of `blend_us` into
  mapping and blending is not measured.
- For the STM32MP257F-DK and the reTerminal there is no `precompose-bench-map-direct-*` page, so their differences are
  not explained here (inferred).

## The two timers

### `blend_us` of the `compose` record

All rows are read from source.

| Step | Where |
| --- | --- |
| Start: `now_ns()` just before the wrapped blender's `blend` | [`precompose.rs`](../tools/drm-harness/src/precompose.rs) line 340, in `Timed::blend` (lines 338-348) |
| The timed call: `DrmBlender::blend` | `precompose.rs` line 341 |
| Stop: `now_ns()` after it returns; the nanoseconds are added to `ns` | `precompose.rs` line 342 |
| The engine calls `blend` once per composition of the plan, before the backend commit | [`engine.rs`](../crates/composition-core/src/engine.rs) lines 786-809, commit at line 859 |
| Printed as `ns / 1000` (whole microseconds), `-` if the engine did not blend | `precompose.rs` lines 428-435 |

Inside the timer ([`blend.rs`](../crates/composition-drm/src/blend.rs)): the checks of the operations (`prepare`,
lines 472-494, called at line 563); moving the destination's binding out of the list and back (lines 564 and 566); then
`blend_into` (lines 500-557):

1. map the destination (line 515, which for a dumb buffer is `map_dumb_buffer` at line 144);
2. for each operation, map its source (line 532), build a coverage map if the mode is not `Opaque` (lines 540-544),
   blend (line 545) and unmap the source (line 547; the drop at lines 174-176);
3. unmap the destination (line 553).

### `path=blend` of the bench

[`precompose-bench-board-run.sh`](../scripts/precompose-bench-board-run.sh) runs `drm-harness precompose-bench` (lines
188 and 191), which [`main.rs`](../tools/drm-harness/src/main.rs) (lines 1344-1345) sends to `bench_main`. All rows are
read from source.

| Step | Where |
| --- | --- |
| Before the timer: map the base, then the overlay | `precompose.rs` lines 2288-2293 |
| Start: `now_ns()` of each iteration | `precompose.rs` line 1165, in `time_blends` (lines 1158-1173) |
| The timed call: `blend_once` | `precompose.rs` line 1166, the closure at lines 2307-2309 |
| Stop: `now_ns()` after it returns, one sample per iteration | `precompose.rs` line 1167 |
| After the timer: both mappings are dropped at the end of the match arm | `precompose.rs` lines 2287-2311 |
| The line gives minimum, median (the lower middle one of an even count) and maximum of the iterations | `precompose.rs` lines 1019-1030 |

`blend_once` (lines 1132-1153) is the same `composition_blend::blend` call; for `Opaque` it goes straight to it (lines
1145-1146).

The map and direct bench pages used another harness binary than the presented pages (sha256 and tested commit on the
pages, observed 2026-12-30 and 2026-12-31). Between
`ab1e0bd222c5`, the tested commit of the map and direct bench pages, and this tree, `blend_once` and the `blend` arm are
unchanged except that the iteration loop gained the opt-in idle gap (read from source).

## Side by side

| Point | Presented `blend_us` | Bench `path=blend` | Tag |
| --- | --- | --- | --- |
| Map and unmap | Inside, every frame: destination and source (`blend.rs` lines 515, 532, 547, 553). The `drm` call is a `MAP_DUMB` ioctl and an `mmap`, undone by `munmap` (as the comment at `precompose.rs` lines 1948-1949 says) | Outside: mapped before the first iteration (`precompose.rs` lines 2288-2293) | read from source |
| Page faults of a fresh mapping | Inside, every frame, as far as the driver's `mmap` leaves pages to fault | The first iteration only, if any; the median does not show it | inferred |
| Cache or DMA-BUF sync calls | None: the harness binds dumb buffers (`precompose.rs` lines 380-382), and `Store::begin` ignores the access for them (`blend.rs` lines 143-144). `DMA_BUF_IOCTL_SYNC` is only on the DMA-BUF store (line 145) | None: plain dumb mappings. The sync brackets are in `path=blend+sync` (`precompose.rs` lines 2312-2351), which uses DMA-BUF mappings made once | read from source |
| Clearing or copying the background | Not inside. `rotate` redraws the whole destination before the commit (`scenarios.rs` lines 1284-1291), through another map and unmap (`session.rs` lines 718-722, `composition-drm` `lib.rs` lines 905-907) | None. The base is filled once (`precompose.rs` lines 2003-2012) and blended over again in each iteration | read from source |
| Layers | One 960x540 overlay into the 1920x1080 bottom layer at (480, 270) (`scenarios.rs` lines 1199-1200 and 1295-1298) | One overlay of `--sizes`, centred (`precompose.rs` lines 1105-1108); the presented pages use 960x540 | read from source |
| Formats and mode | XRGB8888 over XRGB8888 (`scenarios.rs` line 1203), `BlendMode::Opaque`, full plane alpha (`composition-core` `types.rs` lines 242-243) | `opaque` lines: XRGB8888 over XRGB8888, `Opaque`, full plane alpha (`precompose.rs` lines 2044-2046 and 1119-1127) | read from source |
| Pixel values | Background colour and a white band, redrawn per frame (`scenarios.rs` lines 1279-1290) | Solid overlay and base (`precompose.rs` lines 467-471) | read from source |
| Blend loop | `composition_blend::blend`; no coverage map for `Opaque`. The source of `blend_px` takes the destination word as an argument ([`lib.rs`](../crates/composition-blend/src/lib.rs) line 423) | The same function | read from source |
| Record printing | Outside: the `compose` record is emitted after `commit_with_blender` returns (`precompose.rs` lines 406 and 413-443). It is inside `commit_us` (`scenarios.rs` lines 1324-1332) | Outside: all lines are printed after every case ran (`precompose.rs` lines 2390-2396) | read from source |
| Which buffer is written | One of 3 destination buffers in turn (`scenarios.rs` line 1255), each just rewritten by the CPU; the source is one of 3 overlay buffers in turn | The same base buffer and the same overlay in every iteration (`precompose.rs` lines 2001 and 2048) | read from source; the 3 is observed 2026-12-31 (`VERDICT` lines of the pages) |
| Time between two blends | The client waits for the flip, then redraws, then commits (`scenarios.rs` lines 1367-1392 and 1278-1294) | Back to back without `--gap-us` (`precompose.rs` lines 754-759); the presented pages' bench commands give none | read from source |
| Clock | `CLOCK_MONOTONIC` through `now_ns` ([`trace.rs`](../tools/drm-harness/src/trace.rs) lines 48-54) | The same function (`precompose.rs` line 209) | read from source |
| Statistic quoted | Per run, the median over submissions 2 to 300; then the median over the runs | Per run, `ns_median` of the iterations; then the median over 3 runs | read from the presented pages |

No defect of the timing was found in what was read: both timers use one clock and bracket the call they name (read from
source). `blend_us` is truncated to whole microseconds (read from source), which is far below the differences here
(inferred).

## Is the mapping cost large enough?

Method (inferred throughout):

- Difference: presented blend minus the bench `blend` of the same presented-compose session.
- Cost: the 960x540 `opaque` figures of the board's map and direct bench page, on the same core. `map-unmap` is the two
  maps and two unmaps without any access. `map` adds one read or write per page, so it holds the page faults, and also
  accesses that the bench's `blend` already pays for ([`precompose.rs`](../tools/drm-harness/src/precompose.rs) lines
  128-142, read from source). The extra cost of mapping per frame is therefore taken to lie between about `map-unmap` and
  `map`.
- If `map` is below the difference, mapping is too small to explain it. If `map` reaches it, mapping is large enough,
  which does not prove it is the cause.
- Size, formats and map order match. The map figures come from another session and another build of the harness
  (observed 2026-12-30), so a margin of a few tenths of a millisecond is weak.

All times are in ms. "Presented" and "bench" are observed on the date of their page, 2026-12-31; `map-unmap` and `map`
are observed 2026-12-30; differences and the last column are inferred.

| Board, core, governor | Presented blend | Bench `blend` | Difference | `map-unmap` | `map` | Explanation (inferred) |
| --- | --- | --- | --- | --- | --- | --- |
| [rpi5](observed/presented-compose-rpi5-2026-12-31.md), A76, `performance` | 99.747 | 98.109 | 1.6 | [0.096](observed/precompose-bench-map-direct-rpi5-2026-12-30.md) | 0.121 | not explained: mapping is too small |
| [rpi5](observed/presented-compose-rpi5-2026-12-31.md), A76, `ondemand` | 101.276 | 98.123 | 3.2 | not measured | not measured | not explained: the map page ran under `performance` only |
| [nanopc-t6](observed/presented-compose-nanopc-t6-2026-12-31.md), A76, `performance` | 138.408 | 129.880 | 8.528 | [0.644](observed/precompose-bench-map-direct-nanopc-t6-2026-12-30.md) | 0.674 | not explained: mapping is too small |
| [nanopc-t6](observed/presented-compose-nanopc-t6-2026-12-31.md), A55, `performance` | 112.591 | 108.942 | 3.649 | [2.473](observed/precompose-bench-map-direct-nanopc-t6-2026-12-30.md) | 3.719 | mapping with page faults is large enough; `map-unmap` alone is not |
| [ok3572-c](observed/presented-compose-ok3572-c-2026-12-31.md), A73, `performance` | 141.699 | 138.683 | 3.016 | [0.637](observed/precompose-bench-map-direct-ok3572-c-2026-12-30.md) | 1.664 | not explained: mapping is too small |
| [ok3572-c](observed/presented-compose-ok3572-c-2026-12-31.md), A53, `performance` | 147.800 | 144.404 | 3.396 | [1.055](observed/precompose-bench-map-direct-ok3572-c-2026-12-30.md) | 1.715 | not explained: mapping is too small |
| [sl1680](observed/presented-compose-sl1680-2026-12-31.md), A73, `schedutil` | 117.277 | 116.003 | 1.27 | [0.0947](observed/precompose-bench-map-direct-sl1680-2026-12-30.md) | 1.299 | mapping with page faults is large enough; `map-unmap` alone is not |
| [stm32mp257f-dk](observed/presented-compose-stm32mp257f-dk-2026-12-31.md), A35, `performance` | 167.443 | 161.382 | 6.1 | not measured on a map and direct page | not measured on a map and direct page | not explained |
| [reterminal](observed/presented-compose-reterminal-2026-12-31.md), A72, `ondemand` | 115.817 | 111.185 | 4.6 | not measured on a map and direct page | not measured on a map and direct page | not explained |

Notes:

- The difference is the linked page's own figure where it gives one (Raspberry Pi 5, OK3572-C, SL1680, STM32MP257F-DK,
  reTerminal), and the subtraction of its two figures for the NanoPC-T6 (inferred).
- NanoPC-T6, A76: the bench `blend` itself was 135.588 ms on the
  [map and direct page](observed/precompose-bench-map-direct-nanopc-t6-2026-12-30.md) (observed 2026-12-30) and
  129.880 ms in the presented session. That spread between sessions is of the order of the difference, so the 8.528 ms
  is a weak figure (inferred).
- The one-frame bench pages of the [STM32MP257F-DK](observed/precompose-bench-stm32mp257f-dk-2026-12-31.md) and the
  [reTerminal](observed/precompose-bench-reterminal-2026-12-31.md) also have `map` lines (observed 2026-12-31). They are
  not map and direct pages and are not used in this comparison.

## Not measured

- The split of `blend_us` into map, fault, blend and unmap.
- What the other differences of the side-by-side table cost: the destination just rewritten by the CPU, the rotation of
  buffers, the wait between frames, and whatever else runs while a frame is presented, such as scanout of the other
  buffer.
- The bench `blend` with the maps inside its timer.
