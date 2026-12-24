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
between two composed ones.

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

Only the first item has been measured; everything else here is still
**not measured**:

- **Measured 2026-12-24 (observed), on the A53 of the i.MX8M Plus:** the
  blend time per covered pixel and per frame, about 237 ns per covered pixel
  and about 491 ms for a full 1920x1080 frame, in
  [`board-regression-armadillo-x2-precompose-2026-12-24.md`](board-regression-armadillo-x2-precompose-2026-12-24.md).
  **Not measured:** the same on an MCU core;
- the cost of the cache maintenance of the covered ranges against the blend
  itself;
- whether the blend fits between the producer's frame and the next latch at
  the panel's refresh rate, with the scenes of `board-scenarios.md`;
- the same for the separate-buffer form, if it is ever built, to confirm or
  correct §2.

## 10. Open questions

- Whether the client should get the composition back from `validate` before
  committing, to draw something else instead (today's `advise()` answers a
  similar question without a plan).
- What the engine does when the overlay changes and the producer of *D* has
  stopped: §5 refuses the blend. A client that wants the overlay to stay
  live then presents a frame whose *D* is a buffer of its own, filled with a
  background. Whether the engine should offer that fill is open.
- More than one composition per frame, and blends into a layer other than
  the lowest of a run.
