//! Trace records of a short AM62P two-plane scenario against the engine's
//! counters (host simulation on the fake engine, not a hardware result).
//!
//! Topology typed in from `am62p_safety.rs` (source reading of
//! `docs/am62p-dss-source.md`): one output, `vidl1` (primary) and `vid`
//! (overlay), zpos 0..=1. Eight frames: five latched in turn, one pair where
//! the second supersedes the first, and one refused scene (a buffer never
//! finished). The records are collected through the core `Trace` trait.
//!
//! Not covered: parsing the records back through `composition-trace` and its
//! text form for `scripts/check-trace-log.sh`. `composition-fake` has no
//! dependency on `composition-trace` (the reverse dev-dependency exists), and
//! adding one is outside this item; see the item's report.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, DisplayEvent, DropReason, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, PresentError, Rect, Size, SubmissionId, Trace, TraceEvent, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const PANEL: Size = Size::new(1024, 600);
const BAR: Size = Size::new(1024, 100);
const VIDL1: PlaneId = PlaneId(1);
const VID: PlaneId = PlaneId(0);

#[derive(Clone, Debug, PartialEq, Eq)]
enum Rec {
    Check,
    Validate(bool),
    Commit(Result<SubmissionId, Error>),
    Latched(SubmissionId),
    Released(BufferId, Option<SubmissionId>),
    Dropped(SubmissionId, DropReason),
    Other,
}

#[derive(Default)]
struct Recorder(Vec<(u64, Rec)>);

impl Trace for Recorder {
    fn record(&mut self, at: u64, event: TraceEvent<'_>) {
        let r = match event {
            TraceEvent::Check { .. } => Rec::Check,
            TraceEvent::Validate { result, .. } => Rec::Validate(result.is_ok()),
            TraceEvent::Commit { result, .. } => Rec::Commit(result),
            TraceEvent::Latched { submission, .. } => Rec::Latched(submission),
            TraceEvent::Released { buffer, submission } => Rec::Released(buffer, submission),
            TraceEvent::Dropped {
                submission, reason, ..
            } => Rec::Dropped(submission, reason),
            _ => Rec::Other,
        };
        self.0.push((at, r));
    }
}

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: PANEL,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for (id, kind) in [(VIDL1, PlaneKind::Primary), (VID, PlaneKind::Overlay)] {
        let mut p = PlaneCaps {
            id,
            kind,
            outputs: 1,
            scaling: None,
            plane_alpha: true,
            blend_modes: BlendMode::Premultiplied.mask() | BlendMode::Opaque.mask(),
            transforms: 0,
            zpos: Zpos::Range { min: 0, max: 1 },
            ..PlaneCaps::default()
        };
        for f in [
            PixelFormat::ARGB8888,
            PixelFormat::XRGB8888,
            PixelFormat::RGB565,
        ] {
            p.formats.push(FormatModifier::linear(f)).unwrap();
        }
        caps.planes.push(p).unwrap();
    }
    caps.replace_pending = true;
    caps
}

type Eng = Engine<FakeBackend, Recorder>;

fn register(e: &mut Eng, id: u32, size: Size, finish: bool) -> BufferId {
    let id = BufferId(id);
    e.register_buffer(
        id,
        BufferInfo {
            size,
            format: PixelFormat::ARGB8888,
            modifier: Modifier::LINEAR,
        },
    )
    .unwrap();
    if finish {
        e.finish_write(id).unwrap();
    }
    id
}

fn scene(a: BufferId, b: BufferId) -> [Layer; 2] {
    let mut l0 = Layer::new(a, Rect::new(0, 0, 1024, 600), Rect::new(0, 0, 1024, 600), 0);
    l0.blend = BlendMode::Opaque;
    let mut l1 = Layer::new(
        b,
        Rect::new(0, 0, 1024, 100),
        Rect::new(0, 500, 1024, 100),
        1,
    );
    l1.blend = BlendMode::Opaque;
    [l0, l1]
}

fn present(e: &mut Eng, layers: &[Layer]) -> Result<SubmissionId, Error> {
    e.present(&Frame {
        output: OUT,
        layers,
    })
}

fn drain(e: &mut Eng, polled: &mut Vec<DisplayEvent>) {
    while let Some(ev) = e.poll_event().unwrap() {
        polled.push(ev);
    }
}

