# Pre-composition fallback: blending layers in place into the layer beneath (design)

Design note, written 2026-12-22. **Status, 2026-12-24: implemented; the
design below is unchanged.** It describes how the engine presents a frame that
has more visible layers than the hardware has planes, by blending the extra
layers with the CPU into the buffer of the layer beneath them, and then
scanning that buffer out on one plane. Tags: **read from source** means
stated by this repository's code or documents; **inferred** means concluded
from them; **observed** is used only for what the board page below observed.

**Where it is implemented (read from source).**

- Core: the engine-writable flag (`BufferFlags` in
  `crates/composition-core/src/types.rs`), the layer mask of `validate`
  (`Engine::validate_with`, `crates/composition-core/src/engine.rs`), the
  composition in `Plan` (`Plan::composition`,
  `crates/composition-core/src/planner.rs`), the *blended* rule and the
  `Blender` trait (`crates/composition-core/src/blender.rs`,
  `Engine::commit_with_blender`). Core stays `no_std` with no dependencies.
- The blend and the coverage map: `crates/composition-blend`.
- `DrmBlender`, over mapped dumb buffers and DMA-BUFs:
  `crates/composition-drm/src/blend.rs`. The vkms CRC test (a composed
  frame equals the same picture rendered flat) is
  `crates/composition-drm/tests/vkms_compose.rs`, run with
  `scripts/vkms-vm-test.sh`. **It is a pixel check on a virtual device, not a
  hardware result.**
- The C API: the flag, the mask and the blender table in
  `crates/composition-ffi/include/composition_engine.h`
  (`ce_validate_mask`, `ce_present_mask`, `ce_set_blender`).
- Harness: `drm-harness --precompose` and `precompose-bench`
  (`tools/drm-harness/src/precompose.rs`).
- Board: [`board-regression-armadillo-x2-precompose-2026-12-24.md`](board-regression-armadillo-x2-precompose-2026-12-24.md)
  (Armadillo-X2, rows A1-A6 with `--precompose`, and the first §9
  measurement). It is portability evidence only, never M1 to M3.

**Where the API differs from the wording below (read from source).** The
implementation is additive, so existing callers are unchanged: the flag is
given by `Engine::register_buffer_with_flags` (`register_buffer` is as
before), the mask by `Engine::validate_with(frame, mask)` (`validate` is
`validate_with` with an empty mask), and the blender by
`Engine::commit_with_blender(frame, plan, blender)` (`commit` is as before).
Where the text below speaks of a new field or argument, read these entry
points. The design's decisions are not changed.

