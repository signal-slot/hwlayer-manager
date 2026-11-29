//! SoW §7 stale producers, after the crash: restart and recovery.
//!
//! `sow7_stale_producer.rs` follows a producer that stops. These tests
//! follow what comes next: the producer process is killed (SIGKILL) while
//! its buffer is on a plane, the compositor falls back to the application
//! layer alone, and a new producer instance comes back.
//!
//! As found: the engine has no notion of a "stale producer" and never
//! notices one. It sees no event when a producer dies, and no liveness
//! timer exists for buffers that were never submitted. Marking a producer
//! stale and choosing the fallback frame is the caller's job (here: the
//! test stops listing the producer's layer). The engine's part, and what is
//! asserted here, is that it then
//!
//! * keeps the dead producer's buffer on its plane until a frame without it
//!   has latched, and never releases a buffer the display still scans out;
//! * refuses to unregister a buffer that is on screen or submitted, and
//!   accepts it afterwards, also for a buffer left `Writable` mid-write;
//! * accepts a new instance, with new or with the very same buffer ids, and
//!   puts its layer back on the overlay plane in a bounded number of frames
//!   (one `present` and one vsync);
//! * leaves the application layer on its own plane throughout, and holds no
//!   state of a dead instance once its buffers are unregistered.
//!
//! Gap, not tested for: nothing releases the buffers of a dead producer by
//! itself. Without the caller's unregister they stay registered forever.

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, PresentError, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 1280, 720);
const BOTTOM: PlaneId = PlaneId(31);
const TOP: PlaneId = PlaneId(41);

/// The application layer's buffers: they live as long as the compositor.
const APP: [BufferId; 2] = [BufferId(1), BufferId(2)];

/// Buffer ids of producer instance `n`: two buffers from `100 + 10 n`.
fn producer_pool(instance: u32) -> [BufferId; 2] {
    let base = 100 + 10 * instance;
    [BufferId(base), BufferId(base + 1)]
}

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

fn info(format: PixelFormat) -> BufferInfo {
    BufferInfo {
        size: Size::new(1280, 720),
        format,
        modifier: Modifier::LINEAR,
    }
}

/// Small deterministic generator (Numerical Recipes LCG).
struct Lcg(u32);

impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0 >> 8
    }

    fn below(&mut self, n: u32) -> u32 {
        self.next() % n
    }
}

/// The compositor with its application layer, and the checks that run
/// after every refresh.
struct Rig {
    engine: Engine<FakeBackend>,
    app_next: usize,
    /// Every event seen, in order.
    log: Vec<DisplayEvent>,
}

impl Rig {
    fn new() -> Self {
        let mut engine = Engine::new(FakeBackend::new(caps()));
        for buffer in APP {
            engine
                .register_buffer(buffer, info(PixelFormat::RGB565))
                .unwrap();
            engine.finish_write(buffer).unwrap();
        }
        Rig {
            engine,
            app_next: 0,
            log: Vec::new(),
        }
    }

    fn register_producer(&mut self, instance: u32) {
        for buffer in producer_pool(instance) {
            self.engine
                .register_buffer(buffer, info(PixelFormat::ARGB8888))
                .unwrap();
        }
    }

    fn scanout(&self) -> Vec<(PlaneId, BufferId)> {
        self.engine
            .backend()
            .scanout(OUT)
            .map(|planes| planes.iter().map(|p| (p.plane, p.buffer)).collect())
            .unwrap_or_default()
    }

    /// Present the application layer, plus the producer's buffer if given.
    fn present(&mut self, producer: Option<BufferId>) -> Result<SubmissionId, Error> {
        let app = APP[self.app_next];
        let mut layers = vec![Layer::new(app, FULL, FULL, 0)];
        if let Some(buffer) = producer {
            layers.push(Layer::new(buffer, FULL, FULL, 1));
        }
        let result = self.engine.present(&Frame {
            output: OUT,
            layers: &layers,
        });
        if result.is_ok() {
            self.app_next = (self.app_next + 1) % APP.len();
        }
        result
    }

    /// One display refresh; drains the events and checks the invariants.
    fn vsync(&mut self) -> Vec<DisplayEvent> {
        self.engine.backend_mut().vsync();
        let mut events = Vec::new();
        while let Some(event) = self.engine.poll_event().unwrap() {
            events.push(event);
        }
        self.log.extend(events.iter().copied());
        self.check(&events);
        events
    }

