//! LTDC CRC probe: blend, scaling and load measurements read through the
//! CRTC output CRC in debugfs, plus the LTDC underrun counters.
//!
//! This is the reviewed replacement of the throwaway `crcprobe` program of
//! the 2026-11-27 STM32MP257 LTDC session
//! (`docs/stm32mp257-ltdc-session-2026-11-28.md`), with the same command
//! line:
//!
//! ```text
//! cargo run -p composition-drm --example ltdc_crcprobe -- \
//!     <card> <crtc> <connector> <primary plane> <overlay plane> [<plane 3>] [MODE] [options]
//!
//! MODE:
//!   alpha              (default) the reference table, then the alpha tests
//!   scale              the scaled checkerboard cases
//!   load K FRAMES F    three planes, K buffers each, FRAMES commits, the
//!                      overlay buffer 1/F of the mode size (needs <plane 3>)
//!
//!   --case NAME        run only this alpha test or scale case; repeatable
//!   --crc-control SRC  write SRC (e.g. `auto`) to debugfs `crc/control`
//!                      before anything else; without it the file is never
//!                      written
//!   --debugfs DIR      DRM debugfs directory (default /sys/kernel/debug/dri/N
//!                      for /dev/dri/cardN)
//!   --modeset          every alpha and scale commit carries ALLOW_MODESET
//!                      and the connector and CRTC properties, as the
//!                      2026-11-27 scale commits did
//!   --hold-ms N        time between the two CRC reads of a scale case
//!                      (default 500)
//! ```
//!
//! # Timing a run
//!
//! The board clock of the STM32MP257F-DK is not NTP-synchronised, so the
//! `DATE` line this program prints is the board's clock and is not a
//! record. The session records the **host's** `date -u` right before and
//! right after each case, and runs one case per invocation (`--case`) when a
//! per-case time is needed. Every result line also carries `t_ms`, the
//! milliseconds since the program started, to place it between those two
//! host times.
//!
//! # What it does
//!
//! It opens the device, becomes DRM master (or stops with status 2; it never
//! stops other processes, so stop the compositor for the run), checks that
//! the given CRTC, connector and planes exist and that the planes can drive
//! the CRTC, and takes the CRTC's running mode (or the connector's preferred
//! mode for a CRTC that is off). Every picture is one blocking atomic
//! commit. A CRC read opens `<debugfs>/crtc-<index>/crc/data` (opening it
//! starts the CRC, closing it stops it), skips three entries, keeps two and
//! closes it again; each entry waits at most 2 s. The counters are the
//! `transfer_error`, `fifo_underrun_error`, `fifo_underrun_warning` and
//! `fifo_underrun_rotation` values of the first CRTC section of
//! `<debugfs>/state`, read only. At the end the plane properties the program
//! set are put back to the values it read at start (`RESTORE`). It writes
//! nothing to debugfs except `crc/control` under `--crc-control`, and does
//! not touch DRM, udev or seat configuration.
//!
//! ## alpha
//!
//! The primary plane shows XR24 `#202020` full screen; the overlay a
//! 384x270 buffer at 960,540; plane 3, if given, is switched off. First the
//! 256 references `(v, 0, 0)`, XR24, opaque, plane alpha 0xffff, each read
//! twice (`TABLE`). Then each test, an AR24 buffer holding one value with
//! the given plane alpha. The CRC is looked up in the table, which gives
//! R⊕G⊕B of the picture; the tests store one channel over the grey, so that
//! is the blended channel. `straight` and `premultiplied` are the values the
//! two blend modes predict with truncated 8-bit products.
//!
//! ## scale
//!
//! Primary as above. The overlay shows a single-pixel red checkerboard of
//! the case's source size scaled to 960x540 at 240,135, read twice
//! `--hold-ms` apart, then five unscaled 960x540 references computed on the
//! CPU and shown on the same plane: `nearest` (`⌊x·sw/dw⌋`),
//! `nearest-swapped` (the h and v factors exchanged), `nearest-centre`,
//! `bilinear-centre` and `bilinear-corner`. `match` names the references
//! with the scaled picture's CRC. The counter deltas span the scaled
//! picture's time on screen.
//!
//! ## load
//!
//! Primary XR24 full screen at zpos 0, overlay XR24 at 1/F of the mode
//! scaled to full screen at zpos 1, plane 3 AR24 full screen at zpos 2
//! storing pixel alpha 0x40 (plane alpha 0xffff). `zpos` is set only where
//! it is mutable. K buffers per plane rotate, one blocking commit per frame
//! (`ALLOW_MODESET` only on the first, for a CRTC that is off). A frame is
//! late when the interval between two commit returns exceeds 1.5 periods of
//! the mode timings.
//!
//! # Output
//!
//! ```text
//! DATE / KERNEL / DEVICE / DRIVER / MODE lines (DATE is the board clock)
//! TABLE refs=256 distinct_crcs=256 collisions=0 unstable=0 t_ms=49012
//! TEST red80-a80-plane-ffff stored=#800000a80 plane-alpha=0xffff commit=ok crc=0x000003b2 0x000003b2 r^g^b=0x4f straight=0x4f premultiplied=0x8f t_ms=49210
//! SCALE case=h4-v4 src=240x135 dst=960x540 commit=ok commit_ms=801 crc=0x… again=0x… nearest=0x… nearest-swapped=0x… nearest-centre=0x… bilinear-centre=0x… bilinear-corner=0x… match=none fifo_underrun_warning_delta=279 … t_ms=…
//! COUNTERS when=first transfer_error=0 fifo_underrun_error=0 fifo_underrun_warning=0 …
//! COUNTERS when=last …
//! LOADRESULT frames=600 failed=0 interval_mean_ms=16.667 interval_max_ms=19.268 late=0 t_ms=…
//! RESTORE ok
//! VERDICT ltdc_crcprobe: DONE
//! ```
//!
//! `r^g^b` is `none` when the CRC is not in the table or shared by several
//! entries. A refused commit prints its errno (`commit=EINVAL`) and the case
//! goes on to the next. The exit status is 0 after `VERDICT … DONE`, and 2
//! for a usage error, a device or debugfs file that cannot be used, a
//! missing DRM master, or a CRC that does not come (`VERDICT ltdc_crcprobe:
//! FAIL …`). A CRC is a measurement of the output, not a picture.

