//! The WP0 scenarios that docs/m1-imx95-test-plan.md §10 marks "Later":
//!
//! - `video-ui`: an NV12 layer on a plane that takes YCbCr, under an ARGB
//!   UI layer, committed and shown (the `nv12` combos are `TEST_ONLY`
//!   only). If no plane of the output lists NV12 the engine refuses the
//!   frame whole; the UI is then shown without the video and the scenario
//!   is BLOCKED.
//! - `priority-hold`: a priority layer (SoW 6.7) stays on its plane, its
//!   buffer untouched, while the application layers change; then frames
//!   that cannot keep it are refused whole, not shown without it, and the
//!   screen keeps what it showed. The core has no priority flag: a
//!   priority layer is the top layer of every frame, and a frame maps onto
//!   planes completely or is rejected (see the planner table tests in
//!   crates/composition-fake/tests/planner.rs).
//! - `producer-crash`: a producer process whose buffer is on a plane is
//!   killed with SIGKILL (SoW §7, stale producers). The kernel keeps the
//!   buffer alive through the harness's import, the engine knows nothing
//!   of processes: the stale picture stays until the harness, as the
//!   engine's client, applies its fallback (a placeholder in the layer's
//!   place). Only then is the stale buffer released, and only then can it
//!   be unregistered. A new producer is started and must be shown again.
//!   This is neither `revoke` (lease loss) nor A3 of
//!   docs/board-scenarios.md (the harness itself killed).
//!
//! Each prints the usual records (`step` with `expect` per picture, `plan`,
//! `assign`, `commit`, `frame`, a `*_result` record, `resources`) and
//! returns an [`Outcome`].

use std::collections::{HashMap, HashSet};
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use composition_core::limits::MAX_LAYERS;
use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, DisplayEvent, Layer, Modifier, PixelFormat, Plan,
    PlaneCaps, PlaneKind, Rect, Size,
};
use composition_drm::DmabufPlane;

use crate::draw::{Op, Palette};
use crate::producer::{self, Message, PROBLEMS, REPLY_TIMEOUT};
use crate::record::{list, Record};
use crate::scenarios::{print_resources, Outcome};
use crate::session::{
    describe, fourcc, kind_name, planes_of, Options, ProducerMode, Session, Shown, LATCH_TIMEOUT,
};
use crate::source::Source;
use crate::stats::{micros, Usage};
use crate::wire;

type Scenario = fn(&Options) -> Result<Outcome, String>;

/// The scenarios of this module, for the scenario table: name, entry and
/// help text (continuation lines indented to the help column).
pub const SCENARIOS: [(&str, Scenario, &str); 3] = [
    (
        "video-ui",
        video_ui,
        "NV12 video layer on a YCbCr plane under an ARGB UI layer, committed for\n\
         \x20                 --frames frames and held; BLOCKED if no plane takes NV12",
    ),
    (
        "priority-hold",
        priority_hold,
        "priority layer on top kept on its plane for --frames frames while the\n\
         \x20                 application layers change; frames that cannot keep it refused",
    ),
    (
        "producer-crash",
        producer_crash,
        "SIGKILL the producer of a shown buffer: stale picture, fallback, release,\n\
         \x20                 then a new producer shown again (--frames before and after)",
    ),
];

/// The help section of these scenarios, one entry per scenario.
#[cfg(test)]
pub fn help() -> String {
    let mut text = String::from("WP0 scenarios (not run by all):\n");
    for (name, _, help) in SCENARIOS {
        text.push_str(&format!("  {name:<16}{help}\n"));
    }
    text
}

/// Default frame count of `video-ui`.
pub const VIDEO_UI_FRAMES: u32 = 120;
/// Default frame count of `priority-hold`, before the refused frames.
pub const PRIORITY_HOLD_FRAMES: u32 = 120;
/// Default frame count of `producer-crash`, before the kill and after the
/// restart each.
pub const PRODUCER_CRASH_FRAMES: u32 = 60;

/// The z-order of the priority layer: above every application layer.
const PRIORITY_Z: i32 = 100;
/// Frames between two background switches in `priority-hold`.
const BACKGROUND_PERIOD: u32 = 30;
/// Buffer ids of `producer-crash`'s own producers: far above the ids the
/// session hands out (it counts from 1), one block of 256 per generation.
const CRASH_ID_BASE: u32 = 0x7000_0000;

const XRGB: PixelFormat = PixelFormat::XRGB8888;
const ARGB: PixelFormat = PixelFormat::ARGB8888;

/// NV12 colours (Y, Cb, Cr; BT.601 limited range) of the video frames:
/// red, green, blue. The harness does not set `COLOR_ENCODING` /
/// `COLOR_RANGE` (the backend is outside this module), so the planes keep
/// their default, BT.709 limited on both i.MX95 and vc4: the hues shift a
/// little but stay clearly red, green and blue. (BT.709 full range would
/// be refused on i.MX95; limited range is never full.) The last frame shown is always the first, red.
const VIDEO_COLOURS: [(u8, u8, u8); 3] = [(81, 90, 240), (145, 54, 34), (41, 240, 110)];

fn whole(size: Size) -> Rect {
    Rect::new(0, 0, size.width, size.height)
}

fn at(x: u32, y: u32, size: Size) -> Rect {
    Rect::new(x as i32, y as i32, size.width, size.height)
}

fn fill(rect: Rect, colour: u32) -> Op {
    Op::Fill { rect, colour }
}

fn border(size: Size, colour: u32) -> Op {
    Op::Border {
        rect: whole(size),
        thickness: 8,
        colour,
    }
}

/// A buffer of `size` filled with `fill_colour`, framed with `edge`.
fn framed(
    s: &mut Session,
    layer: usize,
    size: Size,
    format: PixelFormat,
    fill_colour: u32,
    edge: u32,
) -> Result<BufferId, String> {
    s.dumb(
        layer,
        size,
        format,
        &[fill(whole(size), fill_colour), border(size, edge)],
    )
}

/// The frame count asked for, or the scenario's default; at least 2.
fn frames_or(o: &Options, default: u32) -> u32 {
    o.frames.unwrap_or(default).max(2)
}

/// An outcome from the failures found.
fn outcome(failures: &[String], ok: String) -> Outcome {
    Outcome {
        pass: failures.is_empty(),
        reason: if failures.is_empty() {
            ok
        } else {
            failures.join("; ")
        },
        stopped: crate::stop::requested(),
        blocked: false,
    }
}

fn step(label: &str, expect: &str) -> Record {
    Record::new("step")
        .field("label", label)
        .field("expect", expect)
}

fn print_commit(label: &str, shown: &Shown) {
    Record::new("commit")
        .field("step", label)
        .field("submission", shown.submission.0)
        .field("validate_us", shown.validate_us)
        .field("commit_us", shown.commit_us)
        .field("latency_us", shown.latency_us)
        .emit();
}

/// The plane of `layer` in `plan`.
fn plane_of(plan: &Plan, layer: usize) -> Option<u32> {
    plan.assignments()
        .iter()
        .find(|a| a.layer == layer)
        .map(|a| a.plane.0)
}

/// Each layer on its own plane, stacked in z-order. Returns the failures.
fn check_distinct_and_order(label: &str, layers: &[Layer], plan: &Plan) -> Vec<String> {
    let mut failures = Vec::new();
    let assignments = plan.assignments();
    if assignments.len() != layers.len() {
        failures.push(format!(
            "{label}: {} of {} layers on planes",
            assignments.len(),
            layers.len()
        ));
    }
    let mut planes = planes_of(plan);
    planes.sort_unstable();
    planes.dedup();
    if planes.len() != assignments.len() {
        failures.push(format!("{label}: layers share a plane"));
    }
    for a in assignments {
        for b in assignments {
            let (la, lb) = (&layers[a.layer], &layers[b.layer]);
            if la.z_order < lb.z_order && a.zpos >= b.zpos {
                failures.push(format!(
                    "{label}: layer {} (z {}) not below layer {} (z {})",
                    a.layer, la.z_order, b.layer, lb.z_order
                ));
            }
        }
    }
    failures
}

fn event_text(events: &[DisplayEvent]) -> String {
    list(events.iter().map(|e| format!("{e:?}").replace(' ', "")))
}

// ---------------------------------------------------------------------------
// Release order, as the harness sees it.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Life {
    Submitted(u64),
    Latched(u64),
    Dropped,
    Idle,
}

/// Follows the buffers through submissions and events and counts what
/// SoW §7 forbids: a release of a buffer that a pending frame uses or that
/// no later frame has replaced on screen.
#[derive(Default)]
struct Releases {
    life: HashMap<BufferId, Life>,
    latest_presented: u64,
    released: HashMap<BufferId, u32>,
    violations: Vec<String>,
}

impl Releases {
    /// `buffers` were committed in `submission`.
    fn submitted(&mut self, submission: u64, buffers: &[BufferId]) {
        for buffer in buffers {
            self.life.insert(*buffer, Life::Submitted(submission));
        }
    }

