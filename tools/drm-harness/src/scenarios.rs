//! The scenarios. Each opens its own session, prints records and returns a
//! verdict; an `Err` is a failure that stopped the scenario.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use composition_core::limits::MAX_LAYERS;
use composition_core::planner;
use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, BufferState, DisplayEvent, Error, Layer,
    Modifier, PixelFormat, PlanError, Rect, Size, SubmissionId, Transform,
};
use composition_drm::LatchInfo;
use drm::{Device as _, DriverCapability};

use crate::draw::{colour, Op, Palette};
use crate::provoke::Provoke;
use crate::record::{list, Record};
use crate::revoke_drain::{drain_then_revoke, hold_committing, releases};
use crate::session::{describe, planes_of, rect, Options, Overlay, Session, Shown, LATCH_TIMEOUT};
use crate::stats::{micros, missed_vblanks, period_us, summary_fields, Usage};
use crate::trace::now_ns;

/// The result of a scenario.
pub struct Outcome {
    /// Whether every check passed.
    pub pass: bool,
    /// One-line explanation.
    pub reason: String,
    /// Whether a stop (SIGTERM, SIGINT) ended the scenario at its hold, after
    /// the checks that were made. `pass` still says what they found.
    pub stopped: bool,
    /// Whether the scenario could not be run here (`VERDICT ... BLOCKED`):
    /// what it needs is missing, such as a second mode. Never a pass.
    pub blocked: bool,
}

impl Outcome {
    fn new(failures: &[String], ok: String) -> Self {
        Self::with_stop(failures, ok, crate::stop::requested())
    }

    fn with_stop(failures: &[String], ok: String, stopped: bool) -> Self {
        if failures.is_empty() {
            Self {
                pass: true,
                reason: ok,
                stopped,
                blocked: false,
            }
        } else {
            Self {
                pass: false,
                reason: failures.join("; "),
                stopped,
                blocked: false,
            }
        }
    }

    /// A scenario that could not be run, and why.
    pub fn blocked(reason: String) -> Self {
        Self {
            pass: false,
            reason,
            stopped: false,
            blocked: true,
        }
    }
}

/// Default frame count of `move`.
pub const MOVE_FRAMES: u32 = 240;
/// Default frame count of `rotate`.
pub const ROTATE_FRAMES: u32 = 600;

/// Opaque pictures are drawn in a format without alpha: with the default
/// [`BlendMode::Opaque`] such a layer needs no blending, so it fits planes
/// without a `pixel blend mode` property (KMS then blends premultiplied).
/// [`ARGB`] is only for the layers that test pixel alpha or blend modes.
const XRGB: PixelFormat = PixelFormat::XRGB8888;
const ARGB: PixelFormat = PixelFormat::ARGB8888;

fn at(x: u32, y: u32, size: Size) -> Rect {
    Rect::new(x as i32, y as i32, size.width, size.height)
}

fn whole(size: Size) -> Rect {
    Rect::new(0, 0, size.width, size.height)
}

/// Fills `rect` with `colour`.
fn fill(rect: Rect, colour: u32) -> Op {
    Op::Fill { rect, colour }
}

/// A buffer of `size` for `layer`, filled with `fill`, framed with `edge`.
fn framed(
    s: &mut Session,
    layer: usize,
    size: Size,
    format: PixelFormat,
    fill_colour: u32,
    edge: u32,
) -> Result<BufferId, String> {
    s.dumb(layer, size, format, &framed_ops(size, fill_colour, edge))
}

fn print_commit(step: &str, shown: &Shown) {
    Record::new("commit")
        .field("step", step)
        .field("submission", shown.submission.0)
        .field("validate_us", shown.validate_us)
        .field("commit_us", shown.commit_us)
        .field("latency_us", shown.latency_us)
        .emit();
}

pub fn print_resources(scenario: &str, usage: &Usage) {
    usage
        .fields_since(Record::new("resources").field("scenario", scenario))
        .emit();
}

/// Checks that a plan puts each layer on its own plane and that the stacking
/// follows the layers' z-order. Returns the failures.
fn check_distinct_and_order(step: &str, layers: &[Layer], shown: &Shown) -> Vec<String> {
    let mut failures = Vec::new();
    let assignments = shown.plan.assignments();
    if assignments.len() != layers.len() {
        failures.push(format!(
            "{step}: {} of {} layers on planes",
            assignments.len(),
            layers.len()
        ));
    }
    let mut planes = planes_of(&shown.plan);
    planes.sort_unstable();
    planes.dedup();
    if planes.len() != assignments.len() {
        failures.push(format!("{step}: layers share a plane"));
    }
    for a in assignments {
        for b in assignments {
            let (la, lb) = (&layers[a.layer], &layers[b.layer]);
            if la.z_order < lb.z_order && a.zpos >= b.zpos {
                failures.push(format!(
                    "{step}: layer {} (z {}) not below layer {} (z {}): zpos {} vs {}",
                    a.layer, la.z_order, b.layer, lb.z_order, a.zpos, b.zpos
                ));
            }
        }
    }
    failures
}

/// [`check_distinct_and_order`], or with `--precompose` for a plan with a
/// composition the composition's own checks (`precompose.rs`).
fn check_frame_plan(s: &Session, step: &str, layers: &[Layer], shown: &Shown) -> Vec<String> {
    if s.precomposes() && shown.plan.composition().is_some() {
        crate::precompose::check_composition(step, layers, &shown.plan)
    } else {
        check_distinct_and_order(step, layers, shown)
    }
}

/// The ops that draw a whole framed buffer of `size`, as [`framed`] does:
/// `--precompose` redraws the bottom layer whole before each present.
fn framed_ops(size: Size, fill_colour: u32, edge: u32) -> Vec<Op> {
    vec![
        fill(whole(size), fill_colour),
        Op::Border {
            rect: whole(size),
            thickness: 8,
            colour: edge,
        },
    ]
}

/// `two-planes`: two separately allocated buffers on two planes, held.
pub fn two_planes(o: &Options) -> Result<Outcome, String> {
    let mut s = Session::open(o, "two-planes")?;
    let p = s.palette;
    let usage = Usage::now();
    let size = s.size;
    let (w, h) = (size.width, size.height);
    let top_size = Size::new(w / 2, h / 2);
    let bottom = framed(&mut s, 0, size, XRGB, p.blue, p.white)?;
    let top = framed(&mut s, 1, top_size, XRGB, p.red, p.yellow)?;
    let layers = [
        Layer::new(bottom, whole(size), whole(size), 0),
        Layer::new(top, whole(top_size), at(w / 4, h / 4, top_size), 1),
    ];
    Record::new("step")
        .field("label", "two-planes")
        .field(
            "expect",
            "blue full screen with white edge, red rectangle with yellow edge on top in the middle",
        )
        .emit();
    let shown = s.present(&layers)?;
    s.print_plan("two-planes", &layers, &shown.plan);
    print_commit("two-planes", &shown);
    let mut failures = check_frame_plan(&s, "two-planes", &layers, &shown);
    s.hold("two-planes", o.seconds)?;
    // `--provoke replaced` / `caps-changed`: after the hold, so that the
    // held picture is the one the checks and a camera look at.
    let provoked = match o.provoke {
        Provoke::Replaced => Some(provoke_replaced(&mut s)?),
        Provoke::CapsChanged => Some(provoke_caps_changed(&mut s, &layers)?),
        _ => None,
    };
    print_resources("two-planes", &usage);
    let mut ok = format!(
        "2 buffers on planes {} (bottom,top)",
        list(planes_of(&shown.plan))
    );
    if let Some((accepted, sentence)) = provoked {
        let text = format!("provoke {}: {sentence}", provoke_name(o.provoke));
        if accepted {
            ok = format!("{ok}; {text}");
        } else {
            failures.push(text);
        }
    }
    Ok(Outcome::new(&failures, ok))
}

fn provoke_name(provoke: Provoke) -> &'static str {
    match provoke {
        Provoke::Replaced => "replaced",
        Provoke::CapsChanged => "caps-changed",
        Provoke::LatchTimeout => "latch-timeout",
        Provoke::PendingLoss => "pending-loss",
        Provoke::Off => "off",
    }
}

/// `--provoke replaced`: two full-screen frames committed back to back with
/// the wrapper's replace claim on. Prints `provoke trigger=replaced ..` and
/// returns whether the outcome is one the scenario accepts, and why.
fn provoke_replaced(s: &mut Session) -> Result<(bool, String), String> {
    let p = s.palette;
    use crate::provoked_backend::{classify, commit_back_to_back};
    let size = s.size;
    let first = framed(s, 0, size, XRGB, p.green, p.white)?;
    let second = framed(s, 0, size, XRGB, p.grey, p.yellow)?;
    let layers_a = [Layer::new(first, whole(size), whole(size), 0)];
    let layers_b = [Layer::new(second, whole(size), whole(size), 0)];
    Record::new("step")
        .field("label", "provoke-replaced")
        .field(
            "expect",
            "green full screen with white edge, or grey with yellow edge if the second frame was taken",
        )
        .emit();
    crate::stop::check()?;
    s.tick();
    let (frame_a, frame_b) = (s.frame(&layers_a), s.frame(&layers_b));
    let attempt = commit_back_to_back(&mut s.engine, &frame_a, &frame_b)
        .map_err(|e| format!("provoke replaced: {}", describe(&e)))?;
    // Wait for whichever submission the backend holds last.
    let last = *attempt.second.as_ref().unwrap_or(&attempt.first);
    let (events, wait_error) = match s.wait_presented(last, LATCH_TIMEOUT) {
        Ok((_, events)) => (events, None),
        Err(error) => (Vec::new(), Some(error)),
    };
    let mut outcome = classify(&attempt, &events);
    if let (Some(error), crate::provoked_backend::ReplaceOutcome::Other(_)) =
        (&wait_error, &outcome)
    {
        outcome = crate::provoked_backend::ReplaceOutcome::Other(format!("wait: {error}"));
    }
    Record::new("provoke")
        .field("trigger", "replaced")
        .field("outcome", outcome.word())
        .field("claim", "harness-injected")
        .field("first", attempt.first.0)
        .field(
            "second",
            match &attempt.second {
                Ok(sub) => sub.0.to_string(),
                Err(_) => "-".into(),
            },
        )
        .field(
            "second_error",
            match &attempt.second {
                Ok(_) => "-".into(),
                Err(e) => describe(e),
            },
        )
        .field("wait_error", wait_error.as_deref().unwrap_or("-"))
        .emit();
    let mut reason = outcome.reason();
    if let Some(error) = wait_error {
        if outcome.accepted() {
            reason = format!("{reason} (then: {error})");
        }
    }
    Ok((outcome.accepted(), reason))
}

/// `--provoke caps-changed`: the wrapper reports one capability change,
/// then the frame is planned and committed again. Prints `provoke
/// trigger=caps-changed origin=harness-injected ..` and returns whether one
/// change was seen and the frame latched, and why.
fn provoke_caps_changed(s: &mut Session, layers: &[Layer]) -> Result<(bool, String), String> {
    use crate::provoked_backend::CapsOutcome;
    crate::stop::check()?;
    let armed = s.engine.backend_mut().arm_caps_change();
    Record::new("provoke_inject")
        .field("trigger", "caps-changed")
        .field("origin", "harness-injected")
        .field("armed", if armed { "yes" } else { "no" })
        .emit();
    let events = s.drain()?;
    let (relatched, present_error) = match s.present(layers) {
        Ok(shown) => {
            print_commit("provoke-caps-changed", &shown);
            (true, None)
        }
        Err(error) => (false, Some(error)),
    };
    let outcome = CapsOutcome::new(&events, relatched);
    Record::new("provoke")
        .field("trigger", "caps-changed")
        .field("outcome", outcome.word())
        .field("origin", "harness-injected")
        .field(
            "sent",
            if s.engine.backend().caps_change_sent() {
                "yes"
            } else {
                "no"
            },
        )
        .field("seen", outcome.seen)
        .field("relatched", if relatched { "yes" } else { "no" })
        .field("present_error", present_error.as_deref().unwrap_or("-"))
        .emit();
    let mut reason = outcome.reason();
    if let Some(error) = present_error {
        reason = format!("{reason} ({error})");
    }
    Ok((outcome.accepted(), reason))
}

