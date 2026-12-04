// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! Acquire fences (`IN_FENCE_FD`) and `OUT_FENCE_PTR` discovery on the
//! recorded BCM2711, BCM2712 and RK3588 topologies (`docs/sync-fences.md`
//! §3.2).
//!
//! Host tests only: nothing here reaches a kernel. The property ids come
//! from the recorded `props` dumps, the planes and outputs from the
//! recorded `probe --raw` dumps, and the plans from the core planner. Any
//! open file stands in for a `sync_file`, since only descriptor numbers are
//! compared. None of this is a hardware or vkms result.
//!
//! Fixture data (all recorded 2026-11-27, read from `tests/data/`):
//! - `bcm2711/props-2026-11-27.txt` (reTerminal, CM4, kernel
//!   6.12.47+rpt-rpi-v8): 60 planes, each with `IN_FENCE_FD (id 18)`; six
//!   CRTCs, each with `OUT_FENCE_PTR (id 19)`. Output 0 is CRTC 90.
//! - `bcm2712/props-2026-11-27.txt` (Raspberry Pi 5, kernel
//!   6.18.50+rpt-rpi-2712): 56 planes with `IN_FENCE_FD (id 18)`, four
//!   CRTCs with `OUT_FENCE_PTR (id 19)`. Output 0 is CRTC 94.
//! - `rk3588/props-2026-11-27.txt` (NanoPC-T6, kernel
//!   6.18.55-current-rockchip64): 8 planes with `IN_FENCE_FD (id 18)`, two
//!   CRTCs with `OUT_FENCE_PTR (id 19)`. Output 0 is CRTC 81.

mod common;

use std::fs::File;
use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::os::unix::fs::MetadataExt;

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, Capabilities, Frame, Layer, Modifier, OutputId,
    PixelFormat, Plan, PlaneId, Rect, Size,
};
use composition_drm::fence::{property_id, FenceTable, Purpose, IN_FENCE_FD, OUT_FENCE_PTR};

struct Soc {
    name: &'static str,
    props: &'static str,
    probe: &'static str,
    planes: usize,
    crtcs: usize,
    output: u32,
}

const SOCS: [Soc; 3] = [
    Soc {
        name: "BCM2711",
        props: include_str!("data/bcm2711/props-2026-11-27.txt"),
        probe: include_str!("data/bcm2711/probe-raw-2026-11-27.txt"),
        planes: 60,
        crtcs: 6,
        output: 90,
    },
    Soc {
        name: "BCM2712",
        props: include_str!("data/bcm2712/props-2026-11-27.txt"),
        probe: include_str!("data/bcm2712/probe-raw-2026-11-27.txt"),
        planes: 56,
        crtcs: 4,
        output: 94,
    },
    Soc {
        name: "RK3588",
        props: include_str!("data/rk3588/props-2026-11-27.txt"),
        probe: include_str!("data/rk3588/probe-raw-2026-11-27.txt"),
        planes: 8,
        crtcs: 2,
        output: 81,
    },
];

/// Objects of a `props` dump with their `(name, id)` properties.
#[derive(Default)]
struct Props {
    planes: Vec<(u32, Vec<(String, u32)>)>,
    crtcs: Vec<(u32, Vec<(String, u32)>)>,
}

/// Parses `crtc N (index I): ...` and `plane N: ...` blocks and their
/// `    NAME (id P): ...` lines; other blocks (connectors) are skipped.
fn parse_props(text: &str) -> Props {
    enum Block {
        Plane,
        Crtc,
        Other,
    }
    let mut props = Props::default();
    let mut block = Block::Other;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("plane ") {
            let id = rest.split(':').next().unwrap().parse().unwrap();
            props.planes.push((id, Vec::new()));
            block = Block::Plane;
        } else if let Some(rest) = line.strip_prefix("crtc ") {
            let id = rest.split(' ').next().unwrap().parse().unwrap();
            props.crtcs.push((id, Vec::new()));
            block = Block::Crtc;
        } else if !line.starts_with(' ') {
            block = Block::Other;
        } else if let Some((name, rest)) = line.trim().split_once(" (id ") {
            let Some((id, _)) = rest.split_once("):") else {
                continue;
            };
            let entry = (name.to_string(), id.parse().unwrap());
            match block {
                Block::Plane => props.planes.last_mut().unwrap().1.push(entry),
                Block::Crtc => props.crtcs.last_mut().unwrap().1.push(entry),
                Block::Other => {}
            }
        }
    }
    props
}

