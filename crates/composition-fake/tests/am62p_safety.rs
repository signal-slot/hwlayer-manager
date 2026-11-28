//! M3-03 on the fake engine: the safety layer stays on when the other
//! producer fails (AM62P DSS two-plane topology).
//!
//! HOST SIMULATIONS, NOT HARDWARE RESULTS. Nothing here ran on a board, a
//! DSS, an R5F or a Linux kernel. The topology is typed in from
//! `docs/am62p-dss-source.md` (source reading only): one video port, two
//! planes, `vidl1` (lite, primary, no scaling) and `vid` (full, overlay),
//! zpos 0..=1, no modifiers. The cases follow `docs/m3-03-test-plan.md`
//! (scene 9: a producer stops mid-draw, after finishing, after presenting;
//! the latch-timeout case is host-only there). They show what the shared
//! engine guarantees, and nothing about what the DSS, the R5F remoteproc
//! path or the Linux DRM driver do. They never count toward M3.
//!
//! The engine has no notion of a producer. A "producer" here is a role of
//! the test: it owns buffers and decides when to `begin_write`,
//! `finish_write` and present. The R5F and the Linux producer are the same
//! to the engine, so each case runs once for each failing producer, with the
//! safety layer owned by the other, and the outcomes must be identical.
//!
//! Policy asserted (from `DisplayEvent::LatchTimeout` and the presentation
//! rules): a failed producer's plane is **held** (its last frame stays in
//! the next frames, its buffer stays `Scanning`, nothing is released) while
//! the safety producer keeps presenting; it is **released** only when a
//! frame without that layer latches (the buffer is released once, after the
//! `Presented`). A commit that never latches is reported once by
//! `LatchTimeout` and nothing else changes: the engine does not drop it.
//!
//! The topology helpers are local; `topology_am62p.rs` is not used.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, PresentError, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::{FakeBackend, PlaneState};

const OUT: OutputId = OutputId(0);
const PANEL: Size = Size::new(1024, 600);
const BAR: Size = Size::new(1024, 100);
/// `vidl1` is hardware plane 1 (primary), `vid` is plane 0 (overlay).
const VIDL1: PlaneId = PlaneId(1);
const VID: PlaneId = PlaneId(0);
const TIMEOUT: u64 = 200;

fn caps(replace_pending: bool) -> Capabilities {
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
    caps.replace_pending = replace_pending;
    caps
}

type Eng = Engine<FakeBackend>;

fn engine(replace_pending: bool) -> Eng {
    let mut e = Engine::new(FakeBackend::new(caps(replace_pending)));
    e.set_latch_timeout(Some(TIMEOUT));
    e
}

fn register(e: &mut Eng, id: u32, size: Size) -> BufferId {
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
    e.finish_write(id).unwrap();
    id
}

fn drain(e: &mut Eng) -> Vec<DisplayEvent> {
    let mut v = Vec::new();
    while let Some(ev) = e.poll_event().unwrap() {
        v.push(ev);
    }
    v
}

/// The scene: an application layer below, the safety bar on top.
fn scene(app: Option<BufferId>, safety: BufferId) -> Vec<Layer> {
    let mut layers = Vec::new();
    if let Some(app) = app {
        let mut l = Layer::new(app, rect(PANEL), rect(PANEL), 0);
        l.blend = BlendMode::Opaque;
        layers.push(l);
    }
    let z = layers.len() as i32;
    let mut l = Layer::new(
        safety,
        rect(BAR),
        Rect::new(0, 500, BAR.width, BAR.height),
        z,
    );
    l.blend = BlendMode::Opaque;
    layers.push(l);
    layers
}

fn rect(s: Size) -> Rect {
    Rect::new(0, 0, s.width, s.height)
}

fn present(e: &mut Eng, layers: &[Layer]) -> Result<SubmissionId, Error> {
    e.present(&Frame {
        output: OUT,
        layers,
    })
}

fn presented(s: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented {
        output: OUT,
        submission: s,
    }
}

fn dropped(s: SubmissionId) -> DisplayEvent {
    DisplayEvent::Dropped {
        output: OUT,
        submission: s,
    }
}

fn released(b: BufferId) -> DisplayEvent {
    DisplayEvent::Released { buffer: b }
}

fn latch_timeouts(events: &[DisplayEvent]) -> usize {
    events
        .iter()
        .filter(|e| matches!(e, DisplayEvent::LatchTimeout { .. }))
        .count()
}

