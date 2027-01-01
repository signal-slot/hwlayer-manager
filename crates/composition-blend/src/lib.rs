//! Integer alpha blend of ARGB8888 sources over XRGB8888/ARGB8888
//! destinations, with a coverage map and the touched destination ranges
//! (`docs/precomposition-design.md` §4.2 and §6.2).
//!
//! The crate is `no_std`, allocation-free, has no dependency and forbids
//! `unsafe`. It knows nothing of `composition-core`; a platform maps its
//! buffers onto the types here.
//!
//! # Pixels and strides
//!
//! A surface is a `&[u32]` (or `&mut [u32]`) with a `width`, a `height` and a
//! `stride`, **all in pixels (32-bit words)**. A pixel word holds
//! `A << 24 | R << 16 | G << 8 | B`, which is DRM's ARGB8888/XRGB8888 on a
//! little-endian machine. The slice must hold `(height-1)*stride + width`
//! words and `stride >= width`; anything else is an [`Error`]. Byte offsets
//! (for cache maintenance) are reported as [`ByteRange`]s from the start of
//! the slice.
//!
//! # Arithmetic
//!
//! Let `p = plane_alpha / 65535` and `sa` the source alpha in `[0, 1]`
//! (`1` for [`SrcMode::Opaque`], whose alpha byte is ignored). The effective
//! alpha is `a = sa * p`, computed as `round(sa8 * 257 * plane / 65535)`
//! (a 16-bit value; no error beyond that rounding). Per colour channel, with
//! `s` the source channel and `d` the destination channel (0..=255):
//!
//! * `Premultiplied`, `Opaque`: `out = s*p + d*(1 - a)`
//! * `Coverage` (straight alpha): `out = s*a + d*(1 - a)`
//!
//! The integer result is `round_half_up(num / 65535)` clamped to 255, with
//! `num` an exact integer, so the error against the real-valued result is
//! below 0.52 LSB, which is within the stated bound of 1 LSB. With plane alpha
//! `0xFFFF` and an opaque source pixel the result is exactly `s`.
//!
//! The destination alpha of an `Argb8888` destination is
//! `src + dst*(1 - src)`, i.e. `out_a = a + da*(1 - a)`, rounded the same
//! way. An `Xrgb8888` destination is read as opaque; each pixel the blend
//! writes gets `0xFF` in the top byte (skipped pixels are left as they are).
//!
//! A source pixel with alpha 0 (any mode but `Opaque`) leaves the destination
//! untouched, whatever its colour bits. This keeps a blend limited to the
//! covered runs of a [`CoverageMap`] identical to a blend of the whole
//! rectangle.
//!
//! # Rectangles
//!
//! A blend copies the source rectangle to the destination position. Parts
//! outside the source or destination surface are clipped away (what remains
//! keeps its alignment); a rectangle that is fully outside writes 0 pixels.
//! Invalid surfaces, strides and map geometry are errors, never panics.
#![no_std]
#![forbid(unsafe_code)]

/// Pixels per bit of a [`CoverageMap`].
pub const RUN: u32 = 16;

/// Why an operation was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// `stride < width`, the slice is too short, or sizes overflow.
    BadSurface,
    /// The coverage map was built for other dimensions, or its word slice is
    /// too small.
    BadMap,
    /// The output range list has no room at all.
    NoRoom,
}

/// A rectangle in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Rect {
    /// Left edge.
    pub x: u32,
    /// Top edge.
    pub y: u32,
    /// Width.
    pub w: u32,
    /// Height.
    pub h: u32,
}

/// Destination pixel format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DstFormat {
    /// Top byte unused: read as opaque, written as `0xFF`.
    Xrgb8888,
    /// Top byte is alpha.
    Argb8888,
}

/// How the source ARGB8888 pixels are interpreted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SrcMode {
    /// Colour is already multiplied by alpha.
    Premultiplied,
    /// Straight alpha.
    Coverage,
    /// Alpha byte ignored, treated as 1.
    Opaque,
}

/// What to blend: the destination format, source mode and plane alpha.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Params {
    /// Destination pixel format.
    pub dst_format: DstFormat,
    /// Interpretation of the source pixels.
    pub mode: SrcMode,
    /// Constant alpha, `0xFFFF` opaque.
    pub plane_alpha: u16,
}

/// A read-only pixel surface.
#[derive(Clone, Copy, Debug)]
pub struct Surface<'a> {
    /// Pixel words.
    pub pixels: &'a [u32],
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Row pitch in pixels.
    pub stride: u32,
}

/// A writable pixel surface.
#[derive(Debug)]
pub struct SurfaceMut<'a> {
    /// Pixel words.
    pub pixels: &'a mut [u32],
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Row pitch in pixels.
    pub stride: u32,
}

