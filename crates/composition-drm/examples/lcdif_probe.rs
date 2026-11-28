//! LCDIFv3 probe: the framebuffer pitch, format and alpha cases that
//! `docs/imx8mp-x2-board.md` marks "not measured" for the i.MX8M Plus
//! (imx-drm / imx-lcdifv3: one primary plane per CRTC, no modifiers). It
//! works on any KMS card, though; nothing in it is specific to the board
//! except the format list.
//!
//! ```text
//! cargo run -p composition-drm --example lcdif_probe -- (--driver NAME | --by-path NAME) MODE [options]
//!
//! card (exactly one; there is no card index on purpose):
//!   --driver NAME    the first /dev/dri/cardN, in number order, whose DRM driver
//!                    name is NAME (`imx-drm`) and that has KMS resources
//!   --by-path NAME   /dev/dri/by-path/NAME (`platform-display-subsystem-card`)
//!
//! MODE:
//!   testonly-formats  one TEST_ONLY commit per format
//!   pitch             a framebuffer pitch change, TEST_ONLY and real, with and
//!                     without ALLOW_MODESET
//!   alpha             a quadrant pattern in XR24, AR24 and AB24, held on screen
//!
//! options:
//!   --connector ID   connector to use (default: the first connected one)
//!   --seconds N      alpha: how long each picture stays up (default 5)
//!   --pad-pixels N   pitch: how many pixels wider the second buffer is (default 64)
//! ```
//!
//! The program becomes DRM master (or exits with status 2; it never stops
//! other processes) and uses the connector's running mode, or its preferred
//! mode if the CRTC is off. Every framebuffer is made with plain ADDFB2: no
//! modifier flag. Only the primary plane of the CRTC is touched. Whatever the
//! outcome, including an error, the primary plane's placement properties
//! (`FB_ID`, `CRTC_ID`, `SRC_*`, `CRTC_*`) are put back to the values read at
//! start, and a CRTC that was off is switched off again (`RESTORE` line).
//!
//! # Output
//!
//! One line per fact; nothing beyond DRM objects is printed (no device path,
//! host name or kernel version).
//!
//! ```text
//! CARD driver=imx-drm select=driver
//! MODE 1920x1080@60Hz connector 36 crtc 37 running=1
//! START crtc_active=1 primary=35 primary_fb=60
//! RESULT testonly format=RG16 addfb=ok commit=ok
//! RESULT testonly format=AR15 addfb=EINVAL commit=skipped
//! RESULT pitch step=base pitch=7680 commit=ok
//! RESULT pitch step=wide pitch=7936 testonly=1 allow_modeset=0 commit=EINVAL
//! RESULT alpha format=AR24 commit=ok seconds=5
//! RESTORE ok
//! VERDICT lcdif_probe: DONE
//! ```
//!
//! `commit` is `ok`, an errno name (`EINVAL`, `ERANGE`, `ENOSPC`, `EBUSY`,
//! ... or `errno<N>`) or `skipped`. `ok` is what the kernel accepted, not a
//! picture. `testonly-formats` runs every TEST_ONLY with ALLOW_MODESET so the
//! answer is about the format, not about a modeset.
//!
//! `pitch` commits a full-screen XR24 buffer (`step=base`), then a second
//! buffer of the same visible size whose pitch is larger (a dumb buffer
//! `--pad-pixels` wider, the framebuffer still the output size; `step=wide`),
//! TEST_ONLY and for real, each with and without ALLOW_MODESET. After a real
//! commit that succeeded the base buffer is committed again (`step=reset`)
//! so the next real case also changes the pitch. The pitch of each buffer is
//! on its line. The base buffer is solid blue, the wide one solid green.
//!
//! `alpha` commits three full-screen buffers in turn and holds each for
//! `--seconds`. All three hold the same bytes' RGB; the picture is four
//! quadrants of one colour (#ff8000) that differ only in the alpha channel:
//!
//! ```text
//! LAYOUT alpha rgb=#ff8000 tl=0x00 tr=0x40 bl=0xc0 br=0xff
//! ```
//!
//! Order: XR24 (reference: the X byte holds the same alpha values and is
//! ignored), AR24, AB24 (AB24 is ABGR8888, the same colour with red and blue
//! swapped in memory). If the four quadrants look the same in every
//! picture, alpha does not change the scanout; if AR24 or AB24 shows
//! quadrants of different brightness, or differs from XR24, it does. The
//! `PHASE alpha format=...` line is printed when a picture goes up, so a
//! camera capture can be matched to it.
//!
//! The exit status is 0 after `VERDICT ... DONE` (whatever the commits
//! answered) and 2 for a usage error, an unusable card or a missing DRM
//! master (`VERDICT lcdif_probe: FAIL ...`).

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::io;
use std::process::ExitCode;
use std::time::Duration;

