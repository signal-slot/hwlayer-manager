//! SoW §3.3: "Plan must bind resource assignment to the validated output
//! configuration". This file tests the binding of a `Plan` to the frame, the
//! output and the engine it was made for, and what a refused commit leaves
//! behind. Invalidation after a capability, resource or output change is
//! tested in `sow3_plan_invalidation.rs` and is not repeated here.
//!
//! HOST EVIDENCE ONLY. The fake backend has no hardware, timing or driver;
//! nothing here is milestone evidence.
//!
//! What the engine does (read from `engine.rs` `commit_untraced` and
//! `planner.rs` `Plan::matches`, then observed by these tests):
//! - A plan carries the output, a 64-bit FNV fingerprint of the frame (output,
//!   layer count, and per layer buffer, source, destination, z-order, alpha,
//!   blend, transform) and a capability generation. A commit with a different
//!   frame or output returns `Error::PlanMismatch`.
//! - Committing the same plan and frame twice is allowed: the plan is `Copy`
//!   and is not consumed. The second commit is judged by the buffer state
//!   machine, not by the plan.
//!
//! Gaps (each is an `#[ignore = "gap: ..."]` test; `crates/*/src` is unchanged):
//! - A plan carries no identity of the engine that made it. Its generation is
//!   a per-engine counter, so a plan from engine X committed on engine Y is
//!   accepted when Y has the same generation and the frame matches, even
//!   though Y's capabilities may differ. Whether to add an engine id is an
//!   owner decision (API shape).
//! - Observed: engine Y with ONE output accepted a plan (and frame) for output
//!   1 made by engine X with two; `commit` never checks the plan's output or
//!   assignments against the committing engine's own capabilities. Recorded
//!   by the second ignored test.
//! - The fingerprint ignores the buffer *contents* and buffer metadata: a
//!   plan stays valid if a buffer id is re-registered with other metadata;
//!   see sow3_metadata_immutable.rs (one test pins current behaviour, one
//!   ignored test records the gap). Whether to invalidate is undecided (owner).

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, Rect, Size, Trace, TraceEvent, Zpos,
};
use composition_fake::FakeBackend;

const OUT0: OutputId = OutputId(0);
const OUT1: OutputId = OutputId(1);
const FULL: Rect = Rect::new(0, 0, 640, 480);
const A: BufferId = BufferId(1);
const B: BufferId = BufferId(2);
const C: BufferId = BufferId(3);

/// Counts trace entries; a refused commit adds exactly its own `Commit` entry.
#[derive(Default)]
struct Count {
    entries: Vec<String>,
}

impl Trace for Count {
    fn record(&mut self, _at: u64, event: TraceEvent<'_>) {
        self.entries.push(format!("{event:?}"));
    }
}

fn plane(id: u32, kind: PlaneKind, zpos: i32, outputs: u32) -> PlaneCaps {
    let mut p = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs,
        zpos: Zpos::Fixed(zpos),
        blend_modes: BlendMode::Opaque.mask(),
        ..PlaneCaps::default()
    };
    p.formats
        .push(FormatModifier::linear(PixelFormat::ARGB8888))
        .unwrap();
    p
}

/// One plane per output (mask bit per output index), `outputs` outputs.
fn caps(outputs: u32) -> Capabilities {
    let mut c = Capabilities::default();
    for i in 0..outputs {
        c.outputs
            .push(OutputCaps {
                id: OutputId(i),
                size: Size::new(640, 480),
                refresh_mhz: 60_000,
            })
            .unwrap();
        c.planes
            .push(plane(10 + i, PlaneKind::Primary, 0, 1 << i))
            .unwrap();
    }
    c
}

fn engine(outputs: u32) -> Engine<FakeBackend, Count> {
    let mut e = Engine::new(FakeBackend::new(caps(outputs))).with_trace(Count::default());
    for id in [A, B, C] {
        e.register_buffer(
            id,
            BufferInfo {
                size: Size::new(640, 480),
                format: PixelFormat::ARGB8888,
                modifier: Modifier::LINEAR,
            },
        )
        .unwrap();
        e.finish_write(id).unwrap();
    }
    e
}

fn layer(buffer: BufferId) -> Layer {
    Layer::new(buffer, FULL, FULL, 0)
}

fn frame(output: OutputId, layers: &[Layer]) -> Frame<'_> {
    Frame { output, layers }
}

fn drain(e: &mut Engine<FakeBackend, Count>) -> Vec<DisplayEvent> {
    let mut v = Vec::new();
    while let Some(ev) = e.poll_event().unwrap() {
        v.push(ev);
    }
    v
}

