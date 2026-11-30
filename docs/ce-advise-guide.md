# `ce_advise` usage guide for C consumers

Sources: `crates/composition-ffi/include/composition_engine.h`,
`crates/composition-ffi/src/lib.rs`, `crates/composition-ffi/tests/`.
Nothing here was compiled or run. Any timing or footprint figure: not measured.

## 1. What `ce_advise` is

`ce_advise` is the C entry point of the advisory planner. It wraps the Rust
function `composition_core::advise`: given the display controller's
capabilities, a buffer table and one frame, it says which layers go on which
planes and which contiguous run of layers the caller should compose itself
into one buffer. It is stateless (nothing is remembered between calls) and
advisory (it commits nothing). Tag: read from source (2026-11-29).

## 2. Signature and types

Copied from the header; field comments are the header's wording.

```c
ce_status ce_advise(const ce_capabilities *caps, const ce_buffer_entry *buffers,
		    size_t buffer_count, const ce_frame *frame, const ce_advise_options *options,
		    ce_status (*check)(void *ctx, const ce_frame *frame,
				       const ce_assignment *assignments, size_t count),
		    void *ctx, ce_advice *advice, ce_error_info *info);
```

Inputs (all `repr(C)` in the Rust crate, plain structs in the header):

- `ce_capabilities`: what the controller can do ("report only what really
  works"). Fields `planes[CE_MAX_PLANES]`, `outputs[CE_MAX_OUTPUTS]`,
  `groups[CE_MAX_RESOURCE_GROUPS]`, their three counts, and `replace_pending`
  (nonzero if a commit may replace one not latched yet).
  - `ce_plane_caps`: `formats`/`format_count` (`ce_format`: `modifier`,
    `format`), `id`, `outputs` (bit mask over the outputs), `max_upscale` and
    `max_downscale` (16.16 fixed point, used if `can_scale`),
    `max_source_width`/`max_source_height` (0: unlimited), `zpos_min`,
    `zpos_max` (`zpos_min` is the fixed position if `!zpos_mutable`), `kind`
    (`CE_PLANE_*`), `can_scale`, `plane_alpha`, `blend_modes` (mask
    `1 << CE_BLEND_*`), `transforms` (mask `1 << CE_TRANSFORM_*`),
    `zpos_mutable`, `full_output_only`.
  - `ce_output_caps`: `id`, `width`, `height`, `refresh_mhz` (0: unknown).
  - `ce_resource_group`: `planes` (mask), `consumers` (`CE_TRAIT_*`),
    `capacity`: a resource shared by planes.
- `ce_buffer_entry`: `buffer` id and `info` (`ce_buffer_info`: `modifier`,
  `width`, `height`, `format`): the caller's own metadata table. The first
  entry of an id wins; buffers need not be ready.
- `ce_frame`: `layers`, `layer_count`, `output`. "The complete content of one
  output. No layers blanks it." `ce_layer`: `buffer`, `source` (buffer
  pixels), `destination` (output pixels, clipped to the output), `z_order`
  (larger is closer to the viewer), `alpha` (`CE_ALPHA_OPAQUE` for none),
  `blend` (`CE_BLEND_*`), `transform` (`CE_TRANSFORM_*`). `ce_rect`: `x`, `y`,
  `width`, `height`.
- `ce_advise_options`: `max_steps` (planner steps per candidate),
  `max_backend_checks` (check calls in total), `max_candidates` (candidate
  runs); 0 means the default for each. `compose` is a `ce_compose_target`:
  `modifier`, `format`, `blend` (the composed result against what is below),
  `enabled` (0: composition is not allowed).
- `check` / `ctx`: optional callback (may be NULL), called with each legal
  assignment; returns `CE_OK` to accept, `CE_ERR_BACKEND_REJECTED` to try
  another, anything else stops the call.

Outputs:

- `ce_advice`: `layers[CE_MAX_LAYERS]` (first `layer_count`, frame order),
  `compose` (valid if `has_compose`; its `layer` is `CE_COMPOSE_LAYER`),
  `layer_count`, `compose_low`/`compose_high` (the composed run, inclusive, as
  stacking positions, bottom first; valid if `has_compose`), `has_compose`.
  - `ce_layer_advice`: `assignment` (valid if `placement == CE_PLACE_PLANE`),
    `reasons` (`CE_REJECT_*`, for `CE_BLOCKER_STATIC`), `placement`
    (`CE_PLACE_PLANE`, `CE_PLACE_COMPOSE`, `CE_PLACE_HIDDEN`), `blocker`
    (`CE_BLOCKER_*`).
  - `ce_assignment`: `layer`, `plane` (`ce_plane_caps.id`), `plane_index`,
    `zpos`, `source`, `destination` (after clipping: program these).
- `ce_error_info`: `status`, `layer` (layer index), `reasons`
  (`CE_REJECT_*`, for `CE_ERR_NO_PLANE`), `buffer` (buffer id), `platform`
  (backend code).

`CE_ABI_CHECK_ADVISE()` compares structure sizes at start-up.

## 3. Minimal call sequence

One layer on one output, composition allowed. `caps` is assumed filled from
what the controller reports; the header has no helper for it.

