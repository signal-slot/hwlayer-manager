// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! Fenced frames on partial fence support, on the recorded BCM2711,
//! BCM2712 and RK3588 topologies (`docs/sync-fences.md` §3.2).
//!
//! Host tests only: nothing here reaches a kernel, and none of it is a
//! hardware or vkms result. The recorded `props` dumps are parsed and then
//! changed in memory (the files under `tests/data` are never edited).
//!
//! Cases:
//! - **(a) No atomic modesetting: not modelled, skipped.** `DrmBackend`
//!   has no legacy or non-atomic mode. Its constructor enables
//!   `ClientCapability::Atomic` with `?`, so a driver without atomic
//!   support fails the construction and no frame is ever built. There is no
//!   fenced-frame behaviour to pin down for it.
//! - **(b) `IN_FENCE_FD` on some planes only:** a fence on a supporting
//!   plane is set; a fence on a plane without the property is
//!   `BackendError::Rejected` for check and commit, and the whole frame is
//!   refused with every fence still held.
//! - **(c) `OUT_FENCE_PTR` on some CRTCs only:** discovery is per CRTC, and
//!   so is the request (`src/outfence.rs`): a real commit on a CRTC that
//!   lists the property carries one `OUT_FENCE_PTR` entry on that CRTC, a
//!   CRTC without it gets none, a check never does, and the in-fence result
//!   is the same either way.
//! - **(d) Frames without fences** give an empty result in all of these.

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
use composition_drm::outfence::OutFences;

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

type Objects = Vec<(u32, Vec<(String, u32)>)>;

/// `(planes, crtcs)` of a `props` dump with their `(name, id)` properties.
fn parse_props(text: &str) -> (Objects, Objects) {
    #[derive(Clone, Copy)]
    enum Block {
        Plane,
        Crtc,
        Other,
    }
    let (mut planes, mut crtcs): (Objects, Objects) = (Vec::new(), Vec::new());
    let mut block = Block::Other;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("plane ") {
            planes.push((rest.split(':').next().unwrap().parse().unwrap(), Vec::new()));
            block = Block::Plane;
        } else if let Some(rest) = line.strip_prefix("crtc ") {
            crtcs.push((rest.split(' ').next().unwrap().parse().unwrap(), Vec::new()));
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

/// The fence table the backend would build, with `IN_FENCE_FD` hidden on
/// the planes for which `hide_plane` is true and `OUT_FENCE_PTR` hidden on
/// the CRTCs for which `hide_crtc` is true.
fn table(
    soc: &Soc,
    hide_plane: impl Fn(u32) -> bool,
    hide_crtc: impl Fn(u32) -> bool,
) -> FenceTable {
    let (planes, crtcs) = parse_props(soc.props);
    let lookup = |list: &[(String, u32)], name| {
        property_id(list.iter().map(|(n, id)| (n.as_str(), *id)), name)
    };
    let mut table = FenceTable::new();
    for (id, list) in &planes {
        let found = lookup(list, IN_FENCE_FD).filter(|_| !hide_plane(*id));
        table.set_plane(PlaneId(*id), found);
    }
    for (id, list) in &crtcs {
        let found = lookup(list, OUT_FENCE_PTR).filter(|_| !hide_crtc(*id));
        table.set_output(OutputId(*id), found);
    }
    table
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

/// The partial-support variants of `soc` for a plan on planes `bg`, `ov`
/// and output `out`: name and table.
fn variants(soc: &Soc, bg: PlaneId, ov: PlaneId, out: OutputId) -> Vec<(&'static str, FenceTable)> {
    vec![
        ("full", table(soc, |_| false, |_| false)),
        (
            "no in-fence on background",
            table(soc, |id| id == bg.0, |_| false),
        ),
        (
            "no in-fence on overlay",
            table(soc, |id| id == ov.0, |_| false),
        ),
        ("no in-fence anywhere", table(soc, |_| true, |_| false)),
        ("no out-fence anywhere", table(soc, |_| false, |_| true)),
        (
            "no out-fence on output 0",
            table(soc, |_| false, |id| id == out.0),
        ),
        (
            "out-fence on output 0 only",
            table(soc, |_| false, |id| id != out.0),
        ),
    ]
}

#[test]
fn a_fence_on_a_supporting_plane_is_set_and_on_the_other_is_refused() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let (bg, ov) = (plane_of(&plan, 0), plane_of(&plan, 1));
        assert_ne!(bg, ov);
        for purpose in [Purpose::Check, Purpose::Commit] {
            // Only the background plane lists IN_FENCE_FD.
            let mut t = table(soc, |id| id == ov.0, |_| false);
            assert_eq!(t.plane_in_fence(bg), Some(18), "{}", soc.name);
            assert_eq!(t.plane_in_fence(ov), None, "{}", soc.name);

            let fence = stand_in();
            let raw = fence.as_raw_fd();
            t.set_acquire_fence(BACKGROUND, fence);
            let fences = t.in_fences(&frame, &plan, purpose).unwrap();
            assert_eq!(fences.properties().len(), 1, "{}", soc.name);
            assert_eq!(fences.properties()[0].object, bg.0);
            assert_eq!(fences.properties()[0].property, 18);
            if purpose == Purpose::Commit {
                assert_eq!(fences.properties()[0].value, raw as u64);
            }
            assert_eq!(fences.buffers(), [BACKGROUND]);

            // A second fence, on the plane without the property: the whole
            // frame is refused and nothing is applied or dropped.
            t.set_acquire_fence(OVERLAY, stand_in());
            assert_eq!(
                t.in_fences(&frame, &plan, purpose).unwrap_err(),
                BackendError::Rejected,
                "{} {purpose:?}",
                soc.name
            );
            assert!(t.acquire_fence(BACKGROUND).is_some());
            assert!(t.acquire_fence(OVERLAY).is_some());

            // Only the unsupported plane fenced: refused as well.
            t.clear_acquire_fence(BACKGROUND);
            assert_eq!(
                t.in_fences(&frame, &plan, purpose).unwrap_err(),
                BackendError::Rejected,
                "{} {purpose:?}",
                soc.name
            );
            assert!(t.acquire_fence(OVERLAY).is_some());
        }
    }
}

#[test]
fn out_fence_ptr_is_discovered_per_crtc() {
    for soc in &SOCS {
        let (_, crtcs) = parse_props(soc.props);
        assert!(crtcs.len() >= 2, "{} needs a multi-CRTC topology", soc.name);
        let first = crtcs[0].0;
        let t = table(soc, |_| false, |id| id == first);
        assert_eq!(t.output_out_fence(OutputId(first)), None, "{}", soc.name);
        for (id, _) in &crtcs[1..] {
            assert_eq!(t.output_out_fence(OutputId(*id)), Some(19), "{}", soc.name);
        }
        let last = crtcs.last().unwrap().0;
        let t = table(soc, |_| false, |id| id != last);
        assert_eq!(t.output_out_fence(OutputId(last)), Some(19), "{}", soc.name);
        for (id, _) in &crtcs[..crtcs.len() - 1] {
            assert_eq!(t.output_out_fence(OutputId(*id)), None, "{}", soc.name);
        }
    }
}

#[test]
fn out_fence_ptr_is_requested_per_crtc_and_never_changes_the_in_fence_result() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let out0 = caps.outputs[0].id.0;
        let (_, crtcs) = parse_props(soc.props);
        // Hidden on the frame's CRTC, then on every other CRTC.
        for hide_on_frame_crtc in [true, false] {
            let hidden = |id: u32| (id == out0) == hide_on_frame_crtc;
            let mut t = table(soc, |_| false, hidden);
            t.set_acquire_fence(OVERLAY, stand_in());
            let fences = t.in_fences(&frame, &plan, Purpose::Commit).unwrap();
            assert_eq!(fences.properties().len(), 1, "{}", soc.name);
            assert_eq!(fences.properties()[0].object, plane_of(&plan, 1).0);
            assert_eq!(fences.properties()[0].property, 18);
            // The in-fence result never carries OUT_FENCE_PTR (id 19).
            assert!(fences.properties().iter().all(|p| p.property != 19));

            // The out-fence request is per CRTC: one entry on each CRTC that
            // lists the property, on real commits only; none elsewhere.
            let outs = OutFences::new();
            for (crtc, _) in &crtcs {
                let commit = outs.request(&t, OutputId(*crtc), Purpose::Commit).unwrap();
                let check = outs.request(&t, OutputId(*crtc), Purpose::Check).unwrap();
                assert!(check.is_none(), "{} crtc {crtc}", soc.name);
                if hidden(*crtc) {
                    assert!(commit.is_none(), "{} crtc {crtc}", soc.name);
                } else {
                    let p = commit.expect("listed CRTC is requested").property();
                    assert_eq!((p.object, p.property), (*crtc, 19), "{}", soc.name);
                    assert_ne!(p.value, 0, "{}", soc.name);
                }
            }
        }
    }
}

