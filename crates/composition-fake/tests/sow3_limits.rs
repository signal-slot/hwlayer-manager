//! SoW §3.2 bounded-memory mode: every capacity limit of the core, exercised
//! at exactly its maximum and one past it, on the fake backend.
//!
//! Host-only results. Nothing here is a hardware claim and none of it counts
//! toward a milestone.
//!
//! What the code does at each limit (recorded by the assertions below):
//!
//! * `MAX_BUFFERS`: the next `register_buffer` fails with
//!   `PresentError::BufferTableFull`; it succeeds again after an unregister.
//! * `MAX_LAYERS`: a frame of exactly `MAX_LAYERS` layers is planned (given
//!   enough planes); one more is refused with `PlanError::TooManyLayers`,
//!   before the backend is asked.
//! * `MAX_OUTPUTS`, `MAX_PLANES`, `MAX_FORMATS`, `MAX_RESOURCE_GROUPS`:
//!   capabilities are `FixedVec`s, so describing one more is refused when it
//!   is pushed (`CapacityError`); nothing is truncated silently.
//! * `MAX_EVENTS`: a full reset (device loss with a frame on screen and one
//!   pending on every output, every buffer in use) loses no event.
//!
//! In-flight transactions: there is NO explicit constant. The bound is
//! implicit: at most one pending submission per output (a second one is
//! refused with `PresentError::Busy` unless the backend can replace a
//! pending one), so at most `MAX_OUTPUTS` are in flight, and the output
//! table holds at most `MAX_OUTPUTS` slots. An explicit maximum for in-flight
//! transactions needs an owner decision; it is not decided here.

use composition_core::limits::{
    MAX_BUFFERS, MAX_EVENTS, MAX_FORMATS, MAX_LAYERS, MAX_OUTPUTS, MAX_PLANES, MAX_RESOURCE_GROUPS,
};
use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId,
    PlaneKind, PresentError, Rect, ResourceGroup, Size, Zpos,
};
use composition_fake::FakeBackend;

const SIZE: Size = Size::new(64, 64);
const FULL: Rect = Rect::new(0, 0, 64, 64);

fn output(i: usize) -> OutputCaps {
    OutputCaps {
        id: OutputId(i as u32),
        size: SIZE,
        refresh_mhz: 60_000,
    }
}

