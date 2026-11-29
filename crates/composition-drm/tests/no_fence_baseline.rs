//! Baseline: a commit without fences carries no fence properties.
//!
//! `DrmBackend::request` is private and needs an opened device, so the
//! property list of a commit is not observable without one. What is public is
//! the part that decides which fence properties a request gets:
//! [`FenceTable::in_fences`] returns every `IN_FENCE_FD` value a planned frame
//! adds, for the check and for the commit. `OUT_FENCE_PTR` is discovered but
//! never requested (`composition_drm::fence` docs); the backend's `lib.rs`
//! must not use it, which is checked on its source.
//!
//! Every recorded topology (BCM2711, BCM2712, RK3588) lists `IN_FENCE_FD` on
//! its planes and `OUT_FENCE_PTR` on its CRTCs, so that the absence of fence
//! properties is not a lack of driver support. Host evidence only: nothing
//! here ran on vkms or on a device.

mod common;

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BufferId, BufferInfo, Frame, Layer, Modifier, OutputId, PixelFormat, PlaneId, Rect, Size,
};
use composition_drm::fence::{property_id, FenceTable, Purpose, IN_FENCE_FD, OUT_FENCE_PTR};

const TOPOLOGIES: [(&str, &str, &str); 3] = [
    (
        "bcm2711",
        include_str!("data/bcm2711/props-2026-11-27.txt"),
        include_str!("data/bcm2711/probe-raw-2026-11-27.txt"),
    ),
    (
        "bcm2712",
        include_str!("data/bcm2712/props-2026-11-27.txt"),
        include_str!("data/bcm2712/probe-raw-2026-11-27.txt"),
    ),
    (
        "rk3588",
        include_str!("data/rk3588/props-2026-11-27.txt"),
        include_str!("data/rk3588/probe-raw-2026-11-27.txt"),
    ),
];

type Ids = Vec<(u32, Option<u32>)>;

/// `(plane id, IN_FENCE_FD id)` and `(crtc id, OUT_FENCE_PTR id)` of a dump.
fn fence_ids(dump: &str) -> (Ids, Ids) {
    let (mut planes, mut crtcs) = (Vec::new(), Vec::new());
    let mut props: Vec<(&str, u32)> = Vec::new();
    let mut open: Option<(bool, u32)> = None;
    let mut flush = |open: &mut Option<(bool, u32)>, props: &mut Vec<(&str, u32)>| {
        if let Some((is_plane, id)) = open.take() {
            if is_plane {
                planes.push((id, property_id(props.iter().copied(), IN_FENCE_FD)));
            } else {
                crtcs.push((id, property_id(props.iter().copied(), OUT_FENCE_PTR)));
            }
        }
        props.clear();
    };
    for line in dump.lines() {
        if line.starts_with(' ') {
            if let Some((name, rest)) = line.trim().split_once(" (id ") {
                if let Some((id, _)) = rest.split_once("):") {
                    props.push((name, id.parse().unwrap()));
                }
            }
            continue;
        }
        flush(&mut open, &mut props);
        if let Some(rest) = line.strip_prefix("plane ") {
            open = Some((true, rest.split(':').next().unwrap().parse().unwrap()));
        } else if let Some(rest) = line.strip_prefix("crtc ") {
            open = Some((false, rest.split(' ').next().unwrap().parse().unwrap()));
        }
    }
    flush(&mut open, &mut props);
    (planes, crtcs)
}

struct Buffers(Size);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        let (size, format) = match buffer {
            BufferId(1) => (self.0, PixelFormat::XRGB8888),
            BufferId(2) => (Size::new(128, 128), PixelFormat::ARGB8888),
            _ => return None,
        };
        Some(BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        })
    }
}

#[test]
fn a_frame_without_fences_sets_no_in_fence_fd_on_any_recorded_topology() {
    for (name, props, probe) in TOPOLOGIES {
        let (planes, crtcs) = fence_ids(props);
        assert!(!planes.is_empty() && !crtcs.is_empty(), "{name}: parsed");
        // The driver supports both properties everywhere.
        assert!(
            planes.iter().all(|(_, p)| p.is_some()),
            "{name}: IN_FENCE_FD"
        );
        assert!(
            crtcs.iter().all(|(_, p)| p.is_some()),
            "{name}: OUT_FENCE_PTR"
        );

        // The table the backend builds at creation, with no fence attached.
        let mut table = FenceTable::new();
        for (id, prop) in &planes {
            table.set_plane(PlaneId(*id), *prop);
        }
        for (id, prop) in &crtcs {
            table.set_output(OutputId(*id), *prop);
        }

        let caps = recorded::load(probe).expect(name).caps;
        let output = caps.outputs[0];
        let size = output.size;
        let mut overlay = Layer::new(
            BufferId(2),
            Rect::new(0, 0, 128, 128),
            Rect::new(64, 64, 128, 128),
            1,
        );
        overlay.blend = composition_core::BlendMode::Premultiplied;
        let layers = [
            Layer::new(
                BufferId(1),
                Rect::new(0, 0, size.width, size.height),
                Rect::new(0, 0, size.width, size.height),
                0,
            ),
            overlay,
        ];
        let frame = Frame {
            output: output.id,
            layers: &layers,
        };
        let planned = plan(&frame, &caps, &Buffers(size)).expect("frame plans");
        assert!(!planned.assignments().is_empty(), "{name}: planes assigned");

        for purpose in [Purpose::Check, Purpose::Commit] {
            let fences = table.in_fences(&frame, &planned, purpose).unwrap();
            assert!(fences.is_empty(), "{name} {purpose:?}: no IN_FENCE_FD");
            assert!(fences.properties().is_empty(), "{name} {purpose:?}");
            assert!(fences.duplicates().is_empty(), "{name} {purpose:?}");
        }
    }
}

#[test]
fn the_backend_requests_no_out_fence_ptr() {
    let lib = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs"),
    )
    .unwrap();
    for (n, line) in lib.lines().enumerate() {
        let code = line.split("//").next().unwrap();
        assert!(
            !code.contains("OUT_FENCE_PTR") && !code.contains("output_out_fence("),
            "lib.rs:{}: OUT_FENCE_PTR appears in code",
            n + 1
        );
    }
}