This is the extension point that SoW §2 asks for ("specify extension points
first") and that SoW §5.3 asks the i.MX8M Plus Route 3 to inform. It
replaces rule 2 of §4.2 of
[`imx8mp-route3-precomposition.md`](imx8mp-route3-precomposition.md) ("`O`
is a different buffer from `A`"), for the reason in §2 below; the rest of
that note's analysis of handovers and hazards still applies.

## 1. What it is and what it is not

- **It is not hardware composition.** The display controller scans out one
  buffer that a CPU has written. SoW §5.3 says this of Route 3, and the M1
  acceptance criteria (SoW §9, M1, criterion 3) say "A flattened/composited
  single framebuffer does **not** count"; a frame presented this way is such
  a framebuffer. The plan keeps the two apart in its
  types (§4), and every report that counts hardware planes counts plane
  assignments only.
- **It is opt-in, per frame and per buffer.** The engine still rejects a
  frame it cannot place on planes, with the same `PlanError::NoPlane`,
  unless the client has allowed pre-composition for that frame (§3). It
  never writes into a buffer whose producer has not allowed it.
- **It is generic.** Nothing in it depends on the i.MX8M Plus. It applies to
  any output whose planes are too few: LCDIFv3's single plane
  (`platform-capabilities.md`, "i.MX8M Plus, observed"), a lease that grants
  one plane, or a frame with one layer more than the controller has.
- **Its first target is a Linux DRM output** (vkms in CI, then the
  Armadillo-X2), then MCU backends through the C ABI (§8).

## 2. Why in place, not into a separate buffer

Two ways exist to produce the buffer that is scanned out:

| | In place | Separate output buffer |
| --- | --- | --- |
| What is written | The pixels the upper layers cover, in the producer's buffer | Every pixel of the output, in a buffer the engine owns |
| What is read | The upper layers where they are not fully transparent, and the base pixels beneath them | The whole base buffer and the upper layers |
| Cache maintenance on a non-coherent CPU | The covered pixels only | The whole output buffer |
| Producer's buffer | Changed by the engine | Unchanged |

The cost of the separate buffer grows with the output size on every frame;
the cost in place grows with the area the upper layers cover (**inferred**
from the table). The typical use is a small overlay, a status or safety
indicator over a full-screen application, where the covered area is a few
per cent of the output. A full-output copy and flush per frame is then the
dominant cost and can exceed the frame period on an MCU; that is why the
in-place form is the default here. No figure is given because none has been
measured in this repository; §9 lists what to measure.

The separate-buffer form stays possible later for buffers that cannot be
written (a read-only import) or for a 2D engine or GPU as the blender. It is
not part of the first implementation.

## 3. Client contract

### 3.1 Which buffers may be written

A buffer may be the destination of a pre-composition only if its producer
said so when registering it: a new registration flag, *engine-writable*.
Without the flag the planner never chooses the buffer as a destination.
The flag means:

- the engine may write any pixel of the buffer between the client's
  `finish_write` and the release of the buffer;
- the producer redraws the whole buffer, or at least every pixel an earlier
  pre-composition wrote, before it presents the buffer again. In practice:
  the producer renders a complete frame each time, which is what a
  full-screen application does.

The second point is what makes in-place blending correct: a pixel blended
twice over itself is wrong wherever the upper layer is translucent. §5 makes
the engine refuse to blend twice; the producer has to supply the fresh
frame.

### 3.2 Which layers may be blended

The frame carries a mask of layers that may be pre-composed (a new argument
of `validate`, not a field of `Layer`, so that the C structure `ce_layer`
keeps its layout). A layer outside the mask goes on a plane or the frame is
rejected, as today. A safety layer the client wants on a hardware plane
whenever one exists stays out of the mask; a client that accepts it being
blended puts it in.

### 3.3 What the client learns

The plan tells the client, for every visible layer, whether it is on a
plane or blended, and into which layer's buffer (§4). The trace records the
same (§7).

## 4. Planning

### 4.1 Model

A **composition** is one destination layer *D* and one contiguous run of
layers directly above it in stacking order, *U1 … Un*, blended in that order
into *D*'s buffer. *D* is then shown on a plane and *U1 … Un* are not. This
is the run model that `advise()` already uses (`advise.rs`, read from
source), with one change: the target is the buffer of the lowest layer of
the run, not a buffer the caller provides.

One composition per frame in the first implementation. A frame with two
separated runs is refused (`NoPlane`), as `advise()` refuses a promoted layer
between two composed ones. (Opt-in: up to two, see `docs/precomposition-q10-multi.md`.)

### 4.2 Conditions

The planner considers a composition only if all of these hold, and records
the first that fails in `RejectReasons` otherwise:

- *D*'s buffer is engine-writable (§3.1), and *U1 … Un* are in the mask
  (§3.2).
- *D* is untransformed and unscaled, so that an output pixel and a pixel of
  *D*'s buffer correspond one to one.
- Each *Ui* is untransformed and unscaled, and lies inside *D*'s destination
  after clipping to the output. A part of *Ui* outside *D* would have to be
  blended over whatever is below *D*, which is not in one buffer.
- The pixel formats are ones the blender implements: destination XRGB8888 or
  ARGB8888, source ARGB8888 with `Premultiplied` or `Coverage` blend, or any
  of those with `Opaque`; plane alpha is allowed. Others are refused, not
  converted.
- *D*'s buffer is not already blended for another frame (§5).

### 4.3 Search order

1. The frame as it is, on planes only. If that succeeds, no composition is
   made even if one is allowed.
2. Otherwise, runs of increasing length, lowest first, as `advise()` does;
   the first run whose remaining layers the planner and the backend's check
   accept wins.

So the plan blends as few layers as the model allows. No cost model is
introduced (CLAUDE.md: no cost model before hardware data).

### 4.4 Plan

`Plan` gains a `composition()` accessor returning, if there is one: the index
of *D*, the indices of *U1 … Un*, and for each *Ui* its clipped source and
destination rectangles in *D*'s buffer coordinates. `assignments()` keeps
holding hardware planes only, so code that counts planes is unchanged and
cannot count a blended layer by accident. The fingerprint already covers
every layer, so a plan with a composition is bound to its frame as before.

## 5. Buffer states

Today a buffer is `Writable`, `Ready`, `Submitted` or `Scanning`
(`presentation.rs`, read from source). Pre-composition adds one fact per
buffer, kept beside those states: **blended**, with the plan fingerprint it
was blended for.

| Event | Rule |
| --- | --- |
| `begin_write` | Clears *blended*: the producer is drawing a fresh frame. |
| Commit of a plan with a composition into *D* | Requires *D*'s buffer `Ready` and not *blended*, or *blended* for this same fingerprint (then the blend is not repeated). Refused, with nothing written: `BufferNotReady` if *D* is being drawn or has a readiness token; `Busy` if a frame is pending on the output and the backend cannot replace it (so also while *D* waits for its latch there); `BufferInUse` if *D* is otherwise submitted or on screen and not *blended*; the new `PresentError::AlreadyBlended` if *D* is *blended* and the blend cannot be reused (another fingerprint, a blended layer redrawn since, or a failed blend). |
| Blend done | Sets *blended*. From here the buffer's content is the engine's output, whatever happens to the commit. |
| Backend `commit` fails after the blend | The buffer stays *blended*. A retry of the same plan commits without blending again; a different plan into it is refused until the producer redraws it. |
| Latch, release | As today. *D*'s buffer is released when a later latch replaces it. |
| *U1 … Un* | Read by the blender, never by the display. With a synchronous blender they are free when the blend returns, and are released then, not at a latch. |

The order inside `Engine::commit` becomes: check the bookkeeping, blend,
record *blended*, call the backend, record the submission. The check is in two
parts (`presentation.rs` and `engine.rs`, read from source):
`check_submit_with` for the buffers the frame shows (ready, then the output
not busy), then `check_compose` for each composition, which holds the
*blended* rule and requires the destination and every blended layer's buffer
to be ready. So on a busy output a shown buffer that is being drawn gives
`BufferNotReady`, while a buffer that is only a blended layer and is being
drawn gives `Busy` first. A failed check writes nothing. A failed blend
leaves the buffer as the blender left it and marks it *blended* anyway,
because its pixels can no longer be trusted as the producer's.

Readiness tokens (`readiness.rs`) apply before the blend: the blend waits for
*D* and every *Ui* to be ready. With a backend that waits for readiness
itself, the engine still cannot blend into a buffer whose content is not
complete, so such a frame is refused with `BufferNotReady` until the tokens
have signalled.

## 6. The blender

### 6.1 Interface

A new trait, implemented by the platform, because only the platform can map
memory and maintain caches (CLAUDE.md: the core sees opaque handles):

```rust
pub trait Blender {
    /// Blends `src` over `dst` for each region, in order. Rectangles are in
    /// buffer pixels and already clipped. Returns the pixels written.
    fn blend(&mut self, dst: BufferId, ops: &[BlendOp]) -> Result<u32, BlendError>;
}

pub struct BlendOp {
    pub src: BufferId,
    pub src_rect: Rect,
    pub dst_rect: Rect,
    pub alpha: u16,
    pub mode: BlendMode,
}
```

The engine gets the blender beside the backend (`Engine<B, X>` or an
`Option<&mut dyn Blender>` argument of `commit`); a client that never allows
pre-composition needs none.

### 6.2 Reference implementation

A new `no_std`, allocation-free crate, `composition-blend`, works on pixel
slices with a stride and holds:

- the blend itself for the formats of §4.2, in integer arithmetic, exact to
  the rounding stated in its documentation;
- a **coverage map**: one bit per run of a fixed number of pixels of a row,
  set where the source is not fully transparent. The blend visits only set
  runs, so its cost follows the covered area, not the layer's rectangle.
  The map is rebuilt for the rectangles the source's producer reports as
  changed (damage), or entirely when no damage is given;
- the ranges of the destination that were read and written, which the
  platform uses for cache invalidation before and cleaning after.

The source's damage limits the work of updating the map only. The blend
itself always covers every set run, because the destination is a fresh
frame each time (§3.1).

A platform binds buffers to slices: `composition-drm` through a mapping of a
dumb buffer or of a DMA-BUF with `DMA_BUF_IOCTL_SYNC` around the access; an
MCU backend through its own addresses and cache operations.

## 7. Trace and events

- `CETRACE` gains a `compose` line per commit with a composition: output,
  submission, *D*, the blended layers, pixels written, and the time the
  blend took when the client has set a clock (`Engine::advance_time`).
- A blended layer's buffer gets its `Released` event when the blend returns.
- No event says "presented" for a blended layer by itself: it is on screen
  when the submission showing *D* is `Presented`.

## 8. Plan of work

1. Core: the *engine-writable* flag, the layer mask of `validate`, the
   composition in `Plan`, the *blended* rule, the `Blender` trait. Tests with
   `composition-fake` and a blender over host memory, including the
   adversarial orders: a commit failure after the blend, the same buffer
   offered for two frames, a producer that does not redraw, a latch that
   arrives after the overlay has changed.
2. `composition-blend`: the blend and the coverage map, with tests against a
   floating-point reference over random pixels and rectangles.
3. `composition-drm`: a blender over mapped dumb buffers and DMA-BUFs. vkms
   test in the VM: the CRC of a frame presented with a composition equals
   the CRC of the same picture rendered flat into one buffer. That test
   checks the blend's pixels; it is not, and is not reported as, a hardware
   composition result.
4. `composition-ffi`: the flag, the mask and a C blender table, in step with
   `composition_engine.h` and `ce_abi_check`.
5. Board: the Armadillo-X2 (one plane per CRTC), on rows A1–A6 that today
   stop at `NoPlane` (`board-regression-armadillo-x2-2026-12-20.md`).

## 9. What must be measured

Tags: **observed <date>** (a bench run, the page linked), **inferred**
(arithmetic or reasoning from observed numbers or from source reading),
**not measured**. The 2026-12-26 figures are medians over 5 runs (6 on the
NanoPC-T6) of the per-run medians of 100 blends, with the run-to-run spread
((max - min) / median of the per-run medians) from
`scripts/precompose-bench-runs.py`, under the `performance` governor with the
clock and temperature recorded on the pages. The 2026-12-24 and 2026-12-25
figures are one run each, with no spread known. The 2026-12-30 figures are
medians over 5 runs (6 on the Armadillo-X2 and the NanoPC-T6; 5 on every board
of the fit-bounds pages of §9.4) of 100 iterations
each, also under `performance`, except on the Raspberry Pi 4 (`ondemand`) and
the SL1680 (`schedutil`), where the governor was left as found, and in the
default-governor sets of §9.4. A CPU blend is a timing, not a
display result; none of it counts toward M1, M2 or M3.

### 9.1 Blend time per board

`drm-harness precompose-bench`, 1920x1080 opaque overlay (2073600 covered
pixels). Paths: `blend+sync` is the in-place blend on the mapped dumb buffer
with the `DMA_BUF_IOCTL_SYNC` brackets (`blend` without them agrees except on
the OK3572-C, see §9.3);
`heap` is the same blend in ordinary `Vec<u32>` memory; `shadow-blend` blends
the overlay, read from its mapped buffer, into a cached heap shadow of the
output; `shadow-copy` copies the covered rectangle from the shadow into the
mapped dumb buffer; `shadow` is both in the same iteration (so it is not
exactly the sum of the other two medians). The shadow is assumed to hold the
base already; refreshing it is only in the `shadow-refresh` figures of Table
9.1c and the one-frame figures of Table 9.1e, and the scanout is not in any
figure of this subsection (presented frames are in §9.4). Times are
ms per frame (ns per covered pixel in brackets where a page gives it); the two
ratios are medians divided by the `blend+sync` median (computed, inferred).
The runs script prints `n/a` for its ratio columns, so the ratios come from
its medians. The pages carry the other sizes and kinds (`premul100`,
`premul25`).

Table 9.1a, runs of 2026-12-26, 2026-12-27, 2026-12-28, 2026-12-29 and 2026-12-31 (all figures observed on the
date of the page in the last column; ratios inferred):

| board / core (runs) | blend+sync | heap | shadow-blend | shadow-copy | shadow (total) | shadow : blend+sync | heap : blend+sync | spread, blend+sync / heap / shadow | page |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 at 2.4 GHz (5) | 440.7 ms (212.5) | 17.3 ms (8.3) | 131.2 ms | 1.4 ms | 132.6 ms (64.0) | 0.30 | 0.039 | 0.01 / 0.13 / 0.06 % | [observed 2026-12-26](observed/precompose-bench-rpi5-2026-12-26.md) |
| Raspberry Pi 5, A76 core 0 at 2.4 GHz (5, performance) | 440.820 ms (212.59) | 17.330 ms (8.36) | 131.394 ms | 1.406 ms | 132.800 ms (64.04) | 0.30 | 0.039 | 0.02 / 0.24 / 0.07 % | [observed 2026-12-28](observed/precompose-bench-rpi5-2026-12-28.md) |
| Raspberry Pi 5, A76 core 1 at 2.4 GHz (5, performance) | 440.632 ms (212.50) | 17.318 ms (8.35) | 131.344 ms | 1.392 ms | 132.734 ms (64.01) | 0.30 | 0.039 | 0.01 / 0.29 / 0.04 % | [observed 2026-12-28](observed/precompose-bench-rpi5-2026-12-28.md) |
| Raspberry Pi 5, A76 core 3 at 2.4 GHz (5, performance) | 440.663 ms (212.51) | 17.321 ms (8.35) | 131.431 ms | 1.374 ms | 132.787 ms (64.04) | 0.30 | 0.039 | 0.01 / 1.47 / 0.13 % | [observed 2026-12-28](observed/precompose-bench-rpi5-2026-12-28.md) |
| Armadillo-X2, A53 at 1.6 GHz (5, unpinned) | 494.2 ms (238.3) | 59.7 ms (28.8) | 276.0 ms | 3.5 ms | 279.5 ms (134.8) | 0.57 | 0.121 | 0.01 / 0.17 / 0.27 % | [observed 2026-12-26](observed/precompose-bench-armadillo-x2-2026-12-26.md) |
| NanoPC-T6, A76 at 2.4 GHz (6) | 587.1 ms (283.1) | 19.0 ms (9.2) | 156.7 ms | 2.1 ms | 159.1 ms (76.7) | 0.27 | 0.032 | 0.70 / 0.10 / 1.98 % | [observed 2026-12-26](observed/precompose-bench-nanopc-t6-2026-12-26.md) |
| NanoPC-T6, A55 at 1.8 GHz (6) | 427.2 ms (206.0) | 51.3 ms (24.7) | 228.2 ms | 1.3 ms | 229.5 ms (110.7) | 0.54 | 0.120 | 0.19 / 0.18 / 0.05 % | [observed 2026-12-26](observed/precompose-bench-nanopc-t6-2026-12-26.md) |
| NanoPC-T6, A76 core cpu6 (policy6) at 2.4 GHz (6, performance) | 593.874 ms (286.40) | 18.957 ms (9.14) | 162.303 ms | 2.107 ms | 164.888 ms (79.52) | 0.278 | 0.032 | 0.19 / 0.56 / 5.63 % | [observed 2026-12-29](observed/precompose-bench-nanopc-t6-2026-12-29.md) |
| NanoPC-T6, A55 core cpu2 (policy0) at 1.8 GHz (6, performance) | 434.252 ms (209.42) | 50.219 ms (24.22) | 229.603 ms | 1.252 ms | 230.874 ms (111.34) | 0.532 | 0.116 | 0.65 / 0.09 / 0.03 % | [observed 2026-12-29](observed/precompose-bench-nanopc-t6-2026-12-29.md) |
| STM32MP257F-DK, A35 at 1.5 GHz (5) | 745.0 ms (359.3) | 92.8 ms (44.8) | 363.9 ms | 4.9 ms | 368.8 ms (177.9) | 0.50 | 0.125 | 0.08 / 0.38 / 0.33 % | [observed 2026-12-26](observed/precompose-bench-stm32mp257f-dk-2026-12-26.md) |
| STM32MP257F-DK, A35 at 1.5 GHz, Weston running (5, performance) | 745.784 ms (359.66) | 92.823 ms (44.76) | 364.517 ms | 4.929 ms | 369.509 ms (178.20) | 0.495 | 0.124 | 0.13 / 0.18 / 0.55 % | [observed 2026-12-27](observed/precompose-bench-stm32mp257f-dk-2026-12-27.md) |
| OK3572-C, A53 at 2112 MHz (5, performance) | 562.7 ms (271.4) | 46.1 ms (22.2) | 292.9 ms | 3.9 ms | 296.8 ms (143.2) | 0.53 | 0.082 | 21.49 / 0.15 / 0.14 % | [observed 2026-12-27](observed/precompose-bench-ok3572-c-2026-12-27.md) |
| OK3572-C, A73 at 2208 MHz (5, performance) | 473.1 ms (228.2) | 41.3 ms (19.9) | 290.0 ms | 1.7 ms | 291.7 ms (140.7) | 0.62 | 0.087 | 20.27 / 0.05 / 0.49 % | [observed 2026-12-27](observed/precompose-bench-ok3572-c-2026-12-27.md) |
| OK3572-C, A53 core cpu4 (policy4) at 2112 MHz, Weston running (5, performance) | 560.714 ms (270.41) | 45.799 ms (22.09) | 292.357 ms | 3.875 ms | 296.331 ms (142.90) | 0.528 | 0.082 | 18.05 / 0.17 / 0.11 % | [observed 2026-12-28](observed/precompose-bench-ok3572-c-2026-12-28.md) |
| OK3572-C, A73 core cpu7 (policy6) at 2208 MHz, Weston running (5, performance) | 436.084 ms (210.30) | 41.391 ms (19.96) | 287.136 ms | 1.623 ms | 288.820 ms (139.28) | 0.662 | 0.095 | 18.36 / 0.07 / 0.14 % | [observed 2026-12-28](observed/precompose-bench-ok3572-c-2026-12-28.md) |
| Raspberry Pi 4, A72 at 1.8 GHz (6, performance); clipped: output only 1080x1080, 1166400 covered pixels, not a 1920x1080 frame | 283.9 ms (243.4) | 20.6 ms (17.7) | 173.5 ms | 4.3 ms | 178.1 ms (152.7) | 0.63 | 0.073 | 0.04 / 0.12 / 0.24 % | [observed 2026-12-27](observed/precompose-bench-rpi4-2026-12-27.md) |
| Verdin AM62P, A53 at 1.4 GHz under Torizon (6, performance); clipped: output only 1024x600, 614400 covered pixels, not a 1920x1080 frame | 265.7 ms (432.5) | 20.8 ms (33.8) | 121.7 ms | 1.7 ms | 123.4 ms (200.8) | 0.46 | 0.078 | 0.28 / 1.20 / 0.20 % | [observed 2026-12-27](observed/precompose-bench-verdin-am62p-2026-12-27.md) |
| SL1680, A73 at 2100 MHz (6, schedutil, governor not pinned; run 3 restarted after a 1 h 5 min gap) | 563.6 ms (271.8) | 44.0 ms | 283.3 ms | 1.7 ms | 285.1 ms (137.5) | 0.51 | 0.078 | 0.07 / 0.08 / 0.28 % | [observed 2026-12-27](observed/precompose-bench-sl1680-2026-12-27.md) |
| SL1680, A73 core cpu3 at 2100 MHz (6, schedutil, governor not pinned; two sessions 9 min apart) | 563.564 ms (271.78) | 44.053 ms (21.24) | 283.373 ms | 1.769 ms | 285.138 ms (137.51) | 0.506 | 0.078 | 0.01 / 0.34 / 0.04 % | [observed 2026-12-29](observed/precompose-bench-sl1680-2026-12-29.md) |
| i.MX 8M Nano EVK, A53 at 1.5 GHz (5, performance, unpinned) | 727.935 ms (351.05) | 122.779 ms (59.21) | 348.449 ms | 5.828 ms | 354.291 ms (170.86) | 0.487 | 0.169 | 0.10 / 0.55 / 0.21 % | [observed 2026-12-31](observed/precompose-bench-imx8m-nano-evk-2026-12-31.md) |

Across all twelve cases of each page (three kinds at 64x64, 256x256, 1920x120
and 1920x1080), `shadow : blend+sync` is 0.30 to 0.45 on the Pi 5, 0.56 to 0.83
on the X2, 0.27 to 0.44 on the T6 A76, 0.54 to 0.81 on the T6 A55 and 0.50 to
0.82 on the A35 (observed 2026-12-26, ratios inferred). The 1920x1080
`premul25` case (518400 covered pixels) gives 0.40, 0.83, 0.42, 0.80 and 0.78
in the same order. In the 1920x1080 rows of the table the spreads over runs are
under 2 %, except `blend+sync` in the four OK3572-C rows (21.49, 20.27, 18.05
and 18.36 %) and `shadow` on the T6 cpu6 (5.63 %). Outside those rows and
columns the pages name further exceptions: the T6 A76 64x64 rows
(`heap` excepted) spread 27 to 114 % over runs and its 256x256 `premul25` row
24 % (observed 2026-12-26; cause **not measured**), and the
`shadow-copy` of small overlays spreads 3 to 36 % on the
X2 (absolute under 0.2 ms) and 5.9 to 6.8 % on the A35 at 1920x1080 (about
0.3 ms).
The X2 ran unpinned because the board has no `taskset`, and the Nano ran
unpinned although it has one (observed 2026-12-31); the others were pinned to
one core.

The SL1680 row is the one row of Table 9.1a not run under `performance`: the
governor file could not be written, so the board ran `schedutil`, with the
clock at 2100 MHz in all 5322 samples (observed 2026-12-27). Its six runs are
not contiguous: run 3 was restarted after a gap of 1 h 5 min, and the two
halves agree. Its `heap` figure has no ns per pixel on the page, so none is
given. Mapping attribute: **not measured**.

The SL1680 was run again on 2026-12-29 on cpu3, still under `schedutil` (the
governor file is root-owned and not writable by the session user, so
`performance` was not pinned then; a later session pinned it and timed 960x540
only, `blend+sync` 116.011 ms, [observed 2026-12-31](observed/presented-extra-sl1680-2026-12-31.md)), with the clock at 2100
MHz in all 3941 samples; two sessions 9 min apart. Its `blend+sync`, `heap`
and `shadow` medians agree with 2026-12-27 to within 0.12 % at 1920x1080 opaque
(inferred). The two T6 rows of 2026-12-29 are cpu6 (the other A76 pair, within
1 % of cpu4 on every large case) and cpu2 (another A55 core, 1 to 4 % slower
than cpu0; whether that is the core or the session was not separated). The
T6 cpu6 small cases spread 42 to 81 % over runs as on cpu4. In the three
1920x1080 rows of 2026-12-29 in Table 9.1a the spreads over runs are under 2 %,
except `shadow` on the T6 cpu6 (5.63 %). The mapping attribute is **not
measured** on these pages.

The Nano row (observed 2026-12-31; ratios inferred): governor `performance`,
restored to `ondemand` afterwards; 1500000 kHz in all 5630 clock samples; one
temperature zone (`cpu-thermal`), 47.0 °C before, 48.0 to 52.0 °C over the
runs, 50.0 °C after; not pinned to a core. The attached sink had no 1920x1080
mode, so the output size was given by hand: the buffers are 1920x1080 and
nothing was shown. Over all twelve cases `shadow : blend+sync` is 0.485 to
0.822. Mapping attribute: **not measured**.

Table 9.1c, the two opt-in paths, 1920x1080 opaque (2073600 covered pixels),
`performance` governor except the SL1680 row (`schedutil`, not pinned), clock at
the maximum in every sample (figures observed 2026-12-27, and 2026-12-29 or
2026-12-31 where the page column says so; ratios inferred). `shadow-heapsrc` is
`shadow` with the overlay source in cacheable heap memory instead of the mapped
buffer (`shadow-heapsrc-blend` and `shadow-heapsrc-copy` are its two parts, as
for `shadow`). `shadow-refresh` copies the shadow's rectangle from the mapped
base into the heap shadow; its `covered=` is the whole destination rectangle, so
its ns per pixel compares with the copy paths, not with the blend paths. Where
`shadow-refresh` is set against `shadow` below, it is a full-rectangle refresh.

| board / core (runs) | shadow-heapsrc-blend | shadow-heapsrc-copy | shadow-heapsrc (spread) | shadow (spread) | shadow : shadow-heapsrc | shadow-heapsrc : blend+sync | shadow-refresh (ns/px, spread) | shadow-refresh : copy | page |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Armadillo-X2, A53 at 1.6 GHz (5, unpinned) | 59.6 ms | 3.4 ms | 63.0 ms (0.76 %) | 279.7 ms (0.35 %) | 4.4 | 0.127 | 59.6 ms (28.7, 1.41 %) | 17.5 | [observed 2026-12-27](observed/precompose-bench-armadillo-x2-2026-12-27.md) |
| NanoPC-T6, A76 at 2.4 GHz (6) | 19.0 ms | 2.1 ms | 21.1 ms (0.35 %) | 163.9 ms (2.22 %) | 7.8 | 0.036 | 8.8 ms (4.26, 1.30 %) | 4.2 | [observed 2026-12-27](observed/precompose-bench-nanopc-t6-2026-12-27.md) |
| NanoPC-T6, A55 at 1.8 GHz (6) | 49.9 ms | 1.3 ms | 51.2 ms (0.05 %) | 227.1 ms (0.82 %) | 4.4 | 0.120 | 47.0 ms (22.7, 1.82 %) | 37.7 | [observed 2026-12-27](observed/precompose-bench-nanopc-t6-2026-12-27.md) |
| NanoPC-T6, A76 core cpu6 at 2.4 GHz (6) | 18.947 ms | 2.070 ms | 21.019 ms (0.48 %) | 164.888 ms (5.63 %) | 7.8 | 0.035 | 8.839 ms (4.26, 0.67 %) | 4.2 | [observed 2026-12-29](observed/precompose-bench-nanopc-t6-2026-12-29.md) |
| NanoPC-T6, A55 core cpu2 at 1.8 GHz (6) | 49.916 ms | 1.342 ms | 51.261 ms (0.11 %) | 230.874 ms (0.03 %) | 4.5 | 0.118 | 48.641 ms (23.46, 0.07 %) | 38.9 | [observed 2026-12-29](observed/precompose-bench-nanopc-t6-2026-12-29.md) |
| SL1680, A73 core cpu3 at 2100 MHz (6, schedutil) | 43.975 ms | 1.694 ms | 45.692 ms (0.38 %) | 285.138 ms (0.04 %) | 6.2 | 0.081 | 18.078 ms (8.72, 2.47 %) | 10.2 | [observed 2026-12-29](observed/precompose-bench-sl1680-2026-12-29.md) |
| STM32MP257F-DK, A35 core cpu0 at 1.5 GHz, Weston running (5 runs of 30 iterations) | 92.817 ms | 4.925 ms | 97.799 ms (0.25 %) | 369.422 ms (0.36 %) | 3.8 | 0.131 | 72.756 ms (35.09, 1.07 %) | 14.7 | [observed 2026-12-31](observed/precompose-bench-stm32mp257f-dk-2026-12-31.md) |

The `shadow-refresh : copy` column is `shadow-refresh` over `shadow-heapsrc-copy`
(X2) or `shadow-copy` (T6), both full-rectangle copies into the mapped buffer;
the two copy paths agree to within noise. For the SL1680 row the column is
`shadow-refresh` over its `shadow-copy` (1.769 ms, page); `shadow-refresh`
ns/px there is over the frame's pixels, which equal the covered pixels at
1920x1080 opaque. For the A35 row it is `shadow-refresh`
over its `shadow-copy` (4.962 ms, computed from the raw logs), and
`shadow-heapsrc : blend+sync` divides by 744.486 ms, the one `blend+sync`
reference run of the page (30 iterations). `shadow-heapsrc : blend+sync` for the
T6 is computed here from the page's medians (21.065 / 592.493 and 51.238 /
426.137 ms); the X2 value is the page's. On the 64x64 and 256x256 rows of the
T6 A76, `shadow` and `shadow-refresh` spread 43 to 77 % over runs (cause **not
measured**). In the 1920x1080 rows of Table 9.1c the spreads over runs are
under 2 %, except `shadow` on the T6 A76 (2.22 %) and on its cpu6 (5.63 %) and
`shadow-refresh` on the SL1680 (2.47 %). The X2 ran unpinned (no `taskset`), as
on 2026-12-26, so core migration is possible.

Table 9.1d, `shadow` under `ondemand` and under `performance`, 1920x1080
opaque, median ms (spread over runs); each board's `ondemand` set is the
governor as found, `performance` was pinned and the original governor restored
afterwards (observed 2026-12-27; ratios inferred; the two opt-in paths follow
in the second table below, observed 2026-12-29):

| board / core (runs per governor) | shadow, performance | shadow, ondemand | ondemand : performance | shadow : blend+sync, performance / ondemand | clock in the `ondemand` set | page |
| --- | --- | --- | --- | --- | --- | --- |
| Armadillo-X2, A53 (5, unpinned) | 279.7 ms (0.35 %) | 280.7 ms (0.54 %) | 1.003 | 0.566 / 0.567 | 1.6 GHz in 2607 of 2608 samples | [observed 2026-12-27](observed/precompose-bench-armadillo-x2-2026-12-27.md) |
| NanoPC-T6, A76 (6) | 163.9 ms (2.22 %) | 161.2 ms (5.54 %) | 0.98 | 0.277 / 0.273 | 2.4 GHz in 2378 of 2379 samples | [observed 2026-12-27](observed/precompose-bench-nanopc-t6-2026-12-27.md) |
| NanoPC-T6, A55 (6) | 227.1 ms (0.82 %) | 227.8 ms (0.02 %) | 1.00 | 0.533 / 0.535 | 1.8 GHz in all 2618 samples | [observed 2026-12-27](observed/precompose-bench-nanopc-t6-2026-12-27.md) |

Table 9.1d (continued), `shadow`, `shadow-heapsrc` and `shadow-refresh` under
`ondemand` (as found, observed 2026-12-29) against `performance` (observed
2026-12-27), 1920x1080 opaque, median ms (spread over runs in the `ondemand`
set); ratios inferred:

| board / core (runs per governor) | path | performance | ondemand | ondemand : performance | clock in the `ondemand` set | page |
| --- | --- | --- | --- | --- | --- | --- |
| Armadillo-X2, A53 (5 performance, 6 ondemand, unpinned) | shadow | 279.704 ms | 279.656 ms (0.58 %) | 1.000 | 1.6 GHz in 1698 of 1699 samples | [observed 2026-12-29](observed/precompose-bench-armadillo-x2-2026-12-29.md) |
| Armadillo-X2, A53 (same) | shadow-heapsrc | 62.962 ms | 63.749 ms (1.22 %) | 1.013 | same | [observed 2026-12-29](observed/precompose-bench-armadillo-x2-2026-12-29.md) |
| Armadillo-X2, A53 (same) | shadow-refresh | 59.562 ms | 59.269 ms (1.61 %) | 0.995 | same | [observed 2026-12-29](observed/precompose-bench-armadillo-x2-2026-12-29.md) |
| NanoPC-T6, A76 core cpu4 (6 and 6) | shadow | 163.901 ms | 162.076 ms (2.21 %) | 0.99 | 2.4 GHz in 684 of 685 samples | [observed 2026-12-29](observed/precompose-bench-nanopc-t6-2026-12-29.md) |
| NanoPC-T6, A76 core cpu4 (same) | shadow-heapsrc | 21.065 ms | 21.104 ms (0.26 %) | 1.00 | same | [observed 2026-12-29](observed/precompose-bench-nanopc-t6-2026-12-29.md) |
| NanoPC-T6, A76 core cpu4 (same) | shadow-refresh | 8.830 ms | 8.758 ms (44.92 %) | 0.99 | same | [observed 2026-12-29](observed/precompose-bench-nanopc-t6-2026-12-29.md) |

For the two opt-in paths the `ondemand` medians are within 2 % of `performance`
over all twelve X2 cases and within 1 % for the six large T6 `shadow-heapsrc`
cases; the T6 cpu4 rows that differ more (0.85 to 1.20) have spreads of 29 to
77 % in the `ondemand` set or are small cases, and are read as noise
(inferred). The `shadow-refresh` spread of 44.92 % at 1920x1080 opaque on the
T6 is one noisy run set; the other two large `shadow-refresh` kinds spread
0.39 % and 0.64 %. The core sat at its maximum clock throughout, so this says
nothing about a short run that starts from an idle core (**not measured** in
these sets; §9.4 has one-frame runs after an idle gap).
These three paths are **not measured** on the SL1680 under `performance`, so it
has no row here.

Over all twelve cases the `shadow` medians under the two governors are within 1
% on the X2 and the T6 A55 and within 2 % on the T6 A76 (the one larger row,
64x64 premul25 at 0.90, spreads 50 to 54 % in both sets). Temperature during the
runs: X2 48 to 53 °C (two zones), T6 49.0 to 55.5 °C (A76 sets) and 50.8 to 53.6
°C (A55 sets); each governor was restored to `ondemand` and read back. Because
the core sat at its maximum clock throughout the `ondemand` sets, this says
nothing about `ondemand` on a core that starts idle for a short run
(**not measured** in these sets; see the runs after an idle gap in §9.4). The mapping attribute is **not measured** on any of these
pages.

Table 9.1e, one whole pre-composed frame on the CPU: refresh of the overlay's
rectangle from a mapped, unblended base into the heap shadow, blend into the
shadow, and copy back to the mapped buffer, timed in the same iterations (paths
`shadow-frame`, overlay source mapped, and `shadow-frame-heapsrc`, overlay
source in cacheable heap). `opaque` overlay, 1920x1080 output, `performance`
governor, clock at the maximum in every sample, unless the row says otherwise. On
the Raspberry Pi 4 and the Verdin AM62P the driver allowed `--output 1920x1080`
(observed 2026-12-30), so their full-size rows time 1920x1080 dumb buffers: a
full-size blend timing, not a displayed frame. Their second rows use the output
the board really shows, which clips the 1920x1080 overlay. Medians in ms, observed on the
date in the last column; "against the sum" is the total against
`shadow-refresh` plus the blend and copy parts of `shadow` (mapped) or
`shadow-heapsrc` (heap), measured separately in the same runs (inferred). It is
CPU time only: commit and latch are not included. A CPU blend is not hardware
composition.

| board / core (runs) | 1920x1080 mapped: refresh / blend / copy | 1920x1080 mapped: total (spread) | 1920x1080 heap: refresh / blend / copy | 1920x1080 heap: total (spread) | 960x540 total, mapped | 960x540 total, heap | against the sum, 1920x1080 mapped / heap | against the sum, 960x540 mapped / heap | page |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 core 2 at 2.4 GHz (5) | 5.118 / 131.233 / 1.378 | 137.731 (0.04 %) | 5.119 / 17.309 / 1.330 | 23.754 (0.20 %) | 34.374 | 6.031 | +0.06 / -0.07 % | +0.03 / -0.38 % | [observed 2026-12-30](observed/precompose-bench-rpi5-2026-12-30.md) |
| OK3572-C, A53 core cpu0 at 2112 MHz, Weston running (5) | 65.458 / 291.232 / 3.726 | 360.468 (0.20 %) | 63.684 / 45.904 / 3.567 | 113.573 (2.39 %) | 90.773 | 29.393 | -0.11 / -0.95 % | -0.03 / +0.28 % | [observed 2026-12-30](observed/precompose-bench-ok3572-c-2026-12-30.md) |
| OK3572-C, A73 core cpu6 at 2208 MHz, Weston running (5) | 18.036 / 288.692 / 1.706 | 308.407 (0.22 %) | 16.683 / 39.339 / 1.717 | 57.797 (5.65 %) | 77.488 | 14.946 | -0.00 / -2.21 % | +0.18 / -0.79 % | [observed 2026-12-30](observed/precompose-bench-ok3572-c-2026-12-30.md) |
| Armadillo-X2, A53 at 1.6 GHz (6, unpinned) | 59.018 / 276.124 / 3.502 | 338.742 (0.82 %) | 58.926 / 59.569 / 3.400 | 122.042 (1.67 %) | 85.068 | 30.961 | +0.08 / -0.21 % | +0.12 / -0.02 % | [observed 2026-12-30](observed/precompose-bench-armadillo-x2-2026-12-30.md) |
| NanoPC-T6, A76 core cpu4 at 2.4 GHz (6) | 8.727 / 166.535 / 2.158 | 178.275 (4.27 %) | 8.780 / 19.024 / 2.104 | 29.959 (10.56 %) | 42.618 | 7.742 | -1.43 / -0.80 % | -0.07 / +0.41 % | [observed 2026-12-30](observed/precompose-bench-nanopc-t6-2026-12-30.md) |
| NanoPC-T6, A55 core cpu0 at 1.8 GHz (6) | 46.608 / 232.800 / 1.272 | 280.687 (0.04 %) | 46.758 / 51.108 / 1.318 | 99.217 (0.11 %) | 70.439 | 25.156 | +0.08 / +0.28 % | -0.10 / -0.48 % | [observed 2026-12-30](observed/precompose-bench-nanopc-t6-2026-12-30.md) |
| Raspberry Pi 4, A72 core cpu2 at 1.8 GHz (5, `ondemand`, not pinned); full-size buffers, not a displayed frame | 16.127 / 308.560 / 3.634 | 328.377 (0.09 %) | 16.123 / 36.829 / 3.451 | 56.407 (0.48 %) | 82.506 | 14.390 | +0.10 / +0.04 % | -0.12 / -1.19 % | [observed 2026-12-30](observed/precompose-bench-rpi4-2026-12-30.md) |
| Raspberry Pi 4, same core and governor (5); output 1080x1080, so the 1920x1080 columns are a clipped 1080x1080 overlay | 9.027 / 173.433 / 5.308 | 187.917 (0.56 %) | 9.026 / 20.734 / 4.901 | 34.717 (2.19 %) | 82.743 | 14.567 | +0.33 / +2.38 % | -0.02 / -0.64 % | [observed 2026-12-30](observed/precompose-bench-rpi4-2026-12-30.md) |
| Verdin AM62P, A53 core cpu0 at 1.4 GHz under Torizon, a display demo running on the other cores (5); full-size buffers, not a displayed frame | 87.308 / 412.434 / 5.297 | 505.556 (0.28 %) | 86.788 / 70.694 / 5.323 | 163.070 (0.81 %) | 127.214 | 41.963 | +0.12 / -0.36 % | +0.38 / +0.76 % | [observed 2026-12-30](observed/precompose-bench-verdin-am62p-2026-12-30.md) |
| Verdin AM62P, same core and conditions (5); output 1024x600, so the 1920x1080 columns are a clipped 1024x600 overlay | 25.749 / 121.566 / 1.626 | 148.989 (0.33 %) | 25.719 / 20.890 / 1.618 | 48.317 (0.78 %) | 125.906 | 41.399 | +0.01 / -0.02 % | +0.03 / -0.08 % | [observed 2026-12-30](observed/precompose-bench-verdin-am62p-2026-12-30.md) |
| SL1680, A73 core cpu3 at 2100 MHz in 3218 of 3220 samples (5, `schedutil`, not pinned) | 17.440 / 283.562 / 1.787 | 302.654 (0.09 %) | 17.436 / 43.933 / 1.699 | 63.149 (1.56 %) | 75.581 | 15.713 | -0.27 / -1.28 % | -0.31 / -2.67 % | [observed 2026-12-30](observed/precompose-bench-sl1680-2026-12-30.md) |
| STM32MP257F-DK, A35 core cpu0 at 1.5 GHz, Weston running (5 runs of 30 iterations) | 73.351 / 364.376 / 5.205 | 443.362 (0.64 %) | 73.365 / 92.766 / 4.845 | 170.969 (0.75 %) | 110.895 | 43.148 | +0.35 / +0.28 % | -0.03 / -0.51 % | [observed 2026-12-31](observed/precompose-bench-stm32mp257f-dk-2026-12-31.md) |

The parts are medians of their own, so they need not add up exactly to the
total. The refresh and the copy move the whole rectangle for every kind (read
from source); the pages carry `premul100`, `premul25` and the smaller sizes.
Which sizes fit one frame is in §9.4, with the default governor against
`performance`, and the agreement with the sum in §9.5. The mapping attribute is
**not measured** on these pages. Under `performance` the Pi 4 and the SL1680 ran
`shadow-frame` (mapped source) only later, as the bench reference of a
presented session, 3 runs each, `opaque`: on the SL1680
75.548 ms at 960x540 ([observed 2026-12-31](observed/presented-extra-sl1680-2026-12-31.md)),
and on the Pi 4 with the 1080x1080 output
82.759 ms at 960x540 and 46.970 ms at 540x540 ([observed 2027-01-01](observed/presented-compose-rpi4-2027-01-01.md)).
At 960x540 both are within 0.1 % of the rows above (inferred).

Table 9.1f, the same frame with the mapped overlay first copied to heap inside
the timed iteration (path `shadow-frame-copysrc`: refresh, overlay copy, blend
into the shadow, copy back; source option S3 of
[`drm-blender-shadow-options.md`](drm-blender-shadow-options.md)), beside
`shadow-frame` (mapped source) and `shadow-frame-heapsrc` (heap source, copied
before the timing) from the same runs. Each cell is the three median totals in
ms, `mapped / heap / copied`; medians of 5 runs of 100 iterations (30 on the
STM32MP257F-DK), observed on the date of the page.
The governor is `performance` except on the Raspberry Pi 4
(`ondemand`) and the SL1680 (`schedutil`). A mark is a fit in 16.667 ms
(**inferred**): `\*` by median and by the largest single iteration, `†` by
median only; no mark, neither. The Pi 4 and AM62P buffers are full size and not
displayed, and a display demo ran on the AM62P. CPU time only; a CPU blend is not
hardware composition.

| board / core | size | `opaque`: mapped / heap / copied | `premul100`: mapped / heap / copied | `premul25`: mapped / heap / copied | page |
| --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | 960x540 | 34.359 / 6.025\* / 7.353\* | 36.169 / 6.424\* / 7.732\* | 13.988\* / 3.288\* / 4.625\* | [2026-12-30](observed/precompose-bench-copysrc-rpi5-2026-12-30.md) |
| Raspberry Pi 5, A76 | 1920x1080 | 137.724 / 23.773 / 28.909 | 145.235 / 25.366 / 30.397 | 55.780 / 12.883\* / 18.067 | [2026-12-30](observed/precompose-bench-copysrc-rpi5-2026-12-30.md) |
| OK3572-C, A53 | 960x540 | 90.887 / 29.351 / 45.981 | 95.583 / 30.981 / 47.288 | 84.808 / 22.492 / 38.701 | [2026-12-30](observed/precompose-bench-copysrc-ok3572-c-2026-12-30.md) |
| OK3572-C, A53 | 1920x1080 | 362.198 / 114.869 / 181.244 | 380.776 / 121.580 / 188.061 | 338.118 / 88.137 / 153.461 | [2026-12-30](observed/precompose-bench-copysrc-ok3572-c-2026-12-30.md) |
| OK3572-C, A73 | 960x540 | 77.582 / 15.589\* / 19.985 | 83.517 / 16.202† / 20.680 | 72.653 / 8.628\* / 13.099\* | [2026-12-30](observed/precompose-bench-copysrc-ok3572-c-2026-12-30.md) |
| OK3572-C, A73 | 1920x1080 | 309.694 / 61.008 / 78.827 | 334.710 / 64.614 / 80.782 | 290.888 / 32.121 / 51.992 | [2026-12-30](observed/precompose-bench-copysrc-ok3572-c-2026-12-30.md) |
| Armadillo-X2, A53 (unpinned) | 960x540 | 84.939 / 30.794 / 45.586 | 89.520 / 32.710 / 47.587 | 76.009 / 21.971 / 36.963 | [2026-12-31](observed/precompose-bench-copysrc-armadillo-x2-2026-12-31.md) |
| Armadillo-X2, A53 (unpinned) | 1920x1080 | 338.387 / 121.769 / 181.451 | 356.969 / 128.619 / 187.927 | 302.988 / 86.753 / 145.159 | [2026-12-31](observed/precompose-bench-copysrc-armadillo-x2-2026-12-31.md) |
| NanoPC-T6, A76 | 960x540 | 42.576 / 7.776\* / 10.084\* | 44.870 / 8.093\* / 10.397\* | 20.180 / 4.608\* / 6.991\* | [2026-12-31](observed/precompose-bench-copysrc-nanopc-t6-2026-12-31.md) |
| NanoPC-T6, A76 | 1920x1080 | 180.394 / 29.919 / 38.793 | 191.090 / 32.220 / 41.508 | 84.299 / 18.119 / 26.941 | [2026-12-31](observed/precompose-bench-copysrc-nanopc-t6-2026-12-31.md) |
| NanoPC-T6, A55 | 960x540 | 70.402 / 25.130 / 36.652 | 74.422 / 26.323 / 37.899 | 62.970 / 17.099 / 28.770 | [2026-12-31](observed/precompose-bench-copysrc-nanopc-t6-2026-12-31.md) |
| NanoPC-T6, A55 | 1920x1080 | 280.337 / 98.980 / 145.864 | 296.007 / 103.775 / 151.763 | 251.632 / 68.102 / 117.195 | [2026-12-31](observed/precompose-bench-copysrc-nanopc-t6-2026-12-31.md) |
| Raspberry Pi 4, A72 (`ondemand`; not displayed) | 960x540 | 82.733 / 14.535† / 18.573 | 87.825 / 16.152† / 20.319 | 35.305 / 8.790\* / 12.859\* | [2026-12-31](observed/precompose-bench-copysrc-rpi4-2026-12-31.md) |
| Raspberry Pi 4, A72 (`ondemand`; not displayed) | 1920x1080 | 329.079 / 56.504 / 72.393 | 349.508 / 62.000 / 78.061 | 140.216 / 33.194 / 49.432 | [2026-12-31](observed/precompose-bench-copysrc-rpi4-2026-12-31.md) |
| Verdin AM62P, A53 (not displayed) | 960x540 | 126.383 / 41.573 / 63.463 | 133.649 / 43.903 / 65.871 | 115.697 / 30.829 / 52.742 | [2026-12-31](observed/precompose-bench-copysrc-verdin-am62p-2026-12-31.md) |
| Verdin AM62P, A53 (not displayed) | 1920x1080 | 504.784 / 163.325 / 250.995 | 532.904 / 172.532 / 259.466 | 461.219 / 121.803 / 208.365 | [2026-12-31](observed/precompose-bench-copysrc-verdin-am62p-2026-12-31.md) |
| SL1680, A73 (`schedutil`) | 960x540 | 75.731 / 15.886† / 20.219 | 82.098 / 16.911 / 21.318 | 71.443 / 8.665\* / 12.981\* | [2026-12-31](observed/precompose-bench-copysrc-sl1680-2026-12-31.md) |
| SL1680, A73 (`schedutil`) | 1920x1080 | 302.891 / 62.765 / 81.370 | 328.306 / 65.608 / 84.432 | 286.515 / 33.846 / 52.603 | [2026-12-31](observed/precompose-bench-copysrc-sl1680-2026-12-31.md) |
| STM32MP257F-DK, A35 | 960x540 | 110.895 / 43.148 / 61.795 | 115.948 / 44.729 / 63.275 | 96.308 / 28.846 / 47.152 | [2026-12-31](observed/precompose-bench-stm32mp257f-dk-2026-12-31.md) |
| STM32MP257F-DK, A35 | 1920x1080 | 443.362 / 170.969 / 244.451 | 463.338 / 176.706 / 249.717 | 384.671 / 114.122 / 187.020 | [2026-12-31](observed/precompose-bench-stm32mp257f-dk-2026-12-31.md) |

At these two sizes (fits inferred), by median and by largest iteration alike,
the copied source fits no 1920x1080 case. At 960x540 it fits all three kinds on
the Pi 5 and the T6 A76, and `premul25` only on the OK3572-C A73, the Pi 4 and
the SL1680. Where it fits there and the mapped source does not: `opaque` and
`premul100` on the Pi 5, all three kinds on the T6 A76 and `premul25` on the
other three. The other governor's sets, where a page has them, give the same
fits at these two sizes (inferred).

Over every size and kind of these sets the copied-source median is 0.166 to
0.566 of the mapped-source one and 1.18 to 1.78 times the heap-source one
(inferred). Of the cases where the heap source fits and the mapped one does not,
at any tested size (sizes and kinds as each page ran them; inferred):

| board / core | by median: cases, copied source also fits, misses | by largest iteration: cases, copied source also fits |
| --- | --- | --- |
| Raspberry Pi 5, A76 | 3, 2; misses 1920x1080 `premul25` (18.067 ms) | 3, 2 (`ondemand`: 4, 3) |
| OK3572-C, A53 | 3, 0; misses 1920x120, all kinds | 3, 0 |
| OK3572-C, A73 | 6, 4; misses 960x540 `opaque` (19.985 ms) and `premul100` (20.680 ms) | 5, 4 |
| Armadillo-X2, A53 | 3, 1; misses 1920x120 `opaque` and `premul100` | 3, 1 (1920x120 `premul25`, 0.005 ms to spare, so not a clear fit; `ondemand`: 3, 0) |
| NanoPC-T6, A76 | 5, 5 | 5, 5 |
| NanoPC-T6, A55 | 3, 2; misses 1920x120 `premul100` (16.733 ms) | 2, 1 (`ondemand`: 3, 1) |
| Raspberry Pi 4, A72 | 5, 3; misses 960x540 `opaque` (18.573 ms) and `premul100` (20.319 ms) | 4, 4 |
| Verdin AM62P, A53 | 2, 1; misses 640x360 `premul25` (23.664 ms) | 4, 3 (`schedutil`: 3, 3) |
| SL1680, A73 | 5, 4; misses 960x540 `opaque` (20.219 ms) | 4, 4 |
| STM32MP257F-DK, A35 | 1, 0; misses 1920x120 `premul25` (20.557 ms) | 3, 2 |

On the T6 A55 under `performance` the copied source also fits 1920x120 `opaque`
by largest iteration where the heap source does not (one iteration of 20.521 ms,
observed 2026-12-31).
The bench refreshes the shadow for `opaque` overlays too, so every `opaque` total
here includes a refresh; a copied-source frame without it was **not measured**.
Measured without a refresh are `shadow` and `shadow-heapsrc` (§9.4) and the
bench path `direct`, which copies an `opaque` overlay from its mapped buffer
straight into the mapped output, with no shadow. Its medians at 960x540, under
the governors of Table 9.1f:
1.476 ms on the Pi 5 ([observed 2026-12-30](observed/precompose-bench-map-direct-rpi5-2026-12-30.md)),
1.890 ms on the T6 A76 and 6.165 ms on its A55 ([observed 2026-12-30](observed/precompose-bench-map-direct-nanopc-t6-2026-12-30.md)),
2.693 ms on the Pi 4 ([observed 2026-12-30](observed/precompose-bench-map-direct-rpi4-2026-12-30.md)),
7.337 ms on the X2 ([observed 2026-12-30](observed/precompose-bench-map-direct-armadillo-x2-2026-12-30.md)),
8.367 ms on the OK3572-C A53 and 10.066 ms on its A73 ([observed 2026-12-30](observed/precompose-bench-map-direct-ok3572-c-2026-12-30.md)),
9.231 ms on the A35 ([observed 2026-12-31](observed/precompose-bench-stm32mp257f-dk-2026-12-31.md)),
9.893 ms on the SL1680 ([observed 2026-12-30](observed/precompose-bench-map-direct-sl1680-2026-12-30.md)) and
11.530 ms on the AM62P ([observed 2026-12-30](observed/precompose-bench-map-direct-verdin-am62p-2026-12-30.md)).
This is a bench time, not a presented frame.

Table 9.1b, earlier single runs without the shadow path (observed on the dates
shown; `heap : blend` is heap time over `blend` time, computed, inferred; no
spread known). These are the rows not re-run on 2026-12-26 and the earlier
figure of each re-run board for comparison:

| board / core | blend | blend+sync | heap | heap : blend | shadow | page |
| --- | --- | --- | --- | --- | --- | --- |
| Armadillo-X2, A53 (i.MX8M Plus) | 237.0 ns, 491.4 ms | 237.0 ns, 491.4 ms | 28.9 ns, 59.9 ms | 0.122 | not measured | [observed 2026-12-25](observed/precompose-bench-armadillo-x2-2026-12-25.md); earlier mapped-only run [observed 2026-12-24](board-regression-armadillo-x2-precompose-2026-12-24.md) |
| NanoPC-T6, A76 (RK3588) | 288.5 ns, 598.3 ms | 289.2 ns, 599.7 ms | 9.2 ns, 19.0 ms | 0.032 | not measured | [observed 2026-12-25](observed/precompose-bench-nanopc-t6-2026-12-25.md) (A76 mapped runs noisy: min 396 ms, max 675 ms) |
| NanoPC-T6, A55 (RK3588) | 208.8 ns, 433.0 ms | 208.8 ns, 433.0 ms | 24.2 ns, 50.1 ms | 0.116 | not measured | [observed 2026-12-25](observed/precompose-bench-nanopc-t6-2026-12-25.md) |
| OK3572-C, A53 (RK3572) | 285.7 ns, 592.3 ms | 286.5 ns, 594.1 ms | 22.2 ns, 46.0 ms | 0.078 | not measured | [observed 2026-12-25](observed/precompose-bench-ok3572-c-2026-12-25.md) |
| OK3572-C, A73 (RK3572) | 324.6 ns, 673.2 ms | 326.3 ns, 676.6 ms | 20.0 ns, 41.5 ms | 0.062 | not measured | [observed 2026-12-25](observed/precompose-bench-ok3572-c-2026-12-25.md) |
| STM32MP257F-DK, A35 | 358.3 ns, 743.0 ms | 358.6 ns, 743.6 ms | 44.5 ns, 92.2 ms | 0.124 | not measured | [observed 2026-12-24](observed/precompose-bench-stm32mp257f-dk-2026-12-24.md) |
| Raspberry Pi 4, A72 (output only 1080x1080, so 1166400 covered pixels, not a 1920x1080 frame) | 235.5 ns, 274.6 ms (clipped frame) | 235.5 ns, 274.7 ms (clipped frame) | 17.7 ns, 20.6 ms (clipped frame) | 0.075 | not measured | [observed 2026-12-25](observed/precompose-bench-rpi4-2026-12-25.md) |

Against the single runs, the 2026-12-26 medians agree: X2 `blend` 238.3 ns
against 237.0 and `heap` 28.8 against 28.9; T6 A76 `heap` 19.0 ms against 19.0
ms; T6 A55 51.3 ms against 50.1 ms; A35 `blend` 359.3 ns against 358.3 and
`heap` 92.8 ms against 92.2 ms (observed 2026-12-25 and 2026-12-26). The T6
A76 mapped blend is steadier over runs under the pinned `performance` governor
(`blend+sync` per-run medians 584.3 to 588.4 ms) than the single run was (min
396, max 675 ms); the 2026-12-25 `ondemand` run also showed 2.4 GHz in every
sample, so the governor was not the cause (observed 2026-12-26).

Other rows:

| board | state |
| --- | --- |
| i.MX 8M Nano EVK, A53 | earlier single run, mapped path only, 364 ns per covered pixel ([observed 2026-12-24](precompose-bench-imx8m-nano-evk-2026-12-24.md)); the runs with the heap and shadow paths are in Table 9.1a (351.05 ns, 3.7 % lower for this case; [observed 2026-12-31](observed/precompose-bench-imx8m-nano-evk-2026-12-31.md); cause **not measured**) |
| tailvision-01 (SG2002, riscv64 C906) | **not measured, no DRM output**: kernel 5.10.4 has no `/dev/dri` and no `/sys/class/drm` ([observed 2026-12-26](observed/precompose-bench-tailvision-01-2026-12-26.md)) |
| MCU core (RT1170 and similar) | **Not measured:** the same on an MCU core (plan #490) |

Conditions recorded on the 2026-12-26 pages (observed 2026-12-26): governor
pinned to `performance` and restored (Pi 5 `ondemand`, X2 `ondemand`, T6
`ondemand`, A35 `schedutil`); every clock sample at the maximum (Pi 5 2.4 GHz,
2726 samples; X2 1.6 GHz, 4075; T6 A76 2.4 GHz, 4095; T6 A55 1.8 GHz, 4143; A35
1.5 GHz, 5751); SoC temperature during the runs 45.8 to 51.3 °C (Pi 5), 49 to
56 °C (X2, two zones), 47.2 to 52.7 °C (T6) and 45.1 to 49.2 °C (A35); no
throttling is visible in the clock samples. Clocks of the 2026-12-25 runs: X2
1.6 GHz (622 of 623 samples), T6 A76 2.4 GHz, T6 A55 1.8 GHz, Pi 4 A72 1.8 GHz
(observed 2026-12-25); the other 2026-12-24 and 2026-12-25 clocks are **not
measured**.

### 9.2 Is the arithmetic the cost, or the mapped buffer?

The mapped buffer is the cost, not the arithmetic: on every measured board the
heap blend takes 0.03 to 0.17 of the mapped `blend+sync` time (heap :
blend+sync above and heap : blend in 9.1b; mapped : heap 6 to 31 times;
observed on the dates of the pages; 0.17 is the Nano, 2026-12-31, ratios
inferred). The 2026-12-26 runs add a second
observation: `shadow-blend`, which writes into cached heap memory but reads
the overlay from a mapped buffer, is still 3.9 to 8.3 times slower than `heap`
(Pi 5 7.6, X2 4.6, T6 A76 8.3, T6 A55 4.4, A35 3.9 at 1920x1080 opaque,
observed 2026-12-26, ratios inferred); on the Nano it is 2.8 times (observed
2026-12-31, ratio inferred). So reading through the mapping is slow
and writing through it is the rest of the mapped blend's cost; the `shadow-copy`
of the covered rectangle, which only writes, costs 1.3 to 4.9 ms per full frame
(0.6 to 2.4 ns per covered pixel; observed 2026-12-26).

The attribution to the mapping's cache attribute is **inferred**: **the
attribute itself is not measured on any board**. The procedure of
[`dumb-buffer-mapping-attribute-readout-source.md`](dumb-buffer-mapping-attribute-readout-source.md)
(no stock interface shows it) was tried on the Pi 5, the X2, the T6 and the
A35 while the bench held its mapping, and gave only indirect facts (observed
2026-12-26): `smaps` shows the two dumb-buffer mappings `rw-s` with
`VmFlags` that name a special or mixed-map VMA and no memory type; the
`dma-coherent` property is absent on the display node (the whole device tree on
the X2); `CONFIG_PTDUMP_DEBUGFS` is not set, so `kernel_page_tables` does not
exist on any of the four (the X2 has no debugfs at all). tailvision-01 has no
DRM: not measured. Source reading predicts the same:
[`dumb-buffer-mapping-cache-source.md`](dumb-buffer-mapping-cache-source.md)
finds that mainline `mxsfb`/`lcdif`, `rockchip`, `stm` and `vc4` all map dumb
buffers with `dma_mmap_wc` or `pgprot_writecombine`, i.e. `Normal-NC` on arm64
(uncached reads of the destination, write-combined writes); that is read from
source for the mainline trees and inferred for the vendor trees (the OK3572-C
vendor tree, the Armadillo `-at` and the ST kernels), and for the Pi 5 the
vc4 case is inferred from the missing `dma-coherent` and the observed gap. The
heap path is not free: 8 to 59 ns per pixel, about 20 to 90 cycles (inferred,
from the frequencies above), so the arithmetic still matters once the mapping
is cheap.

### 9.3 Cache maintenance of the covered ranges against the blend

On the OK3572-C `blend+sync` costs measurably more than `blend`; on the other
boards the difference is zero or noise, apart from small overlays noted below.
The difference is the `blend+sync` median minus the `blend` median (medians
observed on the dates given; differences and percentages inferred). The spread
is the run-to-run spread of §9, the larger of the two paths' own.

- X2: under 0.5 % in every case (observed 2026-12-25); the 2026-12-24 run
  equals it (observed 2026-12-24); on 2026-12-26 494.193 ms against 494.209 ms
  at 1920x1080 opaque (observed 2026-12-26), and at most 0.01 % on the three
  1920x1080 kinds then and on 2026-12-30 (observed 2026-12-26 and 2026-12-30).
- STM32MP257F-DK: under 0.6 % in every case, 0.6 ms of 743 ms for the full
  frame (observed 2026-12-24); on 2026-12-26 under 0.1 % at 1920x1080 and at
  most 0.8 % over all twelve cases (64x64 `premul25`, about 6 us) (observed
  2026-12-26).
- i.MX 8M Nano EVK: under 0.5 % in every case, and within 0.03 % on the three
  1920x1080 kinds (727.962 against 727.935 ms opaque; observed 2026-12-31).
- Raspberry Pi 4: within 0.1 % of `blend` in every case above 64x64 and within
  0.9 % at 64x64, where that is about 0.002 ms (observed 2026-12-25); within
  0.01 % at 1920x1080 on full-size buffers (observed 2026-12-30).
- Raspberry Pi 5: `blend` and `blend+sync` agree within 0.02 % at the large
  sizes (440.771 and 440.715 ms; observed 2026-12-26), and within 0.01 % at
  1920x1080 on every core run (observed 2026-12-26, 2026-12-28 and
  2026-12-30).
- SL1680: within 0.02 % at 1920x1080, under 0.2 ms (observed 2026-12-27 and
  2026-12-30), and at most 1.5 % at 64x64, about 0.014 ms (observed
  2026-12-30).
- Verdin AM62P: within 0.1 % at 1920x1080, clipped to 1024x600 (observed
  2026-12-27) and on full-size buffers (observed 2026-12-30), under 0.5 ms,
  inside the spread. At 64x64 `premul25` it is 4.9 % on 2026-12-27 and 1.0 %
  on 2026-12-30, 0.04 ms or less (observed on those dates).
- NanoPC-T6, A55: within 0.01 % at 1920x1080 on 2026-12-25 (observed
  2026-12-25), and on 2026-12-26 426.892 against 427.165 ms (0.06 %); at most
  0.04 % on 2026-12-30 (observed 2026-12-30).
- NanoPC-T6, A76: at 1920x1080 opaque the difference is 1.4 ms of 598 ms,
  inside that run's min-max of 396 to 675 ms (observed 2026-12-25), and 0.4 ms
  of 587 ms on 2026-12-26, inside the 0.70 % spread (observed 2026-12-26).
  `premul25` at 1920x1080 reads +1.07 % (2026-12-26) and +1.20 % (2026-12-30),
  inside spreads of 5.1 and 5.4 %, with per-run differences of both signs, and
  -2.75 % in the one run of 2026-12-25 (observed on those dates): noise, not a
  measured cost.
- OK3572-C: the sync costs time. At 1920x1080, over the runs of 2026-12-25,
  2026-12-27, 2026-12-28 and 2026-12-30 (observed on those dates; differences
  inferred):

  | core | `opaque` | `premul100` | `premul25` |
  | --- | --- | --- | --- |
  | A53 | 0.29 to 0.31 % (1.7 to 1.8 ms) | 0.31 to 0.38 % (2.2 to 2.3 ms) | 0.62 to 0.65 % (2.2 to 2.3 ms) |
  | A73 | 0.51 to 0.81 % (3.4 to 3.5 ms) | 0.91 to 0.96 % (4.7 to 5.7 ms) | 1.30 to 1.51 % (4.5 to 5.0 ms) |

  Each of these is smaller than the run-to-run spread of its set of runs (1 to
  41 %; the 2026-12-25 runs are single, with no spread), but the two paths move
  together from run to run: within a run `blend+sync` is above `blend` in every
  case of this table except one (A53 `opaque`, one run of 2026-12-28). At
  1920x120 the difference is 1.1 to 3.3 % on the A53 (0.7 to 1.6 ms) and 2.0 to
  7.8 % on the A73 (1.5 to 2.8 ms). A 64x64 overlay pays 0.5 to 1.1 ms on the
  A53 and 1.1 to 2.3 ms on the A73 (for example 64x64 `premul25`: 0.67 ms
  against 1.72 ms on the A53 and 2.89 ms on the A73, observed 2026-12-25). The
  cause is **not measured**, and the vendor driver's sync path was not read.

At 1920x1080 the sync is small against the blend: at most 1.51 % and at most
5.7 ms, both on the OK3572-C A73; on the other boards it is not separable from
noise at that size. As a share it is larger on small overlays on the OK3572-C.
On the NanoPC-T6 A76, 256x256 `premul25` differs by 0.7 to 1.4 ms in the
medians (observed 2026-12-25, 2026-12-26 and 2026-12-30), which is not separated
from noise. The `shadow` path has no sync
bracket in the bench, so its cost is also **not measured**. The reason the
sync is small on the other boards is **inferred**: for the mainline drivers
`DMA_BUF_IOCTL_SYNC` does no cache maintenance (a fence wait only, read from
source), and the mapping is non-cacheable, so there is nothing to flush; the
brackets cost only the ioctl. This does not account for the OK3572-C figures.
If a driver gave a cacheable mapping, this would change and the cost would
then be **not measured**: no board here has one. The cost of an explicit flush
of the covered ranges through a cacheable mapping is **not measured**.

### 9.4 Does the blend fit one frame at 60 Hz (16.7 ms)?

This is CPU time only: it does not include the commit, the latch window, the
producer's frame time or the time before the next latch (§2, §4), and a heap
blend would still have to reach the scanout buffer. The first table and the
text up to the one-frame path leave out the refresh of the shadow. The scenario rows A1 to A6
of `board-scenarios.md` blend one opaque XRGB8888 overlay of (w/2) x (h/2),
518400 covered pixels at 1920x1080 in every row, read from source in
[`precompose-overlay-sizes-source.md`](precompose-overlay-sizes-source.md). The
2026-12-30 runs measured 960x540 on the shadow paths, and the 2026-12-31 runs
on the A35, so every shadow cell is a measured median; the fit-bounds runs of
that day measured the in-place `blend+sync` at 960x540 on the Pi 5, the X2, the
T6 and the OK3572-C, and the mapping-cost runs of that day measured it on the Pi
4, the AM62P and the SL1680. On the A35 that figure is from one reference run
of 2026-12-31 (30 iterations, so no spread is known), and the shadow cell there is
the median of 5 runs of 30 iterations of the same day. The heap-blend column is
ns per covered pixel of the 1920x1080 opaque row times 518400, which is
**inferred** from the cost per pixel being flat across sizes (the 2026-12-24 X2
row blends measured 123.7 to 124.3 ms against 122.9 ms from this scaling,
observed 2026-12-24; the 2026-12-26 pages show the opaque ns per covered pixel
flat across the sizes; the A35 reference run measured 960x540 `heap` at 23.593
ms against its scaled 23.2 ms, [observed
2026-12-31](observed/precompose-bench-stm32mp257f-dk-2026-12-31.md)). The
measured in-place medians show how far that holds: against the scaling they
replace they are 11 % lower on the Pi 5, 5.5 % lower on the T6 A76, 16 % lower
on the OK3572-C A73, 12 % lower on the Pi 4 and the AM62P, 18 % lower on the
SL1680, 11 % lower on the A35 and within 2 % on the X2, the T6 A55 and the
OK3572-C A53 (inferred), so a scaled mapped cell can be off by that much. The
scaled cells use the medians of 2026-12-26; the Pi 4 and OK3572-C rows keep
their 2026-12-25 single runs in the scaled columns, and the AM62P and SL1680
rows scale the 2026-12-27 and 2026-12-29 medians of Table 9.1a. The Pi 4 and
AM62P mapped-blend and shadow cells are from full-size 1920x1080 buffers, not
from a displayed frame. The Pi 4 ran under `ondemand`, the AM62P under
`performance` with a display demo running and the SL1680 under `schedutil` (the
linked pages).

| board / core | mapped blend, 518400 px | fits 16.7 ms? | heap blend | fits? | shadow plus copy | fits? |
| --- | --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | 98.113 ms ([observed 2026-12-30](observed/precompose-bench-fit-bounds-rpi5-2026-12-30.md)) | no | 4.3 ms | yes | 33.084 ms ([observed 2026-12-30](observed/precompose-bench-rpi5-2026-12-30.md)) | no |
| Armadillo-X2, A53 | 122.012 ms ([observed 2026-12-30](observed/precompose-bench-fit-bounds-armadillo-x2-2026-12-30.md); observed 2026-12-24 on the row itself: 123.7 to 124.3 ms) | no | 14.9 ms | yes, 1.7 ms to spare | 70.252 ms ([observed 2026-12-30](observed/precompose-bench-armadillo-x2-2026-12-30.md)) | no |
| NanoPC-T6, A76 | 138.705 ms ([observed 2026-12-30](observed/precompose-bench-fit-bounds-nanopc-t6-2026-12-30.md)) | no | 4.7 ms | yes | 40.342 ms ([observed 2026-12-30](observed/precompose-bench-nanopc-t6-2026-12-30.md)) | no |
| NanoPC-T6, A55 | 108.595 ms ([observed 2026-12-30](observed/precompose-bench-fit-bounds-nanopc-t6-2026-12-30.md)) | no | 12.8 ms | yes | 58.929 ms ([observed 2026-12-30](observed/precompose-bench-nanopc-t6-2026-12-30.md)) | no |
| STM32MP257F-DK, A35 | 165.374 ms ([observed 2026-12-31](observed/precompose-bench-stm32mp257f-dk-2026-12-31.md)) | no | 23.2 ms | no | 92.786 ms ([observed 2026-12-31](observed/precompose-bench-stm32mp257f-dk-2026-12-31.md)) | no |
| OK3572-C, A53 (heap: 2026-12-25) | 146.734 ms ([observed 2026-12-30](observed/precompose-bench-fit-bounds-ok3572-c-2026-12-30.md)) | no | 11.5 ms | yes | 74.484 ms ([observed 2026-12-30](observed/precompose-bench-ok3572-c-2026-12-30.md)) | no |
| OK3572-C, A73 (heap: 2026-12-25) | 141.965 ms ([observed 2026-12-30](observed/precompose-bench-fit-bounds-ok3572-c-2026-12-30.md)) | no | 10.4 ms | yes | 72.910 ms ([observed 2026-12-30](observed/precompose-bench-ok3572-c-2026-12-30.md)) | no |
| Raspberry Pi 4, A72 (heap: 2026-12-25) | 107.272 ms ([observed 2026-12-30](observed/precompose-bench-map-direct-rpi4-2026-12-30.md)) | no | 9.2 ms | yes | 78.501 ms ([observed 2026-12-30](observed/precompose-bench-rpi4-2026-12-30.md)) | no |
| Verdin AM62P, A53 (heap: 2026-12-27) | 196.226 ms ([observed 2026-12-30](observed/precompose-bench-map-direct-verdin-am62p-2026-12-30.md)) | no | 17.5 ms | no | 105.032 ms ([observed 2026-12-30](observed/precompose-bench-verdin-am62p-2026-12-30.md)) | no |
| SL1680, A73 (heap: 2026-12-29) | 116.032 ms ([observed 2026-12-30](observed/precompose-bench-map-direct-sl1680-2026-12-30.md)) | no | 11.0 ms | yes | 71.675 ms ([observed 2026-12-30](observed/precompose-bench-sl1680-2026-12-30.md)) | no |

Everything in the table is **inferred** from observed numbers (dates above),
except the A1-A6 row on the X2 and the cells that link a 2026-12-30
or 2026-12-31 page, which are direct observations. So the blend of the
board-scenarios overlay does not fit one 60 Hz frame on any measured board
when the destination is the mapped dumb buffer, by 5.9 to 11.8 times; the
shadow plus copy takes 2 to 6.3 times the frame on all ten rows (eight
boards), so it does not fit either, with the overlay read from a mapped buffer. In
heap memory the blend fits on eight of the ten rows (all but the A35, which
takes 23.2 ms, and the AM62P, 17.5 ms). The `shadow` column is the bench's
shadow with the overlay in a mapped buffer. With the overlay source in
cacheable memory (`shadow-heapsrc`, Table 9.1c and §9.5), 960x540 opaque takes
4.774 ms on the Pi 5 ([observed 2026-12-30](observed/precompose-bench-rpi5-2026-12-30.md)),
16.235 ms on the X2 ([observed 2026-12-30](observed/precompose-bench-armadillo-x2-2026-12-30.md)),
5.403 ms on the T6 A76 and 13.696 ms on the T6 A55 ([observed 2026-12-30](observed/precompose-bench-nanopc-t6-2026-12-30.md)), and
13.014 ms on the OK3572-C A53 and 10.638 ms on its A73 ([observed 2026-12-30](observed/precompose-bench-ok3572-c-2026-12-30.md)),
10.476 ms on the Pi 4 with full-size buffers ([observed 2026-12-30](observed/precompose-bench-rpi4-2026-12-30.md)),
12.021 ms on the SL1680 ([observed 2026-12-30](observed/precompose-bench-sl1680-2026-12-30.md)) and
19.811 ms on the AM62P with full-size buffers ([observed 2026-12-30](observed/precompose-bench-verdin-am62p-2026-12-30.md)). All
but the AM62P are within 16.7 ms, but the X2 only by 0.4 ms (inferred), and its
largest single iteration, 17.610 ms (observed 2026-12-30, from the page's raw
logs), is not. The nine measured values are 2.0 to 5.4 % above a quarter of the 1920x1080 median of the
same runs (inferred), so the scaling is slightly low for this path. This assumes
the shadow already holds the base; refreshing it is not in these figures. On the
A35 this path takes 25.261 ms, over 16.7 ms
([observed 2026-12-31](observed/precompose-bench-stm32mp257f-dk-2026-12-31.md)).
The smaller overlays measured by the pages fit mapped
(in place, median) at 64x64 on every board of the table, all three kinds,
`blend` and `blend+sync` (0.19 to 3.5 ms, observed 2026-12-24 to
2026-12-31), and at 256x256 opaque (`blend+sync`) on the Pi 5 (12.4 ms,
observed 2026-12-26), the Pi 4 (13.2 ms, observed 2026-12-25), the SL1680
(14.7 ms, observed 2026-12-27), the X2 (15.4 ms, observed 2026-12-25) and the
T6 (A76 10.2 ms on 2026-12-25 and 16.3 ms on 2026-12-26, narrowly; A55 13.4 to
13.7 ms on those two dates; all observed), but not on the OK3572-C (A53 18.9 ms,
A73 22.2 ms, observed 2026-12-25), the AM62P (24.7 ms, observed 2026-12-27) or
the A35 (20.9 ms, observed 2026-12-24); the periods of the modes the Pi 4 and
AM62P show (16.647 and 16.994 ms) give the same result (inferred). The shadow
path fits 256x256 opaque on every board and core type of the table, and misses on
none (medians with a mapped overlay source; fits inferred): on the
Pi 5 (4.1 ms), the T6 A76 (5.0 ms), the T6 A55 (7.3 ms), the A35 (11.6 ms) and
the X2 (8.8 ms) (observed 2026-12-26), on the OK3572-C (A53 9.3 ms, A73
9.2 ms; [observed 2026-12-27](observed/precompose-bench-ok3572-c-2026-12-27.md)),
the Pi 4 (9.9 ms; [observed 2026-12-27](observed/precompose-bench-rpi4-2026-12-27.md)),
the SL1680 (9.0 ms; [observed 2026-12-27](observed/precompose-bench-sl1680-2026-12-27.md))
and the AM62P (13.5 ms; [observed 2026-12-27](observed/precompose-bench-verdin-am62p-2026-12-27.md)),
and the periods of the modes the Pi 4 and AM62P show give the same result
(inferred). Other refresh rates, other outputs and
scenes other than A1-A6 are **not measured**; the cost scales with the covered
pixels (inferred).

The Nano is not a row of the table above: its page has no 960x540 case (**not
measured**). At its tested sizes ([observed 2026-12-31](observed/precompose-bench-imx8m-nano-evk-2026-12-31.md);
fits inferred), opaque: the mapped blend fits 16.7 ms at 64x64 (1.212 ms) and
not at 256x256 (19.280 ms); the shadow plus copy fits at 256x256 (11.215 ms)
and not at 1920x120 (39.174 ms); the heap blend fits at 1920x120 (13.433 ms)
and not at 1920x1080 (122.779 ms). None of these includes a refresh.

With the refresh included, the one-frame path (Table 9.1e) was measured at
64x64, 256x256, 1920x120, 960x540 and 1920x1080. The table gives the sizes whose median total fits
16.667 ms (medians observed 2026-12-30, on the A35 2026-12-31; the fit
inferred). The two rows of the
Pi 4 and of the AM62P are the two outputs of Table 9.1e; for the full-size
buffers the 60 Hz period is a what-if, because neither board shows 1920x1080
here:

| board / core | mapped overlay source | heap overlay source | page |
| --- | --- | --- | --- |
| Raspberry Pi 5, A76 | up to 1920x120, all kinds; 960x540 `premul25` only (14.009 ms) | up to 960x540, all kinds; 1920x1080 `premul25` only (12.930 ms) | [observed 2026-12-30](observed/precompose-bench-rpi5-2026-12-30.md) |
| OK3572-C, A53 | 64x64 and 256x256, all kinds | up to 1920x120, all kinds | [observed 2026-12-30](observed/precompose-bench-ok3572-c-2026-12-30.md) |
| OK3572-C, A73 | 64x64 and 256x256, all kinds | up to 960x540, all kinds (`premul100` 15.976 ms) | [observed 2026-12-30](observed/precompose-bench-ok3572-c-2026-12-30.md) |
| Armadillo-X2, A53 | 64x64 and 256x256, all kinds | up to 1920x120, all kinds | [observed 2026-12-30](observed/precompose-bench-armadillo-x2-2026-12-30.md) |
| NanoPC-T6, A76 | 64x64 and 256x256, all kinds; 1920x120 `premul25` only (9.908 ms) | up to 960x540, all kinds | [observed 2026-12-30](observed/precompose-bench-nanopc-t6-2026-12-30.md) |
| NanoPC-T6, A55 | 64x64 and 256x256, all kinds | up to 1920x120, all kinds (960x540 `premul25` misses at 17.152 ms) | [observed 2026-12-30](observed/precompose-bench-nanopc-t6-2026-12-30.md) |
| Raspberry Pi 4, A72, full-size buffers (not displayed) | 64x64 and 256x256, all kinds; 1920x120 `premul25` only (15.460 ms, largest iteration 17.253 ms) | up to 960x540, all kinds (`premul100` 16.206 ms; largest iterations of `opaque` 17.057 ms and `premul100` 19.195 ms) | [observed 2026-12-30](observed/precompose-bench-rpi4-2026-12-30.md) |
| Raspberry Pi 4, A72, 1080x1080 output, period 16.647 ms | 64x64 and 256x256, all kinds; 1920x120 clipped to 1080x120, `premul25` only (9.114 ms) | up to 960x540, all kinds, 1920x120 clipped to 1080x120 (960x540 `premul100` 16.188 ms, largest iteration 18.698 ms) | [observed 2026-12-30](observed/precompose-bench-rpi4-2026-12-30.md) |
| Verdin AM62P, A53, full-size buffers (not displayed) | 64x64, all kinds; 256x256 `opaque` (16.409 ms) and `premul25` (14.962 ms) only, largest iterations 18.278 and 18.111 ms | 64x64 and 256x256, all kinds; 1920x120 `premul25` only (13.437 ms) | [observed 2026-12-30](observed/precompose-bench-verdin-am62p-2026-12-30.md) |
| Verdin AM62P, A53, 1024x600 panel, period 16.994 ms | 64x64, all kinds; 256x256 `opaque` (16.315 ms) and `premul25` (14.852 ms) only, largest iterations 17.845 and 17.149 ms | up to 1920x120 clipped to 1024x120, all kinds | [observed 2026-12-30](observed/precompose-bench-verdin-am62p-2026-12-30.md) |
| SL1680, A73 | 64x64 and 256x256, all kinds | up to 1920x120, all kinds; 960x540 `opaque` (15.713 ms) and `premul25` (8.628 ms) only (`premul100` misses at 16.923 ms) | [observed 2026-12-30](observed/precompose-bench-sl1680-2026-12-30.md) |
| STM32MP257F-DK, A35 | 64x64 and 256x256, all kinds (largest iterations of 256x256 `opaque` 18.831 ms and `premul25` 17.014 ms) | 64x64 and 256x256, all kinds; 1920x120 `premul25` only (12.409 ms) | [observed 2026-12-31](observed/precompose-bench-stm32mp257f-dk-2026-12-31.md) |

As a what-if, the full-size totals set against the period of the mode the board
really shows (Pi 4 16.647 ms, AM62P 16.994 ms) fit at the same sizes as against
16.667 ms (inferred).

So the board-scenarios overlay, 960x540 `opaque`, does not fit with its refresh
when the blend reads it from the mapped buffer. With a heap overlay source it
fits on five of the ten cores (fits inferred):
the Pi 5 (6.031 ms), T6 A76 (7.742 ms), OK3572-C A73 (14.946 ms), Pi 4 (14.390 ms
with full-size buffers, 14.567 ms at 1080x1080) and SL1680 (15.713 ms), observed 2026-12-30.
It does not on the X2 (30.961 ms), T6 A55 (25.156 ms), OK3572-C A53 (29.393 ms)
and AM62P (41.963 and 41.399 ms), observed 2026-12-30, nor on the A35
(43.148 ms, observed 2026-12-31). With the overlay copied
to heap inside the frame (Table 9.1f) it fits on two, the Pi 5 (7.353 ms) and
the T6 A76 (10.084 ms), observed 2026-12-30 and 2026-12-31 (fits inferred). An
`opaque` 1920x1080 overlay fits on none of the ten cores,
nor does its clipped form on the Pi 4 and the AM62P. In
every case that fits by median, the largest single iteration of the linked runs
fits too (inferred), except where the Pi 4, AM62P and A35 rows give a larger one;
the margin is 0.036 ms on the SL1680 and 0.012 ms on the Pi 4 at 1080x1080, both
960x540 `opaque`, heap (inferred). A discarded Pi 5 session of the same day had one of
18.602 ms at 1920x120 `premul100`, mapped (observed 2026-12-30). A fit is CPU time on one core
that does nothing else; commit and latch are not included, so it does not show
that a frame is presented in time.

Runs at 16:9 sizes between those narrow the limit on seven boards (5 runs per
core; `performance`, except on the Raspberry Pi 4, `ondemand`, and the SL1680,
`schedutil`, where the governor was not pinned). The Pi 4 and AM62P rows time
full-size 1920x1080 buffers that are not displayed, and the AM62P ran with a
display demo running; their fits by median are the same against the periods of
the modes they show (inferred). Each cell is the largest tested size whose
median one-frame total fits 16.667 ms and the smallest that does not, with the
medians in ms; the next column is the in-place `blend+sync` at 960x540, in ms
(medians observed 2026-12-30, fits inferred):

| board / core | kind | mapped overlay source: fits / does not | heap overlay source: fits / does not | in-place `blend+sync`, 960x540 | page |
| --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | `opaque` | 640x360 (15.117) / 800x450 (23.715) | 1280x720 (10.780) / 1600x900 (16.911) | 98.113 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-rpi5-2026-12-30.md) |
| Raspberry Pi 5, A76 | `premul100` | 640x360 (15.923) / 800x450 (24.947) | 1280x720 (11.578) / 1600x900 (17.940) | 99.154 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-rpi5-2026-12-30.md) |
| Raspberry Pi 5, A76 | `premul25` | 960x540 (13.999) / 1280x720 (25.070) | 1600x900 (9.283) / none tested | 28.521 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-rpi5-2026-12-30.md) |
| OK3572-C, A53 | `opaque` | 384x216 (14.321) / 512x288 (25.823) | 640x360 (13.184) / 800x450 (20.474) | 146.734 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-ok3572-c-2026-12-30.md) |
| OK3572-C, A53 | `premul100` | 384x216 (15.090) / 512x288 (27.233) | 640x360 (13.841) / 800x450 (21.537) | 151.764 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-ok3572-c-2026-12-30.md) |
| OK3572-C, A53 | `premul25` | 384x216 (13.401) / 512x288 (24.016) | 800x450 (15.566) / 960x540 (22.311) | 86.467 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-ok3572-c-2026-12-30.md) |
| OK3572-C, A73 | `opaque` | 384x216 (12.285) / 512x288 (22.025) | 960x540 (15.553) / 1280x720 (27.599) | 141.965 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-ok3572-c-2026-12-30.md) |
| OK3572-C, A73 | `premul100` | 384x216 (13.400) / 512x288 (24.043) | 960x540 (16.220) / 1280x720 (28.999) | 149.467 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-ok3572-c-2026-12-30.md) |
| OK3572-C, A73 | `premul25` | 384x216 (11.604) / 512x288 (20.691) | 1280x720 (14.992) / none tested | 87.614 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-ok3572-c-2026-12-30.md) |
| Armadillo-X2, A53 (unpinned) | `opaque` | 384x216 (13.196) / 512x288 (24.006) | 640x360 (13.716) / 800x450 (21.282) | 122.012 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-armadillo-x2-2026-12-30.md) |
| Armadillo-X2, A53 (unpinned) | `premul100` | 384x216 (13.994) / 512x288 (25.325) | 640x360 (14.647) / 800x450 (22.581) | 126.703 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-armadillo-x2-2026-12-30.md) |
| Armadillo-X2, A53 (unpinned) | `premul25` | 384x216 (11.887) / 512x288 (21.420) | 800x450 (15.135) / 960x540 (21.828) | 73.187 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-armadillo-x2-2026-12-30.md) |
| NanoPC-T6, A76 | `opaque` | none / 640x360 (18.909) | 1280x720 (13.550) / 1600x900 (21.407) | 138.705 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-nanopc-t6-2026-12-30.md) |
| NanoPC-T6, A76 | `premul100` | none / 640x360 (19.784) | 1280x720 (14.370) / 1600x900 (22.623) | 140.495 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-nanopc-t6-2026-12-30.md) |
| NanoPC-T6, A76 | `premul25` | 800x450 (13.937) / 960x540 (20.127) | 1600x900 (12.948) / none tested | 39.768 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-nanopc-t6-2026-12-30.md) |
| NanoPC-T6, A55 | `opaque` | 384x216 (11.232) / 512x288 (19.915) | 640x360 (10.986) / 800x450 (17.362) | 108.595 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-nanopc-t6-2026-12-30.md) |
| NanoPC-T6, A55 | `premul100` | 384x216 (11.890) / 512x288 (21.072) | 640x360 (11.485) / 800x450 (18.332) | 112.754 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-nanopc-t6-2026-12-30.md) |
| NanoPC-T6, A55 | `premul25` | 384x216 (10.086) / 512x288 (17.893) | 800x450 (11.992) / 960x540 (16.996) | 63.393 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-nanopc-t6-2026-12-30.md) |
| Raspberry Pi 4, A72 (`ondemand`) | `opaque` | 384x216 (12.993) / 512x288 (23.324) | 960x540 (14.478) / 1280x720 (25.564) | 107.292 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-rpi4-2026-12-30.md) |
| Raspberry Pi 4, A72 (`ondemand`) | `premul100` | 384x216 (13.838) / 512x288 (24.722) | 960x540 (16.177) / 1280x720 (28.085) | 111.961 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-rpi4-2026-12-30.md) |
| Raspberry Pi 4, A72 (`ondemand`) | `premul25` | 640x360 (15.777) / 800x450 (24.731) | 1280x720 (15.358) / none tested | 37.449 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-rpi4-2026-12-30.md) |
| Verdin AM62P, A53 | `opaque` | 320x180 (14.484) / 352x198 (17.384) | 576x324 (15.223) / 640x360 (18.752) | 196.226 ([map-direct](observed/precompose-bench-map-direct-verdin-am62p-2026-12-30.md)) | [observed 2026-12-30](observed/precompose-bench-fit-bounds-verdin-am62p-2026-12-30.md) |
| Verdin AM62P, A53 | `premul100` | 320x180 (15.211) / 352x198 (18.286) | 576x324 (16.168) / 640x360 (19.819) | 203.002 ([map-direct](observed/precompose-bench-map-direct-verdin-am62p-2026-12-30.md)) | [observed 2026-12-30](observed/precompose-bench-fit-bounds-verdin-am62p-2026-12-30.md) |
| Verdin AM62P, A53 | `premul25` | 352x198 (15.841) / 384x216 (18.802) | 640x360 (13.852) / 720x405 (17.611) | 115.674 ([map-direct](observed/precompose-bench-map-direct-verdin-am62p-2026-12-30.md)) | [observed 2026-12-30](observed/precompose-bench-fit-bounds-verdin-am62p-2026-12-30.md) |
| SL1680, A73 (`schedutil`) | `opaque` | 384x216 (11.915) / 512x288 (21.474) | 960x540 (15.873) / 1280x720 (27.725) | 116.040 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-sl1680-2026-12-30.md) |
| SL1680, A73 (`schedutil`) | `premul100` | 384x216 (13.014) / 512x288 (23.367) | 800x450 (11.929) / 960x540 (16.764) | 121.991 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-sl1680-2026-12-30.md) |
| SL1680, A73 (`schedutil`) | `premul25` | 384x216 (11.345) / 512x288 (20.372) | 1280x720 (14.913) / none tested | 77.915 | [observed 2026-12-30](observed/precompose-bench-fit-bounds-sl1680-2026-12-30.md) |

