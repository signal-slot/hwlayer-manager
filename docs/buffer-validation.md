# Buffer validation: format, premultiplication, pitch and memory layout

SoW §7 bullet 6 asks the project to "specify how color format, alpha
premultiplication, pitch, and memory layout are validated". This note states
the rules as the code has them today. It changes no code.

## Conventions

Every statement ends with one of three tags:

- **[read from source]**: stated by the code or its doc comments at the
  commit this note was written against. The file and function are named.
- **[inferred]**: follows from reading the source but is not stated there, or
  depends on how a caller or the kernel behaves.
- **[not measured]**: nothing was run on a device for this note. Anything
  about what hardware or a kernel driver does with a buffer is in this
  class. No statement here is a hardware claim.

Gaps are numbered `BV-G1`, `BV-G2`, ... so that `docs/sow-6-7-coverage.md`
can cite them. Stages used below:

| Stage | Where | Entry point |
| --- | --- | --- |
| Registration | buffer table | `Engine::register_buffer` (`composition-core/src/engine.rs`), `Presentation::register` |
| Frame validation | planner, per layer | `planner::plan_into` (`composition-core/src/planner.rs`) |
| Planning | planner, layer × plane | `planner::static_reasons` |
| Backend `TEST_ONLY` | backend final word | `DisplayBackend::check`, DRM `DrmBackend::check` (`composition-drm/src/lib.rs`) |
| Commit | bookkeeping, then backend | `Engine::commit`, `Presentation::check_submit_with`, `DisplayBackend::commit` |
| Import | platform buffer to `BufferId` | backend specific, outside the core trait |

[read from source: `composition-core/src/backend.rs` module comment says import is not part of the trait]

## What the core knows about a buffer

`BufferInfo` has exactly three fields: `size` (pixels), `format`
(`PixelFormat`, a DRM fourcc as `u32`) and `modifier` (`Modifier`, `u64`,
`LINEAR` = 0). It has no pitch, no offset, no byte size and no plane count.
[read from source: `composition-core/src/types.rs`]

Consequence: the core cannot validate pitch, offset, byte size or plane
layout. Those exist only in a backend's import path. This is the root of
`BV-G1`..`BV-G4`. [inferred]

`Engine::register_buffer` stores the `BufferInfo` unchanged. It fails only
with `PresentError::DuplicateBuffer` or `BufferTableFull`
(`MAX_BUFFERS` = 64). It does not reject a zero size, a zero format or an
unknown fourcc. [read from source: `Presentation::register` in
`composition-core/src/presentation.rs`, `limits.rs`]

## Property by property

### Pixel format (fourcc)

| Question | Answer |
| --- | --- |
| Where | `planner::static_reasons`: a plane accepts a layer only if some `FormatModifier` of the plane has `format == info.format` and `modifier == info.modifier`. [read from source] |
| Stage | Planning, after frame validation has found the buffer. Also re-run by `advise` for the composition target. [read from source: `planner.rs`; `advise.rs` uses `RejectReasons::FORMAT`] |
| Caller gets | A plane that fails gets `RejectReasons::FORMAT`. If no assignment exists the frame fails with `Error::Plan(PlanError::NoPlane { layer, reasons })`; `reasons` are those of the planes tried for the layer the search could not pass, OR-ed. [read from source: `planner.rs` `plan_into`, `RejectReasons`] |
| Other format knowledge | `PixelFormat::is_known_yuv` (NV12, NV21, NV16, YUYV, UYVY, YU12) feeds `LayerTraits::YUV`, which selects shared-resource groups. `is_known_opaque` (RGB565, XRGB8888, XBGR8888, YUV) feeds the blend rule below. [read from source: `types.rs`, `planner.rs` `traits_of`] |
| Not checked | Whether the fourcc is a format that exists at all: an unknown value is just a value no plane lists. Whether the buffer's memory actually holds that format. Whether the format is valid for the buffer's size (for example the even width and height 4:2:0 needs). [read from source: no such code in `planner.rs`, `engine.rs`, `presentation.rs`] (`BV-G1`) |
| Backend | DRM `import_dmabuf` and `create_dumb_buffer` convert the fourcc with `DrmFourcc::try_from` and fail with `io::ErrorKind::InvalidInput` ("unknown fourcc") for a value the `drm` crate does not know. This happens at import, before the buffer has a `BufferId` in the backend table. [read from source: `composition-drm/src/lib.rs`] |
| Backend | The kernel validates the framebuffer format and plane support in `add_planar_framebuffer` and in the atomic `TEST_ONLY` commit; the result reaches the caller as `BackendError::Rejected` or `Platform(errno)` from `check`. What the kernel accepts for a given driver and format is [not measured]. |