/// The fence table the backend would build from the dump.
fn table(props: &Props) -> FenceTable {
    let lookup = |list: &[(String, u32)], name| {
        property_id(list.iter().map(|(n, id)| (n.as_str(), *id)), name)
    };
    let mut table = FenceTable::new();
    for (id, list) in &props.planes {
        table.set_plane(PlaneId(*id), lookup(list, IN_FENCE_FD));
    }
    for (id, list) in &props.crtcs {
        table.set_output(OutputId(*id), lookup(list, OUT_FENCE_PTR));
    }
    table
}

/// The dump with the `name` property line removed from object `header`'s
/// block (a line starting with `header`).
fn without(text: &str, header: &str, name: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    let mut removed = false;
    for line in text.lines() {
        if !line.starts_with(' ') {
            inside = line.starts_with(header);
        }
        if inside && line.trim().starts_with(&format!("{name} (id ")) {
            removed = true;
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    assert!(removed, "no {name} in {header}");
    out
}

fn caps(soc: &Soc) -> Capabilities {
    recorded::load(soc.probe).expect(soc.name).caps
}

const BACKGROUND: BufferId = BufferId(1);
const OVERLAY: BufferId = BufferId(2);

struct Buffers(Size);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        let (size, format) = match buffer {
            BACKGROUND => (self.0, PixelFormat::XRGB8888),
            OVERLAY => (Size::new(128, 128), PixelFormat::ARGB8888),
            _ => return None,
        };
        Some(BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        })
    }
}

/// A full-output background and a premultiplied overlay above it.
fn layers(size: Size) -> [Layer; 2] {
    let background = Layer::new(
        BACKGROUND,
        Rect::new(0, 0, size.width, size.height),
        Rect::new(0, 0, size.width, size.height),
        0,
    );
    let mut overlay = Layer::new(
        OVERLAY,
        Rect::new(0, 0, 128, 128),
        Rect::new(64, 64, 128, 128),
        1,
    );
    overlay.blend = BlendMode::Premultiplied;
    [background, overlay]
}

/// Plans the two-layer frame on the recorded output 0.
fn planned(caps: &Capabilities, layers: &[Layer]) -> Plan {
    let output = caps.outputs[0];
    let frame = Frame {
        output: output.id,
        layers,
    };
    plan(&frame, caps, &Buffers(output.size)).expect("two layers plan")
}

fn plane_of(plan: &Plan, layer: usize) -> PlaneId {
    plan.assignments()
        .iter()
        .find(|a| a.layer == layer)
        .expect("layer assigned")
        .plane
}

/// Any open descriptor; nothing here reaches a kernel.
fn stand_in() -> OwnedFd {
    File::open("/dev/null").unwrap().into()
}

fn inode(fd: impl AsFd) -> (u64, u64) {
    let file = File::from(fd.as_fd().try_clone_to_owned().unwrap());
    let meta = file.metadata().unwrap();
    (meta.dev(), meta.ino())
}