The sizes run were 640x360 to 1600x900 on the Pi 5 and the T6 A76, 384x216 to
960x540 on the X2, the T6 A55 and the OK3572-C A53, 384x216 to 1280x720 on the
OK3572-C A73, the Pi 4 and the SL1680, and 288x162 to 720x405 on the AM62P,
whose runs did not time `blend+sync` (its column is from the mapping-cost page).
The pages of the table before close the open cells: on the T6 A76, 256x256 fits
mapped for `opaque` and `premul100` (5.355 and 6.208 ms) and 1920x1080
`premul25`, heap, misses (18.076 ms); 1920x1080 `premul25`, heap, fits on the Pi
5 (12.930 ms) and misses on the OK3572-C A73 (32.232 ms), the Pi 4 with
full-size buffers (33.340 ms) and the SL1680 (34.148 ms) (observed 2026-12-30,
fits inferred). On the Pi 4 and the SL1680 the runs of the table above have no
tested size that fails by median for `premul25`, heap, so they give no upper
bound.

By the largest single iteration the same sizes fit, except (inferred): on the T6
A76 `premul100` heap falls to 960x540 and `premul25` mapped to 640x360; on the
Pi 4 `opaque` mapped falls to none tested, `premul100` heap to 640x360,
`premul25` mapped to 512x288 and `premul25` heap to 960x540; on the AM62P
`opaque` and `premul100` fall to 288x162 mapped and 512x288 heap, and `premul25`
mapped to 320x180; on the SL1680 `opaque` heap falls to 800x450, so 960x540 fits
there by median (15.873 ms) but not by largest iteration (17.234 ms). The SL1680
`premul100` heap case at 960x540 misses by 0.097 ms at the median (16.764 ms).
The OK3572-C A73 at 960x540 `premul100`, heap, has a largest iteration of 16.658
ms (observed 2026-12-30), 0.009 ms to spare (inferred). The T6 A76 mapped
`opaque` and `premul100` cases at 640x360 missed in all five runs, but their
run-to-run range is larger than the miss, so the page counts them as deciding
nothing (inferred). The limit between two tested sizes is **not measured**.

