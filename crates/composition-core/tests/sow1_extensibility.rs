//! SoW §1 Objective 8: the architecture stays extensible to MCU display
//! controllers, optional 2D engines and other SoCs.
//!
//! Two backends are defined in this file, outside the core, and driven with
//! the public API of `composition-core` only (no dev-dependency, no change in
//! `src`): (1) an MCU-style controller with one plane, a fixed RGB565 format
//! and no scaling; (2) a controller with two planes. Each runs
//! validate -> commit -> events. Evidence class: host test, read from source;
//! nothing here was observed on hardware and it is not milestone evidence.
//!
//! GAP (needs an owner decision, not decided here): the capability model
//! cannot express an optional 2D / pre-composition engine as a capability of
//! the backend. `Capabilities` has outputs, planes, resource groups and
//! `replace_pending` only. `advise` takes a caller-supplied `ComposeTarget`,
//! so pre-composition is something the compositor brings, never something a
//! backend declares (see also FINDING 6 in tests/mcu_candidates.rs). The
//! second backend therefore has two planes and no 2D engine; a test of an
//! engine-backed variant is not written because there is nothing to assert.

use composition_core::{
    BackendError, BackendEvent, BlendMode, BufferId, BufferInfo, BufferState, Capabilities,
    DisplayBackend, DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, OutputCaps,
    OutputId, PixelFormat, Plan, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect, Size,
    SubmissionId, Transform, Zpos,
};
use std::collections::VecDeque;

/// A backend that latches commits at `vblank()`, as hardware would at the
/// next vertical blank, not while `commit` runs. The plane list is
/// the only thing that differs between the two controllers.
struct Controller {
    planes: Vec<PlaneCaps>,
    output: OutputCaps,
    events: VecDeque<BackendEvent>,
    pending: Vec<BackendEvent>,
    commits: Vec<SubmissionId>,
}

impl Controller {
    fn new(output: Size, planes: Vec<PlaneCaps>) -> Self {
        Self {
            planes,
            output: OutputCaps {
                id: OutputId(0),
                size: output,
                refresh_mhz: 60_000,
            },
            events: VecDeque::new(),
            pending: Vec::new(),
            commits: Vec::new(),
        }
    }
}

impl Controller {
    fn vblank(&mut self) {
        self.events.extend(self.pending.drain(..));
    }
}

impl DisplayBackend for Controller {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        caps.outputs.push(self.output).unwrap();
        for p in &self.planes {
            caps.planes.push(*p).unwrap();
        }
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
        self.pending.push(BackendEvent::Latched {
            output: frame.output,
            submission,
        });
        Ok(())
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        self.events.pop_front()
    }
}

fn plane(id: u32, kind: PlaneKind, formats: &[PixelFormat], zpos: i32) -> PlaneCaps {
    let mut p = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        scaling: None,
        zpos: Zpos::Fixed(zpos),
        blend_modes: BlendMode::Opaque.mask(),
        transforms: Transform::Normal.mask(),
        ..PlaneCaps::default()
    };
    for f in formats {
        p.formats.push(FormatModifier::linear(*f)).unwrap();
    }
    p
}

fn info(w: u32, h: u32, format: PixelFormat) -> BufferInfo {
    BufferInfo {
        size: Size::new(w, h),
        format,
        ..BufferInfo::default()
    }
}

fn ready_buffer<B: DisplayBackend>(e: &mut Engine<B>, id: u32, i: BufferInfo) -> BufferId {
    let b = BufferId(id);
    e.register_buffer(b, i).unwrap();
    e.begin_write(b).unwrap();
    e.finish_write(b).unwrap();
    b
}

fn full(w: u32, h: u32, buffer: BufferId) -> Layer {
    Layer::new(buffer, Rect::new(0, 0, w, h), Rect::new(0, 0, w, h), 0)
}

fn drain<B: DisplayBackend>(e: &mut Engine<B>) -> Vec<DisplayEvent> {
    let mut v = Vec::new();
    while let Some(ev) = e.poll_event().unwrap() {
        v.push(ev);
    }
    v
}

fn mcu() -> Engine<Controller> {
    Engine::new(Controller::new(
        Size::new(480, 272),
        vec![plane(1, PlaneKind::Primary, &[PixelFormat::RGB565], 0)],
    ))
}

#[test]
fn mcu_one_plane_rgb565_no_scaling_runs_validate_commit_events() {
    let mut e = mcu();
    assert_eq!(e.capabilities().planes.len(), 1);

    let a = ready_buffer(&mut e, 1, info(480, 272, PixelFormat::RGB565));
    let b = ready_buffer(&mut e, 2, info(480, 272, PixelFormat::RGB565));

    // validate changes nothing.
    let layers = [full(480, 272, a)];
    let frame = Frame {
        output: OutputId(0),
        layers: &layers,
    };
    let plan = e.validate(&frame).unwrap();
    assert_eq!(plan.assignments().len(), 1);
    assert_eq!(plan.assignments()[0].plane, PlaneId(1));
    assert!(e.backend().commits.is_empty());
    assert_eq!(e.buffer_state(a), Some(BufferState::Ready));

    // commit: accepted, not yet displayed.
    let s1 = e.commit(&frame, &plan).unwrap();
    assert_eq!(e.buffer_state(a), Some(BufferState::Submitted));
    assert!(
        drain(&mut e).is_empty(),
        "no latch before the vertical blank"
    );
    e.backend_mut().vblank();
    assert_eq!(
        drain(&mut e),
        vec![DisplayEvent::Presented {
            output: OutputId(0),
            submission: s1
        }]
    );
    assert_eq!(e.buffer_state(a), Some(BufferState::Scanning));

    // The next frame latches and releases the first buffer.
    let layers = [full(480, 272, b)];
    let frame = Frame {
        output: OutputId(0),
        layers: &layers,
    };
    let s2 = e.present(&frame).unwrap();
    assert!(s2 > s1);
    e.backend_mut().vblank();
    assert_eq!(
        drain(&mut e),
        vec![
            DisplayEvent::Presented {
                output: OutputId(0),
                submission: s2
            },
            DisplayEvent::Released { buffer: a },
        ]
    );
}