#[test]
fn every_recorded_plane_lists_in_fence_fd_and_every_crtc_out_fence_ptr() {
    for soc in &SOCS {
        let props = parse_props(soc.props);
        assert_eq!(props.planes.len(), soc.planes, "{}", soc.name);
        assert_eq!(props.crtcs.len(), soc.crtcs, "{}", soc.name);
        let table = table(&props);
        for (id, _) in &props.planes {
            assert_eq!(
                table.plane_in_fence(PlaneId(*id)),
                Some(18),
                "{} plane {id}",
                soc.name
            );
        }
        for (id, _) in &props.crtcs {
            assert_eq!(
                table.output_out_fence(OutputId(*id)),
                Some(19),
                "{} crtc {id}",
                soc.name
            );
        }
        // The planes and the output the backend keeps are among them.
        let caps = caps(soc);
        assert_eq!(caps.outputs[0].id, OutputId(soc.output), "{}", soc.name);
        assert!(table.output_out_fence(caps.outputs[0].id).is_some());
        for plane in caps.planes.iter() {
            assert!(
                table.plane_in_fence(plane.id).is_some(),
                "{} kept plane {:?}",
                soc.name,
                plane.id
            );
        }
        // Unknown objects report no support.
        assert_eq!(table.plane_in_fence(PlaneId(1)), None);
        assert_eq!(table.output_out_fence(OutputId(1)), None);
    }
}

#[test]
fn a_frame_without_fences_adds_nothing_to_the_request() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let mut table = table(&parse_props(soc.props));
        for purpose in [Purpose::Check, Purpose::Commit] {
            let fences = table.in_fences(&frame, &plan, purpose).unwrap();
            assert!(fences.is_empty(), "{}", soc.name);
            assert!(fences.duplicates().is_empty());
            assert!(fences.buffers().is_empty());
        }
        // A fence on a buffer the frame does not show changes nothing.
        table.set_acquire_fence(BufferId(99), stand_in());
        let fences = table.in_fences(&frame, &plan, Purpose::Commit).unwrap();
        assert!(fences.is_empty(), "{}", soc.name);
    }
}

#[test]
fn a_fenced_buffer_sets_in_fence_fd_on_its_plane_at_commit() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let mut table = table(&parse_props(soc.props));
        let fence = stand_in();
        let raw = fence.as_raw_fd();
        assert!(table.set_acquire_fence(OVERLAY, fence).is_none());

        let fences = table.in_fences(&frame, &plan, Purpose::Commit).unwrap();
        let plane = plane_of(&plan, 1);
        assert_eq!(fences.properties().len(), 1, "{}", soc.name);
        let property = fences.properties()[0];
        assert_eq!(property.object, plane.0, "{}", soc.name);
        assert_eq!(property.property, 18);
        assert_eq!(property.value, raw as u64, "the backend's own descriptor");
        assert!(fences.duplicates().is_empty());
        assert_eq!(fences.buffers(), [OVERLAY]);
        // The background's plane is not fenced.
        assert!(fences
            .properties()
            .iter()
            .all(|p| p.object != plane_of(&plan, 0).0));
    }
}

#[test]
fn the_check_passes_a_duplicate_and_the_commit_keeps_the_fence() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let mut table = table(&parse_props(soc.props));
        let fence = stand_in();
        let raw = fence.as_raw_fd();
        let file = inode(&fence);
        table.set_acquire_fence(BACKGROUND, fence);

        let check = table.in_fences(&frame, &plan, Purpose::Check).unwrap();
        assert_eq!(check.properties().len(), 1, "{}", soc.name);
        assert_eq!(check.duplicates().len(), 1);
        let duplicate = &check.duplicates()[0];
        assert_eq!(check.properties()[0].value, duplicate.as_raw_fd() as u64);
        assert_ne!(duplicate.as_raw_fd(), raw, "a duplicate, not the fence");
        assert_eq!(inode(duplicate), file, "the same open file");
        assert_eq!(check.properties()[0].object, plane_of(&plan, 0).0);
        drop(check);

        // The fence is still there for the real commit.
        let stored = table.acquire_fence(BACKGROUND).expect("fence kept");
        assert_eq!(stored.as_raw_fd(), raw);
        let commit = table.in_fences(&frame, &plan, Purpose::Commit).unwrap();
        assert_eq!(commit.properties()[0].value, raw as u64);

        // After a successful commit the backend's copy is closed.
        table.committed(&commit);
        assert!(table.acquire_fence(BACKGROUND).is_none());
        assert!(table
            .in_fences(&frame, &plan, Purpose::Commit)
            .unwrap()
            .is_empty());
    }
}