In place, `blend+sync` at 960x540 fits on none of the nine cores for any kind.
Of the sizes run with it (not on the AM62P) it fits only for `premul25`, at
640x360 on the Pi 5 (12.542 ms) and at 384x216 on the X2 (11.702 ms), the T6 A55
(10.146 ms) and the OK3572-C (A53 14.713 ms, A73 15.011 ms), at 640x360 on the
Pi 4 (16.605 ms) and at 384x216 on the SL1680 (12.479 ms) (observed 2026-12-30,
fits inferred).

The default governor (`ondemand`; `schedutil` on the OK3572-C) gives one-frame
medians within -4.1 to +2.0 % of `performance`, and no size changes its fit by
median (observed 2026-12-30 on the Pi 5, OK3572-C, Armadillo-X2 and NanoPC-T6
pages above, ratios inferred); these were back-to-back runs with the core at its
maximum clock in all but at most one sample per set. What an idle gap before the
frame changes follows.

**With an idle gap before each iteration.** The one-frame paths were also
run with `--gap-us 16667`, a sleep before every iteration, and compared with
back to back under the same governor. It is a minimum sleep and not a
display-locked schedule, the bench does not show that the core was idle or what
its clock was, and no frame was presented. Over a whole paced set the cpuidle
counters of the benched core add up to about the time slept, 250 s (inferred):
251 s on the SL1680 ([observed 2026-12-30](observed/precompose-bench-paced-sl1680-2026-12-30.md)) and
248 to 259 s on the T6 ([observed 2026-12-30](observed/precompose-bench-paced-nanopc-t6-2026-12-30.md));
they say nothing about a single iteration. Cells are the `opaque` median /
largest iteration in ms (the median of five runs' `ns_median` and the largest
`ns_max` of the 500 iterations; observed 2026-12-30). `ratio` is paced median
over back-to-back median (**inferred**). `ondemand` or `schedutil` is the
governor as found. The Pi 4 and AM62P buffers are full size and not displayed,
a display demo ran on the AM62P (88.5 to 89.0 % of one core) and Weston on the
OK3572-C. The OK3572-C 1920x1080 rows come from the gap-sweep session, not
from the session of its 960x540 rows.