#[test]
fn frames_without_fences_behave_the_same_in_every_variant() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let (bg, ov) = (plane_of(&plan, 0), plane_of(&plan, 1));
        for (name, mut t) in variants(soc, bg, ov, caps.outputs[0].id) {
            for purpose in [Purpose::Check, Purpose::Commit] {
                let fences = t.in_fences(&frame, &plan, purpose).unwrap();
                assert!(fences.is_empty(), "{} {name}", soc.name);
                assert!(fences.properties().is_empty(), "{} {name}", soc.name);
                assert!(fences.duplicates().is_empty(), "{} {name}", soc.name);
                assert!(fences.buffers().is_empty(), "{} {name}", soc.name);
            }
            // A fence on a buffer the frame does not show changes nothing.
            t.set_acquire_fence(BufferId(99), stand_in());
            let fences = t.in_fences(&frame, &plan, Purpose::Commit).unwrap();
            assert!(fences.is_empty(), "{} {name}", soc.name);
            assert!(t.acquire_fence(BufferId(99)).is_some());
        }
    }
}

#[test]
fn only_missing_in_fence_support_changes_the_result_of_a_fenced_frame() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let (bg, ov) = (plane_of(&plan, 0), plane_of(&plan, 1));
        for (name, mut t) in variants(soc, bg, ov, caps.outputs[0].id) {
            t.set_acquire_fence(OVERLAY, stand_in());
            let overlay_supported = t.plane_in_fence(ov).is_some();
            match t.in_fences(&frame, &plan, Purpose::Commit) {
                Ok(fences) => {
                    assert!(overlay_supported, "{} {name}", soc.name);
                    assert_eq!(fences.buffers(), [OVERLAY], "{} {name}", soc.name);
                    assert_eq!(fences.properties().len(), 1, "{} {name}", soc.name);
                }
                Err(error) => {
                    assert!(!overlay_supported, "{} {name}", soc.name);
                    assert_eq!(error, BackendError::Rejected, "{} {name}", soc.name);
                }
            }
            assert!(t.acquire_fence(OVERLAY).is_some(), "{} {name}", soc.name);
        }
    }
}