/// `replaced-gate` (opt-in, never run by `all`): a frame held on a harness
/// readiness token, which no kernel fence backs, is withdrawn by the
/// engine, first by its readiness timeout, then by a failure the client
/// declares; each gives `dropped reason=replaced` without a second commit
/// reaching DRM (see `replaced_gate.rs`). Then a normal frame must latch.
pub fn replaced_gate(o: &Options) -> Result<Outcome, String> {
    use crate::replaced_gate::{commit_gated, GateOutcome, Gated, Route, GATE_TIMEOUT_MS};
    let mut s = Session::open(o, "replaced-gate")?;
    let p = s.palette;
    let size = s.size;
    let first = framed(&mut s, 0, size, XRGB, p.green, p.white)?;
    let gated = framed(&mut s, 0, size, XRGB, p.grey, p.yellow)?;
    let last = framed(&mut s, 0, size, XRGB, p.blue, p.white)?;
    let one = |b| [Layer::new(b, whole(size), whole(size), 0)];
    let mut failures = Vec::new();
    Record::new("step")
        .field("label", "replaced-gate")
        .field(
            "expect",
            "green full screen with white edge; the grey frame never shows",
        )
        .emit();
    let shown = s.present(&one(first))?;
    print_commit("replaced-gate", &shown);
    s.hold("replaced-gate", o.seconds)?;
    for route in [Route::Timeout, Route::Failed] {
        crate::stop::check()?;
        if route == Route::Timeout {
            s.engine.set_readiness_timeout(Some(GATE_TIMEOUT_MS));
        }
        s.tick();
        let layers = one(gated);
        let frame = s.frame(&layers);
        let (sub, token) = commit_gated(&mut s.engine, &frame, gated)
            .map_err(|e| format!("replaced-gate {}: {}", route.word(), describe(&e)))?;
        if route == Route::Failed {
            s.engine
                .readiness_failed(token)
                .map_err(|e| format!("readiness_failed: {}", describe(&e)))?;
        }
        let deadline = Instant::now() + LATCH_TIMEOUT * 2;
        let mut events = Vec::new();
        let outcome = loop {
            events.extend(s.drain()?);
            let gate: &Gated<_> = s.engine.backend();
            let outcome = GateOutcome::new(gate, sub, gated, &events);
            if outcome != GateOutcome::Unseen || Instant::now() >= deadline {
                break outcome;
            }
            s.wait(Duration::from_millis(20))?;
        };
        s.engine.set_readiness_timeout(None);
        let gate: &Gated<_> = s.engine.backend();
        Record::new("replaced_gate")
            .field("route", route.word())
            .field("outcome", outcome.word())
            .field("token", "harness")
            .field("sub", sub.0)
            .field("buffer", gated.0)
            .field(
                "reached_drm",
                if gate.withdrawn().contains(&sub) {
                    "no"
                } else {
                    "yes"
                },
            )
            .field(
                "late_error",
                gate.late_error().map_or("-".into(), |e| format!("{e:?}")),
            )
            .emit();
        if let GateOutcome::Other(why) = &outcome {
            failures.push(format!("{}: {why}", route.word()));
        } else if !outcome.accepted() {
            failures.push(format!("{}: {}", route.word(), outcome.word()));
        }
    }
    let shown = s.present(&one(last))?;
    print_commit("replaced-gate-after", &shown);
    s.hold("replaced-gate-after", o.seconds)?;
    Ok(Outcome::new(
        &failures,
        "timeout and failure each dropped the gated frame (reason=replaced); the next frame latched"
            .into(),
    ))
}

/// `zorder-alpha`: swap the stacking, then plane alpha, then pixel alpha.
pub fn zorder_alpha(o: &Options) -> Result<Outcome, String> {
    let mut s = Session::open(o, "zorder-alpha")?;
    let p = s.palette;
    let usage = Usage::now();
    let size = s.size;
    let (w, h) = (size.width, size.height);
    let half = Size::new(w / 2, h / 2);
    let a = framed(&mut s, 0, half, XRGB, p.red, p.white)?;
    let b = framed(&mut s, 1, half, XRGB, p.green, p.white)?;
    // Left half opaque red, right half red at half pixel alpha, premultiplied.
    let left = Rect::new(0, 0, half.width / 2, half.height);
    let right = Rect::new(
        (half.width / 2) as i32,
        0,
        half.width - half.width / 2,
        half.height,
    );
    let a_alpha = s.dumb(
        0,
        half,
        ARGB,
        &[fill(left, p.red), fill(right, p.red_half_premultiplied)],
    )?;
    let a_at = at(w / 8, h / 8, half);
    let b_at = at(3 * w / 8, 3 * h / 8, half);
    let layer = |buffer, dst, z| Layer::new(buffer, whole(half), dst, z);

    let steps: [(&str, &str, [Layer; 2]); 4] = [
        (
            "a-over-b",
            "red (upper left) above green (lower right): overlap is red",
            [layer(a, a_at, 1), layer(b, b_at, 0)],
        ),
        (
            "b-over-a",
            "green above red: overlap is green",
            [layer(a, a_at, 0), layer(b, b_at, 1)],
        ),
        (
            "plane-alpha-50",
            "red at 50% plane alpha above green: overlap is a red/green mix, rest of red is dark red",
            [
                Layer {
                    alpha: 0x8000,
                    ..layer(a, a_at, 1)
                },
                layer(b, b_at, 0),
            ],
        ),
        (
            "pixel-alpha-premultiplied",
            "left half of red opaque, right half 50% pixel alpha over green and black",
            [
                Layer {
                    blend: BlendMode::Premultiplied,
                    ..layer(a_alpha, a_at, 1)
                },
                layer(b, b_at, 0),
            ],
        ),
    ];
    let mut failures = Vec::new();
    let mut done = Vec::new();
    for (label, expect, layers) in steps {
        Record::new("step")
            .field("label", label)
            .field("expect", expect)
            .emit();
        match s.present(&layers) {
            Ok(shown) => {
                s.print_plan(label, &layers, &shown.plan);
                print_commit(label, &shown);
                let step_failures = check_distinct_and_order(label, &layers, &shown);
                if step_failures.is_empty() {
                    done.push(label);
                }
                failures.extend(step_failures);
                s.hold(label, o.seconds)?;
                if crate::stop::requested() {
                    break;
                }
            }
            Err(error) => {
                Record::new("step_result")
                    .field("label", label)
                    .field("result", "refused")
                    .field("error", &error)
                    .emit();
                failures.push(format!("{label}: {error}"));
            }
        }
    }
    print_resources("zorder-alpha", &usage);
    Ok(Outcome::new(&failures, format!("steps {}", list(done))))
}

/// `move`: the top plane moves, the bottom buffer is never touched.
pub fn move_top(o: &Options) -> Result<Outcome, String> {
    let mut s = Session::open(o, "move")?;
    let p = s.palette;
    let usage = Usage::now();
    let frames = o.frames.unwrap_or(MOVE_FRAMES).max(2);
    let size = s.size;
    let (w, h) = (size.width, size.height);
    let bottom = s.dumb(
        0,
        size,
        XRGB,
        &[
            Op::Checker {
                rect: whole(size),
                cell: 64,
                a: p.grey,
                b: p.black,
            },
            Op::Border {
                rect: whole(size),
                thickness: 8,
                colour: p.white,
            },
        ],
    )?;
    let top_size = Size::new((w / 4).max(16), (h / 4).max(16));
    let top = framed(&mut s, 1, top_size, XRGB, p.yellow, p.red)?;
    let before = s.checksum(bottom)?;
    Record::new("step")
        .field("label", "move")
        .field("frames", frames)
        .field(
            "expect",
            "yellow rectangle moves left to right over a still checkerboard",
        )
        .emit();

    let span = w.saturating_sub(top_size.width);
    let y = (h - top_size.height) / 2;
    let mut failures = Vec::new();
    let mut bottom_plane = None;
    let mut latencies = Vec::new();
    let mut intervals = Vec::new();
    let mut last_latch: Option<Instant> = None;
    let mut bottom_released = 0u32;
    for n in 0..frames {
        let x = (u64::from(span) * u64::from(n) / u64::from(frames - 1)) as u32;
        let layers = [
            Layer::new(bottom, whole(size), whole(size), 0),
            Layer::new(top, whole(top_size), at(x, y, top_size), 1),
        ];
        let shown = match s.present(&layers) {
            Ok(shown) => shown,
            Err(error) => {
                failures.push(format!("frame {n}: {error}"));
                break;
            }
        };
        let now = Instant::now();
        if let Some(last) = last_latch {
            intervals.push(micros(now - last));
        }
        last_latch = Some(now);
        if n > 0 {
            latencies.push(shown.latency_us);
        }
        bottom_released += shown
            .events
            .iter()
            .filter(|e| matches!(e, DisplayEvent::Released { buffer } if *buffer == bottom))
            .count() as u32;
        let plane_of = |layer: usize| {
            shown
                .plan
                .assignments()
                .iter()
                .find(|a| a.layer == layer)
                .map(|a| a.plane.0)
        };
        let (bp, tp) = (plane_of(0), plane_of(1));
        Record::new("frame")
            .field("n", n)
            .field("submission", shown.submission.0)
            .field_opt("bottom_plane", bp)
            .field_opt("top_plane", tp)
            .field("bottom_buffer", bottom.0)
            .field("top_buffer", top.0)
            .field("top_x", x)
            .field("validate_us", shown.validate_us)
            .field("latency_us", shown.latency_us)
            .emit();
        match (bp, tp) {
            (Some(bp), Some(tp)) if bp != tp => {
                if *bottom_plane.get_or_insert(bp) != bp {
                    failures.push(format!("frame {n}: bottom moved to plane {bp}"));
                }
            }
            _ => failures.push(format!("frame {n}: not on two distinct planes")),
        }
        if s.engine.buffer_state(bottom) != Some(BufferState::Scanning) {
            failures.push(format!("frame {n}: bottom buffer not scanning"));
        }
        if failures.len() > 8 {
            break;
        }
    }
    let after = s.checksum(bottom)?;
    let mut record = Record::new("move_result")
        .field("frames", frames)
        .field("bottom_checksum_before", format!("{before:016x}"))
        .field("bottom_checksum_after", format!("{after:016x}"))
        .field("bottom_released", bottom_released);
    record = summary_fields(record, "latency", &latencies);
    record = summary_fields(record, "interval", &intervals);
    record.emit();
    if before != after {
        failures.push("bottom buffer content changed".into());
    }
    if bottom_released != 0 {
        failures.push(format!("bottom buffer released {bottom_released} times"));
    }
    print_resources("move", &usage);
    Ok(Outcome::new(
        &failures,
        format!(
            "{frames} frames, bottom buffer {} unchanged on plane {}, top on its own plane",
            bottom.0,
            bottom_plane.map_or("-".into(), |p| p.to_string())
        ),
    ))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Expect {
    Accept,
    PlannerRefuse,
    Any,
}

impl Expect {
    fn name(self) -> &'static str {
        match self {
            Expect::Accept => "accept",
            Expect::PlannerRefuse => "planner-refuse",
            Expect::Any => "any",
        }
    }
}