### Modifier (tiling, compression)

| Question | Answer |
| --- | --- |
| Where | Same comparison as the format: `static_reasons` requires `f.modifier == info.modifier` for the plane's pair. [read from source] |
| Stage | Planning; reported as `RejectReasons::FORMAT`, the same bit as a format mismatch. There is no separate modifier bit. [read from source: `RejectReasons` constants] |
| Caller gets | As for format. The caller cannot tell a wrong fourcc from a wrong modifier from the reasons alone. [inferred] (`BV-G5`) |
| Not checked | Whether the modifier's alignment, tile size or compression metadata requirements hold for the buffer. The core treats the modifier as an opaque `u64`. [read from source: `types.rs`] |
| Backend | `DrmBackend::import_dmabuf` refuses a non-linear modifier with `InvalidInput` ("device does not accept format modifiers") when the device lacks the `AddFB2Modifiers` capability. `create_dumb_buffer` refuses any non-linear modifier. [read from source] |
| Backend | Capabilities come from the `IN_FORMATS` blob, falling back to the plane's legacy format list as linear. The pairs are sorted linear first and cut at `MAX_FORMATS` (32); pairs beyond the cut are not offered to the planner. [read from source: `composition-drm/src/lib.rs` `parse_in_formats` and the capability probe] |
| Backend | What the hardware does with each modifier is [not measured]. |

### Alpha mode and premultiplication

Alpha is carried by the *layer* (`Layer::blend`, `Layer::alpha`), not by the
buffer. `BufferInfo` has no alpha-mode field. A buffer in `ARGB8888` can be
shown as `Opaque`, `Premultiplied` or `Coverage` depending on the layer that
uses it. [read from source: `types.rs`]

| Question | Answer |
| --- | --- |
| Where | `planner::static_reasons`. Rule: `blend_free = layer.blend == Opaque && info.format.is_known_opaque()`. If not `blend_free`, the plane must set the layer's bit in `PlaneCaps::blend_modes` (`BlendMode::mask`), else `RejectReasons::BLEND`. [read from source] |
| Stage | Planning. [read from source] |
| Caller gets | `RejectReasons::BLEND` inside `PlanError::NoPlane`. The constant plane alpha (`Layer::alpha != ALPHA_OPAQUE`) is checked separately against `PlaneCaps::plane_alpha` and reports `RejectReasons::ALPHA`. [read from source] |
| Consequences of the rule | A known-opaque format with `Opaque` blend needs no plane support. An *unknown* fourcc with `Opaque` blend is treated as possibly carrying alpha and does need `Opaque` in the plane's mask. `Premultiplied` or `Coverage` on an opaque format such as XRGB8888 still needs plane support: the rule is not "the format has no alpha so any blend is free". [read from source: `PixelFormat::is_known_opaque` doc comment and `static_reasons`] |
| Not checked | Whether the pixel data matches the declared mode. Nothing inspects pixels, so an `ARGB8888` buffer whose colour channels are not multiplied but is submitted as `Premultiplied` is accepted. Premultiplication is a promise by the producer. [read from source: no pixel access anywhere in the core; the core never receives a buffer pointer] (`BV-G6`) |
| Not checked | A mode that makes no sense for the format, for example `Coverage` on RGB565, is not refused as such; it is refused only if the plane lacks the mode. [read from source: `static_reasons`] |
| FFI | The FFI maps the blend byte with `blend_from`: 0, 1, 2 are the three modes, any other value makes the layer conversion fail, so the call returns an invalid-argument status before the engine sees it. [read from source: `composition-ffi/src/lib.rs` `blend_from`, `layer_from`] |
| Backend | DRM writes the `pixel blend mode` property from `values[layer.blend as usize]`; with an opaque format and no matching enum value it leaves the property unset. If a plane has no such property, DRM reports only `Premultiplied` as supported. [read from source: `composition-drm/src/lib.rs`] |
| Backend | Whether the display hardware then blends as premultiplied or coverage for a given plane is [not measured]. |
| Composition target | `AdviseOptions::compose` (`ComposeTarget`) has its own `format`, `modifier` and `blend`; the same `static_reasons` rule judges the composed buffer. [read from source: `advise.rs`] |

### Pitch (stride) and its alignment

