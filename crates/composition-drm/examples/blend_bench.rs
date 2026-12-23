//! Times the software blend for layers without a plane
//! (`docs/precomposition-design.md`) on a real output.
//!
//! ```text
//! blend_bench /dev/dri/cardN [--frames N] [--hold SECONDS] [--profile generic|imx8mp] [--dmabuf]
//! ```
//!
//! An application layer fills the output and an overlay lies above it. The
//! harness shows the planner only the primary plane of the output, whatever
//! the device has, so the overlay is always blended into the application's
//! buffer. **This is software composition; a pass says nothing about
//! hardware planes.**
//!
//! Each scene presents `--frames` frames (default 240), but takes no longer
//! than about 8 s, from three rotating application buffers, one at a time:
//! draw, blend and commit, wait for the latch. One `SCENE` line per scene
//! gives, as median/95th percentile/maximum in microseconds:
//!
//! - `draw`: the harness redrawing what was blended into the buffer (and the
//!   overlay, in the scenes named `-changing` and `-unknown`). A real
//!   producer draws its whole picture; this is not an estimate of that;
//! - `blend`: from the call of `commit` to the end of the blend, which
//!   includes mapping both buffers and, for a changed overlay, bringing its
//!   map of transparent parts up to date: for the redrawn parts in the scenes
//!   named `-changing`, for the whole overlay in those named `-unknown`;
//! - `commit`: the rest of the call, mostly the atomic commit.
//!
//! `missed` counts refresh periods without a new frame, from the kernel's time
//! stamps of the latches (its sequence numbers advance by 2 per refresh with
//! the i.MX8M Plus driver). `memory` lines time the same blend between buffers in
//! ordinary memory, to tell the cost of the arithmetic from that of the
//! display buffers.
//!
//! With `--dmabuf` the layers' buffers are imported DMA-BUFs. They are made
//! from dumb buffers of the same device, so their memory is the same and the
//! times show what the way through the DMA-BUF costs.
//!
//! After each scene some pixels of the shown buffer are compared with what
//! the blend must give, and `--hold` keeps the picture for a photograph. The
//! last line is `VERDICT blend_bench: PASS|FAIL`; it judges the pixels and
//! that every frame was shown, never the speed.

#![forbid(unsafe_code)]

use std::os::fd::AsFd;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use composition_blend::{blend, Coverage, Image, ImageMut};
use composition_core::{
    BackendError, BackendEvent, BlendError, BlendMode, BlendOp, BufferId, BufferInfo, Capabilities,
    DisplayBackend, DisplayEvent, Engine, Frame, Layer, LayerMask, Modifier, PixelFormat, Plan,
    PlaneKind, Rect, Size, SubmissionId, Trace, TraceEvent, ALPHA_OPAQUE,
};
use composition_drm::{DmabufPlane, DriverProfile, DrmBackend, DrmOptions};

const USAGE: &str =
    "usage: blend_bench /dev/dri/cardN [--frames N] [--hold SECONDS] [--profile generic|imx8mp] [--dmabuf]";

const APP: [BufferId; 3] = [BufferId(1), BufferId(2), BufferId(3)];
const OVERLAY: BufferId = BufferId(4);

/// The application's colour, opaque.
const BASE: u32 = 0xFF20_4060;
/// The overlay: half-transparent, premultiplied.
const GLASS: u32 = 0x8080_0000;
/// `GLASS` over `BASE`: 0x7F/0xFF of each channel stays.
const BLENDED: u32 = 0xFF90_2030;

/// A scene stops after the frame that passes this.
const SCENE_TIME: Duration = Duration::from_secs(8);

type Failure = Box<dyn std::error::Error>;

/// The core's errors do not implement `std::error::Error`.
fn core_error(error: composition_core::Error) -> Failure {
    format!("{error:?}").into()
}

/// The device with one plane left.
struct OnePlane {
    backend: DrmBackend,
    /// The buffers are DMA-BUFs, made from dumb buffers of other ids.
    dmabuf: bool,
}

/// The dumb buffer whose memory `buffer` imports.
fn origin(buffer: BufferId) -> BufferId {
    BufferId(buffer.0 + 100)
}

