//! AFBC probe: builds Arm AFBC frame buffers on the CPU so that a Rockchip
//! VOP2 Cluster plane can scan out a real AFBC picture.
//!
//! This change carries only the encoder (`afbc_probe/afbc.rs`, with its host
//! tests) and a host-only `layout` command; the DRM modes (`TEST_ONLY` and
//! commit, one Cluster, two Clusters, the 5-plane request, the dmesg reads)
//! come in a later change. The layout is read from source in
//! `docs/afbc-layout-source-2026-12-14.md`.
//!
//! ```text
//! cargo run -p composition-drm --example afbc_probe -- layout WIDTH HEIGHT MODIFIER
//!
//!   MODIFIER   the 64-bit modifier, hex (0x...) or decimal; Arm AFBC
//!              16x16 or 32x8, with any of YTR, SPARSE and CBR
//! ```
//!
//! `layout` prints one `LAYOUT` line: the ADDFB2 `width`, `height`,
//! `pitches[0]` (`pitch`) and `offsets[0]` (`offset`), the header and body
//! offsets, the buffer size the encoder writes, the minimum size the kernel
//! checks at ADDFB2, and a dumb buffer size (32 bpp, `dumb=WxH`) that holds
//! it. A modifier the encoder cannot build prints `REFUSED <reason>`. Exit
//! status 0 for a layout, 1 for a refused modifier or size, 2 for a usage
//! error. Nothing touches a device.
//!
//! Host tests: `cargo test -p composition-drm --example afbc_probe`.

#![forbid(unsafe_code)]

#[path = "afbc_probe/afbc.rs"]
mod afbc;

use std::process::ExitCode;

/// Usage text, printed after a usage error.
const USAGE: &str = "usage: afbc_probe layout WIDTH HEIGHT MODIFIER";

fn parse_u64(s: &str) -> Option<u64> {
    match s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        Some(hex) => u64::from_str_radix(hex, 16).ok(),
        None => s.parse().ok(),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [cmd, w, h, m] = args.as_slice() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    if cmd != "layout" {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let (Some(w), Some(h), Some(m)) = (w.parse::<u32>().ok(), h.parse::<u32>().ok(), parse_u64(m))
    else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let modifier = match afbc::parse_modifier(m) {
        Ok(modifier) => modifier,
        Err(e) => {
            println!("REFUSED {e}");
            return ExitCode::from(1);
        }
    };
    match afbc::Layout::new(w, h, modifier) {
        Ok(layout) => {
            println!("{}", layout.describe());
            ExitCode::SUCCESS
        }
        Err(e) => {
            println!("REFUSED {e}");
            ExitCode::from(1)
        }
    }
}
