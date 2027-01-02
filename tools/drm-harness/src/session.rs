//! One open DRM descriptor driven through the engine, on one output.

use std::collections::{HashMap, VecDeque};
use std::io;
use std::os::fd::AsFd;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use composition_core::limits::MAX_OUTPUTS;
use composition_core::planner::BufferLookup;
use composition_core::{
    BufferId, BufferInfo, DisplayEvent, Engine, Error, Frame, Layer, Modifier, OutputId,
    PixelFormat, Plan, PlaneCaps, PlaneId, PlaneKind, Rect, Size, SubmissionId, Zpos,
};
use composition_drm::{Card, DmabufPlane, DriverProfile, DrmBackend, DrmOptions};
use drm::buffer::{Buffer as _, DrmFourcc};
use drm::control::{connector, crtc, Device as ControlDevice, Mode};
use drm::Device as BasicDevice;

use crate::draw::{self, Op, Palette};
use crate::precompose::{BlenderMode, Precompose};
use crate::producer::Producers;
use crate::provoke::{self, Provoke};
use crate::provoked_backend::Provoked;
use crate::record::{list, Record};
use crate::recovery::Loss;
use crate::replaced_gate::Gated;
use crate::source::{Holder, Source};
use crate::stats::micros;
use crate::trace::SharedTrace;

/// How long a commit may take to be latched before it counts as lost.
pub const LATCH_TIMEOUT: Duration = Duration::from_secs(1);

/// Command-line settings shared by all scenarios.
#[derive(Clone, Debug)]
pub struct Options {
    /// Where the descriptor comes from.
    pub source: Source,
    /// Connector to drive, by name or name prefix (`LVDS`, `HDMI-A-1`).
    pub connector: Option<String>,
    /// Driver profile handed to the backend.
    pub profile: DriverProfile,
    /// How long to hold each picture for a camera, in seconds.
    pub seconds: u64,
    /// Frame count for `move` and `rotate`; each has its own default.
    pub frames: Option<u32>,
    /// Buffers per plane in `rotate`.
    pub buffers: u32,
    /// Who allocates and draws the buffers.
    pub producers: ProducerMode,
    /// How `recovery` takes the display away.
    pub loss: Loss,
    /// A trace event to provoke (`--provoke`).
    pub provoke: Provoke,
    /// `revoke`: milliseconds of further commits between the `before_revoke`
    /// record and the revocation (`--pre-revoke-ms`, default 0).
    pub pre_revoke_ms: u64,
    /// `modeset`: the mode to switch to (`--mode`); `None` takes the first
    /// other mode the device accepts.
    pub target_mode: Option<crate::modeset::ModeRequest>,
    /// `--early-release` (with `--producers external` only): release
    /// fences are passed on right after the replacing commit, before its
    /// latch (see `producer.rs`).
    pub early_release: bool,
    /// Colours the scenes are drawn with (`--palette`).
    pub palette: Palette,
    /// `--precompose`: the bottom layer's buffers are engine-writable, the
    /// layers above it may be blended into them (see `precompose.rs`).
    pub precompose: bool,
    /// `--max-compositions` (with `--precompose` only): how many
    /// compositions the engine may plan for one frame
    /// ([`Engine::set_max_compositions`]); 1 unless the option says 2.
    pub max_compositions: usize,
    /// `--frame-records` (`rotate` only): one `frame_times` record per
    /// committed frame (see `scenarios::FrameTimes`).
    pub frame_records: bool,
    /// `--overlay` (`rotate` only): what layer 1 is; `None` without the
    /// option, which draws as [`Overlay::Opaque`] and records nothing.
    pub overlay: Option<Overlay>,
    /// `--blend-mode` (with `--precompose` only): the blender's strategy;
    /// `None` without the option, which blends in place and records nothing.
    pub blend_mode: Option<BlenderMode>,
}

/// Layer 1 of `rotate` (`--overlay`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    /// XRGB8888, [`composition_core::BlendMode::Opaque`].
    Opaque,
    /// ARGB8888 at half premultiplied alpha, its bar opaque,
    /// [`composition_core::BlendMode::Premultiplied`].
    Premultiplied,
}

impl Overlay {
    /// The option's values.
    pub fn parse(name: &str) -> Result<Self, String> {
        match name {
            "opaque" => Ok(Overlay::Opaque),
            "premultiplied" => Ok(Overlay::Premultiplied),
            other => Err(format!("--overlay: unknown kind {other}")),
        }
    }

    /// Short name, for the records.
    pub fn name(self) -> &'static str {
        match self {
            Overlay::Opaque => "opaque",
            Overlay::Premultiplied => "premultiplied",
        }
    }
}

/// Who allocates and draws the buffers.
#[derive(Clone, Debug)]
pub enum ProducerMode {
    /// The harness, on the descriptor the engine drives.
    Local,
    /// One producer process per layer, opening this device node without
    /// DRM master and passing DMA-BUFs (see `producer.rs`).
    External {
        /// Device node the producers open.
        device: PathBuf,
    },
}

impl ProducerMode {
    /// Short name, for the records.
    pub fn name(&self) -> &'static str {
        match self {
            ProducerMode::Local => "local",
            ProducerMode::External { .. } => "external",
        }
    }
}

/// Metadata of the buffers this session registered, for planner-only runs.
#[derive(Default)]
pub struct Infos(HashMap<BufferId, BufferInfo>);

impl BufferLookup for Infos {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.get(&buffer).copied()
    }
}

/// A frame that was validated, committed and latched.
pub struct Shown {
    /// The submission.
    pub submission: SubmissionId,
    /// The plan it was committed with.
    pub plan: Plan,
    /// Time spent in `Engine::validate` (planning and `TEST_ONLY`).
    pub validate_us: u64,
    /// Time spent in `Engine::commit`.
    pub commit_us: u64,
    /// From the start of `Engine::commit` to the latch being seen.
    pub latency_us: u64,
    /// Display events seen while waiting, the `Presented` included.
    pub events: Vec<DisplayEvent>,
}

