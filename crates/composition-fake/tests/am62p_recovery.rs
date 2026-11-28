//! Producer-restart and recovery scenarios on the AM62P DSS two-plane
//! topology, on the fake backend (M3-03, host side).
//!
//! HOST SIMULATION, NOT A HARDWARE RESULT. The topology is defined locally:
//! one video port, plane `VID` (id 31, primary, fixed zpos 0) fed by the MCU
//! R5F producer and plane `VIDL` (id 41, overlay, fixed zpos 1) fed by the
//! Linux client; neither scales. Nothing here ran on the board and nothing
//! counts toward M3: the tests show only how the shared engine and the fake
//! backend account for plane ownership, commits, latches and events when a
//! producer goes away and comes back.
//!
//! Modeled stand-ins: an R5F remoteproc stop is the R5F layer vanishing from
//! the frames and its buffers being unregistered; a start is new buffers under
//! the same ids and the layer returning; a modeset is `set_capabilities` with
//! another output size; a Linux client restart is the same for the Linux
//! layer. The fake has no remoteproc, no DSS shadow registers, no GO bit and
//! no real timing. "Latched" is the number of `Presented` events.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId,
    PlaneKind, PresentError, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::{FakeBackend, PlaneState};

const OUT: OutputId = OutputId(0);
const VID: PlaneId = PlaneId(31);
const VIDL: PlaneId = PlaneId(41);
const R5F: BufferId = BufferId(1);
const R5F_B: BufferId = BufferId(2);
const LINUX: BufferId = BufferId(3);
const LINUX_B: BufferId = BufferId(4);
const BIG: Size = Size::new(1280, 720);
const SMALL: Size = Size::new(800, 480);
const R5F_FMT: PixelFormat = PixelFormat::XRGB8888;
const LINUX_FMT: PixelFormat = PixelFormat::ARGB8888;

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

fn caps_for(size: Size) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size,
            refresh_mhz: 60_000,
        })
        .unwrap();
    caps.planes
        .push(plane(VID, PlaneKind::Primary, 0, R5F_FMT))
        .unwrap();
    caps.planes
        .push(plane(VIDL, PlaneKind::Overlay, 1, LINUX_FMT))
        .unwrap();
    caps
}

fn full(size: Size) -> Rect {
    Rect::new(0, 0, size.width, size.height)
}

fn register(e: &mut Engine<FakeBackend>, id: BufferId, size: Size, format: PixelFormat) {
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
}

fn r5f(buffer: BufferId, size: Size) -> Layer {
    Layer::new(buffer, full(size), full(size), 0)
}

fn linux(buffer: BufferId, size: Size) -> Layer {
    let mut l = Layer::new(buffer, full(size), full(size), 1);
    l.blend = BlendMode::Premultiplied;
    l
}

fn present(e: &mut Engine<FakeBackend>, layers: &[Layer]) -> Result<SubmissionId, Error> {
    e.present(&Frame {
        output: OUT,
        layers,
    })
}

fn drain(e: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(ev) = e.poll_event().unwrap() {
        events.push(ev);
    }
    events
}

fn presented(submission: SubmissionId) -> DisplayEvent {
    DisplayEvent::Presented {
        output: OUT,
        submission,
    }
}

fn released(buffer: BufferId) -> DisplayEvent {
    DisplayEvent::Released { buffer }
}

fn on(plane: PlaneId, buffer: BufferId, zpos: i32) -> PlaneState {
    PlaneState {
        plane,
        buffer,
        zpos,
    }
}

/// Counts what the board report counts: latches and releases.
#[derive(Default)]
struct Tally {
    latched: u32,
    released: Vec<BufferId>,
}

impl Tally {
    fn add(&mut self, events: &[DisplayEvent]) {
        for ev in events {
            match ev {
                DisplayEvent::Presented { .. } => self.latched += 1,
                DisplayEvent::Released { buffer } => self.released.push(*buffer),
                _ => {}
            }
        }
    }
}

/// Both producers on screen: R5F on VID, Linux on VIDL, one commit latched.
fn both_running() -> (Engine<FakeBackend>, Tally, SubmissionId) {
    let mut e = Engine::new(FakeBackend::new(caps_for(BIG)));
    register(&mut e, R5F, BIG, R5F_FMT);
    register(&mut e, LINUX, BIG, LINUX_FMT);
    let s = present(&mut e, &[r5f(R5F, BIG), linux(LINUX, BIG)]).unwrap();
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert_eq!(events, [presented(s)]);
    let mut t = Tally::default();
    t.add(&events);
    assert_eq!(
        e.backend().scanout(OUT).unwrap(),
        [on(VID, R5F, 0), on(VIDL, LINUX, 1)]
    );
    (e, t, s)
}

