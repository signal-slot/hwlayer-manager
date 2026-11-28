//! Readiness scenarios (docs/sync-fences.md §3.1) on the recorded topologies.
//!
//! Host tests only, on the fake backend: each topology is a MODEL of the
//! planes recorded in `docs/observed/` (BCM2711 CM4, BCM2712 Pi 5, RK3588
//! NanoPC-T6, STM32MP257-DK), reduced to the planes and formats this scene
//! uses. Nothing here ran on a board and no fence reached a kernel; the fake
//! only stands in for a backend that waits on a token the way a kernel waits
//! on an `IN_FENCE_FD`.
//!
//! Scene on every topology: a full-screen XRGB8888 background on the
//! primary plane and a premultiplied ARGB8888 overlay window, both linear.

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, PresentError, ReadinessState, ReadyToken, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;

/// Background buffers, rotated by the scenarios.
const BG0: BufferId = BufferId(1);
const BG1: BufferId = BufferId(2);
const BG2: BufferId = BufferId(3);
/// The overlay window's buffer.
const OV: BufferId = BufferId(4);

const T1: ReadyToken = ReadyToken(11);
const T2: ReadyToken = ReadyToken(12);
const T3: ReadyToken = ReadyToken(13);

struct PlaneModel {
    id: u32,
    kind: PlaneKind,
    zpos: Zpos,
    formats: Vec<PixelFormat>,
}

/// One recorded topology, reduced to what the scene needs.
struct Topo {
    name: &'static str,
    screen: Size,
    window: Rect,
    planes: Vec<PlaneModel>,
    blend: u8,
}

fn plane(id: u32, kind: PlaneKind, zpos: Zpos, formats: &[PixelFormat]) -> PlaneModel {
    PlaneModel {
        id,
        kind,
        zpos,
        formats: formats.to_vec(),
    }
}

fn topologies() -> Vec<Topo> {
    let both = [XR24, AR24];
    let overlay17 = Zpos::Range { min: 1, max: 17 };
    let range7 = Zpos::Range { min: 0, max: 7 };
    let range2 = Zpos::Range { min: 0, max: 2 };
    let full_blend =
        BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask() | BlendMode::Coverage.mask();
    vec![
        // docs/observed/bcm2711-cm4-topology.md: DSI, primary 79, overlays
        // from 127, primary zpos immutable 0, overlays 1..=17.
        Topo {
            name: "bcm2711",
            screen: Size::new(720, 1280),
            window: Rect::new(360, 320, 144, 640),
            planes: vec![
                plane(79, PlaneKind::Primary, Zpos::Fixed(0), &both),
                plane(127, PlaneKind::Overlay, overlay17, &both),
                plane(138, PlaneKind::Overlay, overlay17, &both),
            ],
            blend: full_blend,
        },
        // Pi 5 (vc4 / HVS6): primary 83, shared overlays 107, 118, ...
        Topo {
            name: "bcm2712",
            screen: Size::new(1920, 1080),
            window: Rect::new(960, 270, 384, 540),
            planes: vec![
                plane(83, PlaneKind::Primary, Zpos::Fixed(0), &both),
                plane(107, PlaneKind::Overlay, overlay17, &both),
                plane(118, PlaneKind::Overlay, overlay17, &both),
            ],
            blend: full_blend,
        },
        // RK3588 VOP2: Cluster0 (33) scans out linear XR24 only in the
        // model, Esmart planes take both; zpos 0..=7.
        Topo {
            name: "rk3588",
            screen: Size::new(1920, 1080),
            window: Rect::new(960, 270, 384, 540),
            planes: vec![
                plane(33, PlaneKind::Primary, range7, &[XR24]),
                plane(57, PlaneKind::Overlay, range7, &both),
                plane(63, PlaneKind::Overlay, range7, &both),
            ],
            blend: full_blend,
        },
        // STM32MP257 LTDC: planes 34, 42, 49, zpos 0..=2, premultiplied only.
        Topo {
            name: "stm32mp257",
            screen: Size::new(1920, 1080),
            window: Rect::new(960, 270, 384, 540),
            planes: vec![
                plane(34, PlaneKind::Primary, range2, &both),
                plane(42, PlaneKind::Overlay, range2, &both),
                plane(49, PlaneKind::Overlay, range2, &both),
            ],
            blend: BlendMode::Premultiplied.mask(),
        },
    ]
}