#[test]
fn a_buffer_shown_twice_is_fenced_on_both_planes() {
    for soc in &SOCS {
        let caps = caps(soc);
        let size = caps.outputs[0].size;
        let [background, overlay] = layers(size);
        let mut second = overlay;
        second.destination = Rect::new(300, 64, 128, 128);
        second.z_order = 2;
        let layers = [background, overlay, second];
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let mut table = table(&parse_props(soc.props));
        table.set_acquire_fence(OVERLAY, stand_in());
        let check = table.in_fences(&frame, &plan, Purpose::Check).unwrap();
        let objects: Vec<u32> = check.properties().iter().map(|p| p.object).collect();
        assert_eq!(
            objects,
            [plane_of(&plan, 1).0, plane_of(&plan, 2).0],
            "{}",
            soc.name
        );
        assert_eq!(check.duplicates().len(), 2);
        assert_eq!(check.buffers(), [OVERLAY]);
    }
}

#[test]
fn a_fenced_buffer_on_a_plane_without_in_fence_fd_is_rejected() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let plane = plane_of(&plan, 1);
        let edited = without(soc.props, &format!("plane {}:", plane.0), IN_FENCE_FD);
        let mut table = table(&parse_props(&edited));
        assert_eq!(table.plane_in_fence(plane), None, "{}", soc.name);
        assert_eq!(table.plane_in_fence(plane_of(&plan, 0)), Some(18));

        // Unfenced, the edited topology works as before.
        assert!(table
            .in_fences(&frame, &plan, Purpose::Check)
            .unwrap()
            .is_empty());

        table.set_acquire_fence(OVERLAY, stand_in());
        for purpose in [Purpose::Check, Purpose::Commit] {
            assert_eq!(
                table.in_fences(&frame, &plan, purpose).unwrap_err(),
                BackendError::Rejected,
                "{} {purpose:?}",
                soc.name
            );
        }
        // Refused, not dropped: the fence is still attached.
        assert!(table.acquire_fence(OVERLAY).is_some());

        // A fence on the other layer only is fine.
        let overlay_fence = table.clear_acquire_fence(OVERLAY).unwrap();
        drop(overlay_fence);
        table.set_acquire_fence(BACKGROUND, stand_in());
        let fences = table.in_fences(&frame, &plan, Purpose::Commit).unwrap();
        assert_eq!(fences.properties().len(), 1);
    }
}

#[test]
fn out_fence_ptr_is_reported_only_where_listed_and_not_part_of_plane_fences() {
    for soc in &SOCS {
        let caps = caps(soc);
        let output = caps.outputs[0].id;
        let crtcs: Vec<u32> = parse_props(soc.props)
            .crtcs
            .iter()
            .map(|(id, _)| *id)
            .collect();
        let edited = without(soc.props, &format!("crtc {} ", output.0), OUT_FENCE_PTR);
        let props = parse_props(&edited);
        let mut table = table(&props);
        assert_eq!(table.output_out_fence(output), None, "{}", soc.name);
        for crtc in crtcs.iter().filter(|c| **c != output.0) {
            assert_eq!(table.output_out_fence(OutputId(*crtc)), Some(19));
        }

        // The plane fence properties touch planes only, whether or not the
        // CRTC lists the property. OUT_FENCE_PTR is not among them: it is
        // requested only on a real commit, for an output that opted in with
        // `DrmBackend::require_out_fence` and whose CRTC lists it.
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output,
            layers: &layers,
        };
        let mut listed = self::table(&parse_props(soc.props));
        for table in [&mut table, &mut listed] {
            table.set_acquire_fence(OVERLAY, stand_in());
            table.set_acquire_fence(BACKGROUND, stand_in());
            for purpose in [Purpose::Check, Purpose::Commit] {
                let fences = table.in_fences(&frame, &plan, purpose).unwrap();
                assert_eq!(fences.properties().len(), 2, "{}", soc.name);
                for property in fences.properties() {
                    assert!(!crtcs.contains(&property.object), "{}", soc.name);
                    assert_ne!(property.property, 19);
                }
            }
        }
    }
}

