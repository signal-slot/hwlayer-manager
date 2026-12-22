# Pre-composition fallback: blending layers in place into the layer beneath (design)

Design note, written 2026-12-22. It describes how the engine presents a
frame that has more visible layers than the hardware has planes, by blending
the extra layers with the CPU into the buffer of the layer beneath them, and
then scanning that buffer out on one plane. Tags: **read from source** means
stated by this repository's code or documents; **inferred** means concluded
from them.

**Status:** steps 1 to 4 of §8 are implemented: the core
(`crates/composition-core/src/precompose.rs`), the blend
(`crates/composition-blend`), `composition-drm` for dumb buffers and imported
DMA-BUFs (`crates/composition-dmabuf`), and the C API, tested on the host and
against vkms, with DMA-BUFs of vgem. Of step 5, the blend between dumb buffers
and between DMA-BUFs of the display driver has been timed on the Armadillo-X2
([`blend-bench-armadillo-x2-2026-12-22.md`](blend-bench-armadillo-x2-2026-12-22.md)):
correct pixels, and fast enough for 60 frames per second when the overlay
covers a small part of the screen and the client names what it redraws in it.
Rows A1–A6 have not run.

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
It is `Engine::register_engine_writable`, in C
`ce_register_engine_writable`. Without the flag the
planner never chooses the buffer as a destination.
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

The client passes a `LayerMask` with the frame (`Engine::validate_with`,
`Engine::present_with`; in C `ce_present_blending`). It is not a field of `Layer`, so the C structure
`ce_layer` keeps its layout. `validate` and `present` allow no blending.
A layer outside the mask goes on a plane or the frame is
rejected, as today. A safety layer the client wants on a hardware plane
whenever one exists stays out of the mask; a client that accepts it being
blended puts it in.

### 3.3 What the client learns

`Plan::composition` tells the client which layer is the destination and
which layers are blended into it; every other visible layer is on a plane
(§4.4). The trace records each blend (§7).

## 4. Planning

### 4.1 Model

A **composition** is one destination layer *D* and one contiguous run of
layers directly above it in stacking order, *U1 … Un*, blended in that order
into *D*'s buffer. *D* is then shown on a plane and *U1 … Un* are not. This
is the run model that `advise()` already uses (`advise.rs`, read from
source), with one change: the target is the buffer of the lowest layer of
the run, not a buffer the caller provides.

One composition per frame in the first implementation. A frame with two
separated runs is refused, as `advise()` refuses a promoted layer
between two composed ones.

### 4.2 Conditions

A composition is considered only if all of these hold. If no run qualifies,
the frame is refused with `PlanError::NoComposition`, which names the layer
in the way and why (`ComposeBlocker`), preferring an obstacle in a run the
client allowed over a layer it did not allow.

- *D*'s buffer is engine-writable (§3.1), and *U1 … Un* are in the mask
  (§3.2).
- *D* is opaque: blend mode `Opaque` or a format without alpha, and no plane
  alpha. Blended over a translucent *D*, the upper layers would themselves
  become translucent to what is below *D*.
- *D*'s buffer is used by no other layer of the frame, which would show the
  blended pixels too.
- *D* is untransformed and unscaled, so that an output pixel and a pixel of
  *D*'s buffer correspond one to one.
- Each *Ui* is untransformed and unscaled, and lies inside *D*'s destination
  after clipping to the output. A part of *Ui* outside *D* would have to be
  blended over whatever is below *D*, which is not in one buffer.
- The backend can do each blend (`DisplayBackend::can_blend`, §6.1): it
  knows the formats, layouts and mappings. Formats it does not implement are
  refused, not converted.

Whether the buffers are free and complete is a matter of the commit (§5).

### 4.3 Search order

1. The frame as it is, on planes only. If that succeeds, no composition is
   made even if one is allowed. Only a lack of planes leads further
   (`NoPlane`, `BackendRejected`, `LimitExceeded`); a malformed frame is
   refused at once.
2. Otherwise, runs of increasing length, lowest first, as `advise()` does;
   the first run whose remaining layers the planner and the backend's check
   accept wins.