impl Topo {
    fn caps(&self, replace_pending: bool) -> Capabilities {
        let mut caps = Capabilities {
            replace_pending,
            ..Capabilities::default()
        };
        caps.outputs
            .push(OutputCaps {
                id: OUT,
                size: self.screen,
                refresh_mhz: 60_000,
            })
            .unwrap();
        for p in &self.planes {
            let mut plane = PlaneCaps {
                id: PlaneId(p.id),
                kind: p.kind,
                outputs: 1,
                zpos: p.zpos,
                plane_alpha: true,
                blend_modes: self.blend,
                ..PlaneCaps::default()
            };
            for f in &p.formats {
                plane.formats.push(FormatModifier::linear(*f)).unwrap();
            }
            caps.planes.push(plane).unwrap();
        }
        caps
    }

    fn full(&self) -> Rect {
        Rect::new(0, 0, self.screen.width, self.screen.height)
    }

    /// An engine with the three backgrounds and the overlay registered, all
    /// still being written.
    fn engine(&self, waits: bool, replace_pending: bool) -> Engine<FakeBackend> {
        let mut backend = FakeBackend::new(self.caps(replace_pending));
        backend.set_waits_for_readiness(waits);
        let mut engine = Engine::new(backend);
        for bg in [BG0, BG1, BG2] {
            let info = BufferInfo {
                size: self.screen,
                format: XR24,
                modifier: Modifier::LINEAR,
            };
            engine.register_buffer(bg, info).unwrap();
        }
        let info = BufferInfo {
            size: Size::new(self.window.width, self.window.height),
            format: AR24,
            modifier: Modifier::LINEAR,
        };
        engine.register_buffer(OV, info).unwrap();
        engine
    }

    fn show(&self, engine: &mut Engine<FakeBackend>, bg: BufferId) -> Result<SubmissionId, Error> {
        let full = self.full();
        let src = Rect::new(0, 0, self.window.width, self.window.height);
        let mut ovl = Layer::new(OV, src, self.window, 1);
        ovl.blend = BlendMode::Premultiplied;
        let layers = [Layer::new(bg, full, full, 0), ovl];
        engine.present(&Frame {
            output: OUT,
            layers: &layers,
        })
    }
}

fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn presented(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented {
        output: OUT,
        submission,
    }
}

fn dropped(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Dropped {
        output: OUT,
        submission,
    }
}

fn released(buffer: BufferId) -> DisplayEvent {
    DisplayEvent::Released { buffer }
}

fn not_ready(buffer: BufferId) -> Result<SubmissionId, Error> {
    Err(Error::Present(PresentError::BufferNotReady(buffer)))
}

/// Counts submissions and their terminal events, and checks
/// `presented + dropped + in flight = submitted` whenever it settles.
#[derive(Default)]
struct Tally {
    submitted: usize,
    presented: usize,
    dropped: usize,
    events: Vec<DisplayEvent>,
}

impl Tally {
    fn submit(&mut self, result: Result<SubmissionId, Error>) -> SubmissionId {
        let submission = result.unwrap();
        self.submitted += 1;
        submission
    }

    /// Drains the engine and checks the identity.
    fn settle(&mut self, name: &str, engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
        let events = drain(engine);
        for event in &events {
            match event {
                DisplayEvent::Presented { .. } => self.presented += 1,
                DisplayEvent::Dropped { .. } => self.dropped += 1,
                _ => {}
            }
        }
        self.events.extend(events.iter().copied());
        let in_flight = usize::from(engine.backend().pending(OUT).is_some());
        assert_eq!(
            self.presented + self.dropped + in_flight,
            self.submitted,
            "{name}: latched + dropped + in flight != submitted: {:?}",
            self.events
        );
        events
    }
}

