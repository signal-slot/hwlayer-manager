// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! What a `DRM_MODE_ATOMIC_TEST_ONLY` commit carries when fences are in
//! play, on the recorded BCM2711, BCM2712 and RK3588 topologies
//! (`docs/sync-fences.md` §3.2).
//!
//! The planner probes plane assignments with `DrmBackend::check`, which
//! builds its request through `FenceTable::in_fences(.., Purpose::Check)`
//! (`src/lib.rs`, `src/fence.rs`). The table is what these tests drive, on
//! the same recorded `props` and `probe --raw` dumps as `fence_recorded.rs`
//! (host tests only; no kernel, no vkms, nothing about hardware).
//!
//! Pinned down, as the code behaves today:
//!
//! 1. A TEST_ONLY request does **not** request `OUT_FENCE_PTR`, on any
//!    CRTC, listed or not. (The backend requests it for no commit at all,
//!    see the `fence` module docs.)
//! 2. A TEST_ONLY request **does** carry `IN_FENCE_FD` for every fenced
//!    buffer it shows, so that the kernel validates the descriptor and the
//!    plane's support for it. The value is a duplicate of the backend's
//!    descriptor, never the descriptor itself.
//! 3. A check leaks no descriptor and consumes no fence: the duplicates
//!    close when the request is dropped, also after an error, and the
//!    attached fence stays for the real commit.
//!
//! Why this is right:
//!
//! - A probe must have no side effects. A request for `OUT_FENCE_PTR` makes
//!   the kernel write a new descriptor number into caller memory; a probe
//!   has no use for a completion fence (nothing is scanned out), and a
//!   descriptor created by a probe is one more thing to close. Not
//!   requesting it on probes keeps probes free of descriptors by
//!   construction. (How the kernel treats `OUT_FENCE_PTR` in a TEST_ONLY
//!   commit is not asserted here; it was not read for this test.)
//! - `IN_FENCE_FD` on a probe is wanted: a plane that cannot take a fence,
//!   or a descriptor that is not a `sync_file`, should fail the probe, not
//!   the real commit after the planner has settled on the assignment.
//! - The duplicate keeps the backend's descriptor out of the request, so
//!   that the later real commit still has it (the backend closes its own
//!   copy after a successful commit only). A probe never retires a fence.
//!
//! Descriptor leaks are detected without looking at descriptor numbers
//! (other tests run in the same process): the stand-in fence is one end of
//! a Unix socket pair, and the peer sees end-of-file only once every
//! duplicate of that end is closed.

mod common;

use std::io::Read;
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::time::Duration;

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

/// `(planes, crtcs)` of a `props` dump with their `(name, id)` properties.
fn parse_props(text: &str) -> (Objects, Objects) {
    enum Block {
        Plane,
        Crtc,
        Other,
    }
    let (mut planes, mut crtcs): (Objects, Objects) = (vec![], vec![]);
    let mut block = Block::Other;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("plane ") {
            planes.push((rest.split(':').next().unwrap().parse().unwrap(), vec![]));
            block = Block::Plane;
        } else if let Some(rest) = line.strip_prefix("crtc ") {
            crtcs.push((rest.split(' ').next().unwrap().parse().unwrap(), vec![]));
            block = Block::Crtc;
        } else if !line.starts_with(' ') {
            block = Block::Other;
        } else if let Some((name, rest)) = line.trim().split_once(" (id ") {
            let Some((id, _)) = rest.split_once("):") else {
                continue;
            };
            let entry = (name.to_string(), id.parse().unwrap());
            match block {
                Block::Plane => planes.last_mut().unwrap().1.push(entry),
                Block::Crtc => crtcs.last_mut().unwrap().1.push(entry),
                Block::Other => {}
            }
        }
    }
    (planes, crtcs)
}

/// The fence table the backend would build from the dump. `no_in_fence`
/// names planes that are made to lack `IN_FENCE_FD`.
fn table(soc: &Soc, no_in_fence: &[PlaneId]) -> FenceTable {
    let lookup =
        |list: &Named, name| property_id(list.iter().map(|(n, id)| (n.as_str(), *id)), name);
    let (planes, crtcs) = parse_props(soc.props);
    let mut table = FenceTable::new();
    for (id, list) in &planes {
        let found = lookup(list, IN_FENCE_FD).filter(|_| !no_in_fence.contains(&PlaneId(*id)));
        table.set_plane(PlaneId(*id), found);
    }
    for (id, list) in &crtcs {
        table.set_output(OutputId(*id), lookup(list, OUT_FENCE_PTR));
    }
    table
}