So the plan blends as few layers as the model allows. No cost model is
introduced (no cost model before hardware data). The limit on
backend checks holds for all runs of a call together, the limit on search
steps for each run. If some run could be blended but its frame found no
plane, the error is the planner's for the last such run.

### 4.4 Plan

`Plan::composition` returns the index of *D* and the mask of *U1 … Un*. The
clipped rectangles are not stored: the engine derives them from the frame
again at the commit, which keeps the plan small. `assignments()` holds
hardware planes only, so code that counts planes is unchanged and cannot
count a blended layer by accident. The fingerprint covers every layer, so a
plan with a composition is bound to its frame as before.

## 5. Buffer states

Today a buffer is `Writable`, `Ready`, `Submitted` or `Scanning`
(`presentation.rs`, read from source). Pre-composition adds one fact per
buffer, kept beside those states: whether its content is still the
producer's, is **blended**, or is **spoiled** by a blend that failed.
*Blended* carries a key: a hash of the blends done, their rectangles, alpha
and mode, and for each source a number that changes every time its producer
finishes it. The plan's fingerprint would not do: it is the same after the
overlay was redrawn in the same buffer.

| Event | Rule |
| --- | --- |
| `begin_write`, then `finish_write` | The content is the producer's again: it has drawn a fresh frame. |
| Commit of a plan with a composition into *D* | *D* must be neither submitted nor on screen (`BufferInUse`), and *D* and every *Ui* complete (`BufferNotReady`). If *D* is *blended* with the same key the blend is not repeated, and *D* may be in use, as in any repeated frame. If it is *blended* with another key or *spoiled*, the commit is refused with `PresentError::AlreadyBlended` and nothing is written. |
| Commit that shows a *blended* or *spoiled* buffer in any other way | Refused with `AlreadyBlended`: on a plane without the composition, on another output, or as a source. The buffer holds pixels the frame does not mention. |
| Backend `commit` fails after the blend | The buffer stays *blended*. A retry of the same frame commits without blending again; any other use is refused until the producer redraws it. |
| Blend fails | *D* is *spoiled* and the commit returns `Error::Blend`. |
| Latch, release | As today. *D*'s buffer is released when a later latch replaces it. |
| *U1 … Un* | Read by the blender, never by the display. They are released when the frame is accepted, not at a latch; one the display also uses, on another output, is released when that use ends. After a failed commit nothing is reported as released: the client still owns the frame and may retry it. |

The order inside `Engine::commit` becomes: check the bookkeeping
(`check_submit`, which now includes the *blended* rule), blend, record
*blended*, call the backend, record the submission. A failed check writes
nothing.

Readiness tokens (`readiness.rs`) apply before the blend: the blend waits for
*D* and every *Ui* to be ready. With a backend that waits for readiness
itself, the engine still cannot blend into a buffer whose content is not
complete, so such a frame is refused with `BufferNotReady` until the tokens
have signalled.

## 6. The blender

### 6.1 Interface

Two methods of `DisplayBackend`, both with a default that refuses, so an
existing backend is unchanged and never composes:

```rust
fn can_blend(&self, target: BufferId, op: &BlendOp) -> bool;
fn blend(&mut self, target: BufferId, op: &BlendOp) -> Result<u32, BlendError>;

pub struct BlendOp {
    pub source: BufferId,
    pub source_rect: Rect,
    pub target_rect: Rect,
    pub alpha: u16,
    pub blend: BlendMode,
}
```

They belong to the backend because it owns the buffers: only it can map
memory and maintain caches (the core sees opaque handles). A separate
blender object would need a second path to the same buffers. The engine
calls `blend` once per layer, bottom to top; it returns the pixels written.

### 6.2 Reference implementation

The `no_std`, allocation-free crate `composition-blend` works on pixel
slices with a stride and holds:

- the blend itself for the formats of §4.2, in integer arithmetic, exact to
  the rounding stated in its documentation;
- a **coverage map**: one bit per run of a fixed number of pixels of a row,
  set where the source is not fully transparent. The blend visits only set
  runs, so its cost follows the covered area, not the layer's rectangle.
  The map is rebuilt for the rectangles the source's producer reports as
  changed (damage), or entirely when no damage is given;
- the runs of pixels a blend reads and writes (`spans`), which the
  platform uses for cache invalidation before and cleaning after.

