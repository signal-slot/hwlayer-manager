/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * Ring variant only (-DM3_A53_RINGS=ON, README.md "Ring variant"): the
 * section .m3_shared, 64 KiB aligned, in the M3_SHARED region of
 * rings.overlay. Its only content is the object m3_shared of
 * src/rings_main.c. NOLOAD: the R5F writes the header itself at boot.
 */
.m3_shared (NOLOAD) : ALIGN(65536)
{
	KEEP(*(.m3_shared))
} > M3_SHARED
