//! After every step of one sequence, what the engine says and what the
//! trace says tell apart the same four states of a buffer: desired,
//! submitted, hardware-latched, safely released (SoW §3.1 bullet 5).
//!
//! The engine must also keep them apart while they overlap: a submission
//! the hardware accepted proves neither that the frame is on screen nor
//! that the buffers it replaces are reusable (§3.1 bullet 4, spelled out in
//! `composition_core::presentation`). That is what the middle steps check:
//! after a commit there is a *submitted* frame and a *latched* one at the
//! same time, and no *released* buffer yet.
//!
//! One deterministic sequence on the fake backend, two frames, each with
//! two layers, with a [`Trace`] sink recording every entry. After each
//! step, three views are compared and must agree, at every step and not
//! only at the end:
//!
//! - what the engine reports: [`Engine::buffer_state`] per buffer, and the
//!   polled [`DisplayEvent`]s;
//! - what the fake hardware shows: the commit it holds pending, and the
//!   planes it scans out;
//! - what the trace says: the exact entries recorded since the previous
//!   step, and each submission's stage replayed from the whole log.
//!
//! Steps: validate only (*desired*: the plan names buffer-on-plane, the
//! display holds nothing, the trace has a `Validate` and no `Commit`);
//! commit (*submitted*: buffers `Submitted`, nothing scanned, no event, a
//! `Commit` entry and no `Latched`); a vertical blank (*latched*:
//! `Presented`, buffers `Scanning`, a `Latched` entry); validate and commit
//! the replacing frame (its buffers *submitted* while the old ones are
//! still *latched*, no `Released` yet); the replacement latches (the old
//! buffers *safely released*: `Released` events, buffers back to `Ready`
//! and writable again, `Released` trace entries attributed to the
//! submission that left the screen).
//!
//! The trace is checked as structured entries, not as `composition-trace`
//! lines: this crate has no dev-dependencies today, and adding one is a
//! manifest change outside this test. Writing these same entries as lines
//! and parsing them back is covered by
//! `crates/composition-trace/tests/round_trip.rs` and
//! `crates/composition-trace/tests/scenario_lines.rs`, which drive this
//! same fake.
//!
//! The exact entry sequences of single operations are pinned by
//! `tests/trace.rs`, their count relations by `tests/trace_counts.rs`;
//! this file pins the per-step agreement between the API view and the
//! trace view. It is a host test against the fake backend and says nothing
//! about hardware.

use std::collections::BTreeMap;

use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine,
    Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps,
    PlaneId, PlaneKind, Rect, Size, SubmissionId, Trace, TraceEvent, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 1280, 720);
const BOTTOM: PlaneId = PlaneId(31);
const TOP: PlaneId = PlaneId(41);

// Frame A: an RGB565 layer and an ARGB8888 layer. Frame B is the same with
// different buffers, so no buffer is in two frames at once.
const APP_A: BufferId = BufferId(1);
const SAFE_A: BufferId = BufferId(11);
const APP_B: BufferId = BufferId(2);
const SAFE_B: BufferId = BufferId(12);

const S1: SubmissionId = SubmissionId(1);
const S2: SubmissionId = SubmissionId(2);

/// The submission each buffer first belongs to: frame A to `S1`, frame B to
/// `S2`. This is the client's own knowledge (which frames it presented),
/// not something the trace carries; the trace carries the lifecycle of the
/// submission (see [`stages_of`]).
const OWNERS: [(BufferId, SubmissionId); 4] =
    [(APP_A, S1), (SAFE_A, S1), (APP_B, S2), (SAFE_B, S2)];

/// What a frame must occupy to be shown: plane, buffer, stacked position.
/// Used both for the plan (the desired state) and the scanout (the latched
/// state).
const SHOWS_A: [(PlaneId, BufferId, i32); 2] = [(BOTTOM, APP_A, 0), (TOP, SAFE_A, 1)];
const SHOWS_B: [(PlaneId, BufferId, i32); 2] = [(BOTTOM, APP_B, 0), (TOP, SAFE_B, 1)];

// ------------------------------------------------------------------ trace

/// An owned copy of a [`TraceEvent`]: the output is always `OUT`, and a
/// validate keeps its layer-to-plane assignment (the desired configuration).
#[derive(Clone, Debug, PartialEq, Eq)]
enum Entry {
    Check(Result<(), BackendError>),
    Validate(Result<Vec<(usize, PlaneId)>, Error>),
    Commit(Result<SubmissionId, Error>),
    Latched(SubmissionId),
    Released(BufferId, Option<SubmissionId>),
}

