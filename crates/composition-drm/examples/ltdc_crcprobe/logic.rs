//! Pure logic of the `ltdc_crcprobe` example: argument parsing, the
//! checkerboard and the five reference images, the alpha predictions, the
//! CRC-data line parser, the LTDC counter parser and the late-frame count.
//!
//! Nothing here touches a device. The example includes this file with
//! `#[path = "ltdc_crcprobe/logic.rs"] mod logic;` and the integration test
//! `tests/ltdc_crcprobe_logic.rs` includes the same file, so the host tests
//! run under `cargo test --workspace`.

// Each includer uses a different subset of the items.
#![allow(dead_code)]

/// Usage text, printed after a usage error.
pub const USAGE: &str = "usage: ltdc_crcprobe <card> <crtc> <connector> <primary plane> \
<overlay plane> [<plane 3>] [alpha | scale | load K FRAMES F] \
[--case NAME]... [--crc-control SOURCE] [--debugfs DIR] [--modeset] [--hold-ms N]";

/// What the run measures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The 256-entry CRC table of opaque `(v, 0, 0)` references, then the
    /// alpha tests.
    Alpha,
    /// Scaled checkerboards against five CPU-computed references.
    Scale,
    /// Three planes, one blocking commit per frame.
    Load {
        /// Rotating buffers per plane (K).
        buffers: usize,
        /// Frames to commit.
        frames: usize,
        /// The overlay buffer is the mode size divided by this (F), scaled
        /// back to the full screen.
        factor: u32,
    },
}

/// Parsed command line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    /// DRM device path.
    pub card: String,
    /// CRTC object id.
    pub crtc: u32,
    /// Connector object id.
    pub connector: u32,
    /// Primary plane id (the full-screen background).
    pub primary: u32,
    /// Overlay plane id (the plane under test).
    pub overlay: u32,
    /// Third plane id; needed by `load`, switched off by the other modes.
    pub third: Option<u32>,
    /// What to run.
    pub mode: Mode,
    /// `--case`: run only these cases (alpha tests or scale cases).
    pub cases: Vec<String>,
    /// `--crc-control`: write this source name to `crc/control` first.
    pub crc_control: Option<String>,
    /// `--debugfs`: the DRM debugfs directory (default from the card path).
    pub debugfs: Option<String>,
    /// `--modeset`: every alpha and scale commit carries `ALLOW_MODESET` and
    /// the connector and CRTC properties.
    pub modeset: bool,
    /// `--hold-ms`: time between the two CRC reads of a scaled case.
    pub hold_ms: u64,
}

/// Default `--hold-ms`.
pub const DEFAULT_HOLD_MS: u64 = 500;

/// Largest K accepted by `load`.
pub const MAX_BUFFERS: usize = 64;

fn parse_u32(text: &str, what: &str) -> Result<u32, String> {
    text.parse()
        .map_err(|_| format!("{what}: not a number: {text}"))
}

fn parse_usize(text: &str, what: &str) -> Result<usize, String> {
    text.parse()
        .map_err(|_| format!("{what}: not a number: {text}"))
}

