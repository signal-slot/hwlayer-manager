/*
 * EMULATION SHIM, force-included after emu_core_shim.h: a write-back D-cache
 * for the two destination buffers of the unchanged RT1170 sync bench.
 *
 * QEMU has no D-cache. Its maintenance registers do nothing, so "invalidate
 * without a clean" loses nothing and the source's control would (rightly)
 * report "same". Here each destination gets a second copy, "memory", and the
 * bytes that the CPU and the CRC use are "the cache":
 *
 *   clean (range or all)   copies whole lines from the destination to "memory"
 *   invalidate (range)     copies whole lines from "memory" to the destination
 *
 * The model never evicts a line, so a line that a clean misses is always lost
 * at the next invalidate: stricter than any real cache, and like none.
 * Zephyr's own call is made first in every case, and its error is returned.
 *
 * The macros below expand inside the source, where sdram_dst and ocram_dst
 * are in scope. THIS IS NOT A MODEL OF THE RT1170'S CACHE, and the time these
 * copies take is meaningless.
 */
#ifndef EMU_DCACHE_MODEL_H
#define EMU_DCACHE_MODEL_H

#if defined(CONFIG_EMU_SHIM_DCACHE)

#include <zephyr/cache.h>
#include <zephyr/devicetree.h>
#include <zephyr/linker/devicetree_regions.h>
#include <zephyr/linker/section_tags.h>
#include <zephyr/sys/util.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

#define EMU_LINE         32u
#define EMU_SDRAM_BYTES  (1920u * 1080u * 4u)
#define EMU_OCRAM_BYTES  (256u * 256u * 4u)
/* No region has room for the whole copy of the SDRAM destination. */
#define EMU_SDRAM_PART_A MB(6)

#define EMU_COPY_SECTION Z_GENERIC_SECTION(LINKER_DT_NODE_REGION_NAME(DT_NODELABEL(emu_copy)))
static uint8_t emu_sdram_a[EMU_SDRAM_PART_A] __noinit __aligned(32);
static uint8_t emu_sdram_b[EMU_SDRAM_BYTES - EMU_SDRAM_PART_A] EMU_COPY_SECTION __aligned(32);
static uint8_t emu_ocram[EMU_OCRAM_BYTES] EMU_COPY_SECTION __aligned(32);

/* Copies [off, end) between a buffer and one part of its "memory", which
 * holds [base, base + size) of the buffer. */
static inline void emu_copy_part(uint8_t *buf, uint8_t *part, size_t base, size_t size, size_t off,
				 size_t end, bool clean)
{
	size_t from = MAX(off, base);
	size_t to = MIN(end, base + size);

	if (from >= to) {
		return;
	}
	if (clean) {
		memcpy(part + (from - base), buf + from, to - from);
	} else {
		memcpy(buf + from, part + (from - base), to - from);
	}
}

/* Applies a clean or an invalidate of [addr, addr + size) to the lines of the
 * two destinations that it touches. */
static inline void emu_maintain(uint8_t *sdram, uint8_t *ocram, const void *addr, size_t size,
				bool clean)
{
	uintptr_t start = ROUND_DOWN((uintptr_t)addr, EMU_LINE);
	uintptr_t end = ROUND_UP((uintptr_t)addr + size, EMU_LINE);
	uintptr_t s = (uintptr_t)sdram, o = (uintptr_t)ocram;

	if (size == 0) {
		return;
	}
	if (start < s + EMU_SDRAM_BYTES && end > s) {
		size_t from = MAX(start, s) - s;
		size_t to = MIN(end, s + EMU_SDRAM_BYTES) - s;

		emu_copy_part(sdram, emu_sdram_a, 0, sizeof(emu_sdram_a), from, to, clean);
		emu_copy_part(sdram, emu_sdram_b, sizeof(emu_sdram_a), sizeof(emu_sdram_b), from,
			      to, clean);
	}
	if (start < o + EMU_OCRAM_BYTES && end > o) {
		emu_copy_part(ocram, emu_ocram, 0, sizeof(emu_ocram), MAX(start, o) - o,
			      MIN(end, o + EMU_OCRAM_BYTES) - o, clean);
	}
}

static inline int emu_maintain_all(int rc, uint8_t *sdram, uint8_t *ocram)
{
	if (rc == 0) {
		emu_maintain(sdram, ocram, sdram, EMU_SDRAM_BYTES, true);
		emu_maintain(sdram, ocram, ocram, EMU_OCRAM_BYTES, true);
	}
	return rc;
}

static inline int emu_maintain_range(int rc, uint8_t *sdram, uint8_t *ocram, const void *addr,
				     size_t size, bool clean)
{
	if (rc == 0) {
		emu_maintain(sdram, ocram, addr, size, clean);
	}
	return rc;
}

/* A macro's own name is not expanded again inside it: the inner call is
 * Zephyr's function. */
#define EMU_SIZES_OK                                                                               \
	(sizeof(sdram_dst) == EMU_SDRAM_BYTES && sizeof(ocram_dst) == EMU_OCRAM_BYTES)
#define EMU_DST                                                                                    \
	(uint8_t *)sdram_dst + ZERO_OR_COMPILE_ERROR(EMU_SIZES_OK), (uint8_t *)ocram_dst
#define sys_cache_data_flush_all() emu_maintain_all(sys_cache_data_flush_all(), EMU_DST)
#define sys_cache_data_flush_and_invd_all()                                                        \
	emu_maintain_all(sys_cache_data_flush_and_invd_all(), EMU_DST)
#define sys_cache_data_flush_range(addr, size)                                                     \
	emu_maintain_range(sys_cache_data_flush_range(addr, size), EMU_DST, addr, size, true)
#define sys_cache_data_invd_range(addr, size)                                                      \
	emu_maintain_range(sys_cache_data_invd_range(addr, size), EMU_DST, addr, size, false)

#endif /* CONFIG_EMU_SHIM_DCACHE */

#endif /* EMU_DCACHE_MODEL_H */
