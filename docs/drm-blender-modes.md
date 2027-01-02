# `DrmBlender` blend modes: what was built, how to switch them on, what they cost

`DrmBlender` has two opt-in ways to write a pre-composed frame beside the in-place blend: a direct path for opaque
operations and a heap shadow for operations that read the destination. **Both are off by default.**

**A CPU blend is not hardware composition.** This page is non-milestone portability and timing evidence. Nothing in it
counts toward M1, M2 or M3, and it does not choose the M3-06 third target. It gives no recommendation about the default.

The design input is [`drm-blender-shadow-options.md`](drm-blender-shadow-options.md). Tags here: **read from source**,
**inferred** (reasoning or arithmetic) and **not measured**. Unless tagged otherwise, what this page says about the
behaviour is read from source: [`blend.rs`](../crates/composition-drm/src/blend.rs),
[`composition-blend`](../crates/composition-blend/src/lib.rs) and
[`precompose.rs`](../tools/drm-harness/src/precompose.rs).

## The modes

An operation **only overwrites** if its mode is opaque and its plane alpha is full
(`composition_blend::reads_destination` is false). Every other operation **reads the destination**: premultiplied or
coverage blending, and opaque with a plane alpha below `0xFFFF`.

| Mode (harness name) | `BlendStrategy` | Operation that only overwrites | Operation that reads the destination |
| --- | --- | --- | --- |
| in place (`in-place`), the default | `InPlace` | blended in the destination's mapping | blended in the destination's mapping |
| direct (`direct`) | `Direct` | `composition_blend::copy_opaque` into the mapping | blended in the destination's mapping |
| shadow S1 (`shadow-s1`) | `Shadow` with `ShadowSource::Mapped` | see below | blended in the shadow, source read from its mapping |
| shadow S3 (`shadow-s3`) | `Shadow` with `ShadowSource::Copied` | see below | source copied to heap, then blended in the shadow |

- **In place** runs `composition_blend::blend`, whose pixel loop takes the old destination pixel even where the result
  ignores it.
- **Direct** uses `composition_blend::copy_opaque`, a separate entry point that writes `source | 0xFF00_0000` and never
  loads a destination pixel. It has the clipping, validation and return value of `blend`, and uses no coverage map. The
  operations of one call keep their order.
- **Shadow** decides for the whole call. If any operation reads the destination: (1) the clipped destination rectangle
  of each reading operation is copied from the mapping into a heap shadow, once, before the first operation; (2) every
  operation is blended into the shadow, an overwriting one with `copy_opaque` from its mapping; (3) the clipped
  rectangle of every operation is copied back, only after every operation and every close of a source has succeeded.
- **Shadow without a reading operation**: the call is written as under `Direct`. This includes
  `Engine::fill_buffer`, which is one opaque operation.
- **S3** makes its copy at every blend, including for an overlay that has not changed, because the blender is not told
  when a source was redrawn. The source's read bracket covers only the copy.

## What stays the same

- **The default** is `BlendStrategy::InPlace`, with no shadow memory.
- **Pixels.** Every mode gives the destination contents of the in-place blend. The shadow copies whole rectangles back,
  so it also rewrites pixels the in-place blend would skip, with the value they had. Host tests in `blend.rs` and
  [`copy_opaque.rs`](../crates/composition-blend/tests/copy_opaque.rs) compare the bytes; they pass on the host
  (observed 2027-01-02).
- **Return value**: the pixels the blend wrote, not the pixels copied.
- **Refusals** come before anything is written, as before.
- **Sync brackets and mappings** of the destination: one bracket, read-write if any operation reads the destination,
  else write-only. Dumb buffers are still mapped for each blend.
- **Errors mean spoiled.** The engine marks the destination spoiled after any blender error. With a shadow the
  destination is untouched by more kinds of failure (only the final close can fail after a pixel was written), but the
  blender cannot say so and the engine does not use it.
