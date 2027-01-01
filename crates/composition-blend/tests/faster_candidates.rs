//! Cheaper row loops for full plane alpha, studied here and proven equal to
//! the crate's `blend()`. The library does not use them. Their cost on
//! thumbv7em and what adopting one involves are in
//! `docs/composition-blend-thumbv7em-codegen.md`.
#![allow(missing_docs)]
use candidates::{opaque, premul_lanes, premul_shortcut};
use composition_blend::*;

/// The candidates. Each does one row (`dst` and `src` of equal length) at plane
/// alpha `0xFFFF`. The commands on the codegen page cut the text between the
/// two marker lines out of this file, so that what is counted is what is
/// tested; keep it free of anything but `composition_blend::DstFormat`.
// candidates: begin
mod candidates {
    use composition_blend::DstFormat;

    const ALPHA: u32 = 0xff00_0000;
    const LANES: u32 = 0x00ff_00ff;

    /// `SrcMode::Opaque`, both formats. The old destination is never read.
    pub fn opaque(dst: &mut [u32], src: &[u32]) {
        for (d, &s) in dst.iter_mut().zip(src) {
            *d = s | ALPHA;
        }
    }

    /// `SrcMode::Premultiplied`: source alpha 0 and 255 take a short way, every
    /// other pixel the arithmetic of the crate.
    pub fn premul_shortcut(dst: &mut [u32], src: &[u32], fmt: DstFormat) {
        match fmt {
            DstFormat::Xrgb8888 => premul_row(dst, src, |s, d| general(s, d) | ALPHA),
            DstFormat::Argb8888 => premul_row(dst, src, |s, d| {
                let inv = 65535 - (s >> 24) * 257;
                general(s, d) | div65535((s >> 24) * 65535 + (d >> 24) * inv) << 24
            }),
        }
    }

    /// `SrcMode::Premultiplied`: the same short ways, and two channels per
    /// multiplication for every other pixel.
    pub fn premul_lanes(dst: &mut [u32], src: &[u32], fmt: DstFormat) {
        match fmt {
            DstFormat::Xrgb8888 => premul_row(dst, src, |s, d| lanes(s, d) | ALPHA),
            DstFormat::Argb8888 => premul_row(dst, src, lanes),
        }
    }

    #[inline(always)]
    fn premul_row(dst: &mut [u32], src: &[u32], partial: impl Fn(u32, u32) -> u32) {
        for (d, &s) in dst.iter_mut().zip(src) {
            match s >> 24 {
                0 => {}
                255 => *d = s,
                _ => *d = partial(s, *d),
            }
        }
    }

    #[inline(always)]
    fn div65535(n: u32) -> u32 {
        (n + 32767) / 65535
    }

    /// The three colour channels as `blend_px` computes them; top byte 0.
    #[inline(always)]
    fn general(s: u32, d: u32) -> u32 {
        // round(sa * 257 * 65535 / 65535) is sa * 257 exactly.
        let inv = 65535 - (s >> 24) * 257;
        let channel = |shift: u32| {
            let (sc, dc) = ((s >> shift) & 0xff, (d >> shift) & 0xff);
            div65535(sc * 65535 + dc * inv).min(255) << shift
        };
        channel(0) | channel(8) | channel(16)
    }

    /// All four channels. With `inv = 257 * (255 - sa)` and
    /// `65535 = 257 * 255`, the general result is `sc + round(dc * (255 - sa) /
    /// 255)`, clamped, and the alpha channel has the same form. Each 16-bit
    /// lane holds one channel: the product is at most 65025, and
    /// `t = n + 128; (t + (t >> 8)) >> 8` is `round(n / 255)` up to there, with
    /// no carry out of the lane.
    #[inline(always)]
    fn lanes(s: u32, d: u32) -> u32 {
        let inv = 255 - (s >> 24);
        let pair = |s: u32, d: u32| {
            let t = d * inv + 0x0080_0080;
            let sum = s + (((t + ((t >> 8) & LANES)) >> 8) & LANES);
            // Clamp: a lane that reached 256 becomes 0xff.
            let over = sum & 0x0100_0100;
            (sum | (over - (over >> 8))) & LANES
        };
        pair(s & LANES, d & LANES) | pair((s >> 8) & LANES, (d >> 8) & LANES) << 8
    }
}
// candidates: end

const FORMATS: [DstFormat; 2] = [DstFormat::Xrgb8888, DstFormat::Argb8888];