| Question | Answer |
| --- | --- |
| Where in the core | Nowhere. `BufferInfo` has no pitch, so no core function can compare a pitch with `width * bpp` or with an alignment. [read from source: `types.rs`] (`BV-G1`) |
| Where in the DRM backend | `DmabufPlane::pitch` (and `offset`) is supplied by the caller to `import_dmabuf` and copied into `ImportedBuffer::pitches`. The code does not compare it with the width or any alignment; it is passed to `add_planar_framebuffer`, so the kernel is the only validator. [read from source: `composition-drm/src/lib.rs`] (`BV-G2`) |
| Stage | Import (kernel `ADDFB2` through the `drm` crate). Not planning, not `TEST_ONLY`. [inferred: `add_planar_framebuffer` is called inside `import_dmabuf`] |
| Caller gets | A failed `import_dmabuf` returns `io::Error` carrying the errno the kernel returned. No `BufferId` is stored. [read from source: `insert_buffer` is called only after `framebuffer?` succeeds] |
| `create_dumb_buffer` | The pitch is chosen by the kernel allocator and read back with `Buffer::pitch`; the caller does not choose it. Only RGB565 and the four 32-bit RGB formats are accepted, linear only. [read from source] |
| Alignment | Required pitch alignment is a property of the platform's display controller and is not listed in any capability field. [read from source: `PlaneCaps` has no alignment field] What the controllers require is [not measured]. |
| Fake backend | `composition-fake` has no import function and no pitch. [read from source: `composition-fake/src/lib.rs`] |
| FFI | `ce_buffer_info` (as used by `ce_register_buffer`) carries width, height, format, modifier; no pitch. [read from source: `composition-ffi/src/lib.rs`] |

### Offset

Same as pitch: the core has no offset. DRM copies `DmabufPlane::offset` into
`ImportedBuffer::offsets` and leaves validation to the kernel. Offset past
the end of the dma-buf, or misaligned, is not checked by this repository.
[read from source: `import_dmabuf`] (`BV-G2`)

### Buffer size against width × height × bpp

| Question | Answer |
| --- | --- |
| Where | Not checked by the core or the DRM backend. The core has no byte size; the backend never queries the dma-buf length. [read from source] (`BV-G3`) |
| Dumb buffers | Size follows from the kernel allocation for `(width, height, bpp)`, so the question does not arise for them. [inferred] |
| Imported buffers | Whether the dma-buf is large enough for `offset + pitch * height` is left to the kernel's framebuffer creation. Whether a given driver checks it is [not measured]. |
| What is checked | Only the *source rectangle* against the *pixel size*: see "Source rectangle" below. [read from source] |

### Plane count and memory layout

| Question | Answer |
| --- | --- |
| Where in the core | Nowhere. A buffer is one `BufferId` with one format and modifier. [read from source: `types.rs`] (`BV-G4`) |
| DRM import | `import_dmabuf` requires one to four planes (`planes.is_empty() || planes.len() > 4` is `InvalidInput`). It does not check that the count matches the fourcc: a 3-plane `YU12` given one plane, or an `XRGB8888` given two, is passed to the kernel. [read from source] |
| Handles | Each plane's fd is converted to a GEM handle; handles are de-duplicated and closed exactly once, whether or not creation succeeds. [read from source] |
| Layout of YUV | The planner only classifies YUV formats for resource groups. It does not know chroma subsampling, so it does not check that source rectangles are aligned to it. [read from source: `traits_of`] (`BV-G1`) |
| Shared memory | That the memory behind a `BufferId` is stable, not resized by the producer after import, and visible to the display engine is a producer responsibility with no check in this repository. [inferred] Cache and DMA visibility questions are [not measured]; see `docs/mcu-memory-trust.md` when it exists. |

### Source rectangle, destination, clipping and rotation (where they bear on layout)

| Property | Where and stage | Caller gets |
| --- | --- | --- |
| Source empty, or outside the buffer's pixel size | `plan_into`, frame validation: `layer.source.is_empty() || !layer.source.fits_within(info.size)`. `fits_within` uses `i64`, so large values cannot overflow. [read from source] | `PlanError::InvalidSource { layer }` |
| Destination empty | `plan_into`, frame validation. [read from source] | `PlanError::InvalidDestination { layer }` |
| Unknown buffer id | `plan_into`, first per-layer check. [read from source] | `PlanError::UnknownBuffer { layer, buffer }` |
| Layer entirely off the output | `clip_to_output` returns `None`; the layer takes no plane and its buffer is not tied up. [read from source] | no error |
| Layer partly off the output | `clip_to_output` shrinks source and destination. With `Normal`, `FlipH`, `FlipV` the cut must map to whole source pixels (checked in `i128`); a cut that does not is refused. Rotated layers are never clipped. [read from source] | `PlanError::CannotClip { layer }` |
| Source larger than the plane accepts | `static_reasons`: `plane.max_source` against the *clipped* source size. [read from source] | `RejectReasons::SOURCE_SIZE` |
| Scaling beyond limits | `static_reasons`; rotation by 90 or 270 swaps source axes before the ratio check. [read from source] | `RejectReasons::SCALING` |
| Transform the plane lacks | `static_reasons` against `PlaneCaps::transforms`. [read from source] | `RejectReasons::TRANSFORM` |
| Source rectangle aligned to a tile or to chroma blocks | Not checked. [read from source] (`BV-G4`) | none |

