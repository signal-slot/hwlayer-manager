//! Engine trace events on the modelled STM32MP257F-DK (LTDC) topology, on the
//! fake backend (X-03 host baseline).
//!
//! HOST RESULTS ON A MODEL, INFERRED. The topology is typed in from
//! `docs/platform-capabilities.md` (STM32MP257 section) (planes 34 Primary, 42 and 49
//! Overlay, zpos 0..=2, one CRTC; NV12 on plane 42 only; no scaling
//! claimed). The engine's trace API (`Engine::with_trace`, `Trace`,
//! `TraceEvent`) is visible to the fake backend, so these tests assert the
//! kinds, the order and the plane ids of the events for a commit, a plane
//! reassignment and rejected commits. Nothing here ran on the board and
//! nothing is a hardware claim; it never counts toward M1, M2 or M3.
//!
//! The topology helpers repeat those of `stm32mp257_scenarios.rs`.

#![forbid(unsafe_code)]

use composition_core::{
    Assignment, BackendError, BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, Rect, Size, SubmissionId, Trace, TraceEvent, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL_HD: Size = Size::new(1920, 1080);
const WIN: Size = Size::new(384, 540);
const P34: PlaneId = PlaneId(34);
const P42: PlaneId = PlaneId(42);
const P49: PlaneId = PlaneId(49);
const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;

const RGB_FORMATS: [&[u8; 4]; 17] = [
    b"AR24", b"XR24", b"AB24", b"XB24", b"RA24", b"RX24", b"BA24", b"BX24", b"RG16", b"BG16",
    b"RG24", b"BG24", b"AR15", b"XR15", b"AR12", b"XR12", b"C8  ",
];
const PACKED_YUV: [&[u8; 4]; 4] = [b"YUYV", b"YVYU", b"UYVY", b"VYUY"];
const PLANAR_YUV: [&[u8; 4]; 4] = [b"NV12", b"NV21", b"YU12", b"YV12"];

fn plane(id: PlaneId, kind: PlaneKind, extra: &[&[u8; 4]]) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id,
        kind,
        outputs: 1,
        scaling: None,
        plane_alpha: true,
        blend_modes: BlendMode::Premultiplied.mask(),
        transforms: 0,
        zpos: Zpos::Range { min: 0, max: 2 },
        ..PlaneCaps::default()
    };
    for code in RGB_FORMATS.iter().copied().chain(extra.iter().copied()) {
        caps.formats
            .push(FormatModifier::linear(PixelFormat::fourcc(code)))
            .unwrap();
    }
    caps
}

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: FULL_HD,
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut yuv42 = PACKED_YUV.to_vec();
    yuv42.extend_from_slice(&PLANAR_YUV);
    for p in [
        plane(P34, PlaneKind::Primary, &PACKED_YUV),
        plane(P42, PlaneKind::Overlay, &yuv42),
        plane(P49, PlaneKind::Overlay, &[]),
    ] {
        caps.planes.push(p).unwrap();
    }
    caps
}

/// The trace kinds this test compares; assignments are (layer, plane).
#[derive(Clone, Debug, PartialEq, Eq)]
enum Ev {
    Check(Vec<(usize, PlaneId)>, Result<(), BackendError>),
    Validate(usize, Result<Vec<(usize, PlaneId)>, Error>),
    Commit(Result<SubmissionId, Error>),
    Latched(SubmissionId),
    Released(BufferId, Option<SubmissionId>),
    Other,
}

fn placed(a: &[Assignment]) -> Vec<(usize, PlaneId)> {
    a.iter().map(|a| (a.layer, a.plane)).collect()
}

#[derive(Default)]
struct Recorder(Vec<Ev>);

impl Trace for Recorder {
    fn record(&mut self, _at: u64, event: TraceEvent<'_>) {
        self.0.push(match event {
            TraceEvent::Check {
                assignments,
                result,
                ..
            } => Ev::Check(placed(assignments), result),
            TraceEvent::Validate { layers, result, .. } => Ev::Validate(layers, result.map(placed)),
            TraceEvent::Commit { result, .. } => Ev::Commit(result),
            TraceEvent::Latched { submission, .. } => Ev::Latched(submission),
            TraceEvent::Released { buffer, submission } => Ev::Released(buffer, submission),
            _ => Ev::Other,
        });
    }
}

type Eng = Engine<FakeBackend, Recorder>;

fn engine() -> Eng {
    Engine::new(FakeBackend::new(caps())).with_trace(Recorder::default())
}

fn register(e: &mut Eng, id: u32, size: Size, format: PixelFormat) -> BufferId {
    let id = BufferId(id);
    e.register_buffer(
        id,
        BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        },
    )
    .unwrap();
    e.finish_write(id).unwrap();
    id
}

fn layer(buffer: BufferId, size: Size, dst: Rect, z: i32) -> Layer {
    let mut l = Layer::new(buffer, Rect::new(0, 0, size.width, size.height), dst, z);
    l.blend = BlendMode::Premultiplied;
    l
}

fn present(e: &mut Eng, layers: &[Layer]) -> Result<SubmissionId, Error> {
    e.present(&Frame {
        output: OUT,
        layers,
    })
}

fn latch(e: &mut Eng) {
    e.backend_mut().vsync();
    while e.poll_event().unwrap().is_some() {}
}