impl OnePlane {
    fn create(&mut self, buffer: BufferId, info: BufferInfo) -> Result<(), Failure> {
        if !self.dmabuf {
            return Ok(self.backend.create_dumb_buffer(buffer, info)?);
        }
        self.backend.create_dumb_buffer(origin(buffer), info)?;
        let fd = self.backend.export_dmabuf(origin(buffer))?;
        let pitch = self
            .backend
            .draw_dumb_buffer(origin(buffer), |_, pitch| pitch)?;
        let plane = DmabufPlane {
            fd: fd.as_fd(),
            offset: 0,
            pitch: pitch.try_into()?,
        };
        Ok(self.backend.import_dmabuf(buffer, info, &[plane])?)
    }

    /// Lets `draw` change the pixels of `buffer`, inside `damage` only if
    /// that is given.
    fn draw<R>(
        &mut self,
        buffer: BufferId,
        damage: Option<&[Rect]>,
        draw: impl FnOnce(&mut [u8], usize) -> R,
    ) -> Result<R, Failure> {
        if !self.dmabuf {
            return Ok(match damage {
                Some(damage) => self.backend.draw_dumb_buffer_in(buffer, damage, draw)?,
                None => self.backend.draw_dumb_buffer(buffer, draw)?,
            });
        }
        let result = self.backend.draw_dumb_buffer(origin(buffer), draw)?;
        if let Some(damage) = damage {
            self.backend.report_damage(buffer, damage)?;
        }
        Ok(result)
    }
}

impl DisplayBackend for OnePlane {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        let mut all = Capabilities::default();
        self.backend.capabilities(&mut all);
        caps.replace_pending = all.replace_pending;
        for output in all.outputs.iter() {
            let _ = caps.outputs.push(*output);
        }
        let primary = all
            .planes
            .iter()
            .find(|p| p.kind == PlaneKind::Primary && p.outputs & 1 != 0);
        if let Some(plane) = primary {
            let _ = caps.planes.push(*plane);
        }
    }

    fn check(&mut self, frame: &Frame<'_>, plan: &Plan) -> Result<(), BackendError> {
        self.backend.check(frame, plan)
    }

    fn commit(
        &mut self,
        submission: SubmissionId,
        frame: &Frame<'_>,
        plan: &Plan,
    ) -> Result<(), BackendError> {
        self.backend.commit(submission, frame, plan)
    }

    fn can_blend(&self, target: BufferId, op: &BlendOp) -> bool {
        self.backend.can_blend(target, op)
    }

    fn blend(&mut self, target: BufferId, op: &BlendOp) -> Result<u32, BlendError> {
        self.backend.blend(target, op)
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        self.backend.poll_event()
    }
}

/// When the last blend ended and what it wrote.
#[derive(Default)]
struct LastBlend(Option<(Instant, u32)>);

impl Trace for LastBlend {
    fn record(&mut self, _at: u64, event: TraceEvent<'_>) {
        if let TraceEvent::Blend {
            result: Ok(pixels), ..
        } = event
        {
            self.0 = Some((Instant::now(), pixels));
        }
    }
}

type Bench = Engine<OnePlane, LastBlend>;

#[derive(Clone, Copy, PartialEq)]
enum Changing {
    No,
    /// The backend is told which parts were redrawn.
    Parts,
    /// The backend is not told, so all of the overlay counts as redrawn.
    Unknown,
}

struct Scene {
    name: &'static str,
    /// Where the overlay's layer is; its buffer has the size of the output.
    layer: Option<Rect>,
    /// The parts of the overlay that are not transparent.
    parts: Vec<Rect>,
    /// Whether and how the overlay is redrawn for every frame.
    changing: Changing,
}

fn scenes(size: Size) -> Vec<Scene> {
    let whole = Rect::new(0, 0, size.width, size.height);
    let small = Rect::new(64, 64, 256, 64);
    // A bar along the top and a sign in the lower right corner.
    let sparse = vec![
        Rect::new(0, 0, size.width, 48),
        Rect::new(size.width as i32 - 192, size.height as i32 - 192, 128, 128),
    ];
    let scene = |name, layer, parts, changing| Scene {
        name,
        layer,
        parts,
        changing,
    };
    use Changing::{No, Parts, Unknown};
    vec![
        scene("no-overlay", None, vec![], No),
        scene("small", Some(small), vec![small], No),
        scene("small-changing", Some(small), vec![small], Parts),
        scene("small-unknown", Some(small), vec![small], Unknown),
        scene("sparse", Some(whole), sparse.clone(), No),
        scene("sparse-changing", Some(whole), sparse.clone(), Parts),
        scene("sparse-unknown", Some(whole), sparse, Unknown),
        scene("full", Some(whole), vec![whole], No),
    ]
}

