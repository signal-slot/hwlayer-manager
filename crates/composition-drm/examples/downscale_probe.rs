//! Downscale probe: how far does the kernel's atomic `TEST_ONLY` check let a
//! plane shrink its source, plane by plane? `scale_probe` only tries 0.5, 0.75
//! and 0.9; this one climbs a ladder of source-to-destination ratios.
//!
//! ```text
//! cargo run -p composition-drm --example downscale_probe -- [/dev/dri/cardN] [options]
//!
//!   --device PATH      DRM device (default /dev/dri/card0); a bare argument works too
//!   --plane ID         test only this plane (default: every plane that can
//!                      drive the chosen CRTC, cursor planes excluded)
//!   --src WxH          source buffer size, fixed for every test (default: the mode size)
//!   --max-ratio N      largest ratio (source / destination) to try (default 64);
//!                      the ratio that shrinks the destination to one pixel is
//!                      always the upper bound
//!   --resolution N     stop the binary search when the accepted and the
//!                      rejected ratio are N steps of 1/65536 apart (default 256)
//!   --connector ID     connector to use (default: the first connected one)
//! ```
//!
//! Like `scale_probe`, it only ever checks requests with
//! `DRM_MODE_ATOMIC_TEST_ONLY | ALLOW_MODESET` and never makes a real commit:
//! it becomes DRM master, takes the connector's preferred mode and a CRTC, and
//! allocates dumb buffers, which it releases on exit. An overlay is tested with
//! a full-screen primary below it, a primary alone, every other plane off.
//!
//! The source is the whole buffer (`--src`) at 0,0; the destination is the
//! source divided by the ratio `r`, at 0,0, rounded to whole pixels and at
//! least one pixel. Ratios 1, 1.25, 1.5, 2, 3, 4, 6, 8, 12, 16, 32, then
//! doubling up to `--max-ratio` are tried per axis (`h`, `v`) and for `both`,
//! in ascending order, stopping at the first rejection; then a binary search
//! runs down to `--resolution`. Because the destination is whole pixels the
//! ratio printed is the one actually requested (source / destination).
//!
//! ```text
//! SHRINK plane=107 axis=both src=1920x1080 dst=240x135 ratio=8.0000 test_only=accepted errno=0
//! RESULT plane=107 kind=Overlay format=XR24 max_ratio_h=64.0000+ max_ratio_v=… max_ratio_both=…
//! VERDICT downscale_probe: OK|FAIL …
//! ```
//!
//! A maximum is `none` if ratio 1 itself is rejected and ends in `+` if the
//! ladder ended without a rejection. Exit status 0 if every tested plane was
//! probed, 1 if some plane could not be probed, 2 for a usage error or a
//! device that cannot be used.

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::io;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use composition_drm::Card;
use drm::buffer::{DrmFourcc, DrmModifier, PlanarBuffer};
use drm::control::atomic::AtomicModeReq;
use drm::control::dumbbuffer::DumbBuffer;
use drm::control::{
    connector, crtc, framebuffer, plane, property, AtomicCommitFlags, Device as ControlDevice,
    FbCmd2Flags, ModeTypeFlags, PlaneType, ResourceHandle,
};
use drm::{ClientCapability, Device as BasicDevice};

const USAGE: &str = "usage: downscale_probe [/dev/dri/cardN] [--device PATH] [--plane ID] \
[--src WxH] [--resolution N] [--max-ratio N] [--connector ID]";

/// Ratio ladder (source / destination), tried in ascending order.
const RATIOS: [f64; 11] = [1.0, 1.25, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 32.0];
/// 32-bit formats a dumb buffer can hold, in order of preference.
const FORMATS: [DrmFourcc; 4] = [
    DrmFourcc::Xrgb8888,
    DrmFourcc::Argb8888,
    DrmFourcc::Xbgr8888,
    DrmFourcc::Abgr8888,
];

struct Options {
    device: String,
    plane: Option<u32>,
    src: Option<(u32, u32)>,
    resolution: u32,
    max_ratio: u32,
    connector: Option<u32>,
}

