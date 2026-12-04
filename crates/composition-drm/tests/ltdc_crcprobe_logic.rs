//! Host tests of the pure logic of the `ltdc_crcprobe` example: argument
//! parsing, the checkerboard and the five references, the alpha
//! predictions, the CRC-data and counter parsers and the late-frame count.

#![forbid(unsafe_code)]

#[path = "../examples/ltdc_crcprobe/logic.rs"]
mod logic;

use logic::*;

fn args(text: &str) -> Result<Options, String> {
    parse_args(text.split_whitespace().map(String::from))
}

#[test]
fn parses_the_session_command_lines() {
    let o = args("/dev/dri/card0 32 41 34 42").unwrap();
    assert_eq!(
        (o.crtc, o.connector, o.primary, o.overlay, o.third),
        (32, 41, 34, 42, None)
    );
    assert_eq!(o.mode, Mode::Alpha);
    assert!(!o.modeset);
    assert_eq!(o.hold_ms, DEFAULT_HOLD_MS);
    assert_eq!(o.crc_control, None);

    let o = args("/dev/dri/card0 32 41 34 42 scale").unwrap();
    assert_eq!(o.mode, Mode::Scale);

    let o = args("/dev/dri/card0 32 41 34 42 49 load 4 600 4").unwrap();
    assert_eq!(o.third, Some(49));
    assert_eq!(
        o.mode,
        Mode::Load {
            buffers: 4,
            frames: 600,
            factor: 4
        }
    );
}

#[test]
fn parses_the_options() {
    let o = args(
        "--crc-control auto /dev/dri/card0 32 41 34 42 49 scale --case h4-v4 --case h1-v1 \
         --modeset --hold-ms 900 --debugfs /d",
    )
    .unwrap();
    assert_eq!(o.crc_control.as_deref(), Some("auto"));
    assert_eq!(o.cases, ["h4-v4", "h1-v1"]);
    assert!(o.modeset);
    assert_eq!(o.hold_ms, 900);
    assert_eq!(o.debugfs.as_deref(), Some("/d"));
    assert!(o.wants("h4-v4") && !o.wants("h2-v4"));
    assert!(args("/dev/dri/card0 32 41 34 42")
        .unwrap()
        .wants("anything"));
}

#[test]
fn refuses_bad_command_lines() {
    for bad in [
        "",
        "/dev/dri/card0 32 41 34",
        "/dev/dri/card0 x 41 34 42",
        "/dev/dri/card0 32 41 34 42 bogus",
        "/dev/dri/card0 32 41 34 42 load 4 600 4",
        "/dev/dri/card0 32 41 34 42 49 load 4 600",
        "/dev/dri/card0 32 41 34 42 49 load 0 600 4",
        "/dev/dri/card0 32 41 34 42 49 load 65 600 4",
        "/dev/dri/card0 32 41 34 42 49 load 4 1 4",
        "/dev/dri/card0 32 41 34 42 49 load 4 600 0",
        "/dev/dri/card0 32 41 34 42 49 load 4 600 4 --case h4-v4",
        "/dev/dri/card0 32 41 34 34",
        "/dev/dri/card0 32 41 34 42 34 scale",
        "/dev/dri/card0 32 41 34 42 scale --case red80-a80-plane-ffff",
        "/dev/dri/card0 32 41 34 42 --case h4-v4",
        "/dev/dri/card0 32 41 34 42 --crc-control ../x",
        "/dev/dri/card0 32 41 34 42 --hold-ms",
        "/dev/dri/card0 32 41 34 42 --frobnicate",
    ] {
        let result = args(bad);
        assert!(result.is_err(), "{bad:?} was accepted: {result:?}");
    }
    assert_eq!(args("--help"), Err(String::new()));
    assert!(args("/dev/dri/card0 32 41 34 42 --case red00-a00-plane-ffff").is_ok());
}

