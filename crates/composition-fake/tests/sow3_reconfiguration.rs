//! SoW §3.3 "reconfiguration": what the engine does when the backend's
//! configuration changes at runtime (an output removed or added, a plane
//! taken away, a mode change), on the fake backend.
//!
//! Host results only; nothing here is evidence of hardware behaviour.
//!
//! The API has two reconfiguration paths: the backend event
//! `BackendEvent::CapabilitiesChanged` (the fake queues it from
//! `set_capabilities`) and `Engine::probe()`. Both replace the whole
//! capability set and invalidate earlier plans.
//!
//! gap: no reconfiguration event; owner decision. `CapabilitiesChanged`
//! carries no detail (which output, plane or mode changed).
//!
//! When an output disappears, the engine drops the submission pending on it
//! (`Dropped`) and returns that output's buffers (`Released`) before it
//! reports `CapabilitiesChanged`; a latch the backend still delivers for the
//! old flip is ignored.

use composition_core::{
    BackendEvent, BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine,
    Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlanError,
    PlaneCaps, PlaneId, PlaneKind, Rect, Size, Zpos,
};
use composition_fake::FakeBackend;

const OUT0: OutputId = OutputId(0);
const OUT1: OutputId = OutputId(1);
const SIZE: Size = Size::new(1280, 720);
const FULL: Rect = Rect::new(0, 0, 1280, 720);
const B0: BufferId = BufferId(1);
const B1: BufferId = BufferId(2);
const B2: BufferId = BufferId(3);

fn plane(id: u32, kind: PlaneKind, outputs: u32, zpos: i32) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs,
        zpos: Zpos::Fixed(zpos),
        blend_modes: BlendMode::Opaque.mask(),
        ..PlaneCaps::default()
    };
    caps.formats
        .push(FormatModifier::linear(PixelFormat::ARGB8888))
        .unwrap();
    caps
}

/// `outputs` ids 0.. of `size`, each with its own primary plane (id 10+i,
/// mask bit i) and, if `overlays`, an overlay (id 20+i).
fn caps(outputs: u32, size: Size, overlays: bool) -> Capabilities {
    let mut caps = Capabilities::default();
    for i in 0..outputs {
        caps.outputs
            .push(OutputCaps {
                id: OutputId(i),
                size,
                refresh_mhz: 60_000,
            })
            .unwrap();
        caps.planes
            .push(plane(10 + i, PlaneKind::Primary, 1 << i, 0))
            .unwrap();
        if overlays {
            caps.planes
                .push(plane(20 + i, PlaneKind::Overlay, 1 << i, 1))
                .unwrap();
        }
    }
    caps
}

fn engine(initial: Capabilities) -> Engine<FakeBackend> {
    let mut e = Engine::new(FakeBackend::new(initial));
    for b in [B0, B1, B2] {
        e.register_buffer(
            b,
            BufferInfo {
                size: SIZE,
                format: PixelFormat::ARGB8888,
                modifier: Modifier::LINEAR,
            },
        )
        .unwrap();
        e.finish_write(b).unwrap();
    }
    e
}

fn layer(buffer: BufferId, z: i32) -> Layer {
    Layer::new(buffer, FULL, FULL, z)
}

fn drain(e: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = e.poll_event().unwrap() {
        events.push(event);
    }
    events
}