    fn event(&mut self, event: &DisplayEvent) {
        match *event {
            DisplayEvent::Presented { submission, .. } => {
                let s = submission.0;
                self.latest_presented = self.latest_presented.max(s);
                for life in self.life.values_mut() {
                    if *life == Life::Submitted(s) {
                        *life = Life::Latched(s);
                    }
                }
            }
            DisplayEvent::Dropped { submission, .. } => {
                for life in self.life.values_mut() {
                    if *life == Life::Submitted(submission.0) {
                        *life = Life::Dropped;
                    }
                }
            }
            DisplayEvent::Released { buffer } => {
                *self.released.entry(buffer).or_default() += 1;
                match self.life.get(&buffer).copied() {
                    Some(Life::Latched(s)) if s < self.latest_presented => {
                        self.life.insert(buffer, Life::Idle);
                    }
                    Some(Life::Dropped) => {
                        self.life.insert(buffer, Life::Idle);
                    }
                    life => self.violations.push(format!(
                        "buffer {} released while {life:?} (latest presented {})",
                        buffer.0, self.latest_presented
                    )),
                }
            }
            _ => {}
        }
    }

    fn events(&mut self, events: &[DisplayEvent]) {
        for event in events {
            self.event(event);
        }
    }

    fn released(&self, buffer: BufferId) -> u32 {
        self.released.get(&buffer).copied().unwrap_or(0)
    }
}

/// Presents `layers`, follows the events, prints the plan once per label.
fn show(
    s: &mut Session,
    label: &str,
    layers: &[Layer],
    releases: &mut Releases,
    print: bool,
) -> Result<Shown, String> {
    let shown = s.present(layers)?;
    let buffers: Vec<BufferId> = layers.iter().map(|l| l.buffer).collect();
    releases.submitted(shown.submission.0, &buffers);
    releases.events(&shown.events);
    if print {
        s.print_plan(label, layers, &shown.plan);
        print_commit(label, &shown);
    }
    Ok(shown)
}

// ---------------------------------------------------------------------------
// video-ui
// ---------------------------------------------------------------------------

/// Planes that list linear NV12.
fn yuv_planes(planes: &[PlaneCaps]) -> Vec<u32> {
    planes
        .iter()
        .filter(|p| {
            p.formats
                .iter()
                .any(|f| f.format == PixelFormat::NV12 && f.modifier == Modifier::LINEAR)
        })
        .map(|p| p.id.0)
        .collect()
}

/// What `video-ui` could do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VideoCase {
    /// An arrangement with the video was accepted and committed.
    Committed,
    /// No plane of the output lists NV12: the frame is refused whole.
    NoYuvPlane,
    /// No NV12 buffer could be made here.
    NoBuffer,
    /// A plane lists NV12, but every arrangement was refused.
    Refused,
}

fn video_case(yuv_planes: usize, buffers: usize, accepted: bool) -> VideoCase {
    match (accepted, buffers, yuv_planes) {
        (true, _, _) => VideoCase::Committed,
        (false, 0, _) => VideoCase::NoBuffer,
        (false, _, 0) => VideoCase::NoYuvPlane,
        _ => VideoCase::Refused,
    }
}

/// Which NV12 buffer each video frame shows: cycling, ending on the first.
fn video_schedule(frames: u32, buffers: usize) -> Vec<usize> {
    let buffers = buffers.max(1);
    let mut schedule: Vec<usize> = (0..frames as usize).map(|n| n % buffers).collect();
    if schedule.last().is_some_and(|&last| last != 0) {
        schedule.push(0);
    }
    schedule
}

/// What `video-ui` found once the video was shown.
#[derive(Debug, Default)]
struct VideoFacts {
    frames: usize,
    presented: usize,
    video_planes: Vec<u32>,
    ui_planes: Vec<u32>,
    video_kind: Option<PlaneKind>,
    video_plane_lists_nv12: bool,
    ui_not_scanning: u32,
    ui_released: u32,
    violations: usize,
}

impl VideoFacts {
    fn failures(&self) -> Vec<String> {
        let mut failures = Vec::new();
        if self.presented != self.frames {
            failures.push(format!(
                "{} of {} video frames presented",
                self.presented, self.frames
            ));
        }
        let changes = |planes: &[u32]| planes.windows(2).filter(|w| w[0] != w[1]).count();
        if changes(&self.video_planes) > 0 {
            failures.push(format!(
                "video moved between planes {}",
                list(&self.video_planes)
            ));
        }
        if changes(&self.ui_planes) > 0 {
            failures.push(format!("UI moved between planes {}", list(&self.ui_planes)));
        }
        if !self.video_plane_lists_nv12 {
            failures.push("video on a plane that does not list NV12".into());
        }
        if self.ui_not_scanning > 0 {
            failures.push(format!(
                "UI buffer not scanning after {} frames",
                self.ui_not_scanning
            ));
        }
        if self.ui_released > 0 {
            failures.push(format!("UI buffer released {} times", self.ui_released));
        }
        if self.violations > 0 {
            failures.push(format!("{} release order violations", self.violations));
        }
        failures
    }
}

/// Geometry of the NV12 video rectangle on an output of `size`: about half
/// the output, at the quarter point.
///
/// Rules, from `docs/imx95-yuv-planes-source.md` (DPU: even source width,
/// height, x and y; chroma base a multiple of 8; even chroma pitch) and
/// `docs/bcm2712-yuv-planes-source.md` (vc4: linear NV12, even width and
/// height):
/// - width is even, so the luma pitch (the chroma pitch is the same
///   value) stays even on drivers that do not round it up;
/// - height is a multiple of 8, so the chroma plane offset `pitch * height`
///   that `Session::nv12` uses is a multiple of 8 whatever pitch the
///   driver picks (and so even);
/// - the source rectangle is the whole buffer, at x = y = 0, hence even;
/// - the position is rounded down to even, which no rule asks for but
///   keeps 4:2:0 chroma sites on whole destination pixels.
fn video_geometry(output: Size) -> (Size, Rect) {
    let size = Size::new((output.width / 2) & !1, (output.height / 2) & !7);
    let rect = Rect::new(
        ((output.width / 4) & !1) as i32,
        ((output.height / 4) & !1) as i32,
        size.width,
        size.height,
    );
    (size, rect)
}

/// The UI: transparent, a white bar at the top, a dark grey bar at the
/// bottom and a yellow square over the upper left corner of the video.
fn ui_ops(p: Palette, size: Size, video_at: Rect) -> Vec<Op> {
    let bar = (size.height / 10).max(8);
    let square = (size.height / 8).max(16);
    vec![
        fill(whole(size), 0),
        fill(Rect::new(0, 0, size.width, bar), p.white),
        fill(
            Rect::new(0, (size.height - bar) as i32, size.width, bar),
            0xFF20_2020,
        ),
        fill(
            Rect::new(
                video_at.x - (square / 2) as i32,
                video_at.y - (square / 2) as i32,
                square,
                square,
            ),
            p.yellow,
        ),
    ]
}