/// `combos`: which layer combinations the planner and `TEST_ONLY` take.
/// Nothing is committed.
pub fn combos(o: &Options) -> Result<Outcome, String> {
    let mut s = Session::open(o, "combos")?;
    let p = s.palette;
    let usage = Usage::now();
    let size = s.size;
    let (w, h) = (size.width, size.height);
    let plane_count = s.planes_on_output().len();
    let small = Size::new((w / 8).max(16), (h / 8).max(16));
    let bg = framed(&mut s, 0, size, XRGB, p.blue, p.white)?;
    let mut smalls = Vec::new();
    for layer in 1..=plane_count.min(MAX_LAYERS) {
        smalls.push(framed(&mut s, layer, small, XRGB, p.red, p.white)?);
    }
    // The same picture with an alpha channel, for the blend-mode combos.
    let small_alpha = framed(&mut s, 1, small, ARGB, p.red, p.white)?;
    let bg_layer = Layer::new(bg, whole(size), whole(size), 0);
    let small_layer = |index: usize, count: usize| {
        let step_x = w / (count as u32 + 2);
        let step_y = h / (count as u32 + 2);
        Layer::new(
            smalls[index],
            whole(small),
            at(
                step_x * (index as u32 + 1),
                step_y * (index as u32 + 1),
                small,
            ),
            index as i32 + 1,
        )
    };

    let mut combos: Vec<(String, Expect, Vec<Layer>)> = Vec::new();
    combos.push(("1-layer-full".into(), Expect::Accept, vec![bg_layer]));
    for count in 2..=plane_count.min(MAX_LAYERS) {
        let mut layers = vec![bg_layer];
        layers.extend((0..count - 1).map(|i| small_layer(i, count - 1)));
        combos.push((format!("{count}-layers"), Expect::Any, layers));
    }
    if plane_count < MAX_LAYERS && !smalls.is_empty() {
        // One more layer than there are planes: the background plus one
        // small layer per plane.
        let mut layers = vec![bg_layer];
        layers.extend((0..smalls.len()).map(|i| small_layer(i, smalls.len())));
        combos.push((
            format!("{}-layers-beyond-planes", layers.len()),
            Expect::PlannerRefuse,
            layers,
        ));
    }
    if let Some(&first) = smalls.first() {
        let one = Layer::new(first, whole(small), at(w / 4, h / 4, small), 1);
        let pair = |layer: Layer| vec![bg_layer, layer];
        combos.push(("1-layer-partial".into(), Expect::Any, vec![one]));
        combos.push((
            "plane-alpha-50".into(),
            Expect::Any,
            pair(Layer {
                alpha: 0x8000,
                ..one
            }),
        ));
        let with_alpha = Layer {
            buffer: small_alpha,
            ..one
        };
        combos.push(("argb-opaque".into(), Expect::Any, pair(with_alpha)));
        combos.push((
            "blend-premultiplied".into(),
            Expect::Any,
            pair(Layer {
                blend: BlendMode::Premultiplied,
                ..with_alpha
            }),
        ));
        combos.push((
            "blend-coverage".into(),
            Expect::Any,
            pair(Layer {
                blend: BlendMode::Coverage,
                ..with_alpha
            }),
        ));
        let double = Size::new(small.width * 2, small.height * 2);
        combos.push((
            "upscale-2x".into(),
            Expect::Any,
            pair(Layer {
                destination: at(w / 4, h / 4, double),
                ..one
            }),
        ));
        let halved = Size::new(small.width / 2, small.height / 2);
        combos.push((
            "downscale-2x".into(),
            Expect::Any,
            pair(Layer {
                destination: at(w / 4, h / 4, halved),
                ..one
            }),
        ));
        let turned = Size::new(small.height, small.width);
        combos.push((
            "rotate-90".into(),
            Expect::Any,
            pair(Layer {
                destination: at(w / 4, h / 4, turned),
                transform: Transform::Rotate90,
                ..one
            }),
        ));
        combos.push((
            "off-screen".into(),
            Expect::Any,
            pair(Layer {
                destination: Rect::new(w as i32 + 16, 0, small.width, small.height),
                ..one
            }),
        ));
        combos.push((
            "partly-off-screen".into(),
            Expect::Any,
            pair(Layer {
                destination: Rect::new(
                    (w - small.width / 2) as i32,
                    (h / 2) as i32,
                    small.width,
                    small.height,
                ),
                ..one
            }),
        ));
    }

    // YCbCr through DMA-BUF import, unscaled and scaled.
    let video = Size::new((w / 4) & !1, (h / 4) & !1);
    match s.nv12(video, (81, 90, 240)) {
        Ok(nv12) => {
            let layer = Layer::new(nv12, whole(video), at(w / 2, h / 2, video), 1);
            combos.push(("nv12".into(), Expect::Any, vec![bg_layer, layer]));
            let doubled = Size::new(video.width * 2, video.height * 2);
            combos.push((
                "nv12-upscale-2x".into(),
                Expect::Any,
                vec![
                    bg_layer,
                    Layer {
                        destination: at(w / 4, h / 4, doubled),
                        ..layer
                    },
                ],
            ));
        }
        Err(error) => Record::new("combo")
            .field("name", "nv12")
            .field("result", "skipped")
            .field("error", error)
            .emit(),
    }

    // A format none of the output's planes lists.
    let planes = s.planes_on_output();
    let listed = |format: PixelFormat| {
        planes
            .iter()
            .any(|p| p.formats.iter().any(|f| f.format == format))
    };
    let candidate = [
        PixelFormat::RGB565,
        PixelFormat::XBGR8888,
        PixelFormat::ABGR8888,
    ]
    .into_iter()
    .find(|f| !listed(*f));
    let odd_size = Size::new(small.width, small.height);
    let odd_format = candidate.unwrap_or(PixelFormat::fourcc(b"HWLX"));
    let odd_info = BufferInfo {
        size: odd_size,
        format: odd_format,
        modifier: Modifier::LINEAR,
    };
    // Linux refuses a framebuffer in a format no plane of the device lists,
    // so the allocation may fail; the planner must still see the layer.
    let odd = match candidate {
        // Every byte 0x80, whatever the pixel size.
        Some(format) => match s.dumb(1, odd_size, format, &[fill(whole(odd_size), 0x8080_8080)]) {
            Ok(id) => id,
            Err(error) => {
                Record::new("alloc")
                    .field("name", "unsupported-format")
                    .field("format", crate::session::fourcc(format))
                    .field("result", "register-only")
                    .field("error", error)
                    .emit();
                s.register_only(odd_info)?
            }
        },
        None => s.register_only(odd_info)?,
    };
    combos.push((
        format!("unsupported-format-{}", crate::session::fourcc(odd_format)),
        Expect::PlannerRefuse,
        vec![
            bg_layer,
            Layer::new(odd, whole(odd_size), at(w / 4, h / 4, odd_size), 1),
        ],
    ));

    let mut failures = Vec::new();
    let (mut accepted, mut planner_refused, mut test_refused, mut errors) = (0, 0, 0, 0);
    for (name, expect, layers) in &combos {
        let frame = s.frame(layers);
        let planned = planner::plan(&frame, s.engine.capabilities(), s.infos());
        let mut record = Record::new("combo")
            .field("name", name)
            .field("layers", layers.len())
            .field("expect", expect.name());
        let outcome;
        match planned {
            Err(error) => {
                planner_refused += 1;
                outcome = Expect::PlannerRefuse;
                record = record
                    .field("planner", "refuse")
                    .field("planner_reason", format!("{error:?}"))
                    .field("test_only", "not-run");
            }
            Ok(plan) => {
                record = record
                    .field("planner", "accept")
                    .field("planner_planes", list(planes_of(&plan)));
                s.tick();
                let start = Instant::now();
                let validated = s.engine.validate(&frame);
                record = record.field("validate_us", micros(start.elapsed()));
                match validated {
                    Ok(plan) => {
                        accepted += 1;
                        outcome = Expect::Accept;
                        record = record
                            .field("test_only", "accept")
                            .field("planes", list(planes_of(&plan)))
                            .field("assigned", plan.assignments().len());
                        for a in plan.assignments() {
                            record = record.field(
                                &format!("layer{}", a.layer),
                                format!(
                                    "plane:{},zpos:{},dst:{}",
                                    a.plane.0,
                                    a.zpos,
                                    rect(a.destination)
                                ),
                            );
                        }
                    }
                    Err(Error::Plan(PlanError::BackendRejected { candidates })) => {
                        test_refused += 1;
                        outcome = Expect::Any;
                        record = record
                            .field("test_only", "refuse")
                            .field("candidates", candidates);
                    }
                    Err(error) => {
                        errors += 1;
                        outcome = Expect::Any;
                        record = record
                            .field("test_only", "error")
                            .field("error", describe(&error));
                        failures.push(format!("{name}: {}", describe(&error)));
                    }
                }
            }
        }
        let met = *expect == Expect::Any || *expect == outcome;
        record.field("as_expected", met).emit();
        if !met {
            failures.push(format!("{name}: expected {}", expect.name()));
        }
    }
    if accepted == 0 || planner_refused + test_refused == 0 {
        failures.push("no differentiation between accepted and refused frames".into());
    }
    Record::new("combos_result")
        .field("combos", combos.len())
        .field("accepted", accepted)
        .field("planner_refused", planner_refused)
        .field("test_only_refused", test_refused)
        .field("errors", errors)
        .field("planes_on_output", plane_count)
        .emit();
    print_resources("combos", &usage);
    Ok(Outcome::new(
        &failures,
        format!(
            "{accepted} accepted, {planner_refused} refused by the planner, \
             {test_refused} refused by TEST_ONLY, nothing committed"
        ),
    ))
}

/// Where a rotated buffer is in its life, as the harness sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Life {
    /// Released (or never shown): may be drawn.
    Idle,
    /// Committed, not latched yet.
    Submitted(u64),
    /// Latched; on screen until a later frame replaces it.
    Latched(u64),
    /// Its submission was dropped; the release follows.
    Dropped(u64),
}

struct Rotated {
    id: BufferId,
    life: Life,
    band: Option<Rect>,
}

#[derive(Default)]
struct RotateState {
    submissions: HashMap<u64, (Instant, usize, Vec<BufferId>)>,
    where_is: HashMap<BufferId, (usize, usize)>,
    latest_presented: u64,
    last_latch: Option<(Instant, usize)>,
    latencies: Vec<u64>,
    intervals: Vec<u64>,
    missed: u64,
    presented: u32,
    dropped: u32,
    releases: u32,
    violations: u32,
    latch_timeouts: u32,
    lost: bool,
    /// `--precompose`: buffers blended by a commit whose release (at the
    /// blend's return, not at a latch) has not been seen yet.
    blending: Vec<BufferId>,
    /// `--precompose`: releases of blended buffers, counted in `releases`.
    blend_releases: u32,
}

impl RotateState {
    fn violation(&mut self, what: String) {
        self.violations += 1;
        if self.violations <= 16 {
            Record::new("violation").field("what", what).emit();
        }
    }

    fn on_event(&mut self, chains: &mut [Vec<Rotated>; 2], event: DisplayEvent, period: u64) {
        let now = Instant::now();
        match event {
            DisplayEvent::Presented { submission, .. } => {
                let s = submission.0;
                let Some((submitted, frame, buffers)) = self.submissions.get(&s).cloned() else {
                    self.violation(format!("presented unknown submission {s}"));
                    return;
                };
                self.presented += 1;
                self.latest_presented = self.latest_presented.max(s);
                // The first frame includes the modeset: not representative.
                if frame > 0 {
                    self.latencies.push(micros(now - submitted));
                }
                if let Some((last, last_frame)) = self.last_latch {
                    if last_frame > 0 {
                        let interval = micros(now - last);
                        self.intervals.push(interval);
                        self.missed += missed_vblanks(interval, period);
                    }
                }
                self.last_latch = Some((now, frame));
                for buffer in buffers {
                    let (c, i) = self.where_is[&buffer];
                    let life = chains[c][i].life;
                    if life == Life::Submitted(s) {
                        chains[c][i].life = Life::Latched(s);
                    } else {
                        self.violation(format!(
                            "buffer {} latched in submission {s} while {life:?}",
                            buffer.0
                        ));
                    }
                }
            }
            DisplayEvent::Dropped { submission, .. } => {
                let s = submission.0;
                self.dropped += 1;
                let buffers = self
                    .submissions
                    .get(&s)
                    .map(|(_, _, b)| b.clone())
                    .unwrap_or_default();
                for buffer in buffers {
                    let (c, i) = self.where_is[&buffer];
                    if chains[c][i].life == Life::Submitted(s) {
                        chains[c][i].life = Life::Dropped(s);
                    } else {
                        let life = chains[c][i].life;
                        self.violation(format!(
                            "buffer {} dropped with submission {s} while {life:?}",
                            buffer.0
                        ));
                    }
                }
            }
            DisplayEvent::Released { buffer } => {
                self.releases += 1;
                if let Some(at) = self.blending.iter().position(|b| *b == buffer) {
                    self.blending.swap_remove(at);
                    self.blend_releases += 1;
                    if let Some(&(c, i)) = self.where_is.get(&buffer) {
                        chains[c][i].life = Life::Idle;
                    }
                    return;
                }
                let Some(&(c, i)) = self.where_is.get(&buffer) else {
                    self.violation(format!("released unknown buffer {}", buffer.0));
                    return;
                };
                match chains[c][i].life {
                    Life::Latched(s) if s < self.latest_presented => {
                        chains[c][i].life = Life::Idle;
                    }
                    Life::Dropped(_) => chains[c][i].life = Life::Idle,
                    life => self.violation(format!(
                        "buffer {} released while {life:?} (latest presented {})",
                        buffer.0, self.latest_presented
                    )),
                }
            }
            DisplayEvent::LatchTimeout { .. } => self.latch_timeouts += 1,
            DisplayEvent::DeviceLost => self.lost = true,
            DisplayEvent::CapabilitiesChanged => {}
        }
    }
}

