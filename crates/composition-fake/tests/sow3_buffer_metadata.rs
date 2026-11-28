//! SoW §3.2/§3.3: the core works with opaque registered buffer ids and the
//! API defines buffer registration and immutable buffer metadata.
//!
//! Host results on the fake backend; nothing here is hardware evidence.
//!
//! Gaps (current behaviour is asserted; each is marked `gap: ...; owner
//! decision` where it is used):
//! - There is no API to change a buffer's metadata, so "immutable while in
//!   flight" holds by absence; a resize or reformat needs unregister and
//!   register, possible only when idle.
//! - Unregistering an in-flight buffer is rejected (`BufferInUse`), never
//!   deferred.
//! - A layer has no format of its own; the format is the registered one, so
//!   a "format mismatch" can only show up as no plane accepting it.

use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlanError,
    PlaneCaps, PlaneId, PlaneKind, PresentError, Rect, Size, SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(640, 480),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PlaneId(1),
        kind: PlaneKind::Primary,
        outputs: 1,
        zpos: Zpos::Fixed(0),
        blend_modes: BlendMode::Opaque.mask(),
        ..PlaneCaps::default()
    };
    plane
        .formats
        .push(FormatModifier::linear(PixelFormat::RGB565))
        .unwrap();
    caps.planes.push(plane).unwrap();
    caps
}

fn info() -> BufferInfo {
    BufferInfo {
        size: Size::new(640, 480),
        format: PixelFormat::RGB565,
        modifier: Modifier::LINEAR,
    }
}

fn engine() -> Engine<FakeBackend> {
    Engine::new(FakeBackend::new(caps()))
}

fn ready(engine: &mut Engine<FakeBackend>, id: BufferId, info: BufferInfo) {
    engine.register_buffer(id, info).unwrap();
    engine.finish_write(id).unwrap();
}

fn validate(engine: &mut Engine<FakeBackend>, id: BufferId, source: Rect) -> Result<(), Error> {
    let layers = [Layer::new(id, source, FULL, 0)];
    engine
        .validate(&Frame {
            output: OUT,
            layers: &layers,
        })
        .map(|_| ())
}

fn present(engine: &mut Engine<FakeBackend>, id: BufferId) -> SubmissionId {
    let layers = [Layer::new(id, FULL, FULL, 0)];
    engine
        .present(&Frame {
            output: OUT,
            layers: &layers,
        })
        .unwrap()
}

fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

#[test]
fn registering_an_id_twice_is_rejected_and_keeps_the_original_metadata() {
    let id = BufferId(7);
    let mut engine = engine();
    ready(&mut engine, id, info());

    // Same metadata.
    assert_eq!(
        engine.register_buffer(id, info()),
        Err(Error::Present(PresentError::DuplicateBuffer(id)))
    );
    // Different metadata: a larger size and another format.
    let other = BufferInfo {
        size: Size::new(1920, 1080),
        format: PixelFormat::ARGB8888,
        modifier: Modifier::LINEAR,
    };
    assert_eq!(
        engine.register_buffer(id, other),
        Err(Error::Present(PresentError::DuplicateBuffer(id)))
    );

    // The original metadata still decides: full size plans on RGB565, the
    // larger source of the rejected registration does not fit.
    assert_eq!(engine.buffer_state(id), Some(BufferState::Ready));
    validate(&mut engine, id, FULL).unwrap();
    assert_eq!(
        validate(&mut engine, id, Rect::new(0, 0, 1920, 1080)),
        Err(Error::Plan(PlanError::InvalidSource { layer: 0 }))
    );
}

#[test]
fn metadata_cannot_change_while_submitted_or_scanning_out() {
    let id = BufferId(1);
    let mut engine = engine();
    ready(&mut engine, id, info());
    let submission = present(&mut engine, id);

    // gap: the API has no call that changes metadata, so "immutable" holds
    // only because re-registering an id is a duplicate; owner decision.
    let bigger = BufferInfo {
        size: Size::new(1280, 960),
        ..info()
    };
    let check = |engine: &mut Engine<FakeBackend>, state| {
        assert_eq!(engine.buffer_state(id), Some(state));
        assert_eq!(
            engine.register_buffer(id, bigger),
            Err(Error::Present(PresentError::DuplicateBuffer(id)))
        );
        assert_eq!(
            engine.begin_write(id),
            Err(Error::Present(PresentError::BufferInUse(id)))
        );
        validate(engine, id, FULL).unwrap();
        assert_eq!(
            validate(engine, id, Rect::new(0, 0, 1280, 960)),
            Err(Error::Plan(PlanError::InvalidSource { layer: 0 }))
        );
    };
    check(&mut engine, BufferState::Submitted);
    engine.backend_mut().vsync();
    assert_eq!(
        drain(&mut engine),
        vec![DisplayEvent::Presented {
            output: OUT,
            submission
        }]
    );
    check(&mut engine, BufferState::Scanning);
}