- **Synchronous**: when `blend` returns, no source is read any more.
- **No automatic choice.** The client selects the mode and the blender never changes it.

On vkms, a virtual device, the composed frame of all four modes had the CRC of the same picture rendered flat on the
host, for dumb and DMA-BUF bindings ([`observed/vkms-blender-modes-2027-01-02.md`](observed/vkms-blender-modes-2027-01-02.md),
observed 2027-01-02). That is not a hardware result.

## Switching it on

### A client

`DrmBlender::set_strategy` selects the mode for the following blends. The destination buffer has to be registered as
engine-writable and every buffer bound to the blender, as for the in-place blend.

```rust
use composition_core::{BufferId, Engine, Error, Frame, LayerMask, SubmissionId};
use composition_drm::{BlendStrategy, DrmBackend, DrmBlender, ShadowSource};

/// A blender in shadow S3 mode for destinations of up to 1920x1080 pixels.
fn blender(backend: &DrmBackend, buffers: &[BufferId]) -> std::io::Result<DrmBlender> {
    let mut blender = DrmBlender::new();
    // Allocates here, never inside a blend.
    blender.set_strategy(BlendStrategy::Shadow {
        source: ShadowSource::Copied, // or ShadowSource::Mapped (S1)
        capacity: 1920 * 1080,        // pixels
    })?;
    // For the direct path instead: BlendStrategy::Direct.
    for &id in buffers {
        blender.bind_dumb(backend, id)?; // or bind_dmabuf
    }
    Ok(blender)
}

fn present(
    engine: &mut Engine<DrmBackend>,
    blender: &mut DrmBlender,
    frame: &Frame<'_>,
    compose: LayerMask,
) -> Result<SubmissionId, Error> {
    let plan = engine.validate_with(frame, compose)?;
    let submission = engine.commit_with_blender(frame, &plan, Some(&mut *blender))?;
    // The paths of the blender's last blend, for example "shadow-s3".
    println!("{}", blender.last_paths());
    Ok(submission)
}
```

- A failed allocation is an `io::Error` of kind `OutOfMemory`; the strategy and its memory stay as they were.
- Selecting the strategy in use does nothing. Selecting another one, or another capacity or source, frees the old
  memory. `unbind` does not free it; dropping the blender does.
- `last_paths` returns `BlendPaths`, shown as `in-place`, `direct`, `shadow-s1`, `shadow-s3`, several joined with `+`,
  or `-` (before the first blend, after a failed one, or with nothing to write). It is not reset by a commit that did
  not call the blender.

### `drm-harness`

| Flag | Values | Where it applies |
| --- | --- | --- |
| `--blend-mode` | `in-place`, `direct`, `shadow-s1`, `shadow-s3` | with `--precompose` only, not `precompose-fill` |
| `--overlay` | `opaque` (default), `premultiplied` | `rotate` only, with or without `--precompose`, not with `--producers external` |

```sh
drm-harness --precompose --blend-mode shadow-s3 --overlay premultiplied --frame-records rotate
```

Add the device, plane and output options the board needs. The shadow capacity is the whole output. With `--blend-mode`
the run prints one `blend_mode` record, every `compose` record ends with `mode=` and `path=`, and the `VERDICT` note
counts the frames of each path. Without it the output has none of these. `--overlay opaque` under a shadow mode shows
`path=direct`; only `--overlay premultiplied` exercises the shadow in `rotate`. Under a shadow mode with that overlay,
`in-place` means that the capacity was too small. The [harness README](../tools/drm-harness/README.md) has the details.

## Above the capacity

The capacity is a number of pixels. A call does not fit if either of these exceeds it:

- the bounding box of the clipped destination rectangles of all its operations, overwriting ones included;
- under S3, the clipped source rectangle of any reading operation, widened to whole coverage runs.

Then **the whole call is blended as under `Direct`**: no error, and `last_paths` shows `in-place` for the reading
operations (with `+direct` if there are overwriting ones).

