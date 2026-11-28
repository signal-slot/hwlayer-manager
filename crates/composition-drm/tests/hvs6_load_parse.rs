//! Host tests of `hvs_load_probe`'s debugfs parser
//! (`examples/hvs_load_probe/debugfs.rs`, included with `#[path]` as in
//! `hvs_load_parse.rs`) against the recorded BCM2712 (HVS6) dumps. No device
//! is needed; nothing here is a hardware result.
//!
//! Fixtures, all observed 2026-11-28 (host UTC date of the recording) on the
//! Raspberry Pi 5, kernel 6.18.50+rpt-rpi-2712, idle with fbcon on HDMI-A-1
//! 1920x1080, read-only debugfs reads:
//! - `tests/data/bcm2712/debugfs-2026-11-28-hvs_dlists.txt`
//! - `tests/data/bcm2712/debugfs-2026-11-28-hvs_lbm_upm.txt`
//! - `tests/data/bcm2712/debugfs-2026-11-28-hvs_regs.txt`
//!
//! Parser gaps (findings for a later item; the parser is not changed here):
//! - `parse_dlists` understands the HVS6 `hvs_dlists` layout (`HVS chan N:` /
//!   `HVS chan N disabled`, `dlist: <idx>: 0x<word>`), but it ignores the
//!   trailing `Allocated nodes:` / `Stale nodes:` sections, so the dlist
//!   allocator state (three nodes on this idle board) is not parsed.
//!   Channel 0 prints two `0x80000000` words at its end; the parser keeps
//!   both, and `words()` counts them.
//! - The BCM2712 file also carries a `# --- hvs_underrun ---` section with the
//!   count, but `parse_underrun` reads the first content line, which in the
//!   dlists file is `HVS chan 0:`, so it errors there. It has no entry point
//!   for a section name.
//! - `hvs_lbm_upm.txt` (`LBM Handles:` then `UPM Handles:`, one
//!   `handle N: refcount R, size S [start + len]` line each) has no parser
//!   in the probe: LBM/UPM use is not read at all. `parse_underrun` errors on
//!   it and `parse_dlists` finds no channel. The numbers below are counted by
//!   a small local helper in this test only.
//! - `hvs_regs.txt` has no parser either; only its failure modes are pinned.

#[path = "../examples/hvs_load_probe/debugfs.rs"]
mod debugfs;

use debugfs::{parse_dlists, parse_underrun};

fn fixture(name: &str) -> String {
    let path = format!("{}/tests/data/bcm2712/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn dlists_fixture_channels() {
    let d = parse_dlists(&fixture("debugfs-2026-11-28-hvs_dlists.txt")).unwrap();
    assert_eq!(d.channels.len(), 3);
    let c0 = &d.channels[0];
    assert_eq!((c0.index, c0.enabled), (0, true));
    // dlist: 64 .. 73, ten words; the last two are 0x80000000 (end).
    assert_eq!(c0.words(), 10);
    assert_eq!(c0.entries.first(), Some(&(64, 0x490c_c004)));
    assert_eq!(c0.entries.last(), Some(&(73, 0x8000_0000)));
    assert_eq!(c0.entries[8], (72, 0x8000_0000));
    assert!(c0.ends_with_end_word());
    assert!(!d.channels[1].enabled && !d.channels[2].enabled);
    assert_eq!(d.channels[1].words() + d.channels[2].words(), 0);
    assert_eq!(d.total_words(), 10);
    assert_eq!(d.per_channel_text(), "0:10,1:off,2:off");
}

#[test]
fn dlists_agree_with_allocated_node() {
    // The Allocated nodes section lists [00000040 + 0000000a]: start 64, 10
    // words, the block channel 0 prints. The other two nodes (0x20 and 0x2b,
    // eleven words each) are not part of any printed channel; the parser
    // does not read the section, the test checks the text only.
    let text = fixture("debugfs-2026-11-28-hvs_dlists.txt");
    assert!(text.contains("node [00000040 + 0000000a]"));
    assert_eq!(text.matches("node [").count(), 3);
    let d = parse_dlists(&text).unwrap();
    assert_eq!(d.channels[0].entries[0].0, 0x40);
    assert_eq!(d.channels[0].words(), 0xa);
}

#[test]
fn underrun_gap_in_dlists_file() {
    // Gap: the file ends with "# --- hvs_underrun ---" and "0", but the
    // parser reads the first content line, "HVS chan 0:".
    let text = fixture("debugfs-2026-11-28-hvs_dlists.txt");
    assert!(text.contains("# --- hvs_underrun ---"));
    assert!(parse_underrun(&text).is_err());
    // The count itself is the last line.
    assert_eq!(text.lines().last().map(str::trim), Some("0"));
}

/// `(handles, in use, bytes in use)` of the lines after `header` up to the
/// next header. Local to this test: the probe has no LBM/UPM parser.
fn handles(text: &str, header: &str) -> (usize, usize, u64) {
    let mut on = false;
    let (mut n, mut used, mut bytes) = (0, 0, 0);
    for line in text.lines().map(str::trim) {
        if line.ends_with("Handles:") {
            on = line == header;
        } else if on && line.starts_with("handle ") {
            n += 1;
            let refcount: u32 = line
                .split("refcount ")
                .nth(1)
                .and_then(|s| s.split(',').next())
                .and_then(|s| s.parse().ok())
                .unwrap_or_else(|| panic!("bad handle line {line:?}"));
            let size: u64 = line
                .split("size ")
                .nth(1)
                .and_then(|s| s.split_whitespace().next())
                .and_then(|s| s.parse().ok())
                .unwrap_or_else(|| panic!("bad handle line {line:?}"));
            if refcount > 0 {
                used += 1;
                bytes += size;
            }
        }
    }
    (n, used, bytes)
}

#[test]
fn lbm_upm_fixture_use() {
    // Observed idle: no LBM handle in use; exactly one UPM handle in use,
    // handle 1, refcount 1, 7936 bytes at offset 0.
    let text = fixture("debugfs-2026-11-28-hvs_lbm_upm.txt");
    let (lbm_n, lbm_used, lbm_bytes) = handles(&text, "LBM Handles:");
    let (upm_n, upm_used, upm_bytes) = handles(&text, "UPM Handles:");
    assert_eq!(lbm_n + upm_n, 96);
    assert_eq!((lbm_used, lbm_bytes), (0, 0));
    assert_eq!((upm_used, upm_bytes), (1, 7936));
    assert!(text.contains("handle 1: refcount 1, size 7936 [00000000 + 00001f00]"));
}

#[test]
fn lbm_upm_and_regs_not_understood() {
    // Gap: the probe parses neither file; both entry points reject them.
    for name in [
        "debugfs-2026-11-28-hvs_lbm_upm.txt",
        "debugfs-2026-11-28-hvs_regs.txt",
    ] {
        let text = fixture(name);
        assert!(parse_dlists(&text).is_err(), "{name}");
    }
    assert!(parse_underrun(&fixture("debugfs-2026-11-28-hvs_lbm_upm.txt")).is_err());
}
