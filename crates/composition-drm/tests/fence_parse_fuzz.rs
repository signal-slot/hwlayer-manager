// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! Deterministic fuzz of fence property discovery on mutated recorded
//! topologies (`docs/sync-fences.md` §3.2).
//!
//! The fence properties `IN_FENCE_FD` (plane) and `OUT_FENCE_PTR` (CRTC) are
//! found by name. The recorded `props` dumps are parsed, then mutated with a
//! fixed-seed LCG: properties removed, renamed, given duplicate ids, or kept
//! on some planes only. The fence table is built as the backend does
//! (`property_id`, `set_plane`, `set_output`) and in-fences are assembled for
//! a planned two-layer frame. Assertions: no panic; the result is either
//! `Ok` or the existing `BackendError::Rejected`; a plane without
//! `IN_FENCE_FD` never gets an in-fence property.
//!
//! Host test only; no DRM device is opened.

mod common;

use std::fs::File;
use std::os::fd::OwnedFd;

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, Capabilities, Frame, Layer, Modifier, OutputId,
    PixelFormat, Plan, PlaneId, Rect, Size,
};
use composition_drm::fence::{property_id, FenceTable, Purpose, IN_FENCE_FD, OUT_FENCE_PTR};

const TOPOLOGIES: [(&str, &str, &str); 3] = [
    (
        "BCM2711",
        include_str!("data/bcm2711/props-2026-11-27.txt"),
        include_str!("data/bcm2711/probe-raw-2026-11-27.txt"),
    ),
    (
        "BCM2712",
        include_str!("data/bcm2712/props-2026-11-27.txt"),
        include_str!("data/bcm2712/probe-raw-2026-11-27.txt"),
    ),
    (
        "RK3588",
        include_str!("data/rk3588/props-2026-11-27.txt"),
        include_str!("data/rk3588/probe-raw-2026-11-27.txt"),
    ),
];
const SEEDS: [u64; 5] = [1, 2, 0x5eed, 0xdead_beef, u64::MAX];
const ROUNDS: usize = 40;

type List = Vec<(String, u32)>;

#[derive(Default, Clone)]
struct Props {
    planes: Vec<(u32, List)>,
    crtcs: Vec<(u32, List)>,
}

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

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// Applies one random mutation to a property list for fence property `name`.
fn mutate(rng: &mut Lcg, list: &mut List, name: &str) {
    match rng.below(6) {
        0 => list.retain(|(n, _)| n != name),
        1 => {
            let renamed = [
                "in_fence_fd",
                "IN_FENCE_FD ",
                "",
                "OUT_FENCE",
                "IN_FENCE_FDX",
            ];
            let to = renamed[rng.below(renamed.len() as u64) as usize];
            for (n, _) in list.iter_mut().filter(|(n, _)| n == name) {
                *n = to.to_string();
            }
        }
        2 => {
            // A second property of the same name with another id; the
            // first one in list order wins.
            let id = rng.next() as u32;
            list.push((name.to_string(), id));
        }
        3 => {
            let id = rng.next() as u32;
            list.insert(0, (name.to_string(), id));
        }
        4 => {
            // Duplicate id: every other property gets the fence id.
            let id = list
                .iter()
                .find(|(n, _)| n == name)
                .map_or(0, |(_, id)| *id);
            for (n, i) in list.iter_mut() {
                if n != name {
                    *i = id;
                }
            }
        }
        _ => {}
    }
}

fn mutated(rng: &mut Lcg, base: &Props) -> Props {
    let mut props = base.clone();
    // Per-object choice: some planes keep their properties untouched.
    let keep_one_in = 1 + rng.below(4);
    for (_, list) in props.planes.iter_mut() {
        if rng.below(keep_one_in) != 0 {
            mutate(rng, list, IN_FENCE_FD);
        }
    }
    for (_, list) in props.crtcs.iter_mut() {
        if rng.below(keep_one_in) != 0 {
            mutate(rng, list, OUT_FENCE_PTR);
        }
    }
    // Sometimes strip everything.
    if rng.below(8) == 0 {
        for (_, list) in props.planes.iter_mut().chain(props.crtcs.iter_mut()) {
            list.clear();
        }
    }
    props
}