fn parse_args() -> Result<Options, String> {
    let mut options = Options {
        device: "/dev/dri/card0".into(),
        plane: None,
        src: None,
        resolution: 256,
        max_ratio: 64,
        connector: None,
    };
    let mut args = std::env::args().skip(1);
    let number = |text: &str| -> Result<u32, String> {
        text.parse().map_err(|_| format!("bad number {text}"))
    };
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or(format!("{name} needs a value"));
        match arg.as_str() {
            "--device" => options.device = value("--device")?,
            "--plane" => options.plane = Some(number(&value("--plane")?)?),
            "--connector" => options.connector = Some(number(&value("--connector")?)?),
            "--resolution" => {
                options.resolution = number(&value("--resolution")?)?;
                if options.resolution == 0 {
                    return Err("--resolution must be at least 1".into());
                }
            }
            "--max-ratio" => {
                options.max_ratio = number(&value("--max-ratio")?)?;
                if options.max_ratio == 0 {
                    return Err("--max-ratio must be at least 1".into());
                }
            }
            "--src" => {
                let text = value("--src")?;
                let (w, h) = text.split_once('x').ok_or("--src takes WxH")?;
                let (w, h) = (number(w)?, number(h)?);
                if w == 0 || h == 0 {
                    return Err("--src must not be empty".into());
                }
                options.src = Some((w, h));
            }
            "-h" | "--help" => return Err(String::new()),
            other if other.starts_with('-') => return Err(format!("unknown option {other}")),
            other => options.device = other.to_string(),
        }
    }
    Ok(options)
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

fn fourcc_text(format: DrmFourcc) -> String {
    (format as u32)
        .to_le_bytes()
        .iter()
        .map(|b| {
            if b.is_ascii_graphic() {
                *b as char
            } else {
                '?'
            }
        })
        .collect()
}

fn named_properties<H: ResourceHandle>(
    card: &Card,
    handle: H,
) -> io::Result<HashMap<String, (property::Handle, u64)>> {
    let set = card.get_properties(handle)?;
    let mut named = HashMap::new();
    for (prop, value) in set.iter() {
        let info = card.get_property(*prop)?;
        named.insert(info.name().to_string_lossy().into_owned(), (*prop, *value));
    }
    Ok(named)
}

/// The property handle of a plane, or an error naming what is missing.
fn prop(
    props: &HashMap<String, (property::Handle, u64)>,
    name: &str,
) -> io::Result<property::Handle> {
    props
        .get(name)
        .map(|(handle, _)| *handle)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("no property {name}")))
}

struct PlaneInfo {
    handle: plane::Handle,
    kind: PlaneType,
    formats: Vec<u32>,
    possible: bool,
    fb_id: property::Handle,
    crtc_id: property::Handle,
    src: [property::Handle; 4],
    dst: [property::Handle; 4],
}

/// A dumb buffer and the framebuffer made from it.
struct Fb {
    dumb: DumbBuffer,
    fb: framebuffer::Handle,
}

struct Layout {
    size: (u32, u32),
    format: DrmFourcc,
    pitch: u32,
    handle: drm::buffer::Handle,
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
        [self.pitch, 0, 0, 0]
    }
    fn handles(&self) -> [Option<drm::buffer::Handle>; 4] {
        [Some(self.handle), None, None, None]
    }
    fn offsets(&self) -> [u32; 4] {
        [0; 4]
    }
}

fn make_fb(card: &Card, size: (u32, u32), format: DrmFourcc) -> io::Result<Fb> {
    let dumb = card.create_dumb_buffer(size, format, 32)?;
    let layout = Layout {
        size,
        format,
        pitch: drm::buffer::Buffer::pitch(&dumb),
        handle: drm::buffer::Buffer::handle(&dumb),
    };
    match card.add_planar_framebuffer(&layout, FbCmd2Flags::empty()) {
        Ok(fb) => Ok(Fb { dumb, fb }),
        Err(error) => {
            let _ = card.destroy_dumb_buffer(dumb);
            Err(error)
        }
    }
}

/// One TEST_ONLY check's outcome: `Ok` if accepted, the errno otherwise.
type Check = Result<(), i32>;

/// What the probe tests against.
struct Probe<'a> {
    card: &'a Card,
    crtc: crtc::Handle,
    connector: connector::Handle,
    connector_crtc_id: property::Handle,
    crtc_mode_id: property::Handle,
    crtc_active: property::Handle,
    mode_blob: u64,
    output: (u32, u32),
    /// Source buffer size, in pixels.
    src: (u32, u32),
    planes: &'a [PlaneInfo],
}