#![forbid(unsafe_code)]

#[path = "ltdc_crcprobe/logic.rs"]
mod logic;

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use composition_drm::Card;
use drm::buffer::{Buffer, DrmFourcc, DrmModifier, PlanarBuffer};
use drm::control::atomic::AtomicModeReq;
use drm::control::dumbbuffer::DumbBuffer;
use drm::control::{
    connector, crtc, framebuffer, plane, property, AtomicCommitFlags, Device as ControlDevice,
    FbCmd2Flags, ModeTypeFlags, PlaneType, ResourceHandle,
};
use drm::{ClientCapability, Device as BasicDevice};

use logic::{Mode, Options, Reference};

/// How long one CRC entry may take to arrive.
const CRC_TIMEOUT: Duration = Duration::from_secs(2);
/// Entries skipped after opening `crc/data`, and entries kept.
const CRC_SKIP: usize = 3;
const CRC_TAKE: usize = 2;

fn errno_name(errno: i32) -> String {
    let name = match errno {
        1 => "EPERM",
        2 => "ENOENT",
        5 => "EIO",
        11 => "EAGAIN",
        12 => "ENOMEM",
        13 => "EACCES",
        16 => "EBUSY",
        19 => "ENODEV",
        22 => "EINVAL",
        28 => "ENOSPC",
        34 => "ERANGE",
        95 => "EOPNOTSUPP",
        _ => return format!("errno{errno}"),
    };
    name.into()
}

fn errno_of(error: &io::Error) -> i32 {
    error.raw_os_error().unwrap_or(-1)
}

fn fail(what: &str) -> impl Fn(io::Error) -> String + '_ {
    move |e| format!("{what}: {e}")
}

/// One commit's outcome: `Ok` if accepted, the errno otherwise.
type Check = Result<(), i32>;

fn check_text(check: Check) -> String {
    match check {
        Ok(()) => "ok".into(),
        Err(errno) => errno_name(errno),
    }
}

/// Current UTC time of the board's clock as ISO 8601, without a date crate.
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

