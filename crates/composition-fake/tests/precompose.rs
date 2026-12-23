//! Blending layers into the one beneath them when the planes do not suffice.

use composition_core::{
    BlendError, BlendMode, BufferId, BufferInfo, BufferState, Capabilities, ComposeBlocker,
    DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, LayerMask, Modifier, OutputCaps,
    OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, PresentError, ReadyToken,
    Rect, SearchLimits, Size, Trace, TraceEvent, Transform, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const OUT2: OutputId = OutputId(1);
const FULL: Rect = Rect::new(0, 0, 640, 480);

const APP_A: BufferId = BufferId(1);
const APP_B: BufferId = BufferId(2);
const SAFETY: BufferId = BufferId(3);
const SAFETY_B: BufferId = BufferId(4);
const CURSOR: BufferId = BufferId(5);
/// Like `APP_A`, but not registered as engine-writable.
const PRIVATE: BufferId = BufferId(6);

/// `outputs` outputs with `planes` planes each, all taking XRGB and ARGB.
fn caps(outputs: u32, planes: u32) -> Capabilities {
    let mut caps = Capabilities::default();
    for output in 0..outputs {
        caps.outputs
            .push(OutputCaps {
                id: OutputId(output),
                size: Size::new(640, 480),
                refresh_mhz: 60_000,
            })
            .unwrap();
        for index in 0..planes {
            let mut plane = PlaneCaps {
                id: PlaneId(output * 10 + index),
                kind: if index == 0 {
                    PlaneKind::Primary
                } else {
                    PlaneKind::Overlay
                },
                outputs: 1 << output,
                zpos: Zpos::Fixed(index as i32),
                blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
                ..PlaneCaps::default()
            };
            for format in [PixelFormat::XRGB8888, PixelFormat::ARGB8888] {
                plane.formats.push(FormatModifier::linear(format)).unwrap();
            }
            caps.planes.push(plane).unwrap();
        }
    }
    caps
}

fn engine(caps: Capabilities) -> Engine<FakeBackend> {
    let mut backend = FakeBackend::new(caps);
    backend.set_blends(true);
    let mut engine = Engine::new(backend);
    let info = |format| BufferInfo {
        size: Size::new(640, 480),
        format,
        modifier: Modifier::LINEAR,
    };
    for buffer in [APP_A, APP_B] {
        engine
            .register_engine_writable(buffer, info(PixelFormat::XRGB8888))
            .unwrap();
    }
    engine
        .register_buffer(PRIVATE, info(PixelFormat::XRGB8888))
        .unwrap();
    for buffer in [SAFETY, SAFETY_B, CURSOR] {
        engine
            .register_buffer(buffer, info(PixelFormat::ARGB8888))
            .unwrap();
    }
    for buffer in [APP_A, APP_B, PRIVATE, SAFETY, SAFETY_B, CURSOR] {
        engine.finish_write(buffer).unwrap();
    }
    engine
}

fn app(buffer: BufferId) -> Layer {
    Layer::new(buffer, FULL, FULL, 0)
}

fn overlay(buffer: BufferId, x: i32, z_order: i32) -> Layer {
    let mut layer = Layer::new(
        buffer,
        Rect::new(0, 0, 64, 32),
        Rect::new(x, 100, 64, 32),
        z_order,
    );
    layer.blend = BlendMode::Premultiplied;
    layer
}

fn frame<'a>(output: OutputId, layers: &'a [Layer]) -> Frame<'a> {
    Frame { output, layers }
}

fn redraw(engine: &mut Engine<impl composition_core::DisplayBackend>, buffer: BufferId) {
    engine.begin_write(buffer).unwrap();
    engine.finish_write(buffer).unwrap();
}