/// A half-open byte range `[start, end)` of a destination slice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ByteRange {
    /// First byte.
    pub start: usize,
    /// One past the last byte.
    pub end: usize,
}

fn check(len: usize, width: u32, height: u32, stride: u32) -> Result<(), Error> {
    if width == 0 || height == 0 {
        return Ok(());
    }
    if stride < width {
        return Err(Error::BadSurface);
    }
    let need = (height as u64 - 1) * stride as u64 + width as u64;
    if need > len as u64 {
        return Err(Error::BadSurface);
    }
    Ok(())
}

impl Surface<'_> {
    fn validate(&self) -> Result<(), Error> {
        check(self.pixels.len(), self.width, self.height, self.stride)
    }
}

impl SurfaceMut<'_> {
    fn validate(&self) -> Result<(), Error> {
        check(self.pixels.len(), self.width, self.height, self.stride)
    }
}

/// Intersection of `r` with `[0,w) x [0,h)` as `(x0, y0, x1, y1)`.
fn clip_to(r: Rect, w: u32, h: u32) -> (u32, u32, u32, u32) {
    let x0 = r.x.min(w);
    let y0 = r.y.min(h);
    let x1 = (r.x as u64 + r.w as u64).min(w as u64) as u32;
    let y1 = (r.y as u64 + r.h as u64).min(h as u64) as u32;
    (x0, y0, x1.max(x0), y1.max(y0))
}

/// Source window `(sx0, sy0, sx1, sy1)` that is inside both surfaces.
fn window(
    src_rect: Rect,
    (sw, sh): (u32, u32),
    (dw, dh): (u32, u32),
    (dx, dy): (u32, u32),
) -> (u32, u32, u32, u32) {
    let (sx0, sy0, sx1, sy1) = clip_to(src_rect, sw, sh);
    // destination x of source x is x + dx - src_rect.x
    let shx = dx as i64 - src_rect.x as i64;
    let shy = dy as i64 - src_rect.y as i64;
    let lo_x = (sx0 as i64).max(-shx);
    let hi_x = (sx1 as i64).min(dw as i64 - shx);
    let lo_y = (sy0 as i64).max(-shy);
    let hi_y = (sy1 as i64).min(dh as i64 - shy);
    if hi_x <= lo_x || hi_y <= lo_y {
        return (0, 0, 0, 0);
    }
    (lo_x as u32, lo_y as u32, hi_x as u32, hi_y as u32)
}

/// One bit per [`RUN`] pixels of each source row, set where the run holds a
/// pixel with non-zero alpha. Each row starts on a word boundary.
#[derive(Debug)]
pub struct CoverageMap<'a> {
    words: &'a mut [u32],
    width: u32,
    height: u32,
    words_per_row: usize,
}

impl<'a> CoverageMap<'a> {
    /// Number of `u32` words a map of this size needs; `None` on overflow.
    pub fn words_needed(width: u32, height: u32) -> Option<usize> {
        let runs = width.div_ceil(RUN) as usize;
        runs.div_ceil(32).checked_mul(height as usize)
    }

    /// A map for a `width` x `height` source, all runs clear. Fails with
    /// [`Error::BadMap`] if `words` is too small.
    pub fn new(words: &'a mut [u32], width: u32, height: u32) -> Result<Self, Error> {
        let need = Self::words_needed(width, height).ok_or(Error::BadMap)?;
        if words.len() < need {
            return Err(Error::BadMap);
        }
        words[..need].fill(0);
        Ok(Self {
            words,
            width,
            height,
            words_per_row: (width.div_ceil(RUN) as usize).div_ceil(32),
        })
    }

    /// Whether the run `run` of row `y` is set (false outside the map).
    pub fn is_set(&self, y: u32, run: u32) -> bool {
        if y >= self.height || run >= self.width.div_ceil(RUN) {
            return false;
        }
        let w = self.words[y as usize * self.words_per_row + (run / 32) as usize];
        w >> (run % 32) & 1 != 0
    }

    fn put(&mut self, y: u32, run: u32, on: bool) {
        let i = y as usize * self.words_per_row + (run / 32) as usize;
        let bit = 1u32 << (run % 32);
        if on {
            self.words[i] |= bit;
        } else {
            self.words[i] &= !bit;
        }
    }

    /// Sets every run (for an opaque source).
    pub fn set_all(&mut self) {
        for y in 0..self.height {
            for r in 0..self.width.div_ceil(RUN) {
                self.put(y, r, true);
            }
        }
    }

