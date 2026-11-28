//! SoW §3.2: BufferId values are opaque to the core. Host test with a test
//! backend defined here; nothing in it was observed on a board.
//!
//! SoW.md §3.2 (platform boundary): the core works with opaque, registered
//! `BufferId`/`BufferHandle` values and never assumes Linux file descriptors,
//! physical addresses or MCU bus addresses.
//!
//! Where the work the core does not do is delegated (read from source):
//!
//! - `BufferId` is a plain `u32` newtype; "the core never interprets it: file
//!   descriptors, physical addresses and mappings belong to platform code":
//!   `crates/composition-core/src/types.rs:11-16`.
//! - Import (DMA-BUF fds, physical addresses) is not in the core's backend
//!   trait; each backend offers its own import and associates the result with
//!   a `BufferId`: `crates/composition-core/src/backend.rs:7-10`. A backend
//!   that was not given the buffer answers `BackendError::UnknownBuffer`:
//!   `backend.rs:24`.
//! - The core keeps only immutable metadata (size, format, modifier) and the
//!   lifecycle state of a registered id: `types.rs:150-159`,
//!   `presentation.rs:237-264` (`register`/`unregister`/`state`),
//!   `engine.rs:207-215`.
//! - Mapping and cache maintenance appear nowhere in composition-core's API;
//!   they are backend/platform work. Lifetime: the engine reports an id as
//!   released (`DisplayEvent::Released`, `presentation.rs:82`) and the
//!   platform decides what that means for the memory.
//!
//! Gap, recorded and not decided: the core has no `BufferHandle` type at all
//! (SoW names one); the only opaque value it holds is the `u32` `BufferId`.
//! So "raw handle" values here are of two kinds: `BufferId` values the core
//! sees (0, 1, u32::MAX, fd-like, 0x8000_0000), and u64 raw handles that live
//! only in the test backend, which the core cannot see. A `u64`-wide id would
//! be an owner decision.

#![forbid(unsafe_code)]

use composition_core::{
    BackendError, BackendEvent, BlendMode, BufferId, BufferInfo, Capabilities, DisplayBackend,
    DisplayEvent, Engine, Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, Plan, PlanError, PlaneCaps, PlaneId, PlaneKind, PresentError, Rect, Size,
    SubmissionId, Transform, Zpos,
};

const OUT: OutputId = OutputId(0);
const PANEL: Size = Size::new(640, 480);

/// Values a careless core might treat as something other than an id.
const AWKWARD: [u32; 8] = [
    0,
    1,
    2,           // stdout-like fd
    3,           // first free fd
    1023,        // top of a default fd table
    0x8000_0000, // looks like an address with the top bit set
    0x4000_0000, // looks like an SRAM/bus address
    u32::MAX,
];

fn info() -> BufferInfo {
    BufferInfo {
        size: PANEL,
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    }
}

fn full() -> Rect {
    Rect::new(0, 0, PANEL.width, PANEL.height)
}

/// Test backend. `imported` is the platform side: id -> raw handle, which
/// may be anything (an fd, an address); the core never gets to see it.
struct Backend {
    imported: Vec<(BufferId, u64)>,
    committed: Vec<(SubmissionId, Vec<(BufferId, u64)>)>,
    events: Vec<BackendEvent>,
}

impl Backend {
    fn new() -> Self {
        Self {
            imported: Vec::new(),
            committed: Vec::new(),
            events: Vec::new(),
        }
    }

    fn import(&mut self, id: BufferId, raw: u64) {
        self.imported.push((id, raw));
    }

    fn resolve(&self, frame: &Frame<'_>) -> Result<Vec<(BufferId, u64)>, BackendError> {
        frame
            .layers
            .iter()
            .map(|l| {
                self.imported
                    .iter()
                    .find(|(id, _)| *id == l.buffer)
                    .map(|(id, raw)| (*id, *raw))
                    .ok_or(BackendError::UnknownBuffer(l.buffer))
            })
            .collect()
    }
}