use composition_drm::Card;
use drm::buffer::{Buffer, DrmFourcc, DrmModifier, PlanarBuffer};
use drm::control::atomic::AtomicModeReq;
use drm::control::dumbbuffer::DumbBuffer;
use drm::control::{
    connector, crtc, framebuffer, plane, property, AtomicCommitFlags, Device as ControlDevice,
    FbCmd2Flags, ModeTypeFlags, PlaneType, ResourceHandle,
};
use drm::{ClientCapability, Device as BasicDevice};

const USAGE: &str = "usage: lcdif_probe (--driver NAME | --by-path NAME) \
(testonly-formats | pitch | alpha) [--connector ID] [--seconds N] [--pad-pixels N]
  --driver NAME    first /dev/dri/cardN whose DRM driver name is NAME and that has KMS
  --by-path NAME   /dev/dri/by-path/NAME
  testonly-formats TEST_ONLY of RG16 XB24 AB24 AR15 XR15 (and XR24 AR24 as controls),
                   plain ADDFB2 without the modifier flag
  pitch            XR24 full screen, then a wider-pitch buffer: TEST_ONLY and real,
                   each with and without ALLOW_MODESET
  alpha            XR24, AR24, AB24 quadrants with alpha 0x00 0x40 0xc0 0xff, held for
                   --seconds (default 5), for a camera picture
  --pad-pixels N   pitch: extra pixels of the wide buffer (default 64)
The primary plane is restored on exit. Prints RESULT lines.";

#[derive(Clone, Debug, PartialEq, Eq)]
enum Select {
    Driver(String),
    ByPath(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    TestonlyFormats,
    Pitch,
    Alpha,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Options {
    select: Select,
    mode: Mode,
    connector: Option<u32>,
    seconds: u64,
    pad_pixels: u32,
}

/// Parses the arguments after the program name. An empty error asks for the
/// usage text alone.
fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<Options, String> {
    let (mut select, mut mode) = (None, None);
    let (mut connector, mut seconds, mut pad_pixels) = (None, 5u64, 64u32);
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or(format!("{name} needs a value"));
        let number = |text: &str| {
            text.parse::<u32>()
                .map_err(|_| format!("bad number {text}"))
        };
        match arg.as_str() {
            "--driver" | "--by-path" => {
                let text = value(&arg)?;
                if select.is_some() {
                    return Err("give one of --driver and --by-path, once".into());
                }
                if text.is_empty() || text.contains('/') {
                    return Err(format!("bad name {text}: no slash, not empty"));
                }
                select = Some(if arg == "--driver" {
                    Select::Driver(text)
                } else {
                    Select::ByPath(text)
                });
            }
            "--connector" => connector = Some(number(&value("--connector")?)?),
            "--seconds" => seconds = u64::from(number(&value("--seconds")?)?),
            "--pad-pixels" => {
                pad_pixels = number(&value("--pad-pixels")?)?;
                if pad_pixels == 0 || pad_pixels > 4096 {
                    return Err("--pad-pixels must be 1..=4096".into());
                }
            }
            "-h" | "--help" => return Err(String::new()),
            "testonly-formats" | "pitch" | "alpha" => {
                if mode.is_some() {
                    return Err("give one mode".into());
                }
                mode = Some(match arg.as_str() {
                    "testonly-formats" => Mode::TestonlyFormats,
                    "pitch" => Mode::Pitch,
                    _ => Mode::Alpha,
                });
            }
            other if other.starts_with('-') => return Err(format!("unknown option {other}")),
            other => return Err(format!("unknown mode {other}")),
        }
    }
    Ok(Options {
        select: select.ok_or("a card is needed: --driver NAME or --by-path NAME")?,
        mode: mode.ok_or("a mode is needed: testonly-formats, pitch or alpha")?,
        connector,
        seconds,
        pad_pixels,
    })
}

/// Names of the errnos this probe is likely to meet.
fn errno_name(errno: i32) -> String {
    match errno {
        1 => "EPERM".into(),
        2 => "ENOENT".into(),
        5 => "EIO".into(),
        12 => "ENOMEM".into(),
        13 => "EACCES".into(),
        14 => "EFAULT".into(),
        16 => "EBUSY".into(),
        19 => "ENODEV".into(),
        22 => "EINVAL".into(),
        28 => "ENOSPC".into(),
        34 => "ERANGE".into(),
        38 => "ENOSYS".into(),
        95 => "EOPNOTSUPP".into(),
        n => format!("errno{n}"),
    }
}

type Check = Result<(), i32>;

fn check_text(check: Check) -> String {
    match check {
        Ok(()) => "ok".into(),
        Err(errno) => errno_name(errno),
    }
}

fn errno_of(error: &io::Error) -> i32 {
    error.raw_os_error().unwrap_or(-1)
}

fn fail(what: &str) -> impl Fn(io::Error) -> String + '_ {
    move |e| format!("{what}: {e}")
}