/// A property of an object: handle, value at the time of the read and
/// whether userspace may set it.
#[derive(Clone, Copy)]
struct Prop {
    handle: property::Handle,
    value: u64,
    mutable: bool,
}

type Props = HashMap<String, Prop>;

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

/// A plane the program uses.
struct PlaneInfo {
    handle: plane::Handle,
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

/// A 32 bpp framebuffer of `format` and `size`, filled by `fill(bytes,
/// pitch)`.
fn make_fb(
    card: &Card,
    format: DrmFourcc,
    size: (u32, u32),
    fill: impl FnOnce(&mut [u8], usize),
) -> Result<Fb, String> {
    let mut dumb = card
        .create_dumb_buffer(size, DrmFourcc::Xrgb8888, 32)
        .map_err(|e| {
            format!(
                "dumb buffer {}x{}: {}",
                size.0,
                size.1,
                errno_name(errno_of(&e))
            )
        })?;
    let layout = Layout {
        size,
        format,
        pitch: dumb.pitch(),
        handle: dumb.handle(),
    };
    let mapped = card
        .map_dumb_buffer(&mut dumb)
        .map(|mut mapping| fill(mapping.as_mut(), layout.pitch as usize));
    if let Err(error) = mapped {
        let _ = card.destroy_dumb_buffer(dumb);
        return Err(format!("map: {error}"));
    }
    match card.add_planar_framebuffer(&layout, FbCmd2Flags::empty()) {
        Ok(fb) => Ok(Fb { dumb, fb }),
        Err(error) => {
            let _ = card.destroy_dumb_buffer(dumb);
            Err(format!("ADDFB2: {}", errno_name(errno_of(&error))))
        }
    }
}

fn solid_fb(card: &Card, format: DrmFourcc, size: (u32, u32), rgba: [u8; 4]) -> Result<Fb, String> {
    make_fb(card, format, size, |bytes, pitch| {
        logic::fill_solid(bytes, pitch, size.0, size.1, rgba)
    })
}

fn red_fb(card: &Card, size: (u32, u32), red: &[u8]) -> Result<Fb, String> {
    make_fb(card, DrmFourcc::Xrgb8888, size, |bytes, pitch| {
        logic::fill_red(bytes, pitch, size.0, red)
    })
}

fn release(card: &Card, fb: Fb) {
    let _ = card.destroy_framebuffer(fb.fb);
    let _ = card.destroy_dumb_buffer(fb.dumb);
}

const PLACEMENT: [&str; 10] = [
    "FB_ID", "CRTC_ID", "SRC_X", "SRC_Y", "SRC_W", "SRC_H", "CRTC_X", "CRTC_Y", "CRTC_W", "CRTC_H",
];

/// One plane of a request.
struct Show<'a> {
    plane: &'a PlaneInfo,
    fb: framebuffer::Handle,
    src: (u32, u32),
    dst: (i32, i32, u32, u32),
    zpos: Option<u64>,
    alpha: Option<u16>,
}

struct Ctx {
    card: Card,
    crtc: crtc::Handle,
    connector: connector::Handle,
    connector_crtc_id: property::Handle,
    crtc_mode_id: property::Handle,
    crtc_active: property::Handle,
    was_active: bool,
    mode_blob: u64,
    output: (u32, u32),
    period_us: u64,
    /// Primary, overlay, then plane 3 if given.
    planes: Vec<PlaneInfo>,
    crc_dir: PathBuf,
    state_path: PathBuf,
    start: Instant,
}

impl Ctx {
    fn t_ms(&self) -> u128 {
        self.start.elapsed().as_millis()
    }

    fn full_screen(&self) -> (i32, i32, u32, u32) {
        (0, 0, self.output.0, self.output.1)
    }

