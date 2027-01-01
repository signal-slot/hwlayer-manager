# An optional shadow buffer for `DrmBlender`: options, rules and the figures that decide

**Status, 2026-12-30: nothing is decided, and nothing is implemented.** This
note lists the options and the rules so that a decision can follow quickly once
the figures exist.

**Figures filled in (observed 2026-12-30):** the one-frame totals and parts, the
mapping cost `M` and the direct opaque copy `K` of seven boards (nine cores):
Raspberry Pi 5, OK3572-C (A53 and A73), Raspberry Pi 4, Verdin AM62P, Luna
SL1680, Armadillo-X2 and NanoPC-T6 (A76 and A55) (§11), with a reading of every
rule (§12). The readings are evidence for the owner, not a decision.

**Added (observed 2026-12-30 and 2026-12-31):** the one-frame totals of S3 (the
blender copies the overlay to heap first) on the same nine cores (§11.10) and
the second half of rule 8 (§12.1).

**Open:** every timing used here ran iterations back to back; the pages with an
idle gap between frames are not read here. The sizes of the fit-bounds pages
(table under 11.2) are read for rules 4, 5, 9, 10 and 13 only. S3 was
not run at them (except 640x360 on the Verdin AM62P), nor without the refresh
that an opaque overlay does not need. A
direct path in `composition-blend` (§8, option C) is not implemented; `K` is
timed by a loop in the bench.

A CPU blend is not hardware composition and never counts toward M1, M2 or M3.
This note does not choose the M3-06 third target; that is the owner's decision.

Tags: **read from source** (file and line, at commit `f36a8b3e980a`),
**observed <date>** (a linked page), **inferred** (reasoning or arithmetic,
including every ratio, sum and difference), **not measured**. Paths are short:

| Short name | File |
| --- | --- |
| `blend.rs` | `crates/composition-drm/src/blend.rs` |
| `cb` | `crates/composition-blend/src/lib.rs` |
| `engine.rs`, `presentation.rs`, `planner.rs`, `blender.rs` | `crates/composition-core/src/` |
| `precompose.rs` | `tools/drm-harness/src/precompose.rs` |
| design | [`precomposition-design.md`](precomposition-design.md) |

## 1. What is being considered

Today `DrmBlender` blends straight into the mapping of the destination *D*
(`blend.rs:494`, `:524`; read from source). With a **shadow**, a block of
ordinary cacheable heap memory, one call would do three steps instead:

1. **refresh**: copy the pixels the blend will read from *D*'s mapping into the
   shadow;
2. **blend** every operation into the shadow;
3. **copy** the result from the shadow back to *D*'s mapping.

The scanned-out buffer, the plan and the plane assignment stay the same. The
reason to consider it was design §9.5: when this note was started, blend plus
copy beat the in-place mapped blend on the boards measured, but the refresh had
been timed separately and never in the same frame. The one-frame timing of all
three steps now exists: §11.2 (mapped and heap overlay, observed 2026-12-30) and
§11.10 (overlay copied to heap first, observed 2026-12-30 and 2026-12-31).

## 2. What changes inside `blend`, and what must not

### 2.1 Today (read from source)

| Step | Where |
| --- | --- |
| Check every buffer, format and self-blend before anything is mapped | `blend.rs:451`-`:473` |
| Open *D* for the whole call: write access, or read-write if any operation reads the destination | `blend.rs:485`-`:494` |
| For each operation: open the source, build its coverage map unless opaque, blend, close the source | `blend.rs:504`-`:528` |
| Close *D* and report a failed end | `blend.rs:532`-`:534` |

With a shadow, only the target of the `cb::blend` call at `blend.rs:524`
changes, with a refresh before the loop and a copy after it.

### 2.2 What must stay the same

- **The pixels.** Each output pixel depends only on the source and destination
  words (`cb:349`), so blending in a copy gives the same words (inferred).
  Pixels in the rectangle that no operation writes are copied back unchanged,
  X byte included.
- **The return value** is the pixels the blend wrote (`blender.rs:56`-`:60`),
  not the pixels copied. The engine puts it in the trace (`engine.rs:822`).
- **Order**: operations apply in the order given.
- **Synchronous**: when `blend` returns, no source is read any more, because the
  engine then releases the sources (`engine.rs:846`-`:847`).
- **Refusals write nothing** (`blend.rs:450`).
- **No allocation per frame.** The blender keeps its parameters and map words
  for this reason (`blend.rs:219`-`:221`, `:311`-`:313`).
- **The trait, the engine and the C table.** The shadow is private to
  `DrmBlender`; `Blender::blend(dst, ops)` is enough for it (inferred).

One thing does change (inferred): the in-place blend writes only covered pixels,
while the copy writes the whole rectangle. The contract allows this, since the
engine may write any pixel of an engine-writable buffer (design §3.1).

### 2.3 Buffer states

No rule changes (read from source):

- A fresh frame from the producer clears *blended* (`presentation.rs:370`).
- A retry of a commit that failed after its blend does not call the blender
  (`presentation.rs:498`, `engine.rs:788`), so it neither refreshes nor copies.
- A blended *D* offered for another plan is refused (`presentation.rs:499`).

### 2.4 Errors

After any blender error the engine marks *D* spoiled and refuses it until it is
redrawn or filled (`engine.rs:814`, `:850`; `presentation.rs:408`). It cannot
tell whether anything was written, since `BlendError` does not say
(`blender.rs:36`-`:52`).

| Failure | In place, today | With a shadow (inferred) |
| --- | --- | --- |
| Refused by the first checks | *D* untouched | *D* untouched |
| Opening a source fails at operation *n* | Operations before *n* are already in *D* | Nothing has been copied: *D* still holds the producer's frame |
| Closing a source fails | As above, and operation *n* is in *D* too | As above, if the copy waits for every source to close |
| Failure between two copied rectangles | Does not exist | *D* holds some final and some original rectangles |
| Closing *D* fails | *D* is written; its coherency is unknown | The same |

Two rules follow (inferred):

- **Copy only after every operation and every source close has succeeded.** Do
  all layout checks before the first copied row. The copy itself then has no
  error return, which leaves only the final close of *D*.
- **An error still means "spoiled".** A shadow makes *D* intact in more cases,
  but using that would need a new "nothing written" error in the engine. That
  is a contract change and not part of this proposal.

## 3. Allocation, size and lifetime

### 3.1 Who allocates, and when

The blender should allocate when the shadow is switched on or a buffer is bound,
never inside `blend` (§2.2). Allocation failure should be an `io::Error` from
that call. The memory should also be written once there, so that first-touch page
faults do not fall in the first frame (inferred; the fault cost of heap memory is
not measured, and the bench touches its shadow before timing,
`precompose.rs:1302`).

The blender does not know which buffers are destinations: `bind_dumb` takes no
flag (`blend.rs:355`), and the harness binds overlays and destinations alike
(`precompose.rs:304`). So the client has to name the destinations or give a
capacity.

### 3.2 One shadow per blender, or per buffer

The content is only valid within one `blend` call (§4), so a shadow is scratch
space and need not belong to a buffer (inferred).

| Choice | For | Against |
| --- | --- | --- |
| **One per blender**, sized for its largest destination | Least memory; two compositions in a frame run one after the other and can share it | Sizing needs a capacity or a scan of the bindings |
| **One per destination binding** | Freed with the binding | Multiplied by the producer's buffer count, for no gain |

### 3.3 How much memory

At 4 bytes per pixel with no row padding (arithmetic, inferred):

| Shadow covers | 1920x1080 | 1080x1080 | 1024x600 |
| --- | --- | --- | --- |
| Whole output | 8294400 B | 4665600 B | 2457600 B |
| One overlay of (w/2) x (h/2) | 2073600 B | 1166400 B | 614400 B |
| A band of 16 full rows | 122880 B | 69120 B | 65536 B |

- **Whole output** is what the bench does, so the figures of §11 describe it.
- **The rectangles' bounding box** needs less, but its size depends on the
  frame. It can grow, so either the capacity is fixed and a larger frame falls
  back to the in-place path, or it allocates once more.
- **A band** (refresh, blend and copy a few rows at a time) may stay in the
  cache, but is the hardest to get right. All sources must stay open together,
  while today they open one at a time (`blend.rs:511`, `:526`), and the coverage
  words, kept per source (`blend.rs:221`), would need handling per operation.
  **Not measured**; no bench path covers it.

With one blender serving several outputs, one shadow of the largest output is
enough, because commits run one after another. With one blender per output,
count one shadow each (inferred).

### 3.4 Mode change, unbind, device loss

- **Mode change.** The blender never sees a mode, only buffers. New-size buffers
  are new bindings; the capacity must grow then or at an explicit call.
- **Unbind** drops the binding (`blend.rs:424`-`:428`). The shadow holds no GEM
  handle and no descriptor, so it adds nothing to the rule that a dumb buffer is
  unbound before it is destroyed (`blend.rs:352`-`:354`). A shared shadow can
  stay allocated until the blender is dropped.
- **Device loss.** The harness replaces the whole blender when it reopens the
  device (`tools/drm-harness/src/session.rs:546`-`:549`), which frees the shadow.

## 4. The refresh rule

**Before the first operation of a call, copy from *D* every pixel that an
operation may read or that the copy will write back without its having been
overwritten. After the last operation, copy back. Never refresh in between, and
never keep the content for the next call.**

### 4.1 Which rectangle

- An operation that is not opaque at full plane alpha reads the destination
  (`cb:432`), and its coverage map may skip pixels. Its whole clipped
  destination rectangle must be refreshed.
