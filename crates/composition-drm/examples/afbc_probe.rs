//! AFBC probe: commits real Arm AFBC frame buffers, built on the CPU, to
//! Rockchip VOP2 Cluster planes (one Cluster, two Clusters in one request, a
//! five-plane request), and reads the kernel log before and after.
//!
//! The encoder is `afbc_probe/afbc.rs`; its layout is read from source in
//! `docs/afbc-layout-source-2026-12-14.md`. Every superblock is written with
//! uncompressed subblocks, and the quadrant pattern splits on superblock
//! boundaries, so the picture does not depend on the (inferred) subblock
//! order.
//!
//! ```text
//! cargo run -p composition-drm --example afbc_probe -- [options] (--preset NAME | --layer SPEC...)
//! cargo run -p composition-drm --example afbc_probe -- layout WIDTH HEIGHT MODIFIER
//!
//!   --device PATH      DRM device (default /dev/dri/card0); a bare argument works too
//!   --connector ID     connector to use (default: the first connected one)
//!   --layer SPEC       one plane of the request; repeatable
//!   --preset NAME      one-cluster, two-clusters or five-planes (below)
//!   --hold-ms N        how long to leave the commit on screen (default 3000)
//!   --test-only-only   stop after the TEST_ONLY check; nothing is committed
//!
//! SPEC: plane=ID,format=F,modifier=M,src=WxH,dst=X,Y,WxH[,zpos=N][,pattern=quadrants|solid]
//!   plane      plane id (as `props` or `kms_sweep` print it)
//!   format     XR24, AR24, XB24 or AB24 (or XRGB8888, ARGB8888, XBGR8888,
//!              ABGR8888)
//!   modifier   `linear`, a value (`0x0800000000000041`, or decimal), or a
//!              name: `afbc-16x16` or `afbc-32x8`, followed by any of
//!              `-sparse`, `-ytr`, `-cbr` (also `-split`, `-tiled`, `-sc`,
//!              `-db`, `-bch`, `-usm`, which the encoder refuses), e.g.
//!              `afbc-16x16-sparse`, `afbc-32x8-sparse-ytr`
//!   src        framebuffer size; the whole buffer is the source rectangle
//!   dst        position and size on the CRTC (X and Y may be negative)
//!   zpos       value of the plane's `zpos` property
//!   pattern    `quadrants` (default: top left red, top right green, bottom
//!              left blue, bottom right white) or `solid` (magenta)
//! ```
//!
//! `--dump-buffer DIR` is a host-only mode (no DRM device is opened, no
//! DRM master needed; the dumb buffers are replaced by plain memory): for
//! each `--layer SPEC` (only `format`, `modifier`, `src` and `pattern` are
//! used; `plane`, `dst` must still be present to parse, and the modifier must
//! be an AFBC one the encoder builds), or, when no `--layer` is given, for a
//! built-in set (16x16 and 32x8; plain, SPARSE, SPARSE+YTR; quadrants and
//! solid; one odd size that needs padding; XB24/AB24 channel orders), it
//! writes `DIR/<case>.afbc` (the encoded buffer, `Layout::size` bytes, exactly
//! what the DRM modes put in the dumb buffer) and `DIR/<case>.json`:
//! `{"case","width","height","format","modifier","modifier_name","pitch",
//! "offset","size","pattern"}` (`modifier` is `0x` + 16 hex digits). The case
//! name of a `--layer` is `layer-<plane>-<modifier name>-<format>-<pattern>-<W>x<H>`.
//! Each case prints `DUMP case=NAME file=NAME.afbc bytes=N`; the exit status
//! is 0, 1 for an unwritable DIR or a modifier/size the encoder refuses, 2
//! for a usage error (`--preset` is refused). `scripts/afbc-crosscheck.test.sh`
//! decodes these files with `scripts/afbc-decode.py` and compares the
//! pixels with the quadrant colours above (top left red, top right green,
//! bottom left blue, bottom right white; solid is magenta).
//!
//! `layout` prints the encoder's `LAYOUT` line for a size and modifier and
//! touches no device (exit 0, 1 for a refused modifier or size, 2 for a usage
//! error); see `afbc::Layout::describe`.
//!
//! # What it does
//!
//! The program opens the device, becomes DRM master (or exits with status 2
//! saying it could not; it never stops other processes), takes the
//! connector's preferred mode (or, if the CRTC is already running, the mode
//! it runs: no modeset is made then) and a CRTC for it, as `plane_commit`
//! does. It reads every plane's `IN_FORMATS` blob. Before anything is sent,
//! each layer's (format, modifier) pair must be listed in its plane's
//! `IN_FORMATS` (a plane without the blob lists its formats with linear only)
//! and, for an AFBC modifier, be one the encoder can build (Arm AFBC 16x16 or
//! 32x8 with any of YTR, SPARSE, CBR); otherwise it is a usage error
//! (`VERDICT afbc_probe: FAIL usage: ...`, exit 2). Cursor planes are refused.
//!
//! An AFBC layer gets a dumb buffer large enough for the encoder's layout,
//! filled by the encoder, and an ADDFB2 with `DRM_MODE_FB_MODIFIERS`, the
//! modifier, and the encoder's `pitches[0]` and `offsets[0]` (not the dumb
//! buffer's pitch: the VOP2 derives the header stride from it). A linear
//! layer gets a dumb buffer of its `src` size filled with the same colours,
//! and an ADDFB2 without modifiers, as `plane_commit` does.
//!
//! Then, as `plane_commit`:
//!
//! 1. an atomic `TEST_ONLY` commit of all layers;
//! 2. unless `--test-only-only`, the real commit of the same request, even
//!    after a failed `TEST_ONLY`;
//! 3. a hold of `--hold-ms`, then a read of the CRTC `ACTIVE` and of each
//!    layer plane's `FB_ID` and `zpos` (and the modifier of the frame buffer
//!    it shows, by GETFB2);
//! 4. a recovery check: a plain commit of the primary plane alone at 1:1 with
//!    a linear XR24 buffer (the other layer planes off);
//! 5. a restore of the properties the program touched to the values it read
//!    at start (a CRTC that was not active is switched off again).
//!
//! # Presets
//!
//! A preset builds the layers from the planes the CRTC can use. A Cluster
//! plane is one whose `IN_FORMATS` lists an Arm AFBC modifier (vendor byte
//! 0x08), the rule of `docs/platform-capabilities.md` (RK3588). Each layer
//! takes the plane's best listed pair the encoder can build: the modifier
//! with the fewest of YTR and CBR, SPARSE before none, then the format in the
//! order XR24, AB24, XB24, AR24. A plane with no such AFBC pair takes a listed
//! linear pair in the same format order (five-planes only). Sizes are
//! multiples of 32 x 16, so whole superblocks of either size; scaling is 1:1;
//! every layer is `pattern=quadrants`; zpos (where the plane's property is
//! mutable) ascends in layer order, above the primary's current zpos when the
//! primary is not a layer.
//!
//! - `one-cluster`: the first Cluster plane that is not the primary (the
//!   primary itself if it is the only one), half the output, centred, over
//!   the primary, which is left as it is.
//! - `two-clusters`: the first two Cluster planes by id (the primary
//!   included), side by side, each 3/8 of the output wide and half as high.
//! - `five-planes`: the primary, full output, and the next four non-cursor
//!   planes by id as tiles of 1/6 of the output centred on the borders
//!   between the primary's quadrants (so the primary's quadrant centres stay
//!   visible); AFBC on every plane that lists a pair the encoder can build.
//!
//! When any `--layer` is given, the preset is ignored (`PRESET ignored`).
//!
//! # Kernel log
//!
//! Before the first ADDFB2 the program opens `/dev/kmsg` (non-blocking, at
//! its end; needs `CAP_SYSLOG` or `dmesg_restrict` 0); if that fails it runs
//! `dmesg` and keeps its output. At each read point it takes the lines that
//! are new since the previous read, counts them, and prints the ones that
//! contain (case-insensitive) `drm`, `vop2`, `rockchip` or `afbc`, or the
//! RK3572 Cluster AFBC quirk warning `Cluster1 should not be enabled before
//! Cluster0` (`docs/rk3572-vop2-session-2026-12-14.md` §2), at most 200 of
//! them (quirk lines are printed past the cap too). The read points are
//! after the hold (`phase=hold`) and after the restore (`phase=restore`);
//! with `--test-only-only` after `TEST_ONLY` (`phase=test-only`); after a
//! refused ADDFB2 (`phase=addfb2`).
//!
//! # Output
//!
//! ```text
//! DATE / KERNEL / DEVICE / DRIVER / MODE lines, as plane_commit prints them
//! PLANE id 33 Primary possible_on_crtc true zpos 0 cluster yes in_formats 126 formats XR24,...
//! PRESET two-clusters planes=33,45
//! START crtc_active=1 primary=33 primary_fb=90
//! DMESG source=kmsg
//! LAYER plane=33 format=XR24 modifier=0x0800000000000041 name=afbc-16x16-sparse src=704x528 dst=120,276,704x528 zpos=0 pattern=quadrants
//! LAYOUT plane=33 width=704 height=528 modifier=0x0800000000000041 ... (afbc::Layout::describe)
//! ADDFB2 plane=33 ok fb=95
//! TEST_ONLY ok
//! COMMIT ok
//! EXPECT phase=commit "33-tl" x=296 y=408 fx=0.1542 fy=0.3778 rgb=#ff0000
//! HOLD ms=3000
//! STATE plane=33 fb=95 zpos=0 fb_modifier=0x0800000000000041
//! CRTC active=1
//! DMESG-NEW phase=hold count=2 matched=1
//! DMESG-LINE [  123.456789] rockchip-drm display-subsystem: [drm] Cluster1 should not be enabled before Cluster0
//! QUIRK-WARN yes phase=hold
//! RECOVER ok
//! RESTORE ok
//! DMESG-NEW phase=restore count=0 matched=0
//! QUIRK-WARN no phase=restore
//! VERDICT afbc_probe: DONE
//! ```
//!
//! `ADDFB2` is `ok fb=N` or the errno; `TEST_ONLY`, `COMMIT`, `RECOVER` and
//! `RESTORE` are `ok` or the errno (`EINVAL`, `ERANGE`, `ENOSPC`, ... or
//! `errno<N>`). `LAYOUT` comes only for AFBC layers. When more than 200
//! lines match, `DMESG-CUT shown=200 matched=N` follows the shown ones. When
//! the log cannot be read, `DMESG unavailable <reason>` is printed instead of
//! `DMESG source=`, and each read point prints `DMESG-NEW phase=P
//! unavailable` and `QUIRK-WARN unknown phase=P` (a read that fails later
//! prints `DMESG unavailable <reason>` there). `DMESG-CUT` and the
//! `phase=restore` lines are additions to the plan's list of lines.
//!
//! After `COMMIT` come the `EXPECT` lines in the format
//! `scripts/twoplane-expect.py` reads (as `plane_commit` prints them): one per
//! quadrant (`tl`, `tr`, `bl`, `br`) of a `quadrants` layer, one (`ID-solid`)
//! at the centre of a `solid` layer. `x`,`y` is the screen position of the
//! centre of the quadrant as the buffer holds it (for AFBC the split is on a
//! superblock boundary, see `afbc::quadrants`), scaled from `src` to `dst`;
//! `fx`,`fy` are over the output size. A sample is left out when it is off
//! the output or when another layer covers it that does not have a lower
//! zpos (an unknown zpos counts as covering). Planes not named in the request
//! (a primary left as found) are not considered. The values are what the
//! kernel answered; an `ok` is not a picture: judge the display by eye or
//! with `scripts/kvm-snapshot.sh` and `scripts/camera-check.py`.
//!
//! The exit status is 0 after `VERDICT afbc_probe: DONE` (whatever
//! `TEST_ONLY` and the commit answered), 1 after a refused ADDFB2
//! (`VERDICT afbc_probe: FAIL ADDFB2 plane=ID ERRNO`, nothing committed), and
//! 2 for a usage error, a device that cannot be used or a missing DRM master.
//!
//! Host tests: `cargo test -p composition-drm --example afbc_probe`.

#![forbid(unsafe_code)]

#[path = "afbc_probe/afbc.rs"]
mod afbc;

use std::collections::HashMap;
use std::io::{self, Read, Seek, SeekFrom};
use std::process::ExitCode;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use composition_drm::Card;
use drm::buffer::{Buffer, DrmFourcc, DrmModifier, PlanarBuffer};
use drm::control::atomic::AtomicModeReq;
use drm::control::dumbbuffer::DumbBuffer;
use drm::control::{
    connector, crtc, framebuffer, plane, property, AtomicCommitFlags, Device as ControlDevice,
    FbCmd2Flags, ModeTypeFlags, PlaneType, ResourceHandle,
};
use drm::{ClientCapability, Device as BasicDevice};

const USAGE: &str = "usage: afbc_probe [--device PATH] [--connector ID] \
(--preset one-cluster|two-clusters|five-planes | \
--layer plane=ID,format=XR24|AR24|XB24|AB24,modifier=linear|afbc-16x16[-sparse][-ytr][-cbr]|afbc-32x8[...]|0xHEX,src=WxH,dst=X,Y,WxH[,zpos=N][,pattern=quadrants|solid] \
[--layer ...]) [--hold-ms N] [--test-only-only]\n       afbc_probe layout WIDTH HEIGHT MODIFIER\n       afbc_probe --dump-buffer DIR [--layer SPEC...]";

/// The RK3572 commit-time `DRM_WARN` of the Cluster AFBC quirk
/// (`docs/rk3572-vop2-session-2026-12-14.md` §2).
const QUIRK_TEXT: &str = "Cluster1 should not be enabled before Cluster0";

/// Lower-case words that make a new kernel log line worth printing.
const LOG_WORDS: [&str; 4] = ["drm", "vop2", "rockchip", "afbc"];

/// At most this many matching kernel log lines are printed per read.
const LOG_LINE_CAP: usize = 200;

/// The quadrant colours as (R, G, B): top left, top right, bottom left,
/// bottom right (the colours of `plane_commit`).
const QUADRANTS: [[u8; 3]; 4] = [[255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 255, 255]];

/// Names of the quadrants, in the order of `QUADRANTS`.
const QUADRANT_NAMES: [&str; 4] = ["tl", "tr", "bl", "br"];

/// The colour of `pattern=solid`.
const SOLID: [u8; 3] = [255, 0, 255];