/// The clock of the timestamps in the device's page-flip events.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FlipClock {
    /// `CLOCK_MONOTONIC`: `DRM_CAP_TIMESTAMP_MONOTONIC` is not 0.
    Monotonic,
    /// The capability is 0: an older kernel with `drm.timestamp_monotonic=0`
    /// stamps the events with the wall clock.
    Other,
    /// The capability could not be read.
    Unknown,
}

impl FlipClock {
    fn from_capability(value: Option<u64>) -> Self {
        match value {
            Some(0) => FlipClock::Other,
            Some(_) => FlipClock::Monotonic,
            None => FlipClock::Unknown,
        }
    }

    fn name(self) -> &'static str {
        match self {
            FlipClock::Monotonic => "monotonic",
            FlipClock::Other => "other",
            FlipClock::Unknown => "unknown",
        }
    }
}

/// `--frame-records`: the times of one committed frame of `rotate`.
struct FrameTimes {
    submission: SubmissionId,
    /// `CLOCK_MONOTONIC` just before the commit call, where `commit_us` and
    /// `latency_us` start too.
    commit_start_ns: u64,
    commit_us: u64,
    flip_clock: FlipClock,
    /// The output's last latch. `DrmBackend::last_latch` keeps it apart from
    /// the log `take_latches` drains, so reading it takes nothing away.
    latch: Option<LatchInfo>,
    /// From the start of the commit call to the harness seeing the latch, as
    /// in `commit` records ([`Shown::latency_us`]); `None` if not latched.
    latency_us: Option<u64>,
}

impl FrameTimes {
    fn record(&self) -> Record {
        let dash = |v: Option<u64>| v.map_or("-".to_string(), |v| v.to_string());
        // Only this frame's own latch; and a timestamp of another clock must
        // not be compared with `commit_start_ns`, so it is not printed.
        let latch = self.latch.filter(|l| l.submission == self.submission);
        let flip_ns = latch
            .filter(|_| self.flip_clock == FlipClock::Monotonic)
            .and_then(|l| u64::try_from(l.timestamp.as_nanos()).ok());
        Record::new("frame_times")
            .field("step", "rotate")
            .field("submission", self.submission.0)
            .field("commit_start_ns", self.commit_start_ns)
            .field("commit_us", self.commit_us)
            .field("flip_clock", self.flip_clock.name())
            .field("flip_ns", dash(flip_ns))
            .field("flip_sequence", dash(latch.map(|l| u64::from(l.sequence))))
            .field("latency_us", dash(self.latency_us))
    }
}

/// The format and background colour of `rotate`'s layer 1.
fn overlay_content(p: Palette, overlay: Option<Overlay>) -> (PixelFormat, u32) {
    match overlay {
        None | Some(Overlay::Opaque) => (XRGB, p.red),
        Some(Overlay::Premultiplied) => (ARGB, p.red_half_premultiplied),
    }
}

/// `rotate`'s layers: `current[0]` over the whole output, `current[1]` on top
/// of it at `top_at`.
fn rotate_layers(
    current: [BufferId; 2],
    size: Size,
    top_at: Rect,
    overlay: Option<Overlay>,
) -> [Layer; 2] {
    let top_size = Size::new(top_at.width, top_at.height);
    let mut top = Layer::new(current[1], whole(top_size), top_at, 1);
    if overlay == Some(Overlay::Premultiplied) {
        top.blend = BlendMode::Premultiplied;
    }
    [Layer::new(current[0], whole(size), whole(size), 0), top]
}

/// `rotate`'s `step` record; `overlay=` only when `--overlay` was given.
fn rotate_step(frames: u32, buffers: usize, period: u64, overlay: Option<Overlay>) -> Record {
    Record::new("step")
        .field("label", "rotate")
        .field("frames", frames)
        .field("buffers_per_plane", buffers)
        .field("period_us", period)
        .field(
            "expect",
            "white bars sweep across the blue background and the red rectangle",
        )
        .field_opt("overlay", overlay.map(Overlay::name))
}

/// `rotate`: K buffers per plane, redrawn only after their release.
pub fn rotate(o: &Options) -> Result<Outcome, String> {
    let mut s = Session::open(o, "rotate")?;
    let p = s.palette;
    let usage = Usage::now();
    let frames = o.frames.unwrap_or(ROTATE_FRAMES).max(2);
    let k = o.buffers as usize;
    let size = s.size;
    let (w, h) = (size.width, size.height);
    let top_size = Size::new(w / 2, h / 2);
    let top_at = at(w / 4, h / 4, top_size);
    let sizes = [size, top_size];
    let (top_format, top_base) = overlay_content(p, o.overlay);
    let bases = [p.blue, top_base];
    let formats = [XRGB, top_format];
    let period = period_us(s.refresh_mhz).unwrap_or(0);

    let mut state = RotateState::default();
    let mut chains: [Vec<Rotated>; 2] = [Vec::new(), Vec::new()];
    for c in 0..2 {
        for i in 0..k {
            let (sz, base) = (sizes[c], bases[c]);
            let id = s.dumb(c, sz, formats[c], &[fill(whole(sz), base)])?;
            state.where_is.insert(id, (c, i));
            chains[c].push(Rotated {
                id,
                life: Life::Idle,
                band: None,
            });
        }
    }
    rotate_step(frames, k, period, o.overlay).emit();

    let mut validate_us = Vec::new();
    let mut commit_us = Vec::new();
    let mut overwrite_avoided = 0u32;
    let mut assignment_changes = 0u32;
    let mut first_planes: Option<Vec<u32>> = None;
    let mut error: Option<String> = None;
    // `--precompose`: commits of a plan with a composition, and the plan
    // checks of the first one.
    let mut composed = 0u32;
    let mut composition_failures: Vec<String> = Vec::new();
    // `--frame-records`: the clock of the flip times; `None` without it.
    let frame_records = o.frame_records.then(|| {
        FlipClock::from_capability(
            s.engine
                .backend()
                .card()
                .get_driver_capability(DriverCapability::MonotonicTimestamp)
                .ok(),
        )
    });

    'frames: for n in 0..frames as usize {
        let mut current = [BufferId(0); 2];
        for c in 0..2 {
            let i = n % k;
            let id = chains[c][i].id;
            // Wait for the release if it has not come yet; never draw into a
            // buffer the display may still read.
            let deadline = Instant::now() + LATCH_TIMEOUT;
            while chains[c][i].life != Life::Idle
                || s.engine.buffer_state(id) != Some(BufferState::Ready)
            {
                if Instant::now() >= deadline {
                    overwrite_avoided += 1;
                    error = Some(format!(
                        "frame {n}: buffer {} not released in time ({:?}, {:?})",
                        id.0,
                        chains[c][i].life,
                        s.engine.buffer_state(id)
                    ));
                    break 'frames;
                }
                s.wait(LATCH_TIMEOUT / 10)?;
                for event in s.drain()? {
                    state.on_event(&mut chains, event, period);
                }
            }
            let sz = sizes[c];
            let base = bases[c];
            let band_w = 32.min(sz.width);
            let x = ((n as u32 * 8) % (sz.width - band_w + 1)) as i32;
            let band = Rect::new(x, 0, band_w, sz.height);
            let mut ops = Vec::new();
            if s.precomposes() && c == crate::precompose::DESTINATION_LAYER {
                // The engine blends into this buffer: redraw it whole.
                ops.push(fill(whole(sz), base));
            } else if let Some(old) = chains[c][i].band {
                ops.push(fill(old, base));
            }
            ops.push(fill(band, p.white));
            s.redraw(id, &ops)?;
            chains[c][i].band = Some(band);
            current[c] = id;
        }
        let layers = rotate_layers(current, size, top_at, o.overlay);
        s.tick();
        let frame = s.frame(&layers);
        let start = Instant::now();
        let plan = match s.validate_frame(&frame) {
            Ok(plan) => plan,
            Err(e) => {
                error = Some(format!("frame {n}: validate: {}", describe(&e)));
                break;
            }
        };
        validate_us.push(micros(start.elapsed()));
        let planes = planes_of(&plan);
        match &first_planes {
            None => {
                s.print_plan("rotate", &layers, &plan);
                first_planes = Some(planes.clone());
                if plan.composition().is_some() {
                    composition_failures =
                        crate::precompose::check_composition("rotate", &layers, &plan);
                }
            }
            Some(first) if *first != planes => assignment_changes += 1,
            _ => {}
        }
        let commit_start_ns = frame_records.map(|_| now_ns());
        let submitted = Instant::now();
        let submission = match s.commit_frame(&frame, &plan) {
            Ok(id) => id,
            Err(e) => {
                error = Some(format!("frame {n}: commit: {}", describe(&e)));
                break;
            }
        };
        let frame_commit_us = micros(submitted.elapsed());
        commit_us.push(frame_commit_us);
        // `--early-release`: pass the replaced buffers back now, before the
        // latch, with their still-pending release fences.
        if let Err(e) = s.release_early(&layers) {
            error = Some(format!("frame {n}: early release: {e}"));
            break;
        }
        // A blended layer's buffer is not shown: it is released when the
        // blend returns, and only the planes' buffers latch.
        let blended: Vec<usize> = plan
            .composition()
            .map(|c| c.sources().iter().map(|s| s.layer).collect())
            .unwrap_or_default();
        if !blended.is_empty() {
            composed += 1;
        }
        let shown: Vec<BufferId> = current
            .iter()
            .enumerate()
            .filter(|(c, _)| !blended.contains(c))
            .map(|(_, id)| *id)
            .collect();
        state
            .submissions
            .insert(submission.0, (submitted, n, shown));
        for (c, id) in current.iter().enumerate() {
            chains[c][n % k].life = Life::Submitted(submission.0);
            if blended.contains(&c) {
                state.blending.push(*id);
            }
            debug_assert_eq!(chains[c][n % k].id, *id);
        }
        // Wait for this frame's latch before preparing the next one. A frame
        // that ends the run here still gets its record, after the wait.
        let mut ended = false;
        let deadline = Instant::now() + LATCH_TIMEOUT;
        while state.latest_presented < submission.0 {
            for event in s.drain()? {
                state.on_event(&mut chains, event, period);
            }
            if state.lost {
                error = Some("device lost".into());
                ended = true;
                break;
            }
            if state.latest_presented >= submission.0 {
                break;
            }
            let now = Instant::now();
            if now >= deadline {
                state.latch_timeouts += 1;
                error = Some(format!(
                    "frame {n}: submission {} not latched",
                    submission.0
                ));
                ended = true;
                break;
            }
            s.wait(deadline - now)?;
        }
        if let (Some(flip_clock), Some(commit_start_ns)) = (frame_records, commit_start_ns) {
            FrameTimes {
                submission,
                commit_start_ns,
                commit_us: frame_commit_us,
                flip_clock,
                latch: s.engine.backend().last_latch(s.output),
                latency_us: state
                    .last_latch
                    .filter(|(_, frame)| *frame == n)
                    .map(|(seen, _)| micros(seen - submitted)),
            }
            .record()
            .emit();
        }
        if ended {
            break;
        }
        if (n + 1) % 100 == 0 {
            Record::new("progress")
                .field("frames", n + 1)
                .field("presented", state.presented)
                .field("releases", state.releases)
                .field("violations", state.violations)
                .emit();
        }
    }
    // Late events, if any.
    for event in s.drain()? {
        state.on_event(&mut chains, event, period);
    }

    let mut record = Record::new("rotate_result")
        .field("frames", frames)
        .field("buffers_per_plane", k)
        .field("presented", state.presented)
        .field("dropped", state.dropped)
        .field("missed_vblanks", state.missed)
        .field("latch_timeouts", state.latch_timeouts)
        .field("releases", state.releases)
        .field("order_violations", state.violations)
        .field("overwrite_avoided", overwrite_avoided)
        .field("assignment_changes", assignment_changes)
        .field(
            "planes",
            first_planes.as_ref().map_or("-".into(), |p| list(p.iter())),
        )
        .field("refresh_mhz", s.refresh_mhz)
        .field("period_us", period)
        .field("warmup_frames", 1);
    if s.precomposes() {
        record = record
            .field("composed", composed)
            .field("blend_releases", state.blend_releases);
    }
    record = summary_fields(record, "latency", &state.latencies);
    record = summary_fields(record, "interval", &state.intervals);
    record = summary_fields(record, "validate", &validate_us);
    record = summary_fields(record, "commit", &commit_us);
    record.emit();
    print_resources("rotate", &usage);

    let mut failures = Vec::new();
    if let Some(error) = error {
        failures.push(error);
    }
    if state.presented != frames {
        failures.push(format!("{} of {frames} frames presented", state.presented));
    }
    if state.violations > 0 {
        failures.push(format!("{} lifecycle order violations", state.violations));
    }
    // Every latch after the first releases the two buffers it replaced.
    // With `--precompose` a composed frame has one plane, and its blended
    // buffer is released once per commit, at the blend.
    let precomposed = s.precomposes() && composed > 0;
    let expected_releases = if precomposed {
        let per_frame = first_planes.as_ref().map_or(1, |p| p.len() as u32);
        per_frame * (state.presented.saturating_sub(1) + state.dropped) + composed
    } else {
        2 * state.presented.saturating_sub(1) + 2 * state.dropped
    };
    if state.releases != expected_releases {
        failures.push(format!(
            "{} releases, expected {expected_releases}",
            state.releases
        ));
    }
    if precomposed {
        failures.extend(composition_failures);
        if state.blend_releases != composed {
            failures.push(format!(
                "{} releases of blended buffers, expected one per composed commit ({composed})",
                state.blend_releases
            ));
        }
        // Every frame committed was composed: presented or dropped.
        if composed != state.presented + state.dropped {
            failures.push(format!(
                "{composed} composed commits, {} frames presented and {} dropped",
                state.presented, state.dropped
            ));
        }
    } else if first_planes
        .as_ref()
        .is_some_and(|p| p.len() != 2 || p[0] == p[1])
    {
        failures.push("not on two distinct planes".into());
    }
    Ok(Outcome::new(
        &failures,
        format!(
            "{frames} frames, {k} buffers per plane, {} releases in order, \
             {} dropped, {} missed vblanks",
            state.releases, state.dropped, state.missed
        ),
    ))
}