    /// The request that shows `shows` and switches `off` off.
    fn request(
        &self,
        shows: &[Show],
        off: &[&PlaneInfo],
        modeset: bool,
    ) -> Result<AtomicModeReq, String> {
        let mut req = AtomicModeReq::new();
        if modeset {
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
        }
        for show in shows {
            let props = &show.plane.props;
            let p = |name: &str| prop(props, name).map(|p| p.handle);
            let h = show.plane.handle;
            req.add_property(h, p("FB_ID")?, property::Value::Framebuffer(Some(show.fb)));
            req.add_property(h, p("CRTC_ID")?, property::Value::CRTC(Some(self.crtc)));
            let source = [
                0,
                0,
                u64::from(show.src.0) << 16,
                u64::from(show.src.1) << 16,
            ];
            for (name, v) in ["SRC_X", "SRC_Y", "SRC_W", "SRC_H"].into_iter().zip(source) {
                req.add_property(h, p(name)?, property::Value::UnsignedRange(v));
            }
            let (x, y, w, hh) = show.dst;
            req.add_property(h, p("CRTC_X")?, property::Value::SignedRange(x.into()));
            req.add_property(h, p("CRTC_Y")?, property::Value::SignedRange(y.into()));
            req.add_property(h, p("CRTC_W")?, property::Value::UnsignedRange(w.into()));
            req.add_property(h, p("CRTC_H")?, property::Value::UnsignedRange(hh.into()));
            if let (Some(z), Some(zp)) = (show.zpos, props.get("zpos").filter(|p| p.mutable)) {
                req.add_property(h, zp.handle, property::Value::Unknown(z));
            }
            match (show.alpha, props.get("alpha")) {
                (Some(a), Some(ap)) => {
                    req.add_property(h, ap.handle, property::Value::Unknown(a.into()))
                }
                (Some(0xffff), None) | (None, _) => {}
                (Some(_), None) => {
                    return Err(format!("plane {} has no alpha property", show.plane.id()))
                }
            }
        }
        for plane in off {
            let p = |name: &str| prop(&plane.props, name).map(|p| p.handle);
            req.add_property(
                plane.handle,
                p("FB_ID")?,
                property::Value::Framebuffer(None),
            );
            req.add_property(plane.handle, p("CRTC_ID")?, property::Value::CRTC(None));
        }
        Ok(req)
    }

    fn commit(&self, req: AtomicModeReq, modeset: bool) -> Check {
        let flags = if modeset {
            AtomicCommitFlags::ALLOW_MODESET
        } else {
            AtomicCommitFlags::empty()
        };
        self.card
            .atomic_commit(flags, req)
            .map_err(|e| errno_of(&e))
    }

    /// The counters of debugfs `state`; empty when it cannot be read.
    fn counters(&self) -> Vec<(&'static str, u64)> {
        std::fs::read_to_string(&self.state_path)
            .map(|text| logic::parse_counters(&text))
            .unwrap_or_default()
    }

    /// Opens `crc/data`, skips [`CRC_SKIP`] entries and returns the first
    /// value of each of the next [`CRC_TAKE`].
    fn read_crc(&self) -> Result<[u32; CRC_TAKE], String> {
        use rustix::event::{poll, PollFd, PollFlags, Timespec};
        let path = self.crc_dir.join("data");
        let mut file =
            File::open(&path).map_err(|e| format!("cannot open {}: {e}", path.display()))?;
        let timeout = Timespec {
            tv_sec: CRC_TIMEOUT.as_secs() as _,
            tv_nsec: CRC_TIMEOUT.subsec_nanos() as _,
        };
        let mut pending = String::new();
        let mut entries = Vec::new();
        let mut buf = [0u8; 512];
        while entries.len() < CRC_SKIP + CRC_TAKE {
            let mut fds = [PollFd::new(&file, PollFlags::IN)];
            match poll(&mut fds, Some(&timeout)) {
                Ok(0) => return Err(format!("no CRC entry within {CRC_TIMEOUT:?}")),
                Ok(_) => {}
                Err(rustix::io::Errno::INTR) => continue,
                Err(error) => return Err(format!("poll crc/data: {error}")),
            }
            let n = file.read(&mut buf).map_err(fail("read crc/data"))?;
            if n == 0 {
                return Err("crc/data ended".into());
            }
            pending.push_str(&String::from_utf8_lossy(&buf[..n]));
            entries.extend(logic::take_crc_lines(&mut pending)?);
        }
        let mut out = [0; CRC_TAKE];
        for (slot, entry) in out.iter_mut().zip(&entries[CRC_SKIP..]) {
            *slot = entry.values[0];
        }
        Ok(out)
    }
}