/// Format order of the presets.
const FORMAT_PREFERENCE: [afbc::Format; 4] = [
    afbc::Format::Xr24,
    afbc::Format::Ab24,
    afbc::Format::Xb24,
    afbc::Format::Ar24,
];

fn parse_u64(s: &str) -> Option<u64> {
    match s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        Some(hex) => u64::from_str_radix(hex, 16).ok(),
        None => s.parse().ok(),
    }
}

/// `XR24`, `AR24`, `XB24`, `AB24` or the long names.
fn parse_format(text: &str) -> Result<afbc::Format, String> {
    let upper = text.to_ascii_uppercase();
    let name = match upper.as_str() {
        "XRGB8888" => "XR24",
        "ARGB8888" => "AR24",
        "XBGR8888" => "XB24",
        "ABGR8888" => "AB24",
        other => other,
    };
    afbc::Format::from_name(name).ok_or(format!("bad format {text}: use XR24, AR24, XB24 or AB24"))
}

/// AFBC flag names of a modifier name, with their bits.
const FLAG_NAMES: [(&str, u64); 9] = [
    ("ytr", afbc::YTR),
    ("split", afbc::SPLIT),
    ("sparse", afbc::SPARSE),
    ("cbr", afbc::CBR),
    ("tiled", afbc::TILED),
    ("sc", afbc::SC),
    ("db", afbc::DB),
    ("bch", afbc::BCH),
    ("usm", afbc::USM),
];

/// `linear`, a number (hex with `0x`, or decimal), or `afbc-16x16` /
/// `afbc-32x8` with `-flag` suffixes.
fn parse_modifier_text(text: &str) -> Result<u64, String> {
    let lower = text.to_ascii_lowercase();
    if lower == "linear" {
        return Ok(0);
    }
    if let Some(value) = parse_u64(&lower) {
        return Ok(value);
    }
    let rest = lower.strip_prefix("afbc-").ok_or(format!(
        "bad modifier {text}: use linear, a hex value or afbc-16x16[-sparse][-ytr][-cbr]"
    ))?;
    let mut parts = rest.split('-');
    let block = match parts.next() {
        Some("16x16") => afbc::BlockSize::B16x16,
        Some("32x8") => afbc::BlockSize::B32x8,
        _ => return Err(format!("bad modifier {text}: block size 16x16 or 32x8")),
    };
    let mut flags = 0;
    for part in parts {
        let bit = FLAG_NAMES
            .iter()
            .find(|(name, _)| *name == part)
            .map(|(_, bit)| *bit)
            .ok_or(format!("bad modifier {text}: unknown flag {part}"))?;
        if flags & bit != 0 {
            return Err(format!("bad modifier {text}: flag {part} twice"));
        }
        flags |= bit;
    }
    Ok(afbc::modifier(block, flags))
}

/// The name of a modifier in the syntax `parse_modifier_text` takes, or
/// `other` for one it has no name for.
fn modifier_name(value: u64) -> String {
    if value == 0 {
        return "linear".into();
    }
    if value & afbc::VENDOR_AND_TYPE_MASK != afbc::ARM_AFBC_PREFIX {
        return "other".into();
    }
    let block = match value & afbc::BLOCK_SIZE_MASK {
        afbc::BLOCK_SIZE_16X16 => "16x16",
        afbc::BLOCK_SIZE_32X8 => "32x8",
        _ => return "other".into(),
    };
    let mut name = format!("afbc-{block}");
    let mut rest = value & !afbc::VENDOR_AND_TYPE_MASK & !afbc::BLOCK_SIZE_MASK;
    // The order of the usual spelling: sparse first, then ytr, cbr, others.
    let order = [
        "sparse", "ytr", "cbr", "split", "tiled", "sc", "db", "bch", "usm",
    ];
    for word in order {
        let bit = FLAG_NAMES
            .iter()
            .find(|(n, _)| *n == word)
            .map_or(0, |(_, b)| *b);
        if rest & bit != 0 {
            name.push('-');
            name.push_str(word);
            rest &= !bit;
        }
    }
    if rest != 0 {
        return "other".into();
    }
    name
}

/// `WxH`, both non-zero.
fn parse_size(text: &str) -> Result<(u32, u32), String> {
    let (w, h) = text.split_once('x').ok_or(format!("bad size {text}"))?;
    let w: u32 = w.parse().map_err(|_| format!("bad size {text}"))?;
    let h: u32 = h.parse().map_err(|_| format!("bad size {text}"))?;
    if w == 0 || h == 0 || w > 1 << 15 || h > 1 << 15 {
        return Err(format!("size {text} is empty or too large"));
    }
    Ok((w, h))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Pattern {
    /// Four colours, one per quadrant.
    #[default]
    Quadrants,
    /// One colour.
    Solid,
}

impl Pattern {
    fn word(self) -> &'static str {
        match self {
            Pattern::Quadrants => "quadrants",
            Pattern::Solid => "solid",
        }
    }
}