#[test]
fn mcu_rejects_what_it_cannot_do_before_any_commit() {
    let mut e = mcu();
    let rgb = ready_buffer(&mut e, 1, info(480, 272, PixelFormat::RGB565));
    let argb = ready_buffer(&mut e, 2, info(480, 272, PixelFormat::ARGB8888));
    let small = ready_buffer(&mut e, 3, info(240, 136, PixelFormat::RGB565));

    // Wrong format.
    let layers = [full(480, 272, argb)];
    let f = Frame {
        output: OutputId(0),
        layers: &layers,
    };
    assert!(matches!(e.validate(&f), Err(Error::Plan(_))));

    // Scaling: 240x136 onto the whole output.
    let layers = [Layer::new(
        small,
        Rect::new(0, 0, 240, 136),
        Rect::new(0, 0, 480, 272),
        0,
    )];
    let f = Frame {
        output: OutputId(0),
        layers: &layers,
    };
    assert!(matches!(e.validate(&f), Err(Error::Plan(_))));

    // Two layers cannot share one plane.
    let layers = [
        full(480, 272, rgb),
        Layer::new(rgb, Rect::new(0, 0, 100, 100), Rect::new(0, 0, 100, 100), 1),
    ];
    let f = Frame {
        output: OutputId(0),
        layers: &layers,
    };
    assert!(matches!(e.validate(&f), Err(Error::Plan(_))));

    assert!(e.backend().commits.is_empty());
    assert_eq!(e.buffer_state(rgb), Some(BufferState::Ready));

    // An unknown output is a plan error too.
    let layers = [full(480, 272, rgb)];
    let f = Frame {
        output: OutputId(9),
        layers: &layers,
    };
    assert!(matches!(
        e.validate(&f),
        Err(Error::Plan(PlanError::UnknownOutput(OutputId(9))))
    ));
}

#[test]
fn two_plane_controller_places_both_layers_and_orders_events() {
    let mut e = Engine::new(Controller::new(
        Size::new(800, 480),
        vec![
            plane(10, PlaneKind::Primary, &[PixelFormat::XRGB8888], 0),
            plane(
                11,
                PlaneKind::Overlay,
                &[PixelFormat::ARGB8888, PixelFormat::XRGB8888],
                1,
            ),
        ],
    ));
    assert_eq!(e.capabilities().planes.len(), 2);

    let bg = ready_buffer(&mut e, 1, info(800, 480, PixelFormat::XRGB8888));
    let fg = ready_buffer(&mut e, 2, info(200, 100, PixelFormat::XRGB8888));
    let layers = [
        full(800, 480, bg),
        Layer::new(
            fg,
            Rect::new(0, 0, 200, 100),
            Rect::new(50, 60, 200, 100),
            1,
        ),
    ];
    let frame = Frame {
        output: OutputId(0),
        layers: &layers,
    };
    let plan = e.validate(&frame).unwrap();
    let mut by_layer = plan.assignments().to_vec();
    by_layer.sort_by_key(|a| a.layer);
    assert_eq!(by_layer[0].plane, PlaneId(10));
    assert_eq!(by_layer[1].plane, PlaneId(11));
    assert_eq!(by_layer[1].destination, Rect::new(50, 60, 200, 100));

    let s = e.commit(&frame, &plan).unwrap();
    e.backend_mut().vblank();
    assert_eq!(
        drain(&mut e),
        vec![DisplayEvent::Presented {
            output: OutputId(0),
            submission: s
        }]
    );
    assert_eq!(e.buffer_state(bg), Some(BufferState::Scanning));
    assert_eq!(e.buffer_state(fg), Some(BufferState::Scanning));

    // A third layer has no plane: rejected, nothing committed.
    let extra = ready_buffer(&mut e, 3, info(10, 10, PixelFormat::XRGB8888));
    let layers = [
        full(800, 480, bg),
        Layer::new(
            fg,
            Rect::new(0, 0, 200, 100),
            Rect::new(50, 60, 200, 100),
            1,
        ),
        Layer::new(extra, Rect::new(0, 0, 10, 10), Rect::new(0, 0, 10, 10), 2),
    ];
    let frame = Frame {
        output: OutputId(0),
        layers: &layers,
    };
    assert!(matches!(e.validate(&frame), Err(Error::Plan(_))));
    assert_eq!(e.backend().commits, vec![s]);
}

#[test]
fn device_loss_from_an_outside_backend_reaches_the_core_events() {
    let mut e = mcu();
    let a = ready_buffer(&mut e, 1, info(480, 272, PixelFormat::RGB565));
    let layers = [full(480, 272, a)];
    let frame = Frame {
        output: OutputId(0),
        layers: &layers,
    };
    e.present(&frame).unwrap();
    e.backend_mut().vblank();
    drain(&mut e);
    e.backend_mut().events.push_back(BackendEvent::DeviceLost);
    assert!(drain(&mut e).contains(&DisplayEvent::DeviceLost));
}