/// The DRM backend inside the harness's provoking wrapper
/// (`--provoke replaced`, `--provoke caps-changed`) and its readiness gate
/// (`replaced-gate`); with the switches off and no gate token it is the DRM
/// backend as it is.
pub type HarnessBackend = Provoked<Gated<DrmBackend>>;

/// The engine on one output of one descriptor.
pub struct Session {
    /// The engine.
    pub engine: Box<Engine<HarnessBackend, SharedTrace>>,
    /// `--precompose`: the blender and its bookkeeping. Declared right
    /// after `engine`, so its duplicate of the descriptor goes before the
    /// lease is released.
    precompose: Option<Precompose>,
    /// The output driven.
    pub output: OutputId,
    /// Its resolution.
    pub size: Size,
    /// Its refresh rate in millihertz.
    pub refresh_mhz: u32,
    infos: Infos,
    next_buffer: u32,
    /// Colours the scenes are drawn with.
    pub palette: Palette,
    /// The run's zero for the time the engine is told (`tick`).
    clock: Instant,
    /// Milliseconds added to the clock by `--provoke latch-timeout`.
    skew: u64,
    /// Whether the latch-timeout step is still to be made (once per run).
    expire_pending: bool,
    /// Events drained but not yet handed to a caller: those that followed
    /// the event a `wait_presented` stopped at. `drain` returns them first.
    pending: VecDeque<DisplayEvent>,
    /// Driver profile, for a backend reopened on the same descriptor.
    profile: DriverProfile,
    /// `--max-compositions`, for a backend reopened on the same descriptor.
    max_compositions: usize,
    /// Producer processes, with `--producers external`.
    producers: Option<Producers>,
    /// Keeps the descriptor valid (lessor, lease-manager connection).
    /// Declared after `engine`, so the lease descriptor is closed before
    /// the lease is released.
    holder: Holder,
}

/// A connected connector as the backend pairs it with a CRTC.
pub struct Pairing {
    /// The CRTC.
    pub crtc: crtc::Handle,
    /// The connector.
    pub handle: connector::Handle,
    /// Its name, such as `LVDS-1`.
    pub connector: String,
    /// The mode it runs or would run.
    pub mode: Mode,
}

fn connector_name(info: &connector::Info) -> String {
    format!(
        "{}-{}",
        crate::conn_names::interface_name(info.interface()),
        info.interface_id()
    )
}

/// Pairs connected connectors with CRTCs the way `DrmBackend` does, to name
/// the outputs it reports (it identifies them by CRTC only).
pub fn pairings(card: &Card) -> io::Result<Vec<Pairing>> {
    let resources = card.resource_handles()?;
    let mut found: Vec<Pairing> = Vec::new();
    for handle in resources.connectors() {
        if found.len() == MAX_OUTPUTS {
            break;
        }
        let info = card.get_connector(*handle, false)?;
        if info.state() != connector::State::Connected {
            continue;
        }
        let taken = |c: &crtc::Handle| found.iter().any(|p| p.crtc == *c);
        let mut chosen = None;
        if let Some(encoder) = info.current_encoder() {
            chosen = card.get_encoder(encoder)?.crtc().filter(|c| !taken(c));
        }
        if chosen.is_none() {
            for encoder in info.encoders() {
                let possible = card.get_encoder(*encoder)?.possible_crtcs();
                chosen = resources
                    .filter_crtcs(possible)
                    .into_iter()
                    .find(|c| !taken(c));
                if chosen.is_some() {
                    break;
                }
            }
        }
        let Some(crtc) = chosen else { continue };
        let Some(mode) = card
            .get_crtc(crtc)?
            .mode()
            .or_else(|| info.modes().first().copied())
        else {
            continue;
        };
        found.push(Pairing {
            crtc,
            handle: *handle,
            connector: connector_name(&info),
            mode,
        });
    }
    Ok(found)
}

/// A FourCC code as text, such as `XR24`.
pub fn fourcc(format: PixelFormat) -> String {
    format
        .0
        .to_le_bytes()
        .iter()
        .map(|&b| if b.is_ascii_graphic() { b as char } else { '?' })
        .collect::<String>()
}

/// A rectangle as `x,y,wxh`.
pub fn rect(r: Rect) -> String {
    format!("{},{},{}x{}", r.x, r.y, r.width, r.height)
}

/// Plane kind as text.
pub fn kind_name(kind: PlaneKind) -> &'static str {
    match kind {
        PlaneKind::Primary => "primary",
        PlaneKind::Overlay => "overlay",
        PlaneKind::Cursor => "cursor",
    }
}

fn zpos_text(zpos: Zpos) -> String {
    match zpos {
        Zpos::Fixed(z) => format!("fixed:{z}"),
        Zpos::Range { min, max } => format!("{min}..{max}"),
    }
}

/// Plane ids of a plan, in layer order.
pub fn planes_of(plan: &Plan) -> Vec<u32> {
    let mut assignments = plan.assignments().to_vec();
    assignments.sort_by_key(|a| a.layer);
    assignments.iter().map(|a| a.plane.0).collect()
}

/// An engine error as text.
pub fn describe(error: &Error) -> String {
    format!("{error:?}")
}

fn os(context: &str, error: io::Error) -> String {
    format!("{context}: {error}")
}