fn parse_pattern(text: &str) -> Result<Pattern, String> {
    match text {
        "quadrants" => Ok(Pattern::Quadrants),
        "solid" => Ok(Pattern::Solid),
        _ => Err(format!("bad pattern {text}: use quadrants or solid")),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Layer {
    plane: u32,
    format: afbc::Format,
    /// 0 for linear.
    modifier: u64,
    src: (u32, u32),
    /// X, Y, width, height on the CRTC.
    dst: (i32, i32, u32, u32),
    zpos: Option<u64>,
    pattern: Pattern,
}

/// Splits a SPEC at commas. A piece without `=` continues the value before
/// it, as in `dst=10,20,640x480`.
fn spec_pairs(spec: &str) -> Result<Vec<(String, String)>, String> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    for piece in spec.split(',') {
        if let Some((key, value)) = piece.split_once('=') {
            pairs.push((key.to_string(), value.to_string()));
        } else if let Some(last) = pairs.last_mut() {
            last.1.push(',');
            last.1.push_str(piece);
        } else {
            return Err(format!("bad layer {spec}: {piece} is not key=value"));
        }
    }
    Ok(pairs)
}

fn parse_layer(spec: &str) -> Result<Layer, String> {
    let number = |text: &str| -> Result<u64, String> {
        text.parse().map_err(|_| format!("bad number {text}"))
    };
    let (mut plane, mut format, mut modifier, mut src, mut dst) = (None, None, None, None, None);
    let mut zpos = None;
    let mut pattern = Pattern::Quadrants;
    for (key, value) in spec_pairs(spec)? {
        match key.as_str() {
            "plane" => plane = Some(u32::try_from(number(&value)?).map_err(|_| "bad plane id")?),
            "format" => format = Some(parse_format(&value)?),
            "modifier" => modifier = Some(parse_modifier_text(&value)?),
            "src" => src = Some(parse_size(&value)?),
            "dst" => {
                let parts: Vec<&str> = value.split(',').collect();
                let [x, y, size] = parts[..] else {
                    return Err(format!("dst takes X,Y,WxH, not {value}"));
                };
                let coordinate = |t: &str| t.parse::<i32>().map_err(|_| format!("bad number {t}"));
                let (w, h) = parse_size(size)?;
                dst = Some((coordinate(x)?, coordinate(y)?, w, h));
            }
            "zpos" => zpos = Some(number(&value)?),
            "pattern" => pattern = parse_pattern(&value)?,
            other => return Err(format!("unknown layer key {other}")),
        }
    }
    Ok(Layer {
        plane: plane.ok_or("layer needs plane=ID")?,
        format: format.ok_or("layer needs format=")?,
        modifier: modifier.ok_or("layer needs modifier= (linear, a value or a name)")?,
        src: src.ok_or("layer needs src=WxH")?,
        dst: dst.ok_or("layer needs dst=X,Y,WxH")?,
        zpos,
        pattern,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Preset {
    OneCluster,
    TwoClusters,
    FivePlanes,
}

impl Preset {
    fn name(self) -> &'static str {
        match self {
            Preset::OneCluster => "one-cluster",
            Preset::TwoClusters => "two-clusters",
            Preset::FivePlanes => "five-planes",
        }
    }
}

fn parse_preset(text: &str) -> Result<Preset, String> {
    match text {
        "one-cluster" => Ok(Preset::OneCluster),
        "two-clusters" => Ok(Preset::TwoClusters),
        "five-planes" => Ok(Preset::FivePlanes),
        _ => Err(format!(
            "bad preset {text}: use one-cluster, two-clusters or five-planes"
        )),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Options {
    device: String,
    connector: Option<u32>,
    layers: Vec<Layer>,
    preset: Option<Preset>,
    hold_ms: u64,
    test_only_only: bool,
    /// `--dump-buffer DIR`: host-only, write the encoded buffers there.
    dump_dir: Option<String>,
}

/// Parses the arguments after the program name. An empty error asks for the
/// usage text alone.
fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<Options, String> {
    let mut options = Options {
        device: "/dev/dri/card0".into(),
        connector: None,
        layers: Vec::new(),
        preset: None,
        hold_ms: 3000,
        test_only_only: false,
        dump_dir: None,
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or(format!("{name} needs a value"));
        match arg.as_str() {
            "--device" => options.device = value("--device")?,
            "--connector" => {
                let text = value("--connector")?;
                options.connector = Some(text.parse().map_err(|_| format!("bad number {text}"))?);
            }
            "--layer" => {
                let layer = parse_layer(&value("--layer")?)?;
                if options.layers.iter().any(|l| l.plane == layer.plane) {
                    return Err(format!("plane {} is named twice", layer.plane));
                }
                options.layers.push(layer);
            }
            "--preset" => {
                if options.preset.is_some() {
                    return Err("--preset is given twice".into());
                }
                options.preset = Some(parse_preset(&value("--preset")?)?);
            }
            "--hold-ms" => {
                let text = value("--hold-ms")?;
                options.hold_ms = text.parse().map_err(|_| format!("bad number {text}"))?;
            }
            "--test-only-only" => options.test_only_only = true,
            "--dump-buffer" => options.dump_dir = Some(value("--dump-buffer")?),
            "-h" | "--help" => return Err(String::new()),
            other if other.starts_with('-') => return Err(format!("unknown option {other}")),
            other => options.device = other.to_string(),
        }
    }
    if options.dump_dir.is_some() {
        if options.preset.is_some() {
            return Err("--dump-buffer takes --layer, not --preset".into());
        }
        return Ok(options);
    }
    if options.layers.is_empty() && options.preset.is_none() {
        return Err("a --preset or at least one --layer is needed".into());
    }
    Ok(options)
}

/// The kind of a plane, from its `type` property.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Primary,
    Overlay,
    Cursor,
}

/// The `zpos` property of a plane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ZposInfo {
    min: u64,
    max: u64,
    current: u64,
    mutable: bool,
}

/// What the gating and the presets need to know of a plane; no device
/// handles, so that tests can build it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct PlaneDesc {
    id: u32,
    kind: Kind,
    /// The plane's format list (`GETPLANE`).
    formats: Vec<u32>,
    /// The (format, modifier) pairs of `IN_FORMATS`; `None` when the plane
    /// has no such property.
    in_formats: Option<Vec<(u32, u64)>>,
    zpos: Option<ZposInfo>,
}

impl PlaneDesc {
    /// True if the plane lists `(fourcc, modifier)`. Without `IN_FORMATS`
    /// only linear is listed, for the formats of the plane's format list.
    fn lists(&self, fourcc: u32, modifier: u64) -> bool {
        match &self.in_formats {
            Some(pairs) => pairs.contains(&(fourcc, modifier)),
            None => modifier == 0 && self.formats.contains(&fourcc),
        }
    }

    /// A Cluster plane lists an Arm AFBC modifier (vendor byte 0x08).
    fn is_cluster(&self) -> bool {
        self.in_formats
            .iter()
            .flatten()
            .any(|(_, modifier)| modifier >> 56 == 0x08)
    }

    /// The best listed (format, modifier) pair the encoder can build, if
    /// any: the fewest of YTR and CBR, SPARSE before none, then the format
    /// order of `FORMAT_PREFERENCE`.
    fn best_afbc(&self) -> Option<(afbc::Format, u64)> {
        let pairs = self.in_formats.as_ref()?;
        pairs
            .iter()
            .filter_map(|&(fourcc, modifier)| {
                let rank = FORMAT_PREFERENCE
                    .iter()
                    .position(|f| f.fourcc() == fourcc)?;
                let m = afbc::parse_modifier(modifier).ok()?;
                let key = (u8::from(m.ytr) + u8::from(m.cbr), !m.sparse, rank, modifier);
                Some((key, (FORMAT_PREFERENCE[rank], modifier)))
            })
            .min_by_key(|(key, _)| *key)
            .map(|(_, pair)| pair)
    }

    /// `best_afbc`, or else a listed linear pair in the preset format order.
    fn best_pair(&self) -> Option<(afbc::Format, u64)> {
        self.best_afbc().or_else(|| {
            FORMAT_PREFERENCE
                .into_iter()
                .find(|f| self.lists(f.fourcc(), 0))
                .map(|f| (f, 0))
        })
    }
}

/// Checks one layer against its plane: the pair must be listed, an AFBC
/// modifier must be one the encoder builds, a zpos needs the property.
/// Returns the encoder's layout for an AFBC layer.
fn gate(layer: &Layer, plane: &PlaneDesc) -> Result<Option<afbc::Layout>, String> {
    if plane.kind == Kind::Cursor {
        return Err(format!("plane {} is a cursor plane", plane.id));
    }
    if layer.zpos.is_some() && plane.zpos.is_none() {
        return Err(format!("plane {} has no zpos property", plane.id));
    }
    if !plane.lists(layer.format.fourcc(), layer.modifier) {
        return Err(format!(
            "plane {} does not list {} with modifier {:#018x} ({}){}",
            plane.id,
            layer.format.name(),
            layer.modifier,
            modifier_name(layer.modifier),
            if plane.in_formats.is_some() {
                " in IN_FORMATS"
            } else {
                " (no IN_FORMATS: linear only)"
            }
        ));
    }
    if layer.modifier == 0 {
        return Ok(None);
    }
    let modifier = afbc::parse_modifier(layer.modifier)
        .map_err(|e| format!("plane {}: the encoder cannot build it: {e}", plane.id))?;
    let layout = afbc::Layout::new(layer.src.0, layer.src.1, modifier)
        .map_err(|e| format!("plane {}: {e}", plane.id))?;
    Ok(Some(layout))
}

/// `v` rounded down to a multiple of `to`, at least `to`.
fn round_down(v: u32, to: u32) -> u32 {
    (v / to * to).max(to)
}

/// Gives each layer the next zpos above the one before (above the primary's
/// current zpos when the primary is not a layer), within the plane's range;
/// a plane with an immutable zpos, or out of range, gets none.
fn assign_zpos(layers: &mut [Layer], planes: &[PlaneDesc], primary: u32) {
    let find = |id: u32| planes.iter().find(|p| p.id == id);
    let mut previous = if layers.iter().any(|l| l.plane == primary) {
        None
    } else {
        find(primary).and_then(|p| p.zpos).map(|z| z.current)
    };
    for layer in layers.iter_mut() {
        layer.zpos = None;
        let Some(z) = find(layer.plane).and_then(|p| p.zpos).filter(|z| z.mutable) else {
            continue;
        };
        let want = previous.map_or(z.min, |p| (p + 1).max(z.min));
        if want <= z.max {
            layer.zpos = Some(want);
            previous = Some(want);
        }
    }
}

/// The layers of a preset, from the planes of the CRTC (in id order).
fn preset_layers(
    preset: Preset,
    planes: &[PlaneDesc],
    primary: u32,
    output: (u32, u32),
) -> Result<Vec<Layer>, String> {
    let (ow, oh) = output;
    let usable: Vec<&PlaneDesc> = planes.iter().filter(|p| p.kind != Kind::Cursor).collect();
    let clusters: Vec<&PlaneDesc> = usable.iter().copied().filter(|p| p.is_cluster()).collect();
    let afbc_layer = |plane: &PlaneDesc, src: (u32, u32), at: (i32, i32)| {
        let (format, modifier) = plane.best_afbc().ok_or(format!(
            "plane {} lists no AFBC pair the encoder can build",
            plane.id
        ))?;
        Ok::<Layer, String>(Layer {
            plane: plane.id,
            format,
            modifier,
            src,
            dst: (at.0, at.1, src.0, src.1),
            zpos: None,
            pattern: Pattern::Quadrants,
        })
    };
    let no_cluster =
        || "no Cluster plane (none lists an Arm AFBC modifier) on the CRTC".to_string();
    let mut layers = match preset {
        Preset::OneCluster => {
            let plane = clusters
                .iter()
                .find(|p| p.id != primary)
                .or_else(|| clusters.first())
                .ok_or_else(no_cluster)?;
            let size = (round_down(ow / 2, 32), round_down(oh / 2, 16));
            let at = (
                (ow.saturating_sub(size.0) / 2) as i32,
                (oh.saturating_sub(size.1) / 2) as i32,
            );
            vec![afbc_layer(plane, size, at)?]
        }
        Preset::TwoClusters => {
            if clusters.len() < 2 {
                return Err(format!(
                    "{} Cluster plane(s) on the CRTC, two-clusters needs 2",
                    clusters.len()
                ));
            }
            let size = (round_down(ow * 3 / 8, 32), round_down(oh / 2, 16));
            let y = (oh.saturating_sub(size.1) / 2) as i32;
            vec![
                afbc_layer(clusters[0], size, ((ow / 16) as i32, y))?,
                afbc_layer(clusters[1], size, ((ow / 2 + ow / 16) as i32, y))?,
            ]
        }
        Preset::FivePlanes => {
            let first = usable
                .iter()
                .find(|p| p.id == primary)
                .ok_or(format!("primary plane {primary} is not usable"))?;
            let mut chosen = vec![*first];
            chosen.extend(usable.iter().copied().filter(|p| p.id != primary).take(4));
            if chosen.len() < 5 {
                return Err(format!(
                    "{} non-cursor plane(s) on the CRTC, five-planes needs 5",
                    chosen.len()
                ));
            }
            let tile = (round_down(ow / 6, 32), round_down(oh / 6, 16));
            let centres = [
                (ow / 2, oh / 4),
                (ow / 4, oh / 2),
                (ow * 3 / 4, oh / 2),
                (ow / 2, oh * 3 / 4),
            ];
            let mut layers = Vec::new();
            for (i, plane) in chosen.into_iter().enumerate() {
                let (src, at) = if i == 0 {
                    (output, (0, 0))
                } else {
                    let (cx, cy) = centres[i - 1];
                    (
                        tile,
                        (
                            cx as i32 - (tile.0 / 2) as i32,
                            cy as i32 - (tile.1 / 2) as i32,
                        ),
                    )
                };
                let (format, modifier) = plane.best_pair().ok_or(format!(
                    "plane {} lists no pair the encoder or a linear buffer can serve",
                    plane.id
                ))?;
                layers.push(Layer {
                    plane: plane.id,
                    format,
                    modifier,
                    src,
                    dst: (at.0, at.1, src.0, src.1),
                    zpos: None,
                    pattern: Pattern::Quadrants,
                });
            }
            layers
        }
    };
    assign_zpos(&mut layers, planes, primary);
    Ok(layers)
}

/// Where a layer's buffer splits into quadrants: for AFBC the split of
/// `afbc::quadrants` (on a superblock boundary), for linear the half rounded
/// up (the first column of the right half is `ceil(w / 2)`).
fn quadrant_split(layer: &Layer) -> (u32, u32) {
    let (w, h) = layer.src;
    if layer.modifier != 0 {
        if let Ok(m) = afbc::parse_modifier(layer.modifier) {
            let (bw, bh) = (m.block.width(), m.block.height());
            return (
                (w / 2 / bw * bw).max(bw.min(w)),
                (h / 2 / bh * bh).max(bh.min(h)),
            );
        }
    }
    (w.div_ceil(2), h.div_ceil(2))
}

fn covers(layer: &Layer, x: i64, y: i64) -> bool {
    let (lx, ly, w, h) = layer.dst;
    (i64::from(lx)..i64::from(lx) + i64::from(w)).contains(&x)
        && (i64::from(ly)..i64::from(ly) + i64::from(h)).contains(&y)
}

/// The samples of a layer: (name, buffer x * 2, buffer y * 2, colour).
fn samples(layer: &Layer) -> Vec<(&'static str, u64, u64, [u8; 3])> {
    let (w, h) = layer.src;
    match layer.pattern {
        Pattern::Solid => vec![("solid", u64::from(w), u64::from(h), SOLID)],
        Pattern::Quadrants => {
            let (sx, sy) = quadrant_split(layer);
            let columns = [(0, sx), (sx, w)];
            let rows = [(0, sy), (sy, h)];
            let mut out = Vec::new();
            for (q, colour) in QUADRANTS.into_iter().enumerate() {
                let (x0, x1) = columns[q & 1];
                let (y0, y1) = rows[q >> 1];
                if x0 < x1 && y0 < y1 {
                    out.push((
                        QUADRANT_NAMES[q],
                        u64::from(x0 + x1),
                        u64::from(y0 + y1),
                        colour,
                    ));
                }
            }
            out
        }
    }
}

/// The `EXPECT phase=commit` lines for the committed layers on an output of
/// `output` pixels.
fn expect_lines(layers: &[Layer], output: (u32, u32)) -> Vec<String> {
    let mut lines = Vec::new();
    for layer in layers {
        let (dx, dy, dw, dh) = layer.dst;
        let (sw, sh) = layer.src;
        for (name, x2, y2, [r, g, b]) in samples(layer) {
            // Buffer position (doubled) scaled from src to dst.
            let x = i64::from(dx) + (x2 * u64::from(dw) / (2 * u64::from(sw))) as i64;
            let y = i64::from(dy) + (y2 * u64::from(dh) / (2 * u64::from(sh))) as i64;
            if x < 0 || y < 0 || x >= i64::from(output.0) || y >= i64::from(output.1) {
                continue;
            }
            // Another layer hides the sample unless it is known to be below.
            let hidden = layers.iter().any(|other| {
                other.plane != layer.plane
                    && covers(other, x, y)
                    && !matches!((other.zpos, layer.zpos), (Some(o), Some(l)) if o < l)
            });
            if hidden {
                continue;
            }
            lines.push(format!(
                "EXPECT phase=commit \"{}-{name}\" x={x} y={y} fx={:.4} fy={:.4} rgb=#{r:02x}{g:02x}{b:02x}",
                layer.plane,
                x as f64 / f64::from(output.0),
                y as f64 / f64::from(output.1),
            ));
        }
    }
    lines
}

/// True for a kernel log line worth printing.
fn log_line_matches(line: &str) -> bool {
    if line.contains(QUIRK_TEXT) {
        return true;
    }
    let lower = line.to_ascii_lowercase();
    LOG_WORDS.iter().any(|word| lower.contains(word))
}

/// The `DMESG-NEW`, `DMESG-LINE`, `DMESG-CUT` and `QUIRK-WARN` lines for the
/// kernel log lines `new` since the last read.
fn dmesg_report(phase: &str, new: &[String]) -> Vec<String> {
    let matched: Vec<&String> = new.iter().filter(|l| log_line_matches(l)).collect();
    let quirk = new.iter().any(|l| l.contains(QUIRK_TEXT));
    let mut out = vec![format!(
        "DMESG-NEW phase={phase} count={} matched={}",
        new.len(),
        matched.len()
    )];
    for (i, line) in matched.iter().enumerate() {
        if i < LOG_LINE_CAP || line.contains(QUIRK_TEXT) {
            out.push(format!("DMESG-LINE {line}"));
        }
    }
    if matched.len() > LOG_LINE_CAP {
        out.push(format!(
            "DMESG-CUT shown={LOG_LINE_CAP} matched={}",
            matched.len()
        ));
    }
    out.push(format!(
        "QUIRK-WARN {} phase={phase}",
        if quirk { "yes" } else { "no" }
    ));
    out
}

/// One `/dev/kmsg` record (`PRI,SEQ,TS_USEC,FLAGS[,...];MESSAGE\n` plus
/// continuation lines) as `[SECONDS.MICROS] MESSAGE`.
fn parse_kmsg_record(record: &str) -> Option<String> {
    let (prefix, rest) = record.split_once(';')?;
    let message = rest.lines().next().unwrap_or("");
    let usec: u64 = prefix.split(',').nth(2)?.parse().ok()?;
    Some(format!(
        "[{:>5}.{:06}] {message}",
        usec / 1_000_000,
        usec % 1_000_000
    ))
}

/// The lines of `after` that come after the whole of `before`: after the
/// last occurrence of `before`'s last line. If that line is gone (the ring
/// wrapped), every line of `after` counts as new.
fn new_lines(before: &[String], after: &[String]) -> Vec<String> {
    let Some(last) = before.last() else {
        return after.to_vec();
    };
    match after.iter().rposition(|l| l == last) {
        Some(i) => after[i + 1..].to_vec(),
        None => after.to_vec(),
    }
}

/// Where the kernel log comes from.
enum Klog {
    /// `/dev/kmsg`, non-blocking, read up to the newest record each time.
    Kmsg(std::fs::File),
    /// The `dmesg` command; the output of the last run.
    Dmesg(Vec<String>),
}

fn open_kmsg() -> io::Result<std::fs::File> {
    let mut file = std::fs::File::open("/dev/kmsg")?;
    rustix::io::ioctl_fionbio(&file, true).map_err(io::Error::from)?;
    file.seek(SeekFrom::End(0))?;
    Ok(file)
}

fn run_dmesg() -> Result<Vec<String>, String> {
    let output = std::process::Command::new("dmesg")
        .output()
        .map_err(|e| format!("cannot run dmesg: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "dmesg exited with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::to_string)
        .collect())
}

impl Klog {
    fn open() -> Result<Klog, String> {
        match open_kmsg() {
            Ok(file) => Ok(Klog::Kmsg(file)),
            Err(kmsg) => match run_dmesg() {
                Ok(lines) => Ok(Klog::Dmesg(lines)),
                Err(dmesg) => Err(format!("/dev/kmsg: {kmsg}; {dmesg}")),
            },
        }
    }

    fn source(&self) -> &'static str {
        match self {
            Klog::Kmsg(_) => "kmsg",
            Klog::Dmesg(_) => "dmesg",
        }
    }

    /// The lines new since the last read.
    fn take_new(&mut self) -> Result<Vec<String>, String> {
        match self {
            Klog::Kmsg(file) => {
                let mut lines = Vec::new();
                let mut buf = vec![0u8; 16 * 1024];
                // A bound, so that a log that never stops cannot hold us.
                for _ in 0..100_000 {
                    match file.read(&mut buf) {
                        Ok(0) => break,
                        Ok(n) => {
                            if let Some(line) =
                                parse_kmsg_record(&String::from_utf8_lossy(&buf[..n]))
                            {
                                lines.push(line);
                            }
                        }
                        Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                        Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                        // EPIPE: records were overwritten; the next read
                        // goes on from the oldest one left.
                        Err(e) if e.raw_os_error() == Some(32) => {
                            lines.push("[lost] (kernel log records overwritten)".into())
                        }
                        Err(e) => return Err(format!("/dev/kmsg read: {e}")),
                    }
                }
                Ok(lines)
            }
            Klog::Dmesg(before) => {
                let now = run_dmesg()?;
                let new = new_lines(before, &now);
                *before = now;
                Ok(new)
            }
        }
    }
}

/// Prints the read point `phase` of the kernel log.
fn log_point(klog: &mut Option<Klog>, phase: &str) {
    match klog {
        Some(log) => match log.take_new() {
            Ok(new) => {
                for line in dmesg_report(phase, &new) {
                    println!("{line}");
                }
            }
            Err(reason) => {
                println!("DMESG unavailable {reason}");
                println!("QUIRK-WARN unknown phase={phase}");
                *klog = None;
            }
        },
        None => {
            println!("DMESG-NEW phase={phase} unavailable");
            println!("QUIRK-WARN unknown phase={phase}");
        }
    }
}

/// One check's outcome: `Ok` if accepted, the errno otherwise.
type Check = Result<(), i32>;

fn errno_name(errno: i32) -> String {
    let name = match errno {
        1 => "EPERM",
        2 => "ENOENT",
        4 => "EINTR",
        5 => "EIO",
        7 => "E2BIG",
        11 => "EAGAIN",
        12 => "ENOMEM",
        13 => "EACCES",
        14 => "EFAULT",
        16 => "EBUSY",
        19 => "ENODEV",
        22 => "EINVAL",
        28 => "ENOSPC",
        34 => "ERANGE",
        35 => "EDEADLK",
        95 => "EOPNOTSUPP",
        _ => return format!("errno{errno}"),
    };
    name.into()
}

fn result_line(name: &str, check: Check) -> String {
    match check {
        Ok(()) => format!("{name} ok"),
        Err(errno) => format!("{name} {}", errno_name(errno)),
    }
}

fn layer_line(layer: &Layer) -> String {
    let (x, y, w, h) = layer.dst;
    format!(
        "LAYER plane={} format={} modifier={:#018x} name={} src={}x{} dst={x},{y},{w}x{h} zpos={} pattern={}",
        layer.plane,
        layer.format.name(),
        layer.modifier,
        modifier_name(layer.modifier),
        layer.src.0,
        layer.src.1,
        layer.zpos.map_or("none".to_string(), |z| z.to_string()),
        layer.pattern.word()
    )
}

/// Current UTC time as ISO 8601, without a date crate.
fn utc_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Days to civil date, after Howard Hinnant's `civil_from_days`.
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    let rem = secs % 86_400;
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem / 60 % 60,
        rem % 60
    )
}