Why: a late frame is better than a refused one, since a refusal would also leave the destination spoiled. It is made
visible because a silent fallback would leave a late frame unexplained. The capacity does not grow by itself, so that a
blend never allocates: after binding larger buffers or changing to a larger mode, select the strategy again with a
larger capacity.

## Memory cost

The shadow takes `4 * capacity` bytes of heap. S3 takes a second block of the same size for the source copy. Both are
allocated and written once in `set_strategy`. In place and direct take neither.

With the capacity set to the whole output, as the harness does (arithmetic, inferred):

| Output (capacity) | S1 | S3 |
| --- | --- | --- |
| 1920x1080 (2073600 pixels) | 8294400 B | 16588800 B |
| 1080x1080 (1166400 pixels) | 4665600 B | 9331200 B |
| 1024x600 (614400 pixels) | 2457600 B | 4915200 B |

A client may choose a smaller capacity that covers its bounding box: 960x540 takes 2073600 B under S1 and 4147200 B
under S3 (inferred). One blender has one shadow, shared by its destinations. The blender also keeps a small record per
operation and the coverage-map words of each source, which are not counted here.

## Left out, and why

| Left out | Why |
| --- | --- |
| **S2**, a binding kind for an overlay in the client's heap | A new API and a duty on the client. The design note asks to try S3 first (rule 8), which needs nothing from the client. |
| **Skipping the copy of an unchanged overlay** | A `BlendOp` carries no write stamp or damage, so the blender cannot know that a source is unchanged. |
| **A band shadow** (a few rows at a time) | All sources would have to stay open together and the coverage words would need handling per operation; no bench path covers it (**not measured**). |
| **Dumb mappings kept open between blends** | A separate change that would also affect the in-place path (rule 11 of the note); not hidden inside this one. |
| **The C ABI** | Unchanged: C clients bring their own blender. |
| **A "nothing written" error** | It would change the engine's contract. |

The direct path and the shadow are in `composition-drm`; on an MCU (the RT1170) they are **not measured**.

## What of the design note this answers

| Question of [the note](drm-blender-shadow-options.md) | Answer here |
| --- | --- |
| §8, option B or C | Both built, both opt-in: C for operations that only overwrite, B for calls that read the destination. |
| §9 and §13, above the capacity: fall back or refuse | Fall back, and show it in `last_paths`. |
| §13, a "nothing written" error | Not added; an error still means spoiled. |
| §13, can a client guarantee that an overlay is always blended (S2) | Not answered; S2 was not built. |
| §13, a cacheable mapping that can be scanned out | Not answered. |

Whether to change the default is left to the owner.

## Results on boards

Frames presented in these modes are on the `observed/presented-modes-*` pages (the table in
[`precomposition-design.md`](precomposition-design.md) §9.5 links them). On them the shadow runs only with a
premultiplied overlay, and an opaque overlay only in place or `direct`. This page does not yet tabulate them: the table
of refresh periods per frame for each mode over the boards, its comparison with the bench figures and the evidence on the
default are a later item. No board figure is given or used here.

## Lines for files that other plans hold

These files were not edited. The lines are proposals.

**[`CHANGELOG.md`](../CHANGELOG.md)**, under `### Added`:

```text
- composition-blend: `copy_opaque`, writes an opaque source at full plane alpha without loading the destination (host tests).
- composition-drm: opt-in `DrmBlender::set_strategy`: a direct path for opaque operations and a heap shadow (S1, S3) for operations that read the destination; in place stays the default (`docs/drm-blender-modes.md`).
- drm-harness: `--blend-mode in-place|direct|shadow-s1|shadow-s3` selects the blender mode of `--precompose`, for measurements.
- drm-harness: `rotate --overlay opaque|premultiplied`, an opt-in translucent overlay.
- scripts: board driver and comparison scripts for presented frames in the blender modes (`presented-modes-board-run.sh`, `presented-modes-table.py`, `presented-modes-vs-bench.py`, `presented-modes-vs-expectation.py`, `presented-periods.py`, `presented-stills-compare.py`).
- docs: `docs/drm-blender-modes.md`, the blender modes, their switches and memory cost; non-milestone, a CPU blend is not hardware composition.
```

