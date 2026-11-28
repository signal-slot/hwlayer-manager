//! SoW §6 item 1: accept a frame with zero or more ordered layers and their
//! requirements.
//!
//! Host-only scenarios through [`Engine`] and [`FakeBackend`]: empty frames,
//! one to `MAX_LAYERS` layers, one layer too many, layers listed out of
//! z order, equal and extreme `z_order` values, and a layer that names a
//! buffer nobody registered. Planner-level neighbours live in `planner.rs`,
//! `engine.rs` and `malformed_frames.rs`; this file only adds the
//! frame-shape cases.

use composition_core::limits::MAX_LAYERS;
use composition_core::{
    BlendMode, BufferId, BufferInfo, BufferState, Capabilities, DisplayEvent, Engine, Error,
    FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlanError,
    PlaneCaps, PlaneId, PlaneKind, Rect, Size, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 360);
const XRGB: PixelFormat = PixelFormat::XRGB8888;

/// `planes` overlay planes with free z-position, all taking XRGB8888.
fn caps(planes: usize) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(640, 360),
            refresh_mhz: 60_000,
        })
        .unwrap();
    for i in 0..planes {
        let mut plane = PlaneCaps {
            id: PlaneId(i as u32 + 1),
            kind: if i == 0 {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            },
            outputs: 1,
            zpos: Zpos::Range { min: 0, max: 31 },
            blend_modes: BlendMode::Opaque.mask(),
            ..PlaneCaps::default()
        };
        plane.formats.push(FormatModifier::linear(XRGB)).unwrap();
        caps.planes.push(plane).unwrap();
    }
    caps
}

