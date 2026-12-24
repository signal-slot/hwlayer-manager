#![allow(missing_docs)]
use composition_blend::*;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: u32) -> u32 {
        (self.next() % n as u64) as u32
    }
}

/// Source pixels: random, with many fully transparent runs.
fn rand_src(r: &mut Rng, w: u32, h: u32, stride: u32, premul: bool) -> Vec<u32> {
    let mut v = vec![0u32; (stride * h) as usize];
    let sparse = r.below(3);
    for y in 0..h {
        for x in 0..w {
            let run_empty = sparse > 0 && (x / RUN + y) % 3 != 0;
            let mut p = r.next() as u32;
            if run_empty || r.below(8) == 0 {
                p &= 0x00ff_ffff;
                if premul || run_empty {
                    p = 0;
                }
            }
            if premul && r.below(4) != 0 {
                let a = p >> 24;
                let c = |s: u32| ((p >> s) & 0xff).min(a) << s;
                p = a << 24 | c(16) | c(8) | c(0);
            }
            v[(y * stride + x) as usize] = p;
        }
    }
    v
}

fn ref_blend(s: u32, d: u32, mode: SrcMode, plane: u16, fmt: DstFormat) -> [f64; 4] {
    let sa = if mode == SrcMode::Opaque {
        1.0
    } else {
        (s >> 24) as f64 / 255.0
    };
    let dc = |i: u32| ((d >> i) & 0xff) as f64;
    let d_in = [
        dc(0),
        dc(8),
        dc(16),
        if fmt == DstFormat::Argb8888 {
            dc(24)
        } else {
            255.0
        },
    ];
    if sa == 0.0 {
        return d_in;
    }
    let p = plane as f64 / 65535.0;
    let a = sa * p;
    let mut o = [0.0; 4];
    for (i, sh) in [0u32, 8, 16].into_iter().enumerate() {
        let sc = ((s >> sh) & 0xff) as f64;
        let src = if mode == SrcMode::Coverage {
            sc * a
        } else {
            sc * p
        };
        o[i] = (src + d_in[i] * (1.0 - a)).min(255.0);
    }
    o[3] = if fmt == DstFormat::Argb8888 {
        255.0 * a + d_in[3] * (1.0 - a)
    } else {
        255.0
    };
    o
}

fn modes(r: &mut Rng) -> (SrcMode, DstFormat, u16) {
    let m = [SrcMode::Premultiplied, SrcMode::Coverage, SrcMode::Opaque][r.below(3) as usize];
    let f = [DstFormat::Xrgb8888, DstFormat::Argb8888][r.below(2) as usize];
    let a = match r.below(4) {
        0 => 0xffff,
        1 => 0,
        _ => r.next() as u16,
    };
    (m, f, a)
}