#[test]
fn one_plane_pending_and_one_ready_on_every_topology() {
    for topo in topologies() {
        let name = topo.name;
        // A non-waiting backend refuses the frame; the ready plane's buffer
        // does not help.
        let mut e = topo.engine(false, false);
        e.finish_write(BG0).unwrap();
        e.finish_write_pending(OV, T1).unwrap();
        assert_eq!(topo.show(&mut e, BG0), not_ready(OV), "{name}");
        assert_eq!(e.backend().commit_count(), 0, "{name}");
        assert_eq!(e.readiness(BG0), None, "{name}");
        assert_eq!(e.readiness(OV), Some(ReadinessState::Pending(T1)), "{name}");

        // A waiting backend takes the frame on both planes and holds it.
        let mut e = topo.engine(true, false);
        e.finish_write(BG0).unwrap();
        e.finish_write_pending(OV, T1).unwrap();
        let sub = topo.show(&mut e, BG0).unwrap();
        assert_eq!(e.backend().waiting_tokens(OUT), [T1], "{name}");
        // Only the pending buffer was handed over.
        assert!(
            e.backend().readiness_log().iter().all(|g| *g == (OV, T1)),
            "{name}"
        );
        e.backend_mut().vsync();
        assert!(drain(&mut e).is_empty(), "{name}");
        assert_eq!(e.backend().scanout(OUT), None, "{name}");

        e.backend_mut().signal_token(T1);
        e.backend_mut().vsync();
        assert_eq!(drain(&mut e), [presented(sub)], "{name}");
        let scanout = e.backend().scanout(OUT).unwrap();
        assert_eq!(scanout.len(), 2, "{name}");
        assert_eq!(scanout[0].plane, PlaneId(topo.planes[0].id), "{name}");
        assert_eq!(scanout[0].buffer, BG0, "{name}");
        assert_eq!(scanout[1].buffer, OV, "{name}");
        assert_eq!(e.buffer_state(OV), Some(BufferState::Scanning), "{name}");
        assert_eq!(e.readiness(OV), None, "{name}");
    }
}

#[test]
fn frame_is_refused_until_signal_on_a_non_waiting_backend() {
    for topo in topologies() {
        let name = topo.name;
        let mut e = topo.engine(false, false);
        e.finish_write(BG0).unwrap();
        e.finish_write_pending(OV, T1).unwrap();
        for _ in 0..3 {
            assert_eq!(topo.show(&mut e, BG0), not_ready(OV), "{name}");
            e.backend_mut().vsync();
        }
        assert_eq!(e.backend().commit_count(), 0, "{name}");
        assert!(e.backend().readiness_log().is_empty(), "{name}");
        assert!(drain(&mut e).is_empty(), "{name}");

        assert_eq!(e.readiness_signalled(T1), 1, "{name}");
        let sub = topo.show(&mut e, BG0).unwrap();
        e.backend_mut().vsync();
        assert_eq!(drain(&mut e), [presented(sub)], "{name}");
    }
}

#[test]
fn errored_fence_drops_the_frame_and_the_previous_one_stays_latched() {
    for topo in topologies() {
        let name = topo.name;
        let mut tally = Tally::default();
        let mut e = topo.engine(true, false);
        e.finish_write(BG0).unwrap();
        e.finish_write(OV).unwrap();
        let first = tally.submit(topo.show(&mut e, BG0));
        e.backend_mut().vsync();
        assert_eq!(tally.settle(name, &mut e), [presented(first)], "{name}");

        // The next background is pending on a fence that then errors.
        e.finish_write_pending(BG1, T1).unwrap();
        let second = tally.submit(topo.show(&mut e, BG1));
        e.backend_mut().vsync();
        assert!(tally.settle(name, &mut e).is_empty(), "{name}");

        assert_eq!(e.readiness_failed(T1), Ok(1), "{name}");
        assert_eq!(e.backend().failed_tokens(), [T1], "{name}");
        assert_eq!(
            tally.settle(name, &mut e),
            [dropped(second), released(BG1)],
            "{name}"
        );
        // The first frame is still the scanned-out one, untouched.
        assert_eq!(e.backend().scanout(OUT).unwrap()[0].buffer, BG0, "{name}");
        assert_eq!(e.buffer_state(BG0), Some(BufferState::Scanning), "{name}");
        assert_eq!(e.readiness(BG1), Some(ReadinessState::Failed(T1)), "{name}");
        // A late signal and a vsync latch nothing.
        e.backend_mut().signal_token(T1);
        e.backend_mut().vsync();
        assert!(tally.settle(name, &mut e).is_empty(), "{name}");
        assert_eq!(topo.show(&mut e, BG1), not_ready(BG1), "{name}");
        assert_eq!((tally.presented, tally.dropped), (1, 1), "{name}");
    }
}

