// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! Fence properties on the first (modeset) commit of an output, on the
//! recorded BCM2711, BCM2712 and RK3588 topologies (`docs/sync-fences.md`
//! §3.2).
//!
//! Host tests only: nothing here reaches a kernel and none of it is a
//! hardware or vkms result. The modeset decision (`!output.modeset_done`,
//! `ALLOW_MODESET` instead of `NONBLOCK` in `DrmBackend::commit`) lives in
//! the device-bound `DrmBackend`, which cannot be built from a recording.
//! What can be shown on the host is the part that is shared with it:
//! `FenceTable::in_fences`, which `commit` and `check` call with a
//! `Purpose` and which has **no modeset input**. So these tests record
//! that the fence properties of a first commit are exactly those of any
//! later commit, and that the table only ever produces plane
//! `IN_FENCE_FD` values.
//!
//! Recorded behaviour that differs from `docs/sync-fences.md` §3.2:
//!
//! - §3.2 says the backend may set the CRTC's `OUT_FENCE_PTR`. It does,
//!   but not through `InFences`, which holds plane properties only
//!   (`src/fence.rs`, "`OUT_FENCE_PTR` is requested on real commits where
//!   the CRTC lists it"). The request is built by `OutFences::request`
//!   (`src/outfence.rs`): on a real commit for a CRTC that lists the
//!   property, whether or not the caller called
//!   `DrmBackend::require_out_fence` (that only makes a CRTC without the
//!   property a refusal). Whether the commit is a modeset is not an input
//!   either. The test
//!   `in_fences_never_carry_out_fence_ptr_and_out_fences_request_it_on_a_modeset_commit`
//!   pins both halves.
//! - §3.2 says `check` returns `Rejected` for a fenced buffer on a plane
//!   without `IN_FENCE_FD`; that holds, also for the modeset frame.
//!
//! Fixture data is the same as in `fence_recorded.rs` (recorded
//! 2026-11-27): every plane lists `IN_FENCE_FD (id 18)`, every CRTC
//! `OUT_FENCE_PTR (id 19)`.

mod common;

use std::fs::File;
use std::os::fd::{AsRawFd, OwnedFd};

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
}

const SOCS: [Soc; 3] = [
    Soc {
        name: "BCM2711",
        props: include_str!("data/bcm2711/props-2026-11-27.txt"),
        probe: include_str!("data/bcm2711/probe-raw-2026-11-27.txt"),
    },
    Soc {
        name: "BCM2712",
        props: include_str!("data/bcm2712/props-2026-11-27.txt"),
        probe: include_str!("data/bcm2712/probe-raw-2026-11-27.txt"),
    },
    Soc {
        name: "RK3588",
        props: include_str!("data/rk3588/props-2026-11-27.txt"),
        probe: include_str!("data/rk3588/probe-raw-2026-11-27.txt"),
    },
];

type Named = Vec<(String, u32)>;
type Objects = Vec<(u32, Named)>;

/// `plane N:` and `crtc N` blocks of a `props` dump with `(name, id)`
/// properties; connectors are skipped.
fn parse(text: &str) -> (Objects, Objects) {
    let (mut planes, mut crtcs): (Objects, Objects) = (vec![], vec![]);
    let mut current = 0u8; // 0 other, 1 plane, 2 crtc
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("plane ") {
            planes.push((rest.split(':').next().unwrap().parse().unwrap(), vec![]));
            current = 1;
        } else if let Some(rest) = line.strip_prefix("crtc ") {
            crtcs.push((rest.split(' ').next().unwrap().parse().unwrap(), vec![]));
            current = 2;
        } else if !line.starts_with(' ') {
            current = 0;
        } else if let Some((name, rest)) = line.trim().split_once(" (id ") {
            let Some((id, _)) = rest.split_once("):") else {
                continue;
            };
            let entry = (name.to_string(), id.parse().unwrap());
            match current {
                1 => planes.last_mut().unwrap().1.push(entry),
                2 => crtcs.last_mut().unwrap().1.push(entry),
                _ => {}
            }
        }
    }
    (planes, crtcs)
}