#[test]
fn float_reference_random() {
    let mut r = Rng(0x9e3779b97f4a7c15);
    let mut worst = 0.0f64;
    for _ in 0..400 {
        let (sw, sh) = (1 + r.below(70), 1 + r.below(12));
        let (dw, dh) = (1 + r.below(70), 1 + r.below(12));
        let (ss, ds) = (sw + r.below(5), dw + r.below(5));
        let (mode, fmt, plane) = modes(&mut r);
        let src = rand_src(&mut r, sw, sh, ss, mode == SrcMode::Premultiplied);
        let mut dst: Vec<u32> = (0..ds * dh).map(|_| r.next() as u32).collect();
        let orig = dst.clone();
        let rect = Rect {
            x: r.below(sw + 2),
            y: r.below(sh + 2),
            w: r.below(sw + 8),
            h: r.below(sh + 8),
        };
        let pos = (r.below(dw + 2), r.below(dh + 2));
        let mut map_words = vec![0u32; CoverageMap::words_needed(sw, sh).unwrap()];
        let mut map = CoverageMap::new(&mut map_words, sw, sh).unwrap();
        let s = Surface {
            pixels: &src,
            width: sw,
            height: sh,
            stride: ss,
        };
        map.rebuild_all(&s).unwrap();
        let use_map = r.below(2) == 0;
        let mut d = SurfaceMut {
            pixels: &mut dst,
            width: dw,
            height: dh,
            stride: ds,
        };
        let n = blend(
            &mut d,
            pos,
            &s,
            rect,
            &Params {
                dst_format: fmt,
                mode,
                plane_alpha: plane,
            },
            use_map.then_some(&map),
        )
        .unwrap();
        let mut visited = 0;
        for y in 0..dh {
            for x in 0..ds {
                let i = (y * ds + x) as usize;
                // source pixel mapped to this destination pixel, if any
                let sx = x as i64 - pos.0 as i64 + rect.x as i64;
                let sy = y as i64 - pos.1 as i64 + rect.y as i64;
                let inside = x < dw
                    && sx >= rect.x as i64
                    && sy >= rect.y as i64
                    && sx < (rect.x + rect.w) as i64
                    && sy < (rect.y + rect.h) as i64
                    && sx < sw as i64
                    && sy < sh as i64
                    && (x as i64) >= pos.0 as i64
                    && (y as i64) >= pos.1 as i64;
                if !inside {
                    assert_eq!(dst[i], orig[i], "outside pixel changed");
                    continue;
                }
                let sp = src[(sy as u32 * ss + sx as u32) as usize];
                let want = ref_blend(sp, orig[i], mode, plane, fmt);
                for (k, sh_) in [0u32, 8, 16, 24].into_iter().enumerate() {
                    if k == 3
                        && fmt == DstFormat::Xrgb8888
                        && sp >> 24 == 0
                        && mode != SrcMode::Opaque
                    {
                        continue; // skipped pixel keeps its top byte
                    }
                    let got = ((dst[i] >> sh_) & 0xff) as f64;
                    let e = (got - want[k]).abs();
                    worst = worst.max(e);
                    assert!(e <= 0.52, "err {e} mode {mode:?} fmt {fmt:?} plane {plane}");
                }
                if sp >> 24 != 0 || mode == SrcMode::Opaque {
                    visited += 1;
                }
            }
        }
        assert!(
            n >= visited,
            "returned count {n} < blended pixels {visited}"
        );
    }
    assert!(worst < 0.52);
}

#[test]
fn exact_cases() {
    let mut dst = [0x1122_3344u32];
    let mut d = SurfaceMut {
        pixels: &mut dst,
        width: 1,
        height: 1,
        stride: 1,
    };
    let src = [0xff0a_0b0cu32];
    let s = Surface {
        pixels: &src,
        width: 1,
        height: 1,
        stride: 1,
    };
    let r = Rect {
        x: 0,
        y: 0,
        w: 1,
        h: 1,
    };
    assert_eq!(
        blend(
            &mut d,
            (0, 0),
            &s,
            r,
            &Params {
                dst_format: DstFormat::Argb8888,
                mode: SrcMode::Coverage,
                plane_alpha: 0xffff
            },
            None
        ),
        Ok(1)
    );
    assert_eq!(dst[0], 0xff0a_0b0c);
    let mut d = SurfaceMut {
        pixels: &mut dst,
        width: 1,
        height: 1,
        stride: 1,
    };
    blend(
        &mut d,
        (0, 0),
        &s,
        r,
        &Params {
            dst_format: DstFormat::Xrgb8888,
            mode: SrcMode::Opaque,
            plane_alpha: 0,
        },
        None,
    )
    .unwrap();
    assert_eq!(dst[0], 0xff0a_0b0c);
}