fn fourcc_text(code: u32) -> String {
    let text: String = code
        .to_le_bytes()
        .iter()
        .map(|b| {
            if b.is_ascii_graphic() || *b == b' ' {
                *b as char
            } else {
                '?'
            }
        })
        .collect();
    text.trim_end().to_string()
}

/// Parses an `IN_FORMATS` blob (`struct drm_format_modifier_blob`) into
/// (format, modifier) pairs, in blob order.
fn parse_in_formats(blob: &[u8]) -> Vec<(u32, u64)> {
    let u32_at = |offset: usize| {
        blob.get(offset..offset + 4)
            .and_then(|b| b.try_into().ok())
            .map(u32::from_ne_bytes)
    };
    let u64_at = |offset: usize| {
        blob.get(offset..offset + 8)
            .and_then(|b| b.try_into().ok())
            .map(u64::from_ne_bytes)
    };
    let mut pairs = Vec::new();
    let (Some(count_formats), Some(formats_offset), Some(count_modifiers), Some(modifiers_offset)) =
        (u32_at(8), u32_at(12), u32_at(16), u32_at(20))
    else {
        return pairs;
    };
    for m in 0..count_modifiers as usize {
        let base = modifiers_offset as usize + m * 24;
        let (Some(mask), Some(first), Some(modifier)) =
            (u64_at(base), u32_at(base + 8), u64_at(base + 16))
        else {
            break;
        };
        for bit in 0..64usize {
            let index = first as usize + bit;
            if mask & (1 << bit) == 0 || index >= count_formats as usize {
                continue;
            }
            if let Some(format) = u32_at(formats_offset as usize + index * 4) {
                pairs.push((format, modifier));
            }
        }
    }
    pairs
}

/// A property of an object: handle, value at the time of the read, whether
/// userspace may set it, and its range if it is an unsigned range.
#[derive(Clone, Copy)]
struct Prop {
    handle: property::Handle,
    value: u64,
    mutable: bool,
    range: Option<(u64, u64)>,
}

type Props = HashMap<String, Prop>;

fn named_properties<H: ResourceHandle>(card: &Card, handle: H) -> io::Result<Props> {
    let set = card.get_properties(handle)?;
    let mut named = HashMap::new();
    for (prop, value) in set.iter() {
        let info = card.get_property(*prop)?;
        let range = match info.value_type() {
            property::ValueType::UnsignedRange(min, max) => Some((*min, *max)),
            _ => None,
        };
        named.insert(
            info.name().to_string_lossy().into_owned(),
            Prop {
                handle: *prop,
                value: *value,
                mutable: info.mutable(),
                range,
            },
        );
    }
    Ok(named)
}

fn prop(props: &Props, name: &str) -> io::Result<Prop> {
    props
        .get(name)
        .copied()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("no property {name}")))
}

fn fail(what: &str) -> impl Fn(io::Error) -> String + '_ {
    move |e| format!("{what}: {e}")
}

fn errno_of(error: &io::Error) -> i32 {
    error.raw_os_error().unwrap_or(-1)
}

/// How the program ended when it did not reach `DONE`.
#[derive(Debug)]
enum Failure {
    /// Usage, device or DRM master: exit 2.
    Usage(String),
    /// The kernel refused an ADDFB2: exit 1.
    Refused(String),
}

impl From<String> for Failure {
    fn from(message: String) -> Failure {
        Failure::Usage(message)
    }
}

impl From<&str> for Failure {
    fn from(message: &str) -> Failure {
        Failure::Usage(message.into())
    }
}

/// A plane the program may touch.
struct PlaneInfo {
    handle: plane::Handle,
    desc: PlaneDesc,
    props: Props,
}

impl PlaneInfo {
    fn id(&self) -> u32 {
        u32::from(self.handle)
    }
}

/// A dumb buffer and the framebuffer made from it.
struct Fb {
    dumb: DumbBuffer,
    fb: framebuffer::Handle,
}

/// What ADDFB2 gets: one plane, with or without a modifier.
struct FbDesc {
    size: (u32, u32),
    format: DrmFourcc,
    modifier: Option<DrmModifier>,
    pitch: u32,
    offset: u32,
    handle: drm::buffer::Handle,
}

impl PlanarBuffer for FbDesc {
    fn size(&self) -> (u32, u32) {
        self.size
    }
    fn format(&self) -> DrmFourcc {
        self.format
    }
    fn modifier(&self) -> Option<DrmModifier> {
        self.modifier
    }
    fn pitches(&self) -> [u32; 4] {
        [self.pitch, 0, 0, 0]
    }
    fn handles(&self) -> [Option<drm::buffer::Handle>; 4] {
        [Some(self.handle), None, None, None]
    }
    fn offsets(&self) -> [u32; 4] {
        [self.offset, 0, 0, 0]
    }
}

fn drm_fourcc(format: afbc::Format) -> DrmFourcc {
    match format {
        afbc::Format::Xr24 => DrmFourcc::Xrgb8888,
        afbc::Format::Ar24 => DrmFourcc::Argb8888,
        afbc::Format::Xb24 => DrmFourcc::Xbgr8888,
        afbc::Format::Ab24 => DrmFourcc::Abgr8888,
    }
}

fn packed(format: afbc::Format, [r, g, b]: [u8; 3]) -> u32 {
    format.pack(afbc::Rgba(r, g, b, 0xff))
}

/// Fills a linear 32 bpp buffer: the quadrant colours split at
/// `quadrant_split`, or the solid colour, as the format's little-endian
/// values.
fn fill_linear(buf: &mut [u8], pitch: usize, layer: &Layer) {
    let (w, h) = layer.src;
    let (sx, sy) = quadrant_split(layer);
    let colours = QUADRANTS.map(|c| packed(layer.format, c));
    let solid = packed(layer.format, SOLID);
    for y in 0..h {
        for x in 0..w {
            let value = match layer.pattern {
                Pattern::Solid => solid,
                Pattern::Quadrants => colours[usize::from(x >= sx) + 2 * usize::from(y >= sy)],
            };
            let at = y as usize * pitch + x as usize * 4;
            buf[at..at + 4].copy_from_slice(&value.to_le_bytes());
        }
    }
}

/// Makes the frame buffer of a layer: the dumb buffer, the fill, the ADDFB2.
/// `Err(Ok(errno))` is a refused ADDFB2, `Err(Err(text))` any other failure.
fn make_fb(
    card: &Card,
    layer: &Layer,
    layout: Option<&afbc::Layout>,
) -> Result<Fb, Result<i32, String>> {
    let dumb_size = match layout {
        Some(l) => (l.pitch / 4, l.dumb_height()),
        None => layer.src,
    };
    let mut dumb = card
        .create_dumb_buffer(dumb_size, DrmFourcc::Xrgb8888, 32)
        .map_err(|e| Err(format!("dumb buffer: {}", errno_name(errno_of(&e)))))?;
    let dumb_pitch = dumb.pitch();
    let filled: Result<(), String> = (|| {
        let mut mapping = card.map_dumb_buffer(&mut dumb).map_err(fail("map"))?;
        let bytes = mapping.as_mut();
        match layout {
            Some(l) => {
                let colours = QUADRANTS.map(|c| packed(layer.format, c));
                let solid = packed(layer.format, SOLID);
                let quadrants = afbc::quadrants(l, colours);
                let pixel: &dyn Fn(u32, u32) -> u32 = match layer.pattern {
                    Pattern::Quadrants => &quadrants,
                    Pattern::Solid => &|_, _| solid,
                };
                afbc::encode_into(
                    bytes,
                    l,
                    &l.modifier.block.default_order(),
                    afbc::Content::Picture(pixel),
                )
                .map_err(|e| format!("encode: {e}"))
            }
            None => {
                fill_linear(bytes, dumb_pitch as usize, layer);
                Ok(())
            }
        }
    })();
    if let Err(message) = filled {
        let _ = card.destroy_dumb_buffer(dumb);
        return Err(Err(message));
    }
    let desc = FbDesc {
        size: layer.src,
        format: drm_fourcc(layer.format),
        modifier: layout.map(|l| DrmModifier::from(l.modifier.raw)),
        pitch: layout.map_or(dumb_pitch, |l| l.pitch),
        offset: layout.map_or(0, |l| l.offset),
        handle: dumb.handle(),
    };
    let flags = if layout.is_some() {
        FbCmd2Flags::MODIFIERS
    } else {
        FbCmd2Flags::empty()
    };
    match card.add_planar_framebuffer(&desc, flags) {
        Ok(fb) => Ok(Fb { dumb, fb }),
        Err(error) => {
            let _ = card.destroy_dumb_buffer(dumb);
            Err(Ok(errno_of(&error)))
        }
    }
}

fn release(card: &Card, fb: Fb) {
    let _ = card.destroy_framebuffer(fb.fb);
    let _ = card.destroy_dumb_buffer(fb.dumb);
}

const PLACEMENT: [&str; 10] = [
    "FB_ID", "CRTC_ID", "SRC_X", "SRC_Y", "SRC_W", "SRC_H", "CRTC_X", "CRTC_Y", "CRTC_W", "CRTC_H",
];

/// What the program put on the display, to be taken back at the end.
struct Saved {
    crtc_active: bool,
    /// (plane, property handle, raw value) of every mutable property the
    /// program may set on the planes it uses.
    values: Vec<(plane::Handle, property::Handle, u64)>,
}

struct Ctx {
    card: Card,
    crtc: crtc::Handle,
    connector: connector::Handle,
    connector_crtc_id: property::Handle,
    crtc_mode_id: property::Handle,
    crtc_active: Prop,
    mode_blob: u64,
    output: (u32, u32),
    planes: Vec<PlaneInfo>,
    primary: usize,
}

impl Ctx {
    fn plane(&self, id: u32) -> Option<&PlaneInfo> {
        self.planes.iter().find(|p| p.id() == id)
    }

    fn modeset_request(&self, req: &mut AtomicModeReq) {
        req.add_property(
            self.connector,
            self.connector_crtc_id,
            property::Value::CRTC(Some(self.crtc)),
        );
        req.add_property(
            self.crtc,
            self.crtc_mode_id,
            property::Value::Blob(self.mode_blob),
        );
        req.add_property(
            self.crtc,
            self.crtc_active.handle,
            property::Value::Boolean(true),
        );
    }

    /// The placement properties, the same set on every call.
    fn place(
        &self,
        req: &mut AtomicModeReq,
        plane: &PlaneInfo,
        fb: framebuffer::Handle,
        src: (u32, u32),
        dst: (i32, i32, u32, u32),
    ) -> io::Result<()> {
        let p = |name: &str| prop(&plane.props, name).map(|p| p.handle);
        let h = plane.handle;
        req.add_property(h, p("FB_ID")?, property::Value::Framebuffer(Some(fb)));
        req.add_property(h, p("CRTC_ID")?, property::Value::CRTC(Some(self.crtc)));
        let source = [0, 0, u64::from(src.0) << 16, u64::from(src.1) << 16];
        for (name, v) in ["SRC_X", "SRC_Y", "SRC_W", "SRC_H"].into_iter().zip(source) {
            req.add_property(h, p(name)?, property::Value::UnsignedRange(v));
        }
        req.add_property(h, p("CRTC_X")?, property::Value::SignedRange(dst.0.into()));
        req.add_property(h, p("CRTC_Y")?, property::Value::SignedRange(dst.1.into()));
        req.add_property(
            h,
            p("CRTC_W")?,
            property::Value::UnsignedRange(dst.2.into()),
        );
        req.add_property(
            h,
            p("CRTC_H")?,
            property::Value::UnsignedRange(dst.3.into()),
        );
        Ok(())
    }

    fn commit(&self, flags: AtomicCommitFlags, req: AtomicModeReq) -> Check {
        self.card
            .atomic_commit(flags, req)
            .map_err(|e| errno_of(&e))
    }

    fn descs(&self) -> Vec<PlaneDesc> {
        self.planes.iter().map(|p| p.desc.clone()).collect()
    }
}

/// Raw values are passed through as they were read.
fn raw(value: u64) -> property::Value<'static> {
    property::Value::Unknown(value)
}

fn plane_kind(props: &Props) -> Kind {
    match props.get("type").map(|p| p.value as u32) {
        Some(v) if v == PlaneType::Primary as u32 => Kind::Primary,
        Some(v) if v == PlaneType::Cursor as u32 => Kind::Cursor,
        _ => Kind::Overlay,
    }
}