/// `video-ui`: NV12 video under an ARGB UI, committed and shown.
pub fn video_ui(o: &Options) -> Result<Outcome, String> {
    let mut s = Session::open(o, "video-ui")?;
    let p = s.palette;
    let usage = Usage::now();
    let frames = frames_or(o, VIDEO_UI_FRAMES);
    let size = s.size;
    let planes = s.planes_on_output();
    let nv12_planes = yuv_planes(&planes);
    let (video_size, video_at) = video_geometry(size);

    let bg = framed(&mut s, 0, size, XRGB, p.blue, p.white)?;
    let ui = s.dumb(2, size, ARGB, &ui_ops(p, size, video_at))?;
    let mut videos = Vec::new();
    let mut alloc_error = None;
    for yuv in VIDEO_COLOURS {
        match s.nv12(video_size, yuv) {
            Ok(id) => videos.push(id),
            Err(error) => {
                alloc_error = Some(error);
                break;
            }
        }
    }
    Record::new("video_setup")
        .field("yuv_planes", list(&nv12_planes))
        .field("video_buffers", list(videos.iter().map(|b| b.0)))
        .field_opt("alloc_error", alloc_error.as_ref())
        .field(
            "video_size",
            format!("{}x{}", video_size.width, video_size.height),
        )
        .emit();

    let ui_layer = |z| Layer {
        blend: BlendMode::Premultiplied,
        ..Layer::new(ui, whole(size), whole(size), z)
    };
    // The arrangements tried, most planes first; the video is always the
    // second layer from the top, under the UI.
    let candidates: Vec<(&str, Vec<Layer>)> = match videos.first() {
        Some(&video) => vec![
            (
                "video-ui",
                vec![
                    Layer::new(bg, whole(size), whole(size), 0),
                    Layer::new(video, whole(video_size), video_at, 1),
                    ui_layer(2),
                ],
            ),
            (
                "video-ui-no-background",
                vec![
                    Layer::new(video, whole(video_size), video_at, 0),
                    ui_layer(1),
                ],
            ),
        ],
        None => Vec::new(),
    };
    let mut chosen = None;
    for (name, layers) in &candidates {
        s.tick();
        let validated = s.engine.validate(&s.frame(layers));
        let record = Record::new("candidate")
            .field("name", name)
            .field("layers", layers.len());
        match validated {
            Ok(plan) => {
                record
                    .field("result", "accept")
                    .field("planes", list(planes_of(&plan)))
                    .emit();
                chosen = Some((*name, layers.clone()));
                break;
            }
            Err(error) => record
                .field("result", "refuse")
                .field("error", describe(&error))
                .emit(),
        }
    }
    let case = video_case(nv12_planes.len(), videos.len(), chosen.is_some());

    let Some((name, base)) = chosen else {
        // The engine has no fallback of its own: the frame is refused whole
        // and nothing changes on screen. The client's fallback is the UI
        // without the video.
        let layers = [Layer::new(bg, whole(size), whole(size), 0), ui_layer(1)];
        step(
            "video-fallback",
            "blue background with white edge, white bar at the top, dark grey bar at the \
             bottom, yellow square; no video rectangle",
        )
        .emit();
        let mut releases = Releases::default();
        show(&mut s, "video-fallback", &layers, &mut releases, true)?;
        Record::new("video_result")
            .field("case", format!("{case:?}"))
            .field("frames", 0)
            .field("fallback", "ui-without-video")
            .emit();
        s.hold("video-fallback", o.seconds)?;
        print_resources("video-ui", &usage);
        let why = match case {
            VideoCase::NoBuffer => format!(
                "no NV12 buffer could be made ({})",
                alloc_error.unwrap_or_default()
            ),
            VideoCase::NoYuvPlane => "no plane of the output lists NV12".into(),
            _ => format!(
                "planes {} list NV12 but every arrangement was refused",
                list(&nv12_planes)
            ),
        };
        if case == VideoCase::Refused {
            return Ok(outcome(&[why], String::new()));
        }
        return Ok(Outcome::blocked(format!(
            "{why}: the engine refused the frame whole; UI shown without the video"
        )));
    };

    let video_index = base.len() - 2;
    let ui_index = base.len() - 1;
    step(
        "video-ui",
        "the video's colour cycles red, green, blue under the UI",
    )
    .field("frames", frames)
    .field("arrangement", name)
    .emit();
    let schedule = video_schedule(frames, videos.len());
    let mut facts = VideoFacts {
        frames: schedule.len(),
        ..VideoFacts::default()
    };
    let mut releases = Releases::default();
    let mut failures = Vec::new();
    for (n, &v) in schedule.iter().enumerate() {
        let mut layers = base.clone();
        layers[video_index].buffer = videos[v];
        let last = n + 1 == schedule.len();
        if last {
            step(
                "video-ui-hold",
                "blue background with white edge, red video rectangle in the middle, white \
                 bar at the top, dark grey bar at the bottom, yellow square over the video's \
                 upper left corner",
            )
            .emit();
        }
        let label = if last { "video-ui-hold" } else { "video-ui" };
        let shown = match show(&mut s, label, &layers, &mut releases, n == 0 || last) {
            Ok(shown) => shown,
            Err(error) => {
                failures.push(format!("frame {n}: {error}"));
                break;
            }
        };
        facts.presented += 1;
        if n == 0 {
            failures.extend(check_distinct_and_order(label, &layers, &shown.plan));
        }
        let (vp, up) = (
            plane_of(&shown.plan, video_index),
            plane_of(&shown.plan, ui_index),
        );
        if let Some(vp) = vp {
            facts.video_planes.push(vp);
            let caps = planes.iter().find(|p| p.id.0 == vp);
            facts.video_kind = caps.map(|p| p.kind);
            facts.video_plane_lists_nv12 = nv12_planes.contains(&vp);
        }
        if let Some(up) = up {
            facts.ui_planes.push(up);
        }
        if s.engine.buffer_state(ui) != Some(BufferState::Scanning) {
            facts.ui_not_scanning += 1;
        }
        Record::new("frame")
            .field("n", n)
            .field("submission", shown.submission.0)
            .field("video_buffer", videos[v].0)
            .field_opt("video_plane", vp)
            .field_opt("ui_plane", up)
            .field("validate_us", shown.validate_us)
            .field("latency_us", shown.latency_us)
            .emit();
    }
    let events = s.hold("video-ui-hold", o.seconds)?;
    releases.events(&events);
    facts.ui_released = releases.released(ui);
    facts.violations = releases.violations.len();
    for violation in releases.violations.iter().take(16) {
        Record::new("violation").field("what", violation).emit();
    }
    Record::new("video_result")
        .field("case", format!("{case:?}"))
        .field("arrangement", name)
        .field("frames", facts.frames)
        .field("presented", facts.presented)
        .field("video_plane", list(facts.video_planes.first()))
        .field("video_plane_kind", facts.video_kind.map_or("-", kind_name))
        .field("ui_plane", list(facts.ui_planes.first()))
        .field("ui_released", facts.ui_released)
        .field(
            "video_released",
            list(videos.iter().map(|b| releases.released(*b))),
        )
        .field("order_violations", facts.violations)
        .emit();
    print_resources("video-ui", &usage);
    failures.extend(facts.failures());
    Ok(outcome(
        &failures,
        format!(
            "{} NV12 frames on {} plane {} under the ARGB UI on plane {} ({name})",
            facts.presented,
            facts.video_kind.map_or("?", kind_name),
            list(facts.video_planes.first()),
            list(facts.ui_planes.first()),
        ),
    ))
}

// ---------------------------------------------------------------------------
// priority-hold
// ---------------------------------------------------------------------------

/// Frame `n` of `frames` of `priority-hold`: which background is shown and
/// where the moving application box starts, within `span`.
fn priority_schedule(n: u32, frames: u32, span: u32) -> (usize, u32) {
    let background = ((n / BACKGROUND_PERIOD) % 2) as usize;
    let x = (u64::from(span) * u64::from(n) / u64::from(frames.max(2) - 1)) as u32;
    (background, x.min(span))
}

/// How many layers a frame needs to have more layers than the output has
/// planes, if the core takes that many.
fn beyond_planes(plane_count: usize) -> Option<usize> {
    let count = plane_count + 1;
    (count <= MAX_LAYERS).then_some(count)
}

/// One frame that cannot keep the priority layer.
#[derive(Debug, Default, Clone)]
struct Refusal {
    name: String,
    /// The engine refused the frame.
    refused: bool,
    /// The engine accepted it without a plane for the priority layer.
    priority_dropped: bool,
    /// Nothing changed on screen and no event came.
    screen_kept: bool,
}

#[derive(Debug, Default)]
struct HoldFacts {
    frames: u32,
    presented: u32,
    priority_planes: Vec<u32>,
    priority_not_scanning: u32,
    priority_released: u32,
    priority_changed: bool,
    app_changes: u32,
    refusals: Vec<Refusal>,
    after_plane: Option<u32>,
    violations: usize,
}

impl HoldFacts {
    fn failures(&self) -> Vec<String> {
        let mut failures = Vec::new();
        if self.presented != self.frames {
            failures.push(format!(
                "{} of {} frames presented",
                self.presented, self.frames
            ));
        }
        let first = self.priority_planes.first().copied();
        if first.is_none() {
            failures.push("priority layer never on a plane".into());
        }
        if self.priority_planes.len() as u32 != self.presented {
            failures.push(format!(
                "priority layer on a plane in {} of {} frames",
                self.priority_planes.len(),
                self.presented
            ));
        }
        if self.priority_planes.iter().any(|p| Some(*p) != first) {
            failures.push(format!(
                "priority layer moved between planes {}",
                list(&self.priority_planes)
            ));
        }
        if self.priority_not_scanning > 0 {
            failures.push(format!(
                "priority buffer not scanning after {} frames",
                self.priority_not_scanning
            ));
        }
        if self.priority_released > 0 {
            failures.push(format!(
                "priority buffer released {} times",
                self.priority_released
            ));
        }
        if self.priority_changed {
            failures.push("priority buffer content changed".into());
        }
        if self.app_changes == 0 {
            failures.push("the application layers never changed".into());
        }
        if self.refusals.is_empty() {
            failures.push("no frame that cannot keep the priority layer was tried".into());
        }
        for r in &self.refusals {
            if r.priority_dropped {
                failures.push(format!("{}: accepted without the priority layer", r.name));
            } else if !r.refused {
                failures.push(format!("{}: accepted, expected a refusal", r.name));
            }
            if !r.screen_kept {
                failures.push(format!("{}: the screen changed after the refusal", r.name));
            }
        }
        if self.after_plane != first {
            failures.push(format!(
                "after the refusals the priority layer is on plane {}, was {}",
                list(self.after_plane),
                list(first)
            ));
        }
        if self.violations > 0 {
            failures.push(format!("{} release order violations", self.violations));
        }
        failures
    }
}