#[test]
fn finds_the_debugfs_directory() {
    assert_eq!(debugfs_dir_for("/dev/dri/card0"), "/sys/kernel/debug/dri/0");
    assert_eq!(debugfs_dir_for("/dev/dri/card1"), "/sys/kernel/debug/dri/1");
    assert_eq!(
        debugfs_dir_for("/dev/dri/renderD128"),
        "/sys/kernel/debug/dri/0"
    );
    assert_eq!(debugfs_dir_for("card"), "/sys/kernel/debug/dri/0");
}

/// The prediction table of the session note (Q2), row by row.
#[test]
fn predictions_match_the_session_table() {
    let rows = [
        // (cs, a, plane alpha, straight, premultiplied)
        (0x80, 0x80, 0xffff, 0x4f, 0x8f),
        (0x80, 0x80, 0x8000, 0x37, 0x57),
        (0xff, 0xff, 0x8000, 0x8f, 0x8f),
        (0xff, 0x80, 0xffff, 0x8f, 0xff),
        (0x40, 0x40, 0xffff, 0x27, 0x57),
        (0x00, 0x00, 0xffff, 0x20, 0x20),
    ];
    for (cs, a, pa, straight, premultiplied) in rows {
        assert_eq!(
            predict_straight(cs, a, pa, BACKGROUND),
            straight,
            "{cs:#x} {a:#x} {pa:#x}"
        );
        assert_eq!(
            predict_premultiplied(cs, a, pa, BACKGROUND),
            premultiplied,
            "{cs:#x} {a:#x} {pa:#x}"
        );
    }
}

#[test]
fn alpha_tests_are_the_third_run() {
    let names: Vec<&str> = ALPHA_TESTS.iter().map(|t| t.name).collect();
    assert_eq!(
        names,
        [
            "red80-a80-plane-ffff",
            "green80-a80-plane-ffff",
            "red80-a80-plane-8000",
            "redff-aff-plane-8000",
            "redff-a80-plane-ffff",
            "red40-a40-plane-ffff",
            "red00-a00-plane-ffff",
        ]
    );
    assert_eq!(stored_text(ALPHA_TESTS[0].rgba), "#800000a80");
    assert_eq!(stored_text(ALPHA_TESTS[1].rgba), "#008000a80");
    assert_eq!(ALPHA_TESTS[1].channel(), 0x80);
    assert_eq!(ALPHA_TESTS[6].channel(), 0);
}

#[test]
fn table_summary_and_lookup() {
    let table: Vec<(u8, [u32; 2])> = (0..=255u8)
        .map(|v| (v, [u32::from(v) * 7 + 1, u32::from(v) * 7 + 1]))
        .collect();
    let s = table_summary(&table);
    assert_eq!(
        table_line(&s),
        "TABLE refs=256 distinct_crcs=256 collisions=0 unstable=0"
    );
    assert_eq!(table_lookup(&table, 0x4f * 7 + 1), Some(0x4f));
    assert_eq!(table_lookup(&table, 3), None);

    let shared = [(1, [9, 9]), (2, [9, 8]), (3, [5, 5])];
    let s = table_summary(&shared);
    assert_eq!((s.refs, s.distinct, s.collisions, s.unstable), (3, 2, 1, 1));
    assert_eq!(
        table_lookup(&shared, 9),
        None,
        "a shared CRC gives no value"
    );
    assert_eq!(table_lookup(&shared, 5), Some(3));
}

#[test]
fn scale_cases_are_the_session_cases() {
    let cases: Vec<(&str, (u32, u32))> = SCALE_CASES.iter().map(|c| (c.name, c.src)).collect();
    assert_eq!(
        cases,
        [
            ("h4-v4", (240, 135)),
            ("h4-v2", (240, 270)),
            ("h2-v4", (480, 135)),
            ("h1.5-v1.5", (640, 360)),
            ("h3-v3", (320, 180)),
            ("h1-v1", (960, 540)),
        ]
    );
    assert_eq!(SCALE_DST, (240, 135, 960, 540));
}