/// Parses the command line (without the program name). An empty error
/// means "print the usage only" (`--help`).
pub fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<Options, String> {
    let mut positional = Vec::new();
    let mut cases = Vec::new();
    let mut crc_control = None;
    let mut debugfs = None;
    let mut modeset = false;
    let mut hold_ms = DEFAULT_HOLD_MS;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or(format!("{name} needs a value"));
        match arg.as_str() {
            "-h" | "--help" => return Err(String::new()),
            "--case" => cases.push(value("--case")?),
            "--crc-control" => {
                let source = value("--crc-control")?;
                if source.is_empty() || source.contains(['\n', '/']) {
                    return Err(format!("--crc-control: bad source name {source:?}"));
                }
                crc_control = Some(source);
            }
            "--debugfs" => debugfs = Some(value("--debugfs")?),
            "--modeset" => modeset = true,
            "--hold-ms" => {
                let text = value("--hold-ms")?;
                hold_ms = text
                    .parse()
                    .map_err(|_| format!("--hold-ms: not a number: {text}"))?;
            }
            other if other.starts_with("--") => return Err(format!("unknown option {other}")),
            _ => positional.push(arg),
        }
    }
    if positional.len() < 5 {
        return Err("need <card> <crtc> <connector> <primary plane> <overlay plane>".into());
    }
    let card = positional[0].clone();
    let crtc = parse_u32(&positional[1], "crtc")?;
    let connector = parse_u32(&positional[2], "connector")?;
    let primary = parse_u32(&positional[3], "primary plane")?;
    let overlay = parse_u32(&positional[4], "overlay plane")?;
    let mut rest = &positional[5..];
    let mut third = None;
    if let Some(first) = rest.first() {
        if first.bytes().all(|b| b.is_ascii_digit()) {
            third = Some(parse_u32(first, "plane 3")?);
            rest = &rest[1..];
        }
    }
    let mode = match rest {
        [] => Mode::Alpha,
        [m] if m == "alpha" => Mode::Alpha,
        [m] if m == "scale" => Mode::Scale,
        [m, k, frames, f] if m == "load" => {
            let buffers = parse_usize(k, "load K")?;
            let frames = parse_usize(frames, "load FRAMES")?;
            let factor = parse_u32(f, "load F")?;
            if buffers == 0 || buffers > MAX_BUFFERS {
                return Err(format!("load K must be 1..={MAX_BUFFERS}"));
            }
            if frames < 2 {
                return Err("load FRAMES must be at least 2".into());
            }
            if factor == 0 {
                return Err("load F must be at least 1".into());
            }
            Mode::Load {
                buffers,
                frames,
                factor,
            }
        }
        [m, ..] if m == "load" => return Err("load needs K FRAMES F".into()),
        other => return Err(format!("unknown mode arguments: {}", other.join(" "))),
    };
    if matches!(mode, Mode::Load { .. }) && third.is_none() {
        return Err("load needs <plane 3>".into());
    }
    let ids = [Some(primary), Some(overlay), third];
    for (i, a) in ids.iter().enumerate() {
        if a.is_some() && ids[i + 1..].contains(a) {
            return Err("the planes must be different".into());
        }
    }
    for case in &cases {
        let known = match mode {
            Mode::Alpha => ALPHA_TESTS.iter().any(|t| t.name == case.as_str()),
            Mode::Scale => SCALE_CASES.iter().any(|c| c.name == case.as_str()),
            Mode::Load { .. } => return Err("--case is not used by load".into()),
        };
        if !known {
            return Err(format!("unknown case {case}"));
        }
    }
    Ok(Options {
        card,
        crtc,
        connector,
        primary,
        overlay,
        third,
        mode,
        cases,
        crc_control,
        debugfs,
        modeset,
        hold_ms,
    })
}

impl Options {
    /// Whether the case is selected (no `--case` selects every case).
    pub fn wants(&self, case: &str) -> bool {
        self.cases.is_empty() || self.cases.iter().any(|c| c.as_str() == case)
    }
}

/// The DRM debugfs directory of a card: `/sys/kernel/debug/dri/N` for a
/// path ending in `cardN`, `/sys/kernel/debug/dri/0` otherwise.
pub fn debugfs_dir_for(card: &str) -> String {
    let name = card.rsplit('/').next().unwrap_or(card);
    let minor = name
        .strip_prefix("card")
        .filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        .unwrap_or("0");
    format!("/sys/kernel/debug/dri/{minor}")
}

/// Background grey of the alpha and scale modes (`#202020`).
pub const BACKGROUND: u8 = 0x20;

/// Size and position of the overlay in the alpha mode.
pub const ALPHA_SRC: (u32, u32) = (384, 270);
/// Position of the overlay in the alpha mode.
pub const ALPHA_POS: (i32, i32) = (960, 540);

/// One alpha test: an AR24 buffer holding one value everywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlphaTest {
    /// Name printed on the `TEST` line.
    pub name: &'static str,
    /// Stored `[r, g, b, a]`.
    pub rgba: [u8; 4],
    /// Plane `alpha` property value.
    pub plane_alpha: u16,
}