#[test]
fn clip_count_and_errors() {
    let src = vec![0xffff_ffffu32; 100];
    let s = Surface {
        pixels: &src,
        width: 10,
        height: 10,
        stride: 10,
    };
    let mut dst = vec![0u32; 64];
    let mut d = SurfaceMut {
        pixels: &mut dst,
        width: 8,
        height: 8,
        stride: 8,
    };
    let full = Rect {
        x: 0,
        y: 0,
        w: 10,
        h: 10,
    };
    assert_eq!(
        blend(
            &mut d,
            (4, 6),
            &s,
            full,
            &Params {
                dst_format: DstFormat::Argb8888,
                mode: SrcMode::Opaque,
                plane_alpha: 0xffff
            },
            None
        ),
        Ok(8)
    );
    let big = Rect {
        x: 2,
        y: 2,
        w: u32::MAX,
        h: u32::MAX,
    };
    assert_eq!(
        blend(
            &mut d,
            (0, 0),
            &s,
            big,
            &Params {
                dst_format: DstFormat::Argb8888,
                mode: SrcMode::Opaque,
                plane_alpha: 0xffff
            },
            None
        ),
        Ok(64)
    );
    assert_eq!(
        blend(
            &mut d,
            (9, 9),
            &s,
            full,
            &Params {
                dst_format: DstFormat::Argb8888,
                mode: SrcMode::Opaque,
                plane_alpha: 0xffff
            },
            None
        ),
        Ok(0)
    );
    let bad = Surface {
        pixels: &src[..50],
        width: 10,
        height: 10,
        stride: 10,
    };
    assert_eq!(
        blend(
            &mut d,
            (0, 0),
            &bad,
            full,
            &Params {
                dst_format: DstFormat::Argb8888,
                mode: SrcMode::Opaque,
                plane_alpha: 0
            },
            None
        ),
        Err(Error::BadSurface)
    );
    let bad = Surface {
        pixels: &src,
        width: 10,
        height: 10,
        stride: 9,
    };
    assert_eq!(
        blend(
            &mut d,
            (0, 0),
            &bad,
            full,
            &Params {
                dst_format: DstFormat::Argb8888,
                mode: SrcMode::Opaque,
                plane_alpha: 0
            },
            None
        ),
        Err(Error::BadSurface)
    );
    let mut small = [0u32; 3];
    assert_eq!(
        CoverageMap::new(&mut small, 100, 4).unwrap_err(),
        Error::BadMap
    );
    let mut w = [0u32; 10];
    let m = CoverageMap::new(&mut w, 5, 5).unwrap();
    assert_eq!(
        blend(
            &mut d,
            (0, 0),
            &s,
            full,
            &Params {
                dst_format: DstFormat::Argb8888,
                mode: SrcMode::Coverage,
                plane_alpha: 1
            },
            Some(&m)
        ),
        Err(Error::BadMap)
    );
}

#[test]
fn coverage_matches_brute_force_and_damage_rebuild() {
    let mut r = Rng(12345);
    for _ in 0..200 {
        let (w, h) = (1 + r.below(100), 1 + r.below(8));
        let stride = w + r.below(4);
        let mut src = rand_src(&mut r, w, h, stride, false);
        let mut words = vec![0u32; CoverageMap::words_needed(w, h).unwrap()];
        let mut m = CoverageMap::new(&mut words, w, h).unwrap();
        m.rebuild_all(&Surface {
            pixels: &src,
            width: w,
            height: h,
            stride,
        })
        .unwrap();
        for y in 0..h {
            for run in 0..w.div_ceil(RUN) {
                let any = (run * RUN..((run + 1) * RUN).min(w))
                    .any(|x| src[(y * stride + x) as usize] >> 24 != 0);
                assert_eq!(m.is_set(y, run), any);
            }
        }
        // change pixels inside a few damage rects, then rebuild by damage
        let mut dmg = Vec::new();
        for _ in 0..1 + r.below(3) {
            let d = Rect {
                x: r.below(w),
                y: r.below(h),
                w: 1 + r.below(30),
                h: 1 + r.below(3),
            };
            dmg.push(d);
            for y in d.y..(d.y + d.h).min(h) {
                for x in d.x..(d.x + d.w).min(w) {
                    src[(y * stride + x) as usize] =
                        r.next() as u32 & if r.below(2) == 0 { 0 } else { u32::MAX };
                }
            }
        }
        let s = Surface {
            pixels: &src,
            width: w,
            height: h,
            stride,
        };
        m.rebuild_damage(&s, &dmg).unwrap();
        let mut words2 = vec![0u32; CoverageMap::words_needed(w, h).unwrap()];
        let mut full = CoverageMap::new(&mut words2, w, h).unwrap();
        full.rebuild_all(&s).unwrap();
        for y in 0..h {
            for run in 0..w.div_ceil(RUN) {
                assert_eq!(m.is_set(y, run), full.is_set(y, run));
            }
        }
    }
}