/// A buffer of the format and size a plane under test needs.
struct Under<'a> {
    plane: &'a PlaneInfo,
    fb: framebuffer::Handle,
    /// Primary plane and its full-screen buffer, when it is not the plane
    /// under test.
    background: Option<(&'a PlaneInfo, framebuffer::Handle)>,
}

impl Probe<'_> {
    /// Runs one TEST_ONLY check with the destination size `dst` (pixels).
    fn check(&self, under: &Under<'_>, dst: (u32, u32)) -> Check {
        let mut req = AtomicModeReq::new();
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
        req.add_property(self.crtc, self.crtc_active, property::Value::Boolean(true));
        // Everything else on the CRTC's side is switched off in the request.
        for other in self.planes {
            let used = other.handle == under.plane.handle
                || under
                    .background
                    .is_some_and(|(p, _)| p.handle == other.handle);
            if !used {
                req.add_property(
                    other.handle,
                    other.fb_id,
                    property::Value::Framebuffer(None),
                );
                req.add_property(other.handle, other.crtc_id, property::Value::CRTC(None));
            }
        }
        if let Some((primary, fb)) = under.background {
            self.place(
                &mut req,
                primary,
                fb,
                (
                    (
                        u64::from(self.output.0) << 16,
                        u64::from(self.output.1) << 16,
                    ),
                    self.output,
                ),
            );
        }
        let src = (u64::from(self.src.0) << 16, u64::from(self.src.1) << 16);
        self.place(&mut req, under.plane, under.fb, (src, dst));
        match self.card.atomic_commit(
            AtomicCommitFlags::TEST_ONLY | AtomicCommitFlags::ALLOW_MODESET,
            req,
        ) {
            Ok(()) => Ok(()),
            Err(error) => Err(error.raw_os_error().unwrap_or(-1)),
        }
    }

    fn place(
        &self,
        req: &mut AtomicModeReq,
        plane: &PlaneInfo,
        fb: framebuffer::Handle,
        (src, dst): ((u64, u64), (u32, u32)),
    ) {
        let h = plane.handle;
        req.add_property(h, plane.fb_id, property::Value::Framebuffer(Some(fb)));
        req.add_property(h, plane.crtc_id, property::Value::CRTC(Some(self.crtc)));
        let source = [0, 0, src.0, src.1];
        for (p, v) in plane.src.iter().zip(source) {
            req.add_property(h, *p, property::Value::UnsignedRange(v));
        }
        req.add_property(h, plane.dst[0], property::Value::SignedRange(0));
        req.add_property(h, plane.dst[1], property::Value::SignedRange(0));
        req.add_property(
            h,
            plane.dst[2],
            property::Value::UnsignedRange(u64::from(dst.0)),
        );
        req.add_property(
            h,
            plane.dst[3],
            property::Value::UnsignedRange(u64::from(dst.1)),
        );
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Axis {
    H,
    V,
    Both,
}

impl Axis {
    fn name(self) -> &'static str {
        match self {
            Axis::H => "h",
            Axis::V => "v",
            Axis::Both => "both",
        }
    }
}

/// A ratio in 16.16 fixed point.
fn fixed(ratio: f64) -> u64 {
    (ratio * 65536.0).round() as u64
}

fn ratio_text(ratio: f64) -> String {
    format!("{ratio:.4}")
}

/// The destination size for `ratio16` on `axis`: the source divided by the
/// ratio on the shrunk axes, rounded to a whole pixel and at least one.
fn destination(src: (u32, u32), axis: Axis, ratio16: u64) -> (u32, u32) {
    let shrunk = |n: u32, on: bool| -> u32 {
        if on {
            let v = ((u64::from(n) << 32) + ratio16 / 2) / ratio16;
            (((v + (1 << 15)) >> 16).max(1)) as u32
        } else {
            n
        }
    };
    (
        shrunk(src.0, axis != Axis::V),
        shrunk(src.1, axis != Axis::H),
    )
}

/// The ratio a whole-pixel destination really gives, source / destination.
fn actual_ratio(src: (u32, u32), dst: (u32, u32), axis: Axis) -> f64 {
    let h = f64::from(src.0) / f64::from(dst.0);
    let v = f64::from(src.1) / f64::from(dst.1);
    match axis {
        Axis::H => h,
        Axis::V => v,
        Axis::Both => h.max(v),
    }
}