/// The R5F is stopped and started through remoteproc: its plane is freed at
/// the next latch, its buffer is released once, and the restarted producer
/// reacquires the same plane while the Linux layer never moves.
#[test]
fn r5f_restart_after_remoteproc_stop_reacquires_its_plane() {
    let (mut e, mut t, s1) = both_running();
    assert_eq!((e.backend().commit_count(), t.latched), (1, 1));

    // Stop: the R5F layer is gone from the next frame.
    let s2 = present(&mut e, &[linux(LINUX, BIG)]).unwrap();
    assert!(s2 > s1);
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert_eq!(events, [presented(s2), released(R5F)]);
    t.add(&events);
    assert_eq!(e.backend().scanout(OUT).unwrap(), [on(VIDL, LINUX, 1)]);
    assert_eq!(e.buffer_state(R5F), Some(BufferState::Ready));
    assert_eq!(e.buffer_state(LINUX), Some(BufferState::Scanning));
    e.unregister_buffer(R5F).unwrap();
    assert_eq!(e.buffer_state(R5F), None);

    // While stopped, a frame naming the gone buffer is refused, no commit.
    assert!(present(&mut e, &[r5f(R5F, BIG), linux(LINUX, BIG)]).is_err());
    assert_eq!(e.backend().commit_count(), 2);
    assert!(drain(&mut e).is_empty());

    // Start: new buffers under the old id, the layer returns, VID is back.
    register(&mut e, R5F, BIG, R5F_FMT);
    let s3 = present(&mut e, &[r5f(R5F, BIG), linux(LINUX, BIG)]).unwrap();
    assert!(s3 > s2);
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert_eq!(events, [presented(s3)]);
    t.add(&events);
    assert_eq!(
        e.backend().scanout(OUT).unwrap(),
        [on(VID, R5F, 0), on(VIDL, LINUX, 1)]
    );
    assert_eq!(e.buffer_state(R5F), Some(BufferState::Scanning));

    // Latched count equals commits; the R5F buffer was released once and the
    // Linux buffer never.
    assert_eq!(e.backend().commit_count(), 3);
    assert_eq!(t.latched, 3);
    assert_eq!(t.released, [R5F]);
    assert_eq!(e.backend().pending(OUT), None);
}

/// A restart with a frame still pending: the R5F buffer cannot be
/// unregistered until the frame without it has latched.
#[test]
fn r5f_buffer_stays_in_use_until_the_frame_without_it_latches() {
    let (mut e, mut t, _) = both_running();
    let s2 = present(&mut e, &[linux(LINUX, BIG)]).unwrap();
    assert_eq!(
        e.unregister_buffer(R5F),
        Err(Error::Present(PresentError::BufferInUse(R5F)))
    );
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert_eq!(events, [presented(s2), released(R5F)]);
    t.add(&events);
    e.unregister_buffer(R5F).unwrap();
    assert_eq!((e.backend().commit_count(), t.latched), (2, 2));
}

/// A modeset while the R5F plane is active: the change is reported, the
/// frame on screen and pending state are untouched, the old R5F buffer no
/// longer fits (no scaling) and is refused without a commit, and the R5F
/// returns with a buffer sized for the new mode on the same plane.
#[test]
fn modeset_while_the_r5f_plane_is_active() {
    let (mut e, mut t, s1) = both_running();

    e.backend_mut().set_capabilities(caps_for(SMALL));
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(e.capabilities().outputs[0].size, SMALL);
    assert_eq!(
        e.backend().scanout(OUT).unwrap(),
        [on(VID, R5F, 0), on(VIDL, LINUX, 1)]
    );
    assert_eq!(e.backend().commit_count(), 1);

    // The 1280x720 buffers shown in the 800x480 mode would need scaling.
    let shrunk = [
        Layer::new(R5F, full(BIG), full(SMALL), 0),
        linux(LINUX, BIG),
    ];
    assert!(present(&mut e, &shrunk).is_err());
    assert_eq!(e.backend().commit_count(), 1);
    assert_eq!(e.backend().pending(OUT), None);

    // Both producers re-register at the new size and present again.
    register(&mut e, R5F_B, SMALL, R5F_FMT);
    register(&mut e, LINUX_B, SMALL, LINUX_FMT);
    let s2 = present(&mut e, &[r5f(R5F_B, SMALL), linux(LINUX_B, SMALL)]).unwrap();
    assert!(s2 > s1);
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert_eq!(
        events,
        [presented(s2), released(R5F), released(LINUX)],
        "the old-mode buffers are released once the new frame latches"
    );
    t.add(&events);
    assert_eq!(
        e.backend().scanout(OUT).unwrap(),
        [on(VID, R5F_B, 0), on(VIDL, LINUX_B, 1)]
    );
    e.unregister_buffer(R5F).unwrap();
    e.unregister_buffer(LINUX).unwrap();
    assert_eq!((e.backend().commit_count(), t.latched), (2, 2));
}