fn open(options: &Options) -> Result<(Ctx, bool, AtomicCommitFlags), String> {
    println!("DATE {}", utc_now());
    let kernel = std::fs::read_to_string("/proc/sys/kernel/osrelease")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "unknown".into());
    println!("KERNEL {kernel}");
    println!("DEVICE {}", options.device);

    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&options.device)
        .map_err(|e| format!("cannot open {}: {e}", options.device))?;
    let card = Card::from_fd(file.into());
    match card.get_driver() {
        Ok(info) => println!(
            "DRIVER {} version {}.{}.{} date {} desc {}",
            info.name().to_string_lossy(),
            info.version.0,
            info.version.1,
            info.version.2,
            info.date().to_string_lossy(),
            info.description().to_string_lossy()
        ),
        Err(_) => println!("DRIVER unknown"),
    }
    card.set_client_capability(ClientCapability::UniversalPlanes, true)
        .map_err(fail("universal planes"))?;
    card.set_client_capability(ClientCapability::Atomic, true)
        .map_err(fail("atomic"))?;
    card.acquire_master_lock().map_err(|e| {
        format!(
            "DRM master is unavailable: {e}. Another process (a desktop or compositor) probably \
             holds it; stop it for the run. This tool never stops other processes"
        )
    })?;

    let resources = card.resource_handles().map_err(fail("resources"))?;
    let mut chosen = None;
    for handle in resources.connectors() {
        if options.connector.is_some_and(|id| id != u32::from(*handle)) {
            continue;
        }
        let info = card
            .get_connector(*handle, false)
            .map_err(fail("connector"))?;
        if info.state() == connector::State::Connected && !info.modes().is_empty() {
            chosen = Some((*handle, info));
            break;
        }
    }
    let (connector, info) = chosen.ok_or("no connected connector with modes")?;
    let mut crtc = None;
    if let Some(encoder) = info.current_encoder() {
        crtc = card.get_encoder(encoder).map_err(fail("encoder"))?.crtc();
    }
    if crtc.is_none() {
        for encoder in info.encoders() {
            let possible = card
                .get_encoder(*encoder)
                .map_err(fail("encoder"))?
                .possible_crtcs();
            crtc = resources.filter_crtcs(possible).into_iter().next();
            if crtc.is_some() {
                break;
            }
        }
    }
    let crtc = crtc.ok_or("no CRTC for the connector")?;
    let crtc_props = named_properties(&card, crtc).map_err(fail("crtc props"))?;
    let crtc_active = prop(&crtc_props, "ACTIVE").map_err(fail("crtc"))?;
    let was_active = crtc_active.value != 0;
    let preferred = info
        .modes()
        .iter()
        .find(|m| m.mode_type().contains(ModeTypeFlags::PREFERRED))
        .or_else(|| info.modes().first())
        .copied()
        .ok_or("no mode")?;
    // A running CRTC keeps its mode: no modeset is needed then.
    let running = card
        .get_crtc(crtc)
        .map_err(fail("crtc"))?
        .mode()
        .filter(|_| was_active);
    let mode = running.unwrap_or(preferred);
    let (mw, mh) = mode.size();
    let output = (u32::from(mw), u32::from(mh));
    println!(
        "MODE {}x{}@{}Hz connector {} crtc {}{}",
        output.0,
        output.1,
        mode.vrefresh(),
        u32::from(connector),
        u32::from(crtc),
        if running.is_some() {
            " (running mode, no modeset)"
        } else {
            ""
        }
    );
    let connector_props = named_properties(&card, connector).map_err(fail("connector props"))?;

    let mut planes = Vec::new();
    let mut handles = card.plane_handles().map_err(fail("planes"))?;
    handles.sort_by_key(|h| u32::from(*h));
    for handle in handles {
        let pinfo = card.get_plane(handle).map_err(fail("plane"))?;
        let props = named_properties(&card, handle).map_err(fail("plane props"))?;
        let kind = plane_kind(&props);
        let possible = resources
            .filter_crtcs(pinfo.possible_crtcs())
            .contains(&crtc);
        let in_formats = match props.get("IN_FORMATS") {
            Some(p) => Some(parse_in_formats(
                &card
                    .get_property_blob(p.value)
                    .map_err(fail("IN_FORMATS blob"))?,
            )),
            None => None,
        };
        let zpos = props.get("zpos").map(|p| {
            let (min, max) = p.range.unwrap_or((p.value, p.value));
            ZposInfo {
                min,
                max,
                current: p.value,
                mutable: p.mutable,
            }
        });
        let desc = PlaneDesc {
            id: u32::from(handle),
            kind,
            formats: pinfo.formats().to_vec(),
            in_formats,
            zpos,
        };
        println!(
            "PLANE id {} {:?} possible_on_crtc {possible} zpos {} cluster {} in_formats {} formats {}",
            desc.id,
            kind,
            props
                .get("zpos")
                .map_or("none".to_string(), |p| p.value.to_string()),
            if desc.is_cluster() { "yes" } else { "no" },
            desc.in_formats
                .as_ref()
                .map_or("none".to_string(), |p| p.len().to_string()),
            desc.formats
                .iter()
                .map(|f| fourcc_text(*f))
                .collect::<Vec<_>>()
                .join(",")
        );
        if possible {
            planes.push(PlaneInfo {
                handle,
                desc,
                props,
            });
        }
    }
    let primary = planes
        .iter()
        .position(|p| p.desc.kind == Kind::Primary && p.props.contains_key("FB_ID"))
        .ok_or("no primary plane can drive the CRTC")?;
    let mode_blob = match card
        .create_property_blob(&mode)
        .map_err(fail("mode blob"))?
    {
        property::Value::Blob(id) => id,
        _ => return Err("mode blob".into()),
    };
    let flags = if was_active {
        AtomicCommitFlags::empty()
    } else {
        AtomicCommitFlags::ALLOW_MODESET
    };
    Ok((
        Ctx {
            card,
            crtc,
            connector,
            connector_crtc_id: prop(&connector_props, "CRTC_ID")
                .map_err(fail("connector"))?
                .handle,
            crtc_mode_id: prop(&crtc_props, "MODE_ID").map_err(fail("crtc"))?.handle,
            crtc_active,
            mode_blob,
            output,
            planes,
            primary,
        },
        was_active,
        flags,
    ))
}

/// Gates every layer and checks the placement properties, before anything
/// is sent. Returns the encoder layouts (None for linear layers).
fn validate(ctx: &Ctx, layers: &[Layer]) -> Result<Vec<Option<afbc::Layout>>, String> {
    let mut layouts = Vec::new();
    for layer in layers {
        let plane = ctx
            .plane(layer.plane)
            .ok_or(format!("plane {} is not a plane of the CRTC", layer.plane))?;
        layouts.push(gate(layer, &plane.desc)?);
        for name in PLACEMENT {
            prop(&plane.props, name).map_err(|_| format!("plane {} has no {name}", layer.plane))?;
        }
    }
    Ok(layouts)
}

/// The request that shows every layer.
fn layers_request(
    ctx: &Ctx,
    layers: &[Layer],
    fbs: &[framebuffer::Handle],
    modeset: bool,
) -> Result<AtomicModeReq, String> {
    let mut req = AtomicModeReq::new();
    if modeset {
        ctx.modeset_request(&mut req);
    }
    for (layer, fb) in layers.iter().zip(fbs) {
        let plane = ctx.plane(layer.plane).ok_or("plane")?;
        ctx.place(&mut req, plane, *fb, layer.src, layer.dst)
            .map_err(fail("place"))?;
        if let (Some(value), Some(p)) = (layer.zpos, plane.props.get("zpos")) {
            req.add_property(plane.handle, p.handle, raw(value));
        }
    }
    Ok(req)
}

fn crtc_active_now(ctx: &Ctx) -> Result<bool, String> {
    let props = named_properties(&ctx.card, ctx.crtc).map_err(fail("crtc props"))?;
    Ok(prop(&props, "ACTIVE").map_err(fail("crtc"))?.value != 0)
}

fn state_lines(ctx: &Ctx, layers: &[Layer]) -> Result<(), String> {
    for layer in layers {
        let Some(plane) = ctx.plane(layer.plane) else {
            continue;
        };
        let now = named_properties(&ctx.card, plane.handle).map_err(fail("plane props"))?;
        let mut line = format!("STATE plane={}", plane.id());
        let fb = now.get("FB_ID").map(|p| p.value);
        if let Some(fb) = fb {
            line.push_str(&format!(" fb={fb}"));
        }
        if let Some(p) = now.get("zpos") {
            line.push_str(&format!(" zpos={}", p.value));
        }
        let modifier = fb
            .and_then(|v| u32::try_from(v).ok())
            .and_then(drm::control::from_u32::<framebuffer::Handle>)
            .and_then(|h| ctx.card.get_planar_framebuffer(h).ok())
            .map(|info| info.modifier().map_or(0, u64::from));
        if let Some(m) = modifier {
            line.push_str(&format!(" fb_modifier={m:#018x}"));
        }
        println!("{line}");
    }
    Ok(())
}

fn save(ctx: &Ctx, layers: &[Layer], was_active: bool) -> Saved {
    let mut ids: Vec<u32> = layers.iter().map(|l| l.plane).collect();
    ids.push(ctx.planes[ctx.primary].id());
    ids.sort_unstable();
    ids.dedup();
    let mut values = Vec::new();
    for id in ids {
        let Some(plane) = ctx.plane(id) else { continue };
        for name in PLACEMENT.into_iter().chain(["zpos", "rotation"]) {
            if let Some(p) = plane.props.get(name).filter(|p| p.mutable) {
                values.push((plane.handle, p.handle, p.value));
            }
        }
    }
    Saved {
        crtc_active: was_active,
        values,
    }
}

/// Takes the program's changes back. A CRTC that was off is switched off
/// again with its planes.
fn restore(ctx: &Ctx, saved: &Saved) -> Check {
    let mut req = AtomicModeReq::new();
    for (plane, handle, value) in &saved.values {
        req.add_property(*plane, *handle, raw(*value));
    }
    let mut flags = AtomicCommitFlags::empty();
    if !saved.crtc_active {
        for plane in &ctx.planes {
            if let (Some(fb), Some(crtc_id)) =
                (plane.props.get("FB_ID"), plane.props.get("CRTC_ID"))
            {
                req.add_property(plane.handle, fb.handle, property::Value::Framebuffer(None));
                req.add_property(plane.handle, crtc_id.handle, property::Value::CRTC(None));
            }
        }
        req.add_property(
            ctx.crtc,
            ctx.crtc_active.handle,
            property::Value::Boolean(false),
        );
        flags = AtomicCommitFlags::ALLOW_MODESET;
    }
    ctx.commit(flags, req)
}

fn run(options: &Options) -> Result<(), Failure> {
    let (ctx, was_active, flags) = open(options)?;
    let mut buffers: Vec<Fb> = Vec::new();
    let result = session(&ctx, options, was_active, flags, &mut buffers);
    for fb in buffers {
        release(&ctx.card, fb);
    }
    let _ = ctx.card.destroy_property_blob(ctx.mode_blob);
    result
}

/// The layers of the run: the `--layer` specs, or else the preset's.
fn chosen_layers(ctx: &Ctx, options: &Options) -> Result<Vec<Layer>, String> {
    if !options.layers.is_empty() {
        if options.preset.is_some() {
            println!("PRESET ignored (--layer given)");
        }
        return Ok(options.layers.clone());
    }
    let preset = options.preset.ok_or("no layers")?;
    let layers = preset_layers(
        preset,
        &ctx.descs(),
        ctx.planes[ctx.primary].id(),
        ctx.output,
    )
    .map_err(|e| format!("preset {}: {e}", preset.name()))?;
    println!(
        "PRESET {} planes={}",
        preset.name(),
        layers
            .iter()
            .map(|l| l.plane.to_string())
            .collect::<Vec<_>>()
            .join(",")
    );
    Ok(layers)
}

fn session(
    ctx: &Ctx,
    options: &Options,
    was_active: bool,
    flags: AtomicCommitFlags,
    buffers: &mut Vec<Fb>,
) -> Result<(), Failure> {
    let layers = chosen_layers(ctx, options)?;
    let layouts = validate(ctx, &layers).map_err(|e| Failure::Usage(format!("usage: {e}")))?;
    let primary = &ctx.planes[ctx.primary];
    println!(
        "START crtc_active={} primary={} primary_fb={}",
        u8::from(was_active),
        primary.id(),
        prop(&primary.props, "FB_ID").map_or(0, |p| p.value)
    );
    let saved = save(ctx, &layers, was_active);
    let mut klog = match Klog::open() {
        Ok(log) => {
            println!("DMESG source={}", log.source());
            Some(log)
        }
        Err(reason) => {
            println!("DMESG unavailable {reason}");
            None
        }
    };
    let mut fbs = Vec::new();
    for (layer, layout) in layers.iter().zip(&layouts) {
        println!("{}", layer_line(layer));
        if let Some(l) = layout {
            let text = l.describe();
            println!(
                "LAYOUT plane={} {}",
                layer.plane,
                text.strip_prefix("LAYOUT ").unwrap_or(&text)
            );
        }
        match make_fb(&ctx.card, layer, layout.as_ref()) {
            Ok(fb) => {
                println!("ADDFB2 plane={} ok fb={}", layer.plane, u32::from(fb.fb));
                fbs.push(fb.fb);
                buffers.push(fb);
            }
            Err(Ok(errno)) => {
                let text = format!("ADDFB2 plane={} {}", layer.plane, errno_name(errno));
                println!("{text}");
                log_point(&mut klog, "addfb2");
                return Err(Failure::Refused(text));
            }
            Err(Err(message)) => {
                return Err(Failure::Usage(format!("plane {}: {message}", layer.plane)));
            }
        }
    }
    let modeset = !was_active;
    let req = layers_request(ctx, &layers, &fbs, modeset)?;
    println!(
        "{}",
        result_line(
            "TEST_ONLY",
            ctx.commit(flags | AtomicCommitFlags::TEST_ONLY, req)
        )
    );
    if options.test_only_only {
        println!("CRTC active={}", u8::from(crtc_active_now(ctx)?));
        log_point(&mut klog, "test-only");
        return Ok(());
    }
    let req = layers_request(ctx, &layers, &fbs, modeset)?;
    println!("{}", result_line("COMMIT", ctx.commit(flags, req)));
    for line in expect_lines(&layers, ctx.output) {
        println!("{line}");
    }
    std::thread::sleep(Duration::from_millis(options.hold_ms));
    println!("HOLD ms={}", options.hold_ms);
    state_lines(ctx, &layers)?;
    println!("CRTC active={}", u8::from(crtc_active_now(ctx)?));
    log_point(&mut klog, "hold");

    // Primary alone at 1:1 with a linear XR24 buffer, the other layer planes
    // off, rotation 0.
    let recover_layer = Layer {
        plane: primary.id(),
        format: afbc::Format::Xr24,
        modifier: 0,
        src: ctx.output,
        dst: (0, 0, ctx.output.0, ctx.output.1),
        zpos: None,
        pattern: Pattern::Quadrants,
    };
    let recover = make_fb(&ctx.card, &recover_layer, None).map_err(|e| match e {
        Ok(errno) => format!("recovery buffer: ADDFB2 {}", errno_name(errno)),
        Err(message) => format!("recovery buffer: {message}"),
    })?;
    let recover_fb = recover.fb;
    buffers.push(recover);
    let mut req = AtomicModeReq::new();
    if modeset {
        ctx.modeset_request(&mut req);
    }
    ctx.place(
        &mut req,
        primary,
        recover_fb,
        ctx.output,
        (0, 0, ctx.output.0, ctx.output.1),
    )
    .map_err(fail("place"))?;
    if let Some(rotation) = primary.props.get("rotation") {
        req.add_property(primary.handle, rotation.handle, raw(1));
    }
    for layer in &layers {
        if layer.plane == primary.id() {
            continue;
        }
        if let Some(plane) = ctx.plane(layer.plane) {
            req.add_property(
                plane.handle,
                prop(&plane.props, "FB_ID").map_err(fail("plane"))?.handle,
                property::Value::Framebuffer(None),
            );
            req.add_property(
                plane.handle,
                prop(&plane.props, "CRTC_ID").map_err(fail("plane"))?.handle,
                property::Value::CRTC(None),
            );
        }
    }
    println!("{}", result_line("RECOVER", ctx.commit(flags, req)));
    println!("{}", result_line("RESTORE", restore(ctx, &saved)));
    log_point(&mut klog, "restore");
    Ok(())
}