| board / core | governor | size | mapped, back to back | mapped, paced | ratio | heap, back to back | heap, paced | ratio | page |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | `ondemand` | 960x540 | 34.393 / 35.375 | 36.333 / 38.153 | 1.056 | 6.099 / 6.371 | 8.419 / 9.748 | 1.380 | [observed 2026-12-30](observed/precompose-bench-paced-rpi5-2026-12-30.md) |
| Raspberry Pi 5, A76 | `ondemand` | 1920x1080 | 137.755 / 143.311 | 139.521 / 141.906 | 1.013 | 23.992 / 24.999 | 26.903 / 29.685 | 1.121 | [observed 2026-12-30](observed/precompose-bench-paced-rpi5-2026-12-30.md) |
| Raspberry Pi 5, A76 | `performance` | 960x540 | 34.363 / 35.329 | 34.414 / 35.354 | 1.001 | 6.092 / 6.563 | 6.129 / 6.984 | 1.006 | [observed 2026-12-30](observed/precompose-bench-paced-rpi5-2026-12-30.md) |
| Raspberry Pi 5, A76 | `performance` | 1920x1080 | 137.685 / 138.773 | 137.703 / 140.152 | 1.000 | 23.956 / 24.992 | 23.969 / 24.643 | 1.001 | [observed 2026-12-30](observed/precompose-bench-paced-rpi5-2026-12-30.md) |
| OK3572-C, A53 | `schedutil` | 960x540 | 90.841 / 91.652 | 91.032 / 92.354 | 1.002 | 29.465 / 30.397 | 29.419 / 30.493 | 0.998 | [observed 2026-12-30](observed/precompose-bench-paced-ok3572-c-2026-12-30.md) |
| OK3572-C, A53 | `schedutil` | 1920x1080 | 361.973 / 363.130 | 361.853 / 364.244 | 1.000 | 115.476 / 117.185 | 114.788 / 117.080 | 0.994 | [observed 2026-12-30](observed/precompose-bench-gap-sweep-ok3572-c-2026-12-30.md) |
| OK3572-C, A53 | `performance` | 960x540 | 90.928 / 92.092 | 90.940 / 91.842 | 1.000 | 29.420 / 30.285 | 29.443 / 30.193 | 1.001 | [observed 2026-12-30](observed/precompose-bench-paced-ok3572-c-2026-12-30.md) |
| OK3572-C, A53 | `performance` | 1920x1080 | not measured | not measured | not measured | not measured | not measured | not measured | not measured |
| OK3572-C, A73 | `schedutil` | 960x540 | 76.977 / 77.889 | 77.577 / 78.474 | 1.008 | 15.510 / 16.185 | 16.464 / 18.476 | 1.062 | [observed 2026-12-30](observed/precompose-bench-paced-ok3572-c-2026-12-30.md) |
| OK3572-C, A73 | `schedutil` | 1920x1080 | 309.158 / 310.809 | 309.186 / 311.418 | 1.000 | 60.254 / 62.110 | 61.455 / 63.552 | 1.020 | [observed 2026-12-30](observed/precompose-bench-gap-sweep-ok3572-c-2026-12-30.md) |
| OK3572-C, A73 | `performance` | 960x540 | 77.040 / 78.341 | 77.611 / 78.499 | 1.007 | 15.512 / 16.177 | 15.453 / 16.021 | 0.996 | [observed 2026-12-30](observed/precompose-bench-paced-ok3572-c-2026-12-30.md) |
| OK3572-C, A73 | `performance` | 1920x1080 | not measured | not measured | not measured | not measured | not measured | not measured | not measured |
| Armadillo-X2, A53 (unpinned) | `ondemand` | 960x540 | 84.513 / 86.673 | 84.988 / 87.147 | 1.006 | 30.690 / 33.844 | 31.068 / 33.348 | 1.012 | [observed 2026-12-30](observed/precompose-bench-paced-armadillo-x2-2026-12-30.md) |
| Armadillo-X2, A53 (unpinned) | `ondemand` | 1920x1080 | 338.213 / 341.405 | 338.995 / 342.353 | 1.002 | 122.719 / 124.715 | 123.685 / 125.630 | 1.008 | [observed 2026-12-30](observed/precompose-bench-paced-armadillo-x2-2026-12-30.md) |
| Armadillo-X2, A53 (unpinned) | `performance` | 960x540 | 84.317 / 85.995 | 84.382 / 86.642 | 1.001 | 30.599 / 32.143 | 30.611 / 31.256 | 1.000 | [observed 2026-12-30](observed/precompose-bench-paced-armadillo-x2-2026-12-30.md) |
| Armadillo-X2, A53 (unpinned) | `performance` | 1920x1080 | 336.584 / 339.343 | 336.830 / 346.386 | 1.001 | 122.374 / 126.352 | 122.191 / 124.350 | 0.999 | [observed 2026-12-30](observed/precompose-bench-paced-armadillo-x2-2026-12-30.md) |
| NanoPC-T6, A76 | `ondemand` | 960x540 | 43.367 / 52.014 | 42.608 / 69.354 | 0.982 | 7.661 / 9.059 | 7.817 / 9.108 | 1.020 | [observed 2026-12-30](observed/precompose-bench-paced-nanopc-t6-2026-12-30.md) |
| NanoPC-T6, A76 | `ondemand` | 1920x1080 | 178.287 / 206.672 | 181.588 / 206.528 | 1.019 | 30.387 / 35.024 | 30.357 / 35.096 | 0.999 | [observed 2026-12-30](observed/precompose-bench-paced-nanopc-t6-2026-12-30.md) |
| NanoPC-T6, A76 | `performance` | 960x540 | 42.635 / 54.436 | 42.735 / 52.086 | 1.002 | 7.654 / 8.925 | 7.824 / 9.084 | 1.022 | [observed 2026-12-30](observed/precompose-bench-paced-nanopc-t6-2026-12-30.md) |
| NanoPC-T6, A76 | `performance` | 1920x1080 | 179.471 / 206.434 | 178.708 / 206.629 | 0.996 | 31.262 / 35.187 | 30.336 / 35.002 | 0.970 | [observed 2026-12-30](observed/precompose-bench-paced-nanopc-t6-2026-12-30.md) |
| NanoPC-T6, A55 | `ondemand` | 960x540 | 70.813 / 80.185 | 70.868 / 71.344 | 1.001 | 25.669 / 26.217 | 25.755 / 26.188 | 1.003 | [observed 2026-12-30](observed/precompose-bench-paced-nanopc-t6-2026-12-30.md) |
| NanoPC-T6, A55 | `ondemand` | 1920x1080 | 278.308 / 288.004 | 278.131 / 287.670 | 0.999 | 98.761 / 107.938 | 98.694 / 108.065 | 0.999 | [observed 2026-12-30](observed/precompose-bench-paced-nanopc-t6-2026-12-30.md) |
| NanoPC-T6, A55 | `performance` | 960x540 | 70.754 / 80.321 | 70.713 / 71.396 | 0.999 | 25.690 / 26.218 | 25.625 / 26.349 | 0.997 | [observed 2026-12-30](observed/precompose-bench-paced-nanopc-t6-2026-12-30.md) |
| NanoPC-T6, A55 | `performance` | 1920x1080 | 278.248 / 287.563 | 278.169 / 287.730 | 1.000 | 98.711 / 108.075 | 98.678 / 99.115 | 1.000 | [observed 2026-12-30](observed/precompose-bench-paced-nanopc-t6-2026-12-30.md) |
| Raspberry Pi 4, A72 | `ondemand` | 960x540 | 82.797 / 90.244 | 82.897 / 90.364 | 1.001 | 14.595 / 17.154 | 14.603 / 17.100 | 1.001 | [observed 2026-12-30](observed/precompose-bench-paced-rpi4-2026-12-30.md) |
| Raspberry Pi 4, A72 | `ondemand` | 1920x1080 | 329.092 / 340.456 | 329.245 / 339.207 | 1.000 | 56.437 / 60.548 | 56.345 / 63.686 | 0.998 | [observed 2026-12-30](observed/precompose-bench-paced-rpi4-2026-12-30.md) |
| Raspberry Pi 4, A72 | `performance` | both | not measured | not measured | not measured | not measured | not measured | not measured | not measured |
| Verdin AM62P, A53 | `schedutil` | 960x540 | 126.555 / 131.868 | 126.665 / 131.875 | 1.001 | 41.792 / 44.265 | 41.671 / 46.324 | 0.997 | [observed 2026-12-30](observed/precompose-bench-paced-verdin-am62p-2026-12-30.md) |
| Verdin AM62P, A53 | `schedutil` | 1920x1080 | 503.409 / 511.615 | 503.812 / 518.291 | 1.001 | 163.200 / 168.630 | 163.190 / 172.366 | 1.000 | [observed 2026-12-30](observed/precompose-bench-paced-verdin-am62p-2026-12-30.md) |
| Verdin AM62P, A53 | `performance` | 960x540 | 126.665 / 136.366 | 126.775 / 134.582 | 1.001 | 41.719 / 45.417 | 41.764 / 53.094 | 1.001 | [observed 2026-12-30](observed/precompose-bench-paced-verdin-am62p-2026-12-30.md) |
| Verdin AM62P, A53 | `performance` | 1920x1080 | 503.738 / 512.984 | 503.395 / 512.223 | 0.999 | 163.165 / 172.473 | 163.091 / 167.300 | 1.000 | [observed 2026-12-30](observed/precompose-bench-paced-verdin-am62p-2026-12-30.md) |
| SL1680, A73 | `schedutil` | 960x540 | 75.577 / 77.276 | 75.739 / 78.415 | 1.002 | 15.904 / 25.853 | 15.906 / 28.186 | 1.000 | [observed 2026-12-30](observed/precompose-bench-paced-sl1680-2026-12-30.md) |
| SL1680, A73 | `schedutil` | 1920x1080 | 302.465 / 305.084 | 302.626 / 304.348 | 1.001 | 63.068 / 65.233 | 63.075 / 65.063 | 1.000 | [observed 2026-12-30](observed/precompose-bench-paced-sl1680-2026-12-30.md) |
| SL1680, A73 | `performance` | 960x540 | 75.548 / 76.805 (3 runs, the bench reference of a presented session) | not measured | not measured | not measured | not measured | not measured | [observed 2026-12-31](observed/presented-extra-sl1680-2026-12-31.md) |
| SL1680, A73 | `performance` | 1920x1080 | not measured | not measured | not measured | not measured | not measured | not measured | not measured |