type Row = fn(&mut [u32], &[u32], DstFormat);

/// Name, source mode it stands for, row function.
const CANDIDATES: [(&str, SrcMode, Row); 3] = [
    ("opaque", SrcMode::Opaque, |d, s, _| opaque(d, s)),
    ("premul_shortcut", SrcMode::Premultiplied, premul_shortcut),
    ("premul_lanes", SrcMode::Premultiplied, premul_lanes),
];

struct Rng(u64);
impl Rng {
    fn word(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x >> 16) as u32
    }
    fn below(&mut self, n: u32) -> u32 {
        self.word() % n
    }
}

/// The crate's result for one row at full plane alpha.
fn reference(dst: &[u32], src: &[u32], mode: SrcMode, dst_format: DstFormat) -> Vec<u32> {
    let width = src.len() as u32;
    let mut out = dst.to_vec();
    let n = blend(
        &mut SurfaceMut {
            pixels: &mut out,
            width,
            height: 1,
            stride: width,
        },
        (0, 0),
        &Surface {
            pixels: src,
            width,
            height: 1,
            stride: width,
        },
        Rect {
            x: 0,
            y: 0,
            w: width,
            h: 1,
        },
        &Params {
            dst_format,
            mode,
            plane_alpha: u16::MAX,
        },
        None,
    );
    assert_eq!(n, Ok(width));
    out
}

/// Runs every candidate on one row in both formats against the crate.
fn check_row(dst: &[u32], src: &[u32]) {
    for fmt in FORMATS {
        for (name, mode, row) in CANDIDATES {
            let want = reference(dst, src, mode, fmt);
            let mut got = dst.to_vec();
            row(&mut got, src, fmt);
            if got != want {
                let i = (0..got.len()).find(|&i| got[i] != want[i]).unwrap();
                panic!(
                    "{name} {fmt:?}: src {:#010x} dst {:#010x} gives {:#010x}, blend() {:#010x}",
                    src[i], dst[i], got[i], want[i]
                );
            }
        }
    }
}

/// Every (source alpha, source channel, destination channel), in each of the
/// three colour channels, and every (source alpha, destination alpha). The
/// channels of a pixel get different values (each a permutation of 0..=255), so
/// that a carry from one channel to the next would show.
#[test]
fn every_alpha_source_and_destination_value() {
    let bytes = |v: u32, keys: u32| (v * 0x0101_0101) ^ keys;
    for sa in 0..256u32 {
        let mut src = Vec::with_capacity(1 << 16);
        let mut dst = Vec::with_capacity(1 << 16);
        for s in 0..256u32 {
            for d in 0..256u32 {
                src.push(sa << 24 | bytes(s, 0x0000_ff5a) & 0x00ff_ffff);
                dst.push(bytes(d, 0xa500_3cff));
            }
        }
        check_row(&dst, &src);
    }
}

/// Seeded rows of unrelated pixels. Lengths cover the unrolled part and the
/// rest of a loop.
#[test]
fn random_rows() {
    let mut r = Rng(0xfa57_e4ca_4d1d_a7e5);
    let (mut clear, mut solid, mut partial, mut over) = (0u32, 0u32, 0u32, 0u32);
    for _ in 0..20_000 {
        let len = 1 + r.below(70) as usize;
        let dst: Vec<u32> = (0..len).map(|_| r.word()).collect();
        let src: Vec<u32> = (0..len)
            .map(|_| {
                let p = r.word();
                match r.below(4) {
                    // colour bits stay: they must not reach the destination
                    0 => p & 0x00ff_ffff,
                    1 => p | 0xff00_0000,
                    // truly premultiplied: no colour byte above alpha
                    2 => {
                        let a = p >> 24;
                        let c = |sh: u32| (((p >> sh) & 0xff) * a / 255) << sh;
                        a << 24 | c(16) | c(8) | c(0)
                    }
                    // anything, mostly with a colour byte above alpha
                    _ => p,
                }
            })
            .collect();
        for &s in &src {
            let a = s >> 24;
            match a {
                0 => clear += 1,
                255 => solid += 1,
                _ => partial += 1,
            }
            let above = [0, 8, 16].iter().any(|&sh| (s >> sh) & 0xff > a);
            over += u32::from(a != 0 && above);
        }
        check_row(&dst, &src);
    }
    // Each kind of pixel really occurred.
    assert!(clear.min(solid).min(partial).min(over) > 100_000);
}