#[test]
fn checkerboard_is_single_pixel_red() {
    let c = checkerboard(3, 2);
    assert_eq!(c, [0xff, 0, 0xff, 0, 0xff, 0]);
    assert_eq!(checkerboard(0, 5), Vec::<u8>::new());
}

#[test]
fn one_to_one_references_are_the_source() {
    let src = checkerboard(16, 9);
    for kind in REFERENCES {
        assert_eq!(reference(kind, &src, 16, 9, 16, 9), src, "{}", kind.name());
    }
}

#[test]
fn nearest_references() {
    // 2x1 -> 4x1: floor sampling repeats each pixel.
    let src = [10, 20];
    assert_eq!(
        reference(Reference::Nearest, &src, 2, 1, 4, 1),
        [10, 10, 20, 20]
    );
    // 3x1 -> 2x1: floor takes 0 and 1, centre takes 0 and 2.
    let src = [10, 20, 30];
    assert_eq!(reference(Reference::Nearest, &src, 3, 1, 2, 1), [10, 20]);
    assert_eq!(
        reference(Reference::NearestCentre, &src, 3, 1, 2, 1),
        [10, 30]
    );
    // Swapped factors: the h axis uses the v ratio (1:1 here, clamped at
    // the right edge), the v axis the h ratio (1:2, so row 1 repeats row 0).
    let src = [10, 20, 30, 40];
    assert_eq!(
        reference(Reference::NearestSwapped, &src, 2, 2, 4, 2),
        [10, 20, 20, 20, 10, 20, 20, 20]
    );
    // 4x scaling of the checkerboard, floor: 4x4 blocks.
    let src = checkerboard(2, 2);
    let out = reference(Reference::Nearest, &src, 2, 2, 8, 8);
    assert_eq!(&out[..8], &[0xff, 0xff, 0xff, 0xff, 0, 0, 0, 0]);
    assert_eq!(
        &out[4 * 8..4 * 8 + 8],
        &[0, 0, 0, 0, 0xff, 0xff, 0xff, 0xff]
    );
}

#[test]
fn bilinear_references() {
    let src = [255, 0];
    // Corner-aligned: u = 0, 0.5, 1.
    assert_eq!(
        reference(Reference::BilinearCorner, &src, 2, 1, 3, 1),
        [255, 128, 0]
    );
    // Centre-aligned 2x: u = -0.25 (clamped), 0.25, 0.75, 1.25 (clamped).
    assert_eq!(
        reference(Reference::BilinearCentre, &src, 2, 1, 4, 1),
        [255, 191, 64, 0]
    );
    // A scaled checkerboard is never all 0x00 / 0xff under bilinear.
    let checker = checkerboard(240, 135);
    let out = reference(Reference::BilinearCentre, &checker, 240, 135, 960, 540);
    assert_eq!(out.len(), 960 * 540);
    assert!(out.iter().any(|v| *v != 0 && *v != 0xff));
}

#[test]
fn references_of_the_scaled_cases_differ() {
    // Every scaled case gives five pictures of the right size, and nearest
    // and bilinear differ (so a CRC can tell them apart).
    for case in SCALE_CASES.iter().filter(|c| c.src != (960, 540)) {
        let (sw, sh) = case.src;
        let src = checkerboard(sw, sh);
        let near = reference(Reference::Nearest, &src, sw, sh, 960, 540);
        let bil = reference(Reference::BilinearCorner, &src, sw, sh, 960, 540);
        assert_eq!(near.len(), 960 * 540, "{}", case.name);
        assert_ne!(near, bil, "{}", case.name);
    }
}

#[test]
fn reference_of_empty_sizes_is_empty() {
    assert!(reference(Reference::Nearest, &[], 0, 0, 4, 4).is_empty());
    assert!(reference(Reference::Nearest, &[1], 1, 1, 0, 4).is_empty());
    assert!(reference(Reference::Nearest, &[1], 2, 2, 4, 4).is_empty());
}