/// A modeset with an R5F frame pending: the pending frame still latches,
/// once.
#[test]
fn modeset_with_an_r5f_frame_pending_latches_it_once() {
    let (mut e, mut t, _) = both_running();
    register(&mut e, R5F_B, BIG, R5F_FMT);
    let s2 = present(&mut e, &[r5f(R5F_B, BIG), linux(LINUX, BIG)]).unwrap();
    e.backend_mut().set_capabilities(caps_for(SMALL));
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(e.backend().pending(OUT), Some(s2));
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert_eq!(events, [presented(s2), released(R5F)]);
    t.add(&events);
    assert_eq!((e.backend().commit_count(), t.latched), (2, 2));
    assert_eq!(
        e.backend().scanout(OUT).unwrap(),
        [on(VID, R5F_B, 0), on(VIDL, LINUX, 1)]
    );
}

/// The Linux side restarts its client: VIDL is freed and reacquired, and the
/// R5F plane is never disturbed (its buffer is not released, it keeps
/// scanning throughout).
#[test]
fn linux_client_restart_leaves_the_r5f_plane_alone() {
    let (mut e, mut t, s1) = both_running();

    // Client gone: only the R5F layer remains.
    let s2 = present(&mut e, &[r5f(R5F, BIG)]).unwrap();
    assert!(s2 > s1);
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert_eq!(events, [presented(s2), released(LINUX)]);
    t.add(&events);
    assert_eq!(e.backend().scanout(OUT).unwrap(), [on(VID, R5F, 0)]);
    assert_eq!(e.buffer_state(R5F), Some(BufferState::Scanning));
    e.unregister_buffer(LINUX).unwrap();

    // Client back with new buffers under the old id.
    register(&mut e, LINUX, BIG, LINUX_FMT);
    let s3 = present(&mut e, &[r5f(R5F, BIG), linux(LINUX, BIG)]).unwrap();
    assert!(s3 > s2);
    e.backend_mut().vsync();
    let events = drain(&mut e);
    assert_eq!(events, [presented(s3)]);
    t.add(&events);
    assert_eq!(
        e.backend().scanout(OUT).unwrap(),
        [on(VID, R5F, 0), on(VIDL, LINUX, 1)]
    );

    assert_eq!(e.backend().commit_count(), 3);
    assert_eq!(t.latched, 3);
    assert_eq!(t.released, [LINUX], "the R5F buffer was never released");
}

/// Both producers restart in turn; ownership alternates and every commit
/// latches.
#[test]
fn both_producers_restart_in_turn() {
    let (mut e, mut t, _) = both_running();
    for round in 0..3u32 {
        // R5F restarts.
        present(&mut e, &[linux(LINUX, BIG)]).unwrap();
        e.backend_mut().vsync();
        t.add(&drain(&mut e));
        e.unregister_buffer(R5F).unwrap();
        register(&mut e, R5F, BIG, R5F_FMT);
        present(&mut e, &[r5f(R5F, BIG), linux(LINUX, BIG)]).unwrap();
        e.backend_mut().vsync();
        t.add(&drain(&mut e));
        // Linux restarts.
        present(&mut e, &[r5f(R5F, BIG)]).unwrap();
        e.backend_mut().vsync();
        t.add(&drain(&mut e));
        e.unregister_buffer(LINUX).unwrap();
        register(&mut e, LINUX, BIG, LINUX_FMT);
        present(&mut e, &[r5f(R5F, BIG), linux(LINUX, BIG)]).unwrap();
        e.backend_mut().vsync();
        t.add(&drain(&mut e));
        assert_eq!(
            e.backend().scanout(OUT).unwrap(),
            [on(VID, R5F, 0), on(VIDL, LINUX, 1)],
            "round {round}"
        );
    }
    assert_eq!(e.backend().commit_count(), 13);
    assert_eq!(t.latched, 13);
    assert_eq!(t.released.iter().filter(|b| **b == R5F).count(), 3);
    assert_eq!(t.released.iter().filter(|b| **b == LINUX).count(), 3);
}
