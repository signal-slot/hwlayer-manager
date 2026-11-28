/* SPDX-License-Identifier: Apache-2.0 */
/*
 * A minimal C consumer of the advisory planner. It calls ce_advise once on
 * a host, with no engine, no check callback and no hardware: what it prints
 * is advice, not a measurement.
 *
 * The capability table mirrors one output of the observed i.MX95 DPU capture
 * (docs/imx95-probe-2026-11-28.txt, 2026-11-28): the LVDS output (crtc 39,
 * 1280x800 at 59.993 Hz), the primary plane 31 and one overlay plane 51,
 * zpos 0..=5 mutable, plane alpha, blend modes none/premultiplied/coverage,
 * scaling not claimed, and one of each plane's 13 reported formats (XR24 and
 * AR24). The scaling limits and shared hardware units of
 * DriverProfile::Imx95Dpu are not transcribed here: they are read from
 * driver source, not measured.
 *
 * The scene is one 1280x800 XR24 background and one 128x128 AR24 sprite at
 * z_order 1. The advice says where each layer goes and whether the caller
 * must compose any layers into a buffer of its own.
 *
 * Exit status: 0 when ce_advise returns CE_OK, 1 on anything else.
 */
#include "composition_engine.h"

#include <stdio.h>
#include <string.h>

enum { OUT = 39, PRIMARY = 31, OVERLAY = 51 };

static ce_capabilities caps;

static void make_caps(void)
{
	memset(&caps, 0, sizeof(caps));
	caps.output_count = 1;
	caps.outputs[0] = (ce_output_caps){ .id = OUT, .width = 1280, .height = 800,
					    .refresh_mhz = 59993 };
	caps.plane_count = 2;

	caps.planes[0] = (ce_plane_caps){
		.id = PRIMARY, .kind = CE_PLANE_PRIMARY, .outputs = 1,
		.format_count = 1,
		.zpos_min = 0, .zpos_max = 5, .zpos_mutable = 1,
		.plane_alpha = 1,
		.blend_modes = (1u << CE_BLEND_OPAQUE) | (1u << CE_BLEND_PREMULTIPLIED) |
			       (1u << CE_BLEND_COVERAGE),
		.transforms = 1u << CE_TRANSFORM_NORMAL,
	};
	caps.planes[0].formats[0] = (ce_format){ CE_MODIFIER_LINEAR, CE_FORMAT_XRGB8888 };

	caps.planes[1] = (ce_plane_caps){
		.id = OVERLAY, .kind = CE_PLANE_OVERLAY, .outputs = 1,
		.format_count = 1,
		.zpos_min = 0, .zpos_max = 5, .zpos_mutable = 1,
		.plane_alpha = 1,
		.blend_modes = (1u << CE_BLEND_OPAQUE) | (1u << CE_BLEND_PREMULTIPLIED) |
			       (1u << CE_BLEND_COVERAGE),
		.transforms = 1u << CE_TRANSFORM_NORMAL,
	};
	caps.planes[1].formats[0] = (ce_format){ CE_MODIFIER_LINEAR, CE_FORMAT_ARGB8888 };
}

/* Buffer 1: the 1280x800 background; 2: the 128x128 sprite. */
static const ce_buffer_entry buffers[] = {
	{ 1, { CE_MODIFIER_LINEAR, 1280, 800, CE_FORMAT_XRGB8888 } },
	{ 2, { CE_MODIFIER_LINEAR, 128, 128, CE_FORMAT_ARGB8888 } },
};

static ce_layer layer(uint32_t buffer, uint32_t w, uint32_t h, int32_t x, int32_t z, uint8_t blend)
{
	return (ce_layer){
		.buffer = buffer,
		.source = { 0, 0, w, h },
		.destination = { x, 0, w, h },
		.z_order = z,
		.alpha = CE_ALPHA_OPAQUE,
		.blend = blend,
		.transform = CE_TRANSFORM_NORMAL,
	};
}