/// Engine with `planes` planes and buffers 1..=`buffers`, all ready.
fn engine(planes: usize, buffers: u32) -> Engine<FakeBackend> {
    let mut engine = Engine::new(FakeBackend::new(caps(planes)));
    for id in 1..=buffers {
        engine
            .register_buffer(
                BufferId(id),
                BufferInfo {
                    size: Size::new(640, 360),
                    format: XRGB,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        engine.finish_write(BufferId(id)).unwrap();
    }
    engine
}

fn layer(buffer: u32, z: i32) -> Layer {
    Layer::new(BufferId(buffer), FULL, FULL, z)
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

/// Buffer ids of a plan's assignments, bottom to top.
fn stack(engine: &mut Engine<FakeBackend>, layers: &[Layer]) -> Vec<u32> {
    let plan = engine.validate(&frame(layers)).unwrap();
    plan.assignments()
        .iter()
        .map(|a| layers[a.layer].buffer.0)
        .collect()
}

#[test]
fn empty_frame_plans_nothing_and_blanks_the_output() {
    let mut engine = engine(2, 1);
    let plan = engine.validate(&frame(&[])).unwrap();
    assert!(plan.assignments().is_empty());
    assert_eq!(plan.output(), OUT);

    // Commit is accepted; after the vertical blank the output shows nothing.
    let sub = engine.present(&frame(&[])).unwrap();
    engine.backend_mut().vsync();
    assert_eq!(
        engine.poll_event().unwrap(),
        Some(DisplayEvent::Presented {
            output: OUT,
            submission: sub
        })
    );
    assert_eq!(engine.backend().scanout(OUT).map(<[_]>::len), Some(0));
}

#[test]
fn empty_frame_after_content_stops_scanning_the_previous_buffer() {
    let mut engine = engine(2, 1);
    let layers = [layer(1, 0)];
    engine.present(&frame(&layers)).unwrap();
    engine.backend_mut().vsync();
    while engine.poll_event().unwrap().is_some() {}
    assert_eq!(
        engine.buffer_state(BufferId(1)),
        Some(BufferState::Scanning)
    );

    engine.present(&frame(&[])).unwrap();
    engine.backend_mut().vsync();
    while engine.poll_event().unwrap().is_some() {}
    assert_eq!(engine.backend().scanout(OUT).map(<[_]>::len), Some(0));
    assert_ne!(
        engine.buffer_state(BufferId(1)),
        Some(BufferState::Scanning)
    );
}

#[test]
fn one_to_max_layers_are_all_assigned() {
    for n in 1..=MAX_LAYERS {
        let mut engine = engine(MAX_LAYERS, MAX_LAYERS as u32);
        let layers: Vec<Layer> = (0..n).map(|i| layer(i as u32 + 1, i as i32)).collect();
        let plan = engine.validate(&frame(&layers)).unwrap();
        assert_eq!(plan.assignments().len(), n, "{n} layers");
        // One plane each, bottom to top.
        let order: Vec<usize> = plan.assignments().iter().map(|a| a.layer).collect();
        assert_eq!(order, (0..n).collect::<Vec<_>>());
        let mut planes: Vec<u32> = plan.assignments().iter().map(|a| a.plane.0).collect();
        planes.sort_unstable();
        planes.dedup();
        assert_eq!(planes.len(), n);
        engine.present(&frame(&layers)).unwrap();
    }
}

#[test]
fn one_layer_too_many_is_reported_with_the_count() {
    let mut engine = engine(MAX_LAYERS, MAX_LAYERS as u32);
    let layers: Vec<Layer> = (0..=MAX_LAYERS)
        .map(|i| layer(i as u32 % MAX_LAYERS as u32 + 1, i as i32))
        .collect();
    let expected = Err(Error::Plan(PlanError::TooManyLayers {
        count: MAX_LAYERS + 1,
    }));
    assert_eq!(engine.validate(&frame(&layers)).map(|_| ()), expected);
    assert_eq!(engine.present(&frame(&layers)).map(|_| ()), expected);
    assert_eq!(engine.backend().commit_count(), 0);
}

#[test]
fn layers_out_of_array_order_stack_by_z_order() {
    let mut engine = engine(4, 4);
    // Buffer N has z = N*10, listed in a scrambled order.
    let layers = [layer(3, 30), layer(1, 10), layer(4, 40), layer(2, 20)];
    assert_eq!(stack(&mut engine, &layers), [1, 2, 3, 4]);
    let sorted = [layer(1, 10), layer(2, 20), layer(3, 30), layer(4, 40)];
    assert_eq!(stack(&mut engine, &sorted), [1, 2, 3, 4]);
    let reversed = [layer(4, 40), layer(3, 30), layer(2, 20), layer(1, 10)];
    assert_eq!(stack(&mut engine, &reversed), [1, 2, 3, 4]);
}

#[test]
fn equal_z_order_keeps_frame_order_and_is_repeatable() {
    let layers = [layer(2, 5), layer(1, 5), layer(3, 5)];
    let mut first = engine(3, 3);
    let mut second = engine(3, 3);
    let a = stack(&mut first, &layers);
    let b = stack(&mut second, &layers);
    // Found: equal z stacks in array order, later on top (as documented on
    // `Layer::z_order`), not rejected.
    assert_eq!(a, [2, 1, 3]);
    assert_eq!(a, b);
    assert_eq!(stack(&mut first, &layers), a);

    // The assigned plane z-positions strictly increase bottom to top.
    let plan = first.validate(&frame(&layers)).unwrap();
    let zpos: Vec<i32> = plan.assignments().iter().map(|a| a.zpos).collect();
    assert!(zpos.windows(2).all(|w| w[0] < w[1]), "{zpos:?}");
}

#[test]
fn negative_and_extreme_z_orders_sort_as_signed_values() {
    let mut engine = engine(5, 5);
    let layers = [
        layer(3, 0),
        layer(5, i32::MAX),
        layer(1, i32::MIN),
        layer(4, 1),
        layer(2, -1),
    ];
    assert_eq!(stack(&mut engine, &layers), [1, 2, 3, 4, 5]);

    // Neighbouring extremes do not overflow or wrap.
    let edge = [layer(2, i32::MAX), layer(1, i32::MAX - 1)];
    assert_eq!(stack(&mut engine, &edge), [1, 2]);
    let edge = [layer(1, i32::MIN + 1), layer(2, i32::MIN)];
    assert_eq!(stack(&mut engine, &edge), [2, 1]);

    // Commit works with the extremes; hardware z-positions stay in range.
    let plan = engine.validate(&frame(&layers)).unwrap();
    assert!(plan
        .assignments()
        .iter()
        .all(|a| (0..=31).contains(&a.zpos)));
    engine.present(&frame(&layers)).unwrap();
}

#[test]
fn unknown_buffer_names_the_layer_index_and_buffer() {
    let mut engine = engine(3, 2);
    let layers = [layer(1, 0), layer(2, 1), layer(99, 2)];
    assert_eq!(
        engine.validate(&frame(&layers)).map(|_| ()),
        Err(Error::Plan(PlanError::UnknownBuffer {
            layer: 2,
            buffer: BufferId(99)
        }))
    );

    // The index is the position in the array, not in z order.
    let layers = [layer(7, 100), layer(1, 0)];
    assert_eq!(
        engine.present(&frame(&layers)).map(|_| ()),
        Err(Error::Plan(PlanError::UnknownBuffer {
            layer: 0,
            buffer: BufferId(7)
        }))
    );
    assert_eq!(engine.backend().commit_count(), 0);
}
