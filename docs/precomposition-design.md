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
| Commit of a plan with a composition into *D* | Requires *D*'s buffer `Ready` and not *blended*, or *blended* for this same fingerprint (then the blend is not repeated). Otherwise refused with a new `PresentError::AlreadyBlended`, and nothing is written. |
| Blend done | Sets *blended*. From here the buffer's content is the engine's output, whatever happens to the commit. |
| Backend `commit` fails after the blend | The buffer stays *blended*. A retry of the same plan commits without blending again; a different plan into it is refused until the producer redraws it. |
| Latch, release | As today. *D*'s buffer is released when a later latch replaces it. |
| *U1 … Un* | Read by the blender, never by the display. With a synchronous blender they are free when the blend returns, and are released then, not at a latch. |

The order inside `Engine::commit` becomes: check the bookkeeping
(`check_submit`, which now includes the *blended* rule), blend, record
*blended*, call the backend, record the submission. A failed check writes
nothing. A failed blend leaves the buffer as the blender left it and marks it
*blended* anyway, because its pixels can no longer be trusted as the
producer's.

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
**not measured**. All figures are timings of the CPU blend, one run each, with
no run-to-run spread known. A CPU blend is a timing, not a display result; none
of it counts toward M1, M2 or M3.

### 9.1 Blend time per board

`drm-harness precompose-bench`, 1920x1080 opaque overlay (2073600 covered
pixels), medians of 100. `blend` and `blend+sync` are on the mapped dumb buffer
(`blend+sync` has the `DMA_BUF_IOCTL_SYNC` brackets); `heap` is the same blend
in ordinary `Vec<u32>` memory. ns per covered pixel / ms per frame. The heap :
blend ratio is heap time over `blend` time (computed, inferred). The pages
carry the other sizes and kinds (`premul100`, `premul25`).

| board / core | blend | blend+sync | heap | heap : blend | page |
| --- | --- | --- | --- | --- | --- |
| Armadillo-X2, A53 (i.MX8M Plus) | 237.0 ns, 491.4 ms | 237.0 ns, 491.4 ms | 28.9 ns, 59.9 ms | 0.122 | [observed 2026-12-25](observed/precompose-bench-armadillo-x2-2026-12-25.md); earlier mapped-only run [observed 2026-12-24](board-regression-armadillo-x2-precompose-2026-12-24.md) |
| NanoPC-T6, A76 (RK3588) | 288.5 ns, 598.3 ms | 289.2 ns, 599.7 ms | 9.2 ns, 19.0 ms | 0.032 | [observed 2026-12-25](observed/precompose-bench-nanopc-t6-2026-12-25.md) (A76 mapped runs noisy: min 396 ms, max 675 ms) |
| NanoPC-T6, A55 (RK3588) | 208.8 ns, 433.0 ms | 208.8 ns, 433.0 ms | 24.2 ns, 50.1 ms | 0.116 | [observed 2026-12-25](observed/precompose-bench-nanopc-t6-2026-12-25.md) |
| OK3572-C, A53 (RK3572) | 285.7 ns, 592.3 ms | 286.5 ns, 594.1 ms | 22.2 ns, 46.0 ms | 0.078 | [observed 2026-12-25](observed/precompose-bench-ok3572-c-2026-12-25.md) |
| OK3572-C, A73 (RK3572) | 324.6 ns, 673.2 ms | 326.3 ns, 676.6 ms | 20.0 ns, 41.5 ms | 0.062 | [observed 2026-12-25](observed/precompose-bench-ok3572-c-2026-12-25.md) |
| STM32MP257F-DK, A35 | 358.3 ns, 743.0 ms | 358.6 ns, 743.6 ms | 44.5 ns, 92.2 ms | 0.124 | [observed 2026-12-24](observed/precompose-bench-stm32mp257f-dk-2026-12-24.md) |
| Raspberry Pi 4, A72 (output only 1080x1080, so 1166400 covered pixels, not a 1920x1080 frame) | 235.5 ns, 274.6 ms (clipped frame) | 235.5 ns, 274.7 ms (clipped frame) | 17.7 ns, 20.6 ms (clipped frame) | 0.075 | [observed 2026-12-25](observed/precompose-bench-rpi4-2026-12-25.md) |
| i.MX 8M Nano EVK, A53 | not in this table | | | | [observed 2026-12-24](precompose-bench-imx8m-nano-evk-2026-12-24.md) (mapped only, 364 ns per covered pixel there) |
| Verdin AM62P, RPi5, tailvision-01 | not measured | not measured | not measured | not measured | boards were busy |
| MCU core (RT1170 and similar) | **Not measured:** the same on an MCU core | | | | plan #490 |