/// The largest ratio that keeps the destination at least one pixel on `axis`.
fn max_ratio_for(src: (u32, u32), axis: Axis) -> u32 {
    match axis {
        Axis::H => src.0,
        Axis::V => src.1,
        Axis::Both => src.0.min(src.1),
    }
}

/// Runs one test at `ratio16` on `axis`, printing its `SHRINK` line. Returns
/// `None` if the ratio is above the one that would make the destination
/// smaller than a pixel (nothing was tested).
fn test(probe: &Probe<'_>, under: &Under<'_>, axis: Axis, ratio16: u64) -> Option<Check> {
    if ratio16 > fixed(f64::from(max_ratio_for(probe.src, axis))) {
        return None;
    }
    let dst = destination(probe.src, axis, ratio16);
    let outcome = probe.check(under, dst);
    let (status, errno) = match outcome {
        Ok(()) => ("accepted", 0),
        Err(errno) => ("rejected", errno),
    };
    println!(
        "SHRINK plane={} axis={} src={}x{} dst={}x{} ratio={} test_only={status} errno={errno}",
        u32::from(under.plane.handle),
        axis.name(),
        probe.src.0,
        probe.src.1,
        dst.0,
        dst.1,
        ratio_text(actual_ratio(probe.src, dst, axis)),
    );
    Some(outcome)
}

/// Ratios to try on `axis`, ascending: the base ladder, doublings above it
/// and the one-pixel-destination ratio, all up to `max_ratio`.
fn ladder(src: (u32, u32), axis: Axis, max_ratio: u32) -> Vec<f64> {
    let cap = f64::from(max_ratio.min(max_ratio_for(src, axis)));
    let mut ratios: Vec<f64> = RATIOS.into_iter().filter(|f| *f <= cap).collect();
    let mut next = 64.0;
    while next <= cap {
        ratios.push(next);
        next *= 2.0;
    }
    if ratios.last().is_none_or(|last| *last < cap) {
        ratios.push(cap);
    }
    ratios
}

/// The largest accepted ratio on `axis`, as text, and whether ratio 1
/// itself was accepted.
fn shrink(
    probe: &Probe<'_>,
    under: &Under<'_>,
    axis: Axis,
    resolution: u32,
    max_ratio: u32,
) -> (String, bool) {
    let mut accepted: Option<u64> = None;
    let mut rejected: Option<u64> = None;
    for ratio in ladder(probe.src, axis, max_ratio) {
        let ratio16 = fixed(ratio);
        match test(probe, under, axis, ratio16) {
            Some(Ok(())) => accepted = Some(ratio16),
            Some(Err(_)) => {
                rejected = Some(ratio16);
                break;
            }
            None => break,
        }
    }
    let Some(mut low) = accepted else {
        return ("none".into(), false);
    };
    let text = |r16: u64| ratio_text(r16 as f64 / 65536.0);
    let Some(mut high) = rejected else {
        println!(
            "NOTE plane={} axis={} no rejection up to {}",
            u32::from(under.plane.handle),
            axis.name(),
            text(low),
        );
        return (format!("{}+", text(low)), true);
    };
    while high - low > u64::from(resolution) {
        let mid = (low + high) / 2;
        match test(probe, under, axis, mid) {
            Some(Ok(())) => low = mid,
            _ => high = mid,
        }
    }
    (text(low), true)
}

/// Prefixes an I/O error with what was being done.
fn fail(what: &str) -> impl Fn(io::Error) -> String + '_ {
    move |e| format!("{what}: {e}")
}

fn pick_format(plane: &PlaneInfo) -> Option<DrmFourcc> {
    FORMATS
        .into_iter()
        .find(|f| plane.formats.contains(&(*f as u32)))
}