- **An opaque operation at full plane alpha needs no refresh.** It overwrites
  its whole clipped rectangle, and the old value does not affect the result
  (`cb:349`-`:377`: the destination's weight is 0). The blender already
  computes this condition for the access mode (`blend.rs:485`-`:487`).
- The invariant is: **pixels copied back ⊆ pixels refreshed ∪ pixels
  overwritten by an opaque operation.** Copying a bounding box when only the
  separate rectangles were refreshed breaks it and shows stale pixels.
- Clip exactly as `cb::blend` does (`cb:404`), or a clipped opaque operation
  leaves pixels that are neither refreshed nor written.

This matters for reading the bench: `shadow-frame` refreshes for **every** kind,
opaque included (`precompose.rs:94`-`:104`). For an opaque overlay the time a
shadow needs is the blend and copy parts only. Rows A1-A6 blend one opaque
overlay ([overlay sizes](precompose-overlay-sizes-source.md), read from source).

### 4.2 Several operations in one call

Overlapping operations need **one refresh, before the first**. Refreshing the
second rectangle after the first operation would overwrite, in the shadow, the
part of the first result that has not been copied to *D* yet (inferred).
Refreshing an overlap twice before the first operation is correct but wastes
reads. For distant rectangles, separate rectangles read less than one box.

### 4.3 Several compositions in one frame

Each composition is its own `blend` call with its own destination
(`engine.rs:785`-`:809`), and no other visible layer may show that destination
(`planner.rs:1013`-`:1017`). So each needs its own single refresh, from its own
*D*. Nothing can be shared except the scratch memory (inferred).

### 4.4 Why an earlier result must never be the source

- **A blend over its own result is wrong** wherever the overlay is translucent
  (design §3.1): the overlay is applied twice.
- **The engine guards *D*, not the shadow.** It ensures that *D* is a fresh
  frame when a composition's blend runs (§2.3). It knows nothing of a shadow, so
  one kept from the last frame would bypass that guard.
- **The blender cannot tell whether old content is still valid.** A `BlendOp`
  has buffers, rectangles, alpha and mode (`blender.rs:20`-`:32`), and no write
  stamp or damage. The producer redraws *D* every frame anyway (design §3.1).
- **`fill_buffer` calls the same `blend`** (`engine.rs:517`) with a spare that
  may hold an old result. That is one opaque operation over the whole buffer, so
  by §4.1 it is not refreshed, and the old result is not used.

The bench avoids the problem another way: it refreshes from a second, unblended
buffer that is only read, because it blends the same case many times
(`precompose.rs:110`-`:121`). In `DrmBlender` the source of the refresh is *D*
itself, which is a fresh frame. The two should cost the same, but that is
inferred, not measured.

## 5. Sync brackets and mappings

### 5.1 `DMA_BUF_IOCTL_SYNC`

A DMA-BUF is mapped once, at bind (`blend.rs:389`), and bracketed in each blend.

| Buffer | Today (read from source) | With a shadow (inferred) |
| --- | --- | --- |
| *D* | One bracket around everything, read-write if any operation reads it, else write (`blend.rs:485`-`:494`, `:532`) | **One bracket**: same place and same access rule, since the refresh is needed exactly when an operation reads *D*. Or **two**: read around the refresh, write around the copy |
| Each source | Read, around its map and blend (`blend.rs:511`, `:526`) | The same; with a heap copy of the overlay, only around that copy |

One bracket is the smaller change. Two would leave *D* never opened for writing
when a blend fails, at the price of another pair of ioctls. In the mainline
drivers read so far the ioctl does no cache maintenance
([mapping cache page](dumb-buffer-mapping-cache-source.md), read from source),
and design §9.3 found it small. With a cacheable mapping it would clean the
whole buffer, because the ioctl has no range (`blend.rs:24`-`:25`).

The heap shadow needs no cache maintenance: only the CPU touches it (inferred).

### 5.2 Mapping a dumb buffer for each blend

A dumb buffer is mapped again in every blend: one `MAP_DUMB` ioctl and one
`mmap` (`blend.rs:144`; `drm` 0.15.0 `src/control/mod.rs:685`-`:703`), then one
`munmap` on close (`src/control/dumbbuffer.rs:66`-`:72`). That happens once for
*D* and once per operation. A shadow does not change the count: *D* stays mapped
from the refresh to the copy (inferred).

**The one-frame bench does not contain this cost, nor the sync brackets.** It
maps its buffers once, outside the timing, and uses no brackets
(`precompose.rs:92`-`:97`, `:1489`-`:1500`). The harness's `compose` record times
the whole `blend` call, mappings included (`precompose.rs:277`-`:287`). The
mapping cost alone is timed by the bench's `map` paths: it is `M` in §11
(observed 2026-12-30), for one destination and one overlay. With more than one
overlay it is **not measured**.

Keeping a dumb mapping open between blends is a separate change that would help
the in-place path as well. It should not be hidden inside this one.

## 6. The coverage map

The map is built from the source's alpha over the operation's rectangle
(`blend.rs:294`-`:303`) and is independent of the destination, so blending into
a shadow uses it unchanged. Opaque operations use none (`blend.rs:519`).

- **It reads the overlay a second time.** The scan reads alpha until the first
  non-zero pixel of each 16-pixel run (`cb:265`-`:272`), and the blend then reads
  the covered runs again. With a mapped overlay both reads go to the mapping.
- **It could shrink the refresh and the copy** to the covered runs. That needs
  every map before the refresh, but the map words belong to the source
  (`blend.rs:221`), so two operations with the same source would overwrite each
  other's map. The bench moves whole rectangles, so any gain is **not measured**.
- **`touched_ranges` is not safe for this as it stands.** When its output list is
  full it widens the last range to cover the rest (`cb:478`-`:480`), which can
  include pixels outside the rectangle that were never refreshed.

First version, if there is one: whole rectangles, map used for the blend only.

## 7. The overlay source

Reading a **mapped** overlay is the largest cost in the shadow path today. At
1920x1080 opaque, moving the overlay to heap took `shadow` from 279.7 to 63.0 ms
on the X2 ([observed 2026-12-27](observed/precompose-bench-armadillo-x2-2026-12-27.md))
and from 163.9 to 21.1 ms on the T6 A76
([observed 2026-12-27](observed/precompose-bench-nanopc-t6-2026-12-27.md)). So a
shadow for *D* alone leaves most of the cost in place (inferred). More boards are
in design §9.5 and Table 9.1c.

| Source option | What the client supplies | Notes (inferred unless tagged) |
| --- | --- | --- |
| **S1. Mapped overlay** | Nothing new | Bench path `shadow-frame` |
| **S2. Client's heap memory** | The overlay's pixels in ordinary memory, bound to its `BufferId`, with a layout | Bench path `shadow-frame-heapsrc`. Needs a new binding kind: heap storage exists only for tests (`blend.rs:116`-`:118`). It also needs a rule for who may write it between blends |
| **S3. Blender copies the overlay to heap first** | Nothing new | Costs an extra copy and extra heap of the overlay's size. Bench path `shadow-frame-copysrc`, timed on the seven boards (§11.10, observed 2026-12-30 and 2026-12-31) |
| **S4. Cacheable DMA-BUF** | A DMA-BUF whose exporter gives a cached CPU mapping and real sync maintenance | Fits `bind_dmabuf` unchanged. Which boards could also scan it out is not established here; **not measured** |

**S2 has a catch.** The planner uses planes first and composes only when it must
(design §4.3). An overlay that is blended in one frame may need a plane in the
next, and then it must be in a scanout buffer. A client that supplies heap memory
either keeps both up to date or accepts that this overlay is always blended.

**S3 cost terms.** Let `R(X)` be a row-by-row copy of rectangle *X* out of a
mapping, `B_map` and `B_heap` the blend into the shadow from a mapped and a heap
overlay, `C` the copy back, *U* the overlay's rectangle and *D* the refreshed one:

```
S1 = R(D) + B_map  + C
S2 = R(D) + B_heap + C
S3 = R(D) + R(U) + B_heap + C          (R(D) = 0 for an opaque overlay, §4.1)
```

S3 beats S1 when `R(U) < B_map - B_heap`. **It did in every case timed:** all
240 combinations of core, governor, size and kind in the copied-source sessions
(§11.10) have `R(U)` below `B_map - B_heap` and the S3 total below the S1 total
(observed 2026-12-30 and 2026-12-31, comparison inferred).

**Did copying the overlay out cost what copying the base out did?** About, on
most cores, and not on all. Below, the `-source` median (`R(U)`) is set against
the `-refresh` median (`R(D)`) of the same `shadow-frame-copysrc` iterations,
where both rectangles have the size of the overlay. Ranges are over the sizes,
kinds and governor sets of a core (observed 2026-12-30 and 2026-12-31; ratios
and differences inferred).

| board / core | `R(U) / R(D)`, 64x64 | `R(U) / R(D)`, 256x256 and up | `R(U) - R(D)` in ms, 256x256 and up | S3 / S1 total | S3 / S2 total |
| --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | 0.66 to 0.67 | 0.95 to 1.03 | -0.02 to +0.07 | 0.20 to 0.37 | 1.18 to 1.41 |
| OK3572-C, A53 | 1.00 to 1.00 | 0.99 to 1.02 | -0.34 to +0.52 | 0.45 to 0.51 | 1.52 to 1.78 |
| OK3572-C, A73 | 0.89 to 0.89 | 0.95 to 1.06 | -0.98 to +0.71 | 0.17 to 0.27 | 1.24 to 1.62 |
| Raspberry Pi 4, A72 | 0.87 to 0.96 | 0.93 to 1.10 | -0.07 to +0.17 | 0.21 to 0.36 | 1.23 to 1.49 |
| Verdin AM62P, A53 | 0.99 to 0.99 | 0.98 to 1.01 | -0.10 to +0.26 | 0.45 to 0.51 | 1.48 to 1.74 |
| Luna SL1680, A73 | 1.01 to 1.01 | 1.02 to 1.23 | +0.02 to +0.53 | 0.17 to 0.27 | 1.25 to 1.57 |
| Armadillo-X2, A53 | 1.00 to 1.00 | 0.98 to 1.05 | -1.07 to +0.38 | 0.48 to 0.54 | 1.45 to 1.73 |
| NanoPC-T6, A76 | 0.95 to 0.98 | 0.98 to 1.05 | -0.04 to +0.11 | 0.21 to 0.35 | 1.13 to 1.52 |
| NanoPC-T6, A55 | 1.00 to 1.01 | 0.99 to 1.01 | -0.11 to +0.49 | 0.45 to 0.54 | 1.44 to 1.72 |

On the SL1680 the overlay copy costs more than the refresh: 10 to 23 % more at
1920x120 and 12 % more at 960x540 (observed 2026-12-31, ratios inferred). Why,
and why the 64x64 copy is cheaper than its refresh on the Pi 5, OK3572-C A73 and
Pi 4, is **not measured**.

S3 could skip `R(U)` for an unchanged overlay, but the blender is not told when a
source was redrawn (§4.4), so that needs a new call from the client. A stale copy
would show an old overlay, which is a serious fault for a safety indicator.

## 8. Alternatives

| | Option | For | Against |
| --- | --- | --- | --- |
| **A** | **Stay in place** (today) | No memory, no new rule; smallest code | Reads and writes the mapping pixel by pixel; does not fit 60 Hz for the A1-A6 overlay on any board measured (design §9.4; inferred) |
| **B** | **Shadow** (this note), with source S1, S2 or S3 | Same contract, same buffers | Memory, the refresh, more ways to be wrong |
| **C** | **Direct path for opaque overlays**: write `source \| 0xFF000000`, never load the destination | No shadow and no refresh; found bit-exact in the [loop study](composition-blend-loop-study.md); covers every A1-A6 row | A change to `composition-blend`; opaque only. Still reads a mapped overlay unless the source is in heap. A bench loop of this kind is timed (`K`, §11, observed 2026-12-30); the path in `composition-blend` is not implemented |
| **D** | **Separate output buffer** (design §2) | The producer's buffer stays unblended, so an overlay can change while the producer has stopped | The whole output is read and written every frame; the engine must own scanout buffers. A different contract, not a blender option |
| **E** | **Cacheable mapping of *D*** | In-place blend at close to heap speed (inferred) | Needs a driver or allocator that gives one, and cache cleaning before scanout. No board here is known to have one (design §9.3). **Not measured** |
| **F** | **Producer draws *D* in heap; the blender blends there and copies out** | No refresh | The whole frame is copied out each time, and the producer has to change |

C deserves a look before B. The in-place loop passes the old destination pixel to
`blend_px` even for an opaque overlay (`cb:422`-`:423`), and on thumbv7em the
compiled loop really loads it (observed 2026-12-30 in a listing,
[loop study](composition-blend-loop-study.md)). That the arm64 build does so too
is inferred. B and C can also be combined: C for opaque operations, B for
translucent ones.

## 9. Switching it on

- **The default stays the in-place path**, with the same pixels, brackets and
  mappings as today, and no shadow memory.
- The switch is explicit, on the blender or per destination, for example a mode
  of *off* or *shadow with this capacity* (a sketch, not an agreed API).
- **No automatic choice.** The project has no cost model (design §4.3), and the
  right choice depends on the board, the overlay size and its source.
- If a frame needs more than the capacity, either it is blended in place, which
  is correct but slower, or it is refused. This is open. A fallback should be
  visible to the client, or a missed frame will be hard to explain.
- `drm-harness` would need its own opt-in flag, and its output should name the
  mode. The C API is unaffected: C clients bring their own blender.

## 10. Tests it would need

**Host, in `blend.rs`, using the heap store that exists for tests:**

1. Shadow and in-place give identical bytes over the whole buffer, padding
   included, for random rectangles, modes, plane alphas, both destination formats
   and all clipping cases; and the same return value.
2. Two and three overlapping translucent operations in one call match in-place.
   This fails if a refresh happens between operations.
3. Distant rectangles, with a marker value in the shadow beforehand: no marker
   reaches *D*.
4. An opaque operation is not refreshed, alone and overlapped by a translucent
   one. A fill of a spare holding an old result gives the background exactly.
5. Two successive calls with a redrawn *D* between them: the second result has
   nothing of the first.
6. A source failing at the second operation leaves *D* byte-identical. Today's
   in-place behaviour is pinned beside it.
7. A failed close of a source prevents the copy; a failed close of *D* is
   reported. Both need a test store that can fail.
8. No allocation inside `blend` after switching on; correct behaviour above the
   capacity; unbind and rebind at a larger size.
9. With the switch off, all existing tests pass unchanged.

**Engine:** a commit that fails after the blend, then a retry, calls the blender
once. A failed shadow blend leaves *D* refused until it is redrawn.

**vkms:** the CRC test (`crates/composition-drm/tests/vkms_compose.rs:340`) runs
again with the shadow on, for both binding kinds. It checks pixels, not hardware.

**Board:** the `compose` record's blend time with the switch off and on, in the
same session.

## 11. The figures that decide

Per board and core, for each size (64x64, 256x256, 1920x120, 960x540,
1920x1080) and kind (`opaque`, `premul100`, `premul25`):

| Name | Figure | Where from | Table |
| --- | --- | --- | --- |
| `T` | Frame period of the board's mode | [latch budget](precomposition-latch-budget.md) §3 and the pages of 11.1 | 11.1 |
| `F_map`, `F_heap` | Median one-frame total, mapped and heap overlay | `shadow-frame`, `shadow-frame-heapsrc` | 11.2 |
| `F_S3` | Median one-frame total with the overlay copied to heap inside the timing | `shadow-frame-copysrc`, copied-source pages | 11.10 |
| `F_max` | Largest `ns_max` of that total over all runs | Same logs | 11.3 |
| `spread` | (max - min) / median of the per-run medians | Same logs, as [`precompose-frame-fit.py`](../scripts/precompose-frame-fit-README.md) computes it | 11.4 |
| `r`, `b`, `c` | Refresh, blend and copy medians from the same iterations | The `-refresh`, `-blend`, `-copy` lines | 11.5 |
| `sum` | Separately timed `shadow-refresh` + blend + copy, and the total's difference from it | Same logs | 11.6 |
| `I` | In-place `blend+sync` | The map-direct pages of 11.1 | 11.7 |
| `M` | Map and unmap of one destination and one overlay | `map-unmap`, map-direct pages | 11.8 |
| `K` | Direct opaque copy (option C) | `direct`, `direct-heapsrc`, map-direct pages | 11.9 |
| `O` | Everything else in the frame: latch window, latch-to-client delay, producer, engine work, commit | [Latch budget](precomposition-latch-budget.md) §2 and §3 | Mostly **not measured** |

Reading rules:

- **For opaque overlays use `b + c`**, not the total (§4.1). It is a sum of
  medians from the same iterations, so inferred. The totals in 11.2 to 11.4 and
  11.6 include the refresh for `opaque` too.
- **"Fits" from the script means the total alone is at most `T`.** That is
  necessary, not sufficient: `M` and `O` still have to fit.
- **`I` reads the mapped overlay.** Compare it like for like only with
  `shadow-frame` (`F_map`). `blend+sync` maps its DMA-BUFs once, so it does not
  include `M`.
- **`M` is the `map-unmap` line.** `map-touch` on the same pages is page faults
  plus the accesses, so only an upper bound on the fault cost.
- The bench's base buffer is always 1920x1080, whatever the overlay size. How
  `M` splits between the two buffers was **not measured**.
- **`K` is opaque only** and contains neither mapping cost nor sync brackets.
  `K + M` is therefore an inferred sum, not a measured time.
- All values are CPU times. Nothing was displayed, and commit and latch are not
  included.

Every table below has one set of rows per board and core. Times are ms. A figure
is the median over the runs of the per-run medians unless the table says
otherwise. Each session has 5 runs per core, except 6 in the one-frame sessions
of the Armadillo-X2 and in both sessions of the NanoPC-T6.

### 11.1 Sessions, `T` and pages

All sessions observed 2026-12-30.

| board / core | `T` | governor | conditions | one-frame page (`F`, `r`, `b`, `c`, `sum`) | map-direct page (`I`, `M`, `K`) |
| --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | 16.667 | `performance` | 1920x1080 output | [2026-12-30](observed/precompose-bench-rpi5-2026-12-30.md) | [2026-12-30](observed/precompose-bench-map-direct-rpi5-2026-12-30.md) |
| OK3572-C, A53 | 16.667 | `performance` | 1920x1080; Weston running | [2026-12-30](observed/precompose-bench-ok3572-c-2026-12-30.md) | [2026-12-30](observed/precompose-bench-map-direct-ok3572-c-2026-12-30.md) |
| OK3572-C, A73 | 16.667 | `performance` | 1920x1080; Weston running | [2026-12-30](observed/precompose-bench-ok3572-c-2026-12-30.md) | [2026-12-30](observed/precompose-bench-map-direct-ok3572-c-2026-12-30.md) |
| Raspberry Pi 4, A72 | 16.667 (what-if; the sink's mode is 16.647) | `ondemand`, clock at maximum | 1920x1080 buffers, **blend timing, not a displayed frame** | [2026-12-30](observed/precompose-bench-rpi4-2026-12-30.md) | [2026-12-30](observed/precompose-bench-map-direct-rpi4-2026-12-30.md) |
| Verdin AM62P, A53 | 16.667 (what-if; the panel's is 16.994) | `performance` | 1920x1080 buffers, **blend timing, not a displayed frame**; display demo running | [2026-12-30](observed/precompose-bench-verdin-am62p-2026-12-30.md) | [2026-12-30](observed/precompose-bench-map-direct-verdin-am62p-2026-12-30.md) |
| Luna SL1680, A73 | 16.667 | `schedutil`, clock at maximum in all but a few samples | 1920x1080 output | [2026-12-30](observed/precompose-bench-sl1680-2026-12-30.md) | [2026-12-30](observed/precompose-bench-map-direct-sl1680-2026-12-30.md) |
| Armadillo-X2, A53 | 16.667 | `performance` | 1920x1080; no display client; **unpinned** (no `taskset`) | [2026-12-30](observed/precompose-bench-armadillo-x2-2026-12-30.md) | [2026-12-30](observed/precompose-bench-map-direct-armadillo-x2-2026-12-30.md) |
| NanoPC-T6, A76 | 16.667 | `performance` | 1920x1080; no display client | [2026-12-30](observed/precompose-bench-nanopc-t6-2026-12-30.md) | [2026-12-30](observed/precompose-bench-map-direct-nanopc-t6-2026-12-30.md) |
| NanoPC-T6, A55 | 16.667 | `performance` | 1920x1080; no display client | [2026-12-30](observed/precompose-bench-nanopc-t6-2026-12-30.md) | [2026-12-30](observed/precompose-bench-map-direct-nanopc-t6-2026-12-30.md) |

The map-direct sessions ran `shadow-frame` and `shadow-frame-heapsrc` again. Their
medians differ from those of the one-frame pages by -10.4 to +20.1 % over the
nine cores, by -3.3 to +7.0 % without the NanoPC-T6 A76, and by -1.7 to +2.3 %
without the OK3572-C A73 as well (inferred). Tables
11.2 to 11.6 use the one-frame pages; 11.7 to 11.9 use the map-direct pages.

### 11.2 `F_map` / `F_heap`

One-frame total, mapped overlay / heap overlay, observed 2026-12-30.

| board / core | kind | 64x64 | 256x256 | 1920x120 | 960x540 | 1920x1080 |
| --- | --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | opaque | 0.277 / 0.054 | 4.315 / 0.752 | 15.064 / 2.547 | 34.374 / 6.031 | 137.731 / 23.754 |
| Raspberry Pi 5, A76 | premul100 | 0.291 / 0.057 | 4.548 / 0.790 | 15.901 / 2.684 | 36.242 / 6.426 | 145.446 / 25.286 |
| Raspberry Pi 5, A76 | premul25 | 0.117 / 0.032 | 1.769 / 0.407 | 6.116 / 1.344 | 14.009 / 3.307 | 55.884 / 12.930 |
| OK3572-C, A53 | opaque | 0.708 / 0.223 | 11.291 / 3.602 | 39.937 / 12.702 | 90.773 / 29.393 | 360.468 / 113.573 |
| OK3572-C, A53 | premul100 | 0.749 / 0.233 | 11.941 / 3.818 | 42.094 / 13.375 | 95.516 / 30.974 | 379.689 / 119.875 |
| OK3572-C, A53 | premul25 | 0.666 / 0.173 | 10.604 / 2.760 | 37.315 / 9.613 | 84.621 / 22.458 | 337.006 / 88.418 |
| OK3572-C, A73 | opaque | 0.609 / 0.122 | 9.691 / 1.907 | 34.182 / 6.459 | 77.488 / 14.946 | 308.407 / 57.797 |
| OK3572-C, A73 | premul100 | 0.660 / 0.130 | 10.504 / 2.089 | 37.152 / 7.025 | 83.555 / 15.976 | 334.157 / 62.139 |
| OK3572-C, A73 | premul25 | 0.576 / 0.071 | 9.146 / 1.101 | 32.213 / 3.662 | 72.640 / 8.630 | 290.082 / 32.232 |
| Raspberry Pi 4, A72 | opaque | 0.647 / 0.114 | 10.302 / 1.771 | 36.409 / 6.266 | 82.506 / 14.390 | 328.377 / 56.407 |
| Raspberry Pi 4, A72 | premul100 | 0.687 / 0.122 | 10.945 / 1.916 | 38.718 / 7.132 | 87.676 / 16.206 | 348.716 / 61.880 |
| Raspberry Pi 4, A72 | premul25 | 0.272 / 0.067 | 4.378 / 1.015 | 15.460 / 3.767 | 35.383 / 8.774 | 139.872 / 33.340 |
| Verdin AM62P, A53 | opaque | 0.977 / 0.311 | 16.409 / 5.470 | 55.855 / 18.047 | 127.214 / 41.963 | 505.556 / 163.070 |
| Verdin AM62P, A53 | premul100 | 1.019 / 0.325 | 17.263 / 5.804 | 59.018 / 19.074 | 133.970 / 44.329 | 533.106 / 172.086 |
| Verdin AM62P, A53 | premul25 | 0.897 / 0.232 | 14.962 / 4.001 | 51.173 / 13.437 | 116.213 / 31.087 | 461.767 / 121.363 |
| Luna SL1680, A73 | opaque | 0.594 / 0.126 | 9.424 / 1.897 | 33.371 / 6.750 | 75.581 / 15.713 | 302.654 / 63.149 |
| Luna SL1680, A73 | premul100 | 0.647 / 0.135 | 10.276 / 2.035 | 36.195 / 7.276 | 82.158 / 16.923 | 328.438 / 66.383 |
| Luna SL1680, A73 | premul25 | 0.565 / 0.068 | 8.961 / 0.986 | 31.600 / 3.576 | 71.640 / 8.628 | 286.585 / 34.148 |
| Armadillo-X2, A53 | opaque | 0.658 / 0.236 | 10.537 / 3.791 | 37.595 / 13.499 | 85.068 / 30.961 | 338.742 / 122.042 |
| Armadillo-X2, A53 | premul100 | 0.697 / 0.248 | 11.115 / 4.022 | 39.609 / 14.453 | 89.568 / 32.768 | 356.339 / 129.041 |
| Armadillo-X2, A53 | premul25 | 0.594 / 0.168 | 9.486 / 2.663 | 33.575 / 9.527 | 76.068 / 22.055 | 303.356 / 86.617 |
| NanoPC-T6, A76 | opaque | 0.335 / 0.060 | 5.355 / 0.949 | 18.827 / 3.285 | 42.618 / 7.742 | 178.275 / 29.959 |
| NanoPC-T6, A76 | premul100 | 0.351 / 0.063 | 6.208 / 1.066 | 19.775 / 3.522 | 44.960 / 8.061 | 192.322 / 31.988 |
| NanoPC-T6, A76 | premul25 | 0.158 / 0.036 | 2.531 / 0.567 | 9.908 / 1.978 | 20.172 / 4.753 | 81.685 / 18.076 |
| NanoPC-T6, A55 | opaque | 0.561 / 0.205 | 8.968 / 3.208 | 31.243 / 11.066 | 70.439 / 25.156 | 280.687 / 99.217 |
| NanoPC-T6, A55 | premul100 | 0.593 / 0.215 | 9.476 / 3.350 | 32.988 / 11.541 | 74.438 / 26.375 | 296.660 / 104.369 |
| NanoPC-T6, A55 | premul25 | 0.502 / 0.142 | 8.015 / 2.187 | 27.929 / 7.464 | 63.045 / 17.152 | 251.829 / 69.071 |

The fit-bounds pages add 16:9 sizes between these. Largest tested size whose
median total fits 16.667 ms / smallest that does not, with the medians in ms
(design §9.4; observed 2026-12-30, fits inferred). The governor was
`performance` except where a row names another. The Pi 4 and AM62P rows time
1920x1080 buffers that are not displayed (the AM62P with a display demo
running); their fits are the same against the periods of the modes they show,
16.648 and 16.994 ms (inferred):

| board / core | kind | mapped overlay: fits / does not | heap overlay: fits / does not | page |
| --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | opaque | 640x360 (15.117) / 800x450 (23.715) | 1280x720 (10.780) / 1600x900 (16.911) | [2026-12-30](observed/precompose-bench-fit-bounds-rpi5-2026-12-30.md) |
| Raspberry Pi 5, A76 | premul100 | 640x360 (15.923) / 800x450 (24.947) | 1280x720 (11.578) / 1600x900 (17.940) | [2026-12-30](observed/precompose-bench-fit-bounds-rpi5-2026-12-30.md) |
| Raspberry Pi 5, A76 | premul25 | 960x540 (13.999) / 1280x720 (25.070) | 1600x900 (9.283) / none tested | [2026-12-30](observed/precompose-bench-fit-bounds-rpi5-2026-12-30.md) |
| OK3572-C, A53 | opaque | 384x216 (14.321) / 512x288 (25.823) | 640x360 (13.184) / 800x450 (20.474) | [2026-12-30](observed/precompose-bench-fit-bounds-ok3572-c-2026-12-30.md) |
| OK3572-C, A53 | premul100 | 384x216 (15.090) / 512x288 (27.233) | 640x360 (13.841) / 800x450 (21.537) | [2026-12-30](observed/precompose-bench-fit-bounds-ok3572-c-2026-12-30.md) |
| OK3572-C, A53 | premul25 | 384x216 (13.401) / 512x288 (24.016) | 800x450 (15.566) / 960x540 (22.311) | [2026-12-30](observed/precompose-bench-fit-bounds-ok3572-c-2026-12-30.md) |
| OK3572-C, A73 | opaque | 384x216 (12.285) / 512x288 (22.025) | 960x540 (15.553) / 1280x720 (27.599) | [2026-12-30](observed/precompose-bench-fit-bounds-ok3572-c-2026-12-30.md) |
| OK3572-C, A73 | premul100 | 384x216 (13.400) / 512x288 (24.043) | 960x540 (16.220) / 1280x720 (28.999) | [2026-12-30](observed/precompose-bench-fit-bounds-ok3572-c-2026-12-30.md) |
| OK3572-C, A73 | premul25 | 384x216 (11.604) / 512x288 (20.691) | 1280x720 (14.992) / none tested | [2026-12-30](observed/precompose-bench-fit-bounds-ok3572-c-2026-12-30.md) |
| Raspberry Pi 4, A72 (`ondemand`) | opaque | 384x216 (12.993) / 512x288 (23.324) | 960x540 (14.478) / 1280x720 (25.564) | [2026-12-30](observed/precompose-bench-fit-bounds-rpi4-2026-12-30.md) |
| Raspberry Pi 4, A72 (`ondemand`) | premul100 | 384x216 (13.838) / 512x288 (24.722) | 960x540 (16.177) / 1280x720 (28.085) | [2026-12-30](observed/precompose-bench-fit-bounds-rpi4-2026-12-30.md) |
| Raspberry Pi 4, A72 (`ondemand`) | premul25 | 640x360 (15.777) / 800x450 (24.731) | 1280x720 (15.358) / none tested | [2026-12-30](observed/precompose-bench-fit-bounds-rpi4-2026-12-30.md) |
| Verdin AM62P, A53 (`performance`) | opaque | 320x180 (14.484) / 352x198 (17.384) | 576x324 (15.223) / 640x360 (18.752) | [2026-12-30](observed/precompose-bench-fit-bounds-verdin-am62p-2026-12-30.md) |
| Verdin AM62P, A53 (`performance`) | premul100 | 320x180 (15.211) / 352x198 (18.286) | 576x324 (16.168) / 640x360 (19.819) | [2026-12-30](observed/precompose-bench-fit-bounds-verdin-am62p-2026-12-30.md) |
| Verdin AM62P, A53 (`performance`) | premul25 | 352x198 (15.841) / 384x216 (18.802) | 640x360 (13.852) / 720x405 (17.611) | [2026-12-30](observed/precompose-bench-fit-bounds-verdin-am62p-2026-12-30.md) |
| Luna SL1680, A73 (`schedutil`) | opaque | 384x216 (11.915) / 512x288 (21.474) | 960x540 (15.873) / 1280x720 (27.725) | [2026-12-30](observed/precompose-bench-fit-bounds-sl1680-2026-12-30.md) |
| Luna SL1680, A73 (`schedutil`) | premul100 | 384x216 (13.014) / 512x288 (23.367) | 800x450 (11.929) / 960x540 (16.764) | [2026-12-30](observed/precompose-bench-fit-bounds-sl1680-2026-12-30.md) |
| Luna SL1680, A73 (`schedutil`) | premul25 | 384x216 (11.345) / 512x288 (20.372) | 1280x720 (14.913) / none tested | [2026-12-30](observed/precompose-bench-fit-bounds-sl1680-2026-12-30.md) |
| Armadillo-X2, A53 (unpinned) | opaque | 384x216 (13.196) / 512x288 (24.006) | 640x360 (13.716) / 800x450 (21.282) | [2026-12-30](observed/precompose-bench-fit-bounds-armadillo-x2-2026-12-30.md) |
| Armadillo-X2, A53 (unpinned) | premul100 | 384x216 (13.994) / 512x288 (25.325) | 640x360 (14.647) / 800x450 (22.581) | [2026-12-30](observed/precompose-bench-fit-bounds-armadillo-x2-2026-12-30.md) |
| Armadillo-X2, A53 (unpinned) | premul25 | 384x216 (11.887) / 512x288 (21.420) | 800x450 (15.135) / 960x540 (21.828) | [2026-12-30](observed/precompose-bench-fit-bounds-armadillo-x2-2026-12-30.md) |
| NanoPC-T6, A76 | opaque | none tested / 640x360 (18.909) | 1280x720 (13.550) / 1600x900 (21.407) | [2026-12-30](observed/precompose-bench-fit-bounds-nanopc-t6-2026-12-30.md) |
| NanoPC-T6, A76 | premul100 | none tested / 640x360 (19.784) | 1280x720 (14.370) / 1600x900 (22.623) | [2026-12-30](observed/precompose-bench-fit-bounds-nanopc-t6-2026-12-30.md) |
| NanoPC-T6, A76 | premul25 | 800x450 (13.937) / 960x540 (20.127) | 1600x900 (12.948) / none tested | [2026-12-30](observed/precompose-bench-fit-bounds-nanopc-t6-2026-12-30.md) |
| NanoPC-T6, A55 | opaque | 384x216 (11.232) / 512x288 (19.915) | 640x360 (10.986) / 800x450 (17.362) | [2026-12-30](observed/precompose-bench-fit-bounds-nanopc-t6-2026-12-30.md) |
| NanoPC-T6, A55 | premul100 | 384x216 (11.890) / 512x288 (21.072) | 640x360 (11.485) / 800x450 (18.332) | [2026-12-30](observed/precompose-bench-fit-bounds-nanopc-t6-2026-12-30.md) |
| NanoPC-T6, A55 | premul25 | 384x216 (10.086) / 512x288 (17.893) | 800x450 (11.992) / 960x540 (16.996) | [2026-12-30](observed/precompose-bench-fit-bounds-nanopc-t6-2026-12-30.md) |

On the NanoPC-T6 A76 the mapped 640x360 `opaque` and `premul100` misses are
smaller than the run-to-run range, so the page counts them as deciding nothing
(inferred).

On the Pi 4, AM62P and SL1680 (observed 2026-12-30, fits inferred):

- **Only the sizes of each page were run:** 384x216 to 1280x720 on the
  [Pi 4](observed/precompose-bench-fit-bounds-rpi4-2026-12-30.md) and
  [SL1680](observed/precompose-bench-fit-bounds-sl1680-2026-12-30.md), 288x162
  to 720x405 on the
  [AM62P](observed/precompose-bench-fit-bounds-verdin-am62p-2026-12-30.md). The
  limit between two tested sizes is **not measured**.
- **No upper bound** for `premul25` with a heap overlay on the Pi 4 and SL1680:
  the largest size tested, 1280x720, still fits.
- **By median but not by largest iteration:** `opaque` heap on the SL1680 fits
  at 960x540 by median (15.873 ms) but its largest iteration is 17.234 ms; by
  largest iteration it fits up to 800x450.
- **The other cells that fall by largest iteration.** Pi 4: mapped `opaque` to
  none tested and `premul25` to 512x288; heap `premul100` to 640x360 and
  `premul25` to 960x540. AM62P: mapped `opaque` and `premul100` to 288x162 and
  `premul25` to 320x180; heap `opaque` and `premul100` to 512x288. These are the
  largest of 500 iterations, not a worst-case bound.
- **`premul100` heap at 960x540** fits on the Pi 4 by 0.490 ms and misses on the
  SL1680 by 0.097 ms, both at the median.
- The `opaque` cells are totals with the refresh. By `b + c` (§4.1) `opaque`
  also fits at 352x198 mapped (14.406 ms) and at 640x360 and 720x405 heap (8.957
  and 11.317 ms) on the AM62P; on the Pi 4 and SL1680 no further tested size
  fits.

### 11.3 `F_max`

Largest `ns_max` of the total over all runs, mapped / heap, observed 2026-12-30.

| board / core | kind | 64x64 | 256x256 | 1920x120 | 960x540 | 1920x1080 |
| --- | --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | opaque | 0.325 / 0.067 | 4.834 / 0.919 | 15.613 / 2.772 | 39.012 / 6.616 | 140.477 / 24.646 |
| Raspberry Pi 5, A76 | premul100 | 0.319 / 0.072 | 4.975 / 0.864 | 16.422 / 2.973 | 37.069 / 7.000 | 149.976 / 26.546 |
| Raspberry Pi 5, A76 | premul25 | 0.212 / 0.041 | 2.258 / 0.456 | 6.651 / 1.506 | 15.159 / 4.008 | 58.556 / 13.764 |
| OK3572-C, A53 | opaque | 0.776 / 0.297 | 11.954 / 4.164 | 41.607 / 13.092 | 91.470 / 29.940 | 361.883 / 116.525 |
| OK3572-C, A53 | premul100 | 0.821 / 0.330 | 12.706 / 4.354 | 44.513 / 14.358 | 96.413 / 31.545 | 380.848 / 123.621 |
| OK3572-C, A53 | premul25 | 0.748 / 0.273 | 11.400 / 3.162 | 37.935 / 10.143 | 85.248 / 22.949 | 338.697 / 91.845 |
| OK3572-C, A73 | opaque | 0.706 / 0.177 | 9.987 / 2.036 | 34.990 / 6.748 | 78.206 / 15.302 | 309.998 / 61.534 |
| OK3572-C, A73 | premul100 | 0.722 / 0.200 | 10.825 / 2.198 | 37.671 / 7.276 | 84.141 / 16.418 | 337.034 / 66.607 |
| OK3572-C, A73 | premul25 | 0.646 / 0.094 | 9.654 / 1.196 | 32.779 / 3.829 | 73.446 / 9.029 | 292.227 / 36.325 |
| Raspberry Pi 4, A72 | opaque | 0.753 / 0.153 | 11.576 / 2.185 | 41.388 / 8.604 | 89.366 / 17.057 | 337.437 / 61.299 |
| Raspberry Pi 4, A72 | premul100 | 1.154 / 0.190 | 11.600 / 2.426 | 42.994 / 8.056 | 90.155 / 19.195 | 357.442 / 64.520 |
| Raspberry Pi 4, A72 | premul25 | 0.344 / 0.093 | 4.945 / 1.170 | 17.253 / 4.509 | 39.859 / 11.804 | 156.930 / 37.663 |
| Verdin AM62P, A53 | opaque | 1.655 / 0.802 | 18.278 / 6.924 | 60.503 / 20.892 | 154.413 / 45.166 | 535.383 / 167.889 |
| Verdin AM62P, A53 | premul100 | 1.787 / 0.814 | 19.244 / 7.602 | 64.803 / 22.178 | 145.721 / 48.606 | 565.453 / 180.571 |
| Verdin AM62P, A53 | premul25 | 1.592 / 0.713 | 18.111 / 4.904 | 55.583 / 15.427 | 120.241 / 33.691 | 490.275 / 138.615 |
| Luna SL1680, A73 | opaque | 1.101 / 0.161 | 10.363 / 2.204 | 36.088 / 7.445 | 76.754 / 16.631 | 307.235 / 64.688 |
| Luna SL1680, A73 | premul100 | 0.771 / 0.179 | 11.219 / 2.421 | 37.419 / 7.795 | 85.389 / 17.738 | 331.190 / 67.777 |
| Luna SL1680, A73 | premul25 | 0.753 / 0.125 | 9.876 / 1.302 | 32.663 / 4.017 | 73.135 / 9.453 | 288.392 / 35.510 |
| Armadillo-X2, A53 | opaque | 0.755 / 0.321 | 12.016 / 4.637 | 38.372 / 14.082 | 86.103 / 32.020 | 342.673 / 126.522 |
| Armadillo-X2, A53 | premul100 | 0.986 / 0.318 | 12.110 / 4.688 | 41.143 / 14.849 | 90.976 / 33.967 | 360.329 / 131.384 |
| Armadillo-X2, A53 | premul25 | 0.710 / 0.230 | 10.268 / 3.087 | 34.284 / 10.045 | 77.695 / 23.528 | 307.103 / 91.065 |
| NanoPC-T6, A76 | opaque | 0.444 / 0.079 | 6.565 / 1.137 | 23.047 / 3.862 | 52.624 / 9.070 | 211.266 / 34.355 |
| NanoPC-T6, A76 | premul100 | 0.464 / 0.086 | 6.924 / 1.249 | 24.275 / 4.108 | 55.012 / 10.946 | 222.465 / 37.146 |
| NanoPC-T6, A76 | premul25 | 0.219 / 0.068 | 3.236 / 0.754 | 11.183 / 2.571 | 25.278 / 5.975 | 100.088 / 22.843 |
| NanoPC-T6, A55 | opaque | 0.705 / 0.279 | 9.192 / 3.404 | 31.498 / 11.356 | 80.110 / 34.769 | 290.099 / 108.800 |
| NanoPC-T6, A55 | premul100 | 0.766 / 0.320 | 9.696 / 3.592 | 40.994 / 11.762 | 75.041 / 26.894 | 306.252 / 113.876 |
| NanoPC-T6, A55 | premul25 | 0.638 / 0.230 | 8.222 / 2.357 | 28.202 / 7.637 | 72.607 / 17.544 | 261.244 / 69.618 |

### 11.4 `spread`

Spread of the total over runs, percent, mapped / heap (inferred from observed
medians of 2026-12-30).

| board / core | kind | 64x64 | 256x256 | 1920x120 | 960x540 | 1920x1080 |
| --- | --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | opaque | 0.04 / 0.24 | 0.06 / 0.17 | 0.03 / 0.48 | 0.13 / 0.26 | 0.04 / 0.20 |
| Raspberry Pi 5, A76 | premul100 | 0.05 / 0.23 | 0.05 / 0.21 | 0.04 / 1.07 | 0.07 / 0.20 | 0.02 / 0.14 |
| Raspberry Pi 5, A76 | premul25 | 0.09 / 0.22 | 0.08 / 0.22 | 0.10 / 0.35 | 0.23 / 0.39 | 0.06 / 0.16 |
| OK3572-C, A53 | opaque | 0.09 / 0.58 | 0.78 / 0.96 | 0.09 / 0.44 | 0.32 / 0.72 | 0.20 / 2.39 |
| OK3572-C, A53 | premul100 | 0.53 / 0.05 | 0.57 / 0.46 | 0.10 / 1.71 | 0.14 / 0.35 | 0.13 / 2.42 |
| OK3572-C, A53 | premul25 | 0.15 / 0.29 | 0.26 / 1.25 | 0.06 / 1.80 | 0.17 / 1.00 | 0.45 / 5.32 |
| OK3572-C, A73 | opaque | 0.26 / 0.27 | 0.11 / 0.38 | 0.43 / 2.36 | 0.21 / 0.80 | 0.22 / 5.65 |
| OK3572-C, A73 | premul100 | 0.19 / 0.29 | 0.15 / 0.31 | 0.46 / 1.78 | 0.08 / 0.92 | 0.18 / 5.49 |
| OK3572-C, A73 | premul25 | 0.37 / 0.41 | 0.11 / 0.87 | 0.26 / 6.87 | 0.13 / 1.88 | 0.09 / 12.44 |
| Raspberry Pi 4, A72 | opaque | 3.90 / 5.69 | 3.19 / 1.68 | 3.62 / 1.81 | 0.14 / 0.25 | 0.09 / 0.48 |
| Raspberry Pi 4, A72 | premul100 | 3.91 / 4.66 | 3.26 / 2.74 | 0.27 / 0.55 | 0.06 / 0.33 | 0.04 / 0.36 |
| Raspberry Pi 4, A72 | premul25 | 3.39 / 9.57 | 3.20 / 2.77 | 0.67 / 0.75 | 0.10 / 0.51 | 0.21 / 0.18 |
| Verdin AM62P, A53 | opaque | 2.21 / 1.26 | 0.80 / 0.89 | 0.80 / 1.07 | 0.65 / 1.40 | 0.28 / 0.81 |
| Verdin AM62P, A53 | premul100 | 2.22 / 1.35 | 0.60 / 2.62 | 0.73 / 0.85 | 0.46 / 0.82 | 0.26 / 0.82 |
| Verdin AM62P, A53 | premul25 | 2.58 / 0.82 | 0.61 / 1.60 | 0.39 / 1.40 | 0.52 / 2.30 | 0.31 / 1.47 |
| Luna SL1680, A73 | opaque | 0.08 / 0.09 | 0.15 / 0.24 | 0.10 / 0.69 | 0.08 / 0.85 | 0.09 / 1.56 |
| Luna SL1680, A73 | premul100 | 0.08 / 0.18 | 0.09 / 0.58 | 0.06 / 1.19 | 0.21 / 0.80 | 0.06 / 1.47 |
| Luna SL1680, A73 | premul25 | 0.11 / 0.18 | 0.15 / 0.88 | 0.23 / 1.06 | 0.10 / 0.82 | 0.05 / 1.41 |
| Armadillo-X2, A53 | opaque | 0.09 / 0.21 | 0.54 / 0.75 | 0.36 / 0.42 | 0.87 / 2.16 | 0.82 / 1.67 |
| Armadillo-X2, A53 | premul100 | 0.05 / 0.15 | 0.33 / 0.91 | 0.31 / 0.51 | 0.89 / 2.25 | 0.95 / 1.81 |
| Armadillo-X2, A53 | premul25 | 0.06 / 0.22 | 0.42 / 1.37 | 0.49 / 1.74 | 1.04 / 3.46 | 0.75 / 2.82 |
| NanoPC-T6, A76 | opaque | 27.81 / 29.95 | 48.37 / 16.78 | 1.50 / 0.67 | 3.64 / 3.83 | 4.27 / 10.56 |
| NanoPC-T6, A76 | premul100 | 48.01 / 29.03 | 42.37 / 13.35 | 1.20 / 15.00 | 0.93 / 12.49 | 3.38 / 0.75 |
| NanoPC-T6, A76 | premul25 | 58.17 / 50.60 | 24.05 / 0.41 | 21.52 / 24.40 | 0.40 / 21.37 | 5.55 / 1.18 |
| NanoPC-T6, A55 | opaque | 0.26 / 0.29 | 0.28 / 0.27 | 0.09 / 0.25 | 0.18 / 0.16 | 0.04 / 0.11 |
| NanoPC-T6, A55 | premul100 | 0.29 / 0.27 | 0.14 / 0.15 | 0.15 / 0.12 | 0.14 / 0.40 | 0.04 / 0.11 |
| NanoPC-T6, A55 | premul25 | 0.35 / 0.21 | 0.23 / 0.35 | 0.27 / 0.37 | 0.07 / 0.34 | 0.03 / 0.16 |

### 11.5 `r`, `b`, `c`

Refresh / blend / copy medians of the one-frame path, observed 2026-12-30. For
`opaque`, `b + c` is in 11.9 from the map-direct session; from this session, add
the last two values here (inferred).

| board / core | kind | source | 64x64 | 256x256 | 1920x120 | 960x540 | 1920x1080 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | opaque | mapped | 0.016 / 0.258 / 0.003 | 0.167 / 4.113 / 0.034 | 0.553 / 14.436 / 0.075 | 1.263 / 32.681 / 0.433 | 5.118 / 131.233 / 1.378 |
| Raspberry Pi 5, A76 | opaque | heap | 0.016 / 0.035 / 0.004 | 0.168 / 0.551 / 0.034 | 0.553 / 1.922 / 0.073 | 1.275 / 4.361 / 0.393 | 5.119 / 17.309 / 1.330 |
| Raspberry Pi 5, A76 | premul100 | mapped | 0.016 / 0.272 / 0.003 | 0.167 / 4.346 / 0.034 | 0.553 / 15.273 / 0.074 | 1.271 / 34.537 / 0.433 | 5.104 / 138.941 / 1.391 |
| Raspberry Pi 5, A76 | premul100 | heap | 0.016 / 0.038 / 0.003 | 0.168 / 0.589 / 0.034 | 0.554 / 2.056 / 0.072 | 1.277 / 4.703 / 0.443 | 5.118 / 18.820 / 1.344 |
| Raspberry Pi 5, A76 | premul25 | mapped | 0.016 / 0.098 / 0.004 | 0.167 / 1.566 / 0.036 | 0.557 / 5.478 / 0.081 | 1.261 / 12.353 / 0.383 | 5.105 / 49.470 / 1.310 |
| Raspberry Pi 5, A76 | premul25 | heap | 0.016 / 0.013 / 0.004 | 0.168 / 0.205 / 0.035 | 0.556 / 0.708 / 0.080 | 1.276 / 1.636 / 0.397 | 5.100 / 6.519 / 1.311 |
| OK3572-C, A53 | opaque | mapped | 0.132 / 0.572 / 0.004 | 2.019 / 9.176 / 0.094 | 7.177 / 32.363 / 0.406 | 16.256 / 73.223 / 1.254 | 65.458 / 291.232 / 3.726 |
| OK3572-C, A53 | opaque | heap | 0.132 / 0.086 / 0.004 | 2.034 / 1.459 / 0.109 | 7.221 / 5.077 / 0.406 | 16.323 / 11.823 / 1.224 | 63.684 / 45.904 / 3.567 |
| OK3572-C, A53 | premul100 | mapped | 0.132 / 0.613 / 0.004 | 2.024 / 9.795 / 0.111 | 7.151 / 34.513 / 0.424 | 16.252 / 78.004 / 1.244 | 65.084 / 310.574 / 3.870 |
| OK3572-C, A53 | premul100 | heap | 0.132 / 0.095 / 0.005 | 2.040 / 1.633 / 0.150 | 7.152 / 5.789 / 0.414 | 16.301 / 13.424 / 1.200 | 63.673 / 52.110 / 4.285 |
| OK3572-C, A53 | premul25 | mapped | 0.132 / 0.530 / 0.004 | 2.025 / 8.467 / 0.107 | 7.146 / 29.781 / 0.379 | 16.279 / 67.130 / 1.201 | 64.902 / 268.170 / 3.788 |
| OK3572-C, A53 | premul25 | heap | 0.132 / 0.036 / 0.004 | 2.043 / 0.569 / 0.142 | 7.122 / 2.097 / 0.361 | 16.420 / 4.816 / 1.184 | 66.244 / 18.797 / 3.412 |
| OK3572-C, A73 | opaque | mapped | 0.037 / 0.568 / 0.004 | 0.523 / 9.088 / 0.077 | 1.861 / 32.051 / 0.246 | 4.361 / 72.468 / 0.707 | 18.036 / 288.692 / 1.706 |
| OK3572-C, A73 | opaque | heap | 0.037 / 0.079 / 0.005 | 0.528 / 1.260 / 0.114 | 1.872 / 4.372 / 0.210 | 4.296 / 9.938 / 0.700 | 16.683 / 39.339 / 1.717 |
| OK3572-C, A73 | premul100 | mapped | 0.037 / 0.619 / 0.004 | 0.524 / 9.890 / 0.088 | 1.926 / 34.954 / 0.247 | 4.332 / 78.522 / 0.717 | 18.104 / 314.276 / 1.725 |
| OK3572-C, A73 | premul100 | heap | 0.037 / 0.088 / 0.004 | 0.528 / 1.431 / 0.122 | 1.896 / 4.905 / 0.210 | 4.156 / 11.112 / 0.680 | 16.886 / 43.728 / 1.654 |
| OK3572-C, A73 | premul25 | mapped | 0.037 / 0.535 / 0.004 | 0.523 / 8.534 / 0.088 | 1.924 / 30.049 / 0.221 | 4.376 / 67.549 / 0.697 | 17.994 / 270.335 / 1.750 |
| OK3572-C, A73 | premul25 | heap | 0.037 / 0.029 / 0.005 | 0.525 / 0.439 / 0.136 | 1.909 / 1.537 / 0.192 | 4.425 / 3.520 / 0.686 | 16.787 / 13.711 / 1.677 |
| Raspberry Pi 4, A72 | opaque | mapped | 0.034 / 0.607 / 0.005 | 0.498 / 9.713 / 0.089 | 1.632 / 34.234 / 0.519 | 3.929 / 77.249 / 1.319 | 16.127 / 308.560 / 3.634 |
| Raspberry Pi 4, A72 | opaque | heap | 0.035 / 0.074 / 0.005 | 0.499 / 1.179 / 0.090 | 1.629 / 4.092 / 0.530 | 3.939 / 9.264 / 1.177 | 16.123 / 36.829 / 3.451 |
| Raspberry Pi 4, A72 | premul100 | mapped | 0.035 / 0.647 / 0.005 | 0.506 / 10.347 / 0.089 | 1.630 / 36.529 / 0.525 | 4.021 / 82.331 / 1.316 | 15.995 / 328.961 / 3.643 |
| Raspberry Pi 4, A72 | premul100 | heap | 0.034 / 0.083 / 0.005 | 0.498 / 1.322 / 0.092 | 1.632 / 4.943 / 0.532 | 4.029 / 10.986 / 1.188 | 16.012 / 42.386 / 3.455 |
| Raspberry Pi 4, A72 | premul25 | mapped | 0.030 / 0.237 / 0.005 | 0.506 / 3.782 / 0.089 | 1.632 / 13.335 / 0.465 | 4.033 / 30.077 / 1.262 | 16.122 / 120.102 / 3.649 |
| Raspberry Pi 4, A72 | premul25 | heap | 0.034 / 0.027 / 0.005 | 0.498 / 0.423 / 0.095 | 1.640 / 1.702 / 0.401 | 4.014 / 3.614 / 1.136 | 16.146 / 13.737 / 3.443 |
| Verdin AM62P, A53 | opaque | mapped | 0.173 / 0.787 / 0.007 | 2.798 / 13.233 / 0.329 | 9.554 / 45.716 / 0.587 | 22.078 / 103.142 / 1.869 | 87.308 / 412.434 / 5.297 |
| Verdin AM62P, A53 | opaque | heap | 0.172 / 0.132 / 0.006 | 2.773 / 2.384 / 0.310 | 9.493 / 7.823 / 0.598 | 22.060 / 18.024 / 1.826 | 86.788 / 70.694 / 5.323 |
| Verdin AM62P, A53 | premul100 | mapped | 0.173 / 0.836 / 0.008 | 2.771 / 14.143 / 0.316 | 9.596 / 48.618 / 0.583 | 22.047 / 109.920 / 1.736 | 87.261 / 439.461 / 5.724 |
| Verdin AM62P, A53 | premul100 | heap | 0.173 / 0.146 / 0.006 | 2.787 / 2.644 / 0.318 | 9.519 / 8.863 / 0.597 | 22.096 / 20.427 / 1.707 | 86.923 / 79.813 / 5.351 |
| Verdin AM62P, A53 | premul25 | mapped | 0.173 / 0.705 / 0.008 | 2.757 / 11.732 / 0.306 | 9.563 / 40.962 / 0.580 | 22.010 / 92.168 / 1.707 | 87.228 / 368.716 / 5.302 |
| Verdin AM62P, A53 | premul25 | heap | 0.172 / 0.055 / 0.006 | 2.745 / 0.949 / 0.283 | 9.550 / 3.235 / 0.583 | 21.976 / 7.364 / 1.696 | 86.914 / 28.970 / 5.237 |
| Luna SL1680, A73 | opaque | mapped | 0.032 / 0.558 / 0.004 | 0.453 / 8.914 / 0.057 | 1.638 / 31.478 / 0.232 | 3.716 / 70.916 / 0.938 | 17.440 / 283.562 / 1.787 |
| Luna SL1680, A73 | opaque | heap | 0.032 / 0.089 / 0.005 | 0.453 / 1.389 / 0.054 | 1.639 / 4.891 / 0.210 | 3.713 / 11.075 / 0.916 | 17.436 / 43.933 / 1.699 |
| Luna SL1680, A73 | premul100 | mapped | 0.032 / 0.611 / 0.004 | 0.453 / 9.765 / 0.058 | 1.631 / 34.319 / 0.228 | 3.841 / 77.347 / 0.972 | 17.526 / 309.192 / 1.780 |
| Luna SL1680, A73 | premul100 | heap | 0.032 / 0.098 / 0.005 | 0.452 / 1.525 / 0.055 | 1.648 / 5.406 / 0.209 | 3.842 / 12.142 / 0.935 | 17.894 / 46.751 / 1.721 |
| Luna SL1680, A73 | premul25 | mapped | 0.032 / 0.529 / 0.004 | 0.453 / 8.443 / 0.065 | 1.634 / 29.743 / 0.222 | 3.834 / 66.877 / 0.899 | 17.352 / 267.577 / 1.774 |
| Luna SL1680, A73 | premul25 | heap | 0.032 / 0.032 / 0.004 | 0.454 / 0.474 / 0.058 | 1.629 / 1.756 / 0.183 | 3.826 / 3.942 / 0.856 | 17.411 / 14.916 / 1.710 |
| Armadillo-X2, A53 | opaque | mapped | 0.116 / 0.538 / 0.004 | 1.770 / 8.657 / 0.104 | 6.333 / 30.670 / 0.579 | 14.683 / 69.044 / 1.296 | 59.018 / 276.124 / 3.502 |
| Armadillo-X2, A53 | opaque | heap | 0.116 / 0.115 / 0.005 | 1.771 / 1.919 / 0.097 | 6.373 / 6.624 / 0.500 | 14.674 / 15.024 / 1.228 | 58.926 / 59.569 / 3.400 |
| Armadillo-X2, A53 | premul100 | mapped | 0.116 / 0.577 / 0.004 | 1.770 / 9.230 / 0.108 | 6.344 / 32.690 / 0.587 | 14.636 / 73.615 / 1.237 | 58.723 / 294.067 / 3.506 |
| Armadillo-X2, A53 | premul100 | heap | 0.116 / 0.127 / 0.005 | 1.769 / 2.113 / 0.125 | 6.355 / 7.576 / 0.500 | 14.654 / 16.937 / 1.151 | 59.015 / 66.392 / 3.453 |
| Armadillo-X2, A53 | premul25 | mapped | 0.115 / 0.474 / 0.004 | 1.769 / 7.596 / 0.109 | 6.350 / 26.752 / 0.441 | 14.629 / 60.198 / 1.181 | 58.654 / 240.705 / 3.884 |
| Armadillo-X2, A53 | premul25 | heap | 0.116 / 0.047 / 0.005 | 1.781 / 0.751 / 0.128 | 6.360 / 2.805 / 0.339 | 14.620 / 6.273 / 1.127 | 58.842 / 24.241 / 3.465 |
| NanoPC-T6, A76 | opaque | mapped | 0.019 / 0.313 / 0.003 | 0.285 / 5.012 / 0.057 | 0.979 / 17.641 / 0.203 | 2.287 / 39.759 / 0.612 | 8.727 / 166.535 / 2.158 |
| NanoPC-T6, A76 | opaque | heap | 0.019 / 0.038 / 0.003 | 0.284 / 0.607 / 0.057 | 0.976 / 2.112 / 0.195 | 2.290 / 4.848 / 0.573 | 8.780 / 19.024 / 2.104 |
| NanoPC-T6, A76 | premul100 | mapped | 0.019 / 0.329 / 0.003 | 0.334 / 5.804 / 0.070 | 0.975 / 18.601 / 0.203 | 2.268 / 42.040 / 0.622 | 8.809 / 179.810 / 2.130 |
| NanoPC-T6, A76 | premul100 | heap | 0.019 / 0.041 / 0.003 | 0.333 / 0.660 / 0.071 | 0.999 / 2.322 / 0.210 | 2.235 / 5.237 / 0.587 | 8.838 / 21.065 / 2.094 |
| NanoPC-T6, A76 | premul25 | mapped | 0.019 / 0.136 / 0.003 | 0.284 / 2.188 / 0.057 | 1.160 / 8.494 / 0.248 | 2.255 / 17.335 / 0.600 | 8.849 / 69.822 / 2.098 |
| NanoPC-T6, A76 | premul25 | heap | 0.019 / 0.015 / 0.003 | 0.283 / 0.226 / 0.058 | 0.985 / 0.789 / 0.204 | 2.301 / 1.812 / 0.621 | 8.783 / 7.202 / 2.049 |
| NanoPC-T6, A55 | opaque | mapped | 0.100 / 0.458 / 0.003 | 1.520 / 7.376 / 0.065 | 5.286 / 25.823 / 0.125 | 11.589 / 58.229 / 0.601 | 46.608 / 232.800 / 1.272 |
| NanoPC-T6, A55 | opaque | heap | 0.100 / 0.101 / 0.004 | 1.520 / 1.617 / 0.064 | 5.286 / 5.641 / 0.126 | 11.483 / 12.953 / 0.707 | 46.758 / 51.108 / 1.318 |
| NanoPC-T6, A55 | premul100 | mapped | 0.100 / 0.491 / 0.003 | 1.521 / 7.888 / 0.064 | 5.285 / 27.570 / 0.127 | 11.615 / 62.192 / 0.656 | 47.110 / 248.267 / 1.259 |
| NanoPC-T6, A55 | premul100 | heap | 0.100 / 0.111 / 0.004 | 1.520 / 1.763 / 0.064 | 5.282 / 6.124 / 0.127 | 11.543 / 14.091 / 0.724 | 47.498 / 55.540 / 1.330 |
| NanoPC-T6, A55 | premul25 | mapped | 0.100 / 0.399 / 0.003 | 1.524 / 6.408 / 0.063 | 5.276 / 22.518 / 0.127 | 11.671 / 50.736 / 0.592 | 48.232 / 202.334 / 1.271 |
| NanoPC-T6, A55 | premul25 | heap | 0.100 / 0.038 / 0.004 | 1.522 / 0.597 / 0.062 | 5.261 / 2.077 / 0.125 | 11.651 / 4.748 / 0.740 | 48.850 / 18.909 / 1.309 |

### 11.6 `sum`, and the total's difference from it

`sum` in ms, then (total - sum) / sum in percent, mapped / heap. All inferred
from observed medians of 2026-12-30.

| board / core | kind | 64x64 | 256x256 | 1920x120 | 960x540 | 1920x1080 |
| --- | --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | opaque | 0.276 (+0.13) / 0.053 (+2.47) | 4.314 (+0.01) / 0.751 (+0.10) | 15.071 (-0.05) / 2.553 (-0.23) | 34.365 (+0.03) / 6.055 (-0.38) | 137.648 (+0.06) / 23.771 (-0.07) |
| Raspberry Pi 5, A76 | premul100 | 0.291 (+0.06) / 0.056 (+2.30) | 4.549 (-0.03) / 0.789 (+0.19) | 15.910 (-0.06) / 2.693 (-0.31) | 36.229 (+0.04) / 6.395 (+0.49) | 145.357 (+0.06) / 25.160 (+0.50) |
| Raspberry Pi 5, A76 | premul25 | 0.117 (+0.16) / 0.031 (+3.85) | 1.775 (-0.33) / 0.415 (-1.95) | 6.150 (-0.55) / 1.383 (-2.83) | 13.987 (+0.16) / 3.293 (+0.43) | 55.809 (+0.14) / 12.862 (+0.53) |
| OK3572-C, A53 | opaque | 0.707 (+0.18) / 0.223 (+0.26) | 11.278 (+0.12) / 3.557 (+1.27) | 40.064 (-0.32) / 12.768 (-0.51) | 90.803 (-0.03) / 29.312 (+0.28) | 360.878 (-0.11) / 114.660 (-0.95) |
| OK3572-C, A53 | premul100 | 0.749 (+0.09) / 0.231 (+0.52) | 11.928 (+0.11) / 3.796 (+0.57) | 42.034 (+0.14) / 13.357 (+0.13) | 95.426 (+0.10) / 30.932 (+0.14) | 379.291 (+0.11) / 121.088 (-1.00) |
| OK3572-C, A53 | premul25 | 0.665 (+0.19) / 0.172 (+0.58) | 10.597 (+0.07) / 2.729 (+1.14) | 37.279 (+0.10) / 9.594 (+0.20) | 84.675 (-0.06) / 22.323 (+0.60) | 337.601 (-0.18) / 88.939 (-0.59) |
| OK3572-C, A73 | opaque | 0.607 (+0.30) / 0.120 (+1.74) | 9.659 (+0.33) / 1.888 (+0.98) | 34.239 (-0.17) / 6.541 (-1.26) | 77.348 (+0.18) / 15.064 (-0.79) | 308.411 (-0.00) / 59.102 (-2.21) |
| OK3572-C, A73 | premul100 | 0.658 (+0.23) / 0.129 (+0.58) | 10.493 (+0.10) / 2.071 (+0.87) | 37.167 (-0.04) / 7.100 (-1.05) | 83.586 (-0.04) / 16.188 (-1.31) | 334.221 (-0.02) / 63.601 (-2.30) |
| OK3572-C, A73 | premul25 | 0.574 (+0.27) / 0.070 (+2.09) | 9.143 (+0.03) / 1.087 (+1.29) | 32.201 (+0.04) / 3.717 (-1.49) | 72.647 (-0.01) / 8.611 (+0.21) | 289.705 (+0.13) / 33.080 (-2.56) |
| Raspberry Pi 4, A72 | opaque | 0.647 (-0.04) / 0.114 (+0.24) | 10.305 (-0.04) / 1.779 (-0.48) | 36.496 (-0.24) / 6.342 (-1.20) | 82.605 (-0.12) / 14.564 (-1.19) | 328.064 (+0.10) / 56.385 (+0.04) |
| Raspberry Pi 4, A72 | premul100 | 0.683 (+0.67) / 0.118 (+3.80) | 10.906 (+0.36) / 1.922 (-0.30) | 38.757 (-0.10) / 7.002 (+1.86) | 87.587 (+0.10) / 15.802 (+2.55) | 348.823 (-0.03) / 61.996 (-0.19) |
| Raspberry Pi 4, A72 | premul25 | 0.277 (-1.64) / 0.066 (+0.98) | 4.341 (+0.85) / 0.979 (+3.69) | 15.406 (+0.35) / 3.629 (+3.78) | 35.183 (+0.57) / 8.525 (+2.92) | 139.753 (+0.08) / 33.064 (+0.84) |
| Verdin AM62P, A53 | opaque | 0.968 (+0.89) / 0.310 (+0.43) | 16.322 (+0.53) / 5.459 (+0.20) | 55.900 (-0.08) / 18.023 (+0.13) | 126.731 (+0.38) / 41.648 (+0.76) | 504.967 (+0.12) / 163.664 (-0.36) |
| Verdin AM62P, A53 | premul100 | 1.021 (-0.26) / 0.324 (+0.33) | 17.197 (+0.38) / 5.699 (+1.85) | 58.823 (+0.33) / 19.017 (+0.30) | 133.412 (+0.42) / 43.913 (+0.95) | 531.527 (+0.30) / 172.136 (-0.03) |
| Verdin AM62P, A53 | premul25 | 0.884 (+1.50) / 0.232 (+0.38) | 14.774 (+1.27) / 3.942 (+1.51) | 51.070 (+0.20) / 13.386 (+0.38) | 115.740 (+0.41) / 30.947 (+0.45) | 460.610 (+0.25) / 121.340 (+0.02) |
| Luna SL1680, A73 | opaque | 0.591 (+0.46) / 0.123 (+2.44) | 9.418 (+0.06) / 1.889 (+0.44) | 33.367 (+0.01) / 6.834 (-1.23) | 75.816 (-0.31) / 16.144 (-2.67) | 303.476 (-0.27) / 63.965 (-1.28) |
| Luna SL1680, A73 | premul100 | 0.644 (+0.47) / 0.132 (+2.09) | 10.251 (+0.24) / 2.018 (+0.86) | 36.224 (-0.08) / 7.207 (+0.95) | 82.026 (+0.16) / 16.549 (+2.26) | 329.253 (-0.25) / 66.440 (-0.09) |
| Luna SL1680, A73 | premul25 | 0.563 (+0.43) / 0.066 (+3.83) | 8.962 (-0.00) / 0.982 (+0.40) | 31.579 (+0.07) / 3.558 (+0.51) | 71.445 (+0.27) / 8.445 (+2.17) | 287.216 (-0.22) / 34.447 (-0.87) |
| Armadillo-X2, A53 | opaque | 0.657 (+0.10) / 0.235 (+0.32) | 10.519 (+0.17) / 3.755 (+0.97) | 37.700 (-0.28) / 13.682 (-1.34) | 84.964 (+0.12) / 30.967 (-0.02) | 338.458 (+0.08) / 122.297 (-0.21) |
| Armadillo-X2, A53 | premul100 | 0.696 (+0.13) / 0.247 (+0.18) | 11.084 (+0.28) / 3.978 (+1.12) | 39.675 (-0.17) / 14.406 (+0.33) | 89.389 (+0.20) / 32.599 (+0.52) | 356.514 (-0.05) / 128.567 (+0.37) |
| Armadillo-X2, A53 | premul25 | 0.594 (+0.03) / 0.168 (+0.34) | 9.456 (+0.31) / 2.617 (+1.76) | 33.612 (-0.11) / 9.583 (-0.58) | 75.907 (+0.21) / 21.879 (+0.81) | 303.531 (-0.06) / 86.418 (+0.23) |
| NanoPC-T6, A76 | opaque | 0.334 (+0.09) / 0.060 (+0.73) | 5.384 (-0.54) / 0.949 (-0.05) | 19.014 (-0.98) / 3.462 (-5.10) | 42.647 (-0.07) / 7.711 (+0.41) | 180.853 (-1.43) / 30.201 (-0.80) |
| NanoPC-T6, A76 | premul100 | 0.351 (-0.04) / 0.063 (+0.46) | 5.625 (+10.37) / 0.994 (+7.20) | 19.801 (-0.13) / 3.457 (+1.89) | 45.864 (-1.97) / 8.463 (-4.75) | 189.004 (+1.76) / 32.003 (-0.05) |
| NanoPC-T6, A76 | premul25 | 0.158 (-0.09) / 0.036 (+0.81) | 2.578 (-1.84) / 0.620 (-8.51) | 8.909 (+11.21) / 1.977 (+0.05) | 20.154 (+0.09) / 4.737 (+0.35) | 80.788 (+1.11) / 18.008 (+0.38) |
| NanoPC-T6, A55 | opaque | 0.560 (+0.13) / 0.204 (+0.43) | 8.954 (+0.15) / 3.193 (+0.50) | 31.232 (+0.03) / 11.052 (+0.13) | 70.507 (-0.10) / 25.277 (-0.48) | 280.470 (+0.08) / 98.938 (+0.28) |
| NanoPC-T6, A55 | premul100 | 0.592 (+0.15) / 0.214 (+0.27) | 9.467 (+0.09) / 3.342 (+0.24) | 32.964 (+0.07) / 11.524 (+0.15) | 74.508 (-0.09) / 26.425 (-0.19) | 296.207 (+0.15) / 103.785 (+0.56) |
| NanoPC-T6, A55 | premul25 | 0.501 (+0.23) / 0.141 (+0.21) | 7.985 (+0.37) / 2.173 (+0.66) | 27.909 (+0.07) / 7.473 (-0.12) | 63.003 (+0.07) / 17.111 (+0.24) | 252.316 (-0.19) / 68.559 (+0.75) |

### 11.7 `I`

In-place `blend+sync`, mapped overlay, observed 2026-12-30. It does not include
`M`. On the OK3572-C some of these medians vary widely from run to run (up
to about 40 % of the median at 1920x1080), and on the NanoPC-T6 A76 by up to
about 30 % (small sizes), which limits what "beats" can show there (inferred).

| board / core | kind | 64x64 | 256x256 | 1920x120 | 960x540 | 1920x1080 |
| --- | --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | opaque | 0.788 | 12.438 | 48.937 | 98.119 | 440.717 |
| Raspberry Pi 5, A76 | premul100 | 0.797 | 12.570 | 49.407 | 99.167 | 444.960 |
| Raspberry Pi 5, A76 | premul25 | 0.230 | 3.623 | 14.011 | 28.522 | 126.114 |
| OK3572-C, A53 | opaque | 1.710 | 18.928 | 61.223 | 146.451 | 565.062 |
| OK3572-C, A53 | premul100 | 2.276 | 20.124 | 75.956 | 152.062 | 668.263 |
| OK3572-C, A53 | premul25 | 1.759 | 11.912 | 37.944 | 86.577 | 363.657 |
| OK3572-C, A73 | opaque | 2.277 | 22.187 | 53.491 | 141.272 | 578.821 |
| OK3572-C, A73 | premul100 | 3.452 | 24.100 | 61.637 | 149.208 | 528.431 |
| OK3572-C, A73 | premul25 | 2.936 | 13.881 | 36.330 | 87.348 | 346.152 |
| Raspberry Pi 4, A72 | opaque | 0.851 | 13.565 | 46.482 | 107.272 | 504.247 |
| Raspberry Pi 4, A72 | premul100 | 0.887 | 14.149 | 48.564 | 111.963 | 522.579 |
| Raspberry Pi 4, A72 | premul25 | 0.299 | 4.733 | 16.342 | 37.446 | 168.367 |
| Verdin AM62P, A53 | opaque | 1.522 | 24.830 | 85.454 | 196.226 | 900.097 |
| Verdin AM62P, A53 | premul100 | 1.581 | 25.721 | 88.585 | 203.002 | 927.544 |
| Verdin AM62P, A53 | premul25 | 0.893 | 14.760 | 50.827 | 115.674 | 490.545 |
| Luna SL1680, A73 | opaque | 0.925 | 14.674 | 50.115 | 116.032 | 563.578 |
| Luna SL1680, A73 | premul100 | 0.976 | 15.502 | 52.583 | 121.962 | 591.884 |
| Luna SL1680, A73 | premul25 | 0.622 | 9.873 | 34.215 | 77.906 | 337.809 |
| Armadillo-X2, A53 | opaque | 0.969 | 15.432 | 54.145 | 121.973 | 491.035 |
| Armadillo-X2, A53 | premul100 | 1.007 | 16.009 | 56.219 | 126.597 | 509.326 |
| Armadillo-X2, A53 | premul25 | 0.582 | 9.250 | 32.483 | 73.130 | 293.187 |
| NanoPC-T6, A76 | opaque | 1.036 | 16.416 | 61.735 | 141.004 | 601.988 |
| NanoPC-T6, A76 | premul100 | 1.051 | 16.642 | 62.520 | 137.869 | 607.164 |
| NanoPC-T6, A76 | premul25 | 0.317 | 6.349 | 18.639 | 39.747 | 180.207 |
| NanoPC-T6, A55 | opaque | 0.864 | 13.805 | 48.540 | 109.028 | 435.767 |
| NanoPC-T6, A55 | premul100 | 0.899 | 14.359 | 50.410 | 113.472 | 452.946 |
| NanoPC-T6, A55 | premul25 | 0.503 | 8.040 | 28.225 | 63.468 | 254.035 |

### 11.8 `M`

`map-unmap`, one destination (1920x1080) and one overlay, observed 2026-12-30.
The kind has no material effect, as the path blends nothing (inferred).

| board / core | kind | 64x64 | 256x256 | 1920x120 | 960x540 | 1920x1080 |
| --- | --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | opaque | 0.075 | 0.079 | 0.084 | 0.096 | 0.149 |
| Raspberry Pi 5, A76 | premul100 | 0.075 | 0.079 | 0.084 | 0.096 | 0.149 |
| Raspberry Pi 5, A76 | premul25 | 0.075 | 0.079 | 0.085 | 0.096 | 0.150 |
| OK3572-C, A53 | opaque | 0.826 | 0.864 | 0.909 | 1.055 | 1.776 |
| OK3572-C, A53 | premul100 | 0.837 | 0.866 | 0.909 | 1.054 | 1.783 |
| OK3572-C, A53 | premul25 | 0.823 | 0.852 | 0.912 | 1.051 | 1.791 |
| OK3572-C, A73 | opaque | 0.493 | 0.518 | 0.548 | 0.637 | 1.031 |
| OK3572-C, A73 | premul100 | 0.494 | 0.513 | 0.551 | 0.643 | 1.042 |
| OK3572-C, A73 | premul25 | 0.492 | 0.513 | 0.551 | 0.639 | 1.046 |
| Raspberry Pi 4, A72 | opaque | 0.090 | 0.097 | 0.105 | 0.123 | 0.167 |
| Raspberry Pi 4, A72 | premul100 | 0.093 | 0.096 | 0.104 | 0.123 | 0.167 |
| Raspberry Pi 4, A72 | premul25 | 0.091 | 0.097 | 0.104 | 0.123 | 0.166 |
| Verdin AM62P, A53 | opaque | 0.174 | 0.219 | 0.225 | 0.306 | 0.402 |
| Verdin AM62P, A53 | premul100 | 0.169 | 0.223 | 0.230 | 0.311 | 0.404 |
| Verdin AM62P, A53 | premul25 | 0.175 | 0.216 | 0.223 | 0.307 | 0.403 |
| Luna SL1680, A73 | opaque | 0.076 | 0.079 | 0.086 | 0.095 | 0.127 |
| Luna SL1680, A73 | premul100 | 0.077 | 0.079 | 0.086 | 0.095 | 0.127 |
| Luna SL1680, A73 | premul25 | 0.077 | 0.079 | 0.086 | 0.095 | 0.127 |
| Armadillo-X2, A53 | opaque | 0.152 | 0.159 | 0.173 | 0.202 | 0.278 |
| Armadillo-X2, A53 | premul100 | 0.153 | 0.159 | 0.173 | 0.201 | 0.278 |
| Armadillo-X2, A53 | premul25 | 0.153 | 0.159 | 0.172 | 0.201 | 0.278 |
| NanoPC-T6, A76 | opaque | 0.452 | 0.474 | 0.517 | 0.644 | 1.000 |
| NanoPC-T6, A76 | premul100 | 0.450 | 0.469 | 0.513 | 0.590 | 1.000 |
| NanoPC-T6, A76 | premul25 | 0.447 | 0.476 | 0.511 | 0.595 | 0.977 |
| NanoPC-T6, A55 | opaque | 1.969 | 2.036 | 2.186 | 2.473 | 3.925 |
| NanoPC-T6, A55 | premul100 | 1.971 | 2.032 | 2.185 | 2.473 | 3.924 |
| NanoPC-T6, A55 | premul25 | 1.968 | 2.031 | 2.187 | 2.473 | 3.924 |

### 11.9 `K`, and what it is set against

`K`: `direct` (mapped overlay) and `direct-heapsrc` (heap overlay), `opaque`,
median with the spread over runs in percent in brackets (observed 2026-12-30,
spreads inferred). The large spreads on the Pi 4 (64x64 heap, 256x256 mapped) come
from one run of five. The NanoPC-T6 A76 spreads of 19 to 94 % have no measured
cause (pages of 11.1).

| board / core | source | 64x64 | 256x256 | 1920x120 | 960x540 | 1920x1080 |
| --- | --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | mapped | 0.013 (1.0) | 0.191 (0.1) | 0.732 (0.0) | 1.476 (0.1) | 6.591 (0.0) |
| Raspberry Pi 5, A76 | heap | 0.004 (4.2) | 0.035 (0.6) | 0.093 (24.7) | 0.303 (1.2) | 1.287 (1.1) |
| OK3572-C, A53 | mapped | 0.068 (2.3) | 1.061 (0.5) | 3.547 (20.6) | 8.367 (1.1) | 32.618 (23.6) |
| OK3572-C, A53 | heap | 0.004 (0.0) | 0.049 (0.3) | 0.353 (12.5) | 0.958 (4.0) | 3.856 (2.1) |
| OK3572-C, A73 | mapped | 0.080 (1.7) | 1.274 (0.8) | 4.498 (6.2) | 10.066 (0.8) | 44.186 (16.4) |
| OK3572-C, A73 | heap | 0.003 (2.7) | 0.045 (1.0) | 0.185 (5.3) | 0.403 (1.5) | 1.614 (4.2) |
| Raspberry Pi 4, A72 | mapped | 0.023 (5.0) | 0.342 (57.4) | 1.186 (0.8) | 2.693 (0.3) | 11.061 (0.1) |
| Raspberry Pi 4, A72 | heap | 0.005 (308.3) | 0.089 (2.5) | 0.325 (4.5) | 0.782 (1.6) | 3.209 (0.8) |
| Verdin AM62P, A53 | mapped | 0.090 (6.4) | 1.425 (0.9) | 4.952 (1.0) | 11.530 (0.7) | 50.524 (0.4) |
| Verdin AM62P, A53 | heap | 0.005 (2.4) | 0.086 (14.9) | 0.588 (9.3) | 1.349 (6.9) | 5.266 (2.6) |
| Luna SL1680, A73 | mapped | 0.078 (0.2) | 1.249 (0.0) | 4.330 (0.0) | 9.893 (0.0) | 43.723 (0.0) |
| Luna SL1680, A73 | heap | 0.003 (0.0) | 0.046 (0.5) | 0.138 (6.2) | 0.410 (0.6) | 1.622 (2.0) |
| Armadillo-X2, A53 | mapped | 0.059 (0.2) | 0.933 (0.1) | 3.191 (0.1) | 7.337 (0.0) | 32.942 (0.1) |
| Armadillo-X2, A53 | heap | 0.004 (0.0) | 0.064 (0.4) | 0.339 (13.5) | 0.848 (3.1) | 3.289 (27.9) |
| NanoPC-T6, A76 | mapped | 0.015 (19.2) | 0.198 (21.6) | 0.798 (20.0) | 1.890 (27.9) | 7.683 (46.3) |
| NanoPC-T6, A76 | heap | 0.005 (47.0) | 0.056 (49.2) | 0.246 (42.9) | 0.489 (52.6) | 2.010 (94.5) |
| NanoPC-T6, A55 | mapped | 0.049 (1.8) | 0.770 (0.3) | 2.854 (0.8) | 6.165 (0.2) | 25.726 (0.3) |
| NanoPC-T6, A55 | heap | 0.004 (0.0) | 0.055 (2.1) | 0.182 (0.3) | 0.419 (1.0) | 1.798 (1.0) |

`b + c` of the one-frame path **in the same logs** as `K`, `opaque` (inferred):

| board / core | source | 64x64 | 256x256 | 1920x120 | 960x540 | 1920x1080 |
| --- | --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | mapped | 0.261 | 4.149 | 14.513 | 33.094 | 132.701 |
| Raspberry Pi 5, A76 | heap | 0.038 | 0.584 | 1.991 | 4.749 | 18.603 |
| OK3572-C, A53 | mapped | 0.575 | 9.278 | 32.780 | 74.440 | 295.636 |
| OK3572-C, A53 | heap | 0.091 | 1.581 | 5.529 | 12.969 | 50.300 |
| OK3572-C, A73 | mapped | 0.572 | 9.172 | 32.340 | 72.826 | 289.900 |
| OK3572-C, A73 | heap | 0.088 | 1.448 | 4.787 | 11.151 | 42.984 |
| Raspberry Pi 4, A72 | mapped | 0.612 | 9.795 | 34.768 | 78.605 | 312.314 |
| Raspberry Pi 4, A72 | heap | 0.080 | 1.269 | 4.613 | 10.454 | 40.265 |
| Verdin AM62P, A53 | mapped | 0.799 | 13.615 | 46.424 | 105.011 | 417.412 |
| Verdin AM62P, A53 | heap | 0.138 | 2.706 | 8.480 | 19.680 | 76.070 |
| Luna SL1680, A73 | mapped | 0.562 | 8.975 | 31.704 | 71.930 | 285.326 |
| Luna SL1680, A73 | heap | 0.093 | 1.439 | 5.160 | 12.118 | 45.707 |
| Armadillo-X2, A53 | mapped | 0.539 | 8.687 | 31.090 | 69.854 | 277.312 |
| Armadillo-X2, A53 | heap | 0.120 | 1.993 | 7.080 | 16.229 | 62.899 |
| NanoPC-T6, A76 | mapped | 0.376 | 5.083 | 17.833 | 40.381 | 170.401 |
| NanoPC-T6, A76 | heap | 0.043 | 0.665 | 2.352 | 5.380 | 21.063 |
| NanoPC-T6, A55 | mapped | 0.461 | 7.432 | 25.939 | 58.767 | 232.636 |
| NanoPC-T6, A55 | heap | 0.105 | 1.682 | 5.727 | 13.632 | 52.491 |

`K + M`, `opaque` (**inferred sum**; no path times the two together). `M` was
taken with a mapped overlay, so for the heap source it includes a map that a heap
overlay would not need.

| board / core | source | 64x64 | 256x256 | 1920x120 | 960x540 | 1920x1080 |
| --- | --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | mapped | 0.088 | 0.270 | 0.816 | 1.572 | 6.741 |
| Raspberry Pi 5, A76 | heap | 0.080 | 0.114 | 0.177 | 0.400 | 1.437 |
| OK3572-C, A53 | mapped | 0.893 | 1.925 | 4.456 | 9.421 | 34.393 |
| OK3572-C, A53 | heap | 0.830 | 0.913 | 1.262 | 2.013 | 5.632 |
| OK3572-C, A73 | mapped | 0.573 | 1.792 | 5.046 | 10.702 | 45.217 |
| OK3572-C, A73 | heap | 0.496 | 0.563 | 0.733 | 1.040 | 2.645 |
| Raspberry Pi 4, A72 | mapped | 0.113 | 0.439 | 1.291 | 2.816 | 11.227 |
| Raspberry Pi 4, A72 | heap | 0.095 | 0.186 | 0.430 | 0.904 | 3.376 |
| Verdin AM62P, A53 | mapped | 0.264 | 1.645 | 5.177 | 11.836 | 50.926 |
| Verdin AM62P, A53 | heap | 0.179 | 0.306 | 0.813 | 1.655 | 5.668 |
| Luna SL1680, A73 | mapped | 0.154 | 1.328 | 4.416 | 9.987 | 43.851 |
| Luna SL1680, A73 | heap | 0.079 | 0.125 | 0.225 | 0.505 | 1.750 |
| Armadillo-X2, A53 | mapped | 0.211 | 1.092 | 3.364 | 7.539 | 33.219 |
| Armadillo-X2, A53 | heap | 0.157 | 0.223 | 0.511 | 1.049 | 3.567 |
| NanoPC-T6, A76 | mapped | 0.467 | 0.672 | 1.314 | 2.535 | 8.683 |
| NanoPC-T6, A76 | heap | 0.457 | 0.531 | 0.763 | 1.133 | 3.010 |
| NanoPC-T6, A55 | mapped | 2.018 | 2.806 | 5.040 | 8.638 | 29.650 |
| NanoPC-T6, A55 | heap | 1.973 | 2.092 | 2.367 | 2.891 | 5.723 |

### 11.10 S3: the one-frame total with the overlay copied to heap

The copied-source sessions ran `shadow-frame` (S1), `shadow-frame-heapsrc` (S2)
and `shadow-frame-copysrc` (S3) in the same logs, so the three are compared
within a session. They are later sessions than those of 11.2, and their S1 and
S2 medians are not the figures of 11.2. Each has 5 runs per core and governor,
back to back. The tables use the first governor column; the other set gives the
same median fits in `T` for all three sources (inferred).

| board / core | governor of the tables | other set | page, observed |
| --- | --- | --- | --- |
| Raspberry Pi 5, A76 | `performance` | `ondemand` | [2026-12-30](observed/precompose-bench-copysrc-rpi5-2026-12-30.md) |
| OK3572-C, A53 | `performance` | `schedutil` | [2026-12-30/31](observed/precompose-bench-copysrc-ok3572-c-2026-12-30.md) |
| OK3572-C, A73 | `performance` | `schedutil` | [2026-12-30/31](observed/precompose-bench-copysrc-ok3572-c-2026-12-30.md) |
| Raspberry Pi 4, A72 | `ondemand` | none | [2026-12-31](observed/precompose-bench-copysrc-rpi4-2026-12-31.md) |
| Verdin AM62P, A53 | `performance` | `schedutil` | [2026-12-31](observed/precompose-bench-copysrc-verdin-am62p-2026-12-31.md) |
| Luna SL1680, A73 | `schedutil` | none | [2026-12-31](observed/precompose-bench-copysrc-sl1680-2026-12-31.md) |
| Armadillo-X2, A53 | `performance` | `ondemand` (both unpinned) | [2026-12-31](observed/precompose-bench-copysrc-armadillo-x2-2026-12-31.md) |
| NanoPC-T6, A76 | `performance` | `ondemand` | [2026-12-31](observed/precompose-bench-copysrc-nanopc-t6-2026-12-31.md) |
| NanoPC-T6, A55 | `performance` | `ondemand` | [2026-12-31](observed/precompose-bench-copysrc-nanopc-t6-2026-12-31.md) |

One-frame total, **S1 / S2 / S3**, ms (observed 2026-12-30 and 2026-12-31;
medians over the runs of the per-run medians). The Pi 4 and AM62P time 1920x1080
buffers that are not displayed. "not run": the size was not in that session.

| board / core | kind | 64x64 | 256x256 | 1920x120 | 640x360 | 960x540 | 1920x1080 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | opaque | 0.277 / 0.054 / 0.065 | 4.313 / 0.751 / 0.912 | 15.060 / 2.549 / 3.097 | not run | 34.359 / 6.025 / 7.353 | 137.724 / 23.773 / 28.909 |
| Raspberry Pi 5, A76 | premul100 | 0.291 / 0.057 / 0.067 | 4.542 / 0.789 / 0.950 | 15.884 / 2.699 / 3.238 | not run | 36.169 / 6.424 / 7.732 | 145.235 / 25.366 / 30.397 |
| Raspberry Pi 5, A76 | premul25 | 0.117 / 0.032 / 0.043 | 1.767 / 0.405 / 0.565 | 6.112 / 1.336 / 1.890 | not run | 13.988 / 3.288 / 4.625 | 55.780 / 12.883 / 18.067 |
| OK3572-C, A53 | opaque | 0.707 / 0.223 / 0.355 | 11.327 / 3.614 / 5.760 | 40.035 / 12.678 / 19.939 | not run | 90.887 / 29.351 / 45.981 | 362.198 / 114.869 / 181.244 |
| OK3572-C, A53 | premul100 | 0.748 / 0.232 / 0.365 | 11.969 / 3.826 / 5.927 | 42.162 / 13.416 / 20.662 | not run | 95.583 / 30.981 / 47.288 | 380.776 / 121.580 / 188.061 |
| OK3572-C, A53 | premul25 | 0.665 / 0.172 / 0.305 | 10.623 / 2.744 / 4.890 | 37.363 / 9.631 / 16.905 | not run | 84.808 / 22.492 / 38.701 | 338.118 / 88.137 / 153.461 |
| OK3572-C, A73 | opaque | 0.608 / 0.124 / 0.156 | 9.658 / 1.983 / 2.582 | 34.293 / 6.715 / 8.765 | not run | 77.582 / 15.589 / 19.985 | 309.694 / 61.008 / 78.827 |
| OK3572-C, A73 | premul100 | 0.663 / 0.133 / 0.164 | 10.569 / 2.144 / 2.713 | 37.174 / 7.030 / 9.033 | not run | 83.517 / 16.202 / 20.680 | 334.710 / 64.614 / 80.782 |
| OK3572-C, A73 | premul25 | 0.576 / 0.071 / 0.103 | 9.163 / 1.090 / 1.664 | 32.207 / 3.655 / 5.625 | not run | 72.653 / 8.628 / 13.099 | 290.888 / 32.121 / 51.992 |
| Raspberry Pi 4, A72 | opaque | 0.642 / 0.113 / 0.143 | 10.301 / 1.788 / 2.201 | 36.450 / 6.243 / 8.016 | not run | 82.733 / 14.535 / 18.573 | 329.079 / 56.504 / 72.393 |
| Raspberry Pi 4, A72 | premul100 | 0.682 / 0.122 / 0.152 | 10.955 / 1.894 / 2.405 | 38.750 / 7.068 / 8.915 | not run | 87.825 / 16.152 / 20.319 | 349.508 / 62.000 / 78.061 |
| Raspberry Pi 4, A72 | premul25 | 0.272 / 0.066 / 0.098 | 4.329 / 1.014 / 1.492 | 15.454 / 3.727 / 5.549 | not run | 35.305 / 8.790 / 12.859 | 140.216 / 33.194 / 49.432 |
| Verdin AM62P, A53 | opaque | 0.964 / 0.310 / 0.486 | 16.382 / 5.505 / 8.216 | not run | 56.394 / 18.684 / 28.592 | 126.383 / 41.573 / 63.463 | 504.784 / 163.325 / 250.995 |
| Verdin AM62P, A53 | premul100 | 1.029 / 0.324 / 0.497 | 17.248 / 5.724 / 8.474 | not run | 59.489 / 19.769 / 29.524 | 133.649 / 43.903 / 65.871 | 532.904 / 172.532 / 259.466 |
| Verdin AM62P, A53 | premul25 | 0.893 / 0.233 / 0.405 | 14.925 / 4.009 / 6.803 | not run | 51.439 / 13.807 / 23.664 | 115.697 / 30.829 / 52.742 | 461.219 / 121.803 / 208.365 |
| Luna SL1680, A73 | opaque | 0.593 / 0.125 / 0.158 | 9.423 / 1.894 / 2.381 | 33.353 / 6.741 / 8.599 | not run | 75.731 / 15.886 / 20.219 | 302.891 / 62.765 / 81.370 |
| Luna SL1680, A73 | premul100 | 0.646 / 0.134 / 0.167 | 10.272 / 2.025 / 2.524 | 36.201 / 7.278 / 9.078 | not run | 82.098 / 16.911 / 21.318 | 328.306 / 65.608 / 84.432 |
| Luna SL1680, A73 | premul25 | 0.564 / 0.068 / 0.102 | 8.944 / 0.982 / 1.482 | 31.601 / 3.579 / 5.631 | not run | 71.443 / 8.665 / 12.981 | 286.515 / 33.846 / 52.603 |
| Armadillo-X2, A53 | opaque | 0.657 / 0.235 / 0.351 | 10.495 / 3.783 / 5.668 | 37.602 / 13.454 / 20.071 | not run | 84.939 / 30.794 / 45.586 | 338.387 / 121.769 / 181.451 |
| Armadillo-X2, A53 | premul100 | 0.695 / 0.247 / 0.362 | 11.097 / 4.001 / 5.949 | 39.618 / 14.427 / 21.026 | not run | 89.520 / 32.710 / 47.587 | 356.969 / 128.619 / 187.927 |
| Armadillo-X2, A53 | premul25 | 0.594 / 0.168 / 0.283 | 9.475 / 2.638 / 4.564 | 33.543 / 9.498 / 16.129 | not run | 76.009 / 21.971 / 36.963 | 302.988 / 86.753 / 145.159 |
| NanoPC-T6, A76 | opaque | 0.336 / 0.060 / 0.079 | 5.356 / 0.949 / 1.232 | 18.897 / 3.296 / 4.275 | not run | 42.576 / 7.776 / 10.084 | 180.394 / 29.919 / 38.793 |
| NanoPC-T6, A76 | premul100 | 0.352 / 0.063 / 0.081 | 5.639 / 0.997 / 1.270 | 19.751 / 3.501 / 4.459 | not run | 44.870 / 8.093 / 10.397 | 191.090 / 32.220 / 41.508 |
| NanoPC-T6, A76 | premul25 | 0.159 / 0.036 / 0.054 | 3.110 / 0.560 / 0.842 | 8.890 / 1.968 / 2.943 | not run | 20.180 / 4.608 / 6.991 | 84.299 / 18.119 / 26.941 |
| NanoPC-T6, A55 | opaque | 0.561 / 0.204 / 0.304 | 8.957 / 3.202 / 4.722 | 31.229 / 11.061 / 16.297 | not run | 70.402 / 25.130 / 36.652 | 280.337 / 98.980 / 145.864 |
| NanoPC-T6, A55 | premul100 | 0.594 / 0.215 / 0.314 | 9.460 / 3.344 / 4.870 | 32.953 / 11.535 / 16.733 | not run | 74.422 / 26.323 / 37.899 | 296.007 / 103.775 / 151.763 |
| NanoPC-T6, A55 | premul25 | 0.503 / 0.141 / 0.241 | 8.007 / 2.181 / 3.708 | 27.911 / 7.475 / 12.653 | not run | 62.970 / 17.099 / 28.770 | 251.632 / 68.102 / 117.195 |

For an opaque overlay the frame without the refresh (§4.1), **S1 / S2 / S3** in
ms: `b + c` for S1 and S2, source + blend + copy for S3 (**inferred** sums of
medians of the same iterations; no path times them).

| board / core | 64x64 | 256x256 | 1920x120 | 640x360 | 960x540 | 1920x1080 |
| --- | --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | 0.261 / 0.038 / 0.049 | 4.146 / 0.584 / 0.744 | 14.506 / 1.995 / 2.544 | not run | 33.088 / 4.757 / 6.078 | 132.575 / 18.618 / 23.782 |
| OK3572-C, A53 | 0.575 / 0.091 / 0.223 | 9.295 / 1.580 / 3.709 | 32.883 / 5.530 / 12.773 | not run | 74.392 / 12.985 / 29.412 | 296.528 / 49.684 / 115.159 |
| OK3572-C, A73 | 0.571 / 0.088 / 0.120 | 9.144 / 1.445 / 2.040 | 32.378 / 4.797 / 6.817 | not run | 73.174 / 11.152 / 15.568 | 291.505 / 42.859 / 61.075 |
| Raspberry Pi 4, A72 | 0.612 / 0.080 / 0.110 | 9.801 / 1.275 / 1.738 | 34.792 / 4.609 / 6.354 | not run | 78.646 / 10.459 / 14.486 | 312.860 / 40.323 / 56.293 |
| Verdin AM62P, A53 | 0.792 / 0.138 / 0.310 | 13.543 / 2.708 / 5.422 | not run | 46.664 / 8.986 / 18.719 | 104.638 / 19.667 / 41.609 | 417.341 / 76.044 / 163.559 |
| Luna SL1680, A73 | 0.561 / 0.093 / 0.126 | 8.973 / 1.441 / 1.921 | 31.691 / 5.079 / 6.896 | not run | 71.893 / 12.026 / 16.325 | 285.325 / 45.581 / 63.749 |
| Armadillo-X2, A53 | 0.542 / 0.120 / 0.235 | 8.726 / 2.005 / 3.882 | 31.246 / 7.105 / 13.722 | not run | 70.363 / 16.166 / 30.971 | 279.707 / 63.129 / 122.306 |
| NanoPC-T6, A76 | 0.317 / 0.041 / 0.060 | 5.072 / 0.665 / 0.947 | 17.901 / 2.314 / 3.287 | not run | 40.335 / 5.441 / 7.794 | 170.182 / 21.152 / 29.970 |
| NanoPC-T6, A55 | 0.462 / 0.105 / 0.206 | 7.435 / 1.679 / 3.200 | 25.942 / 5.765 / 10.994 | not run | 58.795 / 13.630 / 25.140 | 233.935 / 52.420 / 99.184 |

## 12. Decision rules

"Beats" means that the difference is larger than both run-to-run spreads. `F` is
`F_map` or `F_heap`; for opaque overlays read `b + c` for it. What the figures
of the seven boards show is in §12.1 and §12.2; the rules themselves are as they
were before the figures.

**Is the measurement usable?**

1. If the spread of `F` on a board is larger than its distance from `T` or from
   `I`, then that board decides nothing for that size, and is run again.
2. If the total differs from `sum` by more than the spreads on a board, then the
   sums and scaled values for that board (latch budget §4) are not used, and only
   directly timed sizes count.

**Is a shadow worth having at all?**

3. If there is no board where `F_map` beats `I` for translucent overlays, then
   option B with a mapped overlay (S1) is dropped.
4. If `F_map` beats `I` on a board but exceeds `T` at every size where `I` also
   exceeds `T`, then S1 there only shortens a late frame. It does not justify the
   option by itself.
5. If `F_heap` is at most `T` on a board at a size where `I` is not, then B with
   S2 or S3 is a candidate for that board and size, subject to rule 10.
6. If rule 5 holds on the NanoPC-T6 A76 only, then the option serves one core
   type. Keep the harness path as evidence and do not add it to `DrmBlender`
   unless a product needs that board.
7. If rule 5 holds on two or more boards, of which at least one is an A53 or A55
   core (Armadillo-X2, OK3572-C, Verdin AM62P, NanoPC-T6 A55), then write the
   implementation item, with the default off.

**Which source?**

8. If `F_heap` fits and `F_map` does not, then the source decides, not the
   shadow. Time S3 in one frame before adding a new binding kind: if S3 also
   fits, prefer it, since the client supplies nothing; if not, S2 is needed.

**Which overlays?**

9. If only opaque overlays fit on a board, then implement and time option C
   first. If `K` beats `b + c` there, use C and no shadow for opaque overlays.

**Does it really fit?**

10. If `F_max + M` leaves less of `T` than the known part of `O` on a board, then
    it does not fit there, whatever the median says. If `M` or `O` is unknown,
    then the result is "the blend alone fits", never "the frame fits".
11. If `M` is a large part of the 64x64 or 256x256 time on a board, then keep the
    dumb mappings open first, and compare again.

**How large a shadow?**

12. If `F` per pixel at 1920x1080 is clearly worse than at 256x256 on a board,
    beyond the spreads, then the shadow has probably outgrown a cache there
    (inferred). Time a band shadow (§3.3) before choosing the size.

**None of the above**

13. If `F_heap` exceeds `T` for the A1-A6 overlay on every board, then no shadow
    is added to `DrmBlender`. Option A stays, and D, E or a hardware blender are
    the remaining directions.

The thresholds in rules 6 and 7 (how many boards justify the code) are a
proposal, not a finding. The owner or the planner may set others.

### 12.1 Readings of the per-board rules

Seven boards, nine cores, from the figures of §11 (observed 2026-12-30). Every
reading is **inferred**. Conventions used here, where a rule does not fix one:
`F` for `opaque` is `b + c`; a spread is the range (max - min) of the per-run
values, so "larger than the spreads" means larger than both ranges; `T` is
16.667 ms, including the what-if for the Pi 4 and the AM62P. With their real
periods (16.647 and 16.994 ms) none of their median fits changes.

**Rule 1** (is a size undecided because `F`'s spread exceeds its distance from
`T` or from `I`?). All five sizes, three kinds, both sources.

| board / core | reading |
| --- | --- |
| Raspberry Pi 5, A76 | No case. |
| OK3572-C, A53 | No case. |
| OK3572-C, A73 | No case. |
| Raspberry Pi 4, A72 | No case. |
| Verdin AM62P, A53 | Two cases, both `premul25`, mapped source: 64x64 (`F` 0.897, `I` 0.893) and 960x540 (116.213, 115.674). Those sizes decide nothing for that source and kind, and need a new run. |
| Luna SL1680, A73 | No case. |
| Armadillo-X2, A53 | No case. |
| NanoPC-T6, A76 | No case. |
| NanoPC-T6, A55 | One case: `premul25`, mapped source, 64x64 (`F` 0.502, `I` 0.503). That size decides nothing for that source and kind, and needs a new run. |

**Rule 2** (does the total differ from `sum` by more than the spreads?). Count of
the 30 cases where it does, and the largest such differences. The rule sets no
smallest size for a difference, so by its wording it is met on eight of the nine
cores (not on the NanoPC-T6 A76, whose spreads are large), though no such
difference at 960x540 or 1920x1080 exceeds 3 %. Read that way, `sum` and scaled
values are not to be used for those eight; the totals of §11.2 are all directly
timed. `b + c` for an opaque overlay is itself a sum of two medians of one
session; rules 7 and 13 say where that matters.

| board / core | cases of 30 | largest, in percent | largest at 960x540 or 1920x1080 |
| --- | --- | --- | --- |
| Raspberry Pi 5, A76 | 14 | -2.83 % (0.04 ms), 1920x120 `premul25` heap | 0.53 % |
| OK3572-C, A53 | 5 | +1.27 % (0.05 ms), 256x256 `opaque` heap | none |
| OK3572-C, A73 | 10 | +2.09 % (0.001 ms), 64x64 `premul25` heap | 1.31 % |
| Raspberry Pi 4, A72 | 9 | +3.78 % (0.14 ms), 1920x120 `premul25` heap | 2.92 % |
| Verdin AM62P, A53 | 1 | +0.95 % (0.42 ms), 960x540 `premul100` heap | 0.95 % |
| Luna SL1680, A73 | 16 | +3.83 % (0.003 ms), 64x64 `premul25` heap | 2.67 % |
| Armadillo-X2, A53 | 5 | +1.76 % (0.05 ms), 256x256 `premul25` heap | none |
| NanoPC-T6, A76 | 0 | none | none |
| NanoPC-T6, A55 | 11 | +0.75 % (0.51 ms), 1920x1080 `premul25` heap | 0.75 % |

**Rule 4** (does `F_map` beat `I` and still exceed `T` everywhere `I` does, so
that S1 only shortens a late frame?). "Brought within `T`" lists sizes where `I`
exceeds `T` and `F_map` does not.

| board / core | reading |
| --- | --- |
| Raspberry Pi 5, A76 | Not so for any kind: brought within `T` at 1920x120 (`opaque`, `premul100`) and 960x540 (`premul25`). |
| OK3572-C, A53 | Not so for `opaque` and `premul100` (256x256). So for `premul25`: none; `F_map` beats `I` at three of the five sizes. |
| OK3572-C, A73 | Not so for `opaque` and `premul100` (256x256). So for `premul25`: none; `F_map` beats `I` at four of the five. Also `premul100` at 1920x1080 does not beat `I` by more than the spread of `I`. |
| Raspberry Pi 4, A72 | So for all three kinds: none brought within `T`. |
| Verdin AM62P, A53 | Not so for `opaque` (256x256). So for `premul100` and `premul25`: none; `F_map` beats `I` for `premul25` at 1920x1080 only. |
| Luna SL1680, A73 | So for all three kinds: none brought within `T`. |
| Armadillo-X2, A53 | So for `opaque` and `premul100`: none brought within `T`. For `premul25` the condition does not arise: `F_map` beats `I` at no size (in place is faster at all five). |
| NanoPC-T6, A76 | Not so for `premul25` (1920x120). So for `opaque` and `premul100`: none brought within `T`. |
| NanoPC-T6, A55 | So for all three kinds: none brought within `T`; `F_map` beats `I` for `premul25` at 960x540 and 1920x1080 only. |

`F_map` beats `I` at every size and kind not named above.

So, **of the five sizes**, the mapped shadow (S1) brings one within `T` on the
Pi 5, both OK3572-C cores, the AM62P and the NanoPC-T6 A76, and on those cores at
no more than one size of a kind. On the Pi 4, SL1680, Armadillo-X2 and NanoPC-T6
A55 it brings none of the five.

**At the fit-bounds sizes** it does bring some (inferred from the logs of the
pages in the table under 11.2, observed 2026-12-30; `performance` sets where the
page has one, `ondemand` on the Pi 4, `schedutil` on the SL1680). `I` there is
the `blend+sync` of the same runs.

| board / core | sizes brought within `T` by mapped S1 |
| --- | --- |
| Raspberry Pi 5, A76 | 640x360 `opaque`, `premul100`; 800x450 and 960x540 `premul25` |
| OK3572-C, A53 and A73 | 384x216 `opaque`, `premul100` |
| Raspberry Pi 4, A72 | 384x216 `opaque` (`b + c` 12.408, `I` 17.160), `premul100` (13.838, 17.895) |
| Luna SL1680, A73 | 384x216 `opaque` (11.348, 18.553), `premul100` (13.014, 19.599) |
| Armadillo-X2, A53 | 384x216 `opaque`, `premul100` |
| NanoPC-T6, A76 | 640x360 and 800x450 `premul25` |
| NanoPC-T6, A55 | 384x216 `opaque`, `premul100`; 512x288 `opaque` |

The AM62P's fit-bounds runs did not time `blend+sync`. In the map-direct session
in place already exceeds `T` at 256x256 for `opaque` and `premul100` (11.7), so
their mapped fits at 320x180 are very likely brought within `T` too (inferred
across sessions, not timed). With these sizes, "so for all kinds" above no
longer holds as a statement about the board: on the Pi 4, SL1680,
Armadillo-X2 and NanoPC-T6 A55 the rule's condition is not met for `opaque` and
`premul100`, and no `premul25` size was found that S1 brings within `T`.

**Rule 5** (is `F_heap` at most `T` at a size where `I` is not?). Sizes where it
is, subject to rule 10.

| board / core | reading |
| --- | --- |
| Raspberry Pi 5, A76 | Yes. `opaque`, `premul100`: 1920x120, 960x540. `premul25`: 960x540, 1920x1080. |
| OK3572-C, A53 | Yes. `opaque`: 256x256, 1920x120, 960x540. `premul100`: 256x256, 1920x120. `premul25`: 1920x120. |
| OK3572-C, A73 | Yes. `opaque`, `premul100`: 256x256, 1920x120, 960x540. `premul25`: 1920x120, 960x540. |
| Raspberry Pi 4, A72 | Yes. `opaque`, `premul100`: 1920x120, 960x540. `premul25`: 960x540. |
| Verdin AM62P, A53 | Yes. `opaque`: 256x256, 1920x120. `premul100`: 256x256. `premul25`: 1920x120. |
| Luna SL1680, A73 | Yes. `opaque`, `premul25`: 1920x120, 960x540. `premul100`: 1920x120. |
| Armadillo-X2, A53 | Yes. `opaque`: 1920x120, 960x540. `premul100`, `premul25`: 1920x120. |
| NanoPC-T6, A76 | Yes. All three kinds: 1920x120, 960x540. |
| NanoPC-T6, A55 | Yes. `opaque`: 1920x120, 960x540. `premul100`, `premul25`: 1920x120. |

The fit-bounds sizes are not listed here. They cannot change whether rule 5
holds on a board, since it holds on every core at the five sizes (inferred).

**Rule 8** (does `F_heap` fit where `F_map` does not, and does S3, timed in one
frame, also fit?). Read from the copied-source sessions of 11.10, so that S1, S2
and S3 are from the same runs (observed 2026-12-30 and 2026-12-31; fits
inferred). "Fits" is a median of at most 16.667 ms. `opaque` cases use the
frame without the refresh, a sum (second table of 11.10). The rule reads per
case: where S3 fits, prefer S3; where it does not, S2 is needed. Every case
where S3 fits and S1 does not is in the second column: no case has S3 fitting
and S2 not.

| board / core | S3 fits (S1 does not): prefer S3 | S3 does not fit (S2 does): S2 needed, S3 median in ms |
| --- | --- | --- |
| Raspberry Pi 5, A76 | 960x540 `opaque`, `premul100` | 1920x1080 `premul25` (18.067) |
| OK3572-C, A53 | 1920x120 `opaque` | 1920x120 `premul100` (20.662), `premul25` (16.905); 960x540 `opaque` (29.412) |
| OK3572-C, A73 | 1920x120 all kinds; 960x540 `opaque`, `premul25` | 960x540 `premul100` (20.680) |
| Raspberry Pi 4, A72 | 1920x120 `opaque`, `premul100`; 960x540 `opaque`, `premul25` | 960x540 `premul100` (20.319) |
| Verdin AM62P, A53 | 256x256 `premul100` | 640x360 `opaque` (18.719), `premul25` (23.664) |
| Luna SL1680, A73 | 1920x120 all kinds; 960x540 `opaque`, `premul25` | none |
| Armadillo-X2, A53 | 1920x120 `opaque`, `premul25` | 1920x120 `premul100` (21.026); 960x540 `opaque` (30.971) |
| NanoPC-T6, A76 | 1920x120 `opaque`, `premul100`; 960x540 all kinds | none |
| NanoPC-T6, A55 | 1920x120 `opaque`, `premul25` | 1920x120 `premul100` (16.733); 960x540 `opaque` (25.140) |

- **Where S3 was not run, rule 8's second half has no reading:** 1920x120 on the
  AM62P, where S2 fits and S1 does not for `opaque` and `premul25` in the
  one-frame session of 11.2, and the fit-bounds sizes other than 640x360 on the
  AM62P. Elsewhere at the five sizes of 11.2 the cases where S2 fits and S1 does
  not are the same in both sessions (inferred).
- **The opaque convention decides five cases.** As the totals with the refresh,
  S3 does not fit, and S2 does, at 1920x120 `opaque` on the OK3572-C A53
  (19.939) and Armadillo-X2 (20.071), and at 960x540 `opaque` on the OK3572-C
  A73 (19.985), Pi 4 (18.573) and SL1680 (20.219). On the OK3572-C A53,
  Armadillo-X2 and NanoPC-T6 A55 at 960x540 and the AM62P at 640x360, S2 then
  does not fit either, so rule 8 does not arise for those `opaque` cases.
- **The Armadillo-X2 1920x120 `premul25` fit has almost no margin.** The S3
  median is 16.129 ms (`performance`) and 16.279 ms (`ondemand`), 0.54 and
  0.39 ms under `T`; the largest iteration is 16.662 ms, 0.005 ms under, and
  16.721 ms, over
  ([page](observed/precompose-bench-copysrc-armadillo-x2-2026-12-31.md);
  margins inferred). With `M` it is over `T` (rule 10 below).
- **Rule 1.** On the NanoPC-T6 A76 (`performance`) the S1 spread at 1920x120
  `opaque` (3.070 ms) exceeds its distance from `T`, so that size decides nothing
  there for S1. The A76 `opaque` entry at 1920x120 in the table assumes S1 does
  not fit, so it is undecided too. In the same set the S2 spread at 1920x1080
  `premul25` (3.263 ms) also exceeds its distance from `T` (18.119 ms), so
  whether rule 8 arises for that case is undecided; the table has no entry for
  it. The `ondemand` set decides both: S1 (17.852 ms, `b + c`) and S2
  (18.056 ms) do not fit (inferred). On the
  NanoPC-T6 A55 the `ondemand` set decides nothing for S3 at 1920x120
  `premul100` (spread 0.071 ms, 0.070 ms over `T`); the `performance` set, used
  above, does (inferred).
- **Rule 10 on the cases where S3 fits** (`F_max + M` plus the known part of `O`,
  with `M` from 11.8; for `opaque`, `F_max` is the source, blend and copy
  `ns_max` added). Over `T`: 960x540 `opaque` on the OK3572-C A73 (by 0.69 ms),
  Pi 4 (by 2.72 ms) and SL1680 (by 1.00 ms), and 1920x120 `premul25` on the
  Armadillo-X2 (by 0.17 ms). The other cases stay within `T`, which shows at most
  that the blend alone fits (inferred).

**Rule 9** (do only opaque overlays fit, and does `K` beat `b + c`?). "Only
opaque" is not defined per board or per size. Every board has translucent sizes
that fit, so read per board the condition is met on none; read per size it is met
in three cases (960x540 with a heap source on the OK3572-C A53, Armadillo-X2 and
NanoPC-T6 A55). `K` beats `b + c` (same logs) by more than both spreads at every
size, with both sources, on all nine cores. So where the condition is met, the
rule says to implement and time C first, and the bench loop's `K` favours C over
a shadow for opaque overlays. C itself is not implemented or timed.

| board / core | size where only `opaque` fits | `K / (b + c)`, mapped / heap | sizes where mapped `K` is at most `T` |
| --- | --- | --- | --- |
| Raspberry Pi 5, A76 | No size. | 0.045-0.050 / 0.047-0.115 | all five |
| OK3572-C, A53 | 960x540, heap source only. | 0.108-0.118 / 0.031-0.077 | up to 960x540 |
| OK3572-C, A73 | No size. | 0.138-0.152 / 0.031-0.039 | up to 960x540 |
| Raspberry Pi 4, A72 | No size. | 0.034-0.038 / 0.067-0.080 | all five |
| Verdin AM62P, A53 | No size (at 1920x120 heap and 256x256 mapped, `premul25` fits too). | 0.105-0.121 / 0.032-0.069 | up to 960x540 |
| Luna SL1680, A73 | No size. | 0.137-0.153 / 0.027-0.036 | up to 960x540 |
| Armadillo-X2, A53 | 960x540, heap source only. | 0.103-0.119 / 0.032-0.052 | up to 960x540 |
| NanoPC-T6, A76 | No size. | 0.039-0.047 / 0.085-0.116 | all five |
| NanoPC-T6, A55 | 960x540, heap source only. | 0.104-0.111 / 0.031-0.039 | up to 960x540 |

`K` with a heap source is at most `T` at all five sizes on all nine cores.

The fit-bounds sizes add two where only `opaque` fits (by `b + c`; inferred,
observed 2026-12-30): 512x288 with a mapped source on the NanoPC-T6 A55, and
720x405 with a heap source on the
[AM62P](observed/precompose-bench-fit-bounds-verdin-am62p-2026-12-30.md) (`b + c`
11.317 ms, `premul100` 25.068, `premul25` 17.611). The fit-bounds runs did not
time `K`, so it is not compared there.

**Rule 10** (does `F_max + M` leave room for the known part of `O`?). Applied to
the cases whose median fits. The known part of `O` is `e + c` of the latch budget
§3, about 0.21 ms on the OK3572-C and 0.31 ms on the AM62P, from a two-plane
scene without composition, and about 0.20 ms on the NanoPC-T6 (the same two terms
in the latch budget's table; which core ran them is not taken into account); none
is known for the Pi 5, Pi 4, SL1680 and Armadillo-X2. These three sums are
inferred from medians observed on the OK3572-C on
[2026-12-14](observed/rk3572-ok3572-c-metrics-2026-12-14.md) and
[2026-12-29](observed/rk3572-ok3572-c-metrics-2026-12-29.md), on the AM62P on
[2026-12-14](observed/am62p-tidss-metrics-2026-12-14.md) and on the NanoPC-T6 on
[2026-12-29](observed/rk3588-nanopc-t6-metrics-2026-12-29.md). `g`, `d` and `p`
are unknown everywhere, so **no case here can be called "the frame fits"**: the
most is "the blend alone fits". For `opaque`, `F_max` is taken as the blend
`ns_max` plus the copy `ns_max`, an upper bound.

| board / core | does a median fit fail? | smallest margin, or largest excess |
| --- | --- | --- |
| Raspberry Pi 5, A76 | None of the fitting cases fails. | 0.16 ms (mapped 1920x120 `premul100`) |
| OK3572-C, A53 | None fails. | 1.19 ms (heap 1920x120 `premul100`) |
| OK3572-C, A73 | Heap 960x540 `premul100` fails. | over by 0.60 ms |
| Raspberry Pi 4, A72 | Mapped 1920x120 `premul25` and heap 960x540 `premul100` fail. | over by 2.65 ms |
| Verdin AM62P, A53 | Mapped 256x256 `premul25` fails. | over by 1.97 ms |
| Luna SL1680, A73 | None fails. | 4.21 ms (heap 960x540 `opaque`) |
| Armadillo-X2, A53 | Heap 960x540 `opaque` fails. | over by 0.36 ms |
| NanoPC-T6, A76 | None of the fitting cases fails. | 4.77 ms (mapped 1920x120 `premul25`) |
| NanoPC-T6, A55 | Heap 960x540 `opaque` fails. | over by 5.41 ms |

At the fit-bounds sizes of the three boards added under 11.2, these median fits
have `F_max` over `T` even before `M` (inferred from observed values of
2026-12-30; `M` is **not measured** at most of those sizes):

- Raspberry Pi 4: mapped 384x216 `opaque` and 640x360 `premul25`; heap 800x450
  and 960x540 `premul100` and 1280x720 `premul25`.
- Verdin AM62P: mapped 320x180 `premul100`, 352x198 `opaque` and `premul25`;
  heap 576x324 `premul100` and 720x405 `opaque`.
- Luna SL1680: none. Heap 960x540 `opaque` has a largest total of 17.234 ms,
  refresh included, but `F_max` as defined here (blend plus copy) is 12.577 ms.

On the NanoPC-T6 fit-bounds sizes (`performance` sets; inferred from observed
values of 2026-12-30,
[page](observed/precompose-bench-fit-bounds-nanopc-t6-2026-12-30.md)) these
median fits fail. `M` is **not measured** at these sizes, and `O` is the 0.20 ms
above:

- A76, `F_max` over `T` even before `M`: mapped 800x450 `premul25` (17.695 ms)
  and heap 1280x720 `premul100` (16.806 ms).
- A76, over only with `O` added: heap 1600x900 `premul25` (16.481 ms).
- A55, over even before `M`: mapped 512x288 `opaque` (16.940 ms as blend plus
  copy; its median fits as `b + c` only, not as the total with the refresh).

At the fit-bounds sizes other than the five of 11.2, no further case has a median
fit and a largest iteration alone over `T` in the `performance` sets of the
Raspberry Pi 5, the OK3572-C A53 and A73 and the Armadillo-X2 (same definition of
`F_max`; inferred, observed 2026-12-30). The default-governor sets are a
different matter on the Pi 5: mapped 640x360 `premul100` under `ondemand` has a
largest iteration of 16.703 ms (median 15.932).

**Rule 11** (is `M` a large part of the 64x64 or 256x256 time?). `M` as a percent
of the one-frame total, range over the kinds. The rule gives no threshold for
"large". At 64x64 with the heap source `M` is at least half the total on every
core, and often more than the total. On both NanoPC-T6 cores it is more than the
whole 64x64 total with either source, so there the condition is met on any
reading of "large", and the rule says to keep the dumb mappings open first and
compare again. For the other cores it depends on a threshold that the rule does
not give. `M` applies to dumb-buffer bindings; a DMA-BUF is mapped once, at bind
(§5.1).

| board / core | 64x64 mapped | 64x64 heap | 256x256 mapped | 256x256 heap |
| --- | --- | --- | --- | --- |
| Raspberry Pi 5, A76 | 26-64 | 132-230 | 1.7-4.5 | 10-19 |
| OK3572-C, A53 | 112-124 | 360-477 | 7.2-8.0 | 23-31 |
| OK3572-C, A73 | 75-85 | 381-691 | 4.9-5.6 | 25-47 |
| Raspberry Pi 4, A72 | 14-34 | 76-136 | 0.9-2.2 | 5.0-9.5 |
| Verdin AM62P, A53 | 17-20 | 52-75 | 1.3-1.4 | 3.8-5.4 |
| Luna SL1680, A73 | 12-14 | 57-112 | 0.8-0.9 | 3.9-8.0 |
| Armadillo-X2, A53 | 22-26 | 62-91 | 1.4-1.7 | 4.0-6.0 |
| NanoPC-T6, A76 | 128-283 | 712-1231 | 7.6-19 | 44-84 |
| NanoPC-T6, A55 | 332-392 | 919-1390 | 21-25 | 61-93 |

**Rule 12** (is `F` per pixel clearly worse at 1920x1080 than at 256x256?).
Change in ns per pixel. Some small increases exceed the very small spreads; the
rule does not say how much "clearly" is, so it cannot be judged firmly. No core
shows an increase of 10 % or more, and only these two sizes are compared.

| board / core | reading |
| --- | --- |
| Raspberry Pi 5, A76 | At most +1.1 %. Beyond the spreads in five of six kind and source cases. |
| OK3572-C, A53 | -0.8 to +1.3 %, none beyond the spreads. |
| OK3572-C, A73 | -7.5 to +0.5 %. Beyond the spreads for mapped `premul100` (+0.5 %) and `premul25` (+0.2 %). |
| Raspberry Pi 4, A72 | +0.3 to +3.8 %. Beyond the spreads for heap `premul25` (+3.8 %) only. |
| Verdin AM62P, A53 | Lower at 1920x1080 in every case (-10.8 to -2.4 %). |
| Luna SL1680, A73 | -0.1 to +9.5 %. Beyond the spreads except heap `opaque`; the largest is heap `premul25`. |
| Armadillo-X2, A53 | -1.3 to +2.8 %. Increases beyond the spreads for the three mapped cases only (at most +1.3 %). |
| NanoPC-T6, A76 | -5.2 to +5.2 %, none beyond the spreads. |
| NanoPC-T6, A55 | Lower at 1920x1080 in every case (-1.5 to -0.2 %). |

### 12.2 Rules that count boards or name one

Readings from the figures of all seven boards (observed 2026-12-30), every one
**inferred**. They are evidence for the owner, **not a decision**.

**Rule 3** (is there no board where `F_map` beats `I` for translucent overlays?).
**Condition not met: S1 is not dropped by this rule.** `F_map` beats `I` for
`premul100` at one size or more on every core, and for `premul25` on every core
but the Armadillo-X2. What that gain is worth is rule 4's question.

**Rule 6** (does rule 5 hold on the NanoPC-T6 A76 only?). **Condition not met:**
rule 5 holds on all nine cores.

**Rule 7** (does rule 5 hold on two or more boards, at least one of them an A53
or A55?). **Condition met:** rule 5 holds on all seven boards, among them the
A53 or A55 cores of the Armadillo-X2, OK3572-C, Verdin AM62P and NanoPC-T6. It
stays met with the translucent kinds alone, which are directly timed totals, and
with the cases that pass rule 10. The rule's text then says to write the
implementation item, with the default off. That is what the rule reads, and the
owner or the planner decides. What it rests on:

- Rule 5 uses a **heap** overlay, so it speaks for S2 or S3. S2 needs a new
  binding kind. S3 fits some of those cases and not others (rule 8).
- A case within `T` shows at most that the blend alone fits (rule 10). No case
  here shows that a frame fits.
- The thresholds of rules 6 and 7 are a proposal.

**Rule 13** (does `F_heap` exceed `T` for the A1-A6 overlay on every board?).
**Condition not met:** it exceeds `T` on the Verdin AM62P only. A1-A6 is
`opaque`, so `F_heap` is `b + c` at 960x540 with a heap source, from the
one-frame pages (ms, inferred):

| Pi 5 | OK3572-C A53 | OK3572-C A73 | Pi 4 | AM62P | SL1680 | X2 | T6 A76 | T6 A55 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 4.753 | 13.047 | 10.638 | 10.441 | 19.850 | 11.991 | 16.252 | 5.421 | 13.660 |

The Armadillo-X2 is 0.42 ms inside `T` by median; in this case it and the
NanoPC-T6 A55 fail rule 10 (inferred).
The map-direct logs give the same verdict on every core (11.9). `b + c` leaves
out the refresh, which an opaque overlay does not need (§4.1). It is a sum, which
rule 2 would set aside on eight cores. The directly timed totals, refresh
included, also leave the condition unmet: they are within `T` on the Pi 5,
OK3572-C A73, Pi 4, SL1680 and NanoPC-T6 A76 (11.2). The fit-bounds pages agree
(observed 2026-12-30): the `opaque` heap total at 960x540 is 14.478 ms on the
[Pi 4](observed/precompose-bench-fit-bounds-rpi4-2026-12-30.md) and 15.873 ms on
the [SL1680](observed/precompose-bench-fit-bounds-sl1680-2026-12-30.md), the
latter not by largest iteration (17.234 ms). The
[AM62P](observed/precompose-bench-fit-bounds-verdin-am62p-2026-12-30.md) did not
run 960x540; its total already misses at 640x360 (18.752 ms).

## 13. Open questions

- Fall back to in-place or refuse when a frame exceeds the capacity (§9)?
- Is a "nothing written" blender error worth an engine change (§2.4)?
- Can a client guarantee that an overlay is always blended, so that it never
  needs a scanout copy (§7, S2)?
- Which boards offer a cacheable mapping that the display can also scan out (S4
  and option E)?
