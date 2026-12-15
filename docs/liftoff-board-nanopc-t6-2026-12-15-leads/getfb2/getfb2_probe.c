// SPDX-License-Identifier: MIT
/*
 * GETFB2 side check of docs/liftoff-board-nanopc-t6-2026-12-15-leads.md (part 3).
 * A session artefact, not a repository tool.
 *
 * Opens the DRM card, makes one small linear XR24 dumb buffer, adds a framebuffer
 * for it with drmModeAddFB2 and flags 0 (as driver_real does for every buffer),
 * reads it back with drmModeGetFB2 (DRM_IOCTL_MODE_GETFB2, the call libliftoff's
 * layer_cache_fb_info makes) and prints whether the reply carries
 * DRM_MODE_FB_MODIFIERS and which modifier. Then removes the framebuffer, closes
 * the GEM handles GETFB2 returned, destroys the dumb buffer and closes the card.
 * It sets no client capability and makes no atomic or legacy commit: nothing is
 * shown, no plane or CRTC is touched.
 *
 * Build: the static aarch64 cross compiler of build-liftoff-aarch64.sh with the same
 * libdrm-2.4.123 objects (see ../session.sh, phase build-probe).
 *
 *   getfb2_probe /dev/dri/cardN
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <inttypes.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

#include <drm.h>
#include <drm_fourcc.h>
#include <xf86drm.h>
#include <xf86drmMode.h>

#define W 64
#define H 64

int main(int argc, char **argv)
{
	if (argc != 2) {
		fprintf(stderr, "usage: getfb2_probe /dev/dri/cardN\n");
		return 2;
	}
	int fd = open(argv[1], O_RDWR | O_CLOEXEC);
	if (fd < 0) {
		printf("open: %s\n", strerror(errno));
		return 1;
	}
	int rc = 1;
	uint64_t cap = 0;
	if (drmGetCap(fd, DRM_CAP_ADDFB2_MODIFIERS, &cap) == 0)
		printf("cap DRM_CAP_ADDFB2_MODIFIERS=%" PRIu64 "\n", cap);
	else
		printf("cap DRM_CAP_ADDFB2_MODIFIERS: %s\n", strerror(errno));

	struct drm_mode_create_dumb cd = { .width = W, .height = H, .bpp = 32 };
	if (drmIoctl(fd, DRM_IOCTL_MODE_CREATE_DUMB, &cd) != 0) {
		printf("create_dumb: %s\n", strerror(errno));
		close(fd);
		return 1;
	}
	printf("dumb %ux%u bpp=32 pitch=%u size=%llu\n", W, H, cd.pitch,
	       (unsigned long long)cd.size);

	uint32_t handles[4] = { cd.handle }, pitches[4] = { cd.pitch }, offsets[4] = { 0 };
	uint32_t fb = 0;
	if (drmModeAddFB2(fd, W, H, DRM_FORMAT_XRGB8888, handles, pitches, offsets, &fb, 0) != 0) {
		printf("addfb2 (flags 0): %s\n", strerror(errno));
		goto destroy;
	}
	printf("addfb2 flags=0 format=XR24 ok\n");

	drmModeFB2Ptr f = drmModeGetFB2(fd, fb);
	if (!f) {
		printf("getfb2: %s\n", strerror(errno));
	} else {
		printf("getfb2 %ux%u pixel_format=0x%08" PRIx32 " flags=0x%" PRIx32 "\n", f->width,
		       f->height, f->pixel_format, f->flags);
		printf("getfb2 flags & DRM_MODE_FB_MODIFIERS = %s\n",
		       (f->flags & DRM_MODE_FB_MODIFIERS) ? "set" : "not set");
		printf("getfb2 modifier=0x%016" PRIx64 "\n", f->modifier);
		printf("getfb2 pitches[0]=%u offsets[0]=%u\n", f->pitches[0], f->offsets[0]);
		/* GETFB2 hands out new GEM handles; close each distinct one that is not ours. */
		for (int i = 0; i < 4; i++) {
			uint32_t h = f->handles[i];
			int dup = (h == 0 || h == cd.handle);
			for (int j = 0; j < i && !dup; j++)
				dup = (f->handles[j] == h);
			if (!dup) {
				struct drm_gem_close gc = { .handle = h };
				drmIoctl(fd, DRM_IOCTL_GEM_CLOSE, &gc);
			}
		}
		drmModeFreeFB2(f);
		rc = 0;
	}
	if (drmModeRmFB(fd, fb) != 0)
		printf("rmfb: %s\n", strerror(errno));
	else
		printf("rmfb ok\n");
destroy:;
	struct drm_mode_destroy_dumb dd = { .handle = cd.handle };
	if (drmIoctl(fd, DRM_IOCTL_MODE_DESTROY_DUMB, &dd) != 0)
		printf("destroy_dumb: %s\n", strerror(errno));
	else
		printf("destroy_dumb ok\n");
	close(fd);
	printf("probe exit %d\n", rc);
	return rc;
}