#[test]
fn unregistering_an_in_flight_buffer_is_rejected_not_deferred() {
    let (a, b) = (BufferId(1), BufferId(2));
    let mut engine = engine();
    ready(&mut engine, a, info());
    ready(&mut engine, b, info());
    present(&mut engine, a);

    // Submitted: rejected, not deferred (still registered, still submitted).
    assert_eq!(
        engine.unregister_buffer(a),
        Err(Error::Present(PresentError::BufferInUse(a)))
    );
    assert_eq!(engine.buffer_state(a), Some(BufferState::Submitted));

    // Scanning out.
    engine.backend_mut().vsync();
    drain(&mut engine);
    assert_eq!(
        engine.unregister_buffer(a),
        Err(Error::Present(PresentError::BufferInUse(a)))
    );
    assert_eq!(engine.buffer_state(a), Some(BufferState::Scanning));

    // Replacing it on screen releases it; then unregistering succeeds.
    present(&mut engine, b);
    engine.backend_mut().vsync();
    assert!(drain(&mut engine).contains(&DisplayEvent::Released { buffer: a }));
    engine.unregister_buffer(a).unwrap();
    assert_eq!(engine.buffer_state(a), None);
    assert_eq!(
        engine.unregister_buffer(a),
        Err(Error::Present(PresentError::UnknownBuffer(a)))
    );

    // The id can be reused with new metadata once it is gone.
    let small = BufferInfo {
        size: Size::new(320, 240),
        ..info()
    };
    ready(&mut engine, a, small);
    assert_eq!(
        validate(&mut engine, a, FULL),
        Err(Error::Plan(PlanError::InvalidSource { layer: 0 }))
    );
}

#[test]
fn unknown_and_unregistered_ids_are_rejected_at_validate() {
    let id = BufferId(3);
    let unknown = |layer| Err(Error::Plan(PlanError::UnknownBuffer { layer, buffer: id }));
    let mut engine = engine();
    assert_eq!(validate(&mut engine, id, FULL), unknown(0));
    assert_eq!(engine.buffer_state(id), None);

    ready(&mut engine, id, info());
    validate(&mut engine, id, FULL).unwrap();
    engine.unregister_buffer(id).unwrap();
    assert_eq!(validate(&mut engine, id, FULL), unknown(0));

    // An unknown id in a second layer is reported at that layer's index.
    let known = BufferId(4);
    ready(&mut engine, known, info());
    let layers = [
        Layer::new(known, FULL, FULL, 0),
        Layer::new(id, FULL, FULL, 1),
    ];
    let result = engine
        .validate(&Frame {
            output: OUT,
            layers: &layers,
        })
        .map(|_| ());
    assert_eq!(result, unknown(1));
}

#[test]
fn source_rect_must_fit_the_registered_size_and_format_is_the_registered_one() {
    let id = BufferId(5);
    let mut engine = engine();
    ready(&mut engine, id, info());
    validate(&mut engine, id, FULL).unwrap();
    for source in [
        Rect::new(0, 0, 641, 480),
        Rect::new(0, 0, 640, 481),
        Rect::new(1, 0, 640, 480),
        Rect::new(0, 0, 0, 0),
    ] {
        assert_eq!(
            validate(&mut engine, id, source),
            Err(Error::Plan(PlanError::InvalidSource { layer: 0 })),
            "{source:?}"
        );
    }

    // gap: a Layer carries no format, so a mismatch with the registered one
    // cannot be expressed; the registered format decides, and a buffer
    // registered with a format no plane accepts fails as NoPlane, not as a
    // metadata error; owner decision.
    let argb = BufferId(6);
    let argb_info = BufferInfo {
        format: PixelFormat::ARGB8888,
        ..info()
    };
    ready(&mut engine, argb, argb_info);
    assert!(matches!(
        validate(&mut engine, argb, FULL),
        Err(Error::Plan(PlanError::NoPlane { layer: 0, .. }))
    ));
    // Same size and format with another modifier is not accepted either.
    let tiled = BufferId(8);
    let tiled_info = BufferInfo {
        modifier: Modifier(1),
        ..info()
    };
    ready(&mut engine, tiled, tiled_info);
    assert!(matches!(
        validate(&mut engine, tiled, FULL),
        Err(Error::Plan(PlanError::NoPlane { layer: 0, .. }))
    ));
}

#[test]
fn buffer_ids_are_opaque_values_without_address_meaning() {
    let ids = [
        BufferId(0),
        BufferId(1),
        BufferId(0x8000_0000),
        BufferId(0xdead_beef),
        BufferId(u32::MAX),
    ];
    for id in ids {
        let mut engine = engine();
        ready(&mut engine, id, info());
        assert_eq!(engine.buffer_state(id), Some(BufferState::Ready));
        validate(&mut engine, id, FULL).unwrap();
        let submission = present(&mut engine, id);
        engine.backend_mut().vsync();
        assert_eq!(
            drain(&mut engine),
            vec![DisplayEvent::Presented {
                output: OUT,
                submission
            }]
        );
        assert_eq!(engine.buffer_state(id), Some(BufferState::Scanning));
    }
    // Sparse ids coexist; neighbours of registered ids stay unknown.
    let mut engine = engine();
    for id in ids {
        ready(&mut engine, id, info());
    }
    for unknown in [BufferId(2), BufferId(u32::MAX - 1), BufferId(0x8000_0001)] {
        assert_eq!(engine.buffer_state(unknown), None);
    }
}