impl Session {
    /// Opens the source, makes sure it is DRM master if it has to be, and
    /// picks the output. Prints what was found.
    pub fn open(options: &Options, scenario: &str) -> Result<Self, String> {
        let opened = options
            .source
            .open()
            .map_err(|e| os(&format!("open {}", options.source.describe()), e))?;
        let holder = opened.holder;
        let backend = DrmBackend::from_fd(
            opened.fd,
            DrmOptions {
                scaling: None,
                profile: options.profile,
            },
        )
        .map_err(|e| os("DRM backend", e))?;
        let driver = backend.driver_name().unwrap_or_else(|_| "?".into());
        let master = if options.source.needs_master() {
            Some(backend.card().acquire_master_lock())
        } else {
            None
        };
        let pairings = pairings(backend.card()).map_err(|e| os("connectors", e))?;
        Record::new("session")
            .field("scenario", scenario)
            .field("source", options.source.kind())
            .field("device", options.source.describe())
            .field("driver", &driver)
            .field_opt(
                "master",
                master
                    .as_ref()
                    .map(|m| if m.is_ok() { "yes" } else { "no" }),
            )
            .field(
                "profile",
                match options.profile {
                    DriverProfile::Generic => "generic",
                    DriverProfile::Imx95Dpu => "imx95",
                    DriverProfile::Stm32Ltdc => "stm32",
                    DriverProfile::Rk3588Vop2 => "rk3588",
                    DriverProfile::Vc4Hvs5 => "vc4-hvs5",
                    DriverProfile::Vc4Hvs6 => "vc4-hvs6",
                    DriverProfile::Imx8mpLcdifv3 => "imx8mp",
                },
            )
            .field("producers", options.producers.name())
            .emit();
        if let Some(Err(error)) = master {
            return Err(format!(
                "not DRM master ({error}); stop the compositor that owns the device, \
                 or use another source"
            ));
        }

        let mut engine =
            Box::new(Engine::new(Provoked::new(Gated::new(backend))).with_trace(SharedTrace));
        if options.provoke == Provoke::LatchTimeout {
            engine.set_latch_timeout(Some(provoke::LATCH_TIMEOUT_MS));
        }
        engine.set_max_compositions(options.max_compositions);
        let caps = engine.capabilities();
        let mut selected = None;
        let names: Vec<String> = caps
            .outputs
            .iter()
            .map(|out| {
                pairings
                    .iter()
                    .find(|p| u32::from(p.crtc) == out.id.0)
                    .map_or("?".to_string(), |p| p.connector.clone())
            })
            .collect();
        let chosen = match &options.connector {
            Some(want) => {
                let found = crate::conn_names::pick(names.iter().map(String::as_str), want);
                if let Some(warning) = found.warning(want) {
                    eprintln!("{warning}");
                }
                found.chosen.map(|(index, _)| index)
            }
            None => (!names.is_empty()).then_some(0),
        };
        for (index, out) in caps.outputs.iter().enumerate() {
            let pairing = pairings.iter().find(|p| u32::from(p.crtc) == out.id.0);
            let name = &names[index];
            let pick = chosen == Some(index);
            if pick {
                selected = Some(*out);
            }
            let mut record = Record::new("output")
                .field("index", index)
                .field("id", out.id.0)
                .field("connector", name)
                .field("width", out.size.width)
                .field("height", out.size.height)
                .field("refresh_mhz", out.refresh_mhz);
            if let Some(p) = pairing {
                record = record
                    .field("mode", p.mode.name().to_string_lossy())
                    .field("vrefresh", p.mode.vrefresh())
                    .field("clock_khz", p.mode.clock());
            }
            record
                .field("selected", if pick { "yes" } else { "no" })
                .emit();
        }
        let Some(out) = selected else {
            return Err(match &options.connector {
                Some(want) => crate::conn_names::no_match_message(
                    names.iter().map(String::as_str),
                    want,
                    "output",
                ),
                None => "no connected output".into(),
            });
        };
        let out_index = caps
            .outputs
            .iter()
            .position(|o| o.id == out.id)
            .unwrap_or(0);
        for plane in caps.planes.iter() {
            let formats = list(plane.formats.iter().map(|f| {
                if f.modifier == Modifier::LINEAR {
                    fourcc(f.format)
                } else {
                    format!("{}@{:#x}", fourcc(f.format), f.modifier.0)
                }
            }));
            Record::new("plane")
                .field("id", plane.id.0)
                .field("kind", kind_name(plane.kind))
                .field("zpos", zpos_text(plane.zpos))
                .field(
                    "on_output",
                    if plane.outputs & (1 << out_index) != 0 {
                        "yes"
                    } else {
                        "no"
                    },
                )
                .field("alpha", plane.plane_alpha)
                .field("blend_mask", plane.blend_modes)
                .field("scaling", plane.scaling.is_some())
                .field("formats", formats)
                .emit();
        }
        if let Holder::Lessor(lessor) = &holder {
            // The engine must see the leased planes and nothing else.
            let leased = lessor.leased.plane_ids();
            let seen: Vec<u32> = caps.planes.iter().map(|p| p.id.0).collect();
            let foreign: Vec<u32> = seen
                .iter()
                .copied()
                .filter(|id| !leased.contains(id))
                .collect();
            let missing: Vec<u32> = leased
                .iter()
                .copied()
                .filter(|id| !seen.contains(id))
                .collect();
            Record::new("lease_check")
                .field("leased_planes", list(leased.iter()))
                .field("engine_planes", list(seen.iter()))
                .field("not_leased", list(foreign.iter()))
                .field("leased_not_seen", list(missing.iter()))
                .field("outputs", caps.outputs.len())
                .emit();
            if !foreign.is_empty() {
                return Err(format!(
                    "the engine sees planes outside the lease: {}",
                    list(foreign.iter())
                ));
            }
        }
        for group in caps.resource_groups.iter() {
            Record::new("resource_group")
                .field("consumers", group.consumers.0)
                .field("planes", format!("{:#x}", group.planes))
                .field("capacity", group.capacity)
                .emit();
        }
        Ok(Self {
            engine,
            precompose: options
                .precompose
                .then(|| Precompose::new(options.blend_mode, out.size))
                .transpose()?,
            output: out.id,
            size: out.size,
            refresh_mhz: out.refresh_mhz,
            infos: Infos::default(),
            next_buffer: 1,
            palette: options.palette,
            clock: Instant::now(),
            skew: 0,
            expire_pending: options.provoke == Provoke::LatchTimeout,
            pending: VecDeque::new(),
            profile: options.profile,
            max_compositions: options.max_compositions,
            producers: match &options.producers {
                ProducerMode::Local => None,
                ProducerMode::External { device } => {
                    Some(Producers::new(device.clone()).with_early_release(options.early_release))
                }
            },
            holder,
        })
    }

