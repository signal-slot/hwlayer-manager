// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 Signal Slot, Inc.
//! The C entry points and the structs they share with the shims.
//!
//! Every struct here has a twin in `include/yakogl_drivers.h`; the numbers
//! below are pinned on both sides (`const` asserts here, `_Static_assert`s
//! there), so a field moved on one side stops the build of either. All values
//! crossing are integers or pointers: this code runs where the FP registers
//! may not be touched.
//!
//! Conventions: `cfg` points into the device's `config` (devicetree values,
//! read only), `data` into its `data` (mutable state, one per instance, no
//! statics anywhere), `env` at the shim's `YdEnv`. Errors are negative
//! errno. The shim serialises calls on one instance.

pub use am62p::*;
pub use sn65dsi8x::*;

mod am62p;

mod sn65dsi8x {
    use crate::env::YdEnv;
    use crate::ip::sn65dsi8x::{Board, Bridge, Mode};
    use core::mem::{offset_of, size_of};

    pub const FLAG_LVDS_24BPP: u32 = 1 << 0;
    pub const FLAG_FORMAT1: u32 = 1 << 1;
    pub const FLAG_TERM_100_OHM: u32 = 1 << 2;
    pub const FLAG_HS_NEG: u32 = 1 << 3;
    pub const FLAG_VS_NEG: u32 = 1 << 4;
    pub const FLAG_DE_NEG: u32 = 1 << 5;
    pub const FLAG_HAS_EN: u32 = 1 << 6;
    pub const FLAG_HAS_RESET: u32 = 1 << 7;

    /// `struct yd_sn65dsi8x_config`: from the devicetree.
    #[repr(C)]
    pub struct YdSn65dsi8xConfig {
        /// `YD_SN65DSI8X_*` flags.
        pub flags: u32,
        /// DSI data lanes (`data-lanes`).
        pub lanes: u32,
    }

    /// `struct yd_sn65dsi8x_mode`: the video mode, from the devicetree or
    /// from the display controller that calls the bridge.
    #[repr(C)]
    pub struct YdSn65dsi8xMode {
        pub pixel_clock_hz: u32,
        pub hactive: u16,
        pub vactive: u16,
        pub hsync: u16,
        pub vsync: u16,
        pub hbp: u16,
        pub vbp: u16,
        pub hfp: u16,
        pub vfp: u16,
    }

    /// `struct yd_sn65dsi8x_data`: per instance, what the last start found.
    #[repr(C)]
    pub struct YdSn65dsi8xData {
        /// CSR 0x00..0x08.
        pub id: [u8; 9],
        /// LVDS_CLK_RANGE (0x0A bits 3:1).
        pub lvds_clk_range: u8,
        /// CHA_DSI_CLK_RANGE (0x12).
        pub dsi_clk_range: u8,
        /// DSI_CLK_DIVIDER as written (0x0B bits 7:3): the divide minus one.
        pub dsi_clk_div: u8,
        /// 0x18 as owned by the driver (polarities, 24 bpp, format 1).
        pub lvds_fmt: u8,
        /// IRQ_STAT after the last link check.
        pub irq_stat: u8,
        /// 1 while started (start succeeded, no stop since).
        pub started: u8,
        /// ID reads the last start needed.
        pub id_tries: u8,
        pub dsi_clk_khz: u32,
        pub lvds_clk_khz: u32,
    }

    const _: () = assert!(size_of::<YdSn65dsi8xConfig>() == 8);
    const _: () = assert!(offset_of!(YdSn65dsi8xConfig, flags) == 0);
    const _: () = assert!(offset_of!(YdSn65dsi8xConfig, lanes) == 4);
    const _: () = assert!(size_of::<YdSn65dsi8xMode>() == 20);
    const _: () = assert!(offset_of!(YdSn65dsi8xMode, hactive) == 4);
    const _: () = assert!(offset_of!(YdSn65dsi8xMode, vfp) == 18);
    const _: () = assert!(size_of::<YdSn65dsi8xData>() == 24);
    const _: () = assert!(offset_of!(YdSn65dsi8xData, lvds_clk_range) == 9);
    const _: () = assert!(offset_of!(YdSn65dsi8xData, irq_stat) == 13);
    const _: () = assert!(offset_of!(YdSn65dsi8xData, id_tries) == 15);
    const _: () = assert!(offset_of!(YdSn65dsi8xData, dsi_clk_khz) == 16);
    const _: () = assert!(offset_of!(YdSn65dsi8xData, lvds_clk_khz) == 20);

    fn board(cfg: &YdSn65dsi8xConfig) -> Board {
        let f = |bit| cfg.flags & bit != 0;
        Board {
            lanes: cfg.lanes.min(255) as u8,
            lvds_24bpp: f(FLAG_LVDS_24BPP),
            format1: f(FLAG_FORMAT1),
            term_100_ohm: f(FLAG_TERM_100_OHM),
            hs_neg: f(FLAG_HS_NEG),
            vs_neg: f(FLAG_VS_NEG),
            de_neg: f(FLAG_DE_NEG),
            has_en: f(FLAG_HAS_EN),
            has_reset: f(FLAG_HAS_RESET),
        }
    }

    fn mode(m: &YdSn65dsi8xMode) -> Mode {
        Mode {
            pixel_clock_hz: m.pixel_clock_hz,
            hactive: m.hactive,
            vactive: m.vactive,
            hsync: m.hsync,
            vsync: m.vsync,
            hbp: m.hbp,
            vbp: m.vbp,
            hfp: m.hfp,
            vfp: m.vfp,
        }
    }