/// Everything a refused commit must leave alone.
#[derive(Debug, PartialEq)]
struct Snapshot {
    states: [Option<BufferState>; 3],
    commits: u32,
    pending: [Option<composition_core::SubmissionId>; 2],
}

fn snapshot(e: &Engine<FakeBackend, Count>) -> Snapshot {
    Snapshot {
        states: [A, B, C].map(|b| e.buffer_state(b)),
        commits: e.backend().commit_count(),
        pending: [OUT0, OUT1].map(|o| e.backend().pending(o)),
    }
}

/// Runs a commit that must be refused with `want` and asserts no side effect
/// besides the one `Commit` trace entry.
fn refused(
    e: &mut Engine<FakeBackend, Count>,
    f: &Frame<'_>,
    plan: &composition_core::Plan,
    want: Error,
) {
    let before = snapshot(e);
    let traced = e.trace().entries.len();
    assert_eq!(e.commit(f, plan), Err(want));
    assert_eq!(snapshot(e), before, "buffer states or backend changed");
    assert_eq!(
        e.poll_event().unwrap(),
        None,
        "a refused commit made events"
    );
    let entries = &e.trace().entries;
    assert_eq!(entries.len(), traced + 1, "trace: {:?}", &entries[traced..]);
    assert!(entries[traced].starts_with("Commit"), "{}", entries[traced]);
}

// (a) different frame

#[test]
fn plan_is_refused_for_a_different_buffer() {
    let mut e = engine(1);
    let la = [layer(A)];
    let lb = [layer(B)];
    let plan = e.validate(&frame(OUT0, &la)).unwrap();
    refused(&mut e, &frame(OUT0, &lb), &plan, Error::PlanMismatch);
    // The plan is still good for its own frame afterwards.
    e.commit(&frame(OUT0, &la), &plan).unwrap();
}

#[test]
fn plan_is_refused_for_different_geometry() {
    let mut e = engine(1);
    let la = [layer(A)];
    let plan = e.validate(&frame(OUT0, &la)).unwrap();
    let mut moved = layer(A);
    moved.destination = Rect::new(0, 0, 320, 240);
    refused(&mut e, &frame(OUT0, &[moved]), &plan, Error::PlanMismatch);
    let mut cropped = layer(A);
    cropped.source = Rect::new(0, 0, 320, 240);
    refused(&mut e, &frame(OUT0, &[cropped]), &plan, Error::PlanMismatch);
}

#[test]
fn plan_is_refused_for_different_layer_attributes() {
    let mut e = engine(1);
    let la = [layer(A)];
    let plan = e.validate(&frame(OUT0, &la)).unwrap();
    let mut z = layer(A);
    z.z_order = 5;
    refused(&mut e, &frame(OUT0, &[z]), &plan, Error::PlanMismatch);
    let mut alpha = layer(A);
    alpha.alpha = 100;
    refused(&mut e, &frame(OUT0, &[alpha]), &plan, Error::PlanMismatch);
}

#[test]
fn plan_is_refused_for_a_different_layer_count() {
    let mut e = engine(1);
    let la = [layer(A)];
    let plan = e.validate(&frame(OUT0, &la)).unwrap();
    // An extra layer, and no layers at all.
    let two = [layer(A), layer(B)];
    refused(&mut e, &frame(OUT0, &two), &plan, Error::PlanMismatch);
    refused(&mut e, &frame(OUT0, &[]), &plan, Error::PlanMismatch);
}

// (b) different output

#[test]
fn plan_for_output_0_is_refused_on_output_1() {
    let mut e = engine(2);
    let l = [layer(A)];
    let plan = e.validate(&frame(OUT0, &l)).unwrap();
    // Same layers, other output.
    refused(&mut e, &frame(OUT1, &l), &plan, Error::PlanMismatch);
    // And the reverse.
    let plan1 = e.validate(&frame(OUT1, &l)).unwrap();
    refused(&mut e, &frame(OUT0, &l), &plan1, Error::PlanMismatch);
    // Each plan still commits on its own output.
    e.commit(&frame(OUT0, &l), &plan).unwrap();
}

// (c) different engine instance

#[test]
#[ignore = "gap: Engine::commit does not check the output against its own capabilities; a plan for output 1 from another engine is accepted by an engine with one output (owner decision: API shape)"]
fn plan_from_another_engine_with_other_capabilities_is_not_committed() {
    // X has two outputs and Y one: a plan for output 1 cannot be committed on
    // Y, because the frame names an output Y does not have. Whatever refuses
    // it, it must be refused and leave Y alone.
    let mut x = engine(2);
    let mut y = engine(1);
    let l = [layer(A)];
    let plan = x.validate(&frame(OUT1, &l)).unwrap();
    let before = snapshot(&y);
    let result = y.commit(&frame(OUT1, &l), &plan);
    assert!(result.is_err(), "{result:?}");
    assert_eq!(snapshot(&y), before);
    assert_eq!(y.poll_event().unwrap(), None);
}