/// Records every entry with its time stamp. Entries this scenario must not
/// produce fail the test at once.
#[derive(Default)]
struct Recorder {
    log: Vec<(u64, Entry)>,
}

impl Recorder {
    /// The entries recorded since the first `skip` ones.
    fn since(&self, skip: usize) -> Vec<(u64, Entry)> {
        self.log[skip..].to_vec()
    }
}

impl Trace for Recorder {
    fn record(&mut self, at: u64, event: TraceEvent<'_>) {
        let entry = match event {
            TraceEvent::Check { result, .. } => Entry::Check(result),
            TraceEvent::Validate { result, .. } => {
                Entry::Validate(result.map(|a| a.iter().map(|x| (x.layer, x.plane)).collect()))
            }
            TraceEvent::Commit { result, .. } => Entry::Commit(result),
            TraceEvent::Latched { submission, .. } => Entry::Latched(submission),
            TraceEvent::Released { buffer, submission } => Entry::Released(buffer, submission),
            other => panic!("not part of this scenario: {other:?}"),
        };
        self.log.push((at, entry));
    }
}

/// Where a submission stands, as the trace log shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    /// Committed; the hardware has not latched it yet.
    Submitted,
    /// Latched; on screen.
    Latched,
    /// A later latch took it off screen and released its buffers.
    Replaced,
}

/// Replay the log into each committed submission's stage.
///
/// A `Commit(Ok(_))` opens a submission; a `Latched` closes its pending
/// period; the `Released` entries attributed to a submission that was on
/// screen tell that a later latch took it off. A submission can also end by
/// being dropped, which this scenario never does (the recorder refuses a
/// `Dropped` entry).
fn stages_of(log: &[(u64, Entry)]) -> BTreeMap<SubmissionId, Stage> {
    let mut stages = BTreeMap::new();
    for (_, entry) in log {
        match entry {
            Entry::Commit(Ok(s)) => {
                assert_eq!(
                    stages.insert(*s, Stage::Submitted),
                    None,
                    "{s:?} committed twice"
                );
            }
            Entry::Latched(s) => {
                assert_eq!(
                    stages.insert(*s, Stage::Latched),
                    Some(Stage::Submitted),
                    "{s:?} latched without having been committed"
                );
            }
            // The first release of an on-screen submission marks it replaced;
            // the further releases of the same one fall through.
            Entry::Released(_, Some(s)) if stages.get(s) == Some(&Stage::Latched) => {
                stages.insert(*s, Stage::Replaced);
            }
            _ => {}
        }
    }
    stages
}

/// Each buffer's display state, as far as the trace log can tell, using
/// [`OWNERS`] for the buffer-to-submission pairing. A buffer whose
/// submission was not committed yet is not held by the display.
fn trace_states(log: &[(u64, Entry)]) -> BTreeMap<BufferId, BufferState> {
    let stages = stages_of(log);
    let released: Vec<(BufferId, SubmissionId)> = log
        .iter()
        .filter_map(|(_, e)| match e {
            Entry::Released(b, Some(s)) => Some((*b, *s)),
            _ => None,
        })
        .collect();
    let mut states = BTreeMap::new();
    for (buffer, submission) in OWNERS {
        let state = match stages.get(&submission) {
            None => BufferState::Ready,
            Some(Stage::Submitted) => BufferState::Submitted,
            Some(Stage::Latched) => BufferState::Scanning,
            Some(Stage::Replaced) => {
                assert!(
                    released.contains(&(buffer, submission)),
                    "the trace must release {buffer:?} with {submission:?}"
                );
                BufferState::Ready
            }
        };
        states.insert(buffer, state);
    }
    states
}

// --------------------------------------------------------------- scaffold

type Eng = Engine<FakeBackend, Recorder>;