/// `priority-hold`: the priority layer is kept, or the frame is refused.
pub fn priority_hold(o: &Options) -> Result<Outcome, String> {
    let mut s = Session::open(o, "priority-hold")?;
    let p = s.palette;
    let usage = Usage::now();
    let frames = frames_or(o, PRIORITY_HOLD_FRAMES);
    let size = s.size;
    let (w, h) = (size.width, size.height);
    let plane_count = s.planes_on_output().len();
    let backgrounds = [
        framed(&mut s, 0, size, XRGB, p.blue, p.white)?,
        framed(&mut s, 0, size, XRGB, p.grey, p.white)?,
    ];
    let box_size = Size::new((w / 4).max(16), (h / 4).max(16));
    let app_box = framed(&mut s, 1, box_size, XRGB, p.yellow, p.black)?;
    let tell_size = Size::new((w / 5).max(16), (h / 6).max(16));
    let priority = s.dumb(
        2,
        tell_size,
        ARGB,
        &[fill(whole(tell_size), p.red), border(tell_size, p.white)],
    )?;
    let tell_at = at(w - tell_size.width - w / 32, h / 32, tell_size);
    let priority_layer = Layer {
        blend: BlendMode::Premultiplied,
        ..Layer::new(priority, whole(tell_size), tell_at, PRIORITY_Z)
    };
    let before = s.checksum(priority)?;
    let span = w.saturating_sub(box_size.width);
    let box_y = (h - box_size.height) / 2;
    let app_layers = |background: usize, x: u32| {
        [
            Layer::new(backgrounds[background], whole(size), whole(size), 0),
            Layer::new(app_box, whole(box_size), at(x, box_y, box_size), 1),
        ]
    };
    step(
        "priority-hold",
        "yellow rectangle moves left to right over a background that switches between blue \
         and grey; a red tell-tale with white edge stays still in the upper right corner",
    )
    .field("frames", frames)
    .field("priority_layer", 2)
    .field("priority_z", PRIORITY_Z)
    .field(
        "priority_model",
        "top layer of every frame; frames map onto planes completely or are refused",
    )
    .emit();

    let mut facts = HoldFacts {
        frames,
        ..HoldFacts::default()
    };
    let mut releases = Releases::default();
    let mut last_app = None;
    let mut last_layers = Vec::new();
    for n in 0..frames {
        let (background, x) = priority_schedule(n, frames, span);
        let [bg_layer, box_layer] = app_layers(background, x);
        let layers = [bg_layer, box_layer, priority_layer];
        if last_app.is_some_and(|last| last != (background, x)) {
            facts.app_changes += 1;
        }
        last_app = Some((background, x));
        let shown = show(&mut s, "priority-hold", &layers, &mut releases, n == 0)?;
        facts.presented += 1;
        let pp = plane_of(&shown.plan, 2);
        if let Some(pp) = pp {
            facts.priority_planes.push(pp);
        }
        if s.engine.buffer_state(priority) != Some(BufferState::Scanning) {
            facts.priority_not_scanning += 1;
        }
        Record::new("frame")
            .field("n", n)
            .field("submission", shown.submission.0)
            .field("background_buffer", backgrounds[background].0)
            .field("box_x", x)
            .field_opt("background_plane", plane_of(&shown.plan, 0))
            .field_opt("box_plane", plane_of(&shown.plan, 1))
            .field_opt("priority_plane", pp)
            .field("latency_us", shown.latency_us)
            .emit();
        last_layers = layers.to_vec();
    }

    // Frames that cannot keep the priority layer: more layers than planes,
    // and the priority layer in a format no plane lists.
    let mut tries: Vec<(String, Vec<Layer>)> = Vec::new();
    if let Some(count) = beyond_planes(plane_count) {
        let small = Size::new((w / 8).max(16), (h / 8).max(16));
        let mut layers = vec![last_layers[0], last_layers[1]];
        for i in 0..count.saturating_sub(3) {
            let extra = framed(&mut s, 1, small, XRGB, p.green, p.white)?;
            let x = (small.width + 8) * (i as u32 % 6);
            let y = h - small.height - (small.height + 8) * (i as u32 / 6);
            layers.push(Layer::new(
                extra,
                whole(small),
                at(x, y, small),
                2 + i as i32,
            ));
        }
        layers.push(priority_layer);
        tries.push((
            format!("{count}-layers-beyond-{plane_count}-planes"),
            layers,
        ));
    }
    let listed = |format: PixelFormat| {
        s.planes_on_output()
            .iter()
            .any(|p| p.formats.iter().any(|f| f.format == format))
    };
    let odd_format = [
        PixelFormat::RGB565,
        PixelFormat::XBGR8888,
        PixelFormat::ABGR8888,
    ]
    .into_iter()
    .find(|f| !listed(*f))
    .unwrap_or(PixelFormat::fourcc(b"HWLX"));
    // The planner refuses it before anything reaches the device, so the
    // buffer needs no memory.
    let odd = s.register_only(BufferInfo {
        size: tell_size,
        format: odd_format,
        modifier: Modifier::LINEAR,
    })?;
    tries.push((
        format!("priority-in-{}", fourcc(odd_format)),
        vec![
            last_layers[0],
            last_layers[1],
            Layer {
                buffer: odd,
                ..priority_layer
            },
        ],
    ));
    step(
        "priority-refused",
        "nothing changes: the last picture with the red tell-tale stays",
    )
    .emit();
    let shown_buffers: Vec<BufferId> = last_layers.iter().map(|l| l.buffer).collect();
    for (name, layers) in &tries {
        let states = |s: &Session| -> Vec<Option<BufferState>> {
            shown_buffers
                .iter()
                .map(|b| s.engine.buffer_state(*b))
                .collect()
        };
        let before_states = states(&s);
        s.tick();
        let validated = s.engine.validate(&s.frame(layers));
        s.wait(Duration::from_millis(50))?;
        let events = s.drain()?;
        releases.events(&events);
        let priority_index = layers.len() - 1;
        let mut refusal = Refusal {
            name: name.clone(),
            screen_kept: events.is_empty() && states(&s) == before_states,
            ..Refusal::default()
        };
        let mut record = Record::new("refusal")
            .field("name", name)
            .field("layers", layers.len());
        match &validated {
            Err(error) => {
                refusal.refused = true;
                record = record
                    .field("result", "refused")
                    .field("error", describe(error));
            }
            Ok(plan) => {
                refusal.priority_dropped = plane_of(plan, priority_index).is_none();
                record = record
                    .field("result", "accepted")
                    .field("planes", list(planes_of(plan)))
                    .field("priority_assigned", !refusal.priority_dropped);
            }
        }
        record
            .field("screen_kept", refusal.screen_kept)
            .field("events", event_text(&events))
            .emit();
        facts.refusals.push(refusal);
    }

    // The application goes on; the priority layer stays where it was.
    let [bg_layer, box_layer] = app_layers(0, span);
    let layers = [bg_layer, box_layer, priority_layer];
    step(
        "priority-kept",
        "blue background with white edge, yellow rectangle at the right edge in the middle, \
         red tell-tale with white edge in the upper right corner",
    )
    .emit();
    let shown = show(&mut s, "priority-kept", &layers, &mut releases, true)?;
    facts.after_plane = plane_of(&shown.plan, 2);
    let events = s.hold("priority-kept", o.seconds)?;
    releases.events(&events);
    let after = s.checksum(priority)?;
    facts.priority_changed = before != after;
    facts.priority_released = releases.released(priority);
    facts.violations = releases.violations.len();
    for violation in releases.violations.iter().take(16) {
        Record::new("violation").field("what", violation).emit();
    }
    Record::new("priority_result")
        .field("frames", facts.frames)
        .field("presented", facts.presented)
        .field("priority_plane", list(facts.priority_planes.first()))
        .field("priority_plane_after", list(facts.after_plane))
        .field("priority_released", facts.priority_released)
        .field("priority_checksum_before", format!("{before:016x}"))
        .field("priority_checksum_after", format!("{after:016x}"))
        .field("app_changes", facts.app_changes)
        .field(
            "refused",
            facts.refusals.iter().filter(|r| r.refused).count(),
        )
        .field("tried", facts.refusals.len())
        .field("planes_on_output", plane_count)
        .emit();
    print_resources("priority-hold", &usage);
    let failures = facts.failures();
    Ok(outcome(
        &failures,
        format!(
            "priority layer kept on plane {} over {} frames and {} application changes; \
             {} frames that could not keep it refused whole",
            list(facts.priority_planes.first()),
            facts.presented,
            facts.app_changes,
            facts.refusals.len()
        ),
    ))
}

// ---------------------------------------------------------------------------
// producer-crash
// ---------------------------------------------------------------------------

/// The device node the crashing producer opens: the producers' device, or
/// the device of the source.
fn producer_device(o: &Options) -> Result<PathBuf, String> {
    match (&o.producers, &o.source) {
        (ProducerMode::External { device }, _) => Ok(device.clone()),
        (_, Source::Master { device }) => Ok(device.clone()),
        (_, Source::KernelLease(request)) => Ok(request.device.clone()),
        (_, Source::Dlm { .. }) => Err(
            "producer-crash with --source dlm needs --producers external --device <PATH>".into(),
        ),
    }
}

/// Buffer `index` of producer generation `generation`.
fn crash_id(generation: u32, index: usize) -> BufferId {
    BufferId(CRASH_ID_BASE + (generation << 8) + index as u32)
}

/// One `drm-harness producer` process that this scenario starts, feeds
/// and may kill. Its buffers are imported into the session's engine.
struct Crashable {
    layer: usize,
    child: Child,
    socket: OwnedFd,
    buffers: Vec<BufferId>,
    lent: HashSet<BufferId>,
    alive: bool,
}

impl Crashable {
    fn spawn(device: &Path, layer: usize, generation: u32) -> Result<Self, String> {
        let (ours, theirs) = wire::seqpacket_pair().map_err(|e| format!("socketpair: {e}"))?;
        wire::set_receive_timeout(ours.as_fd(), REPLY_TIMEOUT)
            .map_err(|e| format!("socket timeout: {e}"))?;
        let exe = std::env::current_exe().map_err(|e| format!("own executable: {e}"))?;
        let child = Command::new(exe)
            .arg("producer")
            .arg("--device")
            .arg(device)
            .arg("--layer")
            .arg(layer.to_string())
            .stdin(Stdio::from(theirs))
            .spawn()
            .map_err(|e| format!("spawn producer: {e}"))?;
        Record::new("producer_spawned")
            .field("layer", layer)
            .field("generation", generation)
            .field("pid", child.id())
            .emit();
        Ok(Self {
            layer,
            child,
            socket: ours,
            buffers: Vec::new(),
            lent: HashSet::new(),
            alive: true,
        })
    }

