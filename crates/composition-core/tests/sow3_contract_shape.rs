//! SoW §3.3 "Backend contract (illustrative, not final API)" mapped onto the
//! real contract of composition-core. Host test: nothing here was observed on
//! hardware, and a host result is never milestone evidence.
//!
//! Mapping, read from source (line numbers of this commit):
//!
//! | illustrative item (SoW §3.3)        | real item                                                        | verdict         |
//! |-------------------------------------|------------------------------------------------------------------|-----------------|
//! | `Layer.buffer: BufferId`            | `Layer::buffer`, src/types.rs:217                                | same            |
//! | `Layer.source: Rect`                | `Layer::source`, src/types.rs:219                                | same            |
//! | `Layer.destination: Rect`           | `Layer::destination`, src/types.rs:221                           | same            |
//! | `Layer.z_order: i32`                | `Layer::z_order`, src/types.rs:225                               | same            |
//! | `Layer.alpha: u16`                  | `Layer::alpha`, src/types.rs:227 (`ALPHA_OPAQUE` = 0xFFFF)       | same            |
//! | `Layer.transform: Transform`        | `Layer::transform`, src/types.rs:231; enum at src/types.rs:163   | same            |
//! | (no such field)                     | `Layer::blend: BlendMode`, src/types.rs:229                      | missing in SoW  |
//! | `Frame<'a> {output, layers}`        | `Frame`, src/types.rs:253                                        | same            |
//! | `trait DisplayBackend`              | `DisplayBackend`, src/backend.rs:49                              | different shape |
//! | `capabilities(&self) -> Capabilities` | `DisplayBackend::capabilities(&mut self, &mut Capabilities)`, src/backend.rs:60 | different shape (out-parameter and `&mut self`; kept off the MCU stack) |
//! | `validate(&mut self, &Frame) -> Result<Plan, Error>` | `Engine::validate`, src/engine.rs:332; backend side `DisplayBackend::check(&mut self, &Frame, &Plan) -> Result<(), BackendError>`, src/backend.rs:66 | different shape (the core plans, the backend only checks; the SoW method lives on `Engine`) |
//! | `commit(&mut self, &Plan) -> Result<SubmissionId, Error>` | `Engine::commit(&mut self, &Frame, &Plan)`, src/engine.rs:411; backend side `DisplayBackend::commit(&mut self, SubmissionId, &Frame, &Plan) -> Result<(), BackendError>`, src/backend.rs:83 | different shape (extra `&Frame`; the engine allocates the `SubmissionId`) |
//! | `poll_event -> Option<DisplayEvent>`| `DisplayBackend::poll_event -> Option<BackendEvent>`, src/backend.rs:91; `Engine::poll_event -> Result<Option<DisplayEvent>, Error>`, src/engine.rs:548 | different shape (two event types; `DisplayEvent` at src/presentation.rs:66) |
//! | `Plan`                              | `Plan`, src/planner.rs:234                                       | same name, opaque fields |
//! | `Error`                             | `Error`, src/engine.rs:18, plus `BackendError`, src/backend.rs:18 | renamed / split |
//! | `SubmissionId`                      | `SubmissionId`, src/types.rs:20                                  | same            |
//!
//! The closing list ("final API must additionally define ...") is audited in
//! docs/sow-3-3-audit.md, not here.
//!
//! OWNER DECISIONS (recorded, not decided; no API was changed):
//!
//! 1. Whether the SoW sketch or the code is the reference for the names and
//!    signatures above. The SoW says "illustrative, not final", so this test
//!    pins the code and records the differences.
//! 2. `Layer::blend` has no counterpart in the sketch: keep it and update the
//!    SoW text, or not.
//! 3. The engine, not the backend trait, carries `validate -> Plan`. Whether
//!    the SoW text should show the split into backend (`check`/`commit`) and
//!    engine.
//!
//! The generic function below is bounded by the real [`DisplayBackend`] and
//! drives capabilities -> validate -> commit -> poll_event, so a drift of the
//! trait's methods or of the types they use fails to compile.

#![forbid(unsafe_code)]

use composition_core::{
    BackendError, BackendEvent, BlendMode, BufferId, BufferInfo, Capabilities, DisplayBackend,
    DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, Plan, PlaneCaps, PlaneId, PlaneKind, Rect, Size, SubmissionId, Transform, Zpos,
    ALPHA_OPAQUE,
};

const OUT: OutputId = OutputId(0);
const PANEL: Size = Size::new(128, 128);

/// A one-plane backend that accepts everything the planner proposes and
/// latches each commit at once.
#[derive(Default)]
struct Tiny {
    events: Vec<BackendEvent>,
    commits: Vec<SubmissionId>,
}