Clocks: the X2 ran at 1.6 GHz (622 of 623 samples), the T6 A76 at 2.4 GHz,
the T6 A55 at 1.8 GHz and the Pi 4 A72 at 1.8 GHz (observed 2026-12-25); the
other boards' clocks during the runs are **not measured**.

### 9.2 Is the arithmetic the cost, or the mapped buffer?

The mapped buffer is the cost, not the arithmetic: on every measured board the
heap blend takes 0.03 to 0.12 of the mapped `blend` time (heap : blend column
above; blend : heap 8 to 31 times; observed on the dates of the pages). The
attribution of the gap to the mapping is **inferred**: no board page reads the
mapping attribute or a counter. Source reading predicts it:
[`dumb-buffer-mapping-cache-source.md`](dumb-buffer-mapping-cache-source.md)
finds that mainline `mxsfb`/`lcdif`, `rockchip`, `stm` and `vc4` all map dumb
buffers with `dma_mmap_wc` or `pgprot_writecombine`, i.e. `Normal-NC` on arm64
(uncached reads of the destination, write-combined writes); that is read from
source for the mainline trees and inferred for the vendor trees (the OK3572-C
vendor tree, the Armadillo `-at` and the ST kernels). The heap path is not
free: 9 to 45 ns per pixel, about 22 to 70 cycles (inferred, from the
frequencies above), so the arithmetic still matters once the mapping is cheap.
Whether a cached shadow buffer plus a copy to the mapped buffer helps is
**not measured** on any board.

### 9.3 Cache maintenance of the covered ranges against the blend

On these boards the cost is not separable from the blend, because
`blend+sync` minus `blend` is zero or noise:

- X2: under 0.5 % in every case (observed 2026-12-25); the 2026-12-24 run
  equals it (observed 2026-12-24).
- STM32MP257F-DK: under 0.6 % in every case, 0.6 ms of 743 ms for the full
  frame (observed 2026-12-24).
- Raspberry Pi 4: within 0.1 % of `blend` in every case, 64x64 included, 0.002
  ms (observed 2026-12-25).
- NanoPC-T6: the A55 agrees to the 2 microseconds (observed 2026-12-25); the
  A76 differs by 1.4 ms of 598 ms for the full frame, inside its own min-max
  spread of 396 to 675 ms, so it is noise, not a cost (observed 2026-12-25).
- OK3572-C: about 0.3 % (A53, 1.7 ms of 592 ms) and 0.5 % (A73, 3.4 ms of 673
  ms) for the full frame, but a fixed 0.5 to 2 ms for a 64x64 overlay (for
  example 64x64 premul25: 0.67 ms against 1.72 ms on the A53 and 2.89 ms on
  the A73). It is observed 2026-12-25; its cause is **not measured**, and the
  vendor driver's sync path was not read.

The sync is small against the blend: at most 0.5 % on the large cases, and at
most 2 ms where it is visible at all (a 64x64 overlay, on the RK3572 only).
The reason is **inferred**: for the mainline drivers
`DMA_BUF_IOCTL_SYNC` does no cache maintenance (a fence wait only, read from
source), and the mapping is non-cacheable, so there is nothing to flush; the
brackets cost only the ioctl. If a driver gave a cacheable mapping, this
would change and the cost would then be **not measured**: no board here has
one. The cost of an explicit flush of the covered ranges through a cached
mapping is **not measured**.