```c
ce_capabilities caps;            /* fill planes, outputs and their counts */
ce_buffer_entry buffers[1] = {
	{ .buffer = 1, .info = { .modifier = CE_MODIFIER_LINEAR, .width = 640,
				 .height = 480, .format = CE_FORMAT_XRGB8888 } },
};
ce_layer layer = {
	.buffer = 1,
	.source = { 0, 0, 640, 480 },
	.destination = { 0, 0, 640, 480 },
	.z_order = 0,
	.alpha = CE_ALPHA_OPAQUE,
	.blend = CE_BLEND_OPAQUE,
	.transform = CE_TRANSFORM_NORMAL,
};
ce_frame frame = { .layers = &layer, .layer_count = 1, .output = 0 };
ce_advise_options options = { 0 };       /* 0: default limits */
options.compose.enabled = 1;
options.compose.format = CE_FORMAT_XRGB8888;
options.compose.modifier = CE_MODIFIER_LINEAR;
options.compose.blend = CE_BLEND_OPAQUE;

ce_advice advice;
ce_error_info info;
if (!CE_ABI_CHECK_ADVISE())
	return -1;                       /* header and library disagree */
ce_status st = ce_advise(&caps, buffers, 1, &frame, &options, NULL, NULL, &advice, &info);
if (st != CE_OK) {
	/* advice untouched; info.layer / info.reasons say more */
	return st;
}
for (uint32_t i = 0; i < advice.layer_count; i++) {
	if (advice.layers[i].placement == CE_PLACE_PLANE)
		/* program advice.layers[i].assignment */;
	else if (advice.layers[i].placement == CE_PLACE_COMPOSE)
		/* draw it into your composition buffer; advice.layers[i].blocker says why */;
}
if (advice.has_compose)
	/* advice.compose is the plane for the buffer; run advice.compose_low..high */;
```

## 4. Error and limit behaviour

As the source shows it (header comment and `ce_advise` in `lib.rs`):

- Success is `CE_OK` (0) and `*advice` is written in full. Every failure is
  negative; `*advice` is not written and `*info`, if not NULL, is filled
  (`info->status` equals the return value).
- `caps`, `frame`, `options` and `advice` NULL: `CE_ERR_INVALID_ARGUMENT`.
  `buffers` NULL with `buffer_count > 0`, or a count too large to be a valid
  slice: `CE_ERR_INVALID_ARGUMENT`. `frame->layers` NULL with
  `layer_count > 0`: `CE_ERR_INVALID_ARGUMENT`. `info` NULL is allowed; the
  status is still returned. `check` NULL means every legal assignment is
  accepted.
- `frame->layer_count > CE_MAX_LAYERS` (16): `CE_ERR_TOO_MANY_LAYERS`.
  `layer_count == 0` is not rejected by the argument checks (a blank frame).
- A layer the library cannot convert, or an out-of-range `compose.blend` when
  `compose.enabled != 0`: `CE_ERR_INVALID_ARGUMENT`; for a layer,
  `info->layer` holds its index.
- Errors from the planner map to codes such as `CE_ERR_UNKNOWN_OUTPUT`,
  `CE_ERR_UNKNOWN_BUFFER`, `CE_ERR_NO_PLANE`, `CE_ERR_SEARCH_LIMIT`,
  `CE_ERR_CANNOT_CLIP`; `CE_ERR_NO_COMPOSE_PLANE` means not even the
  composition target alone fits a plane (`info->reasons` says why, 0 if
  `check` refused it). With `compose.enabled == 0`, a frame that does not fit
  is still `CE_OK`: every layer is `CE_PLACE_COMPOSE` and `has_compose` is 0.
- A `check` return other than `CE_OK` or `CE_ERR_BACKEND_REJECTED` stops the
  call with that error ("reported as by `ce_present`").
- Unknown profiles: `ce_advise` takes no profile argument, only `caps`. The
  source for this item names no profile in the C interface, so there is no
  "unknown profile" error to report. `DriverProfile` data reaches the call
  only as the `caps` the caller builds (see `advise_profiles.rs`).
- Where the source is silent: the exact cases that raise `CE_ERR_SEARCH_LIMIT`
  for given `max_*` values, what the default limits are numerically, and any
  timing or stack cost beyond the header's "about the size of
  `ce_capabilities`": not measured.
- Threads. The `ce_advise` header comment says "Thread-safety: not specified"
  (read from source, 2026-11-30); the file header says the engine (the
  `ce_engine` object, not `ce_advise`) is not thread safe. The test
  `crates/composition-ffi/tests/advise_threads.rs` runs `ce_advise` from
  several host threads at once on one fixed scene, each with its own output
  structures, and compares every result with a single-threaded call. That
  shows only that such calls were re-entrant in that test on the host; it is
  not a stated guarantee, and sharing one `ce_advice` between threads or a
  `check` callback that is not itself thread safe is outside it. Treat
  thread safety as not specified until
  [wp5-api-stability.md](wp5-api-stability.md) or the header says otherwise.

## See also

- [advisory-planner-design.md](advisory-planner-design.md)
- [wp5-proposal.md](wp5-proposal.md)
- [examples/c/](../examples/c/): a minimal C program calling `ce_advise`
- [c-advise-example-run.md](c-advise-example-run.md): host record of building
  and running that example
- [wp5-api-stability.md](wp5-api-stability.md): API/ABI stability statement
- [driver-profile-table.md](driver-profile-table.md): `DriverProfile`
  capability data as a table
