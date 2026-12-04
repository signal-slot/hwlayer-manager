// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! Randomized fence assignment on the recorded BCM2711, BCM2712 and RK3588
//! topologies (`docs/sync-fences.md` §3.2).
//!
//! Host tests only: nothing here reaches a kernel, and nothing is a
//! hardware or vkms result. Property ids come from the recorded `props`
//! dumps, planes and outputs from the recorded `probe --raw` dumps, plans
//! from the core planner. A small fixed-seed PRNG picks, for many frames,
//! which buffers carry an acquire fence and which planes lack
//! `IN_FENCE_FD`, and each frame is checked against a model:
//!
//! - `IN_FENCE_FD` appears exactly on the planes that show a fenced buffer;
//! - the table never adds a property for an `OUT_FENCE_PTR` (the backend
//!   discovers it per CRTC, only where listed, and does not request it);
//! - a fenced buffer on a plane without the property is refused with
//!   `BackendError::Rejected`, for checks and commits alike;
//! - unfenced planes get nothing, and the fences stay held after a refusal.

mod common;

use std::fs::File;
use std::os::fd::{AsRawFd, OwnedFd};

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, Capabilities, Frame, Layer, Modifier, OutputId,
    PixelFormat, PlaneId, Rect, Size,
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

/// splitmix64: deterministic, no dependency.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }
}

type Props = Vec<(u32, Vec<(String, u32)>)>;

/// Plane and CRTC blocks of a `props` dump with `(name, id)` properties.
fn parse_props(text: &str) -> (Props, Props) {
    let (mut planes, mut crtcs): (Props, Props) = (Vec::new(), Vec::new());
    // 0 = other, 1 = plane, 2 = crtc
    let mut block = 0;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("plane ") {
            planes.push((rest.split(':').next().unwrap().parse().unwrap(), Vec::new()));
            block = 1;
        } else if let Some(rest) = line.strip_prefix("crtc ") {
            crtcs.push((rest.split(' ').next().unwrap().parse().unwrap(), Vec::new()));
            block = 2;
        } else if !line.starts_with(' ') {
            block = 0;
        } else if let Some((name, rest)) = line.trim().split_once(" (id ") {
            let Some((id, _)) = rest.split_once("):") else {
                continue;
            };
            let entry = (name.to_string(), id.parse().unwrap());
            match block {
                1 => planes.last_mut().unwrap().1.push(entry),
                2 => crtcs.last_mut().unwrap().1.push(entry),
                _ => {}
            }
        }
    }
    (planes, crtcs)
}

fn lookup(list: &[(String, u32)], name: &str) -> Option<u32> {
    property_id(list.iter().map(|(n, id)| (n.as_str(), *id)), name)
}

const BUFFERS: u32 = 4;

struct Buffers(Size);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        if !(1..=BUFFERS).contains(&buffer.0) {
            return None;
        }
        let (size, format) = if buffer.0 == 1 {
            (self.0, PixelFormat::XRGB8888)
        } else {
            (Size::new(128, 128), PixelFormat::ARGB8888)
        };
        Some(BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        })
    }
}

/// A background plus `count - 1` overlays; overlay buffers may repeat.
fn random_layers(rng: &mut Rng, size: Size, count: usize) -> Vec<Layer> {
    let mut layers = vec![Layer::new(
        BufferId(1),
        Rect::new(0, 0, size.width, size.height),
        Rect::new(0, 0, size.width, size.height),
        0,
    )];
    for z in 1..count {
        let buffer = BufferId(2 + rng.below(u64::from(BUFFERS) - 1) as u32);
        let mut layer = Layer::new(
            buffer,
            Rect::new(0, 0, 128, 128),
            Rect::new(32 + 140 * z as i32, 64, 128, 128),
            z as i32,
        );
        layer.blend = BlendMode::Premultiplied;
        layers.push(layer);
    }
    layers
}

fn stand_in() -> OwnedFd {
    File::open("/dev/null").unwrap().into()
}