fn fill(pixels: &mut [u8], pitch: usize, rect: Rect, colour: u32) {
    let row = colour.to_le_bytes().repeat(rect.width as usize);
    for y in 0..rect.height as usize {
        let start = (rect.y as usize + y) * pitch + rect.x as usize * 4;
        pixels[start..start + row.len()].copy_from_slice(&row);
    }
}

fn draw(engine: &mut Bench, buffer: BufferId, rects: &[(Rect, u32)]) -> Result<(), Failure> {
    engine.begin_write(buffer).map_err(core_error)?;
    engine.backend_mut().draw(buffer, None, |pixels, pitch| {
        for (rect, colour) in rects {
            fill(pixels, pitch, *rect, *colour);
        }
    })?;
    engine.finish_write(buffer).map_err(core_error)?;
    Ok(())
}

/// Like `draw`, but tells the backend that only `rects` changed.
fn redraw(engine: &mut Bench, buffer: BufferId, rects: &[(Rect, u32)]) -> Result<(), Failure> {
    let damage: Vec<_> = rects.iter().map(|(rect, _)| *rect).collect();
    engine.begin_write(buffer).map_err(core_error)?;
    engine
        .backend_mut()
        .draw(buffer, Some(&damage), |pixels, pitch| {
            for (rect, colour) in rects {
                fill(pixels, pitch, *rect, *colour);
            }
        })?;
    engine.finish_write(buffer).map_err(core_error)?;
    Ok(())
}

/// Median, 95th percentile and maximum in microseconds.
fn summary(mut times: Vec<Duration>) -> String {
    if times.is_empty() {
        return "-".into();
    }
    times.sort();
    let at = |p: usize| times[(times.len() * p / 100).min(times.len() - 1)].as_micros();
    format!("{}/{}/{}", at(50), at(95), at(100))
}

fn wait_presented(engine: &mut Bench, submission: SubmissionId) -> Result<(), Failure> {
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut seen = false;
    while !seen {
        while let Some(event) = engine.poll_event().map_err(core_error)? {
            seen |=
                matches!(event, DisplayEvent::Presented { submission: s, .. } if s == submission);
        }
        if !seen {
            if Instant::now() > deadline {
                return Err("no latch within 2 s".into());
            }
            engine
                .backend()
                .backend
                .wait_for_events(Some(Duration::from_millis(100)))?;
        }
    }
    Ok(())
}