fn plane(id: usize, zpos: i32, outputs: u32) -> PlaneCaps {
    let mut p = PlaneCaps {
        id: PlaneId(id as u32),
        kind: if zpos == 0 {
            PlaneKind::Primary
        } else {
            PlaneKind::Overlay
        },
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

/// `outs` outputs and `planes` planes; plane `n` serves the outputs in the
/// mask `mask(n)` and has z position `n`.
fn caps(outs: usize, planes: usize, mask: impl Fn(usize) -> u32) -> Capabilities {
    let mut c = Capabilities::default();
    for i in 0..outs {
        c.outputs.push(output(i)).unwrap();
    }
    for n in 0..planes {
        c.planes.push(plane(n, n as i32, mask(n))).unwrap();
    }
    c
}

fn info() -> BufferInfo {
    BufferInfo {
        size: SIZE,
        format: PixelFormat::ARGB8888,
        modifier: Modifier::LINEAR,
    }
}

fn layers(first_buffer: u32, n: usize) -> Vec<Layer> {
    (0..n)
        .map(|i| Layer::new(BufferId(first_buffer + i as u32), FULL, FULL, i as i32))
        .collect()
}

fn engine(c: Capabilities) -> Engine<FakeBackend> {
    Engine::new(FakeBackend::new(c))
}

fn register_ready(e: &mut Engine<FakeBackend>, first: u32, n: usize) {
    for i in 0..n {
        let b = BufferId(first + i as u32);
        e.register_buffer(b, info()).unwrap();
        e.finish_write(b).unwrap();
    }
}

fn drain(e: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut v = Vec::new();
    while let Some(ev) = e.poll_event().unwrap() {
        v.push(ev);
    }
    v
}

fn present(e: &mut Engine<FakeBackend>, output: usize, first: u32, n: usize) -> Result<(), Error> {
    let l = layers(first, n);
    e.present(&Frame {
        output: OutputId(output as u32),
        layers: &l,
    })
    .map(|_| ())
}

#[test]
fn buffers_max_then_full_then_room_after_unregister() {
    let mut e = engine(caps(1, 1, |_| 1));
    for i in 0..MAX_BUFFERS as u32 {
        e.register_buffer(BufferId(i), info()).unwrap();
    }
    let extra = BufferId(MAX_BUFFERS as u32);
    assert_eq!(
        e.register_buffer(extra, info()),
        Err(Error::Present(PresentError::BufferTableFull))
    );
    // The refusal changed nothing: the buffer is unknown, the others are not.
    assert_eq!(e.buffer_state(extra), None);
    assert!(e.buffer_state(BufferId(0)).is_some());

    e.unregister_buffer(BufferId(7)).unwrap();
    e.register_buffer(extra, info()).unwrap();
    assert_eq!(
        e.register_buffer(BufferId(1000), info()),
        Err(Error::Present(PresentError::BufferTableFull))
    );
}

#[test]
fn layers_max_is_planned_and_one_more_is_over_capacity() {
    // MAX_LAYERS planes on one output: exactly one plane per layer.
    let mut e = engine(caps(1, MAX_LAYERS, |_| 1));
    register_ready(&mut e, 0, MAX_LAYERS + 1);

    let at_max = layers(0, MAX_LAYERS);
    let plan = e
        .validate(&Frame {
            output: OutputId(0),
            layers: &at_max,
        })
        .expect("MAX_LAYERS layers with MAX_LAYERS planes validate");
    assert_eq!(plan.assignments().len(), MAX_LAYERS);

    let over = layers(0, MAX_LAYERS + 1);
    let checks = e.backend().check_count();
    assert_eq!(
        e.validate(&Frame {
            output: OutputId(0),
            layers: &over,
        }),
        Err(Error::Plan(PlanError::TooManyLayers {
            count: MAX_LAYERS + 1
        }))
    );
    // Refused before the backend was asked.
    assert_eq!(e.backend().check_count(), checks);
}

#[test]
fn layers_max_with_one_plane_short_is_refused_for_a_capability_reason() {
    // MAX_LAYERS layers are within the layer limit, so the refusal must come
    // from the planes, not from TooManyLayers.
    let mut e = engine(caps(1, MAX_LAYERS - 1, |_| 1));
    register_ready(&mut e, 0, MAX_LAYERS);
    let at_max = layers(0, MAX_LAYERS);
    let r = e.validate(&Frame {
        output: OutputId(0),
        layers: &at_max,
    });
    assert!(r.is_err());
    assert!(!matches!(
        r,
        Err(Error::Plan(PlanError::TooManyLayers { .. }))
    ));
}

#[test]
fn outputs_and_planes_at_max_work_and_one_more_is_refused_when_pushed() {
    let all = (1u32 << MAX_OUTPUTS) - 1;
    let c = caps(MAX_OUTPUTS, MAX_PLANES, |_| all);
    assert_eq!(c.outputs.len(), MAX_OUTPUTS);
    assert_eq!(c.planes.len(), MAX_PLANES);

    // The engine takes the full description and plans on the last output.
    let mut e = engine(c);
    assert_eq!(e.capabilities().outputs.len(), MAX_OUTPUTS);
    assert_eq!(e.capabilities().planes.len(), MAX_PLANES);
    register_ready(&mut e, 0, 1);
    let one = layers(0, 1);
    e.validate(&Frame {
        output: OutputId(MAX_OUTPUTS as u32 - 1),
        layers: &one,
    })
    .unwrap();
    // An output past the table does not exist.
    let beyond = OutputId(MAX_OUTPUTS as u32);
    assert_eq!(
        e.validate(&Frame {
            output: beyond,
            layers: &one,
        }),
        Err(Error::Plan(PlanError::UnknownOutput(beyond)))
    );

    // One more is refused when described; nothing is truncated silently.
    let mut c = caps(MAX_OUTPUTS, MAX_PLANES, |_| all);
    assert!(c.outputs.push(output(MAX_OUTPUTS)).is_err());
    assert!(c.planes.push(plane(MAX_PLANES, 0, all)).is_err());
    assert_eq!(c.outputs.len(), MAX_OUTPUTS);
    assert_eq!(c.planes.len(), MAX_PLANES);

    let mut p = plane(0, 0, 1);
    for _ in 1..MAX_FORMATS {
        p.formats
            .push(FormatModifier::linear(PixelFormat::ARGB8888))
            .unwrap();
    }
    assert_eq!(p.formats.len(), MAX_FORMATS);
    assert!(p
        .formats
        .push(FormatModifier::linear(PixelFormat::ARGB8888))
        .is_err());

    let mut g = Capabilities::default();
    for _ in 0..MAX_RESOURCE_GROUPS {
        g.resource_groups.push(ResourceGroup::default()).unwrap();
    }
    assert!(g.resource_groups.push(ResourceGroup::default()).is_err());
}

#[test]
fn in_flight_one_per_output_across_all_outputs() {
    // Planes dedicated to one output each.
    let per = MAX_PLANES / MAX_OUTPUTS;
    let mut e = engine(caps(MAX_OUTPUTS, MAX_PLANES, |n| 1 << (n / per)));
    register_ready(&mut e, 0, 2 * MAX_OUTPUTS);

    for o in 0..MAX_OUTPUTS {
        present(&mut e, o, o as u32, 1).expect("first submission per output");
    }
    // MAX_OUTPUTS submissions in flight; each output refuses a second one.
    for o in 0..MAX_OUTPUTS {
        assert_eq!(
            present(&mut e, o, (MAX_OUTPUTS + o) as u32, 1),
            Err(Error::Present(PresentError::Busy(OutputId(o as u32))))
        );
        assert!(e.backend().pending(OutputId(o as u32)).is_some());
    }
    // After the latches every output takes the next frame.
    e.backend_mut().vsync();
    let events = drain(&mut e);
    let presented = events
        .iter()
        .filter(|ev| matches!(ev, DisplayEvent::Presented { .. }))
        .count();
    assert_eq!(presented, MAX_OUTPUTS);
    for o in 0..MAX_OUTPUTS {
        present(&mut e, o, (MAX_OUTPUTS + o) as u32, 1).expect("room again after the latch");
    }
}

#[test]
fn full_reset_keeps_every_event() {
    // The queue is sized for 2 * MAX_LAYERS + 1 events per output; check the
    // sizing, then drive a reset as full as the buffer table allows: a frame
    // on screen and one pending on every output, every buffer in use.
    const { assert!(MAX_EVENTS >= MAX_OUTPUTS * (2 * MAX_LAYERS + 1)) };
    let n = MAX_BUFFERS / MAX_OUTPUTS / 2;
    let all = (1u32 << MAX_OUTPUTS) - 1;
    let mut e = engine(caps(MAX_OUTPUTS, MAX_PLANES, |_| all));
    register_ready(&mut e, 0, MAX_BUFFERS);

    for o in 0..MAX_OUTPUTS {
        present(&mut e, o, (o * 2 * n) as u32, n).unwrap();
    }
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e).len(), MAX_OUTPUTS);
    for o in 0..MAX_OUTPUTS {
        present(&mut e, o, (o * 2 * n + n) as u32, n).unwrap();
    }

    e.backend_mut().lose_device();
    let events = drain(&mut e);
    assert!(events.len() <= MAX_EVENTS);
    let lost = events
        .iter()
        .filter(|ev| matches!(ev, DisplayEvent::DeviceLost))
        .count();
    let dropped = events
        .iter()
        .filter(|ev| matches!(ev, DisplayEvent::Dropped { .. }))
        .count();
    assert_eq!((lost, dropped), (1, MAX_OUTPUTS));
    // Every buffer in use is released exactly once.
    let mut released: Vec<u32> = events
        .iter()
        .filter_map(|ev| match ev {
            DisplayEvent::Released { buffer } => Some(buffer.0),
            _ => None,
        })
        .collect();
    released.sort_unstable();
    let expected: Vec<u32> = (0..(MAX_OUTPUTS * 2 * n) as u32).collect();
    assert_eq!(released, expected);
}