/// Waits `seconds` without touching the (lost) device, so that a camera can
/// look at the screen. Returns early, still `Ok`, if a stop is asked for: the
/// caller's checks were made and the stop is reported with them.
fn hold_idle(step: &str, seconds: u64, stopped: &dyn Fn() -> bool) -> Result<bool, String> {
    Record::new("hold")
        .field("step", step)
        .field("seconds", seconds)
        .emit();
    crate::stop::hold_for::<String>(seconds, Duration::from_millis(100), stopped, |slice| {
        std::thread::sleep(slice);
        Ok(())
    })
}

/// Default number of frames `revoke` shows before the lessor revokes.
pub const REVOKE_FRAMES: u32 = 60;

/// `revoke`: rotate buffers on two planes through a kernel lease, then the
/// lessor revokes the lease between two frames. The engine must report
/// the loss once, release every buffer that was on screen, and report no
/// outputs any more.
pub fn revoke(o: &Options) -> Result<Outcome, String> {
    let mut s = Session::open(o, "revoke")?;
    let p = s.palette;
    if !s.can_revoke() {
        return Err("revoke needs --source kernel-lease: this process must be the lessor".into());
    }
    let usage = Usage::now();
    let frames = o.frames.unwrap_or(REVOKE_FRAMES).max(2) as usize;
    let k = o.buffers as usize;
    let size = s.size;
    let (w, h) = (size.width, size.height);
    let top_size = Size::new(w / 2, h / 2);
    let sizes = [size, top_size];
    let bases = [p.blue, p.red];
    let formats = [XRGB, XRGB];
    let mut chains: [Vec<BufferId>; 2] = [Vec::new(), Vec::new()];
    for c in 0..2 {
        for _ in 0..k {
            let id = s.dumb(c, sizes[c], formats[c], &[fill(whole(sizes[c]), bases[c])])?;
            chains[c].push(id);
        }
    }
    let mut all: Vec<BufferId> = chains.iter().flatten().copied().collect();
    // `--provoke pending-loss`: one more frame, committed just before the
    // revocation. Its buffers exist only then, so the default run is unchanged.
    let pending_pair = if o.provoke == Provoke::PendingLoss {
        let pair = [
            s.dumb(0, size, XRGB, &[fill(whole(size), p.grey)])?,
            s.dumb(1, top_size, XRGB, &[fill(whole(top_size), p.grey)])?,
        ];
        all.extend(pair);
        Some(pair)
    } else {
        None
    };
    Record::new("step")
        .field("label", "revoke")
        .field("frames_before", frames)
        .field("buffers_per_plane", k)
        .field(
            "expect",
            "white bars sweep, then the lease is revoked and the picture stops changing",
        )
        .emit();

    let mut failures = Vec::new();
    let mut releases_before = 0u32;
    let layers_for = |n: usize| {
        [
            Layer::new(chains[0][n % k], whole(size), whole(size), 0),
            Layer::new(
                chains[1][n % k],
                whole(top_size),
                at(w / 4, h / 4, top_size),
                1,
            ),
        ]
    };
    // Waits until the buffers of frame `n` are idle and draws them.
    let prepare = |s: &mut Session, n: usize, releases: &mut u32| -> Result<(), String> {
        for c in 0..2 {
            let id = chains[c][n % k];
            let deadline = Instant::now() + LATCH_TIMEOUT;
            while s.engine.buffer_state(id) != Some(BufferState::Ready) {
                if Instant::now() >= deadline {
                    return Err(format!(
                        "frame {n}: buffer {} not released ({:?})",
                        id.0,
                        s.engine.buffer_state(id)
                    ));
                }
                s.wait(LATCH_TIMEOUT / 10)?;
                *releases += s
                    .drain()?
                    .iter()
                    .filter(|e| matches!(e, DisplayEvent::Released { .. }))
                    .count() as u32;
            }
            let sz = sizes[c];
            let band_w = 32.min(sz.width);
            let x = ((n as u32 * 8) % (sz.width - band_w + 1)) as i32;
            s.redraw(
                id,
                &[
                    fill(whole(sz), bases[c]),
                    fill(Rect::new(x, 0, band_w, sz.height), p.white),
                ],
            )?;
        }
        Ok(())
    };
    let mut first_plan = None;
    for n in 0..frames {
        prepare(&mut s, n, &mut releases_before)?;
        let layers = layers_for(n);
        let shown = s.present(&layers)?;
        releases_before += shown
            .events
            .iter()
            .filter(|e| matches!(e, DisplayEvent::Released { .. }))
            .count() as u32;
        if first_plan.is_none() {
            s.print_plan("revoke", &layers, &shown.plan);
            failures.extend(check_frame_plan(&s, "revoke", &layers, &shown));
            first_plan = Some(planes_of(&shown.plan));
        }
    }
    // The lessor revokes between two frames. First take what earlier
    // frames left queued: `wait_presented` keeps the events that followed
    // the awaited `Presented` (such as the replaced buffer's `Released`),
    // and the window after the revocation must hold only what the
    // revocation caused. The next frame is then prepared as usual and must
    // fail with the loss of the device.
    let mut next_frame = frames;
    let (on_screen, pending) = drain_then_revoke(&mut s, |s, drained| {
        releases_before += drained;
        let on_screen: Vec<BufferId> = all
            .iter()
            .copied()
            .filter(|b| s.engine.buffer_state(*b) == Some(BufferState::Scanning))
            .collect();
        Record::new("before_revoke")
            .field("frames", frames)
            .field("releases", releases_before)
            .field("on_screen", list(on_screen.iter().map(|b| b.0)))
            .emit();
        // With `--precompose` a composed frame shows its bottom buffer only.
        let expected = match (&first_plan, s.precomposes()) {
            (Some(planes), true) => planes.len(),
            _ => 2,
        };
        if on_screen.len() != expected {
            failures.push(format!(
                "{} buffers on screen before the revocation, expected {expected}",
                on_screen.len()
            ));
        }
        // `--pre-revoke-ms`: keep committing, so a slow camera still sees
        // the planes. A stop ends it through `present`, as anywhere else.
        let mut on_screen = on_screen;
        if o.pre_revoke_ms > 0 {
            let held = hold_committing(o.pre_revoke_ms, crate::stop::check, || {
                prepare(s, next_frame, &mut releases_before)?;
                s.present(&layers_for(next_frame))?;
                next_frame += 1;
                Ok(())
            })?;
            Record::new("pre_revoke_hold")
                .field("ms", o.pre_revoke_ms)
                .field("frames", held)
                .emit();
            // Take what the hold left queued, as `drain_then_revoke` did.
            releases_before += releases(&s.drain()?);
            on_screen = all
                .iter()
                .copied()
                .filter(|b| s.engine.buffer_state(*b) == Some(BufferState::Scanning))
                .collect();
        }
        // `--provoke pending-loss`: commit one more frame and read no
        // event, so that the revocation finds it pending.
        let pending: Vec<BufferId> = match pending_pair {
            Some(pair) => {
                let submission = offer(s, pair).map_err(|e| {
                    format!("pending-loss: could not commit the pending frame: {e}")
                })?;
                Record::new("pending_commit")
                    .field("submission", submission.0)
                    .emit();
                pair.to_vec()
            }
            None => Vec::new(),
        };
        Ok((on_screen, pending))
    })?;
    let revoked_at = Instant::now();
    prepare(&mut s, next_frame, &mut releases_before)?;
    let layers = layers_for(next_frame);
    s.tick();
    let frame = s.frame(&layers);
    let first = s.validate_frame(&frame).map(|_| ());
    let first_us = micros(revoked_at.elapsed());
    let mut events = Vec::new();
    let deadline = Instant::now() + LATCH_TIMEOUT;
    loop {
        events.extend(s.drain()?);
        if events.contains(&DisplayEvent::DeviceLost) || Instant::now() >= deadline {
            break;
        }
        s.wait(LATCH_TIMEOUT / 10)?;
    }
    // Nothing more may come. Once the loss is applied the backend reports
    // no outputs, so a further frame stops at the planner: the output it
    // names is unknown.
    let second = s.validate_frame(&frame).map(|_| ());
    events.extend(s.drain()?);
    let lost = events
        .iter()
        .filter(|e| **e == DisplayEvent::DeviceLost)
        .count();
    let released: Vec<BufferId> = events
        .iter()
        .filter_map(|e| match e {
            DisplayEvent::Released { buffer } => Some(*buffer),
            _ => None,
        })
        .collect();
    let busy: Vec<BufferId> = all
        .iter()
        .copied()
        .filter(|b| {
            matches!(
                s.engine.buffer_state(*b),
                Some(BufferState::Scanning | BufferState::Submitted)
            )
        })
        .collect();
    let outputs = s.engine.capabilities().outputs.len();
    let planes = s.engine.capabilities().planes.len();
    Record::new("revoke_result")
        .field("first_attempt", format!("{first:?}"))
        .field("first_attempt_us", first_us)
        .field("second_attempt", format!("{second:?}"))
        .field("device_lost_events", lost)
        .field("released", list(released.iter().map(|b| b.0)))
        .field("still_busy", list(busy.iter().map(|b| b.0)))
        .field("outputs_after", outputs)
        .field("planes_after", planes)
        .field(
            "events",
            list(events.iter().map(|e| format!("{e:?}").replace(' ', ""))),
        )
        .emit();
    let lost_error = Err(Error::Backend(BackendError::DeviceLost));
    if first != lost_error {
        failures.push(format!(
            "first frame after revocation: {first:?}, expected DeviceLost"
        ));
    }
    if second != Err(Error::Plan(PlanError::UnknownOutput(s.output))) {
        failures.push(format!(
            "second frame after revocation: {second:?}, expected UnknownOutput({:?})",
            s.output
        ));
    }
    if lost != 1 {
        failures.push(format!("{lost} DeviceLost events, expected 1"));
    }
    for buffer in &on_screen {
        let count = released.iter().filter(|b| *b == buffer).count();
        if count != 1 {
            failures.push(format!(
                "buffer {} was on screen and released {count} times after the revocation",
                buffer.0
            ));
        }
    }
    for buffer in &pending {
        let count = released.iter().filter(|b| *b == buffer).count();
        if count != 1 {
            failures.push(format!(
                "pending buffer {} released {count} times after the revocation, expected 1",
                buffer.0
            ));
        }
    }
    if let Some(extra) = released
        .iter()
        .find(|b| !on_screen.contains(b) && !pending.contains(b))
    {
        failures.push(format!(
            "buffer {} released after the revocation but was not on screen",
            extra.0
        ));
    }
    if !busy.is_empty() {
        failures.push(format!(
            "buffers {} still submitted or scanning",
            list(busy.iter().map(|b| b.0))
        ));
    }
    if outputs != 0 || planes != 0 {
        failures.push(format!(
            "{outputs} outputs and {planes} planes still reported after the loss"
        ));
    }
    // The screen stays as the revocation left it, for a camera.
    hold_idle("revoke", o.seconds, &crate::stop::requested)?;
    print_resources("revoke", &usage);
    Ok(Outcome::new(
        &failures,
        format!(
            "{frames} frames on planes {}, then revoked: DeviceLost once, buffers {} released",
            first_plan.map_or("-".into(), |p| list(p.iter())),
            list(on_screen.iter().map(|b| b.0))
        ),
    ))
}