    /// The connector and CRTC of the selected output, with the mode the
    /// CRTC runs now.
    pub fn pairing(&self) -> Result<Pairing, String> {
        pairings(self.engine.backend().card())
            .map_err(|e| os("connectors", e))?
            .into_iter()
            .find(|p| u32::from(p.crtc) == self.output.0)
            .ok_or_else(|| "the selected output has no connector any more".into())
    }

    /// Replaces the engine with a new one on the same descriptor (the same
    /// DRM file, so the same master or lease), which finds the outputs as
    /// they are now: after a mode change, the new size. Buffers of the old
    /// engine are forgotten; their memory goes with the descriptor. Buffer
    /// ids keep counting, so producers never see one twice.
    ///
    /// Events queued by `wait_presented` are never carried over: a new
    /// engine numbers its submissions from 1 again, so an old Presented,
    /// Dropped or DeviceLost could be taken for the new engine's own. A
    /// queued Released is discarded silently (buffer ids do not clash); any
    /// other queued event is an error, and the queue is empty either way.
    pub fn reopen(&mut self) -> Result<(), String> {
        discard_pending(&mut self.pending)?;
        let fd = self
            .engine
            .backend()
            .card()
            .as_fd()
            .try_clone_to_owned()
            .map_err(|e| os("duplicate the DRM descriptor", e))?;
        let backend = DrmBackend::from_fd(
            fd,
            DrmOptions {
                scaling: None,
                profile: self.profile,
            },
        )
        .map_err(|e| os("DRM backend", e))?;
        let mut engine =
            Box::new(Engine::new(Provoked::new(Gated::new(backend))).with_trace(SharedTrace));
        if self.expire_pending {
            engine.set_latch_timeout(Some(provoke::LATCH_TIMEOUT_MS));
        }
        engine.set_max_compositions(self.max_compositions);
        let out = engine
            .capabilities()
            .outputs
            .iter()
            .find(|o| o.id == self.output)
            .copied()
            .ok_or("the reopened backend does not report the output")?;
        // The old engine's buffers are forgotten: so are their bindings.
        // The new one has the same mode, with a shadow of the new size.
        if let Some(old) = &self.precompose {
            self.precompose = Some(Precompose::new(old.mode(), out.size)?);
        }
        self.engine = engine;
        self.size = out.size;
        self.refresh_mhz = out.refresh_mhz;
        self.infos = Infos::default();
        Ok(())
    }

    /// Whether a lessor in this process holds the lease.
    pub fn can_revoke(&self) -> bool {
        matches!(&self.holder, Holder::Lessor(l) if l.holds_lease())
    }

    /// Revokes the lease, as its lessor.
    pub fn revoke(&mut self) -> Result<(), String> {
        match &mut self.holder {
            Holder::Lessor(lessor) => lessor.revoke().map_err(|e| os("revoke lease", e)),
            _ => Err("no lease made by this process to revoke".into()),
        }
    }

    /// Planes that can show something on the selected output.
    pub fn planes_on_output(&self) -> Vec<PlaneCaps> {
        let caps = self.engine.capabilities();
        let index = caps
            .outputs
            .iter()
            .position(|o| o.id == self.output)
            .unwrap_or(0);
        caps.planes
            .iter()
            .filter(|p| p.outputs & (1 << index) != 0)
            .copied()
            .collect()
    }