fn plane(id: PlaneId, kind: PlaneKind, zpos: i32, format: PixelFormat) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id,
        kind,
        outputs: 1,
        zpos: Zpos::Fixed(zpos),
        blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
        ..PlaneCaps::default()
    };
    caps.formats.push(FormatModifier::linear(format)).unwrap();
    caps
}

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(1280, 720),
            refresh_mhz: 60_000,
        })
        .unwrap();
    caps.planes
        .push(plane(BOTTOM, PlaneKind::Primary, 0, PixelFormat::RGB565))
        .unwrap();
    caps.planes
        .push(plane(TOP, PlaneKind::Overlay, 1, PixelFormat::ARGB8888))
        .unwrap();
    caps
}

/// An engine with a trace sink and all four buffers ready to show.
fn traced() -> Eng {
    let mut engine = Engine::new(FakeBackend::new(caps())).with_trace(Recorder::default());
    for (app, safe) in [(APP_A, SAFE_A), (APP_B, SAFE_B)] {
        for (buffer, format) in [(app, PixelFormat::RGB565), (safe, PixelFormat::ARGB8888)] {
            let info = BufferInfo {
                size: Size::new(1280, 720),
                format,
                modifier: Modifier::LINEAR,
            };
            engine.register_buffer(buffer, info).unwrap();
            engine.finish_write(buffer).unwrap();
        }
    }
    engine
}

/// The two layers of a frame: an opaque RGB565 layer below a premultiplied
/// ARGB8888 one.
fn layers(app: BufferId, safe: BufferId) -> [Layer; 2] {
    [
        Layer::new(app, FULL, FULL, 0),
        Layer {
            blend: BlendMode::Premultiplied,
            ..Layer::new(safe, FULL, FULL, 1)
        },
    ]
}

/// Polls every queued display event.
fn drain(engine: &mut Eng) -> Vec<DisplayEvent> {
    core::iter::from_fn(|| engine.poll_event().unwrap()).collect()
}

/// Planes the fake is scanning out, as (plane, buffer, zpos).
fn scanned(engine: &Eng) -> Option<Vec<(PlaneId, BufferId, i32)>> {
    engine
        .backend()
        .scanout(OUT)
        .map(|planes| planes.iter().map(|p| (p.plane, p.buffer, p.zpos)).collect())
}

/// Assert that every buffer's state from the engine API is the state the
/// trace states say it should be, and that no display event is queued on
/// top: the two views agree at this step.
fn assert_views_agree(engine: &mut Eng) {
    for (buffer, expected) in trace_states(&engine.trace().log) {
        assert_eq!(
            engine.buffer_state(buffer),
            Some(expected),
            "{buffer:?}: engine API and trace disagree"
        );
    }
    assert_eq!(
        engine.poll_event().unwrap(),
        None,
        "no display event beyond the ones already told by the states above"
    );
}

// ------------------------------------------------------------------ tests