/// Seconds of commits on the original mode before `modeset` switches.
pub const MODESET_BEFORE_SECONDS: u64 = 1;

/// What one phase of `modeset` committed.
#[derive(Debug, Default)]
struct Phase {
    commits: u32,
    latched: u32,
    /// The error that ended the phase early, if any.
    error: Option<String>,
    /// A stop (SIGTERM, SIGINT) ended the phase.
    stopped: bool,
    /// Failures of the first frame's plan.
    plan_failures: Vec<String>,
}

/// A two-layer picture of [`commit_for`]: a framed full-screen bottom
/// buffer and a framed half-size top one in the middle.
struct Picture {
    /// Fill and edge of the bottom buffer.
    bottom: (u32, u32),
    /// Fill and edge of the top buffer.
    top: (u32, u32),
    /// What should be seen, for the `step` record.
    expect: &'static str,
}

/// The `two-planes` picture.
fn two_planes_picture(p: Palette) -> Picture {
    Picture {
        bottom: (p.blue, p.white),
        top: (p.red, p.yellow),
        expect:
            "blue full screen with white edge, red rectangle with yellow edge on top in the middle",
    }
}

/// Commits `picture` on the session's current size, flipping between two
/// buffers per layer, until `seconds` have passed (at least one commit),
/// and waits for each latch. Prints a `commit` record per latched frame.
fn commit_for(
    s: &mut Session,
    step: &str,
    seconds: u64,
    picture: &Picture,
) -> Result<Phase, String> {
    let size = s.size;
    let (w, h) = (size.width, size.height);
    let top_size = Size::new(w / 2, h / 2);
    let ((bottom, bottom_edge), (top, top_edge)) = (picture.bottom, picture.top);
    // Two buffers per layer: [bottom, top] of even frames, then of odd ones.
    let mut pairs = [[BufferId(0); 2]; 2];
    for pair in &mut pairs {
        pair[0] = framed(s, 0, size, XRGB, bottom, bottom_edge)?;
        pair[1] = framed(s, 1, top_size, XRGB, top, top_edge)?;
    }
    Record::new("step")
        .field("label", step)
        .field("width", w)
        .field("height", h)
        .field("seconds", seconds)
        .field("expect", picture.expect)
        .emit();
    let mut phase = Phase::default();
    let deadline = Instant::now() + Duration::from_secs(seconds.min(crate::stop::MAX_SECONDS));
    let mut n = 0usize;
    loop {
        if crate::stop::requested() {
            phase.stopped = true;
            break;
        }
        let current = pairs[n % 2];
        // The buffers flipped away from in the last frame are released
        // with that frame's successor's latch; never commit them busy.
        let ready_by = Instant::now() + LATCH_TIMEOUT;
        while current
            .iter()
            .any(|id| s.engine.buffer_state(*id) != Some(BufferState::Ready))
        {
            if Instant::now() >= ready_by {
                phase.error = Some(format!("{step}: frame {n}: buffers not released in time"));
                return Ok(phase);
            }
            match s.wait(LATCH_TIMEOUT / 10).and_then(|()| s.drain()) {
                Ok(_) => {}
                Err(e) if e == crate::stop::STOPPED => {
                    phase.stopped = true;
                    return Ok(phase);
                }
                Err(e) => {
                    phase.error = Some(format!("{step}: {e}"));
                    return Ok(phase);
                }
            }
        }
        if n >= 2 {
            // Back to writable and ready, as a producer reuses a buffer
            // (its producer expects a draw between two releases); the
            // content stays as drawn.
            // With `--precompose` the bottom buffer is redrawn whole: the
            // engine blended the top layer into it (design §3.1).
            for (layer, id) in current.into_iter().enumerate() {
                let ops = if s.precomposes() && layer == crate::precompose::DESTINATION_LAYER {
                    framed_ops(size, bottom, bottom_edge)
                } else {
                    Vec::new()
                };
                if let Err(e) = s.redraw(id, &ops) {
                    phase.error = Some(format!("{step}: frame {n}: {e}"));
                    return Ok(phase);
                }
            }
        }
        let layers = [
            Layer::new(current[0], whole(size), whole(size), 0),
            Layer::new(current[1], whole(top_size), at(w / 4, h / 4, top_size), 1),
        ];
        match s.present(&layers) {
            Ok(shown) => {
                phase.commits += 1;
                if n == 0 {
                    s.print_plan(step, &layers, &shown.plan);
                    phase.plan_failures = check_frame_plan(s, step, &layers, &shown);
                }
                print_commit(step, &shown);
                phase.latched += 1;
            }
            Err(e) if e == crate::stop::STOPPED => {
                // Stopped before the commit was made.
                phase.stopped = true;
                break;
            }
            Err(e) => {
                // Validated or committed, but not latched.
                phase.commits += 1;
                phase.error = Some(format!("{step}: frame {n}: {e}"));
                break;
            }
        }
        n += 1;
        if Instant::now() >= deadline {
            break;
        }
    }
    Ok(phase)
}

fn mode_size(mode: &drm::control::Mode) -> Size {
    let (w, h) = mode.size();
    Size::new(u32::from(w), u32::from(h))
}

/// `modeset`: commit on the connector's current mode, switch to the first
/// other mode the sink offers that the device accepts, re-plan on the new
/// size and keep committing for `--seconds`, then put the original mode
/// back. BLOCKED when the connector offers only one mode.
pub fn modeset(o: &Options) -> Result<Outcome, String> {
    use crate::modeset::{blocked_reason, candidates, ModeKey, Switcher};
    use drm::control::Device as _;

    let mut s = Session::open(o, "modeset")?;
    let p = s.palette;
    let usage = Usage::now();
    let pairing = s.pairing()?;
    let original = pairing.mode;
    let current = ModeKey::of(&original);
    let modes: Vec<drm::control::Mode> = s
        .engine
        .backend()
        .card()
        .get_connector(pairing.handle, false)
        .map_err(|e| format!("connector {}: {e}", pairing.connector))?
        .modes()
        .to_vec();
    let keys: Vec<ModeKey> = modes.iter().map(ModeKey::of).collect();
    Record::new("connector_modes")
        .field("connector", &pairing.connector)
        .field("current", current.text())
        .field("count", modes.len())
        .field("modes", list(keys.iter().map(ModeKey::text)))
        .emit();
    if let Some(reason) = blocked_reason(current, &keys) {
        print_resources("modeset", &usage);
        return Ok(Outcome::blocked(reason));
    }
    let tries = match &o.target_mode {
        Some(request) => vec![request.select(current, &keys)?],
        None => candidates(current, &keys),
    };
    let mut switcher = Switcher::new(s.engine.backend().card(), &pairing)
        .map_err(|e| format!("mode switch objects: {e}"))?;
    let mut target = None;
    let mut refused = Vec::new();
    for index in tries {
        let tested = switcher.test(s.engine.backend().card(), &modes[index]);
        Record::new("mode_candidate")
            .field("index", index)
            .field("mode", keys[index].text())
            .field("name", modes[index].name().to_string_lossy())
            .field(
                "test_only",
                match &tested {
                    Ok(()) => "ok".to_string(),
                    Err(e) => e.to_string(),
                },
            )
            .emit();
        if tested.is_ok() {
            target = Some(modes[index]);
            break;
        }
        refused.push(keys[index].text());
    }
    let Some(target) = target else {
        switcher.release(s.engine.backend().card(), false);
        print_resources("modeset", &usage);
        return Ok(Outcome::new(
            &[format!(
                "no mode other than {} passed TEST_ONLY (refused: {})",
                current.text(),
                list(refused.iter())
            )],
            String::new(),
        ));
    };
    let wanted = ModeKey::of(&target);

    let mut failures = Vec::new();
    let before = commit_for(
        &mut s,
        "modeset-before",
        MODESET_BEFORE_SECONDS,
        &two_planes_picture(o.palette),
    )?;
    failures.extend(before.plan_failures.iter().cloned());
    failures.extend(before.error.iter().cloned());
    if before.latched == 0 && !before.stopped && failures.is_empty() {
        failures.push("no latch on the original mode".into());
    }
    let mut switch_us = None;
    let mut after = Phase::default();
    if failures.is_empty() && !before.stopped {
        // Events the frames before left queued belong to the before phase.
        if let Err(e) = crate::modeset::drain_before_switch(&mut s) {
            failures.push(format!("draining before the switch: {e}"));
        }
        let blank = [fill(whole(mode_size(&target)), p.black)];
        match switcher.switch(s.engine.backend().card(), "switch", &target, &blank) {
            Ok(us) => switch_us = Some(us),
            Err(e) => failures.push(format!("switch to {}: {e}", wanted.text())),
        }
    }
    if switch_us.is_some() {
        // A new engine on the same descriptor finds the new mode; its plan
        // is made for the new size.
        let replanned = s.reopen().and_then(|()| {
            Record::new("replan")
                .field("width", s.size.width)
                .field("height", s.size.height)
                .field("refresh_mhz", s.refresh_mhz)
                .emit();
            if s.size != mode_size(&target) {
                return Err(format!(
                    "the engine reports {}x{} after the switch to {}",
                    s.size.width,
                    s.size.height,
                    wanted.text()
                ));
            }
            commit_for(
                &mut s,
                "modeset-after",
                o.seconds,
                &two_planes_picture(o.palette),
            )
        });
        match replanned {
            Ok(phase) => after = phase,
            Err(e) => failures.push(e),
        }
        failures.extend(after.plan_failures.iter().cloned());
        failures.extend(after.error.iter().cloned());
        if after.latched == 0 && !after.stopped && failures.is_empty() {
            failures.push(format!("no latch after the switch to {}", wanted.text()));
        }
    }
    // Put the original mode back, whatever happened after the switch.
    let mut restored = "-".to_string();
    if switch_us.is_some() {
        let blank = [fill(whole(mode_size(&original)), p.black)];
        let card = s.engine.backend().card();
        if let Err(e) = switcher.switch(card, "restore", &original, &blank) {
            failures.push(format!("restore {}: {e}", current.text()));
        }
        restored = card
            .get_crtc(pairing.crtc)
            .ok()
            .and_then(|c| c.mode())
            .map_or("-".to_string(), |m| ModeKey::of(&m).text());
        if restored != current.text() {
            failures.push(format!(
                "the CRTC runs {restored} after the restore, not {}",
                current.text()
            ));
        }
    }
    switcher.release(s.engine.backend().card(), switch_us.is_some());
    Record::new("modeset_result")
        .field("from", current.text())
        .field("to", wanted.text())
        .field("refused", list(refused.iter()))
        .field("before_commits", before.commits)
        .field("before_latched", before.latched)
        .field(
            "switch_us",
            switch_us.map_or("-".to_string(), |us| us.to_string()),
        )
        .field("after_commits", after.commits)
        .field("after_latched", after.latched)
        .field("restored", &restored)
        .emit();
    // A stop before anything was checked after the switch is a cut-off.
    let cut_off = failures.is_empty()
        && ((before.stopped && switch_us.is_none()) || (after.stopped && after.latched == 0));
    if cut_off {
        return Err(crate::stop::STOPPED.into());
    }
    print_resources("modeset", &usage);
    Ok(Outcome::new(
        &failures,
        format!(
            "{} -> {}: {} commits latched before, {} after the switch; {} restored",
            current.text(),
            wanted.text(),
            before.latched,
            after.latched,
            current.text()
        ),
    ))
}

/// How long the engine has to report the loss of the display, from the
/// frame offered after it.
pub const RECOVERY_BUDGET: Duration = Duration::from_secs(2);

/// The engine's own latch timeout in `recovery`, in milliseconds of the
/// harness's clock (`Engine::advance_time`), well inside the budget.
pub const RECOVERY_LATCH_TIMEOUT_MS: u64 = 500;