/// Built-in cases of `--dump-buffer`: (label, modifier name, format, size,
/// pattern). Sizes are small; `50x38` and `70x21` need padding.
/// (label, modifier name, format, size, pattern) of a built-in dump case.
type DumpCase = (
    &'static str,
    &'static str,
    &'static str,
    (u32, u32),
    &'static str,
);

const DUMP_CASES: [DumpCase; 13] = [
    (
        "16x16-plain-quadrants",
        "afbc-16x16",
        "XR24",
        (64, 32),
        "quadrants",
    ),
    (
        "16x16-sparse-quadrants",
        "afbc-16x16-sparse",
        "XR24",
        (64, 32),
        "quadrants",
    ),
    (
        "16x16-sparse-ytr-quadrants",
        "afbc-16x16-sparse-ytr",
        "XR24",
        (64, 32),
        "quadrants",
    ),
    (
        "16x16-sparse-solid",
        "afbc-16x16-sparse",
        "XR24",
        (48, 32),
        "solid",
    ),
    ("16x16-plain-solid", "afbc-16x16", "XR24", (32, 16), "solid"),
    (
        "16x16-sparse-odd-quadrants",
        "afbc-16x16-sparse",
        "XR24",
        (50, 38),
        "quadrants",
    ),
    (
        "16x16-sparse-xb24-quadrants",
        "afbc-16x16-sparse",
        "XB24",
        (64, 32),
        "quadrants",
    ),
    (
        "32x8-plain-quadrants",
        "afbc-32x8",
        "XR24",
        (96, 16),
        "quadrants",
    ),
    (
        "32x8-sparse-quadrants",
        "afbc-32x8-sparse",
        "XR24",
        (96, 16),
        "quadrants",
    ),
    (
        "32x8-sparse-ytr-quadrants",
        "afbc-32x8-sparse-ytr",
        "XR24",
        (96, 16),
        "quadrants",
    ),
    (
        "32x8-sparse-solid",
        "afbc-32x8-sparse",
        "XR24",
        (64, 16),
        "solid",
    ),
    (
        "32x8-sparse-odd-quadrants",
        "afbc-32x8-sparse",
        "XR24",
        (70, 21),
        "quadrants",
    ),
    (
        "32x8-sparse-ab24-quadrants",
        "afbc-32x8-sparse",
        "AB24",
        (96, 16),
        "quadrants",
    ),
];

/// One dumped case: the encoded buffer and its JSON description.
struct Dump {
    name: String,
    buffer: Vec<u8>,
    json: String,
}

fn pattern_name(pattern: Pattern) -> &'static str {
    match pattern {
        Pattern::Quadrants => "quadrants",
        Pattern::Solid => "solid",
    }
}

/// Encodes one layer as the DRM modes would fill its dumb buffer.
fn dump_case(name: &str, layer: &Layer) -> Result<Dump, String> {
    if layer.modifier == 0 {
        return Err(format!("{name}: --dump-buffer needs an AFBC modifier"));
    }
    let modifier = afbc::parse_modifier(layer.modifier).map_err(|e| format!("{name}: {e}"))?;
    let (width, height) = layer.src;
    let layout = afbc::Layout::new(width, height, modifier).map_err(|e| format!("{name}: {e}"))?;
    let colours = QUADRANTS.map(|c| packed(layer.format, c));
    let solid = packed(layer.format, SOLID);
    let quadrants = afbc::quadrants(&layout, colours);
    let pixel: &dyn Fn(u32, u32) -> u32 = match layer.pattern {
        Pattern::Quadrants => &quadrants,
        Pattern::Solid => &|_, _| solid,
    };
    let buffer = afbc::encode(
        &layout,
        &modifier.block.default_order(),
        afbc::Content::Picture(pixel),
    )
    .map_err(|e| format!("{name}: encode: {e}"))?;
    let json = format!(
        "{{\"case\": \"{name}\", \"width\": {width}, \"height\": {height}, \"format\": \"{}\", \"modifier\": \"0x{:016x}\", \"modifier_name\": \"{}\", \"pitch\": {}, \"offset\": {}, \"size\": {}, \"pattern\": \"{}\"}}\n",
        layer.format.name(),
        layer.modifier,
        modifier_name(layer.modifier),
        layout.pitch,
        layout.offset,
        layout.size,
        pattern_name(layer.pattern),
    );
    Ok(Dump {
        name: name.to_string(),
        buffer,
        json,
    })
}

/// The dumps of `--layer`s, or of the built-in set when there are none.
fn dump_cases(layers: &[Layer]) -> Result<Vec<Dump>, String> {
    let mut out = Vec::new();
    if layers.is_empty() {
        for (label, modifier, format, src, pattern) in DUMP_CASES {
            let layer = Layer {
                plane: 0,
                format: parse_format(format)?,
                modifier: parse_modifier_text(modifier)?,
                src,
                dst: (0, 0, src.0, src.1),
                zpos: None,
                pattern: parse_pattern(pattern)?,
            };
            out.push(dump_case(label, &layer)?);
        }
    } else {
        for layer in layers {
            let name = format!(
                "layer-{}-{}-{}-{}-{}x{}",
                layer.plane,
                modifier_name(layer.modifier),
                layer.format.name().to_ascii_lowercase(),
                pattern_name(layer.pattern),
                layer.src.0,
                layer.src.1
            );
            out.push(dump_case(&name, layer)?);
        }
    }
    Ok(out)
}

/// Writes the dumps into `dir` (created if missing); returns the DUMP lines.
fn write_dumps(dir: &std::path::Path, dumps: &[Dump]) -> Result<Vec<String>, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut lines = Vec::new();
    for d in dumps {
        let afbc_path = dir.join(format!("{}.afbc", d.name));
        let json_path = dir.join(format!("{}.json", d.name));
        std::fs::write(&afbc_path, &d.buffer)
            .map_err(|e| format!("{}: {e}", afbc_path.display()))?;
        std::fs::write(&json_path, &d.json).map_err(|e| format!("{}: {e}", json_path.display()))?;
        lines.push(format!(
            "DUMP case={} file={}.afbc bytes={}",
            d.name,
            d.name,
            d.buffer.len()
        ));
    }
    Ok(lines)
}

/// The host-only `--dump-buffer` mode.
fn dump_command(options: &Options, dir: &str) -> ExitCode {
    let dumps = match dump_cases(&options.layers) {
        Ok(dumps) => dumps,
        Err(message) => {
            println!("VERDICT afbc_probe: FAIL {message}");
            return ExitCode::from(1);
        }
    };
    match write_dumps(std::path::Path::new(dir), &dumps) {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            println!("VERDICT afbc_probe: DUMPED {}", dumps.len());
            ExitCode::SUCCESS
        }
        Err(message) => {
            println!("VERDICT afbc_probe: FAIL {message}");
            ExitCode::from(1)
        }
    }
}