/// A format under test: KMS name, fourcc and bits per pixel.
struct Format {
    name: &'static str,
    fourcc: DrmFourcc,
    bpp: u32,
}

/// The seven formats the X2's plane lists; XR24 and AR24 are the controls.
const FORMATS: [Format; 7] = [
    Format {
        name: "RG16",
        fourcc: DrmFourcc::Rgb565,
        bpp: 16,
    },
    Format {
        name: "XB24",
        fourcc: DrmFourcc::Xbgr8888,
        bpp: 32,
    },
    Format {
        name: "AB24",
        fourcc: DrmFourcc::Abgr8888,
        bpp: 32,
    },
    Format {
        name: "AR15",
        fourcc: DrmFourcc::Argb1555,
        bpp: 16,
    },
    Format {
        name: "XR15",
        fourcc: DrmFourcc::Xrgb1555,
        bpp: 16,
    },
    Format {
        name: "XR24",
        fourcc: DrmFourcc::Xrgb8888,
        bpp: 32,
    },
    Format {
        name: "AR24",
        fourcc: DrmFourcc::Argb8888,
        bpp: 32,
    },
];

/// The alpha of the four quadrants (top left, top right, bottom left,
/// bottom right) and their shared colour.
const QUADRANT_ALPHA: [u8; 4] = [0x00, 0x40, 0xc0, 0xff];
const QUADRANT_RGB: [u8; 3] = [0xff, 0x80, 0x00];

/// The quadrant (0..4, row-major) of a pixel.
fn quadrant_of(x: u32, y: u32, width: u32, height: u32) -> usize {
    usize::from(y >= height / 2) * 2 + usize::from(x >= width / 2)
}

/// Fills a 32 bpp buffer with the alpha quadrants. `bgr` is the byte order
/// of ABGR8888 (red first in memory), otherwise ARGB8888 (blue first).
fn fill_alpha_quadrants(bytes: &mut [u8], pitch: usize, size: (u32, u32), bgr: bool) {
    let [r, g, b] = QUADRANT_RGB;
    for (y, row) in bytes.chunks_mut(pitch).take(size.1 as usize).enumerate() {
        for (x, pixel) in row.chunks_exact_mut(4).take(size.0 as usize).enumerate() {
            let a = QUADRANT_ALPHA[quadrant_of(x as u32, y as u32, size.0, size.1)];
            pixel.copy_from_slice(&if bgr { [r, g, b, a] } else { [b, g, r, a] });
        }
    }
}

/// Fills a 32 bpp buffer with one opaque XRGB colour.
fn fill_solid(bytes: &mut [u8], pitch: usize, size: (u32, u32), [r, g, b]: [u8; 3]) {
    for row in bytes.chunks_mut(pitch).take(size.1 as usize) {
        for pixel in row.chunks_exact_mut(4).take(size.0 as usize) {
            pixel.copy_from_slice(&[b, g, r, 0xff]);
        }
    }
}

type Props = HashMap<String, Prop>;

/// A property of an object: handle, value at the time of the read and
/// whether userspace may set it.
#[derive(Clone, Copy)]
struct Prop {
    handle: property::Handle,
    value: u64,
    mutable: bool,
}

fn named_properties<H: ResourceHandle>(card: &Card, handle: H) -> io::Result<Props> {
    let set = card.get_properties(handle)?;
    let mut named = HashMap::new();
    for (prop, value) in set.iter() {
        let info = card.get_property(*prop)?;
        named.insert(
            info.name().to_string_lossy().into_owned(),
            Prop {
                handle: *prop,
                value: *value,
                mutable: info.mutable(),
            },
        );
    }
    Ok(named)
}