fn run_scene(engine: &mut Bench, scene: &Scene, frames: u32) -> Result<BufferId, Failure> {
    let output = engine.capabilities().outputs[0];
    let size = output.size;
    let whole = Rect::new(0, 0, size.width, size.height);
    let paint: Vec<_> = std::iter::once((whole, 0))
        .chain(scene.parts.iter().map(|r| (*r, GLASS)))
        .collect();
    redraw(engine, OVERLAY, &paint)?;
    // The buffer on screen from the scene before is not free yet: it gets
    // its whole picture when its turn comes.
    let mut fresh = [true; APP.len()];
    let restore: Vec<_> = scene.parts.iter().map(|r| (*r, BASE)).collect();
    let glass: Vec<_> = scene.parts.iter().map(|r| (*r, GLASS)).collect();

    let (mut drawing, mut blending, mut committing) = (vec![], vec![], vec![]);
    let mut pixels = 0;
    let mut shown = APP[0];
    let mut presented = 0;
    engine.backend_mut().backend.take_latches();
    let mut latches = Vec::new();
    let begin = Instant::now();
    for frame in 0..frames {
        let index = (0..APP.len())
            .map(|i| (frame as usize + i) % APP.len())
            .find(|i| {
                matches!(
                    engine.buffer_state(APP[*i]),
                    Some(
                        composition_core::BufferState::Ready
                            | composition_core::BufferState::Writable
                    )
                )
            })
            .ok_or("no free application buffer")?;
        let app = APP[index];
        let start = Instant::now();
        if std::mem::take(&mut fresh[index]) {
            draw(engine, app, &[(whole, BASE)])?;
        } else {
            draw(engine, app, &restore)?;
        }
        match scene.changing {
            // The backend cannot know that by itself of a DMA-BUF.
            Changing::No => engine.backend_mut().backend.report_damage(OVERLAY, &[])?,
            Changing::Parts => redraw(engine, OVERLAY, &glass)?,
            Changing::Unknown => draw(engine, OVERLAY, &glass)?,
        }
        let drawn = Instant::now();

        let mut layers = vec![Layer::new(app, whole, whole, 0)];
        if let Some(rect) = scene.layer {
            let mut layer = Layer::new(OVERLAY, rect, rect, 1);
            layer.blend = BlendMode::Premultiplied;
            layers.push(layer);
        }
        let frame = Frame {
            output: output.id,
            layers: &layers,
        };
        let plan = engine
            .validate_with(&frame, LayerMask::ALL)
            .map_err(core_error)?;
        if plan.composition().is_some() != scene.layer.is_some() {
            return Err("the plan does not blend as the scene means".into());
        }
        engine.trace_mut().0 = None;
        let call = Instant::now();
        let submission = engine.commit(&frame, &plan).map_err(core_error)?;
        let done = Instant::now();
        drawing.push(drawn - start);
        let blended = match engine.trace_mut().0.take() {
            Some((end, count)) => {
                pixels = count;
                blending.push(end - call);
                end
            }
            None => call,
        };
        committing.push(done - blended);
        wait_presented(engine, submission)?;
        latches.extend(engine.backend_mut().backend.take_latches());
        shown = app;
        presented += 1;
        if begin.elapsed() > SCENE_TIME {
            break;
        }
    }
    let elapsed = begin.elapsed().as_secs_f64();
    let refresh = f64::from(output.refresh_mhz) / 1000.0;
    let missed: f64 = latches
        .windows(2)
        .map(|pair| {
            let gap = pair[1].timestamp.saturating_sub(pair[0].timestamp);
            ((gap.as_secs_f64() * refresh).round() - 1.0).max(0.0)
        })
        .sum();
    println!(
        "SCENE {} frames={presented} fps={:.2} missed={missed} pixels={pixels} draw={} blend={} commit={}",
        scene.name,
        f64::from(presented) / elapsed,
        summary(drawing),
        summary(blending),
        summary(committing),
    );
    Ok(shown)
}

/// Compares pixels of `buffer` with what the scene must have left there.
fn check(engine: &mut Bench, scene: &Scene, buffer: BufferId) -> Result<bool, Failure> {
    let size = engine.capabilities().outputs[0].size;
    let bad = engine.backend_mut().draw(buffer, None, |pixels, pitch| {
        let mut bad = 0;
        // A coarse grid that also meets the edges of the parts.
        for y in (0..size.height as i32).step_by(16) {
            for x in (0..size.width as i32).step_by(16) {
                let covered = scene.parts.iter().any(|r| {
                    x >= r.x && y >= r.y && x < r.x + r.width as i32 && y < r.y + r.height as i32
                });
                let at = y as usize * pitch + x as usize * 4;
                let mut bytes = [0; 4];
                bytes.copy_from_slice(&pixels[at..at + 4]);
                let want = if covered { BLENDED } else { BASE };
                bad += u32::from(u32::from_le_bytes(bytes) != want);
            }
        }
        bad
    })?;
    println!("PIXELS {} wrong={bad}", scene.name);
    Ok(bad == 0)
}