/// The picture of the run after the recovery, unlike the one before the
/// loss, so that a picture tells the two apart.
fn recovered(p: Palette) -> Picture {
    Picture {
        bottom: (p.green, p.white),
        top: (p.yellow, p.blue),
        expect:
            "green full screen with white edge, yellow rectangle with blue edge on top in the middle",
    }
}

/// Validates and commits one frame of `buffers` (bottom, top) without
/// waiting for anything.
fn offer(
    s: &mut Session,
    buffers: [BufferId; 2],
) -> Result<composition_core::SubmissionId, String> {
    let size = s.size;
    let (w, h) = (size.width, size.height);
    let top_size = Size::new(w / 2, h / 2);
    let layers = [
        Layer::new(buffers[0], whole(size), whole(size), 0),
        Layer::new(buffers[1], whole(top_size), at(w / 4, h / 4, top_size), 1),
    ];
    s.tick();
    let frame = s.frame(&layers);
    let plan = s
        .validate_frame(&frame)
        .map_err(|e| format!("validate: {}", describe(&e)))?;
    s.commit_frame(&frame, &plan)
        .map_err(|e| format!("commit: {}", describe(&e)))
}

/// Offers one frame of `buffers` (bottom, top) after the loss and waits up
/// to [`RECOVERY_BUDGET`] for the engine's answer, telling it the time as
/// it goes so that its latch timeout can fire. Prints a `loss_attempt`
/// record; returns the answer and how long it took in milliseconds.
fn loss_attempt(
    s: &mut Session,
    step: &str,
    buffers: [BufferId; 2],
) -> (crate::recovery::Report, u64, Vec<DisplayEvent>) {
    use crate::recovery::{report_of, Report};

    let started = Instant::now();
    let committed = offer(s, buffers);
    let mut events = Vec::new();
    let report = match committed {
        Err(e) => Report::Error(e),
        Ok(submission) => loop {
            s.tick();
            match s.drain() {
                Ok(seen) => events.extend(seen),
                Err(e) => break Report::Error(e),
            }
            if let Some(report) = report_of(submission, &events) {
                break report;
            }
            let deadline = started + RECOVERY_BUDGET;
            let now = Instant::now();
            if now >= deadline {
                break Report::Silent;
            }
            let slice = (deadline - now).min(LATCH_TIMEOUT / 10);
            if let Err(e) = s.engine.backend().wait_for_events(Some(slice)) {
                break Report::Error(format!("poll: {e}"));
            }
        },
    };
    let after_ms = micros(started.elapsed()) / 1000;
    // What came with the error (a DeviceLost, releases), for the record.
    events.extend(s.drain().unwrap_or_default());
    let failures: Vec<String> = s
        .engine
        .backend_mut()
        .take_failures()
        .map(|f| format!("{f:?}").replace(' ', ""))
        .collect();
    let backend = s.engine.backend();
    Record::new("loss_attempt")
        .field("step", step)
        .field("report", report.text())
        .field("after_ms", after_ms)
        .field("backend_failures", list(failures.iter()))
        .field("device_lost", backend.is_lost())
        .field("pending_latch", backend.pending_latch(s.output).is_some())
        .field(
            "events",
            list(events.iter().map(|e| format!("{e:?}").replace(' ', ""))),
        )
        .emit();
    (report, after_ms, events)
}

/// Turns the CRTC of `pairing` back on with its original mode if it is
/// off, with the `modeset` scenario's own commit (a black buffer on the
/// primary plane). Returns whether it is on afterwards, `None` if that
/// cannot be read.
fn ensure_on(card: &composition_drm::Card, pairing: &crate::session::Pairing) -> Option<bool> {
    use crate::recovery::crtc_active;

    let active = crtc_active(card, pairing.crtc).ok();
    if active != Some(false) {
        return active;
    }
    let black = [fill(whole(mode_size(&pairing.mode)), colour::BLACK)];
    match crate::modeset::Switcher::new(card, pairing) {
        Ok(mut switcher) => {
            let switched = switcher.switch(card, "restore", &pairing.mode, &black);
            switcher.release(card, switched.is_ok());
        }
        Err(e) => Record::new("error")
            .field("scenario", "recovery")
            .field("message", format!("restore the CRTC: {e}"))
            .emit(),
    }
    crtc_active(card, pairing.crtc).ok()
}

/// `recovery`: commit the two-planes picture for `--seconds`, lose the
/// display (`--loss master`: another descriptor takes DRM master and turns
/// the CRTC off; `--loss disable`: the CRTC is turned off on the engine's
/// descriptor), check that the engine reports the loss within
/// [`RECOVERY_BUDGET`] and holds no buffer afterwards, then take master
/// back, start a new engine run and check that it latches for `--seconds`.
pub fn recovery(o: &Options) -> Result<Outcome, String> {
    use crate::recovery::{
        busy, judge, open_master, result_text, states_text, turn_off, Findings, Loss,
    };
    use crate::source::Source;
    use drm::Device as _;

    let device = match (&o.source, o.loss) {
        (Source::Master { device }, _) => Some(device.clone()),
        (_, Loss::Master) => {
            return Err(
                "recovery --loss master needs --source master: the engine's \
                        descriptor must be the DRM master that is lost"
                    .into(),
            )
        }
        _ => None,
    };
    let mut s = Session::open(o, "recovery")?;
    let p = s.palette;
    let usage = Usage::now();
    s.engine.set_latch_timeout(Some(RECOVERY_LATCH_TIMEOUT_MS));
    let pairing = s.pairing()?;
    let crtc = pairing.crtc;
    let size = s.size;
    let top_size = Size::new(size.width / 2, size.height / 2);
    // The frames offered after the loss, drawn while the display is there.
    let mut after_loss = [[BufferId(0); 2]; 2];
    for pair in &mut after_loss {
        pair[0] = framed(&mut s, 0, size, XRGB, p.grey, p.black)?;
        pair[1] = framed(&mut s, 1, top_size, XRGB, p.grey, p.black)?;
    }
    // `--provoke pending-loss`: one more frame, committed just before the
    // loss. Its buffers exist only then, so the default run is unchanged.
    let pending_pair = if o.provoke == Provoke::PendingLoss {
        Some([
            framed(&mut s, 0, size, XRGB, p.grey, p.black)?,
            framed(&mut s, 1, top_size, XRGB, p.grey, p.black)?,
        ])
    } else {
        None
    };
    Record::new("hold")
        .field("step", "recovery-before")
        .field("seconds", o.seconds)
        .emit();
    let before = commit_for(
        &mut s,
        "recovery-before",
        o.seconds,
        &two_planes_picture(o.palette),
    )?;
    if before.stopped {
        // Nothing was lost yet, nothing checked.
        return Err(crate::stop::STOPPED.into());
    }
    let mut failures = before.plan_failures.clone();
    failures.extend(before.error.iter().cloned());
    if before.latched == 0 && failures.is_empty() {
        failures.push("no latch before the loss".into());
    }
    // Events the frames before the loss left queued are not the loss's:
    // take them now so `loss_attempt` lists only post-loss events.
    let _ = crate::recovery::drain_before_loss(&mut s);
    let on_screen: Vec<BufferId> = s
        .buffer_ids()
        .into_iter()
        .filter(|b| s.engine.buffer_state(*b) == Some(BufferState::Scanning))
        .collect();
    Record::new("before_loss")
        .field("commits", before.commits)
        .field("latched", before.latched)
        .field("on_screen", list(on_screen.iter().map(|b| b.0)))
        .emit();
    if !failures.is_empty() {
        print_resources("recovery", &usage);
        return Ok(Outcome::new(&failures, String::new()));
    }

    // `--provoke pending-loss`: commit one more frame and read no event, so
    // that the loss finds it pending.
    let pending = match pending_pair {
        Some(pair) => match offer(&mut s, pair) {
            Ok(submission) => {
                Record::new("pending_commit")
                    .field("submission", submission.0)
                    .emit();
                Some(submission)
            }
            Err(e) => {
                failures.push(format!(
                    "pending-loss: could not commit the pending frame: {e}"
                ));
                None
            }
        },
        None => None,
    };

    // The loss. The second descriptor is kept until master is taken back.
    let mut other = None;
    let made: Result<(), String> = match o.loss {
        Loss::Master => (|| {
            s.engine
                .backend()
                .card()
                .release_master_lock()
                .map_err(|e| format!("drop DRM master: {e}"))?;
            let device = device.as_deref().ok_or("no device node")?;
            let card =
                open_master(device).map_err(|e| format!("second descriptor as DRM master: {e}"))?;
            let off = turn_off(&card, crtc).map_err(|e| format!("CRTC off: {e}"));
            other = Some(card);
            off
        })(),
        Loss::Disable => {
            turn_off(s.engine.backend().card(), crtc).map_err(|e| format!("CRTC off: {e}"))
        }
    };
    Record::new("loss")
        .field("method", o.loss.name())
        .field("crtc", u32::from(crtc))
        .field("result", result_text(&made))
        .field(
            "crtc_active",
            crate::recovery::crtc_active(s.engine.backend().card(), crtc)
                .map_or("?".to_string(), |a| a.to_string()),
        )
        .emit();
    let (first, first_ms, mut seen_after_loss) = loss_attempt(&mut s, "after-loss", after_loss[0]);
    let mut master_back = None;
    let mut second = None;
    if o.loss == Loss::Master {
        // The other master goes; the engine's descriptor takes the role back.
        let closed = other.take().is_some();
        let back = s
            .engine
            .backend()
            .card()
            .acquire_master_lock()
            .map_err(|e| e.to_string());
        Record::new("master_back")
            .field("other_closed", closed)
            .field("result", result_text(&back))
            .emit();
        if back.is_ok() {
            let (report, _, seen) = loss_attempt(&mut s, "master-back", after_loss[1]);
            seen_after_loss.extend(seen);
            second = Some(report);
        }
        master_back = Some(back);
    }
    let pending_outcome = pending.map(|submission| {
        let outcome = crate::provoke::pending_outcome(submission, &seen_after_loss);
        Record::new("pending_at_loss")
            .field("submission", submission.0)
            .field("outcome", outcome.text())
            .emit();
        outcome
    });
    let states: Vec<(BufferId, Option<BufferState>)> = s
        .buffer_ids()
        .into_iter()
        .map(|b| (b, s.engine.buffer_state(b)))
        .collect();
    let still_busy = busy(&states);
    Record::new("buffers_after_loss")
        .field("states", states_text(&states))
        .field("busy", list(still_busy.iter().map(|b| b.0)))
        .emit();
    // The old engine goes, and its buffers with its descriptor.
    drop(s);

    // A new run, as a restarted application would make it: its first
    // commit is a modeset, which turns the CRTC on again.
    let (after, active_at_end) = match Session::open(o, "recovery") {
        Ok(mut s) => {
            Record::new("hold")
                .field("step", "recovery-after")
                .field("seconds", o.seconds)
                .emit();
            let after = commit_for(&mut s, "recovery-after", o.seconds, &recovered(o.palette))
                .unwrap_or_else(|e| Phase {
                    error: Some(e),
                    ..Phase::default()
                });
            (after, ensure_on(s.engine.backend().card(), &pairing))
        }
        Err(e) => {
            // Put the CRTC back on from a descriptor of its own, if one can
            // be master.
            let active = device
                .as_deref()
                .and_then(|d| open_master(d).ok())
                .and_then(|card| ensure_on(&card, &pairing));
            let after = Phase {
                error: Some(e),
                ..Phase::default()
            };
            (after, active)
        }
    };
    failures.extend(after.plan_failures);
    let (relatched, new_run_error, after_stopped) = (after.latched, after.error, after.stopped);
    // The last frame that latched: the one on screen before the loss, or
    // the master-back frame if the same engine latched it.
    let shown = if second == Some(crate::recovery::Report::Latched) {
        after_loss[1].to_vec()
    } else if let (Some(pair), Some(crate::provoke::PendingOutcome::Latched)) =
        (pending_pair, pending_outcome)
    {
        // The pending frame latched before the loss was seen: it is what
        // the display holds.
        pair.to_vec()
    } else {
        on_screen
    };
    let findings = Findings {
        loss: o.loss,
        made,
        first,
        second,
        busy: still_busy,
        shown,
        master_back,
        relatched,
        new_run_error,
        active_at_end,
    };
    failures.extend(judge(&findings, micros(RECOVERY_BUDGET) / 1000));
    Record::new("recovery_result")
        .field("loss", o.loss.name())
        .field("made", result_text(&findings.made))
        .field("first", findings.first.text())
        .field("first_ms", first_ms)
        .field("reported", findings.first.reported())
        .field(
            "second",
            findings
                .second
                .as_ref()
                .map_or("-".to_string(), |r| r.text()),
        )
        .field("still_busy", list(findings.busy.iter().map(|b| b.0)))
        .field("last_shown", list(findings.shown.iter().map(|b| b.0)))
        .field(
            "not_released",
            list(crate::recovery::kept(&findings).iter().map(|b| b.0)),
        )
        .field(
            "master_back",
            findings
                .master_back
                .as_ref()
                .map_or("-".to_string(), result_text),
        )
        .field("relatched", findings.relatched)
        .field("pending_at_loss", pending_outcome.map_or("-", |p| p.text()))
        .field(
            "crtc_active_end",
            findings
                .active_at_end
                .map_or("?".to_string(), |a| a.to_string()),
        )
        .emit();
    if after_stopped && relatched == 0 && findings.new_run_error.is_none() {
        // Stopped before the new run showed anything: not checked.
        return Err(crate::stop::STOPPED.into());
    }
    print_resources("recovery", &usage);
    Ok(Outcome::new(
        &failures,
        format!(
            "{} loss reported as {} after {first_ms} ms; no buffer held beyond \
             the last latched frame ({}); a new run latched {relatched} commits{}",
            o.loss.name(),
            findings.first.text(),
            list(findings.shown.iter().map(|b| b.0)),
            pending_outcome.map_or(String::new(), |p| format!(
                "; {}",
                crate::provoke::pending_reason(p)
            ))
        ),
    ))
}