fn prop(props: &Props, name: &str) -> Result<Prop, String> {
    props
        .get(name)
        .copied()
        .ok_or_else(|| format!("no property {name}"))
}

/// A dumb buffer and the framebuffer made from it.
struct Fb {
    dumb: DumbBuffer,
    fb: framebuffer::Handle,
    pitch: u32,
}

struct Layout {
    size: (u32, u32),
    format: DrmFourcc,
    pitches: [u32; 4],
    handles: [Option<drm::buffer::Handle>; 4],
}

impl PlanarBuffer for Layout {
    fn size(&self) -> (u32, u32) {
        self.size
    }
    fn format(&self) -> DrmFourcc {
        self.format
    }
    fn modifier(&self) -> Option<DrmModifier> {
        None
    }
    fn pitches(&self) -> [u32; 4] {
        self.pitches
    }
    fn handles(&self) -> [Option<drm::buffer::Handle>; 4] {
        self.handles
    }
    fn offsets(&self) -> [u32; 4] {
        [0; 4]
    }
}

/// Why a framebuffer could not be made, with the errno.
#[derive(Debug, PartialEq, Eq)]
enum FbError {
    Dumb(i32),
    Map(i32),
    AddFb(i32),
}

impl FbError {
    fn text(&self) -> String {
        match self {
            FbError::Dumb(e) => format!("dumb={}", errno_name(*e)),
            FbError::Map(e) => format!("map={}", errno_name(*e)),
            FbError::AddFb(e) => errno_name(*e),
        }
    }
}

/// A framebuffer of `size` in `format`, on a dumb buffer `extra` pixels wider
/// than `size` (its pitch is then larger), made with ADDFB2 without the
/// modifier flag. `fill` gets the mapped bytes and the pitch.
fn make_fb(
    card: &Card,
    size: (u32, u32),
    format: &Format,
    extra: u32,
    fill: impl FnOnce(&mut [u8], usize),
) -> Result<Fb, FbError> {
    let mut dumb = card
        .create_dumb_buffer((size.0 + extra, size.1), format.fourcc, format.bpp)
        .map_err(|e| FbError::Dumb(errno_of(&e)))?;
    let pitch = dumb.pitch();
    let handle = dumb.handle();
    let mapped = match card.map_dumb_buffer(&mut dumb) {
        Ok(mut mapping) => {
            fill(mapping.as_mut(), pitch as usize);
            Ok(())
        }
        Err(e) => Err(errno_of(&e)),
    };
    if let Err(errno) = mapped {
        let _ = card.destroy_dumb_buffer(dumb);
        return Err(FbError::Map(errno));
    }
    let layout = Layout {
        size,
        format: format.fourcc,
        pitches: [pitch, 0, 0, 0],
        handles: [Some(handle), None, None, None],
    };
    match card.add_planar_framebuffer(&layout, FbCmd2Flags::empty()) {
        Ok(fb) => Ok(Fb { dumb, fb, pitch }),
        Err(e) => {
            let _ = card.destroy_dumb_buffer(dumb);
            Err(FbError::AddFb(errno_of(&e)))
        }
    }
}

fn release(card: &Card, fb: Fb) {
    let _ = card.destroy_framebuffer(fb.fb);
    let _ = card.destroy_dumb_buffer(fb.dumb);
}

/// Opens `path` read-write and checks it has KMS resources.
fn open_kms(path: &std::path::Path) -> Result<Card, String> {
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .map_err(|e| format!("cannot open {}: {e}", path.display()))?;
    let card = Card::from_fd(file.into());
    let resources = card
        .resource_handles()
        .map_err(|e| format!("{}: no KMS resources: {e}", path.display()))?;
    if resources.crtcs().is_empty() {
        return Err(format!("{}: no CRTC", path.display()));
    }
    Ok(card)
}

fn driver_name(card: &Card) -> Option<String> {
    card.get_driver()
        .ok()
        .map(|info| info.name().to_string_lossy().into_owned())
}