#[test]
fn fills_pitched_buffers() {
    let mut buf = vec![0u8; 2 * 12];
    fill_red(&mut buf, 12, 2, &[0xff, 0x10, 0x20, 0x30]);
    assert_eq!(&buf[..8], &[0, 0, 0xff, 0xff, 0, 0, 0x10, 0xff]);
    assert_eq!(&buf[8..12], &[0; 4], "the pitch padding stays");
    assert_eq!(&buf[12..20], &[0, 0, 0x20, 0xff, 0, 0, 0x30, 0xff]);

    let mut buf = vec![0u8; 2 * 8];
    fill_solid(&mut buf, 8, 1, 2, [0x11, 0x22, 0x33, 0x44]);
    assert_eq!(&buf[..4], &[0x33, 0x22, 0x11, 0x44]);
    assert_eq!(&buf[4..8], &[0; 4]);
    assert_eq!(&buf[8..12], &[0x33, 0x22, 0x11, 0x44]);
    // A buffer too small is filled as far as it goes, without a panic.
    let mut small = vec![0u8; 4];
    fill_solid(&mut small, 8, 2, 2, [1, 2, 3, 4]);
    fill_red(&mut small, 8, 2, &[1, 2, 3, 4]);
}

#[test]
fn load_buffers() {
    assert_eq!(load_overlay_size((1920, 1080), 4), (480, 270));
    assert_eq!(load_overlay_size((1920, 1080), 1), (1920, 1080));
    assert_eq!(load_overlay_size((1920, 1080), 5000), (1, 1));
    assert_eq!(load_colour(2, 0)[3], 0x40, "plane 3 stores alpha 0x40");
    assert_eq!(load_colour(0, 0)[3], 0xff);
    assert_ne!(load_colour(0, 0), load_colour(0, 1));
    assert_ne!(load_colour(1, 2), load_colour(1, 3));
}

#[test]
fn parses_crc_data_lines() {
    assert_eq!(
        parse_crc_line("0x00000012 0x000003b2"),
        Some(CrcEntry {
            frame: Some(0x12),
            values: vec![0x3b2]
        })
    );
    assert_eq!(
        parse_crc_line("XXXXXXXXXX 0x0000e6ce 0x00000001\n"),
        Some(CrcEntry {
            frame: None,
            values: vec![0xe6ce, 1]
        })
    );
    for bad in [
        "",
        "0x00000012",
        "12 0x1",
        "0x00000012 zz",
        "0x1 0x123456789",
        "0x 0x1",
    ] {
        assert_eq!(parse_crc_line(bad), None, "{bad:?}");
    }
    assert_eq!(crc_text(0x3b2), "0x000003b2");
}

#[test]
fn nul_bytes_after_entries_are_separators() {
    let mut pending = String::from("0x1 0x2\n\x000x3 0x4\n\0");
    let lines = take_crc_lines(&mut pending).unwrap();
    assert_eq!(lines.len(), 2);
    assert_eq!(
        (lines[0].frame, lines[0].values.clone()),
        (Some(1), vec![2])
    );
    assert_eq!(
        (lines[1].frame, lines[1].values.clone()),
        (Some(3), vec![4])
    );
    assert!(pending.is_empty());
}

#[test]
fn nul_input_ending_partway_through_an_entry_keeps_the_tail() {
    let mut pending = String::from("0x1 0x2\n\x000x3 0x");
    let lines = take_crc_lines(&mut pending).unwrap();
    assert_eq!(lines.len(), 1);
    assert_eq!(pending, "0x3 0x");
    pending.push_str("4\n\0");
    let lines = take_crc_lines(&mut pending).unwrap();
    assert_eq!(lines[0].values, [4]);
    assert!(pending.is_empty());
}