#[test]
fn removed_output_rejects_frames_and_keeps_the_other_output_usable() {
    let mut e = engine(caps(2, SIZE, false));
    let l0 = [layer(B0, 0)];
    let l1 = [layer(B1, 0)];
    let f0 = Frame {
        output: OUT0,
        layers: &l0,
    };
    let f1 = Frame {
        output: OUT1,
        layers: &l1,
    };
    let plan0 = e.validate(&f0).unwrap();
    e.validate(&f1).unwrap();

    // The backend now describes only output 0.
    e.backend_mut().set_capabilities(caps(1, SIZE, false));
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);

    // capabilities() reflects the new set.
    assert_eq!(e.capabilities().outputs.len(), 1);
    assert_eq!(e.capabilities().outputs[0].id, OUT0);
    assert_eq!(e.capabilities().planes.len(), 1);

    // Frames for the removed output are refused with a clear error, by
    // validate and by present, and nothing reaches the backend.
    assert_eq!(
        e.validate(&f1),
        Err(Error::Plan(PlanError::UnknownOutput(OUT1)))
    );
    assert_eq!(
        e.present(&f1),
        Err(Error::Plan(PlanError::UnknownOutput(OUT1)))
    );
    assert_eq!(e.backend().commit_count(), 0);

    // A plan made before the change is stale, even for the output that
    // remains.
    assert_eq!(e.commit(&f0, &plan0), Err(Error::StalePlan));
    assert_eq!(e.buffer_state(B0), Some(BufferState::Ready));

    // Validation against the new set works, and buffers registered before
    // the change are still registered and usable.
    let plan = e.validate(&f0).unwrap();
    let submission = e.commit(&f0, &plan).unwrap();
    assert_eq!(e.buffer_state(B0), Some(BufferState::Submitted));
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [DisplayEvent::Presented {
            output: OUT0,
            submission
        }]
    );
    // The buffer of the removed output stays registered and can be put on
    // the remaining one.
    assert_eq!(e.buffer_state(B1), Some(BufferState::Ready));
    e.present(&Frame {
        output: OUT0,
        layers: &l1,
    })
    .unwrap();
}

#[test]
fn submission_pending_on_a_removed_output_is_dropped_by_the_engine() {
    let mut e = engine(caps(2, SIZE, false));
    let l1 = [layer(B1, 0)];
    let f1 = Frame {
        output: OUT1,
        layers: &l1,
    };
    let submission = e.present(&f1).unwrap();
    assert_eq!(e.buffer_state(B1), Some(BufferState::Submitted));

    e.backend_mut().set_capabilities(caps(1, SIZE, false));
    // The pending submission is dropped and its buffer returned before the
    // change is reported.
    assert_eq!(
        drain(&mut e),
        [
            DisplayEvent::Dropped {
                output: OUT1,
                submission
            },
            DisplayEvent::Released { buffer: B1 },
            DisplayEvent::CapabilitiesChanged
        ]
    );
    assert_eq!(e.buffer_state(B1), Some(BufferState::Ready));

    // A latch the backend still delivers for the old flip is ignored.
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e), []);
    assert_eq!(e.buffer_state(B1), Some(BufferState::Ready));
}

#[test]
fn removal_by_device_loss_drops_pending_and_restore_with_fewer_outputs_works() {
    let mut e = engine(caps(2, SIZE, false));
    let l0 = [layer(B0, 0)];
    let l1 = [layer(B1, 0)];
    let s0 = e
        .present(&Frame {
            output: OUT0,
            layers: &l0,
        })
        .unwrap();
    let s1 = e
        .present(&Frame {
            output: OUT1,
            layers: &l1,
        })
        .unwrap();

    e.backend_mut().lose_device();
    let events = drain(&mut e);
    // Every pending submission reaches a terminal state, every buffer is
    // released, then the loss is reported.
    for (output, submission) in [(OUT0, s0), (OUT1, s1)] {
        assert!(events.contains(&DisplayEvent::Dropped { output, submission }));
    }
    for b in [B0, B1] {
        assert!(events.contains(&DisplayEvent::Released { buffer: b }));
        assert_eq!(e.buffer_state(b), Some(BufferState::Ready));
    }
    assert_eq!(events.last(), Some(&DisplayEvent::DeviceLost));

    // Back with one output only.
    e.backend_mut().restore(caps(1, SIZE, false));
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(e.capabilities().outputs.len(), 1);
    assert_eq!(
        e.present(&Frame {
            output: OUT1,
            layers: &l1
        }),
        Err(Error::Plan(PlanError::UnknownOutput(OUT1)))
    );
    // Buffers registered before the loss are usable.
    e.present(&Frame {
        output: OUT0,
        layers: &l1,
    })
    .unwrap();
}