/// The card the options select, never by a fixed index.
fn open_card(select: &Select) -> Result<Card, String> {
    match select {
        Select::ByPath(name) => open_kms(&std::path::Path::new("/dev/dri/by-path").join(name)),
        Select::Driver(wanted) => {
            let mut cards: Vec<(u32, std::path::PathBuf)> = std::fs::read_dir("/dev/dri")
                .map_err(|e| format!("cannot read /dev/dri: {e}"))?
                .filter_map(|entry| {
                    let entry = entry.ok()?;
                    let name = entry.file_name().to_string_lossy().into_owned();
                    let index = name.strip_prefix("card")?.parse().ok()?;
                    Some((index, entry.path()))
                })
                .collect();
            cards.sort();
            let mut seen = Vec::new();
            for (_, path) in cards {
                let Ok(card) = open_kms(&path) else { continue };
                match driver_name(&card) {
                    Some(name) if name == *wanted => return Ok(card),
                    Some(name) => seen.push(name),
                    None => {}
                }
            }
            Err(format!(
                "no KMS card with driver {wanted} (KMS drivers seen: {})",
                seen.join(", ")
            ))
        }
    }
}

/// The output, its CRTC, the primary plane and what to put back.
struct Ctx {
    card: Card,
    crtc: crtc::Handle,
    connector: connector::Handle,
    connector_props: Props,
    crtc_props: Props,
    mode_blob: u64,
    output: (u32, u32),
    was_active: bool,
    plane: plane::Handle,
    plane_props: Props,
    /// Planes that can reach the CRTC (any type but cursor), for switching
    /// off after a restore of a CRTC that was off.
    others: Vec<(plane::Handle, Props)>,
}

const PLACEMENT: [&str; 10] = [
    "FB_ID", "CRTC_ID", "SRC_X", "SRC_Y", "SRC_W", "SRC_H", "CRTC_X", "CRTC_Y", "CRTC_W", "CRTC_H",
];

impl Ctx {
    fn commit(&self, flags: AtomicCommitFlags, req: AtomicModeReq) -> Check {
        self.card
            .atomic_commit(flags, req)
            .map_err(|e| errno_of(&e))
    }

    /// The primary plane full screen at (0,0) showing `fb`; with `modeset`,
    /// the connector, mode and ACTIVE too.
    fn full_screen(&self, fb: framebuffer::Handle, modeset: bool) -> Result<AtomicModeReq, String> {
        let mut req = AtomicModeReq::new();
        if modeset {
            req.add_property(
                self.connector,
                prop(&self.connector_props, "CRTC_ID")?.handle,
                property::Value::CRTC(Some(self.crtc)),
            );
            req.add_property(
                self.crtc,
                prop(&self.crtc_props, "MODE_ID")?.handle,
                property::Value::Blob(self.mode_blob),
            );
            req.add_property(
                self.crtc,
                prop(&self.crtc_props, "ACTIVE")?.handle,
                property::Value::Boolean(true),
            );
        }
        let p = |name: &str| prop(&self.plane_props, name).map(|p| p.handle);
        let h = self.plane;
        req.add_property(h, p("FB_ID")?, property::Value::Framebuffer(Some(fb)));
        req.add_property(h, p("CRTC_ID")?, property::Value::CRTC(Some(self.crtc)));
        let (w, hgt) = self.output;
        let source = [0, 0, u64::from(w) << 16, u64::from(hgt) << 16];
        for (name, v) in ["SRC_X", "SRC_Y", "SRC_W", "SRC_H"].into_iter().zip(source) {
            req.add_property(h, p(name)?, property::Value::UnsignedRange(v));
        }
        req.add_property(h, p("CRTC_X")?, property::Value::SignedRange(0));
        req.add_property(h, p("CRTC_Y")?, property::Value::SignedRange(0));
        req.add_property(h, p("CRTC_W")?, property::Value::UnsignedRange(w.into()));
        req.add_property(h, p("CRTC_H")?, property::Value::UnsignedRange(hgt.into()));
        Ok(req)
    }

    /// The first full-screen commit: a modeset if the CRTC was off.
    fn show(&self, fb: &Fb) -> Result<Check, String> {
        let modeset = !self.was_active;
        let flags = if modeset {
            AtomicCommitFlags::ALLOW_MODESET
        } else {
            AtomicCommitFlags::empty()
        };
        Ok(self.commit(flags, self.full_screen(fb.fb, modeset)?))
    }