#[test]
fn timeout_and_latch_resolve_each_submission_exactly_once() {
    for topo in topologies() {
        let name = topo.name;
        let start = |topo: &Topo| {
            let mut e = topo.engine(true, false);
            e.set_readiness_timeout(Some(100));
            e.advance_time(1000);
            e.finish_write(OV).unwrap();
            e.finish_write_pending(BG0, T1).unwrap();
            e
        };

        // The latch comes first: the timeout then finds a plainly ready buffer.
        let mut tally = Tally::default();
        let mut e = start(&topo);
        let sub = tally.submit(topo.show(&mut e, BG0));
        e.backend_mut().signal_token(T1);
        e.backend_mut().vsync();
        assert_eq!(tally.settle(name, &mut e), [presented(sub)], "{name}");
        e.advance_time(1100);
        assert!(tally.settle(name, &mut e).is_empty(), "{name}");
        assert!(e.backend().failed_tokens().is_empty(), "{name}");
        assert_eq!(e.readiness(BG0), None, "{name}");
        assert_eq!((tally.presented, tally.dropped), (1, 0), "{name}");

        // The timeout comes first: the late signal and vsync latch nothing.
        let mut tally = Tally::default();
        let mut e = start(&topo);
        let sub = tally.submit(topo.show(&mut e, BG0));
        e.advance_time(1100);
        assert_eq!(
            tally.settle(name, &mut e),
            [dropped(sub), released(BG0), released(OV)],
            "{name}"
        );
        e.backend_mut().signal_token(T1);
        e.backend_mut().vsync();
        assert!(tally.settle(name, &mut e).is_empty(), "{name}");
        assert_eq!(e.backend().scanout(OUT), None, "{name}");
        assert_eq!((tally.presented, tally.dropped), (0, 1), "{name}");
    }
}

/// BUG (composition-core): the engine times a waiting submission out and
/// tells the backend, but the backend had already latched it in the same
/// tick; the engine then polls that `Latched` for a submission it dropped and
/// fails with `Present(UnexpectedLatch)` instead of ending the submission
/// once. The race needs a decision (the latch wins, or the stale latch is
/// ignored); until then this test stays ignored.
#[test]
#[ignore = "core bug: timeout racing a latch gives UnexpectedLatch"]
fn timeout_racing_a_latch_in_one_tick_ends_the_submission_once() {
    for topo in topologies() {
        let name = topo.name;
        let mut tally = Tally::default();
        let mut e = topo.engine(true, false);
        e.set_readiness_timeout(Some(100));
        e.advance_time(1000);
        e.finish_write(OV).unwrap();
        e.finish_write_pending(BG0, T1).unwrap();
        tally.submit(topo.show(&mut e, BG0));
        // The backend latched, the engine has not drained yet, the deadline
        // passes.
        e.backend_mut().signal_token(T1);
        e.backend_mut().vsync();
        e.advance_time(1100);
        tally.settle(name, &mut e);
        e.advance_time(1200);
        tally.settle(name, &mut e);
        assert_eq!(
            tally.presented + tally.dropped,
            1,
            "{name}: {:?}",
            tally.events
        );
    }
}