#[test]
fn added_output_becomes_usable_and_old_plans_are_stale() {
    let mut e = engine(caps(1, SIZE, false));
    let l1 = [layer(B1, 0)];
    let f1 = Frame {
        output: OUT1,
        layers: &l1,
    };
    assert_eq!(
        e.validate(&f1),
        Err(Error::Plan(PlanError::UnknownOutput(OUT1)))
    );
    let l0 = [layer(B0, 0)];
    let f0 = Frame {
        output: OUT0,
        layers: &l0,
    };
    let old = e.validate(&f0).unwrap();

    e.backend_mut().set_capabilities(caps(2, SIZE, false));
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(e.capabilities().outputs.len(), 2);
    assert_eq!(e.commit(&f0, &old), Err(Error::StalePlan));

    let submission = e.present(&f1).unwrap();
    e.backend_mut().vsync();
    assert_eq!(
        drain(&mut e),
        [DisplayEvent::Presented {
            output: OUT1,
            submission
        }]
    );
}

#[test]
fn plane_taken_away_is_seen_by_validation() {
    let mut e = engine(caps(1, SIZE, true));
    let layers = [layer(B0, 0), layer(B1, 1)];
    let frame = Frame {
        output: OUT0,
        layers: &layers,
    };
    assert_eq!(e.validate(&frame).unwrap().assignments().len(), 2);
    assert_eq!(e.capabilities().planes.len(), 2);

    e.backend_mut().set_capabilities(caps(1, SIZE, false));
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(e.capabilities().planes.len(), 1);
    // Two layers no longer fit; the error says so.
    assert!(matches!(
        e.validate(&frame),
        Err(Error::Plan(PlanError::NoPlane { .. }))
    ));
    // One layer still does.
    let one = [layer(B0, 0)];
    let plan = e
        .validate(&Frame {
            output: OUT0,
            layers: &one,
        })
        .unwrap();
    assert_eq!(plan.assignments().len(), 1);
}

#[test]
fn mode_change_is_reflected_in_capabilities_and_validation() {
    let mut e = engine(caps(1, SIZE, false));
    let l = [layer(B0, 0)];
    let frame = Frame {
        output: OUT0,
        layers: &l,
    };
    e.validate(&frame).unwrap();

    // The output switches to a larger mode: the layer's destination now
    // covers only part of it, which is still valid.
    let big = Size::new(1920, 1080);
    e.backend_mut().set_capabilities(caps(1, big, false));
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(e.capabilities().outputs[0].size, big);
    e.validate(&frame).unwrap();

    // And to a smaller one: the new size is the one validation judges
    // against, and the output is still known.
    let small = Size::new(640, 360);
    e.backend_mut().set_capabilities(caps(1, small, false));
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(e.capabilities().outputs[0].size, small);
    let result = e.validate(&frame);
    assert!(!matches!(
        result,
        Err(Error::Plan(PlanError::UnknownOutput(_)))
    ));
    let part = Rect::new(0, 0, 640, 360);
    let fitting = [Layer::new(B0, part, part, 0)];
    e.validate(&Frame {
        output: OUT0,
        layers: &fitting,
    })
    .unwrap();
}

#[test]
fn probe_picks_up_a_change_before_its_event_and_the_event_still_arrives() {
    let mut e = engine(caps(2, SIZE, false));
    let l0 = [layer(B0, 0)];
    let f0 = Frame {
        output: OUT0,
        layers: &l0,
    };
    let old = e.validate(&f0).unwrap();

    e.backend_mut().set_capabilities(caps(1, SIZE, false));
    // The engine has not polled yet: it still shows the old set.
    assert_eq!(e.capabilities().outputs.len(), 2);
    e.probe();
    assert_eq!(e.capabilities().outputs.len(), 1);
    assert_eq!(e.commit(&f0, &old), Err(Error::StalePlan));
    // probe() reports no display event of its own; the backend's event is
    // still delivered once.
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    assert!(e.poll_event().unwrap().is_none());
    e.present(&f0).unwrap();
}

#[test]
fn capabilities_changed_without_a_change_still_stales_plans() {
    let mut e = engine(caps(1, SIZE, false));
    let l0 = [layer(B0, 0)];
    let f0 = Frame {
        output: OUT0,
        layers: &l0,
    };
    let old = e.validate(&f0).unwrap();
    e.backend_mut()
        .inject_event(BackendEvent::CapabilitiesChanged);
    assert_eq!(drain(&mut e), [DisplayEvent::CapabilitiesChanged]);
    assert_eq!(e.commit(&f0, &old), Err(Error::StalePlan));
    let plan = e.validate(&f0).unwrap();
    e.commit(&f0, &plan).unwrap();
}