static const char *status_name(ce_status status)
{
	switch (status) {
	case CE_OK:
		return "CE_OK";
	case CE_ERR_INVALID_ARGUMENT:
		return "CE_ERR_INVALID_ARGUMENT";
	case CE_ERR_UNKNOWN_OUTPUT:
		return "CE_ERR_UNKNOWN_OUTPUT";
	case CE_ERR_TOO_MANY_LAYERS:
		return "CE_ERR_TOO_MANY_LAYERS";
	case CE_ERR_UNKNOWN_BUFFER:
		return "CE_ERR_UNKNOWN_BUFFER";
	case CE_ERR_NO_COMPOSE_PLANE:
		return "CE_ERR_NO_COMPOSE_PLANE";
	case CE_ERR_BACKEND_REJECTED:
		return "CE_ERR_BACKEND_REJECTED";
	case CE_ERR_SEARCH_LIMIT:
		return "CE_ERR_SEARCH_LIMIT";
	default:
		return "other";
	}
}

static const char *placement_name(uint8_t placement)
{
	switch (placement) {
	case CE_PLACE_PLANE:
		return "plane";
	case CE_PLACE_COMPOSE:
		return "compose";
	case CE_PLACE_HIDDEN:
		return "hidden";
	default:
		return "unknown";
	}
}

static const char *blocker_name(uint8_t blocker)
{
	switch (blocker) {
	case CE_BLOCKER_NONE:
		return "none";
	case CE_BLOCKER_STATIC:
		return "static";
	case CE_BLOCKER_COMBINATION:
		return "combination";
	case CE_BLOCKER_BACKEND:
		return "backend";
	case CE_BLOCKER_CLIP:
		return "clip";
	case CE_BLOCKER_BUDGET:
		return "budget";
	default:
		return "unknown";
	}
}

static void print_rect(const char *name, const ce_rect *rect)
{
	printf(" %s=%d,%d %ux%u", name, rect->x, rect->y, rect->width, rect->height);
}

static void print_assignment(const ce_assignment *assignment)
{
	printf("plane=%u plane_index=%u zpos=%d", assignment->plane, assignment->plane_index,
	       assignment->zpos);
	print_rect("source", &assignment->source);
	print_rect("destination", &assignment->destination);
}

int main(void)
{
	if (!CE_ABI_CHECK() || !CE_ABI_CHECK_ADVISE()) {
		fprintf(stderr, "header and library disagree on structure sizes\n");
		return 1;
	}

	make_caps();
	ce_layer layers[2] = { layer(1, 1280, 800, 0, 0, CE_BLEND_OPAQUE),
			       layer(2, 128, 128, 64, 1, CE_BLEND_PREMULTIPLIED) };
	ce_frame frame = { layers, 2, OUT };

	ce_advise_options options;
	memset(&options, 0, sizeof(options));
	options.compose = (ce_compose_target){ .modifier = CE_MODIFIER_LINEAR,
					       .format = CE_FORMAT_XRGB8888,
					       .blend = CE_BLEND_OPAQUE,
					       .enabled = 1 };

	ce_advice advice;
	ce_error_info info;
	ce_status status = ce_advise(&caps, buffers, 2, &frame, &options, NULL, NULL, &advice, &info);

	printf("status: %s (%d)\n", status_name(status), status);
	if (status != CE_OK) {
		printf("info: layer=%u reasons=0x%x buffer=%u\n", info.layer, info.reasons,
		       info.buffer);
		return 1;
	}

	printf("layer_count: %u\n", advice.layer_count);
	for (uint32_t i = 0; i < advice.layer_count; i++) {
		const ce_layer_advice *entry = &advice.layers[i];
		printf("layer %u: placement=%s blocker=%s", i, placement_name(entry->placement),
		       blocker_name(entry->blocker));
		if (entry->placement == CE_PLACE_PLANE) {
			printf(" ");
			print_assignment(&entry->assignment);
		}
		if (entry->blocker == CE_BLOCKER_STATIC) {
			printf(" reasons=0x%x", entry->reasons);
		}
		printf("\n");
	}

	if (advice.has_compose) {
		printf("compose: run=%u..%u ", advice.compose_low, advice.compose_high);
		print_assignment(&advice.compose);
		printf(" format=XR24\n");
	} else {
		printf("compose: none\n");
	}
	return 0;
}