impl DisplayBackend for Backend {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        caps.outputs
            .push(OutputCaps {
                id: OUT,
                size: PANEL,
                refresh_mhz: 60_000,
            })
            .unwrap();
        for (i, kind) in [PlaneKind::Primary, PlaneKind::Overlay]
            .into_iter()
            .enumerate()
        {
            let mut p = PlaneCaps {
                id: PlaneId(i as u32),
                kind,
                outputs: 1,
                scaling: None,
                plane_alpha: false,
                blend_modes: BlendMode::Opaque.mask(),
                transforms: Transform::Normal.mask(),
                zpos: Zpos::Fixed(i as i32),
                full_output_only: true,
                ..PlaneCaps::default()
            };
            p.formats
                .push(FormatModifier::linear(PixelFormat::XRGB8888))
                .unwrap();
            caps.planes.push(p).unwrap();
        }
    }

    fn check(&mut self, frame: &Frame<'_>, _plan: &Plan) -> Result<(), BackendError> {
        self.resolve(frame).map(|_| ())
    }

    fn commit(
        &mut self,
        submission: SubmissionId,
        frame: &Frame<'_>,
        _plan: &Plan,
    ) -> Result<(), BackendError> {
        let resolved = self.resolve(frame)?;
        self.committed.push((submission, resolved));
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

fn ready(engine: &mut Engine<Backend>, id: BufferId) {
    engine.register_buffer(id, info()).unwrap();
    engine.finish_write(id).unwrap();
}

#[test]
fn awkward_id_values_pass_through_registration_validation_and_commit() {
    for value in AWKWARD {
        let id = BufferId(value);
        // The platform's raw handle deliberately differs from the id.
        let raw = u64::from(value) ^ 0xDEAD_0000_0000_0000;
        let mut backend = Backend::new();
        backend.import(id, raw);
        let mut engine = Engine::new(backend);
        ready(&mut engine, id);

        let layers = [Layer::new(id, full(), full(), 0)];
        let frame = Frame {
            output: OUT,
            layers: &layers,
        };
        let plan = engine
            .validate(&frame)
            .unwrap_or_else(|e| panic!("{value:#x}: {e:?}"));
        assert_eq!(plan.assignments().len(), 1, "{value:#x}");
        let sub = engine.commit(&frame, &plan).unwrap();

        // The backend got the id unchanged and resolved it itself.
        assert_eq!(
            engine.backend().committed,
            vec![(sub, vec![(id, raw)])],
            "{value:#x}"
        );
        assert_eq!(
            engine.poll_event(),
            Ok(Some(DisplayEvent::Presented {
                output: OUT,
                submission: sub
            }))
        );
        // The core's own state is keyed by the id, as given.
        assert!(engine.buffer_state(id).is_some(), "{value:#x}");
    }
}

#[test]
fn every_awkward_id_coexists_and_stays_distinct() {
    let mut engine = Engine::new(Backend::new());
    for value in AWKWARD {
        engine.register_buffer(BufferId(value), info()).unwrap();
    }
    // Registering again is refused per id, never aliased to a neighbour
    // (an fd-like 3 is not 0x8000_0003, 0 is not "no buffer").
    for value in AWKWARD {
        assert_eq!(
            engine.register_buffer(BufferId(value), info()),
            Err(Error::Present(PresentError::DuplicateBuffer(BufferId(
                value
            ))))
        );
    }
    // Unregistering one leaves the others registered.
    engine.unregister_buffer(BufferId(0)).unwrap();
    assert_eq!(engine.buffer_state(BufferId(0)), None);
    for value in &AWKWARD[1..] {
        assert!(
            engine.buffer_state(BufferId(*value)).is_some(),
            "{value:#x}"
        );
    }
}

#[test]
fn same_raw_handle_in_different_buffers_stays_distinct_by_id() {
    for raw in [0u64, 1, 3, 0x8000_0000, u64::from(u32::MAX), u64::MAX] {
        let (a, b) = (BufferId(10), BufferId(11));
        let mut backend = Backend::new();
        backend.import(a, raw);
        backend.import(b, raw);
        let mut engine = Engine::new(backend);
        ready(&mut engine, a);
        ready(&mut engine, b);

        let layers = [
            Layer::new(a, full(), full(), 0),
            Layer::new(b, full(), full(), 1),
        ];
        let frame = Frame {
            output: OUT,
            layers: &layers,
        };
        let plan = engine.validate(&frame).unwrap();
        // Two layers, two planes: not merged because the raw value is equal.
        assert_eq!(plan.assignments().len(), 2, "{raw:#x}");
        let sub = engine.commit(&frame, &plan).unwrap();
        assert_eq!(
            engine.backend().committed,
            vec![(sub, vec![(a, raw), (b, raw)])],
            "{raw:#x}"
        );
        // Lifecycle is per id: both are in use, and the core says so per id.
        assert_eq!(
            engine.unregister_buffer(a),
            Err(Error::Present(PresentError::BufferInUse(a)))
        );
        assert_eq!(
            engine.unregister_buffer(b),
            Err(Error::Present(PresentError::BufferInUse(b)))
        );
    }
}

#[test]
fn a_plan_made_for_one_id_does_not_match_another_with_the_same_raw_handle() {
    let (a, b) = (BufferId(10), BufferId(11));
    let mut backend = Backend::new();
    backend.import(a, 7);
    backend.import(b, 7);
    let mut engine = Engine::new(backend);
    ready(&mut engine, a);
    ready(&mut engine, b);
    let la = [Layer::new(a, full(), full(), 0)];
    let lb = [Layer::new(b, full(), full(), 0)];
    let fa = Frame {
        output: OUT,
        layers: &la,
    };
    let fb = Frame {
        output: OUT,
        layers: &lb,
    };
    let plan = engine.validate(&fa).unwrap();
    assert!(plan.matches(&fa));
    assert!(!plan.matches(&fb));
    assert_eq!(engine.commit(&fb, &plan), Err(Error::PlanMismatch));
}

#[test]
fn an_unregistered_id_is_rejected_whatever_its_value() {
    let mut engine = Engine::new(Backend::new());
    // One registered neighbour, so "empty table" is not what rejects.
    engine.register_buffer(BufferId(5), info()).unwrap();
    engine.finish_write(BufferId(5)).unwrap();

    for value in AWKWARD {
        let id = BufferId(value);
        let layers = [Layer::new(id, full(), full(), 0)];
        let frame = Frame {
            output: OUT,
            layers: &layers,
        };
        assert_eq!(
            engine.validate(&frame),
            Err(Error::Plan(PlanError::UnknownBuffer {
                layer: 0,
                buffer: id
            })),
            "{value:#x}"
        );
        assert_eq!(
            engine.begin_write(id),
            Err(Error::Present(PresentError::UnknownBuffer(id)))
        );
        assert_eq!(
            engine.unregister_buffer(id),
            Err(Error::Present(PresentError::UnknownBuffer(id)))
        );
        assert_eq!(engine.buffer_state(id), None);
    }
}

#[test]
fn an_id_is_rejected_again_after_unregistering() {
    let id = BufferId(u32::MAX);
    let mut backend = Backend::new();
    backend.import(id, 1);
    let mut engine = Engine::new(backend);
    ready(&mut engine, id);
    engine.unregister_buffer(id).unwrap();
    let layers = [Layer::new(id, full(), full(), 0)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    assert!(matches!(
        engine.validate(&frame),
        Err(Error::Plan(PlanError::UnknownBuffer { .. }))
    ));
}

#[test]
fn a_registered_id_the_backend_never_imported_is_refused_by_the_backend() {
    // The core knows the id; the platform side has no handle for it.
    let id = BufferId(0x8000_0000);
    let mut engine = Engine::new(Backend::new());
    ready(&mut engine, id);
    let layers = [Layer::new(id, full(), full(), 0)];
    let frame = Frame {
        output: OUT,
        layers: &layers,
    };
    let result = engine.validate(&frame);
    // Either the final backend check or planning reports it; never success.
    assert!(result.is_err(), "{result:?}");
    assert!(engine.backend().committed.is_empty());
}
