/*
 * Stands in for hal_nxp's fsl_lcdifv2.h, for
 * ../rt1170_lcdifv2_latch_probe/src/main.c and for Zephyr's
 * drivers/display/display_mcux_lcdifv2.c. Only what those two use. The register
 * block is plain RAM. From hal_nxp (Zephyr v4.5.0), under mcux/mcux-sdk-ng:
 * - offsets and bits: devices/RT/RT1170/periph/PERI_LCDIFV2.h:167-196, :401,
 *   :465-481, :705-710;
 * - functions: drivers/lcdifv2/fsl_lcdifv2.h:352-417 and :462-538.
 *
 * Reads are plain register reads, as in the original. A write that hardware
 * reacts to goes to ../sim/sim_lcdifv2.c.
 */
#ifndef EMU_FSL_LCDIFV2_H
#define EMU_FSL_LCDIFV2_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#include <zephyr/toolchain.h>

typedef struct {
	uint32_t reserved_0[4];
	volatile uint32_t DISP_PARA; /* 0x10 */
	uint32_t reserved_1[3];
	struct {
		volatile uint32_t INT_STATUS; /* 0x20 */
		volatile uint32_t INT_ENABLE;
		uint32_t reserved[2];
	} INT[2];
	uint32_t reserved_2[112];
	struct {
		volatile uint32_t CTRLDESCL1; /* 0x200 */
		volatile uint32_t CTRLDESCL2;
		volatile uint32_t CTRLDESCL3;
		volatile uint32_t CTRLDESCL4; /* 0x20C: buffer address */
		volatile uint32_t CTRLDESCL5; /* 0x210 */
		uint32_t reserved[11];
	} LAYER[8];
} LCDIFV2_Type;

BUILD_ASSERT(offsetof(LCDIFV2_Type, DISP_PARA) == 0x10 &&
	     offsetof(LCDIFV2_Type, INT[0].INT_STATUS) == 0x20 &&
	     offsetof(LCDIFV2_Type, INT[1].INT_ENABLE) == 0x34 &&
	     offsetof(LCDIFV2_Type, LAYER[0].CTRLDESCL4) == 0x20C &&
	     offsetof(LCDIFV2_Type, LAYER[1].CTRLDESCL5) == 0x250);

#define LCDIFV2_DISP_PARA_DISP_ON_MASK          0x80000000u
#define LCDIFV2_INT_STATUS_VS_BLANK_MASK        0x4u
#define LCDIFV2_CTRLDESCL5_SHADOW_LOAD_EN_MASK  0x40000000u
#define LCDIFV2_CTRLDESCL5_EN_MASK              0x80000000u

enum _lcdifv2_interrupt {
	kLCDIFV2_VerticalBlankingInterrupt = 1u << 2,
	kLCDIFV2_VsyncEdgeInterrupt = 1u << 0,
};

/* What the driver configures once at init. The simulation takes the timing from
 * the devicetree and ignores all of it; the values are not the HAL's. */
enum {
	kLCDIFV2_VsyncActiveLow = 0,
	kLCDIFV2_HsyncActiveLow = 0,
	kLCDIFV2_DataEnableActiveHigh = 0,
	kLCDIFV2_DriveDataOnFallingClkEdge = 0,
	kLCDIFV2_VsyncActiveHigh = 1,
	kLCDIFV2_HsyncActiveHigh = 2,
	kLCDIFV2_DataEnableActiveLow = 4,
	kLCDIFV2_DriveDataOnRisingClkEdge = 8,
	kLCDIFV2_LineOrderRGB = 0,
};

typedef struct {
	uint16_t panelWidth, panelHeight;
	uint8_t hsw, hfp, hbp, vsw, vfp, vbp;
	uint32_t polarityFlags;
	int lineOrder;
} lcdifv2_display_config_t;

typedef enum {
	kLCDIFV2_PixelFormatRGB565,
	kLCDIFV2_PixelFormatRGB888,
	kLCDIFV2_PixelFormatARGB8888,
} lcdifv2_pixel_format_t;

typedef struct {
	uint16_t strideBytes;
	lcdifv2_pixel_format_t pixelFormat;
} lcdifv2_buffer_config_t;

static inline void LCDIFV2_SetDisplayConfig(LCDIFV2_Type *base,
					    const lcdifv2_display_config_t *config)
{
	ARG_UNUSED(base);
	ARG_UNUSED(config);
}

static inline void LCDIFV2_SetLayerBufferConfig(LCDIFV2_Type *base, uint8_t layer,
						const lcdifv2_buffer_config_t *config)
{
	ARG_UNUSED(base);
	ARG_UNUSED(layer);
	ARG_UNUSED(config);
}

static inline void LCDIFV2_SetLayerSize(LCDIFV2_Type *base, uint8_t layer, uint16_t width,
					uint16_t height)
{
	base->LAYER[layer].CTRLDESCL1 = ((uint32_t)height << 16) | width;
}

static inline void LCDIFV2_SetLayerOffset(LCDIFV2_Type *base, uint8_t layer, uint16_t x,
					  uint16_t y)
{
	base->LAYER[layer].CTRLDESCL2 = ((uint32_t)y << 16) | x;
}

static inline uint32_t LCDIFV2_GetInterruptStatus(LCDIFV2_Type *base, uint8_t domain)
{
	return base->INT[domain].INT_STATUS;
}

/* ../sim/sim_lcdifv2.c */
void LCDIFV2_Init(LCDIFV2_Type *base);
void LCDIFV2_EnableDisplay(LCDIFV2_Type *base, bool enable);
void LCDIFV2_EnableInterrupts(LCDIFV2_Type *base, uint8_t domain, uint32_t mask);
void LCDIFV2_DisableInterrupts(LCDIFV2_Type *base, uint8_t domain, uint32_t mask);
void LCDIFV2_ClearInterruptStatus(LCDIFV2_Type *base, uint8_t domain, uint32_t mask);
void LCDIFV2_SetLayerBufferAddr(LCDIFV2_Type *base, uint8_t layer, uint32_t addr);
void LCDIFV2_EnableLayer(LCDIFV2_Type *base, uint8_t layer, bool enable);
void LCDIFV2_TriggerLayerShadowLoad(LCDIFV2_Type *base, uint8_t layer);

#endif /* EMU_FSL_LCDIFV2_H */
