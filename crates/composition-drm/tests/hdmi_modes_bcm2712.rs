//! BCM2712 (Raspberry Pi 5) HDMI-A-1 connector modes against the HDMI limits
//! read from the vc4 source (HVS Q10).
//!
//! These are predictions, not measurements. `composition-drm` has no public
//! mode or pixel-clock check, so the table logic is tested locally: the
//! functions below mirror the refusal rules of `docs/bcm2712-hdmi-limits-source.md`
//! (read from source, raspberrypi/linux rpi-6.18.y 16ae2649, `vc4_hdmi.c` and
//! `vc4_hvs.c`):
//! - H1/H2: `.max_pixel_clock` is 600 MHz on both BCM2712 ports.
//! - H3, R1 case 2: `HDMI_14_MAX_TMDS_CLK` is 340 MHz; above it only with
//!   `vc5_hdmi_enable_hdmi_20`.
//! - R1 case 3: hdisplay > 3840, vdisplay >= 2160 and vrefresh >= 50 needs
//!   `vc5_hdmi_enable_4096by2160`.
//! - G1: those two flags come from the firmware's maximum core clock
//!   (>= 550 MHz and >= 600 MHz). The Pi 5 value is not known (G5), so every
//!   tier is checked.
//! - R3: interlaced modes with odd horizontal timings are refused by the
//!   encoder `atomic_check`. The recorded list holds no horizontal timings, so
//!   that rule is not applied to any recorded row (see `INTERLACED_ROW`).
//!
//! The TMDS rate is taken as the mode clock (8 bpc RGB, H5, inferred).
//!
//! Recorded rows: the 20 modes of HDMI-A-1 (pixel clock from `kmsprint -m`) in
//! `docs/vc4-hvs-session-rpi5-scale-2026-11-28.md`, section "Q10 (listed modes
//! part)", observed 2026-11-28 (host UTC), kernel `6.18.50+rpt-rpi-2712`. The
//! refresh column there is rounded to hundredths, so it is stored in
//! hundredths of a Hz. Size is from the same list. Rows 0/1, 7/8 and 17/18 are
//! duplicate entries in that list and are kept as listed.
//!
//! Measured rows: `MEASURED` holds the `mode_test` TEST_ONLY | ALLOW_MODESET
//! result of each of those 20 modes from
//! `docs/vc4-hvs-session-rpi5-modes-2026-11-28.md`, observed 2026-11-28 (host
//! UTC): 20 tested, 20 accepted, highest 148500 kHz. No prediction was
//! contradicted, so none was flipped. That session offered no 4K row (the
//! sink's EDID has none), so the 340/550/600 MHz gates stay untested on the
//! board.
//!
//! Left out: modes beyond the sink's EDID (never recorded) and odd-timing data
//! for the interlaced mode.

/// Firmware core-clock tier (G1): which HDMI gates are open.
#[derive(Clone, Copy, Debug)]
struct Gates {
    hdmi_20: bool,
    by2160: bool,
}

const BELOW_550: Gates = Gates {
    hdmi_20: false,
    by2160: false,
};
const FROM_550: Gates = Gates {
    hdmi_20: true,
    by2160: false,
};
const FROM_600: Gates = Gates {
    hdmi_20: true,
    by2160: true,
};

const MAX_PIXEL_CLOCK_HZ: u64 = 600_000_000;
const HDMI_14_MAX_TMDS_CLK_HZ: u64 = 340_000_000;

#[derive(Clone, Copy)]
struct Mode {
    /// Table row number in the source doc.
    row: u8,
    hdisplay: u32,
    vdisplay: u32,
    /// Refresh in hundredths of a Hz.
    vrefresh_centi: u32,
    clock_khz: u64,
    interlaced: bool,
}

const fn m(row: u8, h: u32, v: u32, r: u32, khz: u64, interlaced: bool) -> Mode {
    Mode {
        row,
        hdisplay: h,
        vdisplay: v,
        vrefresh_centi: r,
        clock_khz: khz,
        interlaced,
    }
}

/// Row 4 of the recorded list; its horizontal timings were not recorded.
const INTERLACED_ROW: u8 = 4;