    fn ask(&self, message: &Message) -> Result<(Message, Vec<OwnedFd>), String> {
        let layer = self.layer;
        producer::send(self.socket.as_fd(), message, None)
            .map_err(|e| format!("producer {layer}: send: {e}"))?;
        match producer::recv(self.socket.as_fd()) {
            Ok(Some((Message::Failed(text), _))) => Err(format!("producer {layer}: {text}")),
            Ok(Some(reply)) => Ok(reply),
            Ok(None) => Err(format!("producer {layer}: exited")),
            Err(e) => Err(format!("producer {layer}: receive: {e}")),
        }
    }

    fn owns(&self, buffer: BufferId) -> bool {
        self.buffers.contains(&buffer)
    }

    /// Has the producer allocate and draw `id`, imports it, marks it ready.
    fn alloc(
        &mut self,
        s: &mut Session,
        id: BufferId,
        size: Size,
        ops: &[Op],
    ) -> Result<(), String> {
        let info = BufferInfo {
            size,
            format: XRGB,
            modifier: Modifier::LINEAR,
        };
        let (reply, mut fds) = self.ask(&Message::Alloc {
            buffer: id.0,
            size,
            format: XRGB.0,
            ops: ops.to_vec(),
        })?;
        let (offset, pitch) = match reply {
            Message::Buffer {
                buffer,
                size: got,
                format,
                modifier,
                offset,
                pitch,
            } if buffer == id.0
                && fds.len() == 1
                && got == size
                && format == XRGB.0
                && modifier == Modifier::LINEAR.0 =>
            {
                (offset, pitch)
            }
            other => {
                return Err(format!(
                    "producer {}: unexpected reply to alloc ({other:?}, {} fds)",
                    self.layer,
                    fds.len()
                ))
            }
        };
        let fd = fds.remove(0);
        s.engine
            .backend_mut()
            .import_dmabuf(
                id,
                info,
                &[DmabufPlane {
                    fd: fd.as_fd(),
                    offset,
                    pitch,
                }],
            )
            .map_err(|e| format!("import buffer of producer {}: {e}", self.layer))?;
        s.engine
            .register_buffer(id, info)
            .map_err(|e| describe(&e))?;
        s.engine.finish_write(id).map_err(|e| describe(&e))?;
        self.buffers.push(id);
        self.lent.insert(id);
        Record::new("supplied")
            .field("layer", self.layer)
            .field("pid", self.child.id())
            .field("buffer", id.0)
            .field("pitch", pitch)
            .emit();
        Ok(())
    }

    /// Tells the producer the display no longer reads `buffer`.
    fn released(&mut self, buffer: BufferId) -> Result<(), String> {
        match self.ask(&Message::Released { buffer: buffer.0 })? {
            (Message::Ack { buffer: b }, _) if b == buffer.0 => {
                self.lent.remove(&buffer);
                Ok(())
            }
            (other, _) => Err(format!("unexpected reply to release: {other:?}")),
        }
    }

    /// Redraws an idle buffer: `begin_write`, the producer draws,
    /// `finish_write`. A buffer never shown since it was lent is handed
    /// back first, since the display never read it.
    fn draw(&mut self, s: &mut Session, buffer: BufferId, ops: &[Op]) -> Result<(), String> {
        s.engine
            .begin_write(buffer)
            .map_err(|e| format!("begin_write: {}", describe(&e)))?;
        if self.lent.contains(&buffer) {
            self.released(buffer)?;
        }
        match self.ask(&Message::Draw {
            buffer: buffer.0,
            ops: ops.to_vec(),
        })? {
            (Message::Drawn { buffer: b, .. }, _) if b == buffer.0 => {}
            (other, _) => return Err(format!("unexpected reply to draw: {other:?}")),
        }
        self.lent.insert(buffer);
        s.engine
            .finish_write(buffer)
            .map_err(|e| format!("finish_write: {}", describe(&e)))
    }

    /// SIGKILL, then reaps the process. Returns the signal that ended it.
    fn kill(&mut self) -> Result<Option<i32>, String> {
        self.child
            .kill()
            .map_err(|e| format!("kill producer: {e}"))?;
        let status = self
            .child
            .wait()
            .map_err(|e| format!("wait producer: {e}"))?;
        self.alive = false;
        Ok(status.signal())
    }

    /// Whether the producer's end of the socket is closed.
    fn socket_closed(&self) -> bool {
        matches!(producer::recv(self.socket.as_fd()), Ok(None))
    }

    /// Asks the producer to quit. Returns its refused requests and whether
    /// it ended cleanly.
    fn quit(&mut self) -> (u32, bool) {
        let _ = producer::send(self.socket.as_fd(), &Message::Quit, None);
        let mut record = Record::new("producer_exit")
            .field("layer", self.layer)
            .field("pid", self.child.id());
        let mut clean = true;
        let mut refused = 0;
        match producer::recv(self.socket.as_fd()) {
            Ok(Some((
                Message::Bye {
                    allocs,
                    draws,
                    releases,
                    refused: r,
                },
                _,
            ))) => {
                refused = r;
                record = record
                    .field("allocs", allocs)
                    .field("draws", draws)
                    .field("releases", releases)
                    .field("refused", r);
            }
            other => {
                clean = false;
                record = record.field("bye", format!("{other:?}"));
            }
        }
        match self.child.wait() {
            Ok(status) if status.success() => record = record.field("status", "ok"),
            Ok(status) => {
                clean = false;
                record = record.field("status", status);
            }
            Err(e) => {
                clean = false;
                record = record.field("status", e);
            }
        }
        self.alive = false;
        record.emit();
        (refused, clean)
    }
}