impl DisplayBackend for Tiny {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        let mut plane = PlaneCaps {
            id: PlaneId(7),
            kind: PlaneKind::Primary,
            outputs: 1,
            plane_alpha: true,
            blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
            transforms: Transform::Normal.mask() | Transform::Rotate90.mask(),
            zpos: Zpos::Range { min: 0, max: 3 },
            full_output_only: false,
            ..PlaneCaps::default()
        };
        plane
            .formats
            .push(FormatModifier::linear(PixelFormat::XRGB8888))
            .unwrap();
        caps.outputs
            .push(OutputCaps {
                id: OUT,
                size: PANEL,
                refresh_mhz: 60_000,
            })
            .unwrap();
        caps.planes.push(plane).unwrap();
    }

    fn check(&mut self, _frame: &Frame<'_>, _plan: &Plan) -> Result<(), BackendError> {
        Ok(())
    }

    fn commit(
        &mut self,
        submission: SubmissionId,
        frame: &Frame<'_>,
        _plan: &Plan,
    ) -> Result<(), BackendError> {
        self.commits.push(submission);
        self.events.push(BackendEvent::Latched {
            output: frame.output,
            submission,
        });
        Ok(())
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        if self.events.is_empty() {
            None
        } else {
            Some(self.events.remove(0))
        }
    }
}

fn info() -> BufferInfo {
    BufferInfo {
        size: Size::new(64, 32),
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    }
}

/// The illustrative layer of SoW §3.3 with every field set to a non-default
/// value, through the real type.
fn full_layer(buffer: BufferId) -> Layer {
    Layer {
        buffer,
        source: Rect::new(0, 0, 64, 32),
        // Rotated by 90 degrees: width and height swap on screen.
        destination: Rect::new(10, 20, 32, 64),
        z_order: 2,
        alpha: 0x8000,
        blend: BlendMode::Opaque,
        transform: Transform::Rotate90,
    }
}

/// The SoW cycle, generic over the real backend trait.
fn run_cycle<B: DisplayBackend>(backend: B) -> (Engine<B>, Plan, SubmissionId, Vec<DisplayEvent>) {
    let mut engine = Engine::new(backend);

    // capabilities
    let caps: &Capabilities = engine.capabilities();
    assert_eq!(caps.outputs.len(), 1);
    assert_eq!(caps.planes.len(), 1);

    // buffer registration is outside the sketch (open item of §3.3)
    let buffer = BufferId(1);
    engine.register_buffer(buffer, info()).unwrap();
    engine.begin_write(buffer).unwrap();
    engine.finish_write(buffer).unwrap();

    let layers = [full_layer(buffer)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };

    // validate -> Plan
    let plan: Plan = engine.validate(&frame).unwrap();

    // commit(&Plan) -> SubmissionId (the real one also takes the frame)
    let submission: SubmissionId = engine.commit(&frame, &plan).unwrap();

    // poll_event -> Option<DisplayEvent> (the real one wraps it in a Result)
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    (engine, plan, submission, events)
}

#[test]
fn full_cycle_through_the_real_trait() {
    let (engine, plan, submission, events) = run_cycle(Tiny::default());
    assert_eq!(plan.output(), OUT);
    assert_eq!(plan.assignments().len(), 1);
    assert_eq!(engine.backend().commits, [submission]);
    assert!(events.contains(&DisplayEvent::Presented {
        output: OUT,
        submission
    }));
}

#[test]
fn every_illustrative_field_is_carried_through_the_plan() {
    let (_engine, plan, _submission, _events) = run_cycle(Tiny::default());
    let a = plan.assignments()[0];
    let layer = full_layer(BufferId(1));
    assert_eq!(a.layer, 0);
    assert_eq!(a.plane, PlaneId(7));
    assert_eq!(a.source, layer.source);
    assert_eq!(a.destination, layer.destination);
    // `z_order` is a stacking order, not a position: the planner programs a
    // rank inside the plane's range (here 0 for the only layer), not the
    // value 2. Observed on this host model only.
    assert!((0..=3).contains(&a.zpos));
}

/// `Tiny` with constant plane alpha switched off.
struct NoAlpha(Tiny);

impl DisplayBackend for NoAlpha {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        let mut full = Capabilities::default();
        self.0.capabilities(&mut full);
        let mut plane = full.planes[0];
        plane.plane_alpha = false;
        caps.outputs.push(full.outputs[0]).unwrap();
        caps.planes.push(plane).unwrap();
    }
    fn check(&mut self, f: &Frame<'_>, p: &Plan) -> Result<(), BackendError> {
        self.0.check(f, p)
    }
    fn commit(&mut self, s: SubmissionId, f: &Frame<'_>, p: &Plan) -> Result<(), BackendError> {
        self.0.commit(s, f, p)
    }
    fn poll_event(&mut self) -> Option<BackendEvent> {
        self.0.poll_event()
    }
}

#[test]
fn alpha_and_transform_gate_the_plan() {
    // Alpha 0x8000 is accepted above on a plane with constant alpha. On a
    // plane without it the same layer must be refused, which shows the field
    // is read and not dropped.
    let mut engine = Engine::new(NoAlpha(Tiny::default()));
    engine.register_buffer(BufferId(1), info()).unwrap();
    engine.begin_write(BufferId(1)).unwrap();
    engine.finish_write(BufferId(1)).unwrap();

    let mut layer = full_layer(BufferId(1));
    let layers = [layer];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    assert!(matches!(engine.validate(&frame), Err(Error::Plan(_))));

    layer.alpha = ALPHA_OPAQUE;
    let layers = [layer];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    assert!(engine.validate(&frame).is_ok());

    // Rotate180 is not in the plane's transform mask.
    layer.transform = Transform::Rotate180;
    let layers = [layer];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    assert!(matches!(engine.validate(&frame), Err(Error::Plan(_))));
}