fn table(props: &Props) -> FenceTable {
    let lookup =
        |list: &List, name| property_id(list.iter().map(|(n, id)| (n.as_str(), *id)), name);
    let mut table = FenceTable::new();
    for (id, list) in &props.planes {
        table.set_plane(PlaneId(*id), lookup(list, IN_FENCE_FD));
    }
    for (id, list) in &props.crtcs {
        table.set_output(OutputId(*id), lookup(list, OUT_FENCE_PTR));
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

fn stand_in() -> OwnedFd {
    File::open("/dev/null").unwrap().into()
}

fn check_one(name: &str, caps: &Capabilities, plan: &Plan, layers: &[Layer], props: &Props) {
    let mut table = table(props);
    let frame = Frame {
        output: caps.outputs[0].id,
        layers,
    };
    // Support reports never panic, whatever the table holds.
    let _ = table.output_out_fence(caps.outputs[0].id);
    let sets: [&[BufferId]; 4] = [&[], &[OVERLAY], &[BACKGROUND], &[BACKGROUND, OVERLAY]];
    for fenced in sets {
        for buffer in [BACKGROUND, OVERLAY] {
            table.clear_acquire_fence(buffer);
        }
        for buffer in fenced {
            table.set_acquire_fence(*buffer, stand_in());
        }
        for purpose in [Purpose::Check, Purpose::Commit] {
            match table.in_fences(&frame, plan, purpose) {
                Ok(fences) => {
                    if fenced.is_empty() {
                        assert!(fences.is_empty(), "{name}");
                    }
                    for p in fences.properties() {
                        let id = table.plane_in_fence(PlaneId(p.object));
                        assert_eq!(
                            id,
                            Some(p.property),
                            "{name}: property on plane {} without IN_FENCE_FD",
                            p.object
                        );
                    }
                    // Every fenced, shown buffer produced a property.
                    for a in plan.assignments() {
                        let buffer = layers[a.layer].buffer;
                        if fenced.contains(&buffer) {
                            assert!(fences.buffers().contains(&buffer), "{name}");
                        }
                    }
                }
                Err(e) => {
                    assert_eq!(e, BackendError::Rejected, "{name}");
                    // Refusal only when a fenced buffer sits on a plane
                    // without the property.
                    assert!(
                        plan.assignments().iter().any(|a| {
                            fenced.contains(&layers[a.layer].buffer)
                                && table.plane_in_fence(a.plane).is_none()
                        }),
                        "{name}: refused without cause"
                    );
                }
            }
        }
    }
}

#[test]
fn mutated_fence_properties_never_panic_and_never_fence_a_plane_without_the_property() {
    for (name, props_text, probe) in TOPOLOGIES {
        let base = parse_props(props_text);
        let caps = recorded::load(probe).expect(name).caps;
        let layers = layers(caps.outputs[0].size);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let plan = plan(&frame, &caps, &Buffers(caps.outputs[0].size)).expect("two layers plan");
        // The unmutated dump is the control.
        check_one(name, &caps, &plan, &layers, &base);
        for seed in SEEDS {
            let mut rng = Lcg(seed);
            for _ in 0..ROUNDS {
                let props = mutated(&mut rng, &base);
                check_one(name, &caps, &plan, &layers, &props);
            }
        }
    }
}

#[test]
fn stripped_fence_properties_report_no_support_and_refuse_fenced_buffers() {
    for (name, props_text, probe) in TOPOLOGIES {
        let mut props = parse_props(props_text);
        for (_, list) in props.planes.iter_mut().chain(props.crtcs.iter_mut()) {
            list.retain(|(n, _)| n != IN_FENCE_FD && n != OUT_FENCE_PTR);
        }
        let caps = recorded::load(probe).expect(name).caps;
        let layers = layers(caps.outputs[0].size);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let plan = plan(&frame, &caps, &Buffers(caps.outputs[0].size)).unwrap();
        let mut table = table(&props);
        for p in caps.planes.iter() {
            assert_eq!(table.plane_in_fence(p.id), None, "{name}");
        }
        assert_eq!(table.output_out_fence(caps.outputs[0].id), None, "{name}");
        // No fence attached: still fine, and empty.
        assert!(table
            .in_fences(&frame, &plan, Purpose::Commit)
            .unwrap()
            .is_empty());
        table.set_acquire_fence(OVERLAY, stand_in());
        assert_eq!(
            table.in_fences(&frame, &plan, Purpose::Commit).unwrap_err(),
            BackendError::Rejected,
            "{name}"
        );
    }
}

#[test]
fn the_lcg_is_deterministic() {
    let mut a = Lcg(7);
    let mut b = Lcg(7);
    for _ in 0..16 {
        assert_eq!(a.next(), b.next());
    }
}
