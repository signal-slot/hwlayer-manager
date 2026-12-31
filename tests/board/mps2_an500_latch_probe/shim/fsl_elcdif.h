/*
 * Stands in for hal_nxp's fsl_elcdif.h when ../rt1170_latch_probe/src/main.c is
 * built for mps2/an500. Offsets and bits are those of hal_nxp's
 * devices/RT/RT1170/periph/PERI_LCDIF.h (Zephyr v4.5.0), only as far as the
 * source and ../sim/sim_elcdif.c use them. The register block is plain RAM.
 *
 * Reads are plain register reads, as in the original. A write that hardware
 * reacts to (NEXT_BUF, CTRL1_SET, CTRL1_CLR) goes to ../sim/sim_elcdif.c.
 */
#ifndef EMU_FSL_ELCDIF_H
#define EMU_FSL_ELCDIF_H

#include <stddef.h>
#include <stdint.h>

#include <zephyr/toolchain.h>

typedef struct {
	uint32_t reserved_0[4];
	volatile uint32_t CTRL1; /* 0x10 */
	uint32_t reserved_1[11];
	volatile uint32_t CUR_BUF; /* 0x40 */
	uint32_t reserved_2[3];
	volatile uint32_t NEXT_BUF; /* 0x50 */
	uint32_t reserved_3[83];
	volatile uint32_t CRC_STAT; /* 0x1A0 */
} LCDIF_Type;

BUILD_ASSERT(offsetof(LCDIF_Type, CTRL1) == 0x10 && offsetof(LCDIF_Type, CUR_BUF) == 0x40 &&
	     offsetof(LCDIF_Type, NEXT_BUF) == 0x50 && offsetof(LCDIF_Type, CRC_STAT) == 0x1A0);

enum _elcdif_interrupt_enable {
	kELCDIF_VsyncEdgeInterruptEnable = 0x1000,
	kELCDIF_CurFrameDoneInterruptEnable = 0x2000,
	kELCDIF_TxFifoUnderflowInterruptEnable = 0x4000,
};

enum _elcdif_interrupt_flags {
	kELCDIF_VsyncEdge = 0x100,
	kELCDIF_CurFrameDone = 0x200,
	kELCDIF_TxFifoUnderflow = 0x400,
};

#define EMU_ELCDIF_FLAGS     0x700u
#define EMU_ELCDIF_ENABLES   0x7000u
#define EMU_ELCDIF_EN_SHIFT  4 /* from a flag to its enable bit */

void ELCDIF_SetNextBufferAddr(LCDIF_Type *base, uint32_t bufferAddr);
void ELCDIF_EnableInterrupts(LCDIF_Type *base, uint32_t mask);
void ELCDIF_DisableInterrupts(LCDIF_Type *base, uint32_t mask);
void ELCDIF_ClearInterruptStatus(LCDIF_Type *base, uint32_t mask);

static inline uint32_t ELCDIF_GetInterruptStatus(const LCDIF_Type *base)
{
	return base->CTRL1 & EMU_ELCDIF_FLAGS;
}

static inline uint32_t ELCDIF_GetCrcValue(const LCDIF_Type *base)
{
	return base->CRC_STAT;
}

#endif /* EMU_FSL_ELCDIF_H */