/// The fence table the backend builds at discovery; `without_in_fence`
/// lists planes whose `IN_FENCE_FD` is dropped from the dump.
fn table(soc: &Soc, without_in_fence: &[PlaneId]) -> FenceTable {
    let (planes, crtcs) = parse(soc.props);
    let find = |list: &Named, name| property_id(list.iter().map(|(n, i)| (n.as_str(), *i)), name);
    let mut table = FenceTable::new();
    for (id, list) in &planes {
        let id = PlaneId(*id);
        let prop = if without_in_fence.contains(&id) {
            None
        } else {
            find(list, IN_FENCE_FD)
        };
        table.set_plane(id, prop);
    }
    for (id, list) in &crtcs {
        table.set_output(OutputId(*id), find(list, OUT_FENCE_PTR));
    }
    table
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

fn plane_of(plan: &Plan, layer: usize) -> PlaneId {
    plan.assignments()
        .iter()
        .find(|a| a.layer == layer)
        .expect("layer assigned")
        .plane
}

fn stand_in() -> OwnedFd {
    File::open("/dev/null").unwrap().into()
}

/// The first frame of output 0: what `DrmBackend::commit` would send with
/// `ALLOW_MODESET` because the output has not had a modeset yet.
struct First {
    caps: Capabilities,
    layers: [Layer; 2],
    plan: Plan,
}

impl First {
    fn new(soc: &Soc) -> Self {
        let caps = recorded::load(soc.probe).expect(soc.name).caps;
        let layers = layers(caps.outputs[0].size);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let plan = plan(&frame, &caps, &Buffers(caps.outputs[0].size)).expect("two layers plan");
        First { caps, layers, plan }
    }

    fn frame(&self) -> Frame<'_> {
        Frame {
            output: self.caps.outputs[0].id,
            layers: &self.layers,
        }
    }
}

#[test]
fn a_first_commit_with_an_acquire_fence_sets_in_fence_fd_on_that_plane() {
    for soc in &SOCS {
        let first = First::new(soc);
        let mut table = table(soc, &[]);
        let fence = stand_in();
        let raw = fence.as_raw_fd();
        table.set_acquire_fence(OVERLAY, fence);

        let fences = table
            .in_fences(&first.frame(), &first.plan, Purpose::Commit)
            .unwrap();
        assert_eq!(fences.properties().len(), 1, "{}", soc.name);
        let p = fences.properties()[0];
        assert_eq!(p.object, plane_of(&first.plan, 1).0, "{}", soc.name);
        assert_eq!(p.property, 18, "{}", soc.name);
        assert_eq!(p.value, raw as u64, "{}", soc.name);
        assert_eq!(fences.buffers(), [OVERLAY]);

        // The same frame as a TEST_ONLY|ALLOW_MODESET check (what `check`
        // sends before the first commit): same plane and property, a
        // duplicate descriptor, and the backend keeps its own.
        let check = table
            .in_fences(&first.frame(), &first.plan, Purpose::Check)
            .unwrap();
        assert_eq!(check.properties().len(), 1);
        assert_eq!(check.properties()[0].object, p.object);
        assert_eq!(check.properties()[0].property, 18);
        assert_ne!(check.properties()[0].value, p.value, "a duplicate");
        assert_eq!(check.duplicates().len(), 1);
        assert!(table.acquire_fence(OVERLAY).is_some());
    }
}

#[test]
fn a_modeset_without_fences_carries_no_fence_property() {
    for soc in &SOCS {
        let first = First::new(soc);
        let mut table = table(soc, &[]);
        for purpose in [Purpose::Check, Purpose::Commit] {
            let fences = table
                .in_fences(&first.frame(), &first.plan, purpose)
                .unwrap();
            assert!(fences.is_empty(), "{}", soc.name);
            assert!(fences.buffers().is_empty());
            assert!(fences.duplicates().is_empty());
        }
        // Support alone adds nothing: IN_FENCE_FD and OUT_FENCE_PTR are
        // listed on every recorded plane and CRTC, and adds nothing to `in_fences`.
        assert!(table.plane_in_fence(plane_of(&first.plan, 0)).is_some());
        assert!(table.output_out_fence(first.caps.outputs[0].id).is_some());
        // A fence on a buffer that is not in the frame changes nothing.
        table.set_acquire_fence(BufferId(99), stand_in());
        let fences = table
            .in_fences(&first.frame(), &first.plan, Purpose::Commit)
            .unwrap();
        assert!(fences.is_empty(), "{}", soc.name);
    }
}