/// Source: `docs/vc4-hvs-session-rpi5-scale-2026-11-28.md`, "Q10 (listed modes
/// part)", observed 2026-11-28.
const RECORDED: [Mode; 20] = [
    m(0, 1920, 1080, 6000, 148_500, false),
    m(1, 1920, 1080, 6000, 148_500, false),
    m(2, 1920, 1080, 5994, 148_352, false),
    m(3, 1920, 1080, 5000, 148_500, false),
    m(4, 1920, 1080, 5000, 74_250, true),
    m(5, 1280, 1024, 7502, 135_000, false),
    m(6, 1280, 1024, 6002, 108_000, false),
    m(7, 1280, 720, 6000, 74_250, false),
    m(8, 1280, 720, 6000, 74_250, false),
    m(9, 1280, 720, 5994, 74_176, false),
    m(10, 1280, 720, 5000, 74_250, false),
    m(11, 1024, 768, 7503, 78_750, false),
    m(12, 1024, 768, 6000, 65_000, false),
    m(13, 800, 600, 7500, 49_500, false),
    m(14, 800, 600, 6032, 40_000, false),
    m(15, 640, 480, 7500, 31_500, false),
    m(16, 640, 480, 6000, 25_200, false),
    m(17, 640, 480, 5994, 25_175, false),
    m(18, 640, 480, 5994, 25_175, false),
    m(19, 720, 400, 7008, 28_320, false),
];

/// Measured TEST_ONLY result per listed mode: (row, hdisplay, vdisplay,
/// refresh in whole Hz as printed by `mode_test`, clock kHz, accepted).
/// Source: `docs/vc4-hvs-session-rpi5-modes-2026-11-28.md`, observed 2026-11-28.
const MEASURED: [(u8, u32, u32, u32, u64, bool); 20] = [
    (0, 1920, 1080, 60, 148500, true),
    (1, 1920, 1080, 60, 148500, true),
    (2, 1920, 1080, 60, 148352, true),
    (3, 1920, 1080, 50, 148500, true),
    (4, 1920, 1080, 50, 74250, true),
    (5, 1280, 1024, 75, 135000, true),
    (6, 1280, 1024, 60, 108000, true),
    (7, 1280, 720, 60, 74250, true),
    (8, 1280, 720, 60, 74250, true),
    (9, 1280, 720, 60, 74176, true),
    (10, 1280, 720, 50, 74250, true),
    (11, 1024, 768, 75, 78750, true),
    (12, 1024, 768, 60, 65000, true),
    (13, 800, 600, 75, 49500, true),
    (14, 800, 600, 60, 40000, true),
    (15, 640, 480, 75, 31500, true),
    (16, 640, 480, 60, 25200, true),
    (17, 640, 480, 60, 25175, true),
    (18, 640, 480, 60, 25175, true),
    (19, 720, 400, 70, 28320, true),
];

#[derive(Debug, PartialEq, Eq)]
enum Verdict {
    Accepted,
    /// `MODE_CLOCK_HIGH` (R1): dropped from the list; TEST_ONLY predicted `-EINVAL` (R5).
    ClockHigh,
}

/// `vc4_hdmi_connector_clock_valid` as read in R1.
fn predict(mode: &Mode, gates: Gates) -> Verdict {
    let clock = mode.clock_khz * 1000;
    if clock > MAX_PIXEL_CLOCK_HZ {
        return Verdict::ClockHigh;
    }
    if !gates.hdmi_20 && clock > HDMI_14_MAX_TMDS_CLK_HZ {
        return Verdict::ClockHigh;
    }
    if !gates.by2160 && mode.hdisplay > 3840 && mode.vdisplay >= 2160 && mode.vrefresh_centi >= 5000
    {
        return Verdict::ClockHigh;
    }
    Verdict::Accepted
}

#[test]
fn table_is_the_recorded_twenty_modes() {
    assert_eq!(RECORDED.len(), 20);
    for (i, mode) in RECORDED.iter().enumerate() {
        assert_eq!(usize::from(mode.row), i);
    }
    let max = RECORDED.iter().map(|x| x.clock_khz).max().unwrap();
    // Highest recorded mode: 1920x1080@60, 148.5 MHz.
    assert_eq!(max, 148_500);
}