`composition-drm` builds the map of a source at its first blend. It drops the
map when the source is drawn again, or updates it at the next blend for the
parts named to `draw_dumb_buffer_in`. The memory of a buffer that was
imported or exported can change without the backend knowing. For such a source
the map is made anew at every blend, unless the client called
`report_damage` since the blend before, with the parts that changed or none.
A forgotten report costs time, not pixels; a wrong one can cost pixels.

The source's damage limits the work of updating the map only. The blend
itself always covers every set run, because the destination is a fresh
frame each time (§3.1).

A platform binds buffers to slices, or to a `Memory` of its own that is read
and written by copies. `composition-drm` uses the mapping of a dumb buffer as
a slice. An imported DMA-BUF cannot soundly be one, since its producer may
write to it at any time; `composition-dmabuf` maps it when it is imported,
holds the `unsafe` calls, and copies. An MCU backend uses its own addresses
and cache operations.

Around each blend the DMA-BUFs are bracketed with `DMA_BUF_IOCTL_SYNC`. Before
that the backend waits up to 100 ms for their implicit fences: of writers for
a source, of everyone for the target. The ioctl would wait too, but without a
limit. After the limit the blend fails with `ETIMEDOUT` and *D* is spoiled
(§5), so a client with a producer that may be late does better to wait before
it presents. A buffer the CPU cannot map, or not write as a target, is
imported as before and `can_blend` refuses it.

## 7. Trace and events

- `CETRACE` has a `blend` line per blended layer: output, source, target and
  pixels written, or why the blend failed. It comes before the entry of the
  commit it belongs to ([`trace-format.md`](trace-format.md) §3.4).
- A blended layer's buffer gets its `Released` event as §5 says.
- No event says "presented" for a blended layer by itself: it is on screen
  when the submission showing *D* is `Presented`.

## 8. Plan of work

1. Core: the *engine-writable* flag, the layer mask, the composition in
   `Plan`, the *blended* rule, the backend methods. Tests with
   `composition-fake`, which records blends and has no pixels, including the
   adversarial orders: a commit failure after the blend, the same buffer
   offered for two frames, a producer that does not redraw, an overlay that
   has changed since the blend. **Done** (`tests/precompose.rs`).
2. `composition-blend`: the blend and the coverage map, with tests against a
   floating-point reference over random pixels and rectangles. **Done.**
3. `composition-drm`: `blend` over mapped dumb buffers. vkms
   test in the VM: the CRC of a frame presented with a composition equals
   the CRC of the same picture rendered flat into one buffer. That test
   checks the blend's pixels; it is not, and is not reported as, a hardware
   composition result. **Done**
   (`layers_without_a_plane_are_blended_into_the_layer_beneath`).
4. `composition-ffi`: the flag, the mask and a table with the C functions for
   `can_blend` and `blend` (`ce_set_blend_ops`), beside `ce_backend_ops`, whose
   layout is unchanged. The blend itself is the C backend's. **Done**
   (`composition-ffi-staticlib/tests/c/blend.c`).
5. Board: the Armadillo-X2 (one plane per CRTC), on rows A1–A6 that today
   stop at `NoPlane` (`board-regression-armadillo-x2-2026-12-20.md`).

## 9. What must be measured

Known so far: the blend time on the A53 of the i.MX8M Plus, between dumb
buffers and between DMA-BUFs exported by the display driver itself
([`blend-bench-armadillo-x2-2026-12-22.md`](blend-bench-armadillo-x2-2026-12-22.md)).
Not known:

- the blend time between DMA-BUFs of another driver (GPU, video decoder,
  camera), and on an MCU core;
- the cost of the cache maintenance of the covered ranges against the blend
  itself;
- whether the blend fits between the producer's frame and the next latch at
  the panel's refresh rate, with the scenes of `board-scenarios.md`;
- the same for the separate-buffer form, if it is ever built, to confirm or
  correct §2.

## 10. Open questions

- What the engine does when the overlay changes and the producer of *D* has
  stopped: §5 refuses the blend. A client that wants the overlay to stay
  live then presents a frame whose *D* is a buffer of its own, filled with a
  background. Whether the engine should offer that fill is open.
- More than one composition per frame, and blends into a layer other than
  the lowest of a run.