    /// Kind of a plane, as text.
    pub fn plane_kind(&self, plane: PlaneId) -> &'static str {
        self.engine
            .capabilities()
            .planes
            .iter()
            .find(|p| p.id == plane)
            .map_or("?", |p| kind_name(p.kind))
    }

    /// The metadata of every buffer registered so far.
    pub fn infos(&self) -> &Infos {
        &self.infos
    }

    /// Every buffer registered with this engine, by id.
    pub fn buffer_ids(&self) -> Vec<BufferId> {
        let mut ids: Vec<BufferId> = self.infos.0.keys().copied().collect();
        ids.sort_unstable();
        ids
    }

    /// A frame on the selected output.
    pub fn frame<'a>(&self, layers: &'a [Layer]) -> Frame<'a> {
        Frame {
            output: self.output,
            layers,
        }
    }

    /// Tells the engine the time: milliseconds of the monotonic clock
    /// since the session started, the unit the `hdr` line names
    /// (`at_unit=ms`). Returns the value. Call it every frame, so that
    /// the `at` of the trace lines moves.
    pub fn tick(&mut self) -> u64 {
        let now = ticks_since(self.clock).saturating_add(self.skew);
        self.engine.advance_time(now);
        now
    }

    fn new_id(&mut self) -> BufferId {
        let id = BufferId(self.next_buffer);
        self.next_buffer += 1;
        id
    }

    /// Allocates a buffer for `layer`, draws `ops` into it and marks it
    /// ready. The harness allocates it as a dumb buffer, or with
    /// `--producers external` the layer's producer process does (32-bit
    /// RGB formats; other formats stay with the harness).
    pub fn dumb(
        &mut self,
        layer: usize,
        size: Size,
        format: PixelFormat,
        ops: &[Op],
    ) -> Result<BufferId, String> {
        let id = self.new_id();
        let info = BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        };
        let producer_format = [
            PixelFormat::XRGB8888,
            PixelFormat::ARGB8888,
            PixelFormat::XBGR8888,
            PixelFormat::ABGR8888,
        ]
        .contains(&format);
        if let (Some(producers), true) = (self.producers.as_mut(), producer_format) {
            let supplied = producers.alloc(layer, id, size, format, ops)?;
            if supplied.info != info {
                return Err(format!(
                    "producer {layer} supplied {:?}, asked for {info:?}",
                    supplied.info
                ));
            }
            self.engine
                .backend_mut()
                .import_dmabuf(
                    id,
                    info,
                    &[DmabufPlane {
                        fd: supplied.fd.as_fd(),
                        offset: supplied.offset,
                        pitch: supplied.pitch,
                    }],
                )
                .map_err(|e| os(&format!("import buffer of producer {layer}"), e))?;
            self.engine
                .register_buffer(id, info)
                .map_err(|e| describe(&e))?;
            self.infos.0.insert(id, info);
            self.engine.finish_write(id).map_err(|e| describe(&e))?;
            return Ok(id);
        }
        self.engine
            .backend_mut()
            .create_dumb_buffer(id, info)
            .map_err(|e| os("create dumb buffer", e))?;
        match self.precompose.as_mut() {
            Some(precompose) => precompose.register(&mut self.engine, layer, id, info)?,
            None => self
                .engine
                .register_buffer(id, info)
                .map_err(|e| describe(&e))?,
        }
        self.infos.0.insert(id, info);
        self.engine
            .backend_mut()
            .draw_dumb_buffer(id, |pixels, pitch| draw::apply(pixels, pitch, ops))
            .map_err(|e| os("map dumb buffer", e))?;
        self.engine.finish_write(id).map_err(|e| describe(&e))?;
        Ok(id)
    }

    /// Redraws an idle buffer: `begin_write`, draw `ops`, `finish_write`.
    /// The engine refuses `begin_write` while the buffer is submitted or
    /// shown. A producer's buffer is drawn by the producer, which refuses
    /// unless it was told the buffer is released. If drawing fails the
    /// buffer stays writable, so it cannot be shown.
    pub fn redraw(&mut self, id: BufferId, ops: &[Op]) -> Result<(), String> {
        self.engine
            .begin_write(id)
            .map_err(|e| format!("begin_write: {}", describe(&e)))?;
        match self.producers.as_mut().filter(|p| p.owns(id)) {
            Some(producers) => {
                producers.draw(id, ops)?;
            }
            None => self
                .engine
                .backend_mut()
                .draw_dumb_buffer(id, |pixels, pitch| draw::apply(pixels, pitch, ops))
                .map_err(|e| os("map dumb buffer", e))?,
        }
        self.engine
            .finish_write(id)
            .map_err(|e| format!("finish_write: {}", describe(&e)))
    }

    /// Checksum of the visible bytes of a buffer, read without changing
    /// its state (by its producer, for a producer's buffer).
    pub fn checksum(&mut self, id: BufferId) -> Result<u64, String> {
        if let Some(producers) = self.producers.as_mut().filter(|p| p.owns(id)) {
            return producers.checksum(id);
        }
        let size = self
            .infos
            .0
            .get(&id)
            .ok_or_else(|| format!("unknown buffer {}", id.0))?
            .size;
        self.engine
            .backend_mut()
            .draw_dumb_buffer(id, |pixels, pitch| {
                draw::checksum(pixels, pitch, size.width, size.height)
            })
            .map_err(|e| os("map dumb buffer", e))
    }

    /// Allocates a solid NV12 buffer through a dumb buffer exported as a
    /// DMA-BUF and imported back, the path a video producer would take.
    pub fn nv12(&mut self, size: Size, yuv: (u8, u8, u8)) -> Result<BufferId, String> {
        let (w, h) = (size.width & !1, size.height & !1);
        let card = self.engine.backend().card();
        let mut dumb = card
            .create_dumb_buffer((w, h + h / 2), DrmFourcc::C8, 8)
            .map_err(|e| os("create NV12 dumb buffer", e))?;
        let pitch = dumb.pitch();
        let filled = card.map_dumb_buffer(&mut dumb).map(|mut map| {
            let pixels: &mut [u8] = map.as_mut();
            let chroma = pitch as usize * h as usize;
            for y in 0..h as usize {
                let row = y * pitch as usize;
                pixels[row..row + w as usize].fill(yuv.0);
            }
            for y in 0..(h / 2) as usize {
                let row = chroma + y * pitch as usize;
                for x in 0..(w / 2) as usize {
                    pixels[row + 2 * x] = yuv.1;
                    pixels[row + 2 * x + 1] = yuv.2;
                }
            }
        });
        let flags = (rustix::fs::OFlags::CLOEXEC | rustix::fs::OFlags::RDWR).bits();
        let exported = filled.and_then(|()| card.buffer_to_prime_fd(dumb.handle(), flags));
        let fd = match exported {
            Ok(fd) => fd,
            Err(error) => {
                let _ = card.destroy_dumb_buffer(dumb);
                return Err(os("export NV12 buffer", error));
            }
        };
        let id = self.new_id();
        let info = BufferInfo {
            size: Size::new(w, h),
            format: PixelFormat::NV12,
            modifier: Modifier::LINEAR,
        };
        // The import closes the GEM handle (it is the same handle as the dumb
        // buffer's); the framebuffer keeps the memory alive from then on.
        let imported = self.engine.backend_mut().import_dmabuf(
            id,
            info,
            &[
                DmabufPlane {
                    fd: fd.as_fd(),
                    offset: 0,
                    pitch,
                },
                DmabufPlane {
                    fd: fd.as_fd(),
                    offset: pitch * h,
                    pitch,
                },
            ],
        );
        imported.map_err(|e| os("import NV12 buffer", e))?;
        self.engine
            .register_buffer(id, info)
            .map_err(|e| describe(&e))?;
        self.engine.finish_write(id).map_err(|e| describe(&e))?;
        self.infos.0.insert(id, info);
        Ok(id)
    }

    /// Registers a buffer with the engine only, with no memory behind it:
    /// for frames the planner is expected to refuse.
    pub fn register_only(&mut self, info: BufferInfo) -> Result<BufferId, String> {
        let id = self.new_id();
        self.engine
            .register_buffer(id, info)
            .map_err(|e| describe(&e))?;
        self.engine.finish_write(id).map_err(|e| describe(&e))?;
        self.infos.0.insert(id, info);
        Ok(id)
    }

    /// Prints the plane assignment of a plan.
    pub fn print_plan(&self, step: &str, layers: &[Layer], plan: &Plan) {
        let mut assignments = plan.assignments().to_vec();
        assignments.sort_by_key(|a| a.layer);
        for a in &assignments {
            let layer = &layers[a.layer];
            Record::new("assign")
                .field("step", step)
                .field("layer", a.layer)
                .field("buffer", layer.buffer.0)
                .field("plane", a.plane.0)
                .field("kind", self.plane_kind(a.plane))
                .field("zpos", a.zpos)
                .field("alpha", format!("{:#06x}", layer.alpha))
                .field("blend", format!("{:?}", layer.blend))
                .field("src", rect(a.source))
                .field("dst", rect(a.destination))
                .emit();
        }
        Record::new("plan")
            .field("step", step)
            .field("layers", layers.len())
            .field("assigned", assignments.len())
            .field("planes", list(planes_of(plan)))
            .emit();
    }

    /// Validates, commits and waits for the latch.
    pub fn present(&mut self, layers: &[Layer]) -> Result<Shown, String> {
        crate::stop::check()?;
        self.tick();
        let frame = self.frame(layers);
        let start = Instant::now();
        let plan = self
            .validate_frame(&frame)
            .map_err(|e| format!("validate: {}", describe(&e)))?;
        let validate_us = micros(start.elapsed());
        let submitted = Instant::now();
        let submission = self
            .commit_frame(&frame, &plan)
            .map_err(|e| format!("commit: {}", describe(&e)))?;
        let commit_us = micros(submitted.elapsed());
        self.release_early(layers)?;
        // `--provoke latch-timeout`: the time passes the timeout before the
        // first event is read, on the first commit that is still pending
        // once `commit` returns (a first, modeset commit may have latched
        // inside `commit` already: nothing is overdue then, so it waits).
        if self.expire_pending
            && self
                .engine
                .backend()
                .pending_latch(self.output)
                .is_some_and(|(pending, _)| pending == submission)
        {
            self.expire_pending = false;
            provoke::expire(&mut self.engine, &mut self.skew, ticks_since(self.clock));
        }
        let (latched, events) = self.wait_presented(submission, LATCH_TIMEOUT)?;
        Ok(Shown {
            submission,
            plan,
            validate_us,
            commit_us,
            latency_us: micros(latched - submitted),
            events,
        })
    }

    /// Whether `--precompose` is on.
    pub fn precomposes(&self) -> bool {
        self.precompose.is_some()
    }

    /// `Engine::validate`, or with `--precompose` `Engine::validate_with`
    /// with the layers above the bottom one in the compose mask.
    pub fn validate_frame(&mut self, frame: &Frame<'_>) -> Result<Plan, Error> {
        match &self.precompose {
            Some(_) => crate::precompose::validate(&mut self.engine, frame),
            None => self.engine.validate(frame),
        }
    }

    /// `Engine::commit`, or with `--precompose` `Engine::commit_with_blender`
    /// with the session's blender (prints a `compose` record for a plan
    /// with a composition; a committed one is counted for the
    /// `--max-compositions` note, `precompose_rows.rs`).
    pub fn commit_frame(&mut self, frame: &Frame<'_>, plan: &Plan) -> Result<SubmissionId, Error> {
        match self.precompose.as_mut() {
            Some(precompose) => {
                let result = precompose.commit(&mut self.engine, frame, plan);
                if result.is_ok() {
                    crate::precompose_rows::count_frame(plan.compositions().len());
                }
                result
            }
            None => self.engine.commit(frame, plan),
        }
    }

    /// `--early-release`: call right after `Engine::commit` returned for a
    /// frame of `layers`, before waiting for its latch. Passes every
    /// producer buffer the commit takes off screen back to its producer now,
    /// with its release fence (`DrmBackend::take_release_fence`, handed out
    /// from the commit on); the engine's `Released` event for it later sends
    /// nothing more. Does nothing without the option or without producers.
    pub fn release_early(&mut self, layers: &[Layer]) -> Result<(), String> {
        let Some(producers) = self.producers.as_mut() else {
            return Ok(());
        };
        let shown: Vec<BufferId> = layers.iter().map(|l| l.buffer).collect();
        let backend = self.engine.backend_mut();
        producers.release_early(&shown, |buffer| backend.take_release_fence(buffer))
    }

    /// Takes every display event available now. A release of a producer's
    /// buffer is passed on to the producer here, so that it may draw into
    /// the buffer again.
    pub fn drain(&mut self) -> Result<Vec<DisplayEvent>, String> {
        self.tick();
        let mut events: Vec<DisplayEvent> = self.pending.drain(..).collect();
        while let Some(event) = self
            .engine
            .poll_event()
            .map_err(|e| format!("events: {}", describe(&e)))?
        {
            if let (DisplayEvent::Released { buffer }, Some(producers)) =
                (event, self.producers.as_mut())
            {
                if producers.owns(buffer) && producers.release_at_event(buffer) {
                    // The release fence of the commit that took the buffer
                    // off screen (signalled by now: the latch has passed);
                    // a producer waits on it before it draws again.
                    let fence = match self.engine.backend_mut().take_release_fence(buffer) {
                        Ok(fence) => fence,
                        Err(e) => {
                            Record::new("release_fence_error")
                                .field("buffer", buffer.0)
                                .field("error", e)
                                .emit();
                            None
                        }
                    };
                    producers.released(buffer, fence)?;
                }
            }
            events.push(event);
        }
        Ok(events)
    }

    /// Waits until the device has events or `timeout` passes.
    pub fn wait(&self, timeout: Duration) -> Result<(), String> {
        crate::stop::check()?;
        self.engine
            .backend()
            .wait_for_events(Some(timeout))
            .map(|_| ())
            .map_err(|e| os("poll", e))
    }

    /// Collects events until `submission` is presented. Returns when it was
    /// seen and every event seen.
    pub fn wait_presented(
        &mut self,
        submission: SubmissionId,
        timeout: Duration,
    ) -> Result<(Instant, Vec<DisplayEvent>), String> {
        let deadline = Instant::now() + timeout;
        let mut events = Vec::new();
        loop {
            let (taken, rest, end) = split_at_end(self.drain()?, submission);
            events.extend(taken);
            // Keep what followed the ending event for the next `drain`.
            self.pending.extend(rest);
            match end {
                Some(Ok(())) => return Ok((Instant::now(), events)),
                Some(Err(e)) => return Err(e),
                None => {}
            }
            let now = Instant::now();
            if now >= deadline {
                return Err(format!(
                    "submission {} not latched within {} ms",
                    submission.0,
                    timeout.as_millis()
                ));
            }
            self.wait(deadline - now)?;
        }
    }

    /// Keeps the current picture for `seconds`, so that a camera can look
    /// at it. Returns the events seen meanwhile (normally none).
    pub fn hold(&mut self, step: &str, seconds: u64) -> Result<Vec<DisplayEvent>, String> {
        Record::new("hold")
            .field("step", step)
            .field("seconds", seconds)
            .emit();
        let mut events = Vec::new();
        // A stop ends the hold early, not the scenario: the caller's checks
        // were made, and `Outcome` carries the stop with what they found.
        crate::stop::hold_for(
            seconds,
            Duration::from_millis(200),
            &crate::stop::requested,
            |slice| {
                events.extend(self.drain()?);
                self.wait(slice)
            },
        )?;
        events.extend(self.drain()?);
        Ok(events)
    }
}