#[test]
fn rotation_with_three_buffers_never_releases_a_pending_one_early() {
    for topo in topologies() {
        let name = topo.name;
        let mut tally = Tally::default();
        // Replacing a pending commit is allowed, so a frame can queue behind
        // a waiting one.
        let mut e = topo.engine(true, true);
        e.finish_write(OV).unwrap();
        e.finish_write(BG0).unwrap();
        let s0 = tally.submit(topo.show(&mut e, BG0));
        e.backend_mut().vsync();
        assert_eq!(tally.settle(name, &mut e), [presented(s0)], "{name}");

        // BG1 and BG2 wait on fences. BG1's frame is replaced by BG2's before
        // it ever latched: dropped, and only then is BG1 released.
        e.finish_write_pending(BG1, T1).unwrap();
        e.finish_write_pending(BG2, T2).unwrap();
        let s1 = tally.submit(topo.show(&mut e, BG1));
        e.backend_mut().vsync();
        assert!(tally.settle(name, &mut e).is_empty(), "{name}");
        assert_eq!(e.buffer_state(BG0), Some(BufferState::Scanning), "{name}");

        let s2 = tally.submit(topo.show(&mut e, BG2));
        assert_eq!(
            tally.settle(name, &mut e),
            [dropped(s1), released(BG1)],
            "{name}"
        );
        assert_eq!(e.buffer_state(BG2), Some(BufferState::Submitted), "{name}");

        // BG0 stays on screen, unreleased, while BG2 waits.
        e.backend_mut().signal_token(T1);
        e.backend_mut().vsync();
        assert!(tally.settle(name, &mut e).is_empty(), "{name}");
        assert_eq!(e.buffer_state(BG0), Some(BufferState::Scanning), "{name}");
        assert_eq!(e.backend().scanout(OUT).unwrap()[0].buffer, BG0, "{name}");

        // BG2's fence signals: it latches and only then is BG0 released.
        e.backend_mut().signal_token(T2);
        e.backend_mut().vsync();
        assert_eq!(
            tally.settle(name, &mut e),
            [presented(s2), released(BG0)],
            "{name}"
        );
        assert_eq!(e.backend().scanout(OUT).unwrap()[0].buffer, BG2, "{name}");

        // BG0 rewritten behind a third token: BG2 is released only once BG0's
        // frame latched.
        e.begin_write(BG0).unwrap();
        e.finish_write_pending(BG0, T3).unwrap();
        let s3 = tally.submit(topo.show(&mut e, BG0));
        e.backend_mut().vsync();
        assert!(tally.settle(name, &mut e).is_empty(), "{name}");
        assert_eq!(e.buffer_state(BG2), Some(BufferState::Scanning), "{name}");
        e.backend_mut().signal_token(T3);
        e.backend_mut().vsync();
        assert_eq!(
            tally.settle(name, &mut e),
            [presented(s3), released(BG2)],
            "{name}"
        );

        for buffer in [BG0, BG1, BG2] {
            let n = tally
                .events
                .iter()
                .filter(|x| **x == released(buffer))
                .count();
            assert_eq!(n, 1, "{name}: {buffer:?} released {n} times");
        }
        assert_eq!((tally.presented, tally.dropped), (3, 1), "{name}");
        assert_eq!(tally.submitted, 4, "{name}");
    }
}

#[test]
fn latched_plus_dropped_equals_submitted_throughout() {
    for topo in topologies() {
        let name = topo.name;
        let mut tally = Tally::default();
        let mut e = topo.engine(true, true);
        e.set_readiness_timeout(Some(50));
        e.finish_write(OV).unwrap();
        let mut now = 0u64;
        let mut next_token = 100u64;
        let buffers = [BG0, BG1, BG2];

        for round in 0..12usize {
            let bg = buffers[round % 3];
            // A buffer still on screen or queued cannot be rewritten; skip
            // its turn then.
            if e.begin_write(bg).is_err() {
                continue;
            }
            let token = ReadyToken(next_token);
            next_token += 1;
            e.finish_write_pending(bg, token).unwrap();
            tally.submit(topo.show(&mut e, bg));
            tally.settle(name, &mut e);

            match round % 4 {
                // The fence signals and the frame latches.
                0 | 1 => {
                    e.backend_mut().signal_token(token);
                    e.backend_mut().vsync();
                }
                // The fence errors.
                2 => {
                    e.readiness_failed(token).unwrap();
                }
                // Nothing signals until the timeout.
                _ => {
                    e.backend_mut().vsync();
                    now += 100;
                    e.advance_time(now);
                }
            }
            tally.settle(name, &mut e);
            now += 1;
        }
        assert!(tally.submitted > 0, "{name}");
        assert!(
            tally.presented > 0 && tally.dropped > 0,
            "{name}: {:?}",
            tally.events
        );
    }
}