fn scanout(e: &Eng) -> Vec<(u32, BufferId)> {
    e.backend()
        .scanout(OUT)
        .unwrap()
        .iter()
        .map(|PlaneState { plane, buffer, .. }| (plane.0, *buffer))
        .collect()
}

/// Which producer fails. The engine cannot tell them apart; the buffer id
/// ranges differ so a mix-up shows in the assertions.
#[derive(Clone, Copy, Debug)]
enum Failing {
    R5f,
    Linux,
}

const BOTH: [Failing; 2] = [Failing::R5f, Failing::Linux];

/// Buffers: two for the failing producer's (application) layer, two for the
/// safety layer, with ids by who owns what.
struct World {
    e: Eng,
    app: [BufferId; 2],
    safe: [BufferId; 2],
}

fn world(who: Failing, replace_pending: bool) -> World {
    let base = match who {
        Failing::R5f => 10,
        Failing::Linux => 20,
    };
    let mut e = engine(replace_pending);
    let app = [
        register(&mut e, base, PANEL),
        register(&mut e, base + 1, PANEL),
    ];
    let safe = [
        register(&mut e, base + 100, BAR),
        register(&mut e, base + 101, BAR),
    ];
    World { e, app, safe }
}

/// Both layers on screen: app[0] and safe[0], latched. Events drained.
fn on_screen(w: &mut World) -> SubmissionId {
    let s = present(&mut w.e, &scene(Some(w.app[0]), w.safe[0])).unwrap();
    w.e.backend_mut().vsync();
    assert!(drain(&mut w.e).contains(&presented(s)));
    s
}

/// Two planes, the safety bar above the application layer.
#[test]
fn two_layers_use_both_planes_with_the_bar_on_top() {
    for who in BOTH {
        let mut w = world(who, true);
        on_screen(&mut w);
        let planes = w.e.backend().scanout(OUT).unwrap();
        assert_eq!(planes.len(), 2, "{who:?}");
        assert_eq!((planes[0].buffer, planes[0].zpos), (w.app[0], 0), "{who:?}");
        assert_eq!(
            (planes[1].buffer, planes[1].zpos),
            (w.safe[0], 1),
            "{who:?}"
        );
        assert_ne!(planes[0].plane, planes[1].plane);
    }
}

/// The failing producer stops mid-draw (`begin_write`, no `finish_write`).
/// Presenting its half-drawn buffer is refused and changes nothing; the
/// safety producer's next frame still latches and the application plane is
/// held on its last good buffer.
#[test]
fn producer_stalls_mid_draw_safety_layer_keeps_flipping() {
    for who in BOTH {
        let mut w = world(who, true);
        on_screen(&mut w);
        // Fresh buffer that was never finished: register leaves it Writable.
        let half = BufferId(900);
        w.e.register_buffer(
            half,
            BufferInfo {
                size: PANEL,
                format: PixelFormat::ARGB8888,
                modifier: Modifier::LINEAR,
            },
        )
        .unwrap();
        assert_eq!(w.e.buffer_state(half), Some(BufferState::Writable));
        let commits = w.e.backend().commit_count();
        assert_eq!(
            present(&mut w.e, &scene(Some(half), w.safe[1])),
            Err(Error::Present(PresentError::BufferNotReady(half))),
            "{who:?}"
        );
        assert_eq!(w.e.backend().commit_count(), commits, "{who:?}");
        assert!(drain(&mut w.e).is_empty(), "{who:?}");
        assert_eq!(w.e.buffer_state(w.safe[1]), Some(BufferState::Ready));

        // The safety layer flips; the app plane keeps its last good frame.
        // The stalled producer has been silent for five timeouts by now.
        w.e.advance_time(5 * TIMEOUT);
        let s = present(&mut w.e, &scene(Some(w.app[0]), w.safe[1])).unwrap();
        w.e.backend_mut().vsync();
        w.e.advance_time(5 * TIMEOUT + 1);
        assert_eq!(
            drain(&mut w.e),
            [presented(s), released(w.safe[0])],
            "{who:?}: only the replaced safety buffer is released"
        );
        let on: Vec<BufferId> = scanout(&w.e).into_iter().map(|(_, b)| b).collect();
        assert_eq!(on, [w.app[0], w.safe[1]], "{who:?}");
        assert_eq!(w.e.buffer_state(w.app[0]), Some(BufferState::Scanning));
        assert_eq!(w.e.buffer_state(w.safe[1]), Some(BufferState::Scanning));
        assert_eq!(w.e.backend().commit_count(), commits + 1);
    }
}

