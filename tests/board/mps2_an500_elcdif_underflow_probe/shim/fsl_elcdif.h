/*
 * Stands in for hal_nxp's fsl_elcdif.h when
 * ../rt1170_elcdif_underflow_probe/src/main.c is built for mps2/an500. Offsets
 * and bits are those of hal_nxp's devices/RT/RT1170/periph/PERI_LCDIF.h (Zephyr
 * v4.5.0), only as far as the source and ../sim/sim_elcdif.c use them. The
 * register block is plain RAM.
 *
 * The source stores to CTRL1_SET directly, which RAM does not react to. So the
 * name CTRL1 is a macro that first lets the simulation act on such a store, then
 * reads the register. The injection therefore takes effect at the first read of
 * CTRL1 after it, which in the source is the next statement.
 */
#ifndef EMU_FSL_ELCDIF_H
#define EMU_FSL_ELCDIF_H

#include <stddef.h>
#include <stdint.h>

#include <zephyr/toolchain.h>

typedef struct {
	uint32_t reserved_0[4];
	volatile uint32_t ctrl1_ram[1]; /* 0x10, CTRL1 */
	volatile uint32_t CTRL1_SET;    /* 0x14 */
	uint32_t reserved_1[10];
	volatile uint32_t CUR_BUF; /* 0x40 */
	uint32_t reserved_2[3];
	volatile uint32_t NEXT_BUF; /* 0x50 */
} LCDIF_Type;

BUILD_ASSERT(offsetof(LCDIF_Type, ctrl1_ram) == 0x10 && offsetof(LCDIF_Type, CTRL1_SET) == 0x14 &&
	     offsetof(LCDIF_Type, CUR_BUF) == 0x40 && offsetof(LCDIF_Type, NEXT_BUF) == 0x50);

/* Acts on a store to CTRL1_SET, if there was one. Returns 0, the index. */
uint32_t emu_ctrl1_sync(void);
#define CTRL1 ctrl1_ram[emu_ctrl1_sync()]

#define LCDIF_CTRL1_VSYNC_EDGE_IRQ_MASK        0x100u
#define LCDIF_CTRL1_CUR_FRAME_DONE_IRQ_MASK    0x200u
#define LCDIF_CTRL1_UNDERFLOW_IRQ_MASK         0x400u
#define LCDIF_CTRL1_VSYNC_EDGE_IRQ_EN_MASK     0x1000u
#define LCDIF_CTRL1_CUR_FRAME_DONE_IRQ_EN_MASK 0x2000u
#define LCDIF_CTRL1_UNDERFLOW_IRQ_EN_MASK      0x4000u
#define LCDIF_CTRL1_SET_UNDERFLOW_IRQ_MASK     0x400u

#endif /* EMU_FSL_ELCDIF_H */