The layer checks run in the order above for each layer in frame order, and
the first failing layer ends validation. [read from source: loop in
`plan_into`] `InvalidSource` is therefore checked against the *registered*
size, not against anything the producer has actually drawn. [inferred]

Whether the kernel accepts rotation together with a given modifier is [not
measured]. The DRM backend does not report rotation capabilities
(module comment), so the planner will not place a rotated layer on a DRM
plane. [read from source: `composition-drm/src/lib.rs` module comment; inferred for the planner consequence]

## Content readiness is not content validity

A buffer passes `Presentation::check_submit_with` only if it is not writable
(the producer called `finish_write` or `finish_write_pending`) and has no
failed or pending readiness token, except pending tokens on a backend that
waits for readiness itself. The error is `PresentError::BufferNotReady`.
[read from source: `presentation.rs` `check_submit_with`]

This gates *when* a buffer may be shown. It says nothing about whether its
format, pitch or alpha mode are right. [inferred]

## Summary of stages

| Property | Frame validation | Planning (`static_reasons`) | Backend `TEST_ONLY` | Import / commit |
| --- | --- | --- | --- | --- |
| Fourcc | no | yes (`FORMAT`) [read from source] | kernel decides [not measured] | DRM: fourcc known to `drm` crate, kernel `ADDFB2` [read from source] |
| Modifier | no | yes (`FORMAT`) [read from source] | kernel decides [not measured] | DRM: needs `AddFB2Modifiers` [read from source] |
| Premultiplication | no | mode support only (`BLEND`) [read from source] | kernel decides [not measured] | property written, pixels not inspected [read from source] |
| Plane alpha | no | yes (`ALPHA`) [read from source] | kernel decides [not measured] | scaled to the property range [read from source] |
| Pitch | no | no [read from source] | kernel decides [not measured] | kernel `ADDFB2` only [read from source] |
| Offset | no | no [read from source] | kernel decides [not measured] | kernel `ADDFB2` only [read from source] |
| Byte size | no | no [read from source] | kernel decides [not measured] | kernel `ADDFB2` only [read from source] |
| Plane count | no | no [read from source] | kernel decides [not measured] | DRM: 1..4 only [read from source] |
| Source rectangle | yes (`InvalidSource`) [read from source] | `SOURCE_SIZE`, `SCALING` [read from source] | kernel decides [not measured] | n/a |
| Clipping, rotation | `CannotClip` [read from source] | `TRANSFORM` [read from source] | kernel decides [not measured] | n/a |

## Gaps for the coverage audit

| Id | Gap | Where it would be closed |
| --- | --- | --- |
| BV-G1 | The core cannot reject an unknown fourcc, a zero-size buffer, or chroma-alignment violations at registration or planning. [read from source] | `BufferInfo` has no field for them; a check would be new API. |
| BV-G2 | Pitch and offset are not validated in this repository; the kernel is the only validator, and only at DRM import. [read from source] | Backend import path, device only. |
| BV-G3 | No check of dma-buf length against `offset + pitch * height`. [read from source] | Backend import path. |
| BV-G4 | Plane count is not matched to the fourcc; source alignment to tiles or chroma is not checked. [read from source] | Backend import path and planner. |
| BV-G5 | A modifier mismatch and a format mismatch both report `RejectReasons::FORMAT`. [read from source] | Would need a new reason bit. |
| BV-G6 | Premultiplication is a producer promise; only mode support is checked. [read from source] | Cannot be checked without reading pixels. |
| BV-G7 | The fake backend has no import path, so host tests cannot exercise pitch, offset or plane-count rules; they can exercise only format, modifier, blend and source-rectangle rules through `PlaneCaps` and `BufferInfo`. [read from source: `composition-fake/src/lib.rs`] | Host tests are limited to the planner rules. |
| BV-G8 | What the kernel and the display hardware accept for each of the above is not measured. | Needs hardware. |

The rows that host tests can cover today are the ones this note marks as
checked by the planner: format, modifier, blend and plane-alpha support,
source rectangle, clipping, scaling, transform and `max_source`. [inferred]