#[test]
fn four_states_stay_distinguishable_after_every_step() {
    let mut engine = traced();

    // -- desired: a validated frame, nothing submitted.
    engine.advance_time(100);
    let a = layers(APP_A, SAFE_A);
    let frame_a = Frame {
        output: OUT,
        layers: &a,
    };
    let plan_a = engine.validate(&frame_a).unwrap();
    let desired_a: Vec<(PlaneId, BufferId, i32)> = plan_a
        .assignments()
        .iter()
        .map(|x| (x.plane, a[x.layer].buffer, x.zpos))
        .collect();
    assert_eq!(
        desired_a, SHOWS_A,
        "the plan is the desired state: this buffer on this plane"
    );
    assert_eq!(engine.backend().pending(OUT), None);
    assert_eq!(engine.backend().scanout(OUT), None);
    assert!(drain(&mut engine).is_empty(), "validating shows nothing");
    assert_eq!(
        engine.trace().since(0),
        [
            (100, Entry::Check(Ok(()))),
            (100, Entry::Validate(Ok(vec![(0, BOTTOM), (1, TOP)]))),
        ],
        "a validate records the desired configuration, not a submission"
    );
    assert_views_agree(&mut engine);
    let seen = engine.trace().log.len();

    // -- submitted: the hardware accepted the frame; it is not on screen,
    // and nothing has become reusable.
    assert_eq!(engine.commit(&frame_a, &plan_a), Ok(S1));
    assert_eq!(engine.backend().pending(OUT), Some(S1));
    assert_eq!(engine.backend().scanout(OUT), None, "accepted is not shown");
    assert!(
        drain(&mut engine).is_empty(),
        "a submission proves neither display nor reusable buffers"
    );
    assert_eq!(
        engine.trace().since(seen),
        [(100, Entry::Commit(Ok(S1)))],
        "the trace adds a Commit and no Latched, no Released"
    );
    assert_views_agree(&mut engine);
    let seen = engine.trace().log.len();

    // -- latched: the vertical blank puts S1 on screen.
    engine.advance_time(116);
    engine.backend_mut().vsync();
    assert_eq!(
        drain(&mut engine),
        [DisplayEvent::Presented {
            output: OUT,
            submission: S1
        }],
        "the latch is what proves display"
    );
    assert_eq!(engine.backend().pending(OUT), None);
    assert_eq!(
        scanned(&engine),
        Some(SHOWS_A.to_vec()),
        "the latched scanout is the desired configuration"
    );
    assert_eq!(
        engine.trace().since(seen),
        [(116, Entry::Latched(S1))],
        "the trace records the latch, attributed to S1"
    );
    assert_views_agree(&mut engine);
    let seen = engine.trace().log.len();

    // -- desired, then submitted again, while the first frame is latched:
    // the old buffers are still in use.
    engine.advance_time(132);
    let b = layers(APP_B, SAFE_B);
    let frame_b = Frame {
        output: OUT,
        layers: &b,
    };
    let plan_b = engine.validate(&frame_b).unwrap();
    let desired_b: Vec<(PlaneId, BufferId, i32)> = plan_b
        .assignments()
        .iter()
        .map(|x| (x.plane, b[x.layer].buffer, x.zpos))
        .collect();
    assert_eq!(desired_b, SHOWS_B);
    assert_eq!(engine.backend().pending(OUT), None);
    assert_eq!(
        scanned(&engine),
        Some(SHOWS_A.to_vec()),
        "S1 is still the latched frame; the new one is only desired"
    );
    assert_eq!(
        engine.trace().since(seen),
        [
            (132, Entry::Check(Ok(()))),
            (132, Entry::Validate(Ok(vec![(0, BOTTOM), (1, TOP)]))),
        ],
        "the new frame is desired while S1 is still latched"
    );
    assert_views_agree(&mut engine);
    assert_eq!(engine.commit(&frame_b, &plan_b), Ok(S2));
    assert_eq!(engine.backend().pending(OUT), Some(S2));
    assert_eq!(
        scanned(&engine),
        Some(SHOWS_A.to_vec()),
        "the old frame is still scanned out until the new one latches"
    );
    assert!(
        drain(&mut engine).is_empty(),
        "committing a replacement releases nothing yet"
    );
    assert_eq!(
        engine.trace().since(seen),
        [
            (132, Entry::Check(Ok(()))),
            (132, Entry::Validate(Ok(vec![(0, BOTTOM), (1, TOP)]))),
            (132, Entry::Commit(Ok(S2))),
        ],
        "submitted: a Commit for S2 and no Released"
    );
    assert_views_agree(&mut engine);
    let seen = engine.trace().log.len();

    // -- safely released: the replacement latches and frees frame A.
    engine.advance_time(148);
    engine.backend_mut().vsync();
    assert_eq!(
        drain(&mut engine),
        [
            DisplayEvent::Presented {
                output: OUT,
                submission: S2
            },
            DisplayEvent::Released { buffer: APP_A },
            DisplayEvent::Released { buffer: SAFE_A },
        ],
        "the release follows the latch of the replacement"
    );
    assert_eq!(engine.backend().pending(OUT), None);
    assert_eq!(scanned(&engine), Some(SHOWS_B.to_vec()));
    assert_eq!(
        engine.trace().since(seen),
        [
            (148, Entry::Latched(S2)),
            (148, Entry::Released(APP_A, Some(S1))),
            (148, Entry::Released(SAFE_A, Some(S1))),
        ],
        "the trace attributes each release to the submission it ends"
    );
    assert_views_agree(&mut engine);
    let seen = engine.trace().log.len();

    // A released buffer is safe to draw into again, and drawing into it
    // changes nothing the display tracks: the trace ends with frame B
    // latched and frame A free.
    engine.begin_write(APP_A).unwrap();
    engine.finish_write(APP_A).unwrap();
    assert!(drain(&mut engine).is_empty());
    assert!(
        engine.trace().since(seen).is_empty(),
        "a released buffer's new content adds no display lifecycle entry"
    );
    assert_eq!(engine.buffer_state(APP_A), Some(BufferState::Ready));
}