    /// No released buffer is on a plane or submitted; every buffer on a
    /// plane is `Scanning`; the application layer stays on its own plane.
    fn check(&self, events: &[DisplayEvent]) {
        let scanout = self.scanout();
        for event in events {
            if let DisplayEvent::Released { buffer } = event {
                assert!(
                    scanout.iter().all(|(_, b)| b != buffer),
                    "{buffer:?} released while scanned out"
                );
                let state = self.engine.buffer_state(*buffer);
                assert_ne!(state, Some(BufferState::Scanning));
                assert_ne!(state, Some(BufferState::Submitted));
            }
        }
        for (plane, buffer) in &scanout {
            assert_eq!(
                self.engine.buffer_state(*buffer),
                Some(BufferState::Scanning),
                "{buffer:?} on {plane:?}"
            );
            let expected = if APP.contains(buffer) { BOTTOM } else { TOP };
            assert_eq!(*plane, expected, "{buffer:?} on the wrong plane");
        }
    }

    /// Present, then refresh, until the frame is on screen. Returns the
    /// number of frames it took (a frame is a present plus a vsync).
    fn show(&mut self, producer: Option<BufferId>, bound: u32) -> u32 {
        for frame in 1..=bound {
            self.present(producer).unwrap();
            self.vsync();
            let has_producer = self.scanout().iter().any(|(p, _)| *p == TOP);
            if has_producer == producer.is_some() {
                return frame;
            }
        }
        panic!("not on screen within {bound} frames");
    }

    /// The fallback: frames of the application layer alone, until the dead
    /// producer's buffer is gone from the planes.
    fn fall_back(&mut self) {
        // As found: a second present while one is pending is refused
        // (`Busy`), so the fallback waits for the dead producer's last
        // frame to latch first.
        if self.engine.backend().pending(OUT).is_some() {
            assert_eq!(
                self.present(None),
                Err(Error::Present(PresentError::Busy(OUT)))
            );
            self.vsync();
        }
        self.show(None, 2);
        assert_eq!(self.scanout().len(), 1);
    }

    /// The caller's cleanup of a dead instance. Everything the producer
    /// held must be unregistrable once the fallback has latched.
    fn reap(&mut self, instance: u32) {
        for buffer in producer_pool(instance) {
            self.engine.unregister_buffer(buffer).unwrap();
            assert_eq!(self.engine.buffer_state(buffer), None);
        }
    }

    /// Registered buffers among every id ever used up to `instances`.
    fn registered(&self, instances: u32) -> usize {
        let app = APP
            .iter()
            .filter(|b| self.engine.buffer_state(**b).is_some());
        let producers = (0..=instances)
            .flat_map(producer_pool)
            .filter(|b| self.engine.buffer_state(*b).is_some());
        app.count() + producers.count()
    }
}

fn released_count(log: &[DisplayEvent], buffer: BufferId) -> usize {
    log.iter()
        .filter(|e| **e == DisplayEvent::Released { buffer })
        .count()
}

#[test]
fn killed_producer_buffer_stays_on_its_plane_until_the_fallback_latches() {
    let mut rig = Rig::new();
    rig.register_producer(0);
    let [a, b] = producer_pool(0);
    rig.engine.finish_write(a).unwrap();
    assert_eq!(rig.show(Some(a), 2), 1);
    assert_eq!(rig.engine.buffer_state(a), Some(BufferState::Scanning));

    // SIGKILL while `b` is half written: the engine hears nothing.
    rig.engine.begin_write(b).unwrap();
    for _ in 0..5 {
        assert!(rig.vsync().is_empty());
    }
    assert!(rig.scanout().contains(&(TOP, a)));
    // The dead producer's buffers cannot be reclaimed behind the display.
    let in_use = Err(Error::Present(PresentError::BufferInUse(a)));
    assert_eq!(rig.engine.unregister_buffer(a), in_use);

    // Fallback: the submitted frame has no producer layer. `a` is still
    // scanned out until that frame latches, and only then released.
    rig.present(None).unwrap();
    assert!(rig.scanout().contains(&(TOP, a)));
    assert_eq!(rig.engine.buffer_state(a), Some(BufferState::Scanning));
    let events = rig.vsync();
    assert!(events.contains(&DisplayEvent::Released { buffer: a }));
    assert_eq!(rig.scanout().len(), 1);
    assert_eq!(released_count(&rig.log, a), 1);

    // The half-written buffer was never on screen; both can be reaped.
    assert_eq!(rig.engine.buffer_state(b), Some(BufferState::Writable));
    rig.reap(0);
    assert_eq!(rig.registered(0), APP.len());
}

#[test]
fn killed_with_a_frame_submitted_but_not_latched() {
    let mut rig = Rig::new();
    rig.register_producer(0);
    let [a, b] = producer_pool(0);
    rig.engine.finish_write(a).unwrap();
    rig.show(Some(a), 2);
    rig.engine.finish_write(b).unwrap();

    // `b` is submitted, then the producer dies before the vsync. The
    // engine does not take a committed frame back: it latches, and the
    // fallback follows.
    rig.present(Some(b)).unwrap();
    assert_eq!(rig.engine.buffer_state(b), Some(BufferState::Submitted));
    rig.vsync();
    assert!(rig.scanout().contains(&(TOP, b)));
    rig.fall_back();
    assert_eq!(released_count(&rig.log, a), 1);
    assert_eq!(released_count(&rig.log, b), 1);
    rig.reap(0);
    assert_eq!(rig.registered(0), APP.len());
}