fn run(options: &Options) -> Result<bool, String> {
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
             holds it; stop it for the run. This probe never stops other processes"
        )
    })?;

    // Connector, preferred mode, CRTC.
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
    let mode = info
        .modes()
        .iter()
        .find(|m| m.mode_type().contains(ModeTypeFlags::PREFERRED))
        .or_else(|| info.modes().first())
        .copied()
        .ok_or("no mode")?;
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
    let (mw, mh) = mode.size();
    let output = (u32::from(mw), u32::from(mh));
    println!(
        "MODE {}x{}@{}Hz connector {} crtc {}",
        output.0,
        output.1,
        mode.vrefresh(),
        u32::from(connector),
        u32::from(crtc)
    );
    let src = options.src.unwrap_or(output);

    let connector_props = named_properties(&card, connector).map_err(fail("connector props"))?;
    let crtc_props = named_properties(&card, crtc).map_err(fail("crtc props"))?;
    let mode_blob = match card
        .create_property_blob(&mode)
        .map_err(fail("mode blob"))?
    {
        property::Value::Blob(id) => id,
        _ => return Err("mode blob".into()),
    };

    // Planes.
    let mut planes = Vec::new();
    for handle in card.plane_handles().map_err(fail("planes"))? {
        let pinfo = card.get_plane(handle).map_err(fail("plane"))?;
        let props = named_properties(&card, handle).map_err(fail("plane props"))?;
        let kind = match props.get("type").map(|(_, v)| *v as u32) {
            Some(v) if v == PlaneType::Primary as u32 => PlaneType::Primary,
            Some(v) if v == PlaneType::Cursor as u32 => PlaneType::Cursor,
            _ => PlaneType::Overlay,
        };
        let names = |p: [&str; 4]| -> io::Result<[property::Handle; 4]> {
            Ok([
                prop(&props, p[0])?,
                prop(&props, p[1])?,
                prop(&props, p[2])?,
                prop(&props, p[3])?,
            ])
        };
        planes.push(PlaneInfo {
            handle,
            kind,
            formats: pinfo.formats().to_vec(),
            possible: resources
                .filter_crtcs(pinfo.possible_crtcs())
                .contains(&crtc),
            fb_id: prop(&props, "FB_ID").map_err(fail("plane"))?,
            crtc_id: prop(&props, "CRTC_ID").map_err(fail("plane"))?,
            src: names(["SRC_X", "SRC_Y", "SRC_W", "SRC_H"]).map_err(fail("plane"))?,
            dst: names(["CRTC_X", "CRTC_Y", "CRTC_W", "CRTC_H"]).map_err(fail("plane"))?,
        });
    }
    for p in &planes {
        println!(
            "PLANE id {} {:?} possible_on_crtc {} formats {}",
            u32::from(p.handle),
            p.kind,
            p.possible,
            p.formats
                .iter()
                .map(|f| match DrmFourcc::try_from(*f) {
                    Ok(f) => fourcc_text(f),
                    Err(_) => format!("{f:#x}"),
                })
                .collect::<Vec<_>>()
                .join(",")
        );
    }

    let probe = Probe {
        card: &card,
        crtc,
        connector,
        connector_crtc_id: prop(&connector_props, "CRTC_ID").map_err(fail("connector"))?,
        crtc_mode_id: prop(&crtc_props, "MODE_ID").map_err(fail("crtc"))?,
        crtc_active: prop(&crtc_props, "ACTIVE").map_err(fail("crtc"))?,
        mode_blob,
        output,
        src,
        planes: &planes,
    };

    let result = probe_planes(&probe, options, &planes, output);
    // Nothing was committed, so only the mode blob is left to drop.
    let _ = card.destroy_property_blob(mode_blob);
    result
}