### 9.4 Does the blend fit one frame at 60 Hz (16.7 ms)?

This is the blend time only: it does not include the latch window, the
producer's frame time or the time before the next latch (§2, §4), and a heap
blend would still have to reach the scanout buffer. The scenario rows A1 to A6
of `board-scenarios.md` blend one opaque XRGB8888 overlay of (w/2) x (h/2),
518400 covered pixels at 1920x1080 in every row, read from source in
[`precompose-overlay-sizes-source.md`](precompose-overlay-sizes-source.md). The bench has
no 960x540 case; the times below are the 1920x1080 opaque time divided by 4,
which is **inferred** from the cost per pixel being flat across sizes on every
page (the 2026-12-24 X2 row blends measured 123.7 to 124.3 ms against 122.9 ms
from this scaling, observed 2026-12-24). The Pi 4 column uses its ns per pixel
times 518400, since its output is 1080x1080 (a 540x540 overlay would be 291600
pixels; **not measured** at 960x540).

| board / core | mapped blend, 518400 px | fits 16.7 ms? | heap blend, 518400 px | fits 16.7 ms? |
| --- | --- | --- | --- | --- |
| Armadillo-X2, A53 | 122.8 ms (observed 2026-12-24 on the row itself: 123.7 to 124.3 ms) | no (about 7x) | 15.0 ms | yes, 1.7 ms to spare |
| NanoPC-T6, A76 | 149.6 ms (noisy) | no | 4.8 ms | yes |
| NanoPC-T6, A55 | 108.2 ms | no | 12.5 ms | yes |
| OK3572-C, A53 | 148.1 ms | no | 11.5 ms | yes |
| OK3572-C, A73 | 168.3 ms | no | 10.4 ms | yes |
| STM32MP257F-DK, A35 | 185.7 ms | no | 23.1 ms | no |
| Raspberry Pi 4, A72 | 122.1 ms | no | 9.2 ms | yes |

Everything in the table is **inferred** from observed numbers (dates above);
the A1-A6 row on the X2 is the only direct observation. So the blend of the
board-scenarios overlay does not fit one 60 Hz frame on any measured board
when the destination is the mapped dumb buffer, by 6.5 to 11 times; in heap
memory it fits on six of seven core entries (all but the A35). The smaller
overlays measured by the pages fit mapped at 64x64 on every board (0.8 to 3.4
ms) and at 256x256 opaque only on the Pi 4 (13.2 ms) and the T6 (A76 10.2 ms,
A55 13.7 ms); 256x256 takes 15 to 24 ms on the others (observed on the dates
of the pages). Other refresh rates, other
outputs and scenes other than A1-A6 are **not measured**; the cost scales
with the covered pixels (inferred).

### 9.5 Not measured

- The same on an MCU core (plan #490).
- The separate-buffer form, if it is ever built, to confirm or correct §2.
- A cached shadow buffer plus copy, mapping attributes read on a board,
  run-to-run spread, pinned governors and temperature, and the i.MX 8M Nano
  figures against the new heap path.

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
  *(inferred)*. No C entry point and no trace event yet.
  `docs/precomposition-q10-stopped-producer.md`.
- **Several compositions per frame; blends into a layer other than the
  lowest.** Two per frame, opt-in: `Engine::set_max_compositions`,
  `plan_with_compose`, `Plan::compositions()`, `MAX_COMPOSITIONS = 2`; in C
  `ce_set_max_compositions`, `ce_validate_multi`, `ce_present_multi`,
  `CE_REJECT_COMPOSE_BELOW`; `ce_abi_check` and `CE_ENGINE_SIZE` unchanged.
  Blending into a layer other than the lowest of a run stays refused. The
  thumbv7em stack of `ce_present_multi` and a C test are not measured.
  `docs/precomposition-q10-multi.md`.