fn drain(engine: &mut Engine<FakeBackend>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

fn released(buffer: BufferId) -> DisplayEvent {
    DisplayEvent::Released { buffer }
}

fn blend_targets(engine: &Engine<FakeBackend>) -> Vec<(BufferId, BufferId)> {
    engine
        .backend()
        .blend_log()
        .iter()
        .map(|(target, op)| (*target, op.source))
        .collect()
}

#[test]
fn an_overlay_without_a_plane_is_blended_and_released_at_once() {
    let mut engine = engine(caps(1, 1));
    let layers = [overlay(SAFETY, 10, 1), app(APP_A)];
    let frame = frame(OUT, &layers);

    let plan = engine.validate_with(&frame, LayerMask::ALL).unwrap();
    let composition = plan.composition().unwrap();
    assert_eq!(composition.target(), 1);
    assert_eq!(composition.layers(), LayerMask::NONE.with(0));
    // The hardware composes nothing here, and the plan says so.
    assert_eq!(plan.assignments().len(), 1);
    assert_eq!(plan.assignments()[0].layer, 1);
    assert!(engine.backend().blend_log().is_empty(), "planning blended");

    let submission = engine.commit(&frame, &plan).unwrap();
    let (target, op) = engine.backend().blend_log()[0];
    assert_eq!(target, APP_A);
    assert_eq!(op.source, SAFETY);
    assert_eq!(op.source_rect, Rect::new(0, 0, 64, 32));
    assert_eq!(op.target_rect, Rect::new(10, 100, 64, 32));
    assert_eq!(op.blend, BlendMode::Premultiplied);

    assert_eq!(drain(&mut engine), [released(SAFETY)]);
    assert_eq!(engine.buffer_state(SAFETY), Some(BufferState::Ready));
    assert_eq!(engine.buffer_state(APP_A), Some(BufferState::Submitted));
    engine.backend_mut().vsync();
    assert_eq!(
        drain(&mut engine),
        [DisplayEvent::Presented {
            output: OUT,
            submission
        }]
    );
}

#[test]
fn planes_are_preferred_and_the_mask_is_needed() {
    let layers = [app(APP_A), overlay(SAFETY, 0, 1)];
    let frame = frame(OUT, &layers);

    let mut two = engine(caps(1, 2));
    let plan = two.validate_with(&frame, LayerMask::ALL).unwrap();
    assert_eq!(plan.composition(), None);
    assert_eq!(plan.assignments().len(), 2);

    let mut one = engine(caps(1, 1));
    assert!(matches!(
        one.present(&frame),
        Err(Error::Plan(PlanError::NoPlane { .. }))
    ));
    assert_eq!(
        one.present_with(&frame, LayerMask::NONE.with(0)),
        Err(Error::Plan(PlanError::NoComposition {
            layer: 1,
            blocker: ComposeBlocker::NotAllowed
        }))
    );
    one.backend_mut().set_blends(false);
    assert_eq!(
        one.present_with(&frame, LayerMask::ALL),
        Err(Error::Plan(PlanError::NoComposition {
            layer: 1,
            blocker: ComposeBlocker::Backend
        }))
    );
    assert!(one.backend().blend_log().is_empty());
}

#[test]
fn as_few_layers_as_possible_are_blended() {
    let layers = [app(APP_A), overlay(SAFETY, 0, 1), overlay(SAFETY_B, 100, 2)];
    let frame = frame(OUT, &layers);

    let mut two = engine(caps(1, 2));
    let plan = two.validate_with(&frame, LayerMask::ALL).unwrap();
    assert_eq!(
        plan.composition().unwrap().layers(),
        LayerMask::NONE.with(1)
    );
    assert_eq!(plan.assignments().len(), 2);
    two.commit(&frame, &plan).unwrap();
    // The layer on a plane is on screen, not released.
    assert_eq!(drain(&mut two), [released(SAFETY)]);
    assert_eq!(two.buffer_state(SAFETY_B), Some(BufferState::Submitted));

    let mut one = engine(caps(1, 1));
    one.present_with(&frame, LayerMask::ALL).unwrap();
    assert_eq!(blend_targets(&one), [(APP_A, SAFETY), (APP_A, SAFETY_B)]);
    assert_eq!(drain(&mut one), [released(SAFETY), released(SAFETY_B)]);
}

#[test]
fn a_target_must_qualify() {
    let blocker = |layers: &[Layer]| {
        let mut engine = engine(caps(1, 1));
        match engine.present_with(&frame(OUT, layers), LayerMask::ALL) {
            Err(Error::Plan(PlanError::NoComposition { layer, blocker })) => (layer, blocker),
            other => panic!("{other:?}"),
        }
    };
    let safety = overlay(SAFETY, 0, 1);
    assert_eq!(
        blocker(&[app(PRIVATE), safety]),
        (0, ComposeBlocker::TargetNotWritable)
    );
    let mut translucent = app(APP_A);
    translucent.alpha = 0x8000;
    translucent.blend = BlendMode::Premultiplied;
    assert_eq!(
        blocker(&[translucent, safety]),
        (0, ComposeBlocker::TargetNotOpaque)
    );
    let mut scaled = safety;
    scaled.destination.width = 128;
    assert_eq!(blocker(&[app(APP_A), scaled]), (1, ComposeBlocker::Scaled));
    let mut turned = safety;
    turned.transform = Transform::Rotate180;
    assert_eq!(
        blocker(&[app(APP_A), turned]),
        (1, ComposeBlocker::Transformed)
    );
    let small = Layer::new(APP_A, Rect::new(0, 0, 64, 64), Rect::new(0, 0, 64, 64), 0);
    assert_eq!(
        blocker(&[small, safety]),
        (1, ComposeBlocker::OutsideTarget)
    );
    let mut again = overlay(APP_A, 0, 2);
    again.blend = BlendMode::Opaque;
    assert_eq!(
        blocker(&[app(APP_A), again]),
        (0, ComposeBlocker::TargetShared)
    );
}

#[test]
fn a_blended_layer_is_clipped_like_any_other() {
    let mut engine = engine(caps(1, 1));
    let layers = [app(APP_A), overlay(SAFETY, -16, 1)];
    engine
        .present_with(&frame(OUT, &layers), LayerMask::ALL)
        .unwrap();
    let (_, op) = engine.backend().blend_log()[0];
    assert_eq!(op.source_rect, Rect::new(16, 0, 48, 32));
    assert_eq!(op.target_rect, Rect::new(0, 100, 48, 32));
}

#[test]
fn a_commit_that_failed_after_the_blend_can_be_repeated_without_blending_twice() {
    let mut engine = engine(caps(1, 1));
    let layers = [app(APP_A), overlay(SAFETY, 0, 1)];
    let frame = frame(OUT, &layers);
    engine.backend_mut().fail_next_commits(1);
    assert!(matches!(
        engine.present_with(&frame, LayerMask::ALL),
        Err(Error::Backend(_))
    ));
    assert_eq!(drain(&mut engine), [], "released for a refused frame");

    engine.present_with(&frame, LayerMask::ALL).unwrap();
    assert_eq!(engine.backend().blend_log().len(), 1);
    assert_eq!(drain(&mut engine), [released(SAFETY)]);
}

#[test]
fn a_blended_buffer_has_no_other_use_until_redrawn() {
    let mut engine = engine(caps(1, 2));
    let two = [app(APP_A), overlay(SAFETY, 0, 1), overlay(CURSOR, 100, 2)];
    engine
        .present_with(&frame(OUT, &two), LayerMask::ALL)
        .unwrap();
    engine.backend_mut().vsync();
    drain(&mut engine);

    // Without the overlay, on a plane of its own, or somewhere else.
    let alone = [app(APP_A)];
    let on_plane = [app(APP_A), overlay(SAFETY, 0, 1)];
    let moved = [app(APP_A), overlay(SAFETY, 5, 1), overlay(CURSOR, 100, 2)];
    for layers in [&alone[..], &on_plane, &moved] {
        assert_eq!(
            engine.present_with(&frame(OUT, layers), LayerMask::ALL),
            Err(Error::Present(PresentError::AlreadyBlended(APP_A)))
        );
    }

    // The same frame is still true to its pixels.
    engine
        .present_with(&frame(OUT, &two), LayerMask::ALL)
        .unwrap();
    engine.backend_mut().vsync();
    drain(&mut engine);
    assert_eq!(engine.backend().blend_log().len(), 1);

    // Another application buffer, then the first one redrawn.
    engine
        .present_with(&frame(OUT, &[app(APP_B)]), LayerMask::ALL)
        .unwrap();
    engine.backend_mut().vsync();
    drain(&mut engine);
    redraw(&mut engine, APP_A);
    engine
        .present_with(&frame(OUT, &alone), LayerMask::ALL)
        .unwrap();
}

#[test]
fn a_redrawn_overlay_is_not_taken_for_the_blended_one() {
    let mut engine = engine(caps(1, 1));
    let layers = [app(APP_A), overlay(SAFETY, 0, 1)];
    let frame = frame(OUT, &layers);
    engine.present_with(&frame, LayerMask::ALL).unwrap();
    engine.backend_mut().vsync();
    drain(&mut engine);

    redraw(&mut engine, SAFETY);
    assert_eq!(
        engine.present_with(&frame, LayerMask::ALL),
        Err(Error::Present(PresentError::AlreadyBlended(APP_A)))
    );
}

#[test]
fn the_target_must_be_idle_and_every_buffer_complete() {
    let mut engine = engine(caps(1, 1));
    engine.present(&frame(OUT, &[app(APP_A)])).unwrap();
    engine.backend_mut().vsync();
    drain(&mut engine);
    let layers = [app(APP_A), overlay(SAFETY, 0, 1)];
    assert_eq!(
        engine.present_with(&frame(OUT, &layers), LayerMask::ALL),
        Err(Error::Present(PresentError::BufferInUse(APP_A)))
    );

    // A backend that waits for fences does not help the CPU read early.
    engine.backend_mut().set_waits_for_readiness(true);
    let layers = [app(APP_B), overlay(SAFETY, 0, 1)];
    for buffer in [SAFETY, APP_B] {
        engine.begin_write(buffer).unwrap();
        assert_eq!(
            engine.present_with(&frame(OUT, &layers), LayerMask::ALL),
            Err(Error::Present(PresentError::BufferNotReady(buffer)))
        );
        let token = ReadyToken(u64::from(buffer.0));
        engine.finish_write_pending(buffer, token).unwrap();
        assert_eq!(
            engine.present_with(&frame(OUT, &layers), LayerMask::ALL),
            Err(Error::Present(PresentError::BufferNotReady(buffer)))
        );
        assert_eq!(engine.readiness_signalled(token), 1);
    }
    assert!(engine.backend().blend_log().is_empty());
    engine
        .present_with(&frame(OUT, &layers), LayerMask::ALL)
        .unwrap();
}

#[test]
fn a_blend_that_fails_part_way_spoils_the_target() {
    let mut engine = engine(caps(1, 1));
    let layers = [app(APP_A), overlay(SAFETY, 0, 1), overlay(SAFETY_B, 100, 2)];
    let frame = frame(OUT, &layers);
    engine.backend_mut().fail_blend_after(1);
    assert_eq!(
        engine.present_with(&frame, LayerMask::ALL),
        Err(Error::Blend(BlendError::Platform(-5)))
    );
    assert_eq!(engine.backend().commit_count(), 0);
    assert_eq!(drain(&mut engine), []);
    assert_eq!(
        engine.present_with(&frame, LayerMask::ALL),
        Err(Error::Present(PresentError::AlreadyBlended(APP_A)))
    );
    redraw(&mut engine, APP_A);
    engine.present_with(&frame, LayerMask::ALL).unwrap();
}

#[test]
fn a_refused_frame_is_not_blended() {
    let mut engine = engine(caps(1, 1));
    engine.present(&frame(OUT, &[app(APP_B)])).unwrap();
    let layers = [app(APP_A), overlay(SAFETY, 0, 1)];
    assert_eq!(
        engine.present_with(&frame(OUT, &layers), LayerMask::ALL),
        Err(Error::Present(PresentError::Busy(OUT)))
    );
    assert!(engine.backend().blend_log().is_empty());
}

#[test]
fn a_source_shown_on_another_output_is_released_once() {
    let mut engine = engine(caps(2, 1));
    let shown = [overlay(SAFETY, 0, 0)];
    engine.present(&frame(OUT2, &shown)).unwrap();
    engine.backend_mut().vsync();
    drain(&mut engine);

    let layers = [app(APP_A), overlay(SAFETY, 0, 1)];
    engine
        .present_with(&frame(OUT, &layers), LayerMask::ALL)
        .unwrap();
    assert_eq!(drain(&mut engine), []);
    assert_eq!(engine.buffer_state(SAFETY), Some(BufferState::Scanning));
    // The target of one output has no use on the other either.
    assert_eq!(
        engine.present(&frame(OUT2, &[app(APP_A)])),
        Err(Error::Present(PresentError::AlreadyBlended(APP_A)))
    );
    engine.present(&frame(OUT2, &[app(APP_B)])).unwrap();
    engine.backend_mut().vsync();
    let events = drain(&mut engine);
    assert_eq!(events.iter().filter(|e| **e == released(SAFETY)).count(), 1);
}

#[test]
fn backend_checks_are_limited_over_all_candidates() {
    let mut engine = engine(caps(1, 2));
    engine.set_search_limits(SearchLimits {
        backend_checks: 2,
        ..SearchLimits::default()
    });
    engine.backend_mut().set_check_hook(|_, _| false);
    let layers = [app(APP_A), overlay(SAFETY, 0, 1), overlay(SAFETY_B, 100, 2)];
    let result = engine.present_with(&frame(OUT, &layers), LayerMask::ALL);
    assert_eq!(result, Err(Error::Plan(PlanError::LimitExceeded)));
    assert_eq!(engine.backend().check_count(), 2);
}

#[derive(Default)]
struct Names(Vec<String>);

impl Trace for Names {
    fn record(&mut self, _at: u64, event: TraceEvent<'_>) {
        self.0.push(match event {
            TraceEvent::Validate { result, .. } => format!("validate {}", result.is_ok()),
            TraceEvent::Blend {
                source,
                target,
                result,
                ..
            } => format!("blend {} {} {result:?}", source.0, target.0),
            TraceEvent::Commit { result, .. } => format!("commit {}", result.is_ok()),
            TraceEvent::Released { buffer, submission } => {
                format!("released {} {:?}", buffer.0, submission.map(|s| s.0))
            }
            _ => return,
        });
    }
}

#[test]
fn blends_are_traced_once_as_part_of_the_commit() {
    let mut backend = FakeBackend::new(caps(1, 1));
    backend.set_blends(true);
    let mut names = Names::default();
    let mut engine = Engine::new(backend).with_trace(&mut names);
    let info = |format| BufferInfo {
        size: Size::new(640, 480),
        format,
        modifier: Modifier::LINEAR,
    };
    engine
        .register_engine_writable(APP_A, info(PixelFormat::XRGB8888))
        .unwrap();
    engine
        .register_buffer(SAFETY, info(PixelFormat::ARGB8888))
        .unwrap();
    engine.finish_write(APP_A).unwrap();
    engine.finish_write(SAFETY).unwrap();
    let layers = [app(APP_A), overlay(SAFETY, 0, 1)];
    engine
        .present_with(&frame(OUT, &layers), LayerMask::ALL)
        .unwrap();
    drop(engine);
    // One validation for the call, not one per candidate. The commit's own
    // entry comes last, as always.
    assert_eq!(
        names.0,
        [
            "validate true",
            "blend 3 1 Ok(2048)",
            "released 3 Some(1)",
            "commit true"
        ]
    );
}