Outside the table, the STM32MP257F-DK (A35) was run paced under `performance`
only: over all sizes and kinds its paced one-frame medians are 0.994 to 1.032
times the back-to-back ones and no fit by median changes. By largest iteration
256x256 `premul100`, mapped (15.989 to 19.862 ms), and 1920x120 `premul25`, heap
(12.947 to 17.131 ms), are over the period only when paced, and 256x256 `opaque`
(18.831 to 14.950 ms) and `premul25` (17.014 to 14.822 ms), mapped, only back to
back ([observed 2026-12-31](observed/precompose-bench-stm32mp257f-dk-2026-12-31.md); ratios
and fits inferred). The i.MX 8M Nano EVK was not run paced (**not measured**).
Over the table's two sizes
the paced medians are 0.970 to 1.022 times the back-to-back ones
under `performance` and 0.982 to 1.380 times under the governor as found
(inferred). The top of that second range is the Pi 5 under `ondemand` with a
heap source. A later Pi 5 session under `ondemand` saw no rise above 1.02 at
960x540 or 1920x1080
([gap sweep, observed 2026-12-30](observed/precompose-bench-gap-sweep-rpi5-2026-12-30.md)),
so the Pi 5 rise is not a fixed cost of the gap; why the sessions differ is not
determined.

Some sizes that fit 16.667 ms back to back no longer fit when paced (all five
or three sizes and all kinds of each paced page; fits inferred). By median:

- Pi 5, `ondemand`, 1920x120, mapped source: `opaque` 15.074 to 16.874 ms and
  `premul100` 15.870 to 17.817 ms.
- OK3572-C A73, `schedutil`, 960x540 `premul100`, heap source: 16.241 to
  17.221 ms (its largest iteration, 16.818 ms, was already over back to back).

No size changes its fit by median under `performance`. By largest iteration,
where the median still fits (median back to back to paced; largest back to back
to paced, ms):

| board / core, governor | case | median | largest |
| --- | --- | --- | --- |
| Pi 5, `ondemand` | 960x540 `premul25`, mapped | 14.013 to 15.910 | 14.962 to 17.645 |
| Pi 5, `ondemand` | 1920x1080 `premul25`, heap | 13.111 to 15.714 | 13.895 to 18.126 |
| Pi 5, `performance` | 1920x120 `opaque`, mapped | 15.071 to 15.072 | 15.885 to 17.776 |
| OK3572-C A73, `schedutil` | 960x540 `opaque`, heap | 15.510 to 16.464 | 16.185 to 18.476 |
| X2, `ondemand` | 1920x120 `premul100`, heap | 14.336 to 14.833 | 14.840 to 17.405 |
| T6 A55, `ondemand` | 256x256 `opaque`, mapped | 8.957 to 8.953 | 9.124 to 16.873 |
| Pi 4, `ondemand` | 256x256 `opaque`, mapped | 10.302 to 10.355 | 14.839 to 16.794 |
| SL1680, `schedutil` | 960x540 `premul25`, heap | 8.677 to 8.749 | 9.812 to 18.538 |