#[test]
fn plan_from_another_engine_with_other_frame_is_refused() {
    let mut x = engine(1);
    let mut y = engine(1);
    let la = [layer(A)];
    let lb = [layer(B)];
    let plan = x.validate(&frame(OUT0, &la)).unwrap();
    refused(&mut y, &frame(OUT0, &lb), &plan, Error::PlanMismatch);
}

/// Observed: engine Y accepts X's plan when the frame matches and the
/// generations agree. Harmless here (same capabilities, same buffers) but the
/// plan names no engine, so with different capabilities Y would pass an
/// assignment it never validated to its backend.
#[test]
#[ignore = "gap: a Plan carries no engine identity; a same-generation plan from another engine is accepted (owner decision: API shape)"]
fn plan_from_another_engine_is_refused() {
    let mut x = engine(1);
    let mut y = engine(1);
    let l = [layer(A)];
    let plan = x.validate(&frame(OUT0, &l)).unwrap();
    assert!(y.commit(&frame(OUT0, &l), &plan).is_err());
}

#[test]
fn observed_plan_from_another_engine_with_same_state_is_accepted() {
    let mut x = engine(1);
    let mut y = engine(1);
    let l = [layer(A)];
    let plan = x.validate(&frame(OUT0, &l)).unwrap();
    // Records the real behaviour behind the gap above.
    assert!(y.commit(&frame(OUT0, &l), &plan).is_ok());
    assert_eq!(x.backend().commit_count(), 0, "X is untouched");
    assert_eq!(x.buffer_state(A), Some(BufferState::Ready));
}

// (d) committing the same plan twice

#[test]
fn committing_the_same_plan_twice_is_judged_by_buffer_state() {
    let mut e = engine(1);
    let l = [layer(A)];
    let f = frame(OUT0, &l);
    let plan = e.validate(&f).unwrap();
    let first = e.commit(&f, &plan).unwrap();
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));

    // Second commit while the first is pending: the engine does not consume
    // the plan; what it checks is the buffer. Whatever the outcome, no
    // buffer ends in an impossible state and no second submission appears
    // unless the first was replaced.
    let second = e.commit(&f, &plan);
    match second {
        Ok(id) => {
            assert!(id > first);
            assert_eq!(e.backend().commit_count(), 2);
        }
        Err(_) => {
            assert_eq!(e.backend().commit_count(), 1);
            assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
        }
    }
    drain(&mut e);
}

#[test]
fn a_plan_can_be_committed_again_once_the_buffer_is_idle() {
    let mut e = engine(1);
    let l = [layer(A)];
    let f = frame(OUT0, &l);
    let plan = e.validate(&f).unwrap();
    let first = e.commit(&f, &plan).unwrap();
    e.backend_mut().vsync();
    drain(&mut e);
    // Replace A by B so that A is released, then commit the old plan again.
    let lb = [layer(B)];
    let pb = e.validate(&frame(OUT0, &lb)).unwrap();
    e.commit(&frame(OUT0, &lb), &pb).unwrap();
    e.backend_mut().vsync();
    drain(&mut e);
    assert_eq!(e.buffer_state(A), Some(BufferState::Ready));
    let again = e.commit(&f, &plan).unwrap();
    assert!(again > first);
}

// (e) no side effects of a refusal are covered by `refused` above; this one
// checks the buffer state of a layer that would have been submitted.

#[test]
fn refused_commit_leaves_pending_frame_and_buffers_alone() {
    let mut e = engine(1);
    let la = [layer(A)];
    let lb = [layer(B)];
    let lc = [layer(C)];
    let pa = e.validate(&frame(OUT0, &la)).unwrap();
    e.commit(&frame(OUT0, &la), &pa).unwrap();
    let pb = e.validate(&frame(OUT0, &lb)).unwrap();
    // B's plan with C's frame: refused, A stays Submitted, B and C Ready.
    refused(&mut e, &frame(OUT0, &lc), &pb, Error::PlanMismatch);
    assert_eq!(e.buffer_state(A), Some(BufferState::Submitted));
    assert_eq!(e.buffer_state(B), Some(BufferState::Ready));
    assert_eq!(e.buffer_state(C), Some(BufferState::Ready));
}