    fn scan_run(&self, src: &Surface, y: u32, run: u32) -> bool {
        let x0 = run * RUN;
        let x1 = (x0 + RUN).min(self.width);
        let base = y as usize * src.stride as usize;
        src.pixels[base + x0 as usize..base + x1 as usize]
            .iter()
            .any(|p| p >> 24 != 0)
    }

    fn check_src(&self, src: &Surface) -> Result<(), Error> {
        src.validate()?;
        if src.width != self.width || src.height != self.height {
            return Err(Error::BadMap);
        }
        Ok(())
    }

    /// Rebuilds the whole map from `src`, whose size must match the map.
    pub fn rebuild_all(&mut self, src: &Surface) -> Result<(), Error> {
        self.check_src(src)?;
        for y in 0..self.height {
            for r in 0..self.width.div_ceil(RUN) {
                let on = self.scan_run(src, y, r);
                self.put(y, r, on);
            }
        }
        Ok(())
    }

    /// Recomputes only the runs that overlap `damage` (clipped to the
    /// source); other bits keep their value. Equal to [`Self::rebuild_all`]
    /// when the damage covers every change since the last rebuild.
    pub fn rebuild_damage(&mut self, src: &Surface, damage: &[Rect]) -> Result<(), Error> {
        self.check_src(src)?;
        for &d in damage {
            let (x0, y0, x1, y1) = clip_to(d, self.width, self.height);
            if x1 <= x0 || y1 <= y0 {
                continue;
            }
            for y in y0..y1 {
                for r in x0 / RUN..=(x1 - 1) / RUN {
                    let on = self.scan_run(src, y, r);
                    self.put(y, r, on);
                }
            }
        }
        Ok(())
    }
}

/// Calls `f(row, x0, x1)` for each maximal span of source pixels
/// `[x0, x1)` that is visited in the window; with a map, only set runs.
fn for_each_span(
    win: (u32, u32, u32, u32),
    map: Option<&CoverageMap>,
    mut f: impl FnMut(u32, u32, u32),
) {
    let (sx0, sy0, sx1, sy1) = win;
    for y in sy0..sy1 {
        let Some(m) = map else {
            f(y, sx0, sx1);
            continue;
        };
        let last = (sx1 - 1) / RUN;
        let mut r = sx0 / RUN;
        while r <= last {
            if !m.is_set(y, r) {
                r += 1;
                continue;
            }
            let start = r;
            while r < last && m.is_set(y, r + 1) {
                r += 1;
            }
            f(y, (start * RUN).max(sx0), ((r + 1) * RUN).min(sx1));
            r += 1;
        }
    }
}

fn div65535(n: u32) -> u32 {
    (n + 32767) / 65535
}

fn blend_px(s: u32, d: u32, mode: SrcMode, plane: u32, fmt: DstFormat) -> u32 {
    let sa = if mode == SrcMode::Opaque {
        255
    } else {
        s >> 24
    };
    if sa == 0 {
        return d;
    }
    let a = div65535(sa * 257 * plane);
    let inv = 65535 - a;
    let mut out = 0u32;
    for shift in [0u32, 8, 16] {
        let sc = (s >> shift) & 0xff;
        let dc = (d >> shift) & 0xff;
        let sw = if mode == SrcMode::Coverage { a } else { plane };
        let v = div65535(sc * sw + dc * inv).min(255);
        out |= v << shift;
    }
    let da = match fmt {
        DstFormat::Xrgb8888 => 255,
        DstFormat::Argb8888 => d >> 24,
    };
    let oa = match fmt {
        DstFormat::Xrgb8888 => 255,
        DstFormat::Argb8888 => div65535(a * 255 + da * inv).min(255),
    };
    out | oa << 24
}

/// Blends `src_rect` of `src` over `dst` with its top-left corner at
/// `dst_pos`, visiting only the runs set in `map` if one is given (the map
/// must match `src`'s size; it is ignored for [`SrcMode::Opaque`]). Returns
/// the number of destination pixels written.
pub fn blend(
    dst: &mut SurfaceMut,
    dst_pos: (u32, u32),
    src: &Surface,
    src_rect: Rect,
    params: &Params,
    map: Option<&CoverageMap>,
) -> Result<u32, Error> {
    let Params {
        dst_format,
        mode,
        plane_alpha,
    } = *params;
    dst.validate()?;
    src.validate()?;
    let map = if mode == SrcMode::Opaque { None } else { map };
    if let Some(m) = map {
        if m.width != src.width || m.height != src.height {
            return Err(Error::BadMap);
        }
    }
    let win = window(
        src_rect,
        (src.width, src.height),
        (dst.width, dst.height),
        dst_pos,
    );
    let (shx, shy) = (
        dst_pos.0 as i64 - src_rect.x as i64,
        dst_pos.1 as i64 - src_rect.y as i64,
    );
    let plane = plane_alpha as u32;
    let mut count = 0u32;
    for_each_span(win, map, |y, x0, x1| {
        let srow = y as usize * src.stride as usize;
        let drow = (y as i64 + shy) as usize * dst.stride as usize;
        let dx0 = (x0 as i64 + shx) as usize;
        for (i, x) in (x0..x1).enumerate() {
            let s = src.pixels[srow + x as usize];
            let d = &mut dst.pixels[drow + dx0 + i];
            *d = blend_px(s, *d, mode, plane, dst_format);
        }
        count += x1 - x0;
    });
    Ok(count)
}