/// The tests of the 2026-11-27 third run, in its order.
pub const ALPHA_TESTS: [AlphaTest; 7] = [
    AlphaTest {
        name: "red80-a80-plane-ffff",
        rgba: [0x80, 0, 0, 0x80],
        plane_alpha: 0xffff,
    },
    AlphaTest {
        name: "green80-a80-plane-ffff",
        rgba: [0, 0x80, 0, 0x80],
        plane_alpha: 0xffff,
    },
    AlphaTest {
        name: "red80-a80-plane-8000",
        rgba: [0x80, 0, 0, 0x80],
        plane_alpha: 0x8000,
    },
    AlphaTest {
        name: "redff-aff-plane-8000",
        rgba: [0xff, 0, 0, 0xff],
        plane_alpha: 0x8000,
    },
    AlphaTest {
        name: "redff-a80-plane-ffff",
        rgba: [0xff, 0, 0, 0x80],
        plane_alpha: 0xffff,
    },
    AlphaTest {
        name: "red40-a40-plane-ffff",
        rgba: [0x40, 0, 0, 0x40],
        plane_alpha: 0xffff,
    },
    AlphaTest {
        name: "red00-a00-plane-ffff",
        rgba: [0, 0, 0, 0],
        plane_alpha: 0xffff,
    },
];

impl AlphaTest {
    /// The stored colour channel the test looks at: the largest of R, G, B
    /// (the tests store one channel only).
    pub fn channel(&self) -> u8 {
        self.rgba[0].max(self.rgba[1]).max(self.rgba[2])
    }
}

/// `#rrggbbaAA`, as the `TEST` lines print the stored value.
pub fn stored_text([r, g, b, a]: [u8; 4]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}a{a:02x}")
}

fn mul255(a: u32, b: u32) -> u32 {
    a * b / 255
}

/// The 8-bit blend factor: pixel alpha × (plane alpha >> 8) / 255,
/// truncated.
pub fn blend_alpha(pixel_alpha: u8, plane_alpha: u16) -> u32 {
    mul255(u32::from(pixel_alpha), u32::from(plane_alpha >> 8))
}

/// Straight alpha, `⌊Cs·α⌋ + ⌊Cd·(1−α)⌋` on 8-bit values.
pub fn predict_straight(cs: u8, pixel_alpha: u8, plane_alpha: u16, cd: u8) -> u8 {
    let a = blend_alpha(pixel_alpha, plane_alpha);
    let out = mul255(u32::from(cs), a) + mul255(u32::from(cd), 255 - a);
    out.min(255) as u8
}

/// Premultiplied alpha, `⌊Cs·CA⌋ + ⌊Cd·(1−α)⌋` (CA the plane alpha),
/// saturated at 0xff.
pub fn predict_premultiplied(cs: u8, pixel_alpha: u8, plane_alpha: u16, cd: u8) -> u8 {
    let a = blend_alpha(pixel_alpha, plane_alpha);
    let out = mul255(u32::from(cs), u32::from(plane_alpha >> 8)) + mul255(u32::from(cd), 255 - a);
    out.min(255) as u8
}

/// Summary of the reference table: `refs` entries, `distinct` CRCs,
/// `collisions` = `refs - distinct`, `unstable` = entries whose two reads
/// differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableSummary {
    /// Number of references.
    pub refs: usize,
    /// Number of different first-read CRCs.
    pub distinct: usize,
    /// `refs - distinct`.
    pub collisions: usize,
    /// References whose two reads differ.
    pub unstable: usize,
}

/// Summarises `(value, [first read, second read])` table entries.
pub fn table_summary(table: &[(u8, [u32; 2])]) -> TableSummary {
    let mut crcs: Vec<u32> = table.iter().map(|(_, c)| c[0]).collect();
    crcs.sort_unstable();
    crcs.dedup();
    TableSummary {
        refs: table.len(),
        distinct: crcs.len(),
        collisions: table.len() - crcs.len(),
        unstable: table.iter().filter(|(_, c)| c[0] != c[1]).count(),
    }
}

/// The table value whose CRC is `crc`, if exactly one has it.
pub fn table_lookup(table: &[(u8, [u32; 2])], crc: u32) -> Option<u8> {
    let mut found = table.iter().filter(|(_, c)| c[0] == crc);
    let first = found.next()?;
    found.next().is_none().then_some(first.0)
}

/// `TABLE refs=… distinct_crcs=… collisions=… unstable=…`.
pub fn table_line(s: &TableSummary) -> String {
    format!(
        "TABLE refs={} distinct_crcs={} collisions={} unstable={}",
        s.refs, s.distinct, s.collisions, s.unstable
    )
}

/// One scaled case of the `scale` mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScaleCase {
    /// Case name, as the session table has it.
    pub name: &'static str,
    /// Source (buffer) size.
    pub src: (u32, u32),
}

/// Destination of every scaled case and of the references.
pub const SCALE_DST: (i32, i32, u32, u32) = (240, 135, 960, 540);

