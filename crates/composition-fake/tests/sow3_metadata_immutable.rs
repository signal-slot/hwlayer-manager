//! SoW §3.3: "immutable buffer metadata" and a Plan bound to the validated
//! configuration. Host test on the fake backend; not a hardware result.
//!
//! (a) registering a live `BufferId` again with other metadata is refused.
//! (b) a Plan made against the old metadata must not commit against new
//! metadata. The engine does not do this today (the plan fingerprint and
//! generation ignore `BufferInfo`), so the desired behaviour is asserted in
//! an `#[ignore]`d test and the current behaviour is pinned separately.
//! This is an owner decision (docs/sow-3-3-audit.md rows 2c, 8e).

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, PresentError, Rect,
    Size, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 1280, 720);
const APP: BufferId = BufferId(1);

fn info(format: PixelFormat) -> BufferInfo {
    BufferInfo {
        size: Size::new(1280, 720),
        format,
        modifier: Modifier::LINEAR,
    }
}

fn engine() -> Engine<FakeBackend> {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(1280, 720),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PlaneId(31),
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
    let mut engine = Engine::new(FakeBackend::new(caps));
    engine
        .register_buffer(APP, info(PixelFormat::RGB565))
        .unwrap();
    engine.finish_write(APP).unwrap();
    engine
}

#[test]
fn re_registering_a_live_buffer_with_other_metadata_is_refused() {
    let mut engine = engine();
    let layers = [Layer::new(APP, FULL, FULL, 0)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let plan = engine.validate(&frame).unwrap();

    let other_infos = [
        info(PixelFormat::ARGB8888),
        BufferInfo {
            size: Size::new(640, 360),
            ..info(PixelFormat::RGB565)
        },
        BufferInfo {
            modifier: Modifier(1),
            ..info(PixelFormat::RGB565)
        },
    ];
    for other in other_infos {
        assert_eq!(
            engine.register_buffer(APP, other),
            Err(Error::Present(PresentError::DuplicateBuffer(APP)))
        );
    }
    // The refused attempts changed nothing: the plan still commits.
    engine.commit(&frame, &plan).unwrap();
}

/// Current behaviour, pinned so a change is noticed: unregister and register
/// of the same id with other metadata does not stale the plan.
#[test]
fn current_behaviour_plan_survives_reregistration_with_other_metadata() {
    let mut engine = engine();
    let layers = [Layer::new(APP, FULL, FULL, 0)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let plan = engine.validate(&frame).unwrap();
    engine.unregister_buffer(APP).unwrap();
    engine
        .register_buffer(APP, info(PixelFormat::ARGB8888))
        .unwrap();
    engine.finish_write(APP).unwrap();
    assert!(engine.commit(&frame, &plan).is_ok());
}

#[test]
#[ignore = "gap: Plan fingerprint and generation ignore BufferInfo, so a Plan built for RGB565 commits a re-registered ARGB8888 buffer on a plane that only takes RGB565; owner decision (docs/sow-3-3-audit.md 2c, 8e)"]
fn plan_made_for_old_metadata_does_not_commit_against_new_metadata() {
    let mut engine = engine();
    let layers = [Layer::new(APP, FULL, FULL, 0)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let plan = engine.validate(&frame).unwrap();
    engine.unregister_buffer(APP).unwrap();
    engine
        .register_buffer(APP, info(PixelFormat::ARGB8888))
        .unwrap();
    engine.finish_write(APP).unwrap();
    let commits = engine.backend().commit_count();
    assert!(
        engine.commit(&frame, &plan).is_err(),
        "stale-metadata plan committed"
    );
    assert_eq!(engine.backend().commit_count(), commits);
}