#[test]
fn covered_blend_equals_full_blend_and_ranges() {
    let mut r = Rng(777);
    for _ in 0..300 {
        let (sw, sh) = (1 + r.below(90), 1 + r.below(8));
        let (dw, dh) = (sw + r.below(20), sh + r.below(6));
        let (ss, ds) = (sw + r.below(3), dw + r.below(3));
        let (mode, fmt, plane) = modes(&mut r);
        let src = rand_src(&mut r, sw, sh, ss, mode == SrcMode::Premultiplied);
        let s = Surface {
            pixels: &src,
            width: sw,
            height: sh,
            stride: ss,
        };
        let base: Vec<u32> = (0..ds * dh).map(|_| r.next() as u32).collect();
        let rect = Rect {
            x: r.below(sw),
            y: r.below(sh),
            w: 1 + r.below(sw),
            h: 1 + r.below(sh),
        };
        let pos = (r.below(dw), r.below(dh));
        let mut words = vec![0u32; CoverageMap::words_needed(sw, sh).unwrap()];
        let mut m = CoverageMap::new(&mut words, sw, sh).unwrap();
        m.rebuild_all(&s).unwrap();
        let mut a = base.clone();
        let mut b = base.clone();
        let na = blend(
            &mut SurfaceMut {
                pixels: &mut a,
                width: dw,
                height: dh,
                stride: ds,
            },
            pos,
            &s,
            rect,
            &Params {
                dst_format: fmt,
                mode,
                plane_alpha: plane,
            },
            None,
        )
        .unwrap();
        let nb = blend(
            &mut SurfaceMut {
                pixels: &mut b,
                width: dw,
                height: dh,
                stride: ds,
            },
            pos,
            &s,
            rect,
            &Params {
                dst_format: fmt,
                mode,
                plane_alpha: plane,
            },
            Some(&m),
        )
        .unwrap();
        assert_eq!(a, b);
        assert!(nb <= na);
        // ranges: everything changed lies inside them; with room, they are exact spans
        let mut out = [ByteRange::default(); 200];
        let n =
            touched_ranges((dw, dh, ds), pos, (sw, sh), rect, mode, Some(&m), &mut out).unwrap();
        let mut bytes = 0usize;
        for rg in &out[..n] {
            assert!(rg.start < rg.end && rg.end <= base.len() * 4);
            bytes += rg.end - rg.start;
        }
        assert_eq!(bytes, nb as usize * 4);
        for (i, (x, y)) in a.iter().zip(&base).enumerate() {
            if x != y {
                assert!(out[..n]
                    .iter()
                    .any(|rg| rg.start <= i * 4 && i * 4 < rg.end));
            }
        }
        // a tiny list still bounds everything
        let mut one = [ByteRange::default(); 1];
        let k =
            touched_ranges((dw, dh, ds), pos, (sw, sh), rect, mode, Some(&m), &mut one).unwrap();
        assert!(k <= 1);
        for (i, (x, y)) in a.iter().zip(&base).enumerate() {
            if x != y {
                assert!(one[0].start <= i * 4 && i * 4 < one[0].end);
            }
        }
        assert!(reads_destination(mode, plane) || (mode == SrcMode::Opaque && plane == 0xffff));
    }
    assert_eq!(
        touched_ranges(
            (4, 4, 4),
            (0, 0),
            (4, 4),
            Rect {
                x: 0,
                y: 0,
                w: 1,
                h: 1
            },
            SrcMode::Coverage,
            None,
            &mut []
        ),
        Err(Error::NoRoom)
    );
}