/// Whether a blend with this mode and plane alpha reads the destination
/// (an opaque source at full plane alpha only overwrites it).
pub fn reads_destination(mode: SrcMode, plane_alpha: u16) -> bool {
    !(mode == SrcMode::Opaque && plane_alpha == u16::MAX)
}

/// Writes `source | 0xFF00_0000` over the destination without ever reading a
/// destination pixel, for an opaque source that only overwrites.
///
/// A caller may use it only where [`reads_destination`] is false, that is for
/// [`SrcMode::Opaque`] at plane alpha `0xFFFF`. It then gives the same
/// destination contents as [`blend`], for either [`DstFormat`], which is why
/// it takes no [`Params`]. It takes no coverage map either: every pixel of the
/// clipped rectangle is written, whatever the source alpha byte holds.
///
/// Validation, clipping, errors and the returned number of destination pixels
/// written are those of [`blend`]; [`touched_ranges`] with [`SrcMode::Opaque`]
/// gives the bytes it writes.
pub fn copy_opaque(
    dst: &mut SurfaceMut,
    dst_pos: (u32, u32),
    src: &Surface,
    src_rect: Rect,
) -> Result<u32, Error> {
    dst.validate()?;
    src.validate()?;
    let (sx0, sy0, sx1, sy1) = window(
        src_rect,
        (src.width, src.height),
        (dst.width, dst.height),
        dst_pos,
    );
    let (shx, shy) = (
        dst_pos.0 as i64 - src_rect.x as i64,
        dst_pos.1 as i64 - src_rect.y as i64,
    );
    let width = (sx1 - sx0) as usize;
    for y in sy0..sy1 {
        let from = y as usize * src.stride as usize + sx0 as usize;
        let to = (y as i64 + shy) as usize * dst.stride as usize + (sx0 as i64 + shx) as usize;
        let row = &src.pixels[from..from + width];
        for (d, s) in dst.pixels[to..to + width].iter_mut().zip(row) {
            *d = s | 0xFF00_0000;
        }
    }
    Ok(width as u32 * (sy1 - sy0))
}

/// Destination byte ranges that [`blend`] with the same arguments (`mode` is
/// the source mode; the map is ignored for `Opaque`, as in `blend`) writes
/// (and, if [`reads_destination`], reads first), for cache maintenance.
/// One range per visited span, adjacent ones merged; if `out` is too small
/// the last entry is widened to bound the rest. Returns the entries used.
pub fn touched_ranges(
    dst_size: (u32, u32, u32),
    dst_pos: (u32, u32),
    src_size: (u32, u32),
    src_rect: Rect,
    mode: SrcMode,
    map: Option<&CoverageMap>,
    out: &mut [ByteRange],
) -> Result<usize, Error> {
    let map = if mode == SrcMode::Opaque { None } else { map };
    let (dw, dh, dstride) = dst_size;
    if dw > 0 && dh > 0 && dstride < dw {
        return Err(Error::BadSurface);
    }
    if let Some(m) = map {
        if (m.width, m.height) != src_size {
            return Err(Error::BadMap);
        }
    }
    let win = window(src_rect, src_size, (dw, dh), dst_pos);
    let (shx, shy) = (
        dst_pos.0 as i64 - src_rect.x as i64,
        dst_pos.1 as i64 - src_rect.y as i64,
    );
    if win.2 > win.0 && win.3 > win.1 && out.is_empty() {
        return Err(Error::NoRoom);
    }
    let mut n = 0usize;
    for_each_span(win, map, |y, x0, x1| {
        let row = (y as i64 + shy) as usize * dstride as usize;
        let start = (row + (x0 as i64 + shx) as usize) * 4;
        let end = (row + (x1 as i64 + shx) as usize) * 4;
        if n > 0 && out[n - 1].end == start {
            out[n - 1].end = end;
        } else if n < out.len() {
            out[n] = ByteRange { start, end };
            n += 1;
        } else {
            out[n - 1].end = end;
        }
    });
    Ok(n)
}