#[test]
fn eight_frames_trace_matches_the_counters() {
    let mut e = Engine::new(FakeBackend::new(caps())).with_trace(Recorder::default());
    let app: Vec<BufferId> = (0..8)
        .map(|i| register(&mut e, 10 + i, PANEL, true))
        .collect();
    let bar: Vec<BufferId> = (0..8)
        .map(|i| register(&mut e, 100 + i, BAR, true))
        .collect();
    let unfinished = register(&mut e, 900, PANEL, false);
    let mut polled = Vec::new();

    let mut accepted = 0u32;
    // Frames 0..=3: present and latch.
    for i in 0..4 {
        e.advance_time(16 * (i as u64 + 1));
        present(&mut e, &scene(app[i], bar[i])).unwrap();
        accepted += 1;
        e.backend_mut().vsync();
        drain(&mut e, &mut polled);
    }
    // Frame 4 is refused: its application buffer was never finished.
    assert_eq!(
        present(&mut e, &scene(unfinished, bar[4])),
        Err(Error::Present(PresentError::BufferNotReady(unfinished)))
    );
    // Frames 5 and 6: 6 supersedes 5 before the vertical blank.
    e.advance_time(100);
    let s5 = present(&mut e, &scene(app[5], bar[5])).unwrap();
    let s6 = present(&mut e, &scene(app[6], bar[6])).unwrap();
    accepted += 2;
    e.backend_mut().vsync();
    drain(&mut e, &mut polled);
    // Frame 7.
    e.advance_time(116);
    present(&mut e, &scene(app[7], bar[7])).unwrap();
    accepted += 1;
    e.backend_mut().vsync();
    drain(&mut e, &mut polled);

    let recs: Vec<&Rec> = e.trace().0.iter().map(|(_, r)| r).collect();
    let count = |f: &dyn Fn(&Rec) -> bool| recs.iter().filter(|r| f(r)).count();
    let commits_ok = count(&|r| matches!(r, Rec::Commit(Ok(_))));
    let latched = count(&|r| matches!(r, Rec::Latched(_)));
    let dropped = count(&|r| matches!(r, Rec::Dropped(_, DropReason::Replaced)));
    let released = count(&|r| matches!(r, Rec::Released(..)));

    // Commit records against the backend's counter and the calls made.
    assert_eq!(accepted, 7);
    assert_eq!(commits_ok as u32, accepted);
    assert_eq!(e.backend().commit_count(), accepted);
    // The refused scene is one failed Commit record, with its reason, and
    // took no submission and no backend commit.
    let refusal = Error::Present(PresentError::BufferNotReady(unfinished));
    assert_eq!(count(&|r| matches!(r, Rec::Commit(Err(_)))), 1);
    assert!(recs.contains(&&Rec::Commit(Err(refusal))));
    // One supersede: s5 dropped as replaced, s6 latched.
    assert_eq!(dropped, 1);
    assert!(recs.contains(&&Rec::Dropped(s5, DropReason::Replaced)));
    assert!(recs.contains(&&Rec::Latched(s6)));
    assert!(!recs.contains(&&Rec::Latched(s5)));
    assert_eq!(latched, 6);
    assert_eq!(commits_ok, latched + dropped);
    assert!(e.backend().pending(OUT).is_none());
    // Two buffers released per ended submission; the last stays on screen.
    assert_eq!(released, 2 * (commits_ok - 1));
    // The records and the polled events agree.
    let n = |f: fn(&DisplayEvent) -> bool| polled.iter().filter(|e| f(e)).count();
    assert_eq!(n(|e| matches!(e, DisplayEvent::Presented { .. })), latched);
    assert_eq!(n(|e| matches!(e, DisplayEvent::Released { .. })), released);
    assert_eq!(n(|e| matches!(e, DisplayEvent::Dropped { .. })), dropped);
    // Every committed frame was planned; time never goes backwards.
    assert!(count(&|r| matches!(r, Rec::Validate(true))) >= commits_ok);
    assert!(count(&|r| matches!(r, Rec::Check)) >= commits_ok);
    assert!(e.trace().0.windows(2).all(|w| w[0].0 <= w[1].0));
    assert!(!recs.contains(&&Rec::Other));
}