/// What the program put on the display, to be taken back at the end.
struct Saved {
    values: Vec<(plane::Handle, property::Handle, u64)>,
}

fn save(ctx: &Ctx) -> Saved {
    let mut values = Vec::new();
    for plane in &ctx.planes {
        for name in PLACEMENT.into_iter().chain(["zpos", "alpha"]) {
            if let Some(p) = plane.props.get(name).filter(|p| p.mutable) {
                values.push((plane.handle, p.handle, p.value));
            }
        }
    }
    Saved { values }
}

fn restore(ctx: &Ctx, saved: &Saved) -> Check {
    let mut req = AtomicModeReq::new();
    for (plane, handle, value) in &saved.values {
        req.add_property(*plane, *handle, property::Value::Unknown(*value));
    }
    if !ctx.was_active {
        for plane in &ctx.planes {
            if let (Some(fb), Some(crtc_id)) =
                (plane.props.get("FB_ID"), plane.props.get("CRTC_ID"))
            {
                req.add_property(plane.handle, fb.handle, property::Value::Framebuffer(None));
                req.add_property(plane.handle, crtc_id.handle, property::Value::CRTC(None));
            }
        }
        req.add_property(ctx.crtc, ctx.crtc_active, property::Value::Boolean(false));
    }
    ctx.commit(req, !ctx.was_active)
}