/// The six cases of the 2026-11-27 run, in its order.
pub const SCALE_CASES: [ScaleCase; 6] = [
    ScaleCase {
        name: "h4-v4",
        src: (240, 135),
    },
    ScaleCase {
        name: "h4-v2",
        src: (240, 270),
    },
    ScaleCase {
        name: "h2-v4",
        src: (480, 135),
    },
    ScaleCase {
        name: "h1.5-v1.5",
        src: (640, 360),
    },
    ScaleCase {
        name: "h3-v3",
        src: (320, 180),
    },
    ScaleCase {
        name: "h1-v1",
        src: (960, 540),
    },
];

/// Red value of the single-pixel checkerboard at `x`,`y`: 0xff where
/// `x + y` is even, 0 elsewhere.
pub fn checker_red(x: u32, y: u32) -> u8 {
    if (x + y) % 2 == 0 {
        0xff
    } else {
        0
    }
}

/// The checkerboard's red channel, row by row.
pub fn checkerboard(width: u32, height: u32) -> Vec<u8> {
    (0..height)
        .flat_map(|y| (0..width).map(move |x| checker_red(x, y)))
        .collect()
}

/// The five ways of scaling the checkerboard that the references model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reference {
    /// Nearest neighbour, `⌊x·sw/dw⌋`.
    Nearest,
    /// Nearest neighbour with the h and v factors swapped (clamped).
    NearestSwapped,
    /// Nearest neighbour sampling at the pixel centre, `⌊(x+½)·sw/dw⌋`.
    NearestCentre,
    /// Bilinear, centre-aligned: `u = (x+½)·sw/dw − ½`, edges clamped.
    BilinearCentre,
    /// Bilinear, corner-aligned: `u = x·(sw−1)/(dw−1)`.
    BilinearCorner,
}

/// Every reference, in the order of the `SCALE` line.
pub const REFERENCES: [Reference; 5] = [
    Reference::Nearest,
    Reference::NearestSwapped,
    Reference::NearestCentre,
    Reference::BilinearCentre,
    Reference::BilinearCorner,
];

impl Reference {
    /// Name on the `SCALE` line.
    pub fn name(self) -> &'static str {
        match self {
            Reference::Nearest => "nearest",
            Reference::NearestSwapped => "nearest-swapped",
            Reference::NearestCentre => "nearest-centre",
            Reference::BilinearCentre => "bilinear-centre",
            Reference::BilinearCorner => "bilinear-corner",
        }
    }
}

fn bilinear(src: &[u8], sw: u32, sh: u32, u: f64, v: f64) -> u8 {
    let u = u.clamp(0.0, f64::from(sw - 1));
    let v = v.clamp(0.0, f64::from(sh - 1));
    let (x0, y0) = (u.floor() as u32, v.floor() as u32);
    let (x1, y1) = ((x0 + 1).min(sw - 1), (y0 + 1).min(sh - 1));
    let (fx, fy) = (u - f64::from(x0), v - f64::from(y0));
    let at = |x: u32, y: u32| f64::from(src[(y * sw + x) as usize]);
    let top = at(x0, y0) * (1.0 - fx) + at(x1, y0) * fx;
    let bottom = at(x0, y1) * (1.0 - fx) + at(x1, y1) * fx;
    let value = top * (1.0 - fy) + bottom * fy;
    (value + 0.5).floor().clamp(0.0, 255.0) as u8
}

fn corner(x: u32, s: u32, d: u32) -> f64 {
    if d > 1 {
        f64::from(x) * f64::from(s - 1) / f64::from(d - 1)
    } else {
        0.0
    }
}