#[test]
fn takes_complete_crc_lines() {
    let mut pending = String::from("0x00000001 0x000003b2\n0x00000002 0x0000");
    let lines = take_crc_lines(&mut pending).unwrap();
    assert_eq!(lines.len(), 1);
    assert_eq!(pending, "0x00000002 0x0000");
    pending.push_str("03b2\n\n");
    let lines = take_crc_lines(&mut pending).unwrap();
    assert_eq!(lines[0].values, [0x3b2]);
    assert!(pending.is_empty());
    let mut bad = String::from("garbage\n");
    assert!(take_crc_lines(&mut bad).is_err());
}

#[test]
fn parses_the_ltdc_counters() {
    let state = "crtc[32]: crtc-0\n\tenable=1\n\ttransfer_error=0\n\
                 \tfifo_underrun_error=0\n\tfifo_underrun_warning=1012\n\
                 \tfifo_underrun_rotation=3\n\tfifo_underrun_threshold=128\n\
                 crtc[33]: crtc-1\n\tfifo_underrun_warning=7\n";
    let counters = parse_counters(state);
    assert_eq!(
        counters,
        [
            ("transfer_error", 0),
            ("fifo_underrun_error", 0),
            ("fifo_underrun_warning", 1012),
            ("fifo_underrun_rotation", 3),
        ]
    );
    assert_eq!(
        counters_text(&counters),
        "transfer_error=0 fifo_underrun_error=0 fifo_underrun_warning=1012 fifo_underrun_rotation=3"
    );
    assert_eq!(counters_text(&[]), "counters=unavailable");
    assert!(parse_counters("plane[34]: plane-0\n").is_empty());

    let before = [("transfer_error", 0), ("fifo_underrun_warning", 733)];
    let after = [
        ("transfer_error", 0),
        ("fifo_underrun_error", 0),
        ("fifo_underrun_warning", 1012),
    ];
    assert_eq!(
        counter_delta_text(&before, &after),
        "transfer_error_delta=0 fifo_underrun_warning_delta=279"
    );
    assert_eq!(
        counter_delta_text(&[("transfer_error", 5)], &[("transfer_error", 2)]),
        "transfer_error_delta=-3"
    );
    assert_eq!(counter_delta_text(&[], &after), "counters=unavailable");
}

#[test]
fn period_from_the_mode_timings() {
    // 1920x1080@60 CEA timings: 148500 kHz, 2200 x 1125.
    assert_eq!(period_us(148_500, 2200, 1125), Some(16_666));
    assert_eq!(period_us(0, 2200, 1125), None);
    assert_eq!(period_us(148_500, 0, 1125), None);
}

#[test]
fn counts_late_frames() {
    let period = 16_667;
    // 1.5 periods is 25000.5 us: 25000 is on time, 25001 late.
    assert_eq!(count_late(&[16_667, 25_000, 25_001, 50_057], period), 2);
    assert_eq!(count_late(&[], period), 0);
}

#[test]
fn formats_the_load_result() {
    let line = load_result_line(4, 1, &[16_000, 17_000, 50_057], 16_666);
    assert_eq!(
        line,
        "LOADRESULT frames=4 failed=1 interval_mean_ms=27.686 interval_max_ms=50.057 late=1"
    );
    assert_eq!(
        load_result_line(0, 0, &[], 16_666),
        "LOADRESULT frames=0 failed=0 interval_mean_ms=0.000 interval_max_ms=0.000 late=0"
    );
}

#[test]
fn names_the_matching_references() {
    let refs = [
        (Reference::Nearest, 1),
        (Reference::NearestSwapped, 2),
        (Reference::NearestCentre, 1),
        (Reference::BilinearCentre, 3),
        (Reference::BilinearCorner, 4),
    ];
    assert_eq!(matching_references(1, &refs), "nearest,nearest-centre");
    assert_eq!(matching_references(9, &refs), "none");
    let names: Vec<&str> = REFERENCES.iter().map(|r| r.name()).collect();
    assert_eq!(
        names,
        [
            "nearest",
            "nearest-swapped",
            "nearest-centre",
            "bilinear-centre",
            "bilinear-corner"
        ]
    );
}