**[`docs/README.md`](README.md)**, index lines (skip any that is already there):

```text
- [`drm-blender-modes.md`](drm-blender-modes.md): the opt-in direct and shadow modes of `DrmBlender`: behaviour, switches and memory cost (CPU blend; not hardware composition).
- [`observed/vkms-blender-modes-2027-01-02.md`](observed/vkms-blender-modes-2027-01-02.md): vkms CRC of a composed frame in every blender mode, observed 2027-01-02 (a virtual device, not a hardware result).
```

**[`scripts/README.md`](../scripts/README.md)**, beside the other presented-frame and pre-composition rows:

```text
- [`presented-modes-board-run`](presented-modes-board-run-README.md)
- [`presented-modes-table`](presented-modes-table-README.md)
- [`presented-modes-vs-bench`](presented-modes-vs-bench-README.md)
- [`presented-modes-vs-expectation`](presented-modes-vs-expectation-README.md)
- [`presented-periods`](presented-periods-README.md)
- [`presented-stills-compare`](presented-stills-compare-README.md)
```

**[`scripts/check-all.sh`](../scripts/check-all.sh)**, at the end of the `--lint` self-test list (`for tt in ...`),
before its `; do`:

```text
        presented-modes-board-run: presented-modes-table:python3 \
        presented-modes-vs-bench:python3 presented-modes-vs-expectation:python3 \
        presented-periods:python3 presented-stills-compare:python3
```

The line that now ends the list needs a trailing `\` in place of its `;`.

**[`precomposition-design.md`](precomposition-design.md) §9.5**, after the paragraph "Presented composed frames in the
other blender modes":

```text
How the modes are switched on, what they do above the shadow's capacity and what memory they take:
[`drm-blender-modes.md`](drm-blender-modes.md).
```

**[`precomposition-latch-budget.md`](precomposition-latch-budget.md) §6 item 2**, in place of "Still **not measured**:
the same frame presented, with its commit and latch.":

```text
This frame (opaque overlay from cacheable memory, through a shadow) is still **not measured** as a presented frame.
The `observed/presented-modes-*` pages present the shadow only with a premultiplied overlay (S1, S3), and an opaque
overlay only in place or `direct` ([`drm-blender-modes.md`](drm-blender-modes.md)).
```

**[`precomposition-presented-frames.md`](precomposition-presented-frames.md)**, in place of the "Still not measured"
bullet "A presented frame through a shadow buffer, on any board.":

```text
- A presented frame through a shadow buffer is not part of this page. The `observed/presented-modes-*` pages present
  one with a premultiplied overlay only ([`drm-blender-modes.md`](drm-blender-modes.md)); with an opaque overlay, and on
  a board without such a page, it is not measured.
```

Its section "New one-frame bench figures" also says that `DrmBlender` has no shadow and that a presented frame through
one is not measured on any board; add "(when that page was written; since then `DrmBlender` has an opt-in one, and the
`presented-modes` pages present it with a premultiplied overlay)".

**[`drm-blender-shadow-options.md`](drm-blender-shadow-options.md)**, in place of the status line:

```text
**Status, 2027-01-02: implemented as opt-in, default unchanged.** `DrmBlender` has a direct path for opaque operations
(option C) and a heap shadow (option B, sources S1 and S3); S2 is not built. See
[`drm-blender-modes.md`](drm-blender-modes.md). The text below is the note as written before the code.
```

Its "**Open:**" paragraph also says that the direct path in `composition-blend` is not implemented; it now is
(`copy_opaque`).