/// The reference image: `src` (`sw`×`sh`, one byte per pixel) scaled to
/// `dw`×`dh` as `kind` models it. Empty sizes give an empty image.
pub fn reference(kind: Reference, src: &[u8], sw: u32, sh: u32, dw: u32, dh: u32) -> Vec<u8> {
    if sw == 0 || sh == 0 || dw == 0 || dh == 0 || src.len() < (sw * sh) as usize {
        return Vec::new();
    }
    let mut out = Vec::with_capacity((dw * dh) as usize);
    let at = |x: u32, y: u32| src[(y.min(sh - 1) * sw + x.min(sw - 1)) as usize];
    let near = |x: u32, s: u32, d: u32| (u64::from(x) * u64::from(s) / u64::from(d)) as u32;
    for y in 0..dh {
        for x in 0..dw {
            let value = match kind {
                Reference::Nearest => at(near(x, sw, dw), near(y, sh, dh)),
                Reference::NearestSwapped => at(near(x, sh, dh), near(y, sw, dw)),
                Reference::NearestCentre => {
                    let c = |x: u32, s: u32, d: u32| {
                        ((2 * u64::from(x) + 1) * u64::from(s) / (2 * u64::from(d))) as u32
                    };
                    at(c(x, sw, dw), c(y, sh, dh))
                }
                Reference::BilinearCentre => {
                    let c = |x: u32, s: u32, d: u32| {
                        (f64::from(x) + 0.5) * f64::from(s) / f64::from(d) - 0.5
                    };
                    bilinear(src, sw, sh, c(x, sw, dw), c(y, sh, dh))
                }
                Reference::BilinearCorner => {
                    bilinear(src, sw, sh, corner(x, sw, dw), corner(y, sh, dh))
                }
            };
            out.push(value);
        }
    }
    out
}

/// Writes a one-channel red image into an XR24/AR24 buffer of `pitch`
/// bytes per row: `[B, G, R, X]` = `[0, 0, red, 0xff]`.
pub fn fill_red(buf: &mut [u8], pitch: usize, width: u32, red: &[u8]) {
    let width = width as usize;
    if width == 0 {
        return;
    }
    for (y, row) in red.chunks(width).enumerate() {
        let Some(line) = buf.get_mut(y * pitch..y * pitch + width * 4) else {
            return;
        };
        for (px, r) in line.chunks_exact_mut(4).zip(row) {
            px.copy_from_slice(&[0, 0, *r, 0xff]);
        }
    }
}

/// Fills `width`×`height` pixels of a buffer of `pitch` bytes per row with
/// one `[r, g, b, a]` value (stored little-endian as `[B, G, R, A]`).
pub fn fill_solid(buf: &mut [u8], pitch: usize, width: u32, height: u32, [r, g, b, a]: [u8; 4]) {
    for y in 0..height as usize {
        let Some(line) = buf.get_mut(y * pitch..y * pitch + width as usize * 4) else {
            return;
        };
        for px in line.chunks_exact_mut(4) {
            px.copy_from_slice(&[b, g, r, a]);
        }
    }
}

/// The colour of buffer `buffer` of load plane `plane` (0 primary, 1
/// overlay, 2 third), as `[r, g, b, a]`. Buffers differ so that every flip
/// changes the picture; the third plane stores pixel alpha 0x40.
pub fn load_colour(plane: usize, buffer: usize) -> [u8; 4] {
    let step = (buffer % 8) as u8 * 0x10;
    match plane {
        0 => [0x20 + step, 0x20 + step, 0x20 + step, 0xff],
        1 => [0x80 + step, 0, 0, 0xff],
        _ => [0, step, 0xff, 0x40],
    }
}

/// The overlay buffer size of `load` for an `output` and factor `F`
/// (each side at least one pixel).
pub fn load_overlay_size(output: (u32, u32), factor: u32) -> (u32, u32) {
    let f = factor.max(1);
    ((output.0 / f).max(1), (output.1 / f).max(1))
}

/// One parsed line of debugfs `crc/data`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrcEntry {
    /// Frame counter, `None` when the driver prints `XXXXXXXXXX`.
    pub frame: Option<u32>,
    /// CRC values (at least one).
    pub values: Vec<u32>,
}

fn hex_u32(token: &str) -> Option<u32> {
    let digits = token.strip_prefix("0x")?;
    if digits.is_empty() || digits.len() > 8 {
        return None;
    }
    u32::from_str_radix(digits, 16).ok()
}

/// Parses one `crc/data` line: a frame counter (`0x%08x`, or `XXXXXXXXXX`)
/// followed by one or more `0x%08x` values.
pub fn parse_crc_line(line: &str) -> Option<CrcEntry> {
    let mut tokens = line.split_whitespace();
    let frame = match tokens.next()? {
        "XXXXXXXXXX" => None,
        other => Some(hex_u32(other)?),
    };
    let values = tokens.map(hex_u32).collect::<Option<Vec<u32>>>()?;
    if values.is_empty() {
        return None;
    }
    Some(CrcEntry { frame, values })
}