impl Drop for Crashable {
    fn drop(&mut self) {
        if self.alive {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

/// Takes the events, follows them, and passes releases of `producer`'s
/// buffers on while it lives. Returns the releases of its buffers that
/// were not passed on because it is dead.
fn absorb(
    events: &[DisplayEvent],
    releases: &mut Releases,
    producer: &mut Crashable,
) -> Result<u32, String> {
    releases.events(events);
    let mut not_passed = 0;
    for event in events {
        if let DisplayEvent::Released { buffer } = *event {
            if producer.owns(buffer) {
                if producer.alive {
                    producer.released(buffer)?;
                } else {
                    not_passed += 1;
                }
            }
        }
    }
    Ok(not_passed)
}

/// Waits until `buffer` is idle, following the events meanwhile.
fn wait_ready(
    s: &mut Session,
    buffer: BufferId,
    releases: &mut Releases,
    producer: &mut Crashable,
) -> Result<(), String> {
    let deadline = Instant::now() + LATCH_TIMEOUT;
    while s.engine.buffer_state(buffer) != Some(BufferState::Ready) {
        if Instant::now() >= deadline {
            return Err(format!(
                "buffer {} not released in time ({:?})",
                buffer.0,
                s.engine.buffer_state(buffer)
            ));
        }
        s.wait(LATCH_TIMEOUT / 10)?;
        let events = s.drain()?;
        absorb(&events, releases, producer)?;
    }
    Ok(())
}

/// A white band at frame `n` over `base`, for a buffer of `size`.
fn band_ops(white: u32, size: Size, base: u32, n: u32) -> Vec<Op> {
    let band_w = 32.min(size.width);
    let x = ((n * 8) % (size.width - band_w + 1)) as i32;
    vec![
        fill(whole(size), base),
        fill(Rect::new(x, 0, band_w, size.height), white),
    ]
}

/// Rotates the producer's buffers for `frames` frames over `bg`, the
/// buffers redrawn by the producer after their release. Returns the frames
/// presented.
#[allow(clippy::too_many_arguments)]
fn rotate_producer(
    s: &mut Session,
    label: &str,
    producer: &mut Crashable,
    releases: &mut Releases,
    bg: Layer,
    place: Rect,
    base: u32,
    frames: u32,
) -> Result<u32, String> {
    let white = s.palette.white;
    let size = Size::new(place.width, place.height);
    let k = producer.buffers.len();
    let mut presented = 0;
    for n in 0..frames {
        let id = producer.buffers[n as usize % k];
        wait_ready(s, id, releases, producer)?;
        producer.draw(s, id, &band_ops(white, size, base, n))?;
        let layers = [bg, Layer::new(id, whole(size), place, 1)];
        let shown = s.present(&layers)?;
        releases.submitted(shown.submission.0, &[bg.buffer, id]);
        absorb(&shown.events, releases, producer)?;
        if n == 0 {
            s.print_plan(label, &layers, &shown.plan);
            print_commit(label, &shown);
        }
        presented += 1;
        Record::new("frame")
            .field("step", label)
            .field("n", n)
            .field("submission", shown.submission.0)
            .field("buffer", id.0)
            .field_opt("plane", plane_of(&shown.plan, 1))
            .field("latency_us", shown.latency_us)
            .emit();
    }
    Ok(presented)
}

#[derive(Debug, Default)]
struct CrashFacts {
    frames: u32,
    presented_before: u32,
    on_screen_at_kill: usize,
    kill_signal: Option<i32>,
    socket_closed: bool,
    unregister_while_scanning_refused: bool,
    stale_still_scanning: bool,
    released_while_stale: u32,
    stale_released_after_fallback: u32,
    released_not_passed_on: u32,
    cleanup_failures: u32,
    presented_after: u32,
    recovered_shown: bool,
    violations: usize,
    restarted_refused: u32,
    restarted_clean: bool,
}

impl CrashFacts {
    fn failures(&self) -> Vec<String> {
        let mut failures = Vec::new();
        if self.presented_before != self.frames {
            failures.push(format!(
                "{} of {} frames presented before the kill",
                self.presented_before, self.frames
            ));
        }
        if self.on_screen_at_kill != 1 {
            failures.push(format!(
                "{} of the producer's buffers on screen at the kill, expected 1",
                self.on_screen_at_kill
            ));
        }
        if self.kill_signal != Some(9) {
            failures.push(format!(
                "producer ended by signal {:?}, expected 9 (SIGKILL)",
                self.kill_signal
            ));
        }
        if !self.socket_closed {
            failures.push("the dead producer's socket did not report its end".into());
        }
        if !self.unregister_while_scanning_refused {
            failures.push("the engine let the shown stale buffer be unregistered".into());
        }
        if !self.stale_still_scanning {
            failures.push("the stale buffer left the screen before the fallback".into());
        }
        if self.released_while_stale > 0 {
            failures.push(format!(
                "{} releases of the dead producer's buffers before the fallback",
                self.released_while_stale
            ));
        }
        if self.stale_released_after_fallback != 1 {
            failures.push(format!(
                "stale buffer released {} times after the fallback, expected once",
                self.stale_released_after_fallback
            ));
        }
        if self.cleanup_failures > 0 {
            failures.push(format!(
                "{} of the dead producer's buffers could not be removed",
                self.cleanup_failures
            ));
        }
        if self.presented_after != self.frames || !self.recovered_shown {
            failures.push(format!(
                "{} of {} frames of the restarted producer presented{}",
                self.presented_after,
                self.frames,
                if self.recovered_shown {
                    ""
                } else {
                    ", the recovered picture not shown"
                }
            ));
        }
        if self.violations > 0 {
            failures.push(format!("{} release order violations", self.violations));
        }
        if self.restarted_refused > 0 || !self.restarted_clean {
            failures.push(format!(
                "restarted producer: {} refused requests{}",
                self.restarted_refused,
                if self.restarted_clean {
                    ""
                } else {
                    ", unclean exit"
                }
            ));
        }
        failures
    }
}

/// `producer-crash`: a producer dies while its buffer is on a plane.
pub fn producer_crash(o: &Options) -> Result<Outcome, String> {
    let device = producer_device(o)?;
    let mut s = Session::open(o, "producer-crash")?;
    let p = s.palette;
    let usage = Usage::now();
    let frames = frames_or(o, PRODUCER_CRASH_FRAMES);
    let k = o.buffers as usize;
    let size = s.size;
    let (w, h) = (size.width, size.height);
    let top_size = Size::new(w / 2, h / 2);
    let place = at(w / 4, h / 4, top_size);
    let bg_buffer = framed(&mut s, 0, size, XRGB, p.blue, p.white)?;
    let bg = Layer::new(bg_buffer, whole(size), whole(size), 0);
    let mut facts = CrashFacts {
        frames,
        ..CrashFacts::default()
    };
    let mut releases = Releases::default();

    // Generation 1: shown, then killed.
    let mut first = Crashable::spawn(&device, 1, 1)?;
    for i in 0..k {
        first.alloc(
            &mut s,
            crash_id(1, i),
            top_size,
            &band_ops(p.white, top_size, p.green, 0),
        )?;
    }
    step(
        "producer-crash",
        "blue background with white edge, green rectangle in the middle with a white bar \
         sweeping across it",
    )
    .field("frames", frames)
    .field("buffers", k)
    .field("producer_pid", first.child.id())
    .emit();
    facts.presented_before = rotate_producer(
        &mut s,
        "producer-crash",
        &mut first,
        &mut releases,
        bg,
        place,
        p.green,
        frames,
    )?;
    let dead = first.buffers.clone();
    let on_screen: Vec<BufferId> = dead
        .iter()
        .copied()
        .filter(|b| s.engine.buffer_state(*b) == Some(BufferState::Scanning))
        .collect();
    facts.on_screen_at_kill = on_screen.len();
    let pid = first.child.id();
    Record::new("before_kill")
        .field("pid", pid)
        .field("on_screen", list(on_screen.iter().map(|b| b.0)))
        .field(
            "states",
            list(
                dead.iter()
                    .map(|b| format!("{}:{:?}", b.0, s.engine.buffer_state(*b))),
            ),
        )
        .emit();
    let killed_at = Instant::now();
    facts.kill_signal = first.kill()?;
    facts.socket_closed = first.socket_closed();
    // The engine must refuse to forget a buffer that is on screen.
    let stale = on_screen.first().copied();
    if let Some(stale) = stale {
        facts.unregister_while_scanning_refused = s.engine.unregister_buffer(stale).is_err();
    }
    Record::new("producer_killed")
        .field("pid", pid)
        .field("signal", list(facts.kill_signal))
        .field("reaped_us", micros(killed_at.elapsed()))
        .field("socket_closed", facts.socket_closed)
        .field(
            "unregister_while_scanning",
            if facts.unregister_while_scanning_refused {
                "refused"
            } else {
                "accepted"
            },
        )
        .emit();

    // Nothing tells the engine: the stale picture stays.
    step(
        "producer-stale",
        "the green rectangle stops changing: its last picture stays on screen",
    )
    .emit();
    let events = s.hold("producer-stale", o.seconds)?;
    let before = releases.released.clone();
    facts.released_not_passed_on += absorb(&events, &mut releases, &mut first)?;
    // Only the shown buffer counts: a late release of one it replaced is
    // in order.
    facts.released_while_stale = on_screen
        .iter()
        .map(|b| releases.released(*b) - before.get(b).copied().unwrap_or(0))
        .sum();
    facts.stale_still_scanning =
        stale.is_some_and(|b| s.engine.buffer_state(b) == Some(BufferState::Scanning));
    Record::new("stale")
        .field("buffer", list(stale.map(|b| b.0)))
        .field(
            "state",
            format!("{:?}", stale.and_then(|b| s.engine.buffer_state(b))),
        )
        .field("events", event_text(&events))
        .emit();

    // The fallback: a placeholder in the dead producer's place.
    let placeholder = s.dumb(
        1,
        top_size,
        XRGB,
        &[
            Op::Checker {
                rect: whole(top_size),
                cell: 32,
                a: p.grey,
                b: p.black,
            },
            border(top_size, p.red),
        ],
    )?;
    step(
        "producer-fallback",
        "blue background with white edge, grey and black checkerboard with red edge in place \
         of the green rectangle",
    )
    .emit();
    let released_before_fallback = stale.map_or(0, |b| releases.released(b));
    let layers = [bg, Layer::new(placeholder, whole(top_size), place, 1)];
    let shown = s.present(&layers)?;
    releases.submitted(shown.submission.0, &[bg_buffer, placeholder]);
    facts.released_not_passed_on += absorb(&shown.events, &mut releases, &mut first)?;
    s.print_plan("producer-fallback", &layers, &shown.plan);
    print_commit("producer-fallback", &shown);
    // The release follows the latch of the frame that replaced it.
    let deadline = Instant::now() + LATCH_TIMEOUT;
    while stale.is_some_and(|b| s.engine.buffer_state(b) != Some(BufferState::Ready))
        && Instant::now() < deadline
    {
        s.wait(LATCH_TIMEOUT / 10)?;
        let events = s.drain()?;
        facts.released_not_passed_on += absorb(&events, &mut releases, &mut first)?;
    }
    facts.stale_released_after_fallback =
        stale.map_or(0, |b| releases.released(b) - released_before_fallback);
    // Now every buffer of the dead producer is idle: forget them.
    let mut removed = Vec::new();
    for buffer in &dead {
        let gone = s
            .engine
            .unregister_buffer(*buffer)
            .map_err(|e| describe(&e))
            .and_then(|()| {
                s.engine
                    .backend_mut()
                    .remove_buffer(*buffer)
                    .map_err(|e| e.to_string())
            });
        match gone {
            Ok(()) => removed.push(buffer.0),
            Err(error) => {
                facts.cleanup_failures += 1;
                Record::new("cleanup")
                    .field("buffer", buffer.0)
                    .field("error", error)
                    .emit();
            }
        }
    }
    Record::new("fallback")
        .field("placeholder", placeholder.0)
        .field_opt("plane", plane_of(&shown.plan, 1))
        .field("stale_released", facts.stale_released_after_fallback)
        .field("released_not_passed_on", facts.released_not_passed_on)
        .field("removed", list(&removed))
        .emit();
    let events = s.hold("producer-fallback", o.seconds)?;
    releases.events(&events);

    // Generation 2: a new producer in the same place.
    let mut second = Crashable::spawn(&device, 1, 2)?;
    for i in 0..k {
        second.alloc(
            &mut s,
            crash_id(2, i),
            top_size,
            &band_ops(p.white, top_size, p.yellow, 0),
        )?;
    }
    step(
        "producer-restart",
        "blue background with white edge, yellow rectangle in the middle with a white bar \
         sweeping across it",
    )
    .field("frames", frames)
    .field("producer_pid", second.child.id())
    .emit();
    facts.presented_after = rotate_producer(
        &mut s,
        "producer-restart",
        &mut second,
        &mut releases,
        bg,
        place,
        p.yellow,
        frames,
    )?;
    step(
        "producer-recovered",
        "blue background with white edge, yellow rectangle with white edge in the middle",
    )
    .emit();
    let last = second.buffers[frames as usize % k];
    wait_ready(&mut s, last, &mut releases, &mut second)?;
    second.draw(
        &mut s,
        last,
        &[fill(whole(top_size), p.yellow), border(top_size, p.white)],
    )?;
    let layers = [bg, Layer::new(last, whole(top_size), place, 1)];
    let shown = s.present(&layers)?;
    releases.submitted(shown.submission.0, &[bg_buffer, last]);
    absorb(&shown.events, &mut releases, &mut second)?;
    print_commit("producer-recovered", &shown);
    facts.recovered_shown = true;
    let events = s.hold("producer-recovered", o.seconds)?;
    absorb(&events, &mut releases, &mut second)?;
    // Hand back what is not on screen, then let the producer go.
    let (refused, clean) = second.quit();
    facts.restarted_refused = refused;
    facts.restarted_clean = clean;
    PROBLEMS.fetch_add(
        refused + u32::from(!clean),
        std::sync::atomic::Ordering::Relaxed,
    );
    facts.violations = releases.violations.len();
    for violation in releases.violations.iter().take(16) {
        Record::new("violation").field("what", violation).emit();
    }
    Record::new("crash_result")
        .field("frames", frames)
        .field("presented_before", facts.presented_before)
        .field("on_screen_at_kill", facts.on_screen_at_kill)
        .field("signal", list(facts.kill_signal))
        .field("stale_still_scanning", facts.stale_still_scanning)
        .field("released_while_stale", facts.released_while_stale)
        .field(
            "stale_released_after_fallback",
            facts.stale_released_after_fallback,
        )
        .field("cleanup_failures", facts.cleanup_failures)
        .field("presented_after", facts.presented_after)
        .field("order_violations", facts.violations)
        .emit();
    print_resources("producer-crash", &usage);
    let failures = facts.failures();
    Ok(outcome(
        &failures,
        format!(
            "producer killed (SIGKILL) with buffer {} on screen: kept stale until the \
             fallback, then released once and removed; restarted producer shown for {} frames",
            list(stale.map(|b| b.0)),
            facts.presented_after
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use composition_core::{FormatModifier, OutputId, PlaneId, SubmissionId};
    use composition_drm::DriverProfile;

    use crate::lease::LeaseRequest;
    use crate::recovery::Loss;

    fn options(source: Source, producers: ProducerMode, frames: Option<u32>) -> Options {
        Options {
            source,
            connector: None,
            profile: DriverProfile::Generic,
            seconds: 5,
            frames,
            buffers: 3,
            producers,
            loss: Loss::default(),
            provoke: crate::provoke::Provoke::default(),
            pre_revoke_ms: 0,
            target_mode: None,
            early_release: false,
            palette: Palette::HARNESS,
            precompose: false,
            max_compositions: 1,
            frame_records: false,
            overlay: None,
            blend_mode: None,
        }
    }

    fn master(path: &str) -> Source {
        Source::Master {
            device: PathBuf::from(path),
        }
    }

    #[test]
    fn the_table_names_the_three_scenarios_and_help_lists_them() {
        let names: Vec<&str> = SCENARIOS.iter().map(|(n, _, _)| *n).collect();
        assert_eq!(names, ["video-ui", "priority-hold", "producer-crash"]);
        let text = help();
        for name in names {
            // Every name is followed by at least one space, then its help.
            assert!(text.contains(&format!("  {name} ")), "{name}");
        }
        for line in text.lines().skip(1) {
            assert!(line.len() <= 100, "{line}");
        }
    }

    #[test]
    fn frames_default_per_scenario_and_at_least_two() {
        let o = options(master("/dev/dri/card0"), ProducerMode::Local, None);
        assert_eq!(frames_or(&o, VIDEO_UI_FRAMES), VIDEO_UI_FRAMES);
        let o = options(master("/dev/dri/card0"), ProducerMode::Local, Some(1));
        assert_eq!(frames_or(&o, PRIORITY_HOLD_FRAMES), 2);
        let o = options(master("/dev/dri/card0"), ProducerMode::Local, Some(7));
        assert_eq!(frames_or(&o, PRODUCER_CRASH_FRAMES), 7);
    }

    #[test]
    fn the_crashing_producer_opens_the_right_device() {
        let external = ProducerMode::External {
            device: PathBuf::from("/dev/dri/card1"),
        };
        let o = options(master("/dev/dri/card0"), external.clone(), None);
        assert_eq!(
            producer_device(&o).unwrap(),
            PathBuf::from("/dev/dri/card1")
        );
        let o = options(master("/dev/dri/card0"), ProducerMode::Local, None);
        assert_eq!(
            producer_device(&o).unwrap(),
            PathBuf::from("/dev/dri/card0")
        );
        let lease = Source::KernelLease(LeaseRequest {
            device: PathBuf::from("/dev/dri/card2"),
            connector: None,
            overlays: None,
        });
        let o = options(lease, ProducerMode::Local, None);
        assert_eq!(
            producer_device(&o).unwrap(),
            PathBuf::from("/dev/dri/card2")
        );
        let dlm = Source::Dlm {
            socket: PathBuf::from("/run/dlm/x"),
        };
        let o = options(dlm.clone(), ProducerMode::Local, None);
        assert!(producer_device(&o)
            .unwrap_err()
            .contains("--producers external"));
        let o = options(dlm, external, None);
        assert_eq!(
            producer_device(&o).unwrap(),
            PathBuf::from("/dev/dri/card1")
        );
    }

    #[test]
    fn crash_ids_stay_clear_of_the_session_and_of_each_other() {
        assert_eq!(crash_id(1, 0), BufferId(0x7000_0100));
        assert_ne!(crash_id(1, 15), crash_id(2, 15));
        assert!(crash_id(1, 0).0 > 1_000_000);
    }

    fn plane(id: u32, formats: &[PixelFormat]) -> PlaneCaps {
        let mut p = PlaneCaps {
            id: PlaneId(id),
            ..PlaneCaps::default()
        };
        for f in formats {
            p.formats.push(FormatModifier::linear(*f)).unwrap();
        }
        p
    }

    #[test]
    fn yuv_planes_are_the_ones_listing_linear_nv12() {
        let mut tiled = plane(33, &[XRGB]);
        tiled
            .formats
            .push(FormatModifier {
                format: PixelFormat::NV12,
                modifier: Modifier(0x0100_0000_0000_0001),
            })
            .unwrap();
        let planes = [
            plane(31, &[XRGB, ARGB]),
            plane(32, &[XRGB, PixelFormat::NV12]),
            tiled,
        ];
        assert_eq!(yuv_planes(&planes), [32]);
        assert!(yuv_planes(&planes[..1]).is_empty());
    }

    #[test]
    fn video_case_is_blocked_only_for_missing_hardware() {
        assert_eq!(video_case(2, 3, true), VideoCase::Committed);
        assert_eq!(video_case(0, 3, false), VideoCase::NoYuvPlane);
        assert_eq!(video_case(2, 0, false), VideoCase::NoBuffer);
        assert_eq!(video_case(0, 0, false), VideoCase::NoBuffer);
        assert_eq!(video_case(1, 3, false), VideoCase::Refused);
    }

    #[test]
    fn the_video_cycles_and_ends_on_the_first_buffer() {
        assert_eq!(video_schedule(4, 3), [0, 1, 2, 0]);
        assert_eq!(video_schedule(5, 3), [0, 1, 2, 0, 1, 0]);
        assert_eq!(video_schedule(3, 1), [0, 0, 0]);
        assert_eq!(video_schedule(2, 0), [0, 0]);
        assert!(video_schedule(120, 3).iter().all(|&b| b < 3));
        assert_eq!(video_schedule(120, 3).last(), Some(&0));
    }

    #[test]
    fn the_priority_schedule_changes_the_application_and_stays_in_bounds() {
        let frames = 120;
        let span = 1440;
        let mut backgrounds = HashSet::new();
        let mut last = None;
        for n in 0..frames {
            let (bg, x) = priority_schedule(n, frames, span);
            assert!(bg < 2 && x <= span, "{n}: {bg} {x}");
            if let Some((_, lx)) = last {
                assert!(x >= lx, "the box moves one way");
            }
            backgrounds.insert(bg);
            last = Some((bg, x));
        }
        assert_eq!(backgrounds.len(), 2);
        assert_eq!(priority_schedule(0, frames, span), (0, 0));
        assert_eq!(priority_schedule(frames - 1, frames, span).1, span);
        assert_eq!(priority_schedule(30, frames, span).0, 1);
        // Two frames, a zero span: no division by zero.
        assert_eq!(priority_schedule(1, 2, 0), (0, 0));
    }

    #[test]
    fn beyond_planes_respects_the_layer_limit() {
        assert_eq!(beyond_planes(2), Some(3));
        assert_eq!(beyond_planes(MAX_LAYERS - 1), Some(MAX_LAYERS));
        assert_eq!(beyond_planes(MAX_LAYERS), None);
    }

    fn presented(s: u64) -> DisplayEvent {
        DisplayEvent::Presented {
            output: OutputId(0),
            submission: SubmissionId(s),
        }
    }

    fn released(b: u32) -> DisplayEvent {
        DisplayEvent::Released {
            buffer: BufferId(b),
        }
    }

    #[test]
    fn a_release_after_the_replacing_latch_is_in_order() {
        let mut r = Releases::default();
        r.submitted(1, &[BufferId(1), BufferId(10)]);
        r.event(&presented(1));
        // The same background in the next frame stays on screen.
        r.submitted(2, &[BufferId(2), BufferId(10)]);
        r.events(&[presented(2), released(1)]);
        assert!(r.violations.is_empty(), "{:?}", r.violations);
        assert_eq!(r.released(BufferId(1)), 1);
        assert_eq!(r.released(BufferId(10)), 0);
    }

    #[test]
    fn early_or_double_releases_are_violations() {
        let mut r = Releases::default();
        r.submitted(1, &[BufferId(1)]);
        // Released while only submitted.
        r.event(&released(1));
        assert_eq!(r.violations.len(), 1);
        r.event(&presented(1));
        // Released while still the latest on screen.
        r.event(&released(1));
        assert_eq!(r.violations.len(), 2);
        r.submitted(2, &[BufferId(2)]);
        r.events(&[presented(2), released(1), released(1)]);
        // The first is in order, the second a double release.
        assert_eq!(r.violations.len(), 3);
        // A release of a buffer it never saw.
        r.event(&released(99));
        assert_eq!(r.violations.len(), 4);
    }

    #[test]
    fn a_dropped_submission_may_release_its_buffers() {
        let mut r = Releases::default();
        r.submitted(1, &[BufferId(1)]);
        r.event(&DisplayEvent::Dropped {
            output: OutputId(0),
            submission: SubmissionId(1),
        });
        r.event(&released(1));
        assert!(r.violations.is_empty(), "{:?}", r.violations);
    }

    fn good_video() -> VideoFacts {
        VideoFacts {
            frames: 4,
            presented: 4,
            video_planes: vec![32; 4],
            ui_planes: vec![33; 4],
            video_kind: Some(PlaneKind::Overlay),
            video_plane_lists_nv12: true,
            ..VideoFacts::default()
        }
    }

    #[test]
    fn video_verdict() {
        assert!(good_video().failures().is_empty());
        let moved = VideoFacts {
            video_planes: vec![32, 32, 34, 32],
            ..good_video()
        };
        assert!(moved.failures()[0].contains("video moved"));
        let released = VideoFacts {
            ui_released: 1,
            ..good_video()
        };
        assert!(released.failures()[0].contains("UI buffer released"));
        let short = VideoFacts {
            presented: 3,
            ..good_video()
        };
        assert!(short.failures()[0].contains("3 of 4"));
        let wrong = VideoFacts {
            video_plane_lists_nv12: false,
            ..good_video()
        };
        assert_eq!(wrong.failures().len(), 1);
    }

    fn good_hold() -> HoldFacts {
        HoldFacts {
            frames: 3,
            presented: 3,
            priority_planes: vec![40; 3],
            app_changes: 2,
            refusals: vec![Refusal {
                name: "beyond".into(),
                refused: true,
                priority_dropped: false,
                screen_kept: true,
            }],
            after_plane: Some(40),
            ..HoldFacts::default()
        }
    }

    #[test]
    fn priority_verdict_needs_the_layer_kept_and_the_refusals() {
        assert!(
            good_hold().failures().is_empty(),
            "{:?}",
            good_hold().failures()
        );
        let moved = HoldFacts {
            priority_planes: vec![40, 41, 40],
            ..good_hold()
        };
        assert!(moved.failures()[0].contains("moved"));
        let lost = HoldFacts {
            priority_planes: vec![40, 40],
            ..good_hold()
        };
        assert!(lost.failures()[0].contains("2 of 3"));
        let degraded = HoldFacts {
            refusals: vec![Refusal {
                name: "beyond".into(),
                refused: false,
                priority_dropped: true,
                screen_kept: true,
            }],
            ..good_hold()
        };
        assert!(degraded.failures()[0].contains("without the priority layer"));
        let accepted = HoldFacts {
            refusals: vec![Refusal {
                name: "beyond".into(),
                refused: false,
                priority_dropped: false,
                screen_kept: true,
            }],
            ..good_hold()
        };
        assert!(accepted.failures()[0].contains("expected a refusal"));
        let disturbed = HoldFacts {
            refusals: vec![Refusal {
                screen_kept: false,
                ..good_hold().refusals[0].clone()
            }],
            ..good_hold()
        };
        assert!(disturbed.failures()[0].contains("screen changed"));
        let untried = HoldFacts {
            refusals: Vec::new(),
            ..good_hold()
        };
        assert!(untried.failures()[0].contains("no frame"));
        let still = HoldFacts {
            app_changes: 0,
            ..good_hold()
        };
        assert!(still.failures()[0].contains("never changed"));
        let touched = HoldFacts {
            priority_changed: true,
            priority_released: 1,
            ..good_hold()
        };
        assert_eq!(touched.failures().len(), 2);
    }

    fn good_crash() -> CrashFacts {
        CrashFacts {
            frames: 10,
            presented_before: 10,
            on_screen_at_kill: 1,
            kill_signal: Some(9),
            socket_closed: true,
            unregister_while_scanning_refused: true,
            stale_still_scanning: true,
            stale_released_after_fallback: 1,
            released_not_passed_on: 1,
            presented_after: 10,
            recovered_shown: true,
            restarted_clean: true,
            ..CrashFacts::default()
        }
    }

    #[test]
    fn crash_verdict_wants_stale_then_one_release_then_recovery() {
        assert!(
            good_crash().failures().is_empty(),
            "{:?}",
            good_crash().failures()
        );
        let early = CrashFacts {
            released_while_stale: 1,
            stale_still_scanning: false,
            ..good_crash()
        };
        assert_eq!(early.failures().len(), 2);
        let unsafe_forget = CrashFacts {
            unregister_while_scanning_refused: false,
            ..good_crash()
        };
        assert!(unsafe_forget.failures()[0].contains("unregistered"));
        let twice = CrashFacts {
            stale_released_after_fallback: 2,
            ..good_crash()
        };
        assert!(twice.failures()[0].contains("released 2 times"));
        let never = CrashFacts {
            stale_released_after_fallback: 0,
            ..good_crash()
        };
        assert!(never.failures()[0].contains("released 0 times"));
        let term = CrashFacts {
            kill_signal: Some(15),
            ..good_crash()
        };
        assert!(term.failures()[0].contains("SIGKILL"));
        let no_recovery = CrashFacts {
            presented_after: 3,
            recovered_shown: false,
            ..good_crash()
        };
        assert!(no_recovery.failures()[0].contains("3 of 10"));
        let messy = CrashFacts {
            restarted_refused: 1,
            restarted_clean: false,
            cleanup_failures: 1,
            violations: 2,
            ..good_crash()
        };
        assert_eq!(messy.failures().len(), 3);
    }

    #[test]
    fn the_ui_draws_inside_its_buffer_and_over_the_video_corner() {
        let size = Size::new(1920, 1080);
        let video_at = at(480, 270, Size::new(960, 540));
        let ops = ui_ops(Palette::HARNESS, size, video_at);
        assert_eq!(ops.len(), 4);
        // First the whole buffer transparent.
        assert_eq!(ops[0], fill(whole(size), 0));
        match ops[3] {
            Op::Fill { rect, colour: c } => {
                assert_eq!(c, Palette::HARNESS.yellow);
                assert!(rect.x < video_at.x && rect.y < video_at.y);
                assert!(rect.x + rect.width as i32 > video_at.x);
                assert!(rect.y + rect.height as i32 > video_at.y);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn video_geometry_meets_the_yuv_plane_rules() {
        let sizes = [
            (1920, 1080),
            (1366, 768),
            (1279, 719),
            (1280, 800),
            (800, 480),
            (1023, 767),
            (640, 480),
            (65, 33),
        ];
        for (w, h) in sizes {
            let output = Size::new(w, h);
            let (size, at) = video_geometry(output);
            assert!(size.width > 0 && size.height > 0, "{w}x{h}");
            assert_eq!(size.width % 2, 0, "{w}x{h} width");
            assert_eq!(size.height % 8, 0, "{w}x{h} height");
            assert!(at.x % 2 == 0 && at.y % 2 == 0, "{w}x{h} position");
            assert_eq!((at.width, at.height), (size.width, size.height));
            // Inside the output, so the DPU's off-screen check passes.
            assert!(at.x >= 0 && at.y >= 0, "{w}x{h}");
            assert!(at.x as u32 + at.width <= w, "{w}x{h}");
            assert!(at.y as u32 + at.height <= h, "{w}x{h}");
            // About half the output: at most 7 rows / 1 column short.
            assert!(size.width + 1 >= w / 2 && size.height + 7 >= h / 2);
            // The chroma offset for any plausible pitch (width up to a
            // 64-byte-aligned row, and unaligned ones) is a multiple of 8.
            for pitch in [size.width, size.width.next_multiple_of(64), size.width + 2] {
                assert_eq!(pitch % 2, 0);
                assert_eq!((pitch * size.height) % 8, 0, "{w}x{h} pitch {pitch}");
            }
        }
    }

    #[test]
    fn video_geometry_of_common_panels() {
        let g = |w, h| {
            let (s, r) = video_geometry(Size::new(w, h));
            (s.width, s.height, r.x, r.y)
        };
        assert_eq!(g(1920, 1080), (960, 536, 480, 270));
        assert_eq!(g(1366, 768), (682, 384, 340, 192));
        assert_eq!(g(1279, 719), (638, 352, 318, 178));
    }

    #[test]
    fn bands_stay_inside_the_buffer() {
        let size = Size::new(100, 50);
        for n in 0..200 {
            match band_ops(Palette::HARNESS.white, size, Palette::HARNESS.green, n)[1] {
                Op::Fill { rect, .. } => {
                    assert!(
                        rect.x >= 0 && rect.x as u32 + rect.width <= size.width,
                        "{n}"
                    );
                }
                other => panic!("{other:?}"),
            }
        }
    }
}