/// Splits a drained batch at the event that ends a wait for `submission`
/// (its `Presented`, its `Dropped`, or `DeviceLost`). Returns the events up
/// to and including it, the events after it, and the outcome if it was met.
/// Empties the queue ahead of an engine swap. Released events go silently;
/// any other event is reported, since it belongs to the old engine.
pub(crate) fn discard_pending(pending: &mut VecDeque<DisplayEvent>) -> Result<(), String> {
    let stale: Vec<DisplayEvent> = pending
        .drain(..)
        .filter(|e| !matches!(e, DisplayEvent::Released { .. }))
        .collect();
    if stale.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "reopen: events of the old engine were still queued: {stale:?}"
        ))
    }
}

pub(crate) fn split_at_end(
    batch: Vec<DisplayEvent>,
    submission: SubmissionId,
) -> (
    Vec<DisplayEvent>,
    Vec<DisplayEvent>,
    Option<Result<(), String>>,
) {
    for (i, event) in batch.iter().enumerate() {
        let end = match event {
            DisplayEvent::Presented { submission: s, .. } if *s == submission => Ok(()),
            DisplayEvent::Dropped { submission: s, .. } if *s == submission => {
                Err(format!("submission {} was dropped", s.0))
            }
            DisplayEvent::DeviceLost => Err("device lost".to_string()),
            _ => continue,
        };
        let mut taken = batch;
        let rest = taken.split_off(i + 1);
        return (taken, rest, Some(end));
    }
    (batch, Vec::new(), None)
}