#[test]
fn replacing_and_clearing_a_fence() {
    let mut table = FenceTable::new();
    let first = stand_in();
    let first_raw = first.as_raw_fd();
    assert!(table.set_acquire_fence(OVERLAY, first).is_none());
    let replaced = table.set_acquire_fence(OVERLAY, stand_in()).unwrap();
    assert_eq!(replaced.as_raw_fd(), first_raw);
    assert!(table.clear_acquire_fence(OVERLAY).is_some());
    assert!(table.clear_acquire_fence(OVERLAY).is_none());
    assert!(table.acquire_fence(OVERLAY).is_none());
}

// ---------------------------------------------------------------------
// Engine-level: core readiness tokens backed by acquire fences.
//
// `DrmBackend` needs a device, so `Model` stands in for it on the host: it
// implements the core's backend hooks by delegating to the same
// `FenceTable` methods the backend delegates to, and builds the fence part
// of a request with `FenceTable::in_fences` as `check` and `commit` do. The
// kernel is modelled by `vsync`: a commit that carried an in-fence latches
// only after `signal`. Host results only; vkms covers the real ioctls
// (`tests/vkms_fence.rs`).

use composition_core::{
    BackendEvent, BufferState, DisplayBackend, DisplayEvent, Engine, Error, PresentError,
    ReadinessState, ReadyToken, SubmissionId,
};

struct Model {
    caps: Capabilities,
    table: FenceTable,
    pending: Option<(SubmissionId, bool)>,
    signalled: bool,
    events: Vec<BackendEvent>,
    /// `IN_FENCE_FD` properties of each commit: (plane, property id).
    commits: Vec<Vec<(u32, u32)>>,
    set_calls: usize,
    clear_calls: usize,
}

impl Model {
    fn new(caps: Capabilities, table: FenceTable) -> Self {
        Self {
            caps,
            table,
            pending: None,
            signalled: false,
            events: Vec::new(),
            commits: Vec::new(),
            set_calls: 0,
            clear_calls: 0,
        }
    }

    /// The fence the kernel waits on signals.
    fn signal(&mut self) {
        self.signalled = true;
    }

    /// A vertical blank: latches the pending commit unless it still waits.
    fn vsync(&mut self) {
        if let Some((submission, fenced)) = self.pending {
            if !fenced || self.signalled {
                self.pending = None;
                self.events.push(BackendEvent::Latched {
                    output: self.caps.outputs[0].id,
                    submission,
                });
            }
        }
    }
}

impl DisplayBackend for Model {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        *caps = self.caps;
    }

    fn check(&mut self, frame: &Frame<'_>, plan: &Plan) -> Result<(), BackendError> {
        self.table.in_fences(frame, plan, Purpose::Check).map(drop)
    }

    fn commit(
        &mut self,
        submission: SubmissionId,
        frame: &Frame<'_>,
        plan: &Plan,
    ) -> Result<(), BackendError> {
        let fences = self.table.in_fences(frame, plan, Purpose::Commit)?;
        self.commits.push(
            fences
                .properties()
                .iter()
                .map(|p| (p.object, p.property))
                .collect(),
        );
        self.pending = Some((submission, !fences.is_empty()));
        self.signalled = false;
        self.table.committed(&fences);
        Ok(())
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        (!self.events.is_empty()).then(|| self.events.remove(0))
    }

    fn waits_for_readiness(&self) -> bool {
        self.table.waits_for_readiness()
    }

    fn set_readiness(&mut self, buffer: BufferId, token: ReadyToken) -> Result<(), BackendError> {
        self.set_calls += 1;
        self.table.set_readiness(buffer, token)
    }

    fn clear_readiness(&mut self, buffer: BufferId) {
        self.clear_calls += 1;
        self.table.clear_readiness(buffer);
    }

    fn readiness_failed(&mut self, token: ReadyToken) {
        self.table.readiness_failed(token);
    }
}