    /// Puts the values read at start back. ALLOW_MODESET is always set so a
    /// pitch the probe changed can go back.
    fn restore(&self) -> Check {
        let mut req = AtomicModeReq::new();
        for name in PLACEMENT {
            if let Some(p) = self.plane_props.get(name).filter(|p| p.mutable) {
                req.add_property(self.plane, p.handle, property::Value::Unknown(p.value));
            }
        }
        if !self.was_active {
            for (handle, props) in &self.others {
                if let (Some(fb), Some(crtc_id)) = (props.get("FB_ID"), props.get("CRTC_ID")) {
                    req.add_property(*handle, fb.handle, property::Value::Framebuffer(None));
                    req.add_property(*handle, crtc_id.handle, property::Value::CRTC(None));
                }
            }
            if let Some(p) = self.connector_props.get("CRTC_ID") {
                req.add_property(self.connector, p.handle, property::Value::Unknown(p.value));
            }
            if let Some(p) = self.crtc_props.get("ACTIVE") {
                req.add_property(self.crtc, p.handle, property::Value::Boolean(false));
            }
        }
        self.commit(AtomicCommitFlags::ALLOW_MODESET, req)
    }
}

/// Opens the card, becomes master and reads the output and primary plane.
fn open(options: &Options) -> Result<Ctx, String> {
    let card = open_card(&options.select)?;
    println!(
        "CARD driver={} select={}",
        driver_name(&card).unwrap_or_else(|| "unknown".into()),
        match options.select {
            Select::Driver(_) => "driver",
            Select::ByPath(_) => "by-path",
        }
    );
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
    let was_active = prop(&crtc_props, "ACTIVE")?.value != 0;
    let preferred = info
        .modes()
        .iter()
        .find(|m| m.mode_type().contains(ModeTypeFlags::PREFERRED))
        .or_else(|| info.modes().first())
        .copied()
        .ok_or("no mode")?;
    let running = card
        .get_crtc(crtc)
        .map_err(fail("crtc"))?
        .mode()
        .filter(|_| was_active);
    let mode = running.unwrap_or(preferred);
    let (mw, mh) = mode.size();
    let output = (u32::from(mw), u32::from(mh));
    println!(
        "MODE {}x{}@{}Hz connector {} crtc {} running={}",
        output.0,
        output.1,
        mode.vrefresh(),
        u32::from(connector),
        u32::from(crtc),
        u8::from(running.is_some())
    );
    let connector_props = named_properties(&card, connector).map_err(fail("connector props"))?;

    let mut primary = None;
    let mut others = Vec::new();
    let mut handles = card.plane_handles().map_err(fail("planes"))?;
    handles.sort_by_key(|h| u32::from(*h));
    for handle in handles {
        let pinfo = card.get_plane(handle).map_err(fail("plane"))?;
        if !resources
            .filter_crtcs(pinfo.possible_crtcs())
            .contains(&crtc)
        {
            continue;
        }
        let props = named_properties(&card, handle).map_err(fail("plane props"))?;
        let kind = props.get("type").map(|p| p.value as u32);
        if kind == Some(PlaneType::Cursor as u32) {
            continue;
        }
        if kind == Some(PlaneType::Primary as u32) && primary.is_none() {
            primary = Some((handle, props.clone()));
        }
        others.push((handle, props));
    }
    let (plane, plane_props) = primary.ok_or("no primary plane can drive the CRTC")?;
    println!(
        "START crtc_active={} primary={} primary_fb={}",
        u8::from(was_active),
        u32::from(plane),
        prop(&plane_props, "FB_ID")?.value
    );
    let mode_blob = match card
        .create_property_blob(&mode)
        .map_err(fail("mode blob"))?
    {
        property::Value::Blob(id) => id,
        _ => return Err("mode blob".into()),
    };
    Ok(Ctx {
        card,
        crtc,
        connector,
        connector_props,
        crtc_props,
        mode_blob,
        output,
        was_active,
        plane,
        plane_props,
        others,
    })
}

/// One TEST_ONLY commit per format, with ALLOW_MODESET.
fn testonly_formats(ctx: &Ctx) -> Result<(), String> {
    for format in &FORMATS {
        let fb = make_fb(&ctx.card, ctx.output, format, 0, |_, _| {});
        let line = match fb {
            Ok(fb) => {
                let req = ctx.full_screen(fb.fb, !ctx.was_active)?;
                let result = ctx.commit(
                    AtomicCommitFlags::TEST_ONLY | AtomicCommitFlags::ALLOW_MODESET,
                    req,
                );
                release(&ctx.card, fb);
                format!("addfb=ok commit={}", check_text(result))
            }
            Err(e) => format!("addfb={} commit=skipped", e.text()),
        };
        println!("RESULT testonly format={} {line}", format.name);
    }
    Ok(())
}