#[test]
fn every_recorded_mode_is_predicted_accepted_in_every_tier() {
    // All recorded clocks are far below 340 MHz, so no gate decides anything.
    for gates in [BELOW_550, FROM_550, FROM_600] {
        for mode in &RECORDED {
            assert_eq!(
                predict(mode, gates),
                Verdict::Accepted,
                "row {} {}x{} {} kHz, gates {:?}",
                mode.row,
                mode.hdisplay,
                mode.vdisplay,
                mode.clock_khz,
                gates
            );
        }
    }
}

#[test]
fn no_recorded_mode_is_predicted_refused() {
    let refused = RECORDED
        .iter()
        .filter(|x| predict(x, BELOW_550) == Verdict::ClockHigh)
        .count();
    assert_eq!(refused, 0);
}

#[test]
fn interlaced_row_is_not_judged_by_the_odd_timing_rule() {
    // R3 needs hsync/htotal parity, which the record lacks: the row is
    // accepted by the clock rule only, and the open point is explicit.
    let rows: Vec<&Mode> = RECORDED.iter().filter(|x| x.interlaced).collect();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].row, INTERLACED_ROW);
    assert_eq!(predict(rows[0], BELOW_550), Verdict::Accepted);
}

#[test]
fn measured_rows_match_the_recorded_modes() {
    for (row, h, v, hz, khz, _) in MEASURED {
        let r = &RECORDED[usize::from(row)];
        assert_eq!(
            (r.hdisplay, r.vdisplay, r.clock_khz),
            (h, v, khz),
            "row {row}"
        );
        assert_eq!((r.vrefresh_centi + 50) / 100, hz, "row {row}");
    }
}

#[test]
fn measured_results_agree_with_the_predictions() {
    // Observed 2026-11-28: tested=20 ok=20, highest_ok_clock=148500.
    assert_eq!(MEASURED.iter().filter(|x| x.5).count(), 20);
    assert_eq!(MEASURED.iter().map(|x| x.4).max(), Some(148_500));
    for (row, .., accepted) in MEASURED {
        let predicted = predict(&RECORDED[usize::from(row)], BELOW_550) == Verdict::Accepted;
        assert_eq!(predicted, accepted, "row {row}");
    }
}

// The cases below are NOT recorded rows. They are the standard CTA timings
// that the source rules (H1, R1, G4) draw their boundaries at, to test the
// rule logic itself. The sink never offered them.

#[test]
fn rule_logic_at_the_boundaries_synthetic() {
    // 3840x2160@30: 297 MHz, below 340 MHz, accepted in every tier.
    let uhd30 = m(100, 3840, 2160, 3000, 297_000, false);
    // 3840x2160@60: 594 MHz, needs the 550 MHz gate.
    let uhd60 = m(101, 3840, 2160, 6000, 594_000, false);
    // 4096x2160@60: 592.5 MHz, needs the 600 MHz gate too (R1 case 3).
    let dci60 = m(102, 4096, 2160, 6000, 592_500, false);
    // Above the 600 MHz per-port limit in any tier.
    let fast = m(103, 4096, 2160, 7500, 600_001, false);

    for gates in [BELOW_550, FROM_550, FROM_600] {
        assert_eq!(predict(&uhd30, gates), Verdict::Accepted);
    }
    assert_eq!(predict(&uhd60, BELOW_550), Verdict::ClockHigh);
    assert_eq!(predict(&uhd60, FROM_550), Verdict::Accepted);
    assert_eq!(predict(&uhd60, FROM_600), Verdict::Accepted);
    assert_eq!(predict(&dci60, BELOW_550), Verdict::ClockHigh);
    assert_eq!(predict(&dci60, FROM_550), Verdict::ClockHigh);
    assert_eq!(predict(&dci60, FROM_600), Verdict::Accepted);
    for gates in [BELOW_550, FROM_550, FROM_600] {
        assert_eq!(predict(&fast, gates), Verdict::ClockHigh);
    }
}