fn engine(soc: &Soc, table: FenceTable) -> Engine<Model> {
    let caps = caps(soc);
    let size = caps.outputs[0].size;
    let mut engine = Engine::new(Model::new(caps, table));
    let info = |size, format| BufferInfo {
        size,
        format,
        modifier: Modifier::LINEAR,
    };
    engine
        .register_buffer(BACKGROUND, info(size, PixelFormat::XRGB8888))
        .unwrap();
    engine
        .register_buffer(OVERLAY, info(Size::new(128, 128), PixelFormat::ARGB8888))
        .unwrap();
    engine
}

fn present(engine: &mut Engine<Model>) -> Result<SubmissionId, Error> {
    let layers = layers(engine.capabilities().outputs[0].size);
    let output = engine.capabilities().outputs[0].id;
    engine.present(&Frame {
        output,
        layers: &layers,
    })
}

fn drain(engine: &mut Engine<Model>) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

#[test]
fn engine_commits_a_pending_buffer_with_in_fence_fd_and_latches_after_the_signal() {
    for soc in &SOCS {
        let mut engine = engine(soc, table(&parse_props(soc.props)));
        assert!(engine.backend().waits_for_readiness(), "{}", soc.name);
        engine.finish_write(BACKGROUND).unwrap();
        let token = engine.backend_mut().table.import_fence(stand_in());
        engine.finish_write_pending(OVERLAY, token).unwrap();
        assert_eq!(engine.buffer_state(OVERLAY), Some(BufferState::Ready));
        assert_eq!(
            engine.readiness(OVERLAY),
            Some(ReadinessState::Pending(token))
        );

        let submission = present(&mut engine).expect(soc.name);
        let model = engine.backend();
        assert!(model.set_calls >= 2, "before the check and the commit");
        assert_eq!(model.commits.len(), 1);
        assert_eq!(model.commits[0].len(), 1, "{}", soc.name);
        assert_eq!(model.commits[0][0].1, 18, "IN_FENCE_FD");

        // The kernel holds the flip: nothing latches, nothing is reported.
        engine.backend_mut().vsync();
        assert!(drain(&mut engine).is_empty(), "{}", soc.name);

        // The producer's fence signals: the engine clears the wait, and the
        // flip happens.
        engine.backend_mut().signal();
        assert_eq!(engine.readiness_signalled(token), 1);
        assert_eq!(engine.backend().clear_calls, 1);
        assert!(!engine.backend().table.knows_token(token));
        assert!(engine.backend().table.acquire_fence(OVERLAY).is_none());
        engine.backend_mut().vsync();
        let output = engine.capabilities().outputs[0].id;
        assert!(drain(&mut engine).contains(&DisplayEvent::Presented { output, submission }));
        assert_eq!(engine.readiness(OVERLAY), None);
    }
}

#[test]
fn engine_refuses_a_pending_buffer_where_no_plane_lists_in_fence_fd() {
    for soc in &SOCS {
        let mut stripped = table(&parse_props(soc.props));
        for (id, _) in &parse_props(soc.props).planes {
            stripped.set_plane(PlaneId(*id), None);
        }
        let mut engine = engine(soc, stripped);
        assert!(!engine.backend().waits_for_readiness(), "{}", soc.name);
        engine.finish_write(BACKGROUND).unwrap();
        let token = engine.backend_mut().table.import_fence(stand_in());
        engine.finish_write_pending(OVERLAY, token).unwrap();
        assert_eq!(
            present(&mut engine),
            Err(Error::Present(PresentError::BufferNotReady(OVERLAY))),
            "{}",
            soc.name
        );
        let model = engine.backend();
        assert_eq!((model.set_calls, model.commits.len()), (0, 0));
    }
}

