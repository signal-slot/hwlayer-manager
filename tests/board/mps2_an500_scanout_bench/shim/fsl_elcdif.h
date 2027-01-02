/*
 * Stands in for hal_nxp's fsl_elcdif.h when ../rt1170_scanout_bench/src/main.c
 * is built for mps2/an500. Offsets and bits are those of hal_nxp's
 * devices/RT/RT1170/periph/PERI_LCDIF.h (Zephyr v4.5.0), only as far as the
 * source and ../sim/sim_elcdif.c use them. The register block is plain RAM.
 *
 * The source stores to CTRL_CLR directly, which RAM does not react to. So that
 * name is a macro that also starts a 1 us timer of the simulation, which then
 * acts on the store. The functions call the simulation.
 */
#ifndef EMU_FSL_ELCDIF_H
#define EMU_FSL_ELCDIF_H

#include <stddef.h>
#include <stdint.h>

#include <zephyr/toolchain.h>

typedef struct {
	volatile uint32_t CTRL; /* 0x00 */
	uint32_t reserved_0[1];
	volatile uint32_t ctrl_clr_ram[1]; /* 0x08, CTRL_CLR */
	uint32_t reserved_1[1];
	volatile uint32_t CTRL1; /* 0x10 */
	uint32_t reserved_2[3];
	volatile uint32_t CTRL2; /* 0x20 */
	uint32_t reserved_3[7];
	volatile uint32_t CUR_BUF; /* 0x40 */
	uint32_t reserved_4[3];
	volatile uint32_t NEXT_BUF; /* 0x50 */
	uint32_t reserved_5[23];
	volatile uint32_t VDCTRL4; /* 0xB0 */
	uint32_t reserved_6[59];
	volatile uint32_t CRC_STAT; /* 0x1A0 */
	uint32_t reserved_7[3];
	volatile uint32_t STAT; /* 0x1B0 */
} LCDIF_Type;

BUILD_ASSERT(offsetof(LCDIF_Type, ctrl_clr_ram) == 0x08 && offsetof(LCDIF_Type, CTRL1) == 0x10 &&
	     offsetof(LCDIF_Type, CTRL2) == 0x20 && offsetof(LCDIF_Type, CUR_BUF) == 0x40 &&
	     offsetof(LCDIF_Type, NEXT_BUF) == 0x50 && offsetof(LCDIF_Type, VDCTRL4) == 0xB0 &&
	     offsetof(LCDIF_Type, CRC_STAT) == 0x1A0 && offsetof(LCDIF_Type, STAT) == 0x1B0);

/* Starts the timer. Returns 0, the index. */
uint32_t emu_ctrl_clr_touched(void);
#define CTRL_CLR ctrl_clr_ram[emu_ctrl_clr_touched()]

#define LCDIF_CTRL_RUN_MASK         0x1u
#define LCDIF_CTRL_DOTCLK_MODE_MASK 0x20000u

enum _elcdif_interrupt_enable {
	kELCDIF_VsyncEdgeInterruptEnable = 0x1000,
	kELCDIF_CurFrameDoneInterruptEnable = 0x2000,
	kELCDIF_TxFifoUnderflowInterruptEnable = 0x4000,
	kELCDIF_BusMasterErrorInterruptEnable = 0x4000000,
};

enum _elcdif_interrupt_flags {
	kELCDIF_VsyncEdge = 0x100,
	kELCDIF_CurFrameDone = 0x200,
	kELCDIF_TxFifoUnderflow = 0x400,
	kELCDIF_BusMasterError = 0x2000000,
};

void ELCDIF_RgbModeStart(LCDIF_Type *base);
void ELCDIF_EnableInterrupts(LCDIF_Type *base, uint32_t mask);
void ELCDIF_ClearInterruptStatus(LCDIF_Type *base, uint32_t mask);

static inline uint32_t ELCDIF_GetInterruptStatus(const LCDIF_Type *base)
{
	return base->CTRL1 & (kELCDIF_VsyncEdge | kELCDIF_CurFrameDone | kELCDIF_TxFifoUnderflow |
			      kELCDIF_BusMasterError);
}

static inline void ELCDIF_SetNextBufferAddr(LCDIF_Type *base, uint32_t addr)
{
	base->NEXT_BUF = addr;
}

static inline uint32_t ELCDIF_GetCrcValue(const LCDIF_Type *base)
{
	return base->CRC_STAT;
}

#endif /* EMU_FSL_ELCDIF_H */