    pub(crate) fn start(
        env: &impl crate::env::Env,
        cfg: &YdSn65dsi8xConfig,
        data: &mut YdSn65dsi8xData,
        m: &YdSn65dsi8xMode,
        lane_rate_hz: u32,
    ) -> i32 {
        data.started = 0;
        match Bridge::new(env).start(&board(cfg), &mode(m), lane_rate_hz) {
            Ok(s) => {
                data.id = s.id;
                data.lvds_clk_range = s.plan.lvds_clk_range;
                data.dsi_clk_range = s.plan.dsi_clk_range;
                data.dsi_clk_div = s.plan.divider - 1;
                data.lvds_fmt = s.plan.lvds_fmt;
                data.id_tries = s.id_tries.min(255) as u8;
                data.dsi_clk_khz = s.plan.dsi_clk_hz / 1000;
                data.lvds_clk_khz = s.plan.lvds_clk_hz / 1000;
                data.started = 1;
                0
            }
            Err(e) => e,
        }
    }

    /// Init seq 3-7 of the data sheet (see ip::sn65dsi8x): EN cycle, ID,
    /// CSRs, PLL, soft reset. `lane_rate_hz` is the DSI bit rate per lane, 0
    /// to derive it from the pixel clock.
    ///
    /// # Safety
    /// `cfg`, `data`, `env`, `mode` valid for the call; calls on one instance
    /// serialised by the shim.
    #[no_mangle]
    pub unsafe extern "C" fn yd_sn65dsi8x_start(
        cfg: *const YdSn65dsi8xConfig,
        data: *mut YdSn65dsi8xData,
        env: *const YdEnv,
        mode: *const YdSn65dsi8xMode,
        lane_rate_hz: u32,
    ) -> i32 {
        // SAFETY: the caller's contract.
        unsafe { start(&*env, &*cfg, &mut *data, &*mode, lane_rate_hz) }
    }

    /// After the video started: clear IRQ_STAT, read it 1 ms later. Returns
    /// what is still set (0..=255), or a negative errno.
    ///
    /// # Safety
    /// As [`yd_sn65dsi8x_start`].
    #[no_mangle]
    pub unsafe extern "C" fn yd_sn65dsi8x_check_link(data: *mut YdSn65dsi8xData, env: *const YdEnv) -> i32 {
        // SAFETY: the caller's contract.
        let (data, env) = unsafe { (&mut *data, &*env) };
        match Bridge::new(env).check_link() {
            Ok(st) => {
                data.irq_stat = st;
                i32::from(st)
            }
            Err(e) => e,
        }
    }

    /// EN low for the reset time.
    ///
    /// # Safety
    /// As [`yd_sn65dsi8x_start`].
    #[no_mangle]
    pub unsafe extern "C" fn yd_sn65dsi8x_stop(
        cfg: *const YdSn65dsi8xConfig,
        data: *mut YdSn65dsi8xData,
        env: *const YdEnv,
    ) -> i32 {
        // SAFETY: the caller's contract.
        let (cfg, data, env) = unsafe { (&*cfg, &mut *data, &*env) };
        data.started = 0;
        match Bridge::new(env).stop(&board(cfg)) {
            Ok(()) => 0,
            Err(e) => e,
        }
    }

    /// IRQ_STAT (0xE5) as it stands, read only (0..=255), or a negative
    /// errno when the part does not answer.
    ///
    /// # Safety
    /// `env` valid for the call.
    #[no_mangle]
    pub unsafe extern "C" fn yd_sn65dsi8x_irq_stat(env: *const YdEnv) -> i32 {
        // SAFETY: the caller's contract.
        match Bridge::new(unsafe { &*env }).irq_stat() {
            Ok(v) => i32::from(v),
            Err(e) => e,
        }
    }

    /// The part's health bits (ip::sn65dsi8x::health), from reads only.
    ///
    /// # Safety
    /// `env` valid for the call.
    #[no_mangle]
    pub unsafe extern "C" fn yd_sn65dsi8x_health(env: *const YdEnv) -> u32 {
        // SAFETY: the caller's contract.
        Bridge::new(unsafe { &*env }).health()
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::ip::sn65dsi8x::csr;
        use crate::model::BridgeModel;

        #[test]
        fn start_through_the_c_structs_fills_data() {
            let m = BridgeModel::new();
            let cfg = YdSn65dsi8xConfig { flags: FLAG_LVDS_24BPP | FLAG_HAS_EN, lanes: 4 };
            let mode = YdSn65dsi8xMode {
                pixel_clock_hz: 69_300_000,
                hactive: 1280,
                vactive: 800,
                hsync: 24,
                vsync: 8,
                hbp: 64,
                vbp: 24,
                hfp: 36,
                vfp: 8,
            };
            let mut d = YdSn65dsi8xData {
                id: [0; 9],
                lvds_clk_range: 0,
                dsi_clk_range: 0,
                dsi_clk_div: 0,
                lvds_fmt: 0,
                irq_stat: 0xff,
                started: 0,
                id_tries: 0,
                dsi_clk_khz: 0,
                lvds_clk_khz: 0,
            };
            assert_eq!(start(&m, &cfg, &mut d, &mode, 426_600_000), 0);
            assert_eq!(d.id, csr::ID_BYTES);
            assert_eq!((d.lvds_clk_range, d.dsi_clk_range, d.dsi_clk_div, d.lvds_fmt), (2, 42, 2, 0x08));
            assert_eq!((d.dsi_clk_khz, d.lvds_clk_khz, d.started, d.id_tries), (213_300, 71_100, 1, 1));
            assert_eq!(m.reg(csr::CLK_DIV), 2 << 3);
            // a bad mode leaves `started` clear
            let bad = YdSn65dsi8xMode { pixel_clock_hz: 0, ..mode };
            assert!(start(&m, &cfg, &mut d, &bad, 0) < 0);
            assert_eq!(d.started, 0);
        }
    }
}