fn probe_planes(
    probe: &Probe<'_>,
    options: &Options,
    planes: &[PlaneInfo],
    output: (u32, u32),
) -> Result<bool, String> {
    let card = probe.card;
    let src = probe.src;
    if let Some(id) = options.plane {
        if !planes.iter().any(|p| u32::from(p.handle) == id) {
            return Err(format!("no plane {id}"));
        }
    }
    let primary = planes
        .iter()
        .find(|p| p.kind == PlaneType::Primary && p.possible);
    let mut buffers: Vec<Fb> = Vec::new();
    let mut all_ok = true;
    let mut tested = 0;
    let outcome = (|| -> Result<(), String> {
        // The opaque full-screen background, on the primary plane.
        let background = match primary {
            Some(primary) => {
                let format =
                    pick_format(primary).ok_or("primary plane lists no 32-bit RGB format")?;
                let fb = make_fb(card, output, format)
                    .map_err(|e| format!("background buffer {}: {e}", fourcc_text(format)))?;
                let handle = fb.fb;
                buffers.push(fb);
                Some((primary, handle))
            }
            None => None,
        };
        for plane in planes {
            if plane.kind == PlaneType::Cursor
                || !plane.possible
                || options
                    .plane
                    .is_some_and(|id| id != u32::from(plane.handle))
            {
                continue;
            }
            let Some(format) = pick_format(plane) else {
                println!(
                    "SKIP plane={} no 32-bit RGB format",
                    u32::from(plane.handle)
                );
                continue;
            };
            let fb = make_fb(card, src, format)
                .map_err(|e| format!("buffer {}x{} {}: {e}", src.0, src.1, fourcc_text(format)))?;
            let fb_handle = fb.fb;
            buffers.push(fb);
            let under = Under {
                plane,
                fb: fb_handle,
                // An overlay needs a visible primary below it; the primary
                // plane is tested alone.
                background: if plane.kind == PlaneType::Primary {
                    None
                } else {
                    background
                },
            };
            tested += 1;
            let (max_h, ok_h) = shrink(
                probe,
                &under,
                Axis::H,
                options.resolution,
                options.max_ratio,
            );
            let (max_v, ok_v) = shrink(
                probe,
                &under,
                Axis::V,
                options.resolution,
                options.max_ratio,
            );
            let (max_both, ok_both) = shrink(
                probe,
                &under,
                Axis::Both,
                options.resolution,
                options.max_ratio,
            );
            all_ok &= ok_h && ok_v && ok_both;
            println!(
                "RESULT plane={} kind={:?} format={} max_ratio_h={max_h} max_ratio_v={max_v} \
                 max_ratio_both={max_both}",
                u32::from(plane.handle),
                plane.kind,
                fourcc_text(format),
            );
        }
        Ok(())
    })();
    for fb in buffers {
        let _ = card.destroy_framebuffer(fb.fb);
        let _ = card.destroy_dumb_buffer(fb.dumb);
    }
    outcome?;
    if tested == 0 {
        return Err("no plane to test".into());
    }
    println!(
        "VERDICT downscale_probe: {} {tested} plane(s) probed at src {}x{}, resolution {}/65536",
        if all_ok {
            "OK"
        } else {
            "FAIL some plane rejects ratio 1 or the baseline:"
        },
        src.0,
        src.1,
        options.resolution
    );
    Ok(all_ok)
}

fn main() -> ExitCode {
    let options = match parse_args() {
        Ok(options) => options,
        Err(message) => {
            if !message.is_empty() {
                eprintln!("{message}");
            }
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(&options) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(message) => {
            println!("VERDICT downscale_probe: FAIL {message}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destination_rounds_to_whole_pixels() {
        let src = (1920, 1080);
        assert_eq!(destination(src, Axis::Both, fixed(2.0)), (960, 540));
        assert_eq!(destination(src, Axis::H, fixed(8.0)), (240, 1080));
        assert_eq!(destination(src, Axis::V, fixed(8.0)), (1920, 135));
        // 1080 / 32 = 33.75 rounds to 34.
        assert_eq!(destination(src, Axis::V, fixed(32.0)), (1920, 34));
    }

    #[test]
    fn destination_is_never_empty() {
        assert_eq!(destination((100, 50), Axis::Both, fixed(100.0)), (1, 1));
    }

    #[test]
    fn ratio_is_what_was_requested() {
        let dst = destination((1920, 1080), Axis::Both, fixed(32.0));
        assert_eq!(dst, (60, 34));
        let r = actual_ratio((1920, 1080), dst, Axis::Both);
        // Both axes: the larger of 1920/60 = 32 and 1080/34 = 31.76.
        assert!((r - 32.0).abs() < 1e-9);
    }

    #[test]
    fn ladder_ends_at_the_one_pixel_ratio() {
        let l = ladder((1920, 1080), Axis::Both, 100_000);
        assert_eq!(l.first(), Some(&1.0));
        assert_eq!(l.last(), Some(&1080.0));
        let l = ladder((1920, 1080), Axis::H, 64);
        assert_eq!(l.last(), Some(&64.0));
        assert!(l.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(ladder((1920, 1080), Axis::H, 1), vec![1.0]);
    }
}