/// Milliseconds since `clock`.
pub fn ticks_since(clock: Instant) -> u64 {
    u64::try_from(clock.elapsed().as_millis()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tick_tests {
    use super::*;

    #[test]
    fn ticks_increase_with_time() {
        let clock = Instant::now();
        let a = ticks_since(clock);
        std::thread::sleep(Duration::from_millis(5));
        assert!(ticks_since(clock) >= a + 5);
    }

    /// The `at` of trace lines made with the times `Session::tick` hands to
    /// the engine is non-zero after the first frame and rises.
    #[test]
    fn trace_at_rises_with_the_ticks() {
        use composition_core::{Trace, TraceEvent};
        let clock = Instant::now();
        let mut sink = composition_trace::LineTrace::new(String::new(), || 0u64);
        for _ in 0..3 {
            std::thread::sleep(Duration::from_millis(3));
            sink.record(ticks_since(clock), TraceEvent::DeviceLost);
        }
        let ats: Vec<u64> = sink
            .into_inner()
            .lines()
            .map(|l| {
                let v = l.split(" at=").nth(1).unwrap().split(' ').next().unwrap();
                v.parse().unwrap()
            })
            .collect();
        assert_eq!(ats.len(), 3);
        assert!(ats[0] > 0, "{ats:?}");
        assert!(ats[0] < ats[1] && ats[1] < ats[2], "{ats:?}");
    }

    #[test]
    fn fourcc_prints_the_code() {
        assert_eq!(fourcc(PixelFormat::XRGB8888), "XR24");
        assert_eq!(fourcc(PixelFormat::ARGB8888), "AR24");
        assert_eq!(fourcc(PixelFormat::RGB565), "RG16");
    }

    #[test]
    fn fourcc_replaces_non_graphic_bytes() {
        // NUL, space, DEL and a byte above 0x7f are not graphic.
        assert_eq!(fourcc(PixelFormat(0)), "????");
        assert_eq!(fourcc(PixelFormat::fourcc(b"XR\x01\x24")), "XR?$");
        assert_eq!(fourcc(PixelFormat::fourcc(b"A B\x7f")), "A?B?");
        assert_eq!(
            fourcc(PixelFormat::fourcc(&[b'A', 0xc3, b'B', b'C'])),
            "A?BC"
        );
        assert_eq!(fourcc(PixelFormat(0xffff_ffff)), "????");
    }

    #[test]
    fn rect_is_x_y_wxh() {
        assert_eq!(rect(Rect::new(10, 20, 640, 480)), "10,20,640x480");
        assert_eq!(rect(Rect::new(-5, -7, 1, 2)), "-5,-7,1x2");
    }

    #[test]
    fn rect_with_zero_size() {
        assert_eq!(rect(Rect::new(0, 0, 0, 0)), "0,0,0x0");
        assert_eq!(rect(Rect::new(3, 4, 0, 9)), "3,4,0x9");
        assert_eq!(rect(Rect::new(3, 4, 9, 0)), "3,4,9x0");
    }

    #[test]
    fn kind_name_covers_every_plane_kind() {
        assert_eq!(kind_name(PlaneKind::Primary), "primary");
        assert_eq!(kind_name(PlaneKind::Overlay), "overlay");
        assert_eq!(kind_name(PlaneKind::Cursor), "cursor");
    }

    #[test]
    fn zpos_text_fixed_and_range() {
        assert_eq!(zpos_text(Zpos::Fixed(0)), "fixed:0");
        assert_eq!(zpos_text(Zpos::Fixed(3)), "fixed:3");
        assert_eq!(zpos_text(Zpos::Fixed(-1)), "fixed:-1");
        assert_eq!(zpos_text(Zpos::Range { min: 0, max: 5 }), "0..5");
        assert_eq!(zpos_text(Zpos::Range { min: 2, max: 2 }), "2..2");
    }

    /// Two planes with fixed positions; layer 0 is above layer 1, so the
    /// planner lists the assignments as layer 1, layer 0.
    fn out_of_order_plan() -> Plan {
        use composition_core::planner::plan;
        use composition_core::{BlendMode, Capabilities, FormatModifier, OutputCaps};

        let mut caps = Capabilities::default();
        caps.outputs
            .push(OutputCaps {
                id: OutputId(0),
                size: Size::new(64, 64),
                refresh_mhz: 60_000,
            })
            .unwrap();
        for (id, z) in [(10, 0), (20, 1)] {
            let mut p = PlaneCaps {
                id: PlaneId(id),
                kind: PlaneKind::Overlay,
                outputs: 1,
                zpos: Zpos::Fixed(z),
                blend_modes: BlendMode::Opaque.mask(),
                ..PlaneCaps::default()
            };
            p.formats
                .push(FormatModifier::linear(PixelFormat::XRGB8888))
                .unwrap();
            caps.planes.push(p).unwrap();
        }
        let mut infos = Infos::default();
        for b in [1, 2] {
            infos.0.insert(
                BufferId(b),
                BufferInfo {
                    size: Size::new(64, 64),
                    format: PixelFormat::XRGB8888,
                    modifier: Modifier::LINEAR,
                },
            );
        }
        let full = Rect::new(0, 0, 64, 64);
        let layers = [
            Layer::new(BufferId(1), full, full, 1),
            Layer::new(BufferId(2), full, full, 0),
        ];
        let frame = Frame {
            output: OutputId(0),
            layers: &layers,
        };
        plan(&frame, &caps, &infos).unwrap()
    }

    #[test]
    fn planes_of_sorts_by_layer_not_by_assignment_order() {
        let plan = out_of_order_plan();
        let layers: Vec<usize> = plan.assignments().iter().map(|a| a.layer).collect();
        assert_eq!(layers, [1, 0], "the plan must list layers out of order");
        // Layer 0 is on the upper plane, layer 1 on the lower one.
        assert_eq!(planes_of(&plan), [20, 10]);
    }
}

#[cfg(test)]
mod split_tests {
    use super::*;

    fn presented(n: u64) -> DisplayEvent {
        DisplayEvent::Presented {
            output: OutputId::default(),
            submission: SubmissionId(n),
        }
    }

    fn released(n: u32) -> DisplayEvent {
        DisplayEvent::Released {
            buffer: BufferId(n),
        }
    }

    #[test]
    fn discard_pending_drops_released_silently() {
        let mut q: VecDeque<DisplayEvent> = [released(1), released(2)].into();
        assert!(discard_pending(&mut q).is_ok());
        assert!(q.is_empty());
    }

    #[test]
    fn discard_pending_never_carries_an_old_end_event() {
        // What wait_presented leaves behind: [Presented{1}, Released].
        // Events after the awaited end are queued: [Presented{0}, Released].
        let (_, rest, end) = split_at_end(
            vec![presented(1), presented(0), released(3)],
            SubmissionId(1),
        );
        assert!(matches!(end, Some(Ok(()))));
        let mut q: VecDeque<DisplayEvent> = rest.into();
        let err = discard_pending(&mut q).unwrap_err();
        assert!(err.contains("Presented"), "{err}");
        assert!(q.is_empty());
        // The new engine's own event is what ends the wait for submission 1.
        let (_, _, end) = split_at_end(vec![presented(1)], SubmissionId(1));
        assert!(matches!(end, Some(Ok(()))));
        let mut q: VecDeque<DisplayEvent> = [released(1), DisplayEvent::DeviceLost].into();
        assert!(discard_pending(&mut q).is_err());
        assert!(q.is_empty());
    }

    #[test]
    fn events_after_presented_are_kept() {
        let batch = vec![released(1), presented(7), released(2), presented(8)];
        let (taken, rest, end) = split_at_end(batch, SubmissionId(7));
        assert_eq!(end, Some(Ok(())));
        assert_eq!(taken, vec![released(1), presented(7)]);
        assert_eq!(rest, vec![released(2), presented(8)]);
    }

    #[test]
    fn no_end_takes_everything() {
        let (taken, rest, end) = split_at_end(vec![presented(6), released(1)], SubmissionId(7));
        assert_eq!(end, None);
        assert_eq!(taken.len(), 2);
        assert!(rest.is_empty());
    }

    #[test]
    fn dropped_and_device_lost_keep_the_rest() {
        let dropped = DisplayEvent::Dropped {
            output: OutputId::default(),
            submission: SubmissionId(7),
        };
        let (_, rest, end) = split_at_end(vec![dropped, released(2)], SubmissionId(7));
        assert!(matches!(end, Some(Err(_))));
        assert_eq!(rest, vec![released(2)]);
        let (_, rest, end) =
            split_at_end(vec![DisplayEvent::DeviceLost, released(3)], SubmissionId(7));
        assert!(matches!(end, Some(Err(_))));
        assert_eq!(rest, vec![released(3)]);
    }
}