fn caps(soc: &Soc) -> Capabilities {
    recorded::load(soc.probe).expect(soc.name).caps
}

#[test]
fn random_fence_assignment_matches_the_model_on_every_recorded_topology() {
    let mut rng = Rng(0x5eed_fe4c_e000_0001);
    let mut planned = 0usize;
    let mut refused = 0usize;
    let mut accepted_fenced = 0usize;

    for soc in &SOCS {
        let caps = caps(soc);
        let output = caps.outputs[0];
        let (planes, crtcs) = parse_props(soc.props);
        assert!(!planes.is_empty() && !crtcs.is_empty(), "{}", soc.name);

        for frame_no in 0..400 {
            // Topology variant: as recorded, or a random subset of planes
            // (sometimes all) without IN_FENCE_FD; CRTCs likewise.
            let drop_percent = if rng.chance(10) { 100 } else { rng.below(60) };
            let mut table = FenceTable::new();
            let mut plane_prop = Vec::new();
            for (id, list) in &planes {
                let listed = lookup(list, IN_FENCE_FD).filter(|_| !rng.chance(drop_percent));
                table.set_plane(PlaneId(*id), listed);
                plane_prop.push((PlaneId(*id), listed));
            }
            let mut crtc_prop = Vec::new();
            for (id, list) in &crtcs {
                let listed = lookup(list, OUT_FENCE_PTR).filter(|_| rng.chance(70));
                table.set_output(OutputId(*id), listed);
                crtc_prop.push((OutputId(*id), listed));
            }
            // OUT_FENCE_PTR support is reported exactly as listed.
            for (id, listed) in &crtc_prop {
                assert_eq!(table.output_out_fence(*id), *listed, "{}", soc.name);
            }

            let count = 1 + rng.below(3) as usize;
            let layers = random_layers(&mut rng, output.size, count);
            let frame = Frame {
                output: output.id,
                layers: &layers,
            };
            let Ok(plan) = plan(&frame, &caps, &Buffers(output.size)) else {
                continue;
            };
            planned += 1;

            // Random subset of buffers carries a fence.
            let mut fenced = Vec::new();
            for b in 1..=BUFFERS {
                if rng.chance(50) {
                    let fd = stand_in();
                    let raw = fd.as_raw_fd();
                    assert!(table.set_acquire_fence(BufferId(b), fd).is_none());
                    fenced.push((BufferId(b), raw));
                }
            }
            let fence_of = |b: BufferId| fenced.iter().find(|(x, _)| *x == b).map(|(_, r)| *r);

            // Model: (plane, property, layer) for every fenced buffer.
            let mut expected = Vec::new();
            let mut refuse = false;
            for a in plan.assignments() {
                if fence_of(layers[a.layer].buffer).is_some() {
                    let prop = plane_prop.iter().find(|(p, _)| *p == a.plane).unwrap().1;
                    match prop {
                        Some(prop) => expected.push((a.plane.0, prop, a.layer)),
                        None => refuse = true,
                    }
                }
            }
            let ctx = format!("{} frame {frame_no}", soc.name);

            for purpose in [Purpose::Check, Purpose::Commit] {
                let result = table.in_fences(&frame, &plan, purpose);
                if refuse {
                    assert!(
                        matches!(result, Err(BackendError::Rejected)),
                        "{ctx}: fenced frame on a plane without IN_FENCE_FD must be Rejected"
                    );
                    refused += 1;
                    continue;
                }
                let fences = result.unwrap_or_else(|e| panic!("{ctx}: {e:?}"));
                let props = fences.properties();
                // Exactly the fenced planes, in assignment order.
                let got: Vec<(u32, u32)> = props.iter().map(|p| (p.object, p.property)).collect();
                let want: Vec<(u32, u32)> = expected.iter().map(|(o, p, _)| (*o, *p)).collect();
                assert_eq!(got, want, "{ctx}");
                // Every property is an IN_FENCE_FD on a plane; none is on a
                // CRTC object or is an OUT_FENCE_PTR.
                for p in props {
                    assert!(planes.iter().any(|(id, _)| *id == p.object), "{ctx}");
                    assert!(crtcs.iter().all(|(id, _)| *id != p.object), "{ctx}");
                    assert_eq!(table.plane_in_fence(PlaneId(p.object)), Some(p.property));
                    assert!(
                        crtc_prop.iter().all(|(_, l)| *l != Some(p.property)),
                        "{ctx}: OUT_FENCE_PTR requested"
                    );
                }
                // Unfenced planes get nothing.
                for a in plan.assignments() {
                    let is_fenced = fence_of(layers[a.layer].buffer).is_some();
                    assert_eq!(
                        props.iter().any(|p| p.object == a.plane.0),
                        is_fenced,
                        "{ctx}: plane {:?}",
                        a.plane
                    );
                }
                // Values: own descriptors at commit, duplicates at check.
                match purpose {
                    Purpose::Commit => {
                        assert!(fences.duplicates().is_empty(), "{ctx}");
                        for (p, (_, _, layer)) in props.iter().zip(&expected) {
                            let raw = fence_of(layers[*layer].buffer).unwrap();
                            assert_eq!(p.value, raw as u64, "{ctx}");
                        }
                    }
                    Purpose::Check => {
                        assert_eq!(fences.duplicates().len(), props.len(), "{ctx}");
                        for (p, d) in props.iter().zip(fences.duplicates()) {
                            assert_eq!(p.value, d.as_raw_fd() as u64, "{ctx}");
                        }
                    }
                }
                assert_eq!(fences.is_empty(), expected.is_empty(), "{ctx}");
                if purpose == Purpose::Commit {
                    // Fences used by the commit are closed, others stay.
                    let used: Vec<BufferId> = fences.buffers().to_vec();
                    table.committed(&fences);
                    for (b, _) in &fenced {
                        assert_eq!(
                            table.acquire_fence(*b).is_none(),
                            used.contains(b),
                            "{ctx}: {b:?}"
                        );
                    }
                    if !expected.is_empty() {
                        accepted_fenced += 1;
                    }
                }
            }
            if refuse {
                // A refusal keeps every fence for a retry.
                for (b, raw) in &fenced {
                    assert_eq!(table.acquire_fence(*b).unwrap().as_raw_fd(), *raw, "{ctx}");
                }
            }
        }
    }
    // The run must have exercised both outcomes.
    assert!(planned > 600, "planned {planned}");
    assert!(refused > 100, "refused {refused}");
    assert!(accepted_fenced > 100, "accepted_fenced {accepted_fenced}");
}