#[cfg(test)]
mod tests {
    #[test]
    fn palette_pictures_use_the_selected_colours_and_harness_is_unchanged() {
        let h = two_planes_picture(Palette::HARNESS);
        assert_eq!(h.bottom, (0xFF00_2080, 0xFFFF_FFFF));
        assert_eq!(h.top, (0xFFE0_1010, 0xFFF0_E000));
        let r = recovered(Palette::HARNESS);
        assert_eq!(r.bottom, (0xFF10_C010, 0xFFFF_FFFF));
        assert_eq!(r.top, (0xFFF0_E000, 0xFF00_2080));
        let c = two_planes_picture(Palette::CAMERA);
        assert_eq!(c.bottom, (0xFF00_1860, 0xFF80_8080));
        assert_eq!(c.top, (0xFFA0_0808, 0xFFA0_9000));
        let r = recovered(Palette::CAMERA);
        assert_eq!(r.bottom, (0xFF08_9008, 0xFF80_8080));
        assert_eq!(r.top, (0xFFA0_9000, 0xFF00_1860));
    }

    use super::*;

    fn frame_times(flip_clock: FlipClock, latched: Option<u64>) -> String {
        FrameTimes {
            submission: SubmissionId(7),
            commit_start_ns: 5_000_000_123,
            commit_us: 12_400,
            flip_clock,
            latch: latched.map(|s| LatchInfo {
                output: composition_core::OutputId(1),
                submission: SubmissionId(s),
                sequence: 4_000_000_000,
                timestamp: Duration::new(5, 16_667_000),
            }),
            latency_us: latched.map(|_| 16_900),
        }
        .record()
        .to_string()
    }

    #[test]
    fn frame_times_record_has_every_field() {
        assert_eq!(
            frame_times(FlipClock::Monotonic, Some(7)),
            "frame_times step=rotate submission=7 commit_start_ns=5000000123 commit_us=12400 \
             flip_clock=monotonic flip_ns=5016667000 flip_sequence=4000000000 latency_us=16900"
        );
    }

    #[test]
    fn frame_times_record_without_a_usable_flip_time_has_dashes() {
        // Another clock: no time, but the sequence number has no clock.
        for (clock, name) in [(FlipClock::Other, "other"), (FlipClock::Unknown, "unknown")] {
            let line = frame_times(clock, Some(7));
            let want = format!(" flip_clock={name} flip_ns=- flip_sequence=4000000000 latency_us=");
            assert!(line.contains(&want), "{line}");
        }
        // The last latch is an earlier frame's: not this frame's flip.
        let line = frame_times(FlipClock::Monotonic, Some(6));
        assert!(line.contains(" flip_ns=- flip_sequence=- "), "{line}");
        // Never latched.
        let line = frame_times(FlipClock::Monotonic, None);
        assert!(
            line.ends_with(" flip_ns=- flip_sequence=- latency_us=-"),
            "{line}"
        );
    }

    #[test]
    fn flip_clock_follows_the_capability() {
        assert_eq!(FlipClock::from_capability(Some(1)), FlipClock::Monotonic);
        assert_eq!(FlipClock::from_capability(Some(0)), FlipClock::Other);
        assert_eq!(FlipClock::from_capability(None), FlipClock::Unknown);
    }

    /// `rotate` needs a DRM device, so its source is checked: the record is
    /// made in one place, only when `--frame-records` gave a clock.
    #[test]
    fn frame_times_is_printed_only_behind_the_flag() {
        let source = include_str!("scenarios.rs");
        let code = &source[..source.find("#[cfg(test)]\nmod tests").unwrap()];
        assert_eq!(code.matches("\"frame_times\"").count(), 1);
        assert_eq!(
            code.matches("FrameTimes {\n                submission,")
                .count(),
            1
        );
        assert_eq!(
            code.matches("let frame_records = o.frame_records.then(")
                .count(),
            1
        );
        let gate = code.find("(Some(flip_clock), Some(commit_start_ns)) = (frame_records,");
        assert!(
            gate.unwrap()
                < code
                    .find("FrameTimes {\n                submission,")
                    .unwrap()
        );
    }

    /// Two chains of one buffer each: buffer 1 (layer 0), buffer 2
    /// (layer 1), as `rotate` builds them.
    fn rotated_pair() -> (RotateState, [Vec<Rotated>; 2]) {
        let mut state = RotateState::default();
        let mut chains: [Vec<Rotated>; 2] = [Vec::new(), Vec::new()];
        for (c, id) in [(0, BufferId(1)), (1, BufferId(2))] {
            state.where_is.insert(id, (c, 0));
            chains[c].push(Rotated {
                id,
                life: Life::Idle,
                band: None,
            });
        }
        (state, chains)
    }

    #[test]
    fn a_blended_buffer_released_at_the_blend_is_no_violation() {
        // `--precompose`: submission 1 shows buffer 1 only; buffer 2 was
        // blended into it and is released when the blend returns, before
        // the latch.
        let (mut state, mut chains) = rotated_pair();
        state
            .submissions
            .insert(1, (Instant::now(), 0, vec![BufferId(1)]));
        chains[0][0].life = Life::Submitted(1);
        chains[1][0].life = Life::Submitted(1);
        state.blending.push(BufferId(2));
        state.on_event(
            &mut chains,
            DisplayEvent::Released {
                buffer: BufferId(2),
            },
            0,
        );
        assert_eq!(chains[1][0].life, Life::Idle);
        assert_eq!((state.releases, state.blend_releases), (1, 1));
        assert!(state.blending.is_empty());
        state.on_event(
            &mut chains,
            DisplayEvent::Presented {
                output: composition_core::OutputId(1),
                submission: composition_core::SubmissionId(1),
            },
            0,
        );
        assert_eq!(chains[0][0].life, Life::Latched(1));
        assert_eq!(state.violations, 0);
        // A second release of the blended buffer is a violation again.
        state.on_event(
            &mut chains,
            DisplayEvent::Released {
                buffer: BufferId(2),
            },
            0,
        );
        assert_eq!(state.violations, 1);
    }

    #[test]
    fn without_blending_an_early_release_stays_a_violation() {
        let (mut state, mut chains) = rotated_pair();
        chains[1][0].life = Life::Submitted(1);
        state.on_event(
            &mut chains,
            DisplayEvent::Released {
                buffer: BufferId(2),
            },
            0,
        );
        assert_eq!(state.violations, 1);
        assert_eq!(state.blend_releases, 0);
    }

    #[test]
    fn rotate_without_the_overlay_option_is_as_before() {
        let (size, top_at) = (Size::new(64, 32), at(16, 8, Size::new(32, 16)));
        let ids = [BufferId(1), BufferId(2)];
        let old = [
            Layer::new(ids[0], whole(size), whole(size), 0),
            Layer::new(ids[1], whole(Size::new(32, 16)), top_at, 1),
        ];
        for p in [Palette::HARNESS, Palette::CAMERA] {
            for overlay in [None, Some(Overlay::Opaque)] {
                assert_eq!(overlay_content(p, overlay), (XRGB, p.red));
                assert_eq!(rotate_layers(ids, size, top_at, overlay), old);
            }
        }
        // No `overlay=` field: the line ends with `expect`, as it did.
        assert_eq!(
            rotate_step(600, 3, 16_667, None).to_string(),
            "step label=rotate frames=600 buffers_per_plane=3 period_us=16667 \
             expect=\"white bars sweep across the blue background and the red rectangle\""
        );
    }

    #[test]
    fn rotate_overlay_option_names_the_kind_last() {
        let plain = rotate_step(600, 3, 16_667, None).to_string();
        for overlay in [Overlay::Opaque, Overlay::Premultiplied] {
            assert_eq!(
                rotate_step(600, 3, 16_667, Some(overlay)).to_string(),
                format!("{plain} overlay={}", overlay.name())
            );
        }
    }

    #[test]
    fn rotate_premultiplied_overlay_is_argb_and_blended() {
        for p in [Palette::HARNESS, Palette::CAMERA] {
            let content = overlay_content(p, Some(Overlay::Premultiplied));
            assert_eq!(content, (ARGB, p.red_half_premultiplied));
            // The bar is `white`: opaque in both palettes.
            assert_eq!(p.white >> 24, 0xFF);
        }
        let top_at = at(16, 8, Size::new(32, 16));
        let ids = [BufferId(1), BufferId(2)];
        let layers = rotate_layers(ids, Size::new(64, 32), top_at, Some(Overlay::Premultiplied));
        assert_eq!(layers[0].blend, BlendMode::Opaque);
        assert_eq!(layers[1].blend, BlendMode::Premultiplied);
    }

    #[test]
    fn framed_ops_draw_what_framed_draws() {
        let size = Size::new(64, 32);
        let ops = framed_ops(size, 1, 2);
        assert_eq!(ops.len(), 2);
        assert!(matches!(ops[0], Op::Fill { rect, colour: 1 } if rect == whole(size)));
        assert!(matches!(
            ops[1],
            Op::Border { rect, thickness: 8, colour: 2 } if rect == whole(size)
        ));
    }

    #[test]
    fn revoke_holds_the_screen_for_seconds() {
        let started = Instant::now();
        assert!(hold_idle("revoke", 1, &|| false).unwrap());
        assert!(started.elapsed() >= Duration::from_millis(990));
        let started = Instant::now();
        assert!(hold_idle("revoke", 0, &|| false).unwrap());
        assert!(started.elapsed() < Duration::from_millis(500));
    }

    #[test]
    fn a_stop_ends_the_revoke_hold_at_once() {
        let started = Instant::now();
        let ended = hold_idle("revoke", 3600, &|| true);
        assert_eq!(ended, Ok(false));
        assert!(started.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn the_recovered_picture_differs_where_a_picture_is_judged() {
        // The corner (bottom fill) and the centre (top fill) both change.
        assert_ne!(
            recovered(Palette::HARNESS).bottom.0,
            two_planes_picture(Palette::HARNESS).bottom.0
        );
        assert_ne!(
            recovered(Palette::HARNESS).top.0,
            two_planes_picture(Palette::HARNESS).top.0
        );
        assert_ne!(
            recovered(Palette::HARNESS).expect,
            two_planes_picture(Palette::HARNESS).expect
        );
    }

    #[test]
    fn the_engine_latch_timeout_fires_inside_the_budget() {
        assert!(Duration::from_millis(RECOVERY_LATCH_TIMEOUT_MS) < RECOVERY_BUDGET);
        // Polled in slices of LATCH_TIMEOUT / 10, so it is seen in time.
        assert!(
            Duration::from_millis(RECOVERY_LATCH_TIMEOUT_MS) + LATCH_TIMEOUT / 10 < RECOVERY_BUDGET
        );
    }

    #[test]
    fn a_stop_keeps_what_the_checks_found() {
        let failed = Outcome::with_stop(&["no event".to_string()], "ok".into(), true);
        assert!(!failed.pass && failed.stopped);
        assert_eq!(failed.reason, "no event");
        let passed = Outcome::with_stop(&[], "ok".into(), true);
        assert!(passed.pass && passed.stopped);
    }
}