/// The pitch cases. `touched` is set before the first real commit. Buffers
/// go to `keep`: a framebuffer on a plane must outlive the restore.
fn pitch(
    ctx: &Ctx,
    options: &Options,
    touched: &mut bool,
    keep: &mut Vec<Fb>,
) -> Result<(), String> {
    let xr24 = &FORMATS[5];
    let base = make_fb(&ctx.card, ctx.output, xr24, 0, |b, p| {
        fill_solid(b, p, ctx.output, [0, 0, 0xff]);
    })
    .map_err(|e| format!("base buffer: {}", e.text()))?;
    keep.push(base);
    let wide = make_fb(&ctx.card, ctx.output, xr24, options.pad_pixels, |b, p| {
        fill_solid(b, p, ctx.output, [0, 0xff, 0]);
    })
    .map_err(|e| format!("wide buffer: {}", e.text()))?;
    keep.push(wide);
    pitch_cases(ctx, &keep[0], &keep[1], touched)
}

fn pitch_cases(ctx: &Ctx, base: &Fb, wide: &Fb, touched: &mut bool) -> Result<(), String> {
    if base.pitch == wide.pitch {
        return Err(format!(
            "both buffers have pitch {}; raise --pad-pixels",
            base.pitch
        ));
    }
    *touched = true;
    let shown = ctx.show(base)?;
    println!(
        "RESULT pitch step=base pitch={} commit={}",
        base.pitch,
        check_text(shown)
    );
    if shown.is_err() {
        return Err("the base buffer cannot be committed; no pitch case is meaningful".into());
    }
    for (testonly, allow_modeset) in [(true, false), (true, true), (false, false), (false, true)] {
        let mut flags = AtomicCommitFlags::empty();
        flags.set(AtomicCommitFlags::TEST_ONLY, testonly);
        flags.set(AtomicCommitFlags::ALLOW_MODESET, allow_modeset);
        let result = ctx.commit(flags, ctx.full_screen(wide.fb, false)?);
        println!(
            "RESULT pitch step=wide pitch={} testonly={} allow_modeset={} commit={}",
            wide.pitch,
            u8::from(testonly),
            u8::from(allow_modeset),
            check_text(result)
        );
        if !testonly && result.is_ok() {
            // Back to the base pitch, so the next real case changes it too.
            let back = ctx.commit(
                AtomicCommitFlags::ALLOW_MODESET,
                ctx.full_screen(base.fb, false)?,
            );
            println!(
                "RESULT pitch step=reset pitch={} allow_modeset=1 commit={}",
                base.pitch,
                check_text(back)
            );
        }
    }
    Ok(())
}

/// XR24, AR24 and AB24 alpha quadrants, each held on screen.
fn alpha(
    ctx: &Ctx,
    options: &Options,
    touched: &mut bool,
    keep: &mut Vec<Fb>,
) -> Result<(), String> {
    println!(
        "LAYOUT alpha rgb=#{:02x}{:02x}{:02x} tl={:#04x} tr={:#04x} bl={:#04x} br={:#04x}",
        QUADRANT_RGB[0],
        QUADRANT_RGB[1],
        QUADRANT_RGB[2],
        QUADRANT_ALPHA[0],
        QUADRANT_ALPHA[1],
        QUADRANT_ALPHA[2],
        QUADRANT_ALPHA[3]
    );
    for (name, index, bgr) in [("XR24", 5, false), ("AR24", 6, false), ("AB24", 2, true)] {
        let format = &FORMATS[index];
        debug_assert_eq!(format.name, name);
        let fb = match make_fb(&ctx.card, ctx.output, format, 0, |b, p| {
            fill_alpha_quadrants(b, p, ctx.output, bgr);
        }) {
            Ok(fb) => fb,
            Err(e) => {
                println!("RESULT alpha format={name} commit=skipped fb={}", e.text());
                continue;
            }
        };
        *touched = true;
        let shown = ctx.show(&fb);
        let outcome = shown
            .as_ref()
            .map_or_else(|e| e.clone(), |c| check_text(*c));
        if matches!(shown, Ok(Ok(()))) {
            println!("PHASE alpha format={name}");
            std::thread::sleep(Duration::from_secs(options.seconds));
        }
        println!(
            "RESULT alpha format={name} commit={outcome} seconds={}",
            options.seconds
        );
        keep.push(fb);
    }
    Ok(())
}