The two Pi 5 1920x120 cases above also miss by largest iteration. On the SL1680
under `schedutil`, 960x540 `opaque`, heap, fits by median both ways (15.904 and
15.906 ms) and not by largest iteration either way (25.853 and 28.186 ms). Each
largest value is one iteration, so it is weak evidence, and none of these
differences is shown to be the cost of waking from an idle state: the Pi 5
exposes no cpuidle states. Against the periods of the modes the AM62P and the
Pi 4 show (16.994 and 16.647 ms) their fits are the same as against 16.667 ms
(inferred).

Shorter gaps were also run on five boards, under the governor as found: 2000,
4000 and 8000 us on the Pi 5 and the OK3572-C, and 1000, 4000, 8000 and 12000 us
on the NanoPC-T6, the Pi 4 and the X2. On the Pi 5 (`ondemand`, five sizes) no median is more than
2 % above back to back at 2000 us, one of 30 cases at 4000 us (64x64), seven at
8000 us (64x64 and 256x256) and none at 960x540 or 1920x1080 at any gap; by
median no fit changes, by largest iteration some do from 2000 us on (at 2000
and 4000 us each on one run of five, counted from the raw logs)
([observed 2026-12-30](observed/precompose-bench-gap-sweep-rpi5-2026-12-30.md)).
On the OK3572-C (`schedutil`, 960x540 and 1920x1080) the A53 shows no rise at
any gap; the A73 shows none at 2000 or 4000 us, one at 8000 us (960x540
`premul25`, heap, 8.634 to 9.064 ms) and at 16667 us that case and `opaque` and
`premul100`, heap; fits change only at 16667 us
([observed 2026-12-30](observed/precompose-bench-gap-sweep-ok3572-c-2026-12-30.md);
ratios and fits inferred). On the NanoPC-T6 (`ondemand`, four sizes up to
960x540, 24 cases per core) the A55 has none of the 24 medians more than 2 %
above back to back at 1000 us, one at 4000 us, three at 8000 us, three at
12000 us and three at 16667 us, all at 64x64; no fit changes by median, and by
largest iteration 256x256 `opaque`, mapped, no longer fits from 8000 us
(16.830 to 16.898 ms; one run of five at 8000 and at 12000 us, four at
16667 us, counted from the raw logs) and one 1920x120 `premul100`, heap, iteration at 1000 us
is over (16.832 ms). The A76 has 6, 11, 12, 13 and 15 such cases at the five
gaps, with 256x256 cases up to 1.37 times already at 1000 us. Its runs land on
several speed levels for the same work (cause **not measured**), so these onsets
and ratios belong to that session. The one fit that changes is by median:
1920x120 `premul100`, mapped, fits at 8000 us only (19.751 ms back to back,
14.534 ms there)
([observed 2026-12-30](observed/precompose-bench-gap-sweep-nanopc-t6-2026-12-30.md);
ratios and fits inferred). On the Pi 4 (`ondemand`, the same four sizes,
full-size buffers not displayed, 24 cases) 4, 4, 5, 4 and 6 medians are more
than 2 % above back to back at 1000, 4000, 8000, 12000 and 16667 us, all at
64x64 or 256x256 and by at most 9.4 %, except 256x256 `premul25`, mapped, at
16667 us (4.371 to 5.976 ms); no fit changes by median or by largest iteration
([observed 2026-12-30](observed/precompose-bench-gap-sweep-rpi4-2026-12-30.md);
ratios and fits inferred).

On the X2 (`ondemand`, unpinned, the same four sizes) the first tested gap with a
median more than 2 % above back to back is: 1000 us for all six 64x64 cases
(1.07 to 1.21 times, +0.02 to +0.07 ms); 4000 us for 256x256 `opaque` and
`premul25`, heap (1.07 to 1.21 times, +0.25 to +0.80 ms); 4000 us for 256x256
`premul100`, heap, but only by 2.1 % (+0.09 ms), with 1.20 to 1.21 times
(+0.81 to +0.87 ms) from 8000 us; 8000 us for 256x256 mapped (1.05 to 1.11
times, +0.44 to +1.18 ms); 8000 us for 1920x120 heap (1.07 to 1.13 times at
8000 and 12000 us, +1.0 to +1.5 ms, and 1.01 to 1.03 at 16667 us); and 8000 us
for 960x540 heap (1.03 to 1.05 times, +0.9 to +1.0 ms, and 1.01 to 1.02 at
16667 us). The mapped 960x540 and 1920x120 medians rise by at most 1.022 times
(+1.0 ms), and no onset is given for them. The effect does not grow steadily with
the gap: at 1920x120, 960x540 and 256x256 mapped it is smaller at 16667 us than
at 8000 and 12000 us. Under `performance`, run at 8000 and 16667 us only, pacing
adds at most 1.031 times and 0.15 ms, and no onset can be given. No fit changes
by median under either governor. By largest iteration one does, under
`ondemand`: 1920x120 `premul100`, heap, fits back to back (14.789 ms) and is over
the period at every paced gap (16.829 to 17.354 ms), at 1000 us on one run of
five
([observed 2026-12-31](observed/precompose-bench-gap-sweep-armadillo-x2-2026-12-31.md);
ratios and fits inferred).

**Presented composed frames, in place.** `drm-harness --precompose --frame-records rotate`
presents composed frames. In the `presented-compose` and `presented-extra` pages
linked in this list the engine blends them **in place** into the mapped buffer;
those runs use no shadow buffer, so they are not the one-frame path above. The
other blender modes follow after the list. The overlay is
960x540 `opaque` on a 1920x1080 output (540x540 on the Pi 4, whose output is
1080x1080). Each entry gives the blend, the time from commit start to flip
(a subtraction, inferred) and the usual number of refresh periods between two
flips (inferred), as medians of the run medians without the first frame, which
sets the mode. The dates are those of the runs:

- Raspberry Pi 5, A76, 7 periods: `performance` 99.747 and 116.367 ms (observed 2026-12-31), `ondemand`
  101.276 and 116.284 ms ([observed 2026-12-31](observed/presented-compose-rpi5-2026-12-31.md)).
- OK3572-C, `performance`, [observed 2026-12-31](observed/presented-compose-ok3572-c-2026-12-31.md):
  A73 141.699 and 145.436 ms, 9 periods (observed 2026-12-31);
  A53 147.800 and 162.930 ms, 10 periods (observed 2026-12-31).
  Unpinned under `schedutil` 141.742 and 145.423 ms, 9 periods ([observed 2026-12-31](observed/presented-extra-ok3572-c-2026-12-31.md)).
- Armadillo-X2, A53, unpinned, 8 periods: `performance` 124.129 and 129.061 ms (observed 2027-01-01), `ondemand`
  124.343 and 128.873 ms ([observed 2027-01-01](observed/presented-compose-armadillo-x2-2027-01-01.md)).
- NanoPC-T6, `performance`, [observed 2026-12-31](observed/presented-compose-nanopc-t6-2026-12-31.md):
  A76 138.408 and 147.376 ms, 9 periods with a range of 6 to 11 (observed 2026-12-31);
  A55 112.591 and 126.793 ms, 8 periods (observed 2026-12-31).
  A76 under `ondemand` 138.339 and 147.176 ms, 9 periods ([observed 2027-01-01](observed/presented-extra-nanopc-t6-2027-01-01.md)).
  A second T6 had no connected output and presented nothing ([observed 2026-12-31](observed/presented-compose-nanopc-t6-2-2026-12-31.md)).
- Raspberry Pi 4, A72, `performance`, 540x540 overlay, 5 periods of 16.647 ms (inferred):
  61.943 and 76.097 ms ([observed 2027-01-01](observed/presented-compose-rpi4-2027-01-01.md)).
- reTerminal (CM4, A72; not in the tables above), 8 periods: `ondemand` 115.817 and 127.822 ms ([observed 2026-12-31](observed/presented-compose-reterminal-2026-12-31.md)),
  `performance` 114.966 and 127.797 ms ([observed 2027-01-01](observed/presented-extra-reterminal-2027-01-01.md)).
- SL1680, A73, 8 periods: `schedutil` 117.275 and 128.833 ms over a lease ([observed 2026-12-31](observed/presented-compose-sl1680-2026-12-31.md)),
  `performance` 117.266 and 128.835 ms ([observed 2026-12-31](observed/presented-extra-sl1680-2026-12-31.md)).
- STM32MP257F-DK, A35, 11 periods: `performance` 167.443 and 177.980 ms ([observed 2026-12-31](observed/presented-compose-stm32mp257f-dk-2026-12-31.md)),
  `schedutil` 167.669 and 177.970 ms ([observed 2027-01-01](observed/presented-extra-stm32mp257f-dk-2027-01-01.md)).

No frame was dropped in these runs. So in place none of these boards presents
this scene at one frame per refresh (inferred).

**Presented composed frames in the other blender modes.** The `presented-modes`
pages in the table below present the same scene with `--blend-mode`: in place and `direct` (a copy
without a shadow) with an `opaque` overlay, and in place, shadow S1 (overlay read
from its mapping) and shadow S3 (overlay copied to heap first) with a
premultiplied half-alpha one. So compare S1 and S3 with the premultiplied in-place
column. Each page has 5 runs per mode and core; each run presents 300 images, and
the first, which sets the mode, is left out. Each cell is the blend in ms (median of
the run medians, inferred), then the usual refresh periods between two flips
(inferred), from the records observed on the date of the page. The overlay is
960x540 on a 1920x1080 output with a period of 16.667 ms (inferred), each run
pinned to one core under `performance`:

| board / core | in place, opaque | direct, opaque | in place, premultiplied | S1, premultiplied | S3, premultiplied | page |
| --- | --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | 99.725; 7 | 1.605; 1 | 100.774; 7 | 36.663; 3 | 7.819; 1 | [observed 2027-01-02](observed/presented-modes-rpi5-2027-01-02.md) |
| NanoPC-T6, A76 | 140.956; 9 (5 to 11) | 2.752; 1 | 139.366; 9 (6 to 11) | 45.329; 3, or 4 in 37.9 % | 10.851; 1, or 2 in 14.8 % | [observed 2027-01-02](observed/presented-modes-nanopc-t6-2027-01-02.md) |
| NanoPC-T6, A55 | 111.232; 8 | 9.757; 1, or 2 in 16.5 % | 115.477; 8 | 77.060; 6 | 41.186; 3 (4 in one frame) | [observed 2027-01-02](observed/presented-modes-nanopc-t6-2027-01-02.md) |
| OK3572-C, A73 | 142.097; 9 | 11.720; 1, or 2 in 8.2 % | 148.418; 10 | 86.049; 6 | 23.240; 2 | [observed 2027-01-02](observed/presented-modes-ok3572-c-2027-01-02.md) |
| OK3572-C, A53 | 147.630; 10 | 10.178; 1 | 152.548; 10 | 97.250; 7 | 48.926; 4 | [observed 2027-01-02](observed/presented-modes-ok3572-c-2027-01-02.md) |

On these five cores the S1 blend is 0.33 to 0.67 and the S3 blend 0.08 to 0.36 of
the premultiplied in-place one, and the direct copy 0.016 to 0.088 of the opaque
one (inferred). Every frame takes one period with `direct` on the Pi 5, the T6 A76
and the OK3572-C A53, and with S3 on the Pi 5 only; S1 reaches one period on none
(inferred). The late share of `direct` on the OK3572-C A73 depends on the length of
the run: 31 % in one untimed run of 3000 frames under `schedutil` (inferred, same
page). The harness redraws the whole base before each commit, so a missed period is
not by itself the blend's: the blend alone is shorter than the period in every cell
that has frames at one period (inferred). No frame was dropped and none fell back to
another mode (observed 2027-01-02). This is a CPU blend, not hardware composition.

### 9.5 Does a shadow buffer plus copy beat the in-place mapped blend?

The question: is a cached heap shadow buffer plus a copy of the covered
rectangle faster than blending in place into the mapped dumb buffer? Per
board, from Table 9.1a (`shadow` against `blend+sync`, 1920x1080 opaque unless
stated; the medians and spread are observed 2026-12-26, the ratios are
computed and so inferred):

- **Raspberry Pi 5, A76:** yes. 132.6 ms against 440.7 ms, 0.30 (run-to-run
  spread 0.06 % and 0.01 %); 0.30 to 0.45 over all twelve cases. Cores 0, 1
  and 3, five runs each under `performance` at 2.4 GHz (observed 2026-12-28):
  blend+sync 440.632 to 440.820 ms and shadow 132.734 to 132.800 ms, 0.301 on
  each (ratio inferred); with core 2 above, the four cores agree to 0.04 % and
  0.13 % (inferred), so the figures do not depend on the core
  ([observed 2026-12-28](observed/precompose-bench-rpi5-2026-12-28.md)).
- **Armadillo-X2, A53:** yes. 279.5 against 494.2 ms, 0.57 (spread 0.27 % and
  0.01 %); 0.83 for premul25. Unpinned, so core migration is possible.
- **NanoPC-T6, A76:** yes. 159.1 against 587.1 ms, 0.27 (spread 1.98 % and
  0.70 %); 0.27 to 0.44 over all cases. The 64x64 A76 cases,
  `heap` excepted, spread 27 to 114 % over runs, so only the large cases are
  firm there; the median still favours
  the shadow in all twelve.
- **NanoPC-T6, A55:** yes. 229.5 against 427.2 ms, 0.54 (spread 0.05 % and
  0.19 %); 0.80 for premul25. Another A76 pair and another A55 core (six runs
  each, `performance`, observed 2026-12-29): cpu6 164.888 against 593.874 ms,
  0.278, and cpu2 230.874 against 434.252 ms, 0.532 (ratios inferred), so
  cpu6 matches cpu4 and cpu2 is 1 to 4 % above cpu0; the shadow wins on both
  ([observed 2026-12-29](observed/precompose-bench-nanopc-t6-2026-12-29.md)).
- **STM32MP257F-DK, A35:** yes. 368.8 against 745.0 ms, 0.50 (spread 0.33 %
  and 0.08 %); 0.78 for premul25. With the stock Weston running (cpu0, five
  runs, observed 2026-12-27): 369.509 against 745.784 ms, 0.495. Weston used
  230 ms of CPU in 2935 s, 0.0078 % of one core (observed 2026-12-27); it was an
  idle compositor, with no client repainting. Every 1920x1080 median is within
  -0.06 % to +0.19 % of the 2026-12-26 one, apart from `shadow-copy` (inferred);
  both sessions ran with Weston, so this is not a with/without comparison
  ([observed 2026-12-27](observed/precompose-bench-stm32mp257f-dk-2026-12-27.md)).
- **i.MX 8M Nano EVK, A53:** yes. 354.3 against 727.9 ms, 0.487 (spread 0.21 %
  and 0.10 %; medians of 5 runs observed 2026-12-31, ratios inferred); 0.505
  for premul100, 0.751 for premul25, 0.485 to 0.822 over all twelve cases.
  The copy is 5.8 ms of the full frame, and the shadow blend is 2.8 times the
  heap blend (inferred). `performance` at 1.5 GHz, 47.0 to 52.0 °C, unpinned,
  1920x1080 buffers with the output size given by hand; mapping attribute
  **not measured**
  ([observed 2026-12-31](observed/precompose-bench-imx8m-nano-evk-2026-12-31.md)).
- **tailvision-01:** **not measured, no DRM output.**
- **Luna SL1680, A73:** yes. 285.1 against 563.6 ms, 0.51 (spread 0.28 % and
  0.07 %); 0.51 to 0.87 over all twelve cases. Ran under `schedutil`, not
  pinned, with the clock at its maximum in every sample
  ([observed 2026-12-27](observed/precompose-bench-sl1680-2026-12-27.md)).
  Six more runs on cpu3 under `schedutil` (observed 2026-12-29): 285.138
  against 563.564 ms, 0.506 (ratio inferred; spread 0.04 % and 0.01 %), the
  same as 2026-12-27
  ([observed 2026-12-29](observed/precompose-bench-sl1680-2026-12-29.md)).
- **OK3572-C, A53:** yes. 296.8 against 562.7 ms, 0.53 (spread 0.14 % and
  21.49 %, so the ratio is less certain); 0.27 to 0.79 over all cases. Weston
  was running ([observed 2026-12-27](observed/precompose-bench-ok3572-c-2026-12-27.md)).
  The second A53 policy (cpu4, five runs, observed 2026-12-28): 296.331 against
  560.714 ms, 0.528, the same ratio as cpu0, with `shadow` within 3 % of cpu0
  over the cases (spread 0.11 % for `shadow`, 18.05 % for `blend+sync`)
  ([observed 2026-12-28](observed/precompose-bench-ok3572-c-2026-12-28.md)).
- **OK3572-C, A73:** yes. 291.7 against 473.1 ms, 0.62 (spread 0.49 % and
  20.27 %, so less certain); 0.18 to 0.83 over all cases
  ([observed 2026-12-27](observed/precompose-bench-ok3572-c-2026-12-27.md)).
  The other A73 core (cpu7, five runs, observed 2026-12-28): 288.820 against
  436.084 ms, 0.662, against 0.62 on cpu6; `shadow` is 1 % below cpu6 and
  `heap` equal, and the `blend+sync` median differs from cpu6 by 8 % with an
  18.36 % spread, so no core difference is claimed
  ([observed 2026-12-28](observed/precompose-bench-ok3572-c-2026-12-28.md)).
  Weston's share while the bench ran, from `/proc` ticks only (observed
  2026-12-28): 0.051 % of one core (0.0063 % of 8 CPUs) over the ten counted
  runs. Its memory, GPU use and per-thread placement are not measured.
- **Raspberry Pi 4, A72:** yes, on a clipped frame (output only 1080x1080,
  1166400 covered pixels, not 1920x1080). 178.1 against 283.9 ms, 0.63 (spread
  0.24 % and 0.04 %); 0.63 to 0.88 over all twelve cases. Compare ns per pixel
  (152.7 against 243.4), not frame times, with other boards
  ([observed 2026-12-27](observed/precompose-bench-rpi4-2026-12-27.md)).
  Why only 1080x1080 (observed 2026-12-28): the connector lists three modes,
  1080x1080 (85.5 MHz), 1600x900 and 1280x1024 (108 MHz each), and the sink's
  EDID is a square 1080x1080 panel with a pixel-clock range limit of 108 MHz;
  no 1920x1080 mode is offered, and the boot settings force none
  ([observed 2026-12-28](observed/precompose-bench-rpi4-2026-12-28.md)).
- **Verdin AM62P, A53 under Torizon:** yes, on a clipped frame (output only
  1024x600, 614400 covered pixels, not 1920x1080). 123.4 against 265.7 ms, 0.46
  (spread 0.20 % and 0.28 %); 0.46 to 0.82 over all cases. The mapping
  attribute is **not measured**
  ([observed 2026-12-27](observed/precompose-bench-verdin-am62p-2026-12-27.md)).