/// The blend of a scene between buffers in ordinary memory.
fn in_memory(scene: &Scene, size: Size) -> Result<(), Failure> {
    let Some(rect) = scene.layer else {
        return Ok(());
    };
    let pitch = size.width as usize * 4;
    let mut source = vec![0; pitch * size.height as usize];
    for part in &scene.parts {
        fill(&mut source, pitch, *part, GLASS);
    }
    let mut target = vec![0; source.len()];
    fill(
        &mut target,
        pitch,
        Rect::new(0, 0, size.width, size.height),
        BASE,
    );
    let refused = |e| format!("blend in memory: {e:?}");
    let image = Image::new(&source, pitch, size, PixelFormat::ARGB8888).map_err(refused)?;
    let mut words = vec![0; Coverage::words(size).ok_or("size")?];
    let mut map = Coverage::new(&mut words, size).map_err(refused)?;
    let op = BlendOp {
        source: OVERLAY,
        source_rect: rect,
        target_rect: rect,
        alpha: ALPHA_OPAQUE,
        blend: BlendMode::Premultiplied,
    };
    let whole = Rect::new(0, 0, size.width, size.height);
    let (mut mapping, mut blending) = (vec![], vec![]);
    for _ in 0..30 {
        let start = Instant::now();
        map.update(&image, op.blend, whole).map_err(refused)?;
        let mapped = Instant::now();
        let mut to =
            ImageMut::new(&mut target, pitch, size, PixelFormat::XRGB8888).map_err(refused)?;
        blend(&mut to, &image, &op, Some(&map)).map_err(refused)?;
        mapping.push(mapped - start);
        blending.push(mapped.elapsed());
    }
    println!(
        "memory {} map={} blend={}",
        scene.name,
        summary(mapping),
        summary(blending)
    );
    Ok(())
}

fn run() -> Result<bool, Failure> {
    let mut device = None;
    let mut frames = 240;
    let mut hold = 0;
    let mut dmabuf = false;
    let mut profile = DriverProfile::Generic;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(USAGE);
        match arg.as_str() {
            "--frames" => frames = value()?.parse()?,
            "--dmabuf" => dmabuf = true,
            "--hold" => hold = value()?.parse()?,
            "--profile" => {
                profile = match value()?.as_str() {
                    "generic" => DriverProfile::Generic,
                    "imx8mp" => DriverProfile::Imx8mpLcdifv3,
                    _ => return Err(USAGE.into()),
                }
            }
            _ if arg.starts_with('-') || device.is_some() => return Err(USAGE.into()),
            _ => device = Some(arg),
        }
    }
    let device = device.ok_or(USAGE)?;
    if frames == 0 {
        return Err("--frames must not be 0".into());
    }
    let backend = DrmBackend::open(
        &device,
        DrmOptions {
            profile,
            ..DrmOptions::default()
        },
    )?;
    println!("DRIVER {}", backend.driver_name()?);
    let mut engine = Engine::new(OnePlane { backend, dmabuf }).with_trace(LastBlend::default());
    let output = *engine.capabilities().outputs.first().ok_or("no output")?;
    let size = output.size;
    if size.width < 384 || size.height < 384 {
        return Err("the output is smaller than 384x384".into());
    }
    println!(
        "OUTPUT {}x{} {}.{:03} Hz, one plane used, {} buffers",
        size.width,
        size.height,
        output.refresh_mhz / 1000,
        output.refresh_mhz % 1000,
        if dmabuf { "imported" } else { "dumb" }
    );
    for buffer in APP.into_iter().chain([OVERLAY]) {
        let format = if buffer == OVERLAY {
            PixelFormat::ARGB8888
        } else {
            PixelFormat::XRGB8888
        };
        let info = BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        };
        engine.backend_mut().create(buffer, info)?;
        if buffer == OVERLAY {
            engine.register_buffer(buffer, info).map_err(core_error)?;
        } else {
            engine
                .register_engine_writable(buffer, info)
                .map_err(core_error)?;
        }
    }
    println!("times in microseconds: median/p95/max");
    let mut right = true;
    for scene in scenes(size) {
        in_memory(&scene, size)?;
        let shown = run_scene(&mut engine, &scene, frames)?;
        right &= check(&mut engine, &scene, shown)?;
        if hold > 0 {
            println!("HOLD {} {hold} s", scene.name);
            std::thread::sleep(Duration::from_secs(hold));
        }
    }
    Ok(right)
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => {
            println!("VERDICT blend_bench: PASS (software blend, not hardware composition)");
            ExitCode::SUCCESS
        }
        Ok(false) => {
            println!("VERDICT blend_bench: FAIL wrong pixels");
            ExitCode::FAILURE
        }
        Err(error) => {
            println!("VERDICT blend_bench: FAIL {error}");
            ExitCode::FAILURE
        }
    }
}