/// The failing producer finishes a buffer and never presents it. The buffer
/// stays `Ready` and unused; the safety layer is unaffected; no event is
/// reported for the idle producer, even long after the latch timeout.
#[test]
fn producer_stops_after_finish_write_without_present() {
    for who in BOTH {
        let mut w = world(who, true);
        on_screen(&mut w);
        let before = w.e.backend().commit_count();
        w.e.advance_time(10 * TIMEOUT);
        assert!(
            drain(&mut w.e).is_empty(),
            "{who:?}: silence is not an event"
        );
        assert_eq!(w.e.buffer_state(w.app[1]), Some(BufferState::Ready));

        let s = present(&mut w.e, &scene(Some(w.app[0]), w.safe[1])).unwrap();
        w.e.backend_mut().vsync();
        assert_eq!(drain(&mut w.e), [presented(s), released(w.safe[0])]);
        assert_eq!(w.e.buffer_state(w.app[1]), Some(BufferState::Ready));
        assert_eq!(w.e.backend().commit_count(), before + 1);
        assert!(scanout(&w.e).iter().any(|(_, b)| *b == w.safe[1]));
    }
}

/// The failing producer presents once and goes silent. Its frame is latched,
/// so no latch timeout fires however long it stays silent, and the safety
/// layer's frames (carrying the producer's last buffer) latch one by one.
#[test]
fn producer_stops_after_present_no_timeout_and_safety_flips_continue() {
    for who in BOTH {
        let mut w = world(who, true);
        on_screen(&mut w);
        let mut t = 0;
        let mut flips = 0u32;
        for i in 0..6 {
            t += 3 * TIMEOUT;
            w.e.advance_time(t);
            let (prev, next) = (w.safe[i % 2], w.safe[(i + 1) % 2]);
            let s = present(&mut w.e, &scene(Some(w.app[0]), next)).unwrap();
            w.e.backend_mut().vsync();
            w.e.advance_time(t + 1);
            let events = drain(&mut w.e);
            assert_eq!(events, [presented(s), released(prev)], "{who:?} flip {i}");
            flips += 1;
        }
        assert_eq!(w.e.backend().commit_count(), 1 + flips);
        assert_eq!(w.e.buffer_state(w.app[0]), Some(BufferState::Scanning));
    }
}

/// The failing producer's plane is released when the safety layer presents a
/// frame without it: the buffer is released once, after the `Presented`, and
/// the safety bar stays on screen on its own plane.
#[test]
fn dead_producer_plane_is_released_by_a_frame_without_it() {
    for who in BOTH {
        let mut w = world(who, true);
        on_screen(&mut w);
        let s = present(&mut w.e, &scene(None, w.safe[0])).unwrap();
        w.e.backend_mut().vsync();
        let events = drain(&mut w.e);
        assert_eq!(events, [presented(s), released(w.app[0])], "{who:?}");
        let on = scanout(&w.e);
        assert_eq!(on.len(), 1, "{who:?}");
        assert_eq!(on[0].1, w.safe[0]);
        assert_eq!(w.e.buffer_state(w.app[0]), Some(BufferState::Ready));
        assert_eq!(w.e.buffer_state(w.safe[0]), Some(BufferState::Scanning));
        // The released buffer can be unregistered now; a held one cannot.
        w.e.unregister_buffer(w.app[0]).unwrap();
        assert!(w.e.unregister_buffer(w.safe[0]).is_err());
        // A second event drain stays empty: no double release.
        assert!(drain(&mut w.e).is_empty());
    }
}