fn take(e: &mut Eng) -> Vec<Ev> {
    core::mem::take(&mut e.trace_mut().0)
}

fn bg(e: &mut Eng) -> (BufferId, Layer) {
    let b = register(e, 1, FULL_HD, XR24);
    (b, layer(b, FULL_HD, Rect::new(0, 0, 1920, 1080), 0))
}

/// A commit: check, validate and commit, then the latch on the vsync.
#[test]
fn commit_traces_check_validate_commit_latched() {
    let mut e = engine();
    let (_, l0) = bg(&mut e);
    let ovl = register(&mut e, 2, WIN, AR24);
    let l1 = layer(ovl, WIN, Rect::new(960, 270, 384, 540), 1);
    let plan = vec![(0, P34), (1, P42)];

    let s1 = present(&mut e, &[l0, l1]).unwrap();
    assert_eq!(s1, SubmissionId(1));
    latch(&mut e);
    assert_eq!(
        take(&mut e),
        [
            Ev::Check(plan.clone(), Ok(())),
            Ev::Validate(2, Ok(plan)),
            Ev::Commit(Ok(s1)),
            Ev::Latched(s1),
        ]
    );
}

/// A plane reassignment: a third layer lands on plane 49; the next frame
/// drops the middle layer and the top layer moves from plane 49 to plane 42.
/// The first frame's buffers the second no longer shows are released at the
/// second latch.
#[test]
fn reassignment_traces_new_plane_ids_and_releases() {
    let mut e = engine();
    let (b0, l0) = bg(&mut e);
    let b1 = register(&mut e, 2, WIN, AR24);
    let b2 = register(&mut e, 3, WIN, AR24);
    let l1 = layer(b1, WIN, Rect::new(100, 100, 384, 540), 1);
    let l2 = layer(b2, WIN, Rect::new(900, 100, 384, 540), 2);

    let s1 = present(&mut e, &[l0, l1, l2]).unwrap();
    latch(&mut e);
    let three = vec![(0, P34), (1, P42), (2, P49)];
    assert_eq!(
        take(&mut e),
        [
            Ev::Check(three.clone(), Ok(())),
            Ev::Validate(3, Ok(three)),
            Ev::Commit(Ok(s1)),
            Ev::Latched(s1),
        ]
    );

    let l2 = layer(b2, WIN, Rect::new(900, 100, 384, 540), 1);
    let s2 = present(&mut e, &[l0, l2]).unwrap();
    latch(&mut e);
    let two = vec![(0, P34), (1, P42)];
    let log = take(&mut e);
    assert_eq!(
        log[..4],
        [
            Ev::Check(two.clone(), Ok(())),
            Ev::Validate(2, Ok(two)),
            Ev::Commit(Ok(s2)),
            Ev::Latched(s2),
        ]
    );
    let released = &log[4..];
    assert!(
        released.contains(&Ev::Released(b1, Some(s1))),
        "{released:?}"
    );
    assert!(!released
        .iter()
        .any(|r| matches!(r, Ev::Released(b, _) if *b == b0)));
    assert!(released.iter().all(|r| matches!(r, Ev::Released(..))));
}

/// Rejected commits: a layer no plane can take stops at validate (no check,
/// no commit); a backend TEST_ONLY rejection traces check then validate; a
/// hardware refusal traces a failed commit and consumes no submission id.
#[test]
fn rejected_frames_trace_why_and_consume_no_submission() {
    let mut e = engine();
    let (_, l0) = bg(&mut e);

    // Scaling is not claimed on any plane: the planner refuses.
    let small = register(&mut e, 2, WIN, AR24);
    let scaled = layer(small, WIN, Rect::new(0, 0, 768, 1080), 1);
    let error = present(&mut e, &[l0, scaled]).unwrap_err();
    assert!(matches!(error, Error::Plan(_)), "{error:?}");
    assert_eq!(take(&mut e), [Ev::Validate(2, Err(error))]);

    // TEST_ONLY rejects every candidate.
    e.backend_mut().set_check_hook(|_, _| false);
    let error = present(&mut e, &[l0]).unwrap_err();
    assert!(matches!(error, Error::Plan(_)), "{error:?}");
    assert_eq!(
        take(&mut e),
        [
            // One check per candidate plane, in plane order.
            Ev::Check(vec![(0, P34)], Err(BackendError::Rejected)),
            Ev::Check(vec![(0, P42)], Err(BackendError::Rejected)),
            Ev::Check(vec![(0, P49)], Err(BackendError::Rejected)),
            Ev::Validate(1, Err(error)),
        ]
    );
    e.backend_mut().set_check_hook(|_, _| true);

    // The commit itself fails.
    e.backend_mut().fail_next_commits(1);
    let refused = Error::Backend(BackendError::Platform(-5));
    assert_eq!(present(&mut e, &[l0]), Err(refused));
    assert_eq!(
        take(&mut e),
        [
            Ev::Check(vec![(0, P34)], Ok(())),
            Ev::Validate(1, Ok(vec![(0, P34)])),
            Ev::Commit(Err(refused)),
        ]
    );

    // The next good frame is still submission 1.
    assert_eq!(present(&mut e, &[l0]), Ok(SubmissionId(1)));
}