#[test]
fn unfenced_frames_add_nothing_whatever_the_topology_variant() {
    let mut rng = Rng(42);
    for soc in &SOCS {
        let caps = caps(soc);
        let output = caps.outputs[0];
        let (planes, crtcs) = parse_props(soc.props);
        for _ in 0..100 {
            let mut table = FenceTable::new();
            for (id, list) in &planes {
                table.set_plane(
                    PlaneId(*id),
                    lookup(list, IN_FENCE_FD).filter(|_| rng.chance(50)),
                );
            }
            for (id, list) in &crtcs {
                table.set_output(OutputId(*id), lookup(list, OUT_FENCE_PTR));
            }
            let count = 1 + rng.below(3) as usize;
            let layers = random_layers(&mut rng, output.size, count);
            let frame = Frame {
                output: output.id,
                layers: &layers,
            };
            let Ok(plan) = plan(&frame, &caps, &Buffers(output.size)) else {
                continue;
            };
            // A fence on a buffer no layer shows changes nothing.
            if rng.chance(50) {
                table.set_acquire_fence(BufferId(99), stand_in());
            }
            for purpose in [Purpose::Check, Purpose::Commit] {
                let fences = table.in_fences(&frame, &plan, purpose).unwrap();
                assert!(fences.is_empty(), "{}", soc.name);
                assert!(fences.duplicates().is_empty());
                assert!(fences.buffers().is_empty());
            }
        }
    }
}