fn crtc_ids(soc: &Soc) -> Vec<u32> {
    parse_props(soc.props).1.iter().map(|(id, _)| *id).collect()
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

fn caps(soc: &Soc) -> Capabilities {
    recorded::load(soc.probe).expect(soc.name).caps
}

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

/// A stand-in `sync_file`: one end of a socket pair, and the other end.
fn fence() -> (OwnedFd, UnixStream) {
    let (ours, peer) = UnixStream::pair().unwrap();
    peer.set_read_timeout(Some(Duration::from_millis(50)))
        .unwrap();
    (ours.into(), peer)
}

/// Whether every descriptor of the fence's end is closed.
fn all_closed(mut peer: &UnixStream) -> bool {
    matches!(peer.read(&mut [0u8; 1]), Ok(0))
}

#[test]
fn a_test_only_request_never_requests_out_fence_ptr() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let crtcs = crtc_ids(soc);
        let mut table = table(soc, &[]);
        // Every CRTC lists OUT_FENCE_PTR here, so support is not the reason.
        assert!(crtcs
            .iter()
            .all(|c| table.output_out_fence(OutputId(*c)).is_some()));

        // Unfenced: the probe carries no fence property of any kind.
        let probe = table.in_fences(&frame, &plan, Purpose::Check).unwrap();
        assert!(probe.is_empty(), "{}", soc.name);

        // Fenced: IN_FENCE_FD on planes only, never a CRTC property.
        let (a, _a) = fence();
        let (b, _b) = fence();
        table.set_acquire_fence(BACKGROUND, a);
        table.set_acquire_fence(OVERLAY, b);
        let probe = table.in_fences(&frame, &plan, Purpose::Check).unwrap();
        assert_eq!(probe.properties().len(), 2, "{}", soc.name);
        for property in probe.properties() {
            assert!(!crtcs.contains(&property.object), "{}", soc.name);
            assert_ne!(property.property, 19, "OUT_FENCE_PTR");
            assert_eq!(property.property, 18, "IN_FENCE_FD");
        }
    }
}

#[test]
fn a_test_only_request_carries_in_fence_fd_as_a_duplicate() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let mut table = table(soc, &[]);
        let (owned, _peer) = fence();
        let raw = owned.as_raw_fd();
        table.set_acquire_fence(OVERLAY, owned);

        let probe = table.in_fences(&frame, &plan, Purpose::Check).unwrap();
        assert_eq!(probe.properties().len(), 1, "{}", soc.name);
        let property = probe.properties()[0];
        assert_eq!(property.object, plane_of(&plan, 1).0, "{}", soc.name);
        assert_eq!(property.property, 18);
        assert_ne!(property.value, raw as u64, "not the backend's descriptor");
        assert_eq!(probe.duplicates().len(), 1);
        assert_eq!(property.value, probe.duplicates()[0].as_raw_fd() as u64);
        assert_eq!(probe.buffers(), [OVERLAY]);
    }
}

#[test]
fn a_test_only_request_is_refused_before_the_kernel_without_in_fence_fd() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let mut table = table(soc, &[plane_of(&plan, 1)]);
        let (owned, _peer) = fence();
        table.set_acquire_fence(OVERLAY, owned);
        assert_eq!(
            table.in_fences(&frame, &plan, Purpose::Check).unwrap_err(),
            BackendError::Rejected,
            "{}",
            soc.name
        );
        assert!(
            table.acquire_fence(OVERLAY).is_some(),
            "refused, not dropped"
        );
    }
}

#[test]
fn test_only_requests_leak_no_descriptor_and_consume_no_fence() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let mut table = table(soc, &[]);
        let (owned, peer) = fence();
        table.set_acquire_fence(BACKGROUND, owned);

        // The planner probes many assignments; none may keep a descriptor.
        for _ in 0..64 {
            let probe = table.in_fences(&frame, &plan, Purpose::Check).unwrap();
            assert_eq!(probe.duplicates().len(), 1);
            drop(probe);
        }
        // The fence itself is untouched and still open: no end-of-file.
        assert!(table.acquire_fence(BACKGROUND).is_some(), "{}", soc.name);
        assert!(!all_closed(&peer), "{}: fence closed by a probe", soc.name);
        // Dropping the backend's own copy closes the last descriptor.
        drop(table.clear_acquire_fence(BACKGROUND));
        assert!(
            all_closed(&peer),
            "{}: a probe leaked a duplicate",
            soc.name
        );
    }
}

#[test]
fn a_refused_test_only_request_leaks_no_descriptor() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        // The background plane takes a fence (a duplicate is made for it)
        // and the overlay plane does not: the request fails half way.
        let mut table = table(soc, &[plane_of(&plan, 1)]);
        let (a, peer_a) = fence();
        let (b, peer_b) = fence();
        table.set_acquire_fence(BACKGROUND, a);
        table.set_acquire_fence(OVERLAY, b);
        for _ in 0..16 {
            assert_eq!(
                table.in_fences(&frame, &plan, Purpose::Check).unwrap_err(),
                BackendError::Rejected
            );
        }
        drop(table.clear_acquire_fence(BACKGROUND));
        drop(table.clear_acquire_fence(OVERLAY));
        assert!(all_closed(&peer_a), "{}", soc.name);
        assert!(all_closed(&peer_b), "{}", soc.name);
    }
}

#[test]
fn a_probe_does_not_retire_the_fence_a_commit_then_uses() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let mut table = table(soc, &[]);
        let (owned, _peer) = fence();
        let raw = owned.as_raw_fd();
        table.set_acquire_fence(OVERLAY, owned);
        drop(table.in_fences(&frame, &plan, Purpose::Check).unwrap());
        let commit = table.in_fences(&frame, &plan, Purpose::Commit).unwrap();
        assert_eq!(commit.properties()[0].value, raw as u64, "{}", soc.name);
        assert!(commit.duplicates().is_empty());
    }
}