/// Splits complete lines off `pending` (the bytes read so far) and parses
/// them; an unparsable line is an error. A trailing partial line stays.
/// The driver ends each entry with a newline and a NUL byte, so both
/// separate entries; empty fragments are ignored.
pub fn take_crc_lines(pending: &mut String) -> Result<Vec<CrcEntry>, String> {
    let mut out = Vec::new();
    while let Some(end) = pending.find(['\n', '\0']) {
        let line: String = pending.drain(..=end).collect();
        let line = line.trim_matches(|c: char| c.is_whitespace() || c == '\0');
        if line.is_empty() {
            continue;
        }
        out.push(parse_crc_line(line).ok_or(format!("bad crc/data line {line:?}"))?);
    }
    Ok(out)
}

/// `0x%08x`.
pub fn crc_text(crc: u32) -> String {
    format!("{crc:#010x}")
}

/// The LTDC counters in the CRTC section of debugfs `state`.
pub const COUNTER_NAMES: [&str; 4] = [
    "transfer_error",
    "fifo_underrun_error",
    "fifo_underrun_warning",
    "fifo_underrun_rotation",
];

/// The counters found in a debugfs `state` text, in [`COUNTER_NAMES`]
/// order; the first `name=value` of each name counts (the first CRTC).
pub fn parse_counters(state: &str) -> Vec<(&'static str, u64)> {
    let mut out = Vec::new();
    for name in COUNTER_NAMES {
        let found = state
            .split(|c: char| c.is_whitespace() || c == ',')
            .filter_map(|token| token.split_once('='))
            .find(|(key, _)| *key == name)
            .and_then(|(_, value)| value.parse().ok());
        if let Some(value) = found {
            out.push((name, value));
        }
    }
    out
}

/// `name=value` pairs joined by spaces, `counters=unavailable` when empty.
pub fn counters_text(counters: &[(&'static str, u64)]) -> String {
    if counters.is_empty() {
        return "counters=unavailable".into();
    }
    counters
        .iter()
        .map(|(n, v)| format!("{n}={v}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// `name_delta=after−before` for the counters both reads have
/// (`counters=unavailable` when none); a counter that went down (a reset)
/// prints a negative delta.
pub fn counter_delta_text(before: &[(&'static str, u64)], after: &[(&'static str, u64)]) -> String {
    let pairs: Vec<String> = after
        .iter()
        .filter_map(|(name, a)| {
            let (_, b) = before.iter().find(|(n, _)| n == name)?;
            Some(format!("{name}_delta={}", *a as i128 - *b as i128))
        })
        .collect();
    if pairs.is_empty() {
        "counters=unavailable".into()
    } else {
        pairs.join(" ")
    }
}

/// The frame period in microseconds from the mode timings, `None` for a
/// zero clock or size.
pub fn period_us(clock_khz: u32, htotal: u16, vtotal: u16) -> Option<u64> {
    let total = u64::from(htotal) * u64::from(vtotal);
    if clock_khz == 0 || total == 0 {
        return None;
    }
    Some(total * 1000 / u64::from(clock_khz))
}

/// Frames late: intervals longer than 1.5 periods.
pub fn count_late(intervals_us: &[u64], period_us: u64) -> usize {
    intervals_us
        .iter()
        .filter(|i| u128::from(**i) * 2 > u128::from(period_us) * 3)
        .count()
}

fn ms3(us: f64) -> String {
    format!("{:.3}", us / 1000.0)
}

/// `LOADRESULT frames= failed= interval_mean_ms= interval_max_ms= late=`,
/// over the intervals between commit returns.
pub fn load_result_line(
    frames: usize,
    failed: usize,
    intervals_us: &[u64],
    period_us: u64,
) -> String {
    let (mean, max) = if intervals_us.is_empty() {
        (0.0, 0)
    } else {
        let sum: u128 = intervals_us.iter().map(|i| u128::from(*i)).sum();
        (
            sum as f64 / intervals_us.len() as f64,
            *intervals_us.iter().max().unwrap_or(&0),
        )
    };
    format!(
        "LOADRESULT frames={frames} failed={failed} interval_mean_ms={} interval_max_ms={} late={}",
        ms3(mean),
        ms3(max as f64),
        count_late(intervals_us, period_us)
    )
}

/// The references whose CRC equals the test's, joined by `,`, or `none`.
pub fn matching_references(test: u32, refs: &[(Reference, u32)]) -> String {
    let names: Vec<&str> = refs
        .iter()
        .filter(|(_, crc)| *crc == test)
        .map(|(r, _)| r.name())
        .collect();
    if names.is_empty() {
        "none".into()
    } else {
        names.join(",")
    }
}