#[test]
fn restarted_producer_comes_back_with_new_or_the_same_buffer_ids() {
    for same_ids in [false, true] {
        let mut rig = Rig::new();
        rig.register_producer(0);
        let [a, _] = producer_pool(0);
        rig.engine.finish_write(a).unwrap();
        rig.show(Some(a), 2);
        rig.fall_back();
        rig.reap(0);

        // The new instance: a fresh pool, or the old ids again.
        let instance = if same_ids { 0 } else { 1 };
        rig.register_producer(instance);
        let [na, nb] = producer_pool(instance);
        // A new buffer starts Writable: not presentable until finished.
        assert_eq!(
            rig.present(Some(na)),
            Err(Error::Present(PresentError::BufferNotReady(na)))
        );
        assert_eq!(rig.scanout().len(), 1);
        rig.engine.finish_write(na).unwrap();
        // Bounded: back on the overlay plane within one frame.
        assert_eq!(rig.show(Some(na), 3), 1, "same_ids={same_ids}");
        assert!(rig.scanout().contains(&(TOP, na)));
        // And it rotates normally again.
        rig.engine.finish_write(nb).unwrap();
        assert_eq!(rig.show(Some(nb), 3), 1);
        // Re-used ids were released once by the old instance as well.
        let before = if same_ids { 1 } else { 0 };
        assert_eq!(released_count(&rig.log, na), before + 1);
        assert_eq!(rig.registered(1), APP.len() + 2);
    }
}

#[test]
fn a_producer_that_only_resumes_needs_no_re_registration() {
    // As found: a producer that was stalled, not killed, and kept its
    // buffers registered is accepted at once; the engine keeps no "stale"
    // flag that has to be cleared. The marking was the caller's.
    let mut rig = Rig::new();
    rig.register_producer(0);
    let [a, b] = producer_pool(0);
    rig.engine.finish_write(a).unwrap();
    rig.show(Some(a), 2);
    rig.fall_back();
    rig.engine.finish_write(b).unwrap();
    assert_eq!(rig.show(Some(b), 2), 1);
    assert!(rig.scanout().contains(&(TOP, b)));
}

#[test]
fn seeded_crash_restart_cycles_leak_nothing_and_never_move_the_application() {
    let mut rng = Lcg(0x5eed_0007);
    let mut rig = Rig::new();
    let baseline = rig.registered(0);
    assert_eq!(baseline, APP.len());
    let cycles = 50u32;

    for cycle in 0..cycles {
        // Alternate at random between fresh ids and re-used ids.
        let instance = if rng.below(2) == 0 { 0 } else { cycle + 1 };
        rig.register_producer(instance);
        let [a, b] = producer_pool(instance);
        rig.engine.finish_write(a).unwrap();
        assert_eq!(rig.show(Some(a), 3), 1, "cycle {cycle}");

        // A few healthy frames of rotation, then the crash point.
        let (mut cur, mut other) = (a, b);
        for _ in 0..rng.below(4) {
            // A released buffer is written again: begin, then finish.
            rig.engine.begin_write(other).unwrap();
            rig.engine.finish_write(other).unwrap();
            assert_eq!(rig.show(Some(other), 3), 1);
            std::mem::swap(&mut cur, &mut other);
        }
        // `other` is the buffer the producer would write next.
        match rng.below(3) {
            // Killed idle, the last frame latched.
            0 => {}
            // Killed mid-write of the next buffer.
            1 => rig.engine.begin_write(other).unwrap(),
            // Killed right after submitting; the frame latches later.
            _ => {
                rig.engine.begin_write(other).unwrap();
                rig.engine.finish_write(other).unwrap();
                rig.present(Some(other)).unwrap();
            }
        }
        // The engine hears nothing: quiet refreshes only.
        for _ in 0..rng.below(4) {
            rig.vsync();
        }

        rig.fall_back();
        assert!(rig.scanout().iter().all(|(_, buf)| APP.contains(buf)));
        rig.reap(instance);
        assert_eq!(rig.registered(cycle + 1), baseline, "cycle {cycle}");
        assert_eq!(rig.engine.backend().pending(OUT), None);
    }
    assert_eq!(rig.registered(cycles), baseline);
}

#[test]
fn crash_cycles_are_deterministic() {
    fn run() -> Vec<DisplayEvent> {
        let mut rig = Rig::new();
        for cycle in 0..10 {
            rig.register_producer(cycle);
            let [a, b] = producer_pool(cycle);
            rig.engine.finish_write(a).unwrap();
            rig.show(Some(a), 3);
            rig.engine.begin_write(b).unwrap();
            rig.fall_back();
            rig.reap(cycle);
        }
        rig.log
    }
    assert_eq!(run(), run());
}