fn run(options: &Options) -> Result<(), String> {
    let ctx = open(options)?;
    let mut touched = false;
    let mut keep: Vec<Fb> = Vec::new();
    let result = match options.mode {
        Mode::TestonlyFormats => testonly_formats(&ctx),
        Mode::Pitch => pitch(&ctx, options, &mut touched, &mut keep),
        Mode::Alpha => alpha(&ctx, options, &mut touched, &mut keep),
    };
    if touched {
        println!("RESTORE {}", check_text(ctx.restore()));
    }
    for fb in keep {
        release(&ctx.card, fb);
    }
    let _ = ctx.card.destroy_property_blob(ctx.mode_blob);
    result
}

fn main() -> ExitCode {
    let help = std::env::args().skip(1).any(|a| a == "-h" || a == "--help");
    let options = match parse_args(std::env::args().skip(1)) {
        Ok(options) => options,
        Err(message) => {
            if help {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            if !message.is_empty() {
                eprintln!("{message}");
            }
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(&options) {
        Ok(()) => {
            println!("VERDICT lcdif_probe: DONE");
            ExitCode::SUCCESS
        }
        Err(message) => {
            println!("VERDICT lcdif_probe: FAIL {message}");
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

    #[test]
    fn parses_card_and_mode() {
        let o = args("--driver imx-drm pitch --pad-pixels 128").unwrap();
        assert_eq!(o.select, Select::Driver("imx-drm".into()));
        assert_eq!((o.mode, o.pad_pixels, o.seconds), (Mode::Pitch, 128, 5));
        let o = args("alpha --by-path platform-display-subsystem-card --seconds 9").unwrap();
        assert_eq!(
            o.select,
            Select::ByPath("platform-display-subsystem-card".into())
        );
        assert_eq!((o.mode, o.seconds), (Mode::Alpha, 9));
    }

    #[test]
    fn rejects_bad_arguments() {
        assert!(args("pitch").is_err(), "no card");
        assert!(args("--driver imx-drm").is_err(), "no mode");
        assert!(args("--driver a --by-path b pitch").is_err(), "two cards");
        assert!(args("--by-path ../card1 pitch").is_err(), "slash");
        assert!(args("--driver a pitch alpha").is_err(), "two modes");
        assert!(args("--driver a pitch --pad-pixels 0").is_err());
        assert!(args("--driver a card1").is_err());
        assert_eq!(args("--help"), Err(String::new()));
    }

    #[test]
    fn errno_names() {
        assert_eq!(check_text(Ok(())), "ok");
        assert_eq!(check_text(Err(22)), "EINVAL");
        assert_eq!(check_text(Err(34)), "ERANGE");
        assert_eq!(check_text(Err(999)), "errno999");
    }

    #[test]
    fn alpha_quadrants_share_rgb() {
        let (w, h) = (4u32, 4u32);
        let mut argb = vec![0u8; (w * h * 4) as usize];
        fill_alpha_quadrants(&mut argb, (w * 4) as usize, (w, h), false);
        let mut abgr = vec![0u8; (w * h * 4) as usize];
        fill_alpha_quadrants(&mut abgr, (w * 4) as usize, (w, h), true);
        let at = |bytes: &[u8], x: u32, y: u32| {
            let o = ((y * w + x) * 4) as usize;
            [bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]
        };
        for (x, y, a) in [(0, 0, 0x00), (3, 0, 0x40), (0, 3, 0xc0), (3, 3, 0xff)] {
            assert_eq!(at(&argb, x, y), [0x00, 0x80, 0xff, a]);
            assert_eq!(at(&abgr, x, y), [0xff, 0x80, 0x00, a]);
        }
    }

    #[test]
    fn formats_have_the_expected_depth() {
        let names: Vec<_> = FORMATS.iter().map(|f| f.name).collect();
        assert_eq!(
            names,
            ["RG16", "XB24", "AB24", "AR15", "XR15", "XR24", "AR24"]
        );
        assert_eq!(FORMATS[0].bpp, 16);
        assert_eq!(FORMATS[2].fourcc, DrmFourcc::Abgr8888);
        assert_eq!(FORMATS[6].fourcc, DrmFourcc::Argb8888);
    }
}