#[test]
fn in_fences_never_carry_out_fence_ptr_and_out_fences_request_it_on_a_modeset_commit() {
    // `FenceTable::in_fences` produces `IN_FENCE_FD` only; the CRTC's
    // `OUT_FENCE_PTR` comes from `OutFences::request`, on a commit only.
    for soc in &SOCS {
        let first = First::new(soc);
        let mut table = table(soc, &[]);
        let crtc = first.caps.outputs[0].id;
        let out_fence = table.output_out_fence(crtc).expect("recorded support");
        assert_eq!(out_fence, 19, "{}", soc.name);
        table.set_acquire_fence(BACKGROUND, stand_in());
        table.set_acquire_fence(OVERLAY, stand_in());
        for purpose in [Purpose::Check, Purpose::Commit] {
            let fences = table
                .in_fences(&first.frame(), &first.plan, purpose)
                .unwrap();
            assert_eq!(fences.properties().len(), 2, "{}", soc.name);
            for p in fences.properties() {
                assert_eq!(p.property, 18, "only IN_FENCE_FD, {}", soc.name);
                assert_ne!(p.object, crtc.0, "no property on the CRTC");
                assert_ne!(p.property, out_fence);
            }
        }
        // The out-fence half: one entry on the CRTC for a real commit
        // (the modeset commit is one), none for a check.
        let out_fences = composition_drm::outfence::OutFences::new();
        let commit = out_fences
            .request(&table, crtc, Purpose::Commit)
            .unwrap()
            .expect("CRTC lists OUT_FENCE_PTR");
        let p = commit.property();
        assert_eq!((p.object, p.property), (crtc.0, out_fence), "{}", soc.name);
        assert!(out_fences
            .request(&table, crtc, Purpose::Check)
            .unwrap()
            .is_none());
    }
}

#[test]
fn a_fenced_buffer_on_a_plane_without_in_fence_fd_refuses_the_modeset_frame() {
    for soc in &SOCS {
        let first = First::new(soc);
        let plane = plane_of(&first.plan, 1);
        let mut table = table(soc, &[plane]);
        table.set_acquire_fence(OVERLAY, stand_in());
        for purpose in [Purpose::Check, Purpose::Commit] {
            let error = table
                .in_fences(&first.frame(), &first.plan, purpose)
                .unwrap_err();
            assert_eq!(error, BackendError::Rejected, "{}", soc.name);
        }
        // The fence is kept, not dropped.
        assert!(table.acquire_fence(OVERLAY).is_some());
        // Without the fence the frame passes.
        table.clear_acquire_fence(OVERLAY);
        assert!(table
            .in_fences(&first.frame(), &first.plan, Purpose::Commit)
            .unwrap()
            .is_empty());
    }
}

#[test]
fn the_fence_applies_to_the_modeset_commit_only() {
    for soc in &SOCS {
        let first = First::new(soc);
        let mut table = table(soc, &[]);
        table.set_acquire_fence(OVERLAY, stand_in());

        // A failed first commit keeps the fence, so the retry (still a
        // modeset) is fenced as well.
        let _failed = table
            .in_fences(&first.frame(), &first.plan, Purpose::Commit)
            .unwrap();
        let retry = table
            .in_fences(&first.frame(), &first.plan, Purpose::Commit)
            .unwrap();
        assert_eq!(retry.properties().len(), 1, "{}", soc.name);

        // A successful first commit closes it: the next frame, a page
        // flip, carries nothing unless a new fence is attached.
        table.committed(&retry);
        assert!(table.acquire_fence(OVERLAY).is_none());
        let flip = table
            .in_fences(&first.frame(), &first.plan, Purpose::Commit)
            .unwrap();
        assert!(flip.is_empty(), "{}", soc.name);
    }
}
