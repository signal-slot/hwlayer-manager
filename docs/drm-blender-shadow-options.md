# An optional shadow buffer for `DrmBlender`: options, rules and the figures that decide

**Status, 2026-12-30: nothing is decided, and nothing is implemented.** This
note lists the options and the rules so that a decision can follow quickly once
the figures exist. **Pending figures:**

- the one-frame totals and their parts (`shadow-frame`, `shadow-frame-heapsrc`)
  on the Raspberry Pi 5, OK3572-C, Raspberry Pi 4, Verdin AM62P, Armadillo-X2,
  NanoPC-T6 and Luna SL1680: bench runs ordered, no page merged yet;
- the cost of mapping a dumb buffer for each blend: no bench path measures it;
- a direct copy path for opaque overlays (§8, option C): not implemented, so
  not measured.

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
reason to consider it is design §9.5: on the boards measured, blend plus copy
beat the in-place mapped blend, but the refresh was timed separately and never
in the same frame.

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
faults do not fall in the first frame (inferred; the fault cost is not measured,
and the bench touches its shadow before timing, `precompose.rs:1302`).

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

- **Whole output** is what the bench does, so the pending figures describe it.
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
mapping cost is **not measured** separately.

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
| **S3. Blender copies the overlay to heap first** | Nothing new | Costs an extra copy and extra heap of the overlay's size. No bench path times it in one frame |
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

S3 beats S1 when `R(U) < B_map - B_heap`. The separately timed paths suggest that
it does: on the SL1680 at 1920x1080 opaque, `shadow-refresh` is 18.078 ms, while
`shadow-blend` minus `heap` is 283.373 - 44.053 = 239.320 ms (difference
inferred; parts
[observed 2026-12-29](observed/precompose-bench-sl1680-2026-12-29.md)). This
assumes that copying an overlay out costs what copying the base out does, which
is **not measured**.

S3 could skip `R(U)` for an unchanged overlay, but the blender is not told when a
source was redrawn (§4.4), so that needs a new call from the client. A stale copy
would show an old overlay, which is a serious fault for a safety indicator.

## 8. Alternatives

| | Option | For | Against |
| --- | --- | --- | --- |
| **A** | **Stay in place** (today) | No memory, no new rule; smallest code | Reads and writes the mapping pixel by pixel; does not fit 60 Hz for the A1-A6 overlay on any board measured (design §9.4) |
| **B** | **Shadow** (this note), with source S1, S2 or S3 | Same contract, same buffers | Memory, the refresh, more ways to be wrong |
| **C** | **Direct path for opaque overlays**: write `source \| 0xFF000000`, never load the destination | No shadow and no refresh; found bit-exact in the [loop study](composition-blend-loop-study.md); covers every A1-A6 row | A change to `composition-blend`; opaque only. Still reads a mapped overlay. **Not measured** |
| **D** | **Separate output buffer** (design §2) | The producer's buffer stays unblended, so an overlay can change while the producer has stopped | The whole output is read and written every frame; the engine must own scanout buffers. A different contract, not a blender option |
| **E** | **Cacheable mapping of *D*** | In-place blend at close to heap speed (inferred) | Needs a driver or allocator that gives one, and cache cleaning before scanout. No board here is known to have one (design §9.3). **Not measured** |
| **F** | **Producer draws *D* in heap; the blender blends there and copies out** | No refresh | The whole frame is copied out each time, and the producer has to change |

C deserves a look before B. The in-place loop passes the old destination pixel to
`blend_px` even for an opaque overlay (`cb:422`-`:423`), and on thumbv7em the
compiled loop really loads it (observed in a listing,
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

Per board and core, for each size (64x64, 256x256, 1920x120, 1920x1080) and kind
(`opaque`, `premul100`, `premul25`):

| Name | Figure | Where from | State |
| --- | --- | --- | --- |
| `T` | Frame period of the board's mode | [latch budget](precomposition-latch-budget.md) §3 | Partly observed, see there |
| `F_map`, `F_heap` | Median one-frame total, mapped and heap overlay | `shadow-frame`, `shadow-frame-heapsrc` | **Pending** |
| `F_max` | Largest `ns_max` of that total over all runs | Same logs | **Pending** |
| `r`, `b`, `c` | Refresh, blend and copy medians from the same iterations | The `-refresh`, `-blend`, `-copy` lines | **Pending** |
| `spread` | (max - min) / median of the per-run medians | [`precompose-frame-fit.py`](../scripts/precompose-frame-fit-README.md) | **Pending** |
| `sum` | Separately timed `shadow-refresh` + blend + copy, and the total's difference from it | Same script | **Pending** |
| `I` | In-place `blend+sync` | Design Table 9.1a and the pages it links | Observed, dates there |
| `M` | Map and unmap of all buffers of one blend | No bench path | **Not measured, no run planned** |
| `K` | Direct opaque copy (option C) | No bench path | **Not measured, not implemented** |
| `O` | Everything else in the frame: latch window, latch-to-client delay, producer, engine work, commit | [Latch budget](precomposition-latch-budget.md) §2 and §3 | Mostly **not measured** |

Three points on reading them:

- **For opaque overlays use `b + c`**, not the total (§4.1). It is a sum of
  medians from the same iterations, so inferred.
- **The bench has no 960x540 case by default**, though that is what A1-A6 blend.
  `--sizes` accepts it (`precompose.rs:650`-`:655`). Otherwise the value is
  scaled by pixel count and is inferred.
- **"Fits" from the script means the total alone is at most `T`.** That is
  necessary, not sufficient: `M` and `O` still have to fit.

On the Pi 4 and the AM62P a run with `--output 1920x1080` gives a full-size blend
timing, not a displayed frame. Compare its total with the period of the mode the
board really shows only as a what-if, and say so.

## 12. Decision rules

"Beats" means that the difference is larger than both run-to-run spreads. `F` is
`F_map` or `F_heap`; for opaque overlays read `b + c` for it. **No result is
filled in.**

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

## 13. Open questions

- Fall back to in-place or refuse when a frame exceeds the capacity (§9)?
- Is a "nothing written" blender error worth an engine change (§2.4)?
- Can a client guarantee that an overlay is always blended, so that it never
  needs a scanout copy (§7, S2)?
- Which boards offer a cacheable mapping that the display can also scan out (S4
  and option E)?
