// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! Host measurement: the cost of assembling the fence part of an atomic
//! commit on the recorded topologies (`docs/fences/drm-host-overhead.md`).
//!
//! Offline: no DRM device is opened. The property ids come from the
//! recorded `props` dumps, the planes and output from the recorded
//! `probe --raw` dumps. `/dev/null` descriptors stand in for `sync_file`s,
//! so no kernel fence exists and nothing waits.
//!
//! Per frame it times `FenceTable::in_fences` plus `InFences::apply` onto a
//! fresh `AtomicModeReq` with 0, 1 and every-plane in-fences (and, as an
//! extra column, every-plane with `Purpose::Check`, which duplicates each
//! descriptor). It says nothing about hardware or kernel wait time.
//!
//! Run: `cargo run -p composition-drm --release --example fence_overhead`

#[path = "../tests/common/recorded.rs"]
#[allow(dead_code)]
mod recorded;

use std::fs::File;
use std::hint::black_box;
use std::os::fd::OwnedFd;
use std::time::Instant;

use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BlendMode, BufferId, BufferInfo, Frame, Layer, Modifier, OutputId, PixelFormat, PlaneId, Rect,
    Size,
};
use composition_drm::fence::{property_id, FenceTable, Purpose, IN_FENCE_FD, OUT_FENCE_PTR};
use drm::control::atomic::AtomicModeReq;

const ITERATIONS: u32 = 200_000;
const ROUNDS: usize = 7;

struct Soc {
    name: &'static str,
    props: &'static str,
    probe: &'static str,
}

const SOCS: [Soc; 3] = [
    Soc {
        name: "BCM2711",
        props: include_str!("../tests/data/bcm2711/props-2026-11-27.txt"),
        probe: include_str!("../tests/data/bcm2711/probe-raw-2026-11-27.txt"),
    },
    Soc {
        name: "BCM2712",
        props: include_str!("../tests/data/bcm2712/props-2026-11-27.txt"),
        probe: include_str!("../tests/data/bcm2712/probe-raw-2026-11-27.txt"),
    },
    Soc {
        name: "RK3588",
        props: include_str!("../tests/data/rk3588/props-2026-11-27.txt"),
        probe: include_str!("../tests/data/rk3588/probe-raw-2026-11-27.txt"),
    },
];

type Named = Vec<(u32, Vec<(String, u32)>)>;

/// Plane and CRTC blocks of a `props` dump with their `(name, id)` pairs.
fn parse_props(text: &str) -> (Named, Named) {
    #[derive(Clone, Copy)]
    enum Block {
        Plane,
        Crtc,
        Other,
    }
    let (mut planes, mut crtcs): (Named, Named) = (Vec::new(), Vec::new());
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

fn table(planes: &Named, crtcs: &Named) -> FenceTable {
    let lookup = |list: &[(String, u32)], name| {
        property_id(list.iter().map(|(n, id)| (n.as_str(), *id)), name)
    };
    let mut table = FenceTable::new();
    for (id, list) in planes {
        table.set_plane(PlaneId(*id), lookup(list, IN_FENCE_FD));
    }
    for (id, list) in crtcs {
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

fn stand_in() -> OwnedFd {
    File::open("/dev/null").unwrap().into()
}

/// Median over `ROUNDS` of the mean ns per call of `f`.
fn time(mut f: impl FnMut()) -> f64 {
    for _ in 0..ITERATIONS / 10 {
        f();
    }
    let mut rounds: Vec<f64> = (0..ROUNDS)
        .map(|_| {
            let start = Instant::now();
            for _ in 0..ITERATIONS {
                f();
            }
            start.elapsed().as_nanos() as f64 / f64::from(ITERATIONS)
        })
        .collect();
    rounds.sort_by(|a, b| a.partial_cmp(b).unwrap());
    rounds[ROUNDS / 2]
}

fn main() {
    println!(
        "host measurement, offline; {ITERATIONS} iterations x {ROUNDS} rounds, median ns per frame"
    );
    println!("topology | planes | 0 fences | 1 fence | every plane | every plane (check, dup)");
    for soc in &SOCS {
        let caps = recorded::load(soc.probe).expect(soc.name).caps;
        let (planes, crtcs) = parse_props(soc.props);
        let output = caps.outputs[0];
        let (w, h) = (output.size.width, output.size.height);
        let mut overlay = Layer::new(
            OVERLAY,
            Rect::new(0, 0, 128, 128),
            Rect::new(64, 64, 128, 128),
            1,
        );
        overlay.blend = BlendMode::Premultiplied;
        let layers = [
            Layer::new(BACKGROUND, Rect::new(0, 0, w, h), Rect::new(0, 0, w, h), 0),
            overlay,
        ];
        let frame = Frame {
            output: output.id,
            layers: &layers,
        };
        let plan = plan(&frame, &caps, &Buffers(output.size)).expect("two layers plan");
        let assigned = plan.assignments().len();

        let measure = |fenced: &[BufferId], purpose: Purpose| {
            let mut table = table(&planes, &crtcs);
            for b in fenced {
                table.set_acquire_fence(*b, stand_in());
            }
            time(|| {
                let fences = table
                    .in_fences(black_box(&frame), black_box(&plan), purpose)
                    .unwrap();
                let mut request = AtomicModeReq::new();
                fences.apply(&mut request);
                black_box(&request);
            })
        };
        let none = measure(&[], Purpose::Commit);
        let one = measure(&[OVERLAY], Purpose::Commit);
        let every = measure(&[BACKGROUND, OVERLAY], Purpose::Commit);
        let every_check = measure(&[BACKGROUND, OVERLAY], Purpose::Check);
        println!(
            "{} | {assigned} | {none:.1} | {one:.1} | {every:.1} | {every_check:.1}",
            soc.name
        );
    }
}