#[test]
fn engine_never_commits_a_fence_on_a_plane_without_in_fence_fd() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let overlay_plane = plane_of(&planned(&caps, &layers), 1);
        let mut edited = table(&parse_props(soc.props));
        edited.set_plane(overlay_plane, None);
        let mut engine = engine(soc, edited);
        assert!(engine.backend().waits_for_readiness());
        engine.finish_write(BACKGROUND).unwrap();
        let token = engine.backend_mut().table.import_fence(stand_in());
        engine.finish_write_pending(OVERLAY, token).unwrap();
        // Either refused, or planned onto a plane that has the property.
        if present(&mut engine).is_ok() {
            let commit = &engine.backend().commits[0];
            assert_eq!(commit.len(), 1, "{}", soc.name);
            assert_ne!(commit[0].0, overlay_plane.0, "{}", soc.name);
        } else {
            assert!(engine.backend().commits.is_empty());
        }
    }
}

#[test]
fn an_unknown_token_is_rejected_by_the_backend_and_the_frame_is_refused() {
    for soc in &SOCS {
        let mut engine = engine(soc, table(&parse_props(soc.props)));
        let unknown = ReadyToken(4242);
        assert_eq!(
            engine.backend_mut().set_readiness(OVERLAY, unknown),
            Err(BackendError::Rejected)
        );
        engine.finish_write(BACKGROUND).unwrap();
        engine.finish_write_pending(OVERLAY, unknown).unwrap();
        assert!(present(&mut engine).is_err(), "{}", soc.name);
        assert!(engine.backend().commits.is_empty());
    }
}

#[test]
fn a_failed_token_drops_the_submission_and_closes_the_fence() {
    for soc in &SOCS {
        let mut engine = engine(soc, table(&parse_props(soc.props)));
        engine.finish_write(BACKGROUND).unwrap();
        let token = engine.backend_mut().table.import_fence(stand_in());
        engine.finish_write_pending(OVERLAY, token).unwrap();
        let submission = present(&mut engine).expect(soc.name);
        assert_eq!(engine.readiness_failed(token), Ok(1));
        assert!(!engine.backend().table.knows_token(token));
        assert!(engine.backend().table.acquire_fence(OVERLAY).is_none());
        let events = drain(&mut engine);
        let output = engine.capabilities().outputs[0].id;
        assert!(
            events.contains(&DisplayEvent::Dropped { output, submission }),
            "{}: {events:?}",
            soc.name
        );
        // Not shown again until written again.
        assert_eq!(
            engine.readiness(OVERLAY),
            Some(ReadinessState::Failed(token))
        );
        assert_eq!(
            present(&mut engine),
            Err(Error::Present(PresentError::BufferNotReady(OVERLAY)))
        );
    }
}

#[test]
fn engine_frames_without_tokens_are_unchanged() {
    for soc in &SOCS {
        let mut engine = engine(soc, table(&parse_props(soc.props)));
        // Not ready until finished, with or without fences in the topology.
        assert!(matches!(
            present(&mut engine),
            Err(Error::Present(PresentError::BufferNotReady(_)))
        ));
        engine.finish_write(BACKGROUND).unwrap();
        engine.finish_write(OVERLAY).unwrap();
        let submission = present(&mut engine).expect(soc.name);
        let model = engine.backend();
        assert_eq!(model.set_calls, 0, "{}", soc.name);
        assert_eq!(model.commits, [Vec::new()], "no fence properties");
        engine.backend_mut().vsync();
        let output = engine.capabilities().outputs[0].id;
        assert_eq!(
            drain(&mut engine),
            [DisplayEvent::Presented { output, submission }]
        );
    }
}

#[test]
fn clearing_one_buffer_keeps_other_tokens() {
    let mut table = FenceTable::new();
    let first = table.import_fence(stand_in());
    let second = table.import_fence(stand_in());
    assert_ne!(first, second);
    table.set_readiness(BACKGROUND, first).unwrap();
    table.set_readiness(OVERLAY, second).unwrap();
    table.clear_readiness(BACKGROUND);
    assert!(!table.knows_token(first));
    assert!(table.knows_token(second));
    assert!(table.acquire_fence(OVERLAY).is_some());
    // Re-binding after a commit consumed the buffer's fence works.
    table.clear_acquire_fence(OVERLAY);
    table.set_readiness(OVERLAY, second).unwrap();
    assert!(table.acquire_fence(OVERLAY).is_some());
}