/// The host-only `layout` command of the encoder change.
fn layout_command(args: &[String]) -> ExitCode {
    let [w, h, m] = args else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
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

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "layout") {
        return layout_command(&args[1..]);
    }
    let options = match parse_args(args) {
        Ok(options) => options,
        Err(message) => {
            if !message.is_empty() {
                eprintln!("{message}");
            }
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    if let Some(dir) = &options.dump_dir {
        return dump_command(&options, dir);
    }
    match run(&options) {
        Ok(()) => {
            println!("VERDICT afbc_probe: DONE");
            ExitCode::SUCCESS
        }
        Err(Failure::Refused(message)) => {
            println!("VERDICT afbc_probe: FAIL {message}");
            ExitCode::from(1)
        }
        Err(Failure::Usage(message)) => {
            println!("VERDICT afbc_probe: FAIL {message}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(text: &str) -> Result<Options, String> {
        parse_args(text.split_whitespace().map(String::from))
    }

    const XR24: u32 = u32::from_le_bytes(*b"XR24");
    const AB24: u32 = u32::from_le_bytes(*b"AB24");
    const AR24: u32 = u32::from_le_bytes(*b"AR24");
    const NV12: u32 = u32::from_le_bytes(*b"NV12");

    const AFBC16: u64 = 0x0800_0000_0000_0001;
    const AFBC16_SPARSE: u64 = 0x0800_0000_0000_0041;
    const AFBC16_YTR: u64 = 0x0800_0000_0000_0011;
    const AFBC16_SPLIT_SPARSE: u64 = 0x0800_0000_0000_0061;
    const AFBC32_SPARSE_YTR: u64 = 0x0800_0000_0000_0052;
    const AFBC32_SPLIT_SPARSE_YTR: u64 = 0x0800_0000_0000_0072;

    const SPEC: &str =
        "plane=33,format=XR24,modifier=afbc-16x16-sparse,src=704x528,dst=120,276,704x528";

    fn zpos(min: u64, max: u64, current: u64) -> Option<ZposInfo> {
        Some(ZposInfo {
            min,
            max,
            current,
            mutable: true,
        })
    }

    /// The RK3588 VP0 plane set as the 2026-11-28 session saw it (Cluster
    /// planes list only AFBC 16x16, Esmart planes linear), cut down to a few
    /// formats.
    fn rk3588_planes() -> Vec<PlaneDesc> {
        let cluster = |id, kind| PlaneDesc {
            id,
            kind,
            formats: vec![XR24, AR24, AB24, NV12],
            in_formats: Some(
                [AFBC16, AFBC16_SPARSE, AFBC16_YTR]
                    .iter()
                    .flat_map(|m| [XR24, AR24, AB24].map(|f| (f, *m)))
                    .collect(),
            ),
            zpos: zpos(0, 7, 0),
        };
        let esmart = |id| PlaneDesc {
            id,
            kind: Kind::Overlay,
            formats: vec![XR24, AR24, NV12],
            in_formats: Some(vec![(XR24, 0), (AR24, 0), (NV12, 0)]),
            zpos: zpos(0, 7, 0),
        };
        vec![
            cluster(33, Kind::Primary),
            cluster(45, Kind::Overlay),
            cluster(51, Kind::Overlay),
            esmart(57),
            esmart(63),
            esmart(69),
            esmart(75),
        ]
    }

    /// An RK3572-like set: an Esmart primary, two 32x8 Cluster planes (one
    /// listing only SPLIT pairs), a cursor plane.
    fn rk3572_planes() -> Vec<PlaneDesc> {
        vec![
            PlaneDesc {
                id: 60,
                kind: Kind::Primary,
                formats: vec![XR24],
                in_formats: Some(vec![(XR24, 0)]),
                zpos: zpos(0, 5, 2),
            },
            PlaneDesc {
                id: 77,
                kind: Kind::Cursor,
                formats: vec![AR24],
                in_formats: Some(vec![(AR24, 0)]),
                zpos: zpos(0, 5, 5),
            },
            PlaneDesc {
                id: 150,
                kind: Kind::Overlay,
                formats: vec![XR24, AB24],
                in_formats: Some(vec![
                    (AB24, AFBC32_SPARSE_YTR),
                    (XR24, AFBC32_SPLIT_SPARSE_YTR),
                    (XR24, 0),
                ]),
                zpos: zpos(0, 5, 0),
            },
            PlaneDesc {
                id: 167,
                kind: Kind::Overlay,
                formats: vec![XR24],
                in_formats: Some(vec![(XR24, AFBC32_SPLIT_SPARSE_YTR)]),
                zpos: zpos(0, 5, 1),
            },
        ]
    }

    #[test]
    fn parses_a_full_layer() {
        let l = parse_layer(&format!("{SPEC},zpos=3,pattern=solid")).unwrap();
        assert_eq!(
            l,
            Layer {
                plane: 33,
                format: afbc::Format::Xr24,
                modifier: AFBC16_SPARSE,
                src: (704, 528),
                dst: (120, 276, 704, 528),
                zpos: Some(3),
                pattern: Pattern::Solid,
            }
        );
        let l = parse_layer("plane=57,format=ab24,modifier=linear,src=64x32,dst=-10,-20,128x64")
            .unwrap();
        assert_eq!(
            (l.format, l.modifier, l.dst, l.zpos, l.pattern),
            (
                afbc::Format::Ab24,
                0,
                (-10, -20, 128, 64),
                None,
                Pattern::Quadrants
            )
        );
        let l =
            parse_layer("plane=1,format=XBGR8888,modifier=0x0800000000000052,src=8x8,dst=0,0,8x8")
                .unwrap();
        assert_eq!(
            (l.format, l.modifier),
            (afbc::Format::Xb24, AFBC32_SPARSE_YTR)
        );
    }

    #[test]
    fn rejects_bad_layers() {
        for bad in [
            "format=XR24,modifier=linear,src=8x8,dst=0,0,8x8",
            "plane=1,modifier=linear,src=8x8,dst=0,0,8x8",
            "plane=1,format=XR24,src=8x8,dst=0,0,8x8",
            "plane=1,format=XR24,modifier=linear,dst=0,0,8x8",
            "plane=1,format=XR24,modifier=linear,src=8x8",
            "plane=1,format=XR24,modifier=linear,src=8x8,dst=0,0",
            "plane=1,format=XR24,modifier=linear,src=0x8,dst=0,0,8x8",
            "plane=1,format=NV12,modifier=linear,src=8x8,dst=0,0,8x8",
            "plane=1,format=RG16,modifier=linear,src=8x8,dst=0,0,8x8",
            "plane=1,format=XR24,modifier=afbc-64x4,src=8x8,dst=0,0,8x8",
            "plane=1,format=XR24,modifier=linear,src=8x8,dst=0,0,8x8,zpos=-1",
            "plane=1,format=XR24,modifier=linear,src=8x8,dst=0,0,8x8,pattern=bars",
            "plane=1,format=XR24,modifier=linear,src=8x8,dst=0,0,8x8,alpha=1",
            "src=8x8,plane=1",
            "8x8",
        ] {
            assert!(parse_layer(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn modifier_names_and_values() {
        assert_eq!(parse_modifier_text("linear"), Ok(0));
        assert_eq!(parse_modifier_text("LINEAR"), Ok(0));
        assert_eq!(parse_modifier_text("0x0"), Ok(0));
        assert_eq!(parse_modifier_text("afbc-16x16"), Ok(AFBC16));
        assert_eq!(parse_modifier_text("afbc-16x16-sparse"), Ok(AFBC16_SPARSE));
        assert_eq!(
            parse_modifier_text("afbc-32x8-sparse-ytr"),
            Ok(AFBC32_SPARSE_YTR)
        );
        assert_eq!(
            parse_modifier_text("afbc-32x8-ytr-sparse"),
            Ok(AFBC32_SPARSE_YTR)
        );
        assert_eq!(
            parse_modifier_text("afbc-32x8-cbr"),
            Ok(0x0800_0000_0000_0082)
        );
        // Names the encoder refuses still parse: the refusal comes later,
        // with the encoder's reason.
        assert_eq!(
            parse_modifier_text("afbc-32x8-split-sparse-ytr"),
            Ok(AFBC32_SPLIT_SPARSE_YTR)
        );
        assert_eq!(parse_modifier_text("0x0800000000000041"), Ok(AFBC16_SPARSE));
        assert_eq!(parse_modifier_text("0X0800000000000041"), Ok(AFBC16_SPARSE));
        assert_eq!(parse_modifier_text("576460752303423553"), Ok(AFBC16_SPARSE));
        for bad in [
            "afbc",
            "afbc-",
            "afbc-64x4",
            "afbc-16x16-fast",
            "afbc-16x16-sparse-sparse",
            "0xzz",
            "afbc16x16",
            "",
        ] {
            assert!(parse_modifier_text(bad).is_err(), "{bad}");
        }
        assert_eq!(modifier_name(0), "linear");
        assert_eq!(modifier_name(AFBC16_SPARSE), "afbc-16x16-sparse");
        assert_eq!(modifier_name(AFBC32_SPARSE_YTR), "afbc-32x8-sparse-ytr");
        assert_eq!(
            modifier_name(0x0800_0000_0000_00d2),
            "afbc-32x8-sparse-ytr-cbr"
        );
        assert_eq!(modifier_name(0x0800_0000_0000_0003), "other");
        assert_eq!(modifier_name(0x0b00_0000_0000_0002), "other");
        // Every name round-trips.
        for m in [
            AFBC16,
            AFBC16_SPARSE,
            AFBC16_YTR,
            AFBC32_SPLIT_SPARSE_YTR,
            0x0800_0000_0000_00d2,
        ] {
            assert_eq!(parse_modifier_text(&modifier_name(m)), Ok(m));
        }
    }

    #[test]
    fn parses_options() {
        let o = args(&format!(
            "/dev/dri/card1 --connector 5 --layer {SPEC} --hold-ms 250 --test-only-only"
        ))
        .unwrap();
        assert_eq!(
            (o.device.as_str(), o.connector, o.hold_ms, o.test_only_only),
            ("/dev/dri/card1", Some(5), 250, true)
        );
        assert_eq!((o.layers.len(), o.preset), (1, None));
        let o = args("--preset two-clusters").unwrap();
        assert_eq!(
            (o.device.as_str(), o.hold_ms, o.test_only_only, o.preset),
            ("/dev/dri/card0", 3000, false, Some(Preset::TwoClusters))
        );
        assert!(o.layers.is_empty());
        assert_eq!(
            args("--preset one-cluster").unwrap().preset,
            Some(Preset::OneCluster)
        );
        assert_eq!(
            args("--preset five-planes").unwrap().preset,
            Some(Preset::FivePlanes)
        );
        // Both may be given; the layers win at run time.
        let o = args(&format!("--preset five-planes --layer {SPEC}")).unwrap();
        assert_eq!((o.layers.len(), o.preset), (1, Some(Preset::FivePlanes)));
    }

    #[test]
    fn rejects_bad_arguments() {
        assert_eq!(args("--help"), Err(String::new()));
        assert!(args("").unwrap_err().contains("--preset"));
        assert!(args("--bogus").unwrap_err().contains("unknown option"));
        assert!(args("--layer").unwrap_err().contains("needs a value"));
        assert!(args("--preset").unwrap_err().contains("needs a value"));
        assert!(args("--preset six-planes")
            .unwrap_err()
            .contains("bad preset"));
        assert!(args("--preset one-cluster --preset two-clusters").is_err());
        assert!(args("--preset one-cluster --hold-ms x").is_err());
        let two = format!("--layer {SPEC} --layer {SPEC}");
        assert!(args(&two).unwrap_err().contains("twice"));
    }

    #[test]
    fn cluster_rule_and_best_pairs() {
        let rk3588 = rk3588_planes();
        let clusters: Vec<u32> = rk3588
            .iter()
            .filter(|p| p.is_cluster())
            .map(|p| p.id)
            .collect();
        assert_eq!(clusters, [33, 45, 51]);
        // SPARSE without YTR first, XR24 first.
        assert_eq!(
            rk3588[0].best_afbc(),
            Some((afbc::Format::Xr24, AFBC16_SPARSE))
        );
        assert_eq!(rk3588[3].best_afbc(), None);
        assert_eq!(rk3588[3].best_pair(), Some((afbc::Format::Xr24, 0)));
        let rk3572 = rk3572_planes();
        // Plane 150: the SPLIT pair cannot be built; AB24 sparse|ytr can.
        assert_eq!(
            rk3572[2].best_afbc(),
            Some((afbc::Format::Ab24, AFBC32_SPARSE_YTR))
        );
        // Plane 167 lists only SPLIT pairs: a Cluster with nothing to build.
        assert!(rk3572[3].is_cluster());
        assert_eq!(rk3572[3].best_afbc(), None);
        assert_eq!(rk3572[3].best_pair(), None);
        // A plane without IN_FORMATS lists its formats with linear only.
        let bare = PlaneDesc {
            id: 9,
            kind: Kind::Primary,
            formats: vec![AR24],
            in_formats: None,
            zpos: None,
        };
        assert!(!bare.is_cluster());
        assert!(bare.lists(AR24, 0) && !bare.lists(AR24, AFBC16) && !bare.lists(XR24, 0));
        assert_eq!(bare.best_pair(), Some((afbc::Format::Ar24, 0)));
    }

    #[test]
    fn preset_one_cluster() {
        let planes = rk3588_planes();
        let layers = preset_layers(Preset::OneCluster, &planes, 33, (1920, 1080)).unwrap();
        // Not the primary (33): the next Cluster, 45, over the primary.
        assert_eq!(
            layers,
            [Layer {
                plane: 45,
                format: afbc::Format::Xr24,
                modifier: AFBC16_SPARSE,
                src: (960, 528),
                dst: (480, 276, 960, 528),
                zpos: Some(1),
                pattern: Pattern::Quadrants,
            }]
        );
        // The primary alone is a Cluster: it is used.
        let only = vec![planes[0].clone(), planes[3].clone()];
        let layers = preset_layers(Preset::OneCluster, &only, 33, (1920, 1080)).unwrap();
        assert_eq!((layers[0].plane, layers[0].zpos), (33, Some(0)));
        // No Cluster plane at all.
        let esmart = vec![planes[3].clone()];
        let err = preset_layers(Preset::OneCluster, &esmart, 57, (1920, 1080)).unwrap_err();
        assert!(err.contains("no Cluster plane"), "{err}");
        // RK3572-like: the first Cluster that is not the primary, AB24 32x8.
        let layers = preset_layers(Preset::OneCluster, &rk3572_planes(), 60, (1920, 1080)).unwrap();
        assert_eq!(
            (
                layers[0].plane,
                layers[0].format,
                layers[0].modifier,
                layers[0].zpos
            ),
            (150, afbc::Format::Ab24, AFBC32_SPARSE_YTR, Some(3))
        );
    }

    #[test]
    fn preset_two_clusters() {
        let layers =
            preset_layers(Preset::TwoClusters, &rk3588_planes(), 33, (1920, 1080)).unwrap();
        let summary: Vec<_> = layers
            .iter()
            .map(|l| (l.plane, l.src, l.dst, l.zpos))
            .collect();
        assert_eq!(
            summary,
            [
                (33, (704, 528), (120, 276, 704, 528), Some(0)),
                (45, (704, 528), (1080, 276, 704, 528), Some(1)),
            ]
        );
        assert!(layers.iter().all(|l| l.modifier == AFBC16_SPARSE));
        // Side by side, inside the output.
        assert!(layers[0].dst.0 + layers[0].dst.2 as i32 <= layers[1].dst.0);
        assert!(layers[1].dst.0 + layers[1].dst.2 as i32 <= 1920);
        // RK3572-like: the second Cluster lists nothing the encoder builds.
        let err =
            preset_layers(Preset::TwoClusters, &rk3572_planes(), 60, (1920, 1080)).unwrap_err();
        assert!(err.contains("plane 167"), "{err}");
        let one = vec![rk3588_planes()[0].clone()];
        let err = preset_layers(Preset::TwoClusters, &one, 33, (1920, 1080)).unwrap_err();
        assert!(err.contains("needs 2"), "{err}");
    }

    #[test]
    fn preset_five_planes() {
        let layers = preset_layers(Preset::FivePlanes, &rk3588_planes(), 33, (1920, 1080)).unwrap();
        let summary: Vec<_> = layers
            .iter()
            .map(|l| (l.plane, l.modifier, l.src, l.dst, l.zpos))
            .collect();
        assert_eq!(
            summary,
            [
                (33, AFBC16_SPARSE, (1920, 1080), (0, 0, 1920, 1080), Some(0)),
                (45, AFBC16_SPARSE, (320, 176), (800, 182, 320, 176), Some(1)),
                (51, AFBC16_SPARSE, (320, 176), (320, 452, 320, 176), Some(2)),
                (57, 0, (320, 176), (1280, 452, 320, 176), Some(3)),
                (63, 0, (320, 176), (800, 722, 320, 176), Some(4)),
            ]
        );
        // The cursor plane is never taken; four usable planes are too few.
        let err =
            preset_layers(Preset::FivePlanes, &rk3572_planes(), 60, (1920, 1080)).unwrap_err();
        assert!(err.contains("needs 5"), "{err}");
        // Every layer passes the gate on its own plane.
        let planes = rk3588_planes();
        for layer in &layers {
            let plane = planes.iter().find(|p| p.id == layer.plane).unwrap();
            gate(layer, plane).unwrap();
        }
    }

    #[test]
    fn zpos_respects_range_and_mutability() {
        let mut planes = rk3588_planes();
        planes[1].zpos = Some(ZposInfo {
            min: 0,
            max: 7,
            current: 1,
            mutable: false,
        });
        planes[2].zpos = zpos(0, 0, 0);
        let mut layers: Vec<Layer> = [45, 51, 57]
            .iter()
            .map(|&plane| Layer {
                plane,
                format: afbc::Format::Xr24,
                modifier: 0,
                src: (8, 8),
                dst: (0, 0, 8, 8),
                zpos: Some(99),
                pattern: Pattern::Quadrants,
            })
            .collect();
        assign_zpos(&mut layers, &planes, 33);
        // 45 immutable: none; 51 range 0..=0 cannot go above the primary's 0:
        // none; 57 above the primary.
        let z: Vec<_> = layers.iter().map(|l| l.zpos).collect();
        assert_eq!(z, [None, None, Some(1)]);
    }

    #[test]
    fn gate_refuses_unlisted_and_unbuildable_pairs() {
        let rk3588 = rk3588_planes();
        let layer = |plane, format, modifier| Layer {
            plane,
            format,
            modifier,
            src: (64, 64),
            dst: (0, 0, 64, 64),
            zpos: None,
            pattern: Pattern::Quadrants,
        };
        // Listed and buildable: the encoder's layout comes back.
        let l = gate(&layer(33, afbc::Format::Xr24, AFBC16_SPARSE), &rk3588[0])
            .unwrap()
            .unwrap();
        assert_eq!((l.width, l.pitch, l.offset), (64, 256, 0));
        // Linear on an Esmart plane: listed, no layout.
        assert_eq!(
            gate(&layer(57, afbc::Format::Xr24, 0), &rk3588[3]),
            Ok(None)
        );
        // Linear on a Cluster plane: not listed (accepted by the RK3588
        // kernel, but this tool follows IN_FORMATS).
        let err = gate(&layer(33, afbc::Format::Xr24, 0), &rk3588[0]).unwrap_err();
        assert!(
            err.contains("does not list XR24") && err.contains("IN_FORMATS"),
            "{err}"
        );
        // AFBC on an Esmart plane, an unlisted format, 32x8 on a 16x16 plane.
        assert!(gate(&layer(57, afbc::Format::Xr24, AFBC16), &rk3588[3]).is_err());
        assert!(gate(&layer(33, afbc::Format::Xb24, AFBC16), &rk3588[0]).is_err());
        assert!(gate(
            &layer(33, afbc::Format::Xr24, AFBC32_SPARSE_YTR),
            &rk3588[0]
        )
        .is_err());
        // Listed but not buildable (SPLIT): the encoder's reason.
        let rk3572 = rk3572_planes();
        let err = gate(
            &layer(167, afbc::Format::Xr24, AFBC32_SPLIT_SPARSE_YTR),
            &rk3572[3],
        )
        .unwrap_err();
        assert!(
            err.contains("encoder cannot build") && err.contains("SPLIT"),
            "{err}"
        );
        let mut listed = rk3588[0].clone();
        listed.in_formats = Some(vec![(XR24, AFBC16_SPLIT_SPARSE)]);
        assert!(gate(&layer(33, afbc::Format::Xr24, AFBC16_SPLIT_SPARSE), &listed).is_err());
        // Cursor planes, a zpos without the property, a size out of range.
        assert!(gate(&layer(77, afbc::Format::Ar24, 0), &rk3572[1])
            .unwrap_err()
            .contains("cursor"));
        let mut no_zpos = rk3588[3].clone();
        no_zpos.zpos = None;
        let mut z = layer(57, afbc::Format::Xr24, 0);
        z.zpos = Some(1);
        assert!(gate(&z, &no_zpos).unwrap_err().contains("zpos"));
        let mut big = layer(33, afbc::Format::Xr24, AFBC16_SPARSE);
        big.src = (8192, 64);
        assert!(gate(&big, &rk3588[0]).is_err());
    }

    #[test]
    fn in_formats_blob() {
        // Header, 3 formats, 2 modifiers (AFBC16 on formats 0 and 2, linear
        // on 1).
        let mut blob = Vec::new();
        for v in [1u32, 0, 3, 24, 2, 40] {
            blob.extend_from_slice(&v.to_ne_bytes());
        }
        for f in [XR24, AR24, AB24] {
            blob.extend_from_slice(&f.to_ne_bytes());
        }
        blob.extend_from_slice(&[0; 4]);
        for (mask, modifier) in [(0b101u64, AFBC16), (0b010, 0)] {
            blob.extend_from_slice(&mask.to_ne_bytes());
            blob.extend_from_slice(&0u32.to_ne_bytes());
            blob.extend_from_slice(&0u32.to_ne_bytes());
            blob.extend_from_slice(&modifier.to_ne_bytes());
        }
        assert_eq!(
            parse_in_formats(&blob),
            [(XR24, AFBC16), (AB24, AFBC16), (AR24, 0)]
        );
        assert!(parse_in_formats(&blob[..10]).is_empty());
    }

    #[test]
    fn dmesg_filter_and_quirk() {
        let lines: Vec<String> = [
            "[  101.000001] usb 1-1: new high-speed USB device",
            "[  101.200000] rockchip-drm display-subsystem: [drm] Cluster1 should not be enabled before Cluster0",
            "[  101.300000] [drm:vop2_plane_atomic_check] *ERROR* AFBC not supported",
            "[  101.400000] eth0: link up",
            "[  101.500000] rockchip-vop2 fdd90000.vop: something",
        ]
        .map(String::from)
        .to_vec();
        let report = dmesg_report("hold", &lines);
        assert_eq!(
            report,
            [
                "DMESG-NEW phase=hold count=5 matched=3",
                "DMESG-LINE [  101.200000] rockchip-drm display-subsystem: [drm] Cluster1 should not be enabled before Cluster0",
                "DMESG-LINE [  101.300000] [drm:vop2_plane_atomic_check] *ERROR* AFBC not supported",
                "DMESG-LINE [  101.500000] rockchip-vop2 fdd90000.vop: something",
                "QUIRK-WARN yes phase=hold",
            ]
        );
        let report = dmesg_report("restore", &lines[3..4]);
        assert_eq!(
            report,
            [
                "DMESG-NEW phase=restore count=1 matched=0",
                "QUIRK-WARN no phase=restore"
            ]
        );
        assert_eq!(
            dmesg_report("test-only", &[]).last().unwrap(),
            "QUIRK-WARN no phase=test-only"
        );
        // The quirk text alone (no other keyword) matches; case matters for
        // the quirk, not for the keywords.
        assert!(log_line_matches(
            "Cluster1 should not be enabled before Cluster0"
        ));
        assert!(log_line_matches("VOP2 reset"));
        assert!(!log_line_matches(
            "cluster1 should not be enabled before cluster0"
        ));
    }

    #[test]
    fn dmesg_cap_keeps_quirk_lines() {
        let mut lines: Vec<String> = (0..250).map(|i| format!("[drm] line {i}")).collect();
        lines.push(format!("[drm] {QUIRK_TEXT}"));
        let report = dmesg_report("hold", &lines);
        assert_eq!(report[0], "DMESG-NEW phase=hold count=251 matched=251");
        let shown = report
            .iter()
            .filter(|l| l.starts_with("DMESG-LINE"))
            .count();
        assert_eq!(shown, LOG_LINE_CAP + 1);
        assert!(report.contains(&format!("DMESG-LINE [drm] {QUIRK_TEXT}")));
        assert!(report.contains(&"DMESG-CUT shown=200 matched=251".to_string()));
        assert_eq!(report.last().unwrap(), "QUIRK-WARN yes phase=hold");
    }

    #[test]
    fn kmsg_records_and_dmesg_diff() {
        assert_eq!(
            parse_kmsg_record("4,1234,101200000,-;rockchip-drm: [drm] hello\n SUBSYSTEM=drm\n"),
            Some("[  101.200000] rockchip-drm: [drm] hello".into())
        );
        assert_eq!(
            parse_kmsg_record("6,1,5,-,caller=T1;x\n"),
            Some("[    0.000005] x".into())
        );
        assert_eq!(parse_kmsg_record("no separator"), None);
        assert_eq!(parse_kmsg_record("6,1;x"), None);
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let before = s(&["a", "b", "c"]);
        assert_eq!(
            new_lines(&before, &s(&["a", "b", "c", "d", "e"])),
            s(&["d", "e"])
        );
        assert_eq!(new_lines(&before, &s(&["b", "c"])), s(&[]));
        // Wrapped: c is gone, everything counts.
        assert_eq!(new_lines(&before, &s(&["x", "y"])), s(&["x", "y"]));
        assert_eq!(new_lines(&[], &s(&["x"])), s(&["x"]));
        // A repeated last line: after its last occurrence.
        assert_eq!(new_lines(&s(&["c"]), &s(&["c", "d", "c", "e"])), s(&["e"]));
    }

    #[test]
    fn quadrant_split_matches_the_encoder_and_the_fill() {
        let afbc_layer = Layer {
            plane: 1,
            format: afbc::Format::Xr24,
            modifier: AFBC32_SPARSE_YTR,
            src: (100, 60),
            dst: (0, 0, 100, 60),
            zpos: None,
            pattern: Pattern::Quadrants,
        };
        let (sx, sy) = quadrant_split(&afbc_layer);
        assert_eq!((sx, sy), (32, 24));
        let layout =
            afbc::Layout::new(100, 60, afbc::parse_modifier(AFBC32_SPARSE_YTR).unwrap()).unwrap();
        let q = afbc::quadrants(&layout, [0, 1, 2, 3]);
        assert_eq!(
            (q(sx - 1, sy - 1), q(sx, sy - 1), q(sx - 1, sy), q(sx, sy)),
            (0, 1, 2, 3)
        );
        // Linear: the first right column is ceil(w / 2).
        let mut linear = afbc_layer.clone();
        linear.modifier = 0;
        linear.src = (5, 3);
        assert_eq!(quadrant_split(&linear), (3, 2));
        let mut buf = vec![0u8; 5 * 4 * 3];
        fill_linear(&mut buf, 20, &linear);
        let px =
            |x: usize, y: usize| u32::from_le_bytes(buf[y * 20 + x * 4..][..4].try_into().unwrap());
        assert_eq!(px(2, 1), 0xffff_0000);
        assert_eq!(px(3, 1), 0xff00_ff00);
        assert_eq!(px(2, 2), 0xff00_00ff);
        assert_eq!(px(4, 2), 0xffff_ffff);
        // AB24 stores R in the low byte.
        linear.format = afbc::Format::Ab24;
        fill_linear(&mut buf, 20, &linear);
        assert_eq!(&buf[0..4], &[0xff, 0, 0, 0xff]);
    }

    #[test]
    fn expect_lines_for_presets() {
        let layers =
            preset_layers(Preset::TwoClusters, &rk3588_planes(), 33, (1920, 1080)).unwrap();
        let lines = expect_lines(&layers, (1920, 1080));
        assert_eq!(lines.len(), 8);
        // 704x528 at 16x16: split at (352, 256); tl centre (176, 128).
        assert_eq!(
            lines[0],
            "EXPECT phase=commit \"33-tl\" x=296 y=404 fx=0.1542 fy=0.3741 rgb=#ff0000"
        );
        assert_eq!(
            lines[3],
            "EXPECT phase=commit \"33-br\" x=648 y=668 fx=0.3375 fy=0.6185 rgb=#ffffff"
        );
        assert!(lines[4].starts_with("EXPECT phase=commit \"45-tl\" x=1256 "));
        // Five planes: the tiles hide none of the primary's quadrant centres.
        let layers = preset_layers(Preset::FivePlanes, &rk3588_planes(), 33, (1920, 1080)).unwrap();
        let lines = expect_lines(&layers, (1920, 1080));
        assert_eq!(lines.len(), 20);
        assert!(lines.iter().all(|l| !l.contains("skipped")));
        assert_eq!(
            lines[0],
            "EXPECT phase=commit \"33-tl\" x=480 y=264 fx=0.2500 fy=0.2444 rgb=#ff0000"
        );
    }

    #[test]
    fn expect_lines_cover_scale_hiding_and_solid() {
        let base = Layer {
            plane: 10,
            format: afbc::Format::Xr24,
            modifier: 0,
            src: (100, 100),
            dst: (0, 0, 200, 200),
            zpos: Some(0),
            pattern: Pattern::Quadrants,
        };
        // A solid layer above the top left quadrant centre (50, 50 after 2x).
        let top = Layer {
            plane: 11,
            src: (20, 20),
            dst: (40, 40, 20, 20),
            zpos: Some(1),
            pattern: Pattern::Solid,
            ..base.clone()
        };
        let lines = expect_lines(&[base.clone(), top.clone()], (300, 300));
        let names: Vec<&str> = lines.iter().map(|l| l.split('"').nth(1).unwrap()).collect();
        assert_eq!(names, ["10-tr", "10-bl", "10-br", "11-solid"]);
        assert!(lines[3].ends_with("x=50 y=50 fx=0.1667 fy=0.1667 rgb=#ff00ff"));
        assert!(lines[0].contains("x=150 y=50 "));
        // Unknown zpos covers; off-output samples are left out.
        let mut unknown = top.clone();
        unknown.zpos = None;
        let mut low = base.clone();
        low.zpos = Some(5);
        // The solid layer (zpos unknown) hides 10-tl; 10-tr, 10-bl and 10-br
        // are off the 120x120 output; 11-solid is covered by plane 10, whose
        // zpos is not known to be lower.
        assert!(expect_lines(&[low, unknown], (120, 120)).is_empty());
    }

    #[test]
    fn dump_builtin_set_names_and_json() {
        let dumps = dump_cases(&[]).unwrap();
        assert_eq!(dumps.len(), DUMP_CASES.len());
        let d = dumps
            .iter()
            .find(|d| d.name == "16x16-sparse-quadrants")
            .unwrap();
        assert_eq!(
            d.json,
            format!(
                "{{\"case\": \"16x16-sparse-quadrants\", \"width\": 64, \"height\": 32, \"format\": \"XR24\", \"modifier\": \"0x0800000000000041\", \"modifier_name\": \"afbc-16x16-sparse\", \"pitch\": 256, \"offset\": 0, \"size\": {}, \"pattern\": \"quadrants\"}}\n",
                d.buffer.len()
            )
        );
        // 8 superblocks: 128 header bytes, body at 128, 1024 each.
        assert_eq!(d.buffer.len(), 128 + 8 * 1024);
        let odd = dumps
            .iter()
            .find(|d| d.name == "16x16-sparse-odd-quadrants")
            .unwrap();
        assert!(odd.json.contains("\"width\": 50, \"height\": 38"));
        assert!(odd.json.contains("\"pitch\": 256"));
        let mut names: Vec<_> = dumps.iter().map(|d| d.name.clone()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), DUMP_CASES.len());
    }

    #[test]
    fn dump_layer_file_names_and_files() {
        let options = args(&format!(
            "--dump-buffer out --layer {SPEC} --layer plane=45,format=AB24,modifier=afbc-32x8-sparse-ytr,src=64x16,dst=0,0,64x16,pattern=solid"
        ))
        .unwrap();
        assert_eq!(options.dump_dir.as_deref(), Some("out"));
        let dumps = dump_cases(&options.layers).unwrap();
        assert_eq!(
            dumps[0].name,
            "layer-33-afbc-16x16-sparse-xr24-quadrants-704x528"
        );
        assert_eq!(
            dumps[1].name,
            "layer-45-afbc-32x8-sparse-ytr-ab24-solid-64x16"
        );
        assert!(dumps[1]
            .json
            .contains("\"modifier\": \"0x0800000000000052\""));
        let dir = std::env::temp_dir().join(format!("afbc_probe-dump-{}", std::process::id()));
        let lines = write_dumps(&dir, &dumps).unwrap();
        assert!(
            lines[1].starts_with("DUMP case=layer-45-afbc-32x8-sparse-ytr-ab24-solid-64x16 file=")
        );
        let written =
            std::fs::read(dir.join("layer-45-afbc-32x8-sparse-ytr-ab24-solid-64x16.afbc")).unwrap();
        assert_eq!(written, dumps[1].buffer);
        let json = std::fs::read_to_string(
            dir.join("layer-45-afbc-32x8-sparse-ytr-ab24-solid-64x16.json"),
        )
        .unwrap();
        assert_eq!(json, dumps[1].json);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn dump_refuses_preset_linear_and_split() {
        assert!(args("--dump-buffer out --preset one-cluster").is_err());
        let linear = args(
            "--dump-buffer out --layer plane=1,format=XR24,modifier=linear,src=64x16,dst=0,0,64x16",
        )
        .unwrap();
        assert!(dump_cases(&linear.layers).is_err());
        let split = args("--dump-buffer out --layer plane=1,format=XR24,modifier=afbc-16x16-split,src=64x16,dst=0,0,64x16").unwrap();
        assert!(dump_cases(&split.layers).is_err());
    }

    #[test]
    fn dump_buffer_matches_drm_fill() {
        // The same bytes the DRM modes encode: header 0 points at the body.
        let d = &dump_cases(&[]).unwrap()[1];
        let (payload, sizes) = afbc::parse_header_block(d.buffer[..16].try_into().unwrap());
        assert_eq!(payload, 128);
        assert_eq!(sizes, [1; 16]);
    }
}