/// A commit that never latches (the failing side stuck the GO bit, modelled
/// by no vsync): `LatchTimeout` is reported once, the submission stays
/// pending and its buffers stay `Submitted`. With replacement, the safety
/// producer's next frame drops the stuck one: its buffers that the new frame
/// does not carry are released, the carried ones are not, and the new frame
/// latches.
#[test]
fn stuck_latch_times_out_once_and_safety_frame_replaces_it() {
    for who in BOTH {
        let mut w = world(who, true);
        on_screen(&mut w);
        w.e.advance_time(1000);
        let stuck = present(&mut w.e, &scene(Some(w.app[1]), w.safe[1])).unwrap();
        w.e.advance_time(1000 + TIMEOUT - 1);
        assert_eq!(latch_timeouts(&drain(&mut w.e)), 0, "{who:?}: not yet");
        w.e.advance_time(1000 + TIMEOUT);
        w.e.advance_time(1000 + 5 * TIMEOUT);
        let events = drain(&mut w.e);
        assert_eq!(
            events,
            [DisplayEvent::LatchTimeout {
                output: OUT,
                submission: stuck
            }],
            "{who:?}: reported once, nothing else"
        );
        assert_eq!(w.e.backend().pending(OUT), Some(stuck));
        assert_eq!(w.e.buffer_state(w.app[1]), Some(BufferState::Submitted));
        assert_eq!(w.e.buffer_state(w.safe[1]), Some(BufferState::Submitted));

        // The safety layer still flips: it carries the last good app frame.
        let fix = present(&mut w.e, &scene(Some(w.app[0]), w.safe[1])).unwrap();
        w.e.backend_mut().vsync();
        let events = drain(&mut w.e);
        assert_eq!(latch_timeouts(&events), 0, "{who:?}: still reported once");
        assert!(events.contains(&dropped(stuck)), "{who:?}");
        assert!(events.contains(&presented(fix)), "{who:?}");
        // app[1] belonged only to the stuck frame; safe[1] is carried over.
        assert!(events.contains(&released(w.app[1])), "{who:?}");
        assert!(!events.contains(&released(w.safe[1])), "{who:?}");
        assert!(events.contains(&released(w.safe[0])), "{who:?}");
        assert_eq!(w.e.buffer_state(w.safe[1]), Some(BufferState::Scanning));
        assert_eq!(w.e.backend().pending(OUT), None);
    }
}

/// Without replacement (a backend that keeps one pending commit) a stuck
/// commit blocks the safety layer too: `Busy`, nothing committed, and the
/// timeout is the only report. The engine does not drop it by itself, so the
/// safety layer's liveness then depends on the client's recovery; that is
/// the documented hold policy, and the reason the two-plane backend replaces.
#[test]
fn without_replacement_a_stuck_commit_holds_the_safety_layer_busy() {
    for who in BOTH {
        let mut w = world(who, false);
        on_screen(&mut w);
        w.e.advance_time(1000);
        let stuck = present(&mut w.e, &scene(Some(w.app[1]), w.safe[1])).unwrap();
        w.e.advance_time(1000 + TIMEOUT);
        assert_eq!(
            drain(&mut w.e),
            [DisplayEvent::LatchTimeout {
                output: OUT,
                submission: stuck
            }]
        );
        let commits = w.e.backend().commit_count();
        assert_eq!(
            present(&mut w.e, &scene(Some(w.app[0]), w.safe[0])),
            Err(Error::Present(PresentError::Busy(OUT))),
            "{who:?}"
        );
        assert_eq!(w.e.backend().commit_count(), commits);
        assert_eq!(w.e.backend().pending(OUT), Some(stuck));
        // The client's recovery: the latch comes late, then the flip works.
        w.e.backend_mut().vsync();
        assert!(drain(&mut w.e).contains(&presented(stuck)));
        let s = present(&mut w.e, &scene(Some(w.app[1]), w.safe[0])).unwrap();
        w.e.backend_mut().vsync();
        assert!(drain(&mut w.e).contains(&presented(s)));
    }
}

/// Over a run with a failed producer, latched never exceeds commits and ends
/// equal; every safety flip is presented exactly once.
#[test]
fn counts_stay_consistent_over_a_long_failure() {
    for who in BOTH {
        let mut w = world(who, true);
        on_screen(&mut w);
        let mut presented_count = 1u32;
        for i in 0..50usize {
            w.e.advance_time(i as u64 * 50);
            // The failed producer's buffer is refused every time it tries.
            let s = present(&mut w.e, &scene(Some(w.app[0]), w.safe[(i + 1) % 2])).unwrap();
            w.e.backend_mut().vsync();
            let events = drain(&mut w.e);
            assert_eq!(events.iter().filter(|e| **e == presented(s)).count(), 1);
            assert!(!events
                .iter()
                .any(|e| matches!(e, DisplayEvent::Dropped { .. })));
            presented_count += 1;
        }
        assert_eq!(w.e.backend().commit_count(), presented_count, "{who:?}");
        assert!(w.e.backend().pending(OUT).is_none());
    }
}