fn open(options: &Options) -> Result<Ctx, String> {
    let start = Instant::now();
    println!("DATE {} (board clock)", utc_now());
    let kernel = std::fs::read_to_string("/proc/sys/kernel/osrelease")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "unknown".into());
    println!("KERNEL {kernel}");
    println!("DEVICE {}", options.card);

    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&options.card)
        .map_err(|e| format!("cannot open {}: {e}", options.card))?;
    let card = Card::from_fd(file.into());
    match card.get_driver() {
        Ok(info) => println!(
            "DRIVER {} version {}.{}.{} desc {}",
            info.name().to_string_lossy(),
            info.version.0,
            info.version.1,
            info.version.2,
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
    let (crtc_index, crtc) = resources
        .crtcs()
        .iter()
        .enumerate()
        .find(|(_, h)| u32::from(**h) == options.crtc)
        .map(|(i, h)| (i, *h))
        .ok_or(format!("no CRTC {}", options.crtc))?;
    let connector = *resources
        .connectors()
        .iter()
        .find(|h| u32::from(**h) == options.connector)
        .ok_or(format!("no connector {}", options.connector))?;
    let info = card
        .get_connector(connector, false)
        .map_err(fail("connector"))?;
    if info.state() != connector::State::Connected || info.modes().is_empty() {
        return Err(format!("connector {} is not connected", options.connector));
    }
    let crtc_props = named_properties(&card, crtc).map_err(fail("crtc props"))?;
    let active = prop(&crtc_props, "ACTIVE")?;
    let was_active = active.value != 0;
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
    let (_, _, htotal) = mode.hsync();
    let (_, _, vtotal) = mode.vsync();
    let period_us = logic::period_us(mode.clock(), htotal, vtotal).ok_or("mode has no timings")?;
    println!(
        "MODE {}x{}@{}Hz period_us={period_us} connector {} crtc {} crtc_index {crtc_index}{}",
        output.0,
        output.1,
        mode.vrefresh(),
        options.connector,
        options.crtc,
        if running.is_some() {
            " (running mode)"
        } else {
            ""
        }
    );
    let connector_props = named_properties(&card, connector).map_err(fail("connector props"))?;

    let ids = [Some(options.primary), Some(options.overlay), options.third];
    let handles = card.plane_handles().map_err(fail("planes"))?;
    let mut planes = Vec::new();
    for id in ids.into_iter().flatten() {
        let handle = *handles
            .iter()
            .find(|h| u32::from(**h) == id)
            .ok_or(format!("no plane {id}"))?;
        let pinfo = card.get_plane(handle).map_err(fail("plane"))?;
        if !resources
            .filter_crtcs(pinfo.possible_crtcs())
            .contains(&crtc)
        {
            return Err(format!("plane {id} cannot drive CRTC {}", options.crtc));
        }
        let props = named_properties(&card, handle).map_err(fail("plane props"))?;
        if props.get("type").map(|p| p.value) == Some(PlaneType::Cursor as u64) {
            return Err(format!("plane {id} is a cursor plane"));
        }
        for name in PLACEMENT {
            prop(&props, name).map_err(|e| format!("plane {id}: {e}"))?;
        }
        planes.push(PlaneInfo { handle, props });
    }
    let mode_blob = match card
        .create_property_blob(&mode)
        .map_err(fail("mode blob"))?
    {
        property::Value::Blob(id) => id,
        _ => return Err("mode blob".into()),
    };
    let debugfs = options
        .debugfs
        .clone()
        .unwrap_or_else(|| logic::debugfs_dir_for(&options.card));
    let debugfs = Path::new(&debugfs);
    Ok(Ctx {
        card,
        crtc,
        connector,
        connector_crtc_id: prop(&connector_props, "CRTC_ID")?.handle,
        crtc_mode_id: prop(&crtc_props, "MODE_ID")?.handle,
        crtc_active: active.handle,
        was_active,
        mode_blob,
        output,
        period_us,
        planes,
        crc_dir: debugfs.join(format!("crtc-{crtc_index}")).join("crc"),
        state_path: debugfs.join("state"),
        start,
    })
}

fn run(options: &Options) -> Result<(), String> {
    let ctx = open(options)?;
    let saved = save(&ctx);
    let result = (|| {
        if let Some(source) = &options.crc_control {
            let path = ctx.crc_dir.join("control");
            std::fs::write(&path, format!("{source}\n"))
                .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
            println!("CRC_CONTROL {source}");
        }
        match options.mode {
            Mode::Alpha => alpha(&ctx, options),
            Mode::Scale => scale(&ctx, options),
            Mode::Load {
                buffers,
                frames,
                factor,
            } => load(&ctx, buffers, frames, factor),
        }
    })();
    println!("RESTORE {}", check_text(restore(&ctx, &saved)));
    let _ = ctx.card.destroy_property_blob(ctx.mode_blob);
    result
}

/// The modeset decision of the alpha and scale commits.
fn modeset(ctx: &Ctx, options: &Options) -> bool {
    options.modeset || !ctx.was_active
}

fn alpha(ctx: &Ctx, options: &Options) -> Result<(), String> {
    let (primary, overlay) = (&ctx.planes[0], &ctx.planes[1]);
    let off: Vec<&PlaneInfo> = ctx.planes[2..].iter().collect();
    let modeset = modeset(ctx, options);
    let bg = solid_fb(
        &ctx.card,
        DrmFourcc::Xrgb8888,
        ctx.output,
        [logic::BACKGROUND; 4],
    )?;
    let (x, y) = logic::ALPHA_POS;
    let (w, h) = logic::ALPHA_SRC;
    let shows = |fb, alpha| {
        [
            Show {
                plane: primary,
                fb: bg.fb,
                src: ctx.output,
                dst: ctx.full_screen(),
                zpos: None,
                alpha: None,
            },
            Show {
                plane: overlay,
                fb,
                src: (w, h),
                dst: (x, y, w, h),
                zpos: None,
                alpha: Some(alpha),
            },
        ]
    };
    let result = (|| {
        let mut table = Vec::with_capacity(256);
        for v in 0..=255u8 {
            let fb = solid_fb(&ctx.card, DrmFourcc::Xrgb8888, (w, h), [v, 0, 0, 0xff])?;
            let shown = ctx
                .request(&shows(fb.fb, 0xffff), &off, modeset)
                .map(|req| ctx.commit(req, modeset));
            let crc = match shown {
                Ok(Ok(())) => ctx.read_crc(),
                Ok(Err(errno)) => Err(format!("reference {v:#04x}: commit {}", errno_name(errno))),
                Err(message) => Err(message),
            };
            release(&ctx.card, fb);
            table.push((v, crc?));
        }
        println!(
            "{} t_ms={}",
            logic::table_line(&logic::table_summary(&table)),
            ctx.t_ms()
        );
        for test in logic::ALPHA_TESTS.iter().filter(|t| options.wants(t.name)) {
            let fb = solid_fb(&ctx.card, DrmFourcc::Argb8888, (w, h), test.rgba)?;
            let req = ctx.request(&shows(fb.fb, test.plane_alpha), &off, modeset);
            let commit = match req {
                Ok(req) => ctx.commit(req, modeset),
                Err(message) => {
                    release(&ctx.card, fb);
                    return Err(message);
                }
            };
            let crc = commit.ok().map(|()| ctx.read_crc()).transpose();
            release(&ctx.card, fb);
            let crc = crc?;
            let (cs, a) = (test.channel(), test.rgba[3]);
            let measured = match crc {
                Some(c) => {
                    let xor = logic::table_lookup(&table, c[0])
                        .map_or("none".to_string(), |v| format!("{v:#04x}"));
                    format!(
                        "crc={} {} r^g^b={xor}",
                        logic::crc_text(c[0]),
                        logic::crc_text(c[1])
                    )
                }
                None => "crc=none".into(),
            };
            println!(
                "TEST {} stored={} plane-alpha={:#06x} commit={} {measured} straight={:#04x} premultiplied={:#04x} t_ms={}",
                test.name,
                logic::stored_text(test.rgba),
                test.plane_alpha,
                check_text(commit),
                logic::predict_straight(cs, a, test.plane_alpha, logic::BACKGROUND),
                logic::predict_premultiplied(cs, a, test.plane_alpha, logic::BACKGROUND),
                ctx.t_ms()
            );
        }
        Ok(())
    })();
    release(&ctx.card, bg);
    result
}

fn scale(ctx: &Ctx, options: &Options) -> Result<(), String> {
    let (primary, overlay) = (&ctx.planes[0], &ctx.planes[1]);
    let off: Vec<&PlaneInfo> = ctx.planes[2..].iter().collect();
    let modeset = modeset(ctx, options);
    let bg = solid_fb(
        &ctx.card,
        DrmFourcc::Xrgb8888,
        ctx.output,
        [logic::BACKGROUND; 4],
    )?;
    let dst = logic::SCALE_DST;
    let shows = |fb, src| {
        [
            Show {
                plane: primary,
                fb: bg.fb,
                src: ctx.output,
                dst: ctx.full_screen(),
                zpos: None,
                alpha: None,
            },
            Show {
                plane: overlay,
                fb,
                src,
                dst,
                zpos: None,
                alpha: Some(0xffff),
            },
        ]
    };
    let show = |fb, src| -> Result<Check, String> {
        let req = ctx.request(&shows(fb, src), &off, modeset)?;
        Ok(ctx.commit(req, modeset))
    };
    let result = (|| {
        for case in logic::SCALE_CASES.iter().filter(|c| options.wants(c.name)) {
            let (sw, sh) = case.src;
            let checker = logic::checkerboard(sw, sh);
            let test = red_fb(&ctx.card, case.src, &checker)?;
            let before = ctx.counters();
            let started = Instant::now();
            let commit = show(test.fb, case.src);
            let commit_ms = started.elapsed().as_millis();
            let mut line = format!(
                "SCALE case={} src={sw}x{sh} dst={}x{}",
                case.name, dst.2, dst.3
            );
            let commit = match commit {
                Ok(commit) => commit,
                Err(message) => {
                    release(&ctx.card, test);
                    return Err(message);
                }
            };
            line.push_str(&format!(
                " commit={} commit_ms={commit_ms}",
                check_text(commit)
            ));
            if commit.is_err() {
                release(&ctx.card, test);
                println!("{line} t_ms={}", ctx.t_ms());
                continue;
            }
            let first = ctx.read_crc();
            std::thread::sleep(Duration::from_millis(options.hold_ms));
            let again = first.and_then(|first| ctx.read_crc().map(|again| (first, again)));
            let after = ctx.counters();
            release(&ctx.card, test);
            let (first, again) = again?;
            line.push_str(&format!(
                " crc={} again={}",
                logic::crc_text(first[0]),
                logic::crc_text(again[0])
            ));
            let mut refs: Vec<(Reference, u32)> = Vec::new();
            for kind in logic::REFERENCES {
                let image = logic::reference(kind, &checker, sw, sh, dst.2, dst.3);
                let fb = red_fb(&ctx.card, (dst.2, dst.3), &image)?;
                let shown = show(fb.fb, (dst.2, dst.3));
                let crc = match shown {
                    Ok(Ok(())) => ctx.read_crc().map(Ok),
                    Ok(Err(errno)) => Ok(Err(errno)),
                    Err(message) => Err(message),
                };
                release(&ctx.card, fb);
                match crc? {
                    Ok(crc) => {
                        line.push_str(&format!(" {}={}", kind.name(), logic::crc_text(crc[0])));
                        refs.push((kind, crc[0]));
                    }
                    Err(errno) => {
                        line.push_str(&format!(" {}=commit-{}", kind.name(), errno_name(errno)))
                    }
                }
            }
            line.push_str(&format!(
                " match={} {} t_ms={}",
                logic::matching_references(first[0], &refs),
                logic::counter_delta_text(&before, &after),
                ctx.t_ms()
            ));
            println!("{line}");
        }
        Ok(())
    })();
    release(&ctx.card, bg);
    result
}

fn load(ctx: &Ctx, buffers: usize, frames: usize, factor: u32) -> Result<(), String> {
    let small = logic::load_overlay_size(ctx.output, factor);
    let sizes = [ctx.output, small, ctx.output];
    let formats = [
        DrmFourcc::Xrgb8888,
        DrmFourcc::Xrgb8888,
        DrmFourcc::Argb8888,
    ];
    println!(
        "LOAD buffers={buffers} frames={frames} factor={factor} planes={},{},{} overlay_src={}x{}",
        ctx.planes[0].id(),
        ctx.planes[1].id(),
        ctx.planes[2].id(),
        small.0,
        small.1
    );
    let mut fbs: Vec<Vec<Fb>> = Vec::new();
    let made = (|| {
        for (i, (size, format)) in sizes.iter().zip(formats).enumerate() {
            let mut plane_fbs = Vec::new();
            for b in 0..buffers {
                match solid_fb(&ctx.card, format, *size, logic::load_colour(i, b)) {
                    Ok(fb) => plane_fbs.push(fb),
                    Err(message) => {
                        fbs.push(plane_fbs);
                        return Err(format!(
                            "plane {} buffer {b}: {message}",
                            ctx.planes[i].id()
                        ));
                    }
                }
            }
            fbs.push(plane_fbs);
        }
        Ok(())
    })();
    let result = made.and_then(|()| {
        let mut failed = 0;
        let mut returns = Vec::with_capacity(frames);
        for frame in 0..frames {
            let b = frame % buffers;
            let shows: Vec<Show> = (0..3)
                .map(|i| Show {
                    plane: &ctx.planes[i],
                    fb: fbs[i][b].fb,
                    src: sizes[i],
                    dst: ctx.full_screen(),
                    zpos: Some(i as u64),
                    alpha: Some(0xffff),
                })
                .collect();
            let modeset = frame == 0 && !ctx.was_active;
            let req = ctx.request(&shows, &[], modeset)?;
            if ctx.commit(req, modeset).is_err() {
                failed += 1;
            }
            returns.push(Instant::now());
            if frame == 0 {
                println!(
                    "COUNTERS when=first {}",
                    logic::counters_text(&ctx.counters())
                );
            }
        }
        let intervals: Vec<u64> = returns
            .windows(2)
            .map(|w| w[1].duration_since(w[0]).as_micros() as u64)
            .collect();
        println!(
            "COUNTERS when=last {}",
            logic::counters_text(&ctx.counters())
        );
        println!(
            "{} t_ms={}",
            logic::load_result_line(frames, failed, &intervals, ctx.period_us),
            ctx.t_ms()
        );
        Ok(())
    });
    for fb in fbs.into_iter().flatten() {
        release(&ctx.card, fb);
    }
    result
}

fn main() -> ExitCode {
    let options = match logic::parse_args(std::env::args().skip(1)) {
        Ok(options) => options,
        Err(message) => {
            if !message.is_empty() {
                eprintln!("{message}");
            }
            eprintln!("{}", logic::USAGE);
            return ExitCode::from(2);
        }
    };
    match run(&options) {
        Ok(()) => {
            println!("VERDICT ltdc_crcprobe: DONE");
            ExitCode::SUCCESS
        }
        Err(message) => {
            println!("VERDICT ltdc_crcprobe: FAIL {message}");
            ExitCode::from(2)
        }
    }
}