So on every board that ran it, the shadow plus copy takes 0.27 to 0.64 of the
in-place mapped blend for opaque and premul100 overlays and 0.40 to 0.83 for
premul25, and the differences are many times the run-to-run spread, except
against `blend+sync` in the four OK3572-C rows of Table 9.1a, where they are 34
to 47 % of it with spreads of 18.05 to 21.49 % (observed numbers; the ratios,
the percentages and the "beats" are inferred from them). The copy is not
what costs: 1.3 to 5.8 ms per full frame, 0.5 to 1.6 % of the shadow time for
opaque and premul100 (up to 2.9 % for premul25, on the T6 A76). The
gain is smaller where the heap-to-mapped gap is smaller (the A55, the X2, the
A35) and for premul25, whose overlay is read in full from the mapped buffer in
both paths.

What this does not show. The shadow wins on the blend, not on a frame: its
`shadow` path (mapped overlay source) still takes 132.6 ms (Pi 5, observed
2026-12-26) to 369.5 ms (A35 with Weston running, observed 2026-12-27) for a
1920x1080 opaque frame in Table 9.1a, and 123.4 ms (AM62P, 1024x600) and
178.1 ms (Pi 4, 1080x1080) for the clipped frames there (observed 2026-12-27);
with full-size buffers that were not displayed, the AM62P takes 417.9 ms and the
Pi 4 311.9 ms (observed 2026-12-30). None of the ten fits
16.7 ms for a full-screen overlay (§9.4), nor does the Nano (354.3 ms, observed
2026-12-31); the bench assumes the shadow already holds
the base (the refresh from a mapped, unblended base is in the one-frame figures
of Tables 9.1e and 9.1f, on eight boards), and the scanout of the result is in
no shadow figure of this subsection: frames presented through a shadow are in
§9.4, for the boards with a `presented-modes` page; the remaining cost is reading the overlay from
the mapped buffer (`shadow-blend` is 2.8 to 8 times `heap`), so the gain depends
on the overlay source being in the mapping. Copying the overlay to heap inside
the frame is timed in Table 9.1f. The reason for the gap, the
non-cacheable mapping, is **inferred**: the mapping attribute is **not
measured** on any board (see §9.2). The shadow is a form of the separate buffer
of §2 only in cost; it does not change the in-place design's contract, and the
CPU blend never counts toward M1, M2 or M3.

Since Table 9.1a, more CPU-blend measurements exist (observed 2026-12-27,
ratios inferred; none counts toward M1, M2 or M3). Moving the overlay source
from the mapped buffer to cacheable heap (`shadow-heapsrc`, Table 9.1c) takes
the 1920x1080 opaque `shadow` from 279.7 to 63.0 ms on the X2 A53, from 163.9 to
21.1 ms on the T6 A76 and from 227.1 to 51.2 ms on the T6 A55, which is 0.127,
0.036 and 0.120 of `blend+sync`; so most of the shadow's cost is the read from
the mapping (the cause, an uncached or write-combine mapping, is still
**inferred**). Refreshing the shadow from the mapped base (`shadow-refresh`,
whole rectangle) costs 59.6 ms on the X2 (21 % of `shadow`), 8.8 ms on the A76
and 47.0 ms on the A55 (about as much as the heap-source blend itself, 49.9
ms), which is 4.2 to 37.7 times the copy in the other direction; whether a
pipeline must refresh the whole rectangle each frame is **not measured**. The
`ondemand` governor made no measurable difference to `shadow` on the X2 and on
either T6 core (Table 9.1d), at a clock that stayed at the maximum.

Further CPU-blend measurements (observed 2026-12-29, ratios inferred; none
counts toward M1, M2 or M3). On the SL1680 (cpu3, `schedutil`, 2100 MHz
throughout) `shadow-heapsrc` takes 45.692 ms for 1920x1080 opaque against
285.138 ms for `shadow`, 0.16 of it (6.2 times), and 0.081 of `blend+sync`;
`shadow-refresh` takes 18.078 ms (8.72 ns/px). On the T6 cpu6 (A76) the
figures are those of cpu4 (`shadow-heapsrc` 21.019 ms, `shadow-refresh` 8.839
ms) and on cpu2 (A55) those of cpu0 to within 1 to 4 % (51.261 and 48.641 ms).
Under `ondemand`, `shadow-heapsrc` and `shadow-refresh` are within 2 % of
`performance` on the X2 (all twelve cases) and on the T6 cpu4 (large cases),
at a clock that stayed at the maximum (Table 9.1d, continued)
([T6](observed/precompose-bench-nanopc-t6-2026-12-29.md),
[X2](observed/precompose-bench-armadillo-x2-2026-12-29.md),
[SL1680](observed/precompose-bench-sl1680-2026-12-29.md)).

`shadow-heapsrc` and `shadow-refresh` on two more boards (1920x1080 opaque,
ratios inferred; none counts toward M1, M2 or M3). On the Pi 5 A76
`shadow-heapsrc` takes 18.641 ms against 132.510 ms for `shadow` (observed 2026-12-30), 0.14 of it,
and `shadow-refresh` 5.129 ms ([observed 2026-12-30](observed/precompose-bench-rpi5-2026-12-30.md)).
On the OK3572-C A53 they take 49.401 ms against 295.613 ms, 0.17, and 65.247 ms ([observed 2026-12-30](observed/precompose-bench-ok3572-c-2026-12-30.md));
on its A73 40.935 ms against 290.244 ms, 0.14, and 18.169 ms (observed 2026-12-30, same page).
On the Pi 4 and the AM62P they were first run on 2026-12-30, with 1920x1080
buffers that were not displayed: on the Pi 4 A72 (`ondemand`) 40.265 ms against 311.927 ms, 0.13,
and 16.127 ms ([observed 2026-12-30](observed/precompose-bench-rpi4-2026-12-30.md)); on the AM62P A53 76.664 ms against
417.852 ms, 0.18, and 87.110 ms ([observed 2026-12-30](observed/precompose-bench-verdin-am62p-2026-12-30.md)). The SL1680 A73
repeats its 2026-12-29 figures: 45.652 ms against 285.136 ms, 0.16, and 18.319 ms ([observed 2026-12-30](observed/precompose-bench-sl1680-2026-12-30.md)).
On the Pi 4 at 1080x1080 the `shadow` medians under `ondemand` are within 1.0 %
of those of 2026-12-27 under `performance` (inferred), at the maximum clock in both.

**Does the one-frame total agree with the sum of the separately measured
parts?** The total is `shadow-frame` or `shadow-frame-heapsrc`; the sum is
`shadow-refresh` plus the blend and copy parts of `shadow` or `shadow-heapsrc`
from the same runs. Over the 30 cases of each core and output (five sizes, three kinds, two
overlay sources; medians observed 2026-12-30, on the A35 2026-12-31, every
difference inferred):

- **Raspberry Pi 5, A76:** yes, -2.83 to +3.85 %; the larger differences are
  0.04 ms or less (inferred), in heap cases of at most 1.4 ms, and 1920x1080 is within
  0.53 % ([observed 2026-12-30](observed/precompose-bench-rpi5-2026-12-30.md)).
- **OK3572-C, A53:** yes, -1.00 to +1.27 %
  ([observed 2026-12-30](observed/precompose-bench-ok3572-c-2026-12-30.md)).
- **OK3572-C, A73:** yes, -2.56 to +2.09 % (same page). On both cores the copy
  part alone differs by up to 28 % from the separate copy; the copy inside the
  one-frame path is at most 4.3 ms (the separately measured copy reaches 4.606
  ms, A53 `premul25`, heap source).
- **Armadillo-X2, A53:** yes, -1.34 to +1.76 %, unpinned
  ([observed 2026-12-30](observed/precompose-bench-armadillo-x2-2026-12-30.md)).
- **NanoPC-T6, A76:** at 960x540 and 1920x1080 yes, -4.75 to +1.76 %. At
  1920x120 and below not in every case, -8.51 to +11.21 %: the
  `shadow-refresh` medians there jump between two levels from run to run (spread
  29 to 77 %), so this is read as noise, not as a cost of doing the three steps
  in one iteration ([observed 2026-12-30](observed/precompose-bench-nanopc-t6-2026-12-30.md)).
- **NanoPC-T6, A55:** yes, -0.48 to +0.75 % (same page).
- **Raspberry Pi 4, A72:** yes, -1.64 to +3.80 % with full-size buffers (not
  displayed) and -0.97 to +5.81 % at 1080x1080; the largest differences are heap
  cases, and the 1920x1080 overlay with full-size buffers is within 0.84 %
  ([observed 2026-12-30](observed/precompose-bench-rpi4-2026-12-30.md)).
- **Verdin AM62P, A53 under Torizon:** yes, -0.36 to +1.85 % with full-size
  buffers (not displayed) and -0.24 to +2.47 % at 1024x600, except one case there,
  64x64 `premul25` with the heap source: +14.99 %, 0.272 against 0.236 ms, with a
  12 % spread over runs (cause **not measured**)
  ([observed 2026-12-30](observed/precompose-bench-verdin-am62p-2026-12-30.md)).
- **Luna SL1680, A73:** yes, -0.31 to +0.47 % with the mapped source and -2.67 to
  +3.83 % with the heap source, the last at 64x64 `premul25`, 0.002 ms
  ([observed 2026-12-30](observed/precompose-bench-sl1680-2026-12-30.md)).
- **STM32MP257F-DK, A35:** yes, -1.40 to +1.68 %, and 1920x1080 within 0.37 %
  ([observed 2026-12-31](observed/precompose-bench-stm32mp257f-dk-2026-12-31.md)).

So on these eight boards the separately measured parts predict the one-frame
total to within 5 % at 960x540 and 1920x1080 (inferred). With the mapped overlay
source the blend is most of the 1920x1080 opaque frame, 81 to 95 %; with the
heap source the refresh is 22 to 56 % of it (inferred from Table 9.1e), so on
the A53 and A55 cores the refresh costs about as much as the blend or more, and on
the A72 and A73 cores less than half of it; on the A35 it is 0.79 of the blend.

Not measured, still:

- The same on an MCU core (plan #490).
- The separate-buffer form, if it is ever built, to confirm or correct §2.
- On the i.MX 8M Nano EVK: a shadow with the overlay in cacheable memory,
  refresh of the shadow, the `shadow` path under `ondemand`, runs pinned to one
  core and a 960x540 overlay.
- The mapping attribute on any board; Weston's memory and GPU use on the
  OK3572-C and the other cores of its policies (cpu5, cpu1-3); a displayed 1920x1080
  frame on the Pi 4 (the sink offers no 1920x1080 mode, so it needs a sink or
  EDID change and a reboot) and on the AM62P (1024x600 panel); only full-size
  buffers were timed there.
- The governor as found against `performance` for the separate `shadow` path on
  the A35, the AM62P, the Pi 5 and the OK3572-C.
- The SL1680 under `performance` beyond its presented frames (§9.4) and their
  960x540 bench references (`blend`, `blend+sync` and `shadow-frame`, Table 9.1e
  text, and the paths of a `docs/observed/presented-modes-sl1680-*` page, where
  there is one): other sizes, `heap`, the separate shadow paths and the one-frame
  path with the heap source.
- The T6 cores not run with the shadow paths: the A55 cores cpu1 and cpu3 and
  the A76 cores cpu5 and cpu7 (cpu0, cpu2, cpu4 and cpu6 are measured); the
  other SL1680 A73 cores; `ondemand` on the T6 A55 cores for the two opt-in
  paths run separately (their one-frame forms ran under it, §9.4); and the X2
  pinned to one core (no `taskset`).
- The one-frame path (refresh, blend and copy, Table 9.1e) on the i.MX 8M Nano
  EVK: the board's console was in use by another program on 2027-01-01, so no
  session was run.
- On the eight boards of Table 9.1e: the exact largest overlay between two tested
  sizes (§9.4 brackets it; on the A35 only the five sizes of Table 9.1e's page
  were run) and a refresh of only the changed area.
- The one-frame path under `performance` on the Pi 4 beyond the bench references
  of its presented frames, at 540x540 and 960x540 with the 1080x1080 output
  (`shadow-frame`, Table 9.1e text, and the paths of a
  `docs/observed/presented-modes-rpi4-*` page, where there is one): other sizes,
  full-size buffers and the heap source; and any one-frame path under `schedutil`
  on the A35, unless a `docs/observed/presented-modes-stm32mp257f-dk-*` page has it.
- On those eight boards, around the copied-source path (Table 9.1f): an `opaque`
  frame without the refresh, a blender that skips the overlay copy for an
  unchanged overlay, the bench path after an idle gap (except on the A35, run at
  16667 us on 2026-12-31), and `performance` on the Pi 4 and the SL1680 beyond
  what a `docs/observed/presented-modes-<board>-*` page of that board has.
- On those eight boards, the one-frame path with the overlay source already in
  heap, paced by a display: the presented shadow frames of §9.4 read the overlay
  from its mapping (S1) or copy it inside the frame (S3), and the paced bench runs
  there sleep a minimum time and present no frame.
- For those paced bench runs, other gaps than 0 and 16667 us (not measured) on
  the SL1680, the AM62P and the A35, gaps between 0 and 1000 us (not measured) on the T6,
  the Pi 4 and the X2 and between 0 and 2000 us (not measured) on the Pi 5 and the
  OK3572-C; any gap above 0 under `performance` on the Pi 4 and the SL1680, and shorter
  gaps under it elsewhere, except 8000 us on the X2 (observed 2026-12-31); and
  the clock and idle state during a single iteration, so also the `ondemand`
  ramp in a short burst.
- A presented composed frame through a shadow buffer, or written directly, on any
  board without a `docs/observed/presented-modes-<board>-*` page; on a board with
  one, the modes, overlay kinds and sizes, cores and governors that the page does
  not have. On the AM62P no merged page times a presented composed frame of any kind.

## 10. Questions that were open

Decision notes, host tests only; nothing here is a board or milestone result.

- **`validate` returns the composition before commit?** Yes, already; no
  code change. `Engine::validate_with` gives `Plan::compositions()` and
  `ce_validate_mask` writes a `ce_composition`. Whether the blend is accepted
  is `Engine::buffer_blended`; validate does not apply the blended rule.
  Folding it into `advise()` was rejected (changes `ce_advice`, unchecked by
  the backend). `docs/precomposition-q10-validate.md`.
- **Overlay changes while the producer of *D* has stopped.** §5 still
  refuses; the engine offers a fill: `Engine::fill_buffer(spare, background,
  blender)` copies a background into a spare with one `Opaque` `BlendOp`
  (`Presentation::check_fill`, `record_fill`); a failed fill spoils the
  spare. The client presents the spare as *D*, two spares alternating
  *(inferred)*. `Engine::fill_buffer` records `TraceEvent::Fill` (line
  `ev=fill`), in the order Fill, Compose, Commit, and nothing when tracing is
  off; every `fill_buffer` error code is covered by trace tests. The C entry
  point `ce_fill_buffer` (taking the `ce_blender` table) is in
  `crates/composition-ffi/src/lib.rs` and
  `crates/composition-ffi/include/composition_engine.h`. Caveat:
  `CE_ERR_BLEND_UNSUPPORTED` can mean a size mismatch (the spare is
  unchanged) or the blender refusing (the spare is spoiled). `drm-harness`
  has `--max-compositions 2` and `--precompose-fill`.
  `docs/precomposition-q10-stopped-producer.md`.
- **Several compositions per frame; blends into a layer other than the
  lowest.** Two per frame, opt-in: `Engine::set_max_compositions`,
  `plan_with_compose`, `Plan::compositions()`, `MAX_COMPOSITIONS = 2`; in C
  `ce_set_max_compositions`, `ce_validate_multi`, `ce_present_multi`,
  `CE_REJECT_COMPOSE_BELOW`; `ce_abi_check` and `CE_ENGINE_SIZE` unchanged.
  Blending into a layer other than the lowest of a run stays refused.
  `drm-harness` has `--max-compositions 2` (`ce_set_max_compositions` /
  `Engine::set_max_compositions`). Stack use, host builds (compiler figures,
  not board figures; `docs/precomposition-ffi-fill-stack.md`). armv7r,
  `codegen-units=1` build, 2026-12-26: frames of `ce_present_multi` 6488
  bytes and `ce_fill_buffer` 656 bytes. thumbv7em, the release build a board
  app links (16 codegen units), 2026-12-30: `ce_present_multi` frame 5720
  bytes, deepest chain in the library 16392 bytes; `ce_fill_buffer` frame 72
  bytes, chain 840 bytes. A thumbv7em thread calling `ce_present_multi` in
  that build therefore needs more than 16 KB of stack, plus what its
  callbacks use.
  `docs/precomposition-q10-multi.md`.
- **Board and VM runs of (b) and (c).** All are **non-milestone CPU
  blends, not hardware composition**; none claims M1, M2 or M3. Pages in
  `docs/observed/`:
  - OK3572-C, 2026-12-26, `--source master`: not composed (every row
    `not composed`; the CRTC gives each layer its own plane):
    `ok3572-c-precompose-fill-multi-2026-12-26.md`.
  - OK3572-C, 2026-12-27, one-plane kernel lease: the composed result of
    rows A1-A6, `--max-compositions 2` and the fill row:
    `ok3572-c-lease-precompose-fill-multi-2026-12-27.md`.
  - Raspberry Pi 4, 2026-12-26, `--source master`: not composed (17
    planes), A5 BLOCKED (one mode); direct one-plane runs compose 120
    frames with `ev=fill` first:
    `rpi4-precompose-fill-multi-2026-12-26.md`.
  - Raspberry Pi 4, 2026-12-27, one-plane kernel lease: composed runner
    evidence, A5 still BLOCKED (one mode):
    `rpi4-lease-precompose-fill-multi-2026-12-27.md`.
  - Armadillo-X2, 2026-12-26: first board observation of both opt-ins on a
    one-plane output: `armadillo-x2-precompose-fill-multi-2026-12-26.md`.
  - NanoPC-T6 (second board), 2026-12-26: not observed, no connected
    output: `nanopc-t6-2-precompose-fill-multi-2026-12-26.md`.
  The RK3588 runs are still owed. `scripts/vkms-vm-test.sh` could not run on
  the task machines (no `qemu-system-x86_64`, no matching `vkms.ko` or
  kernel image, no x86_64 musl target), so there is no vkms result.
- **Roadmap.** The cost of the C-blender fill on boards (plan #492); the
  separate-buffer form only if §2 is ever challenged; the hardware
  milestones M1-M3, which this work does not claim. On the RT1170, its 2D
  engine PXP is a possible alternative to the CPU blend on that chip
  ([`rt1170-pxp-blend-source.md`](rt1170-pxp-blend-source.md): **read from
  source**, its alpha modes **inferred**, **not measured**); it is not
  planned.
