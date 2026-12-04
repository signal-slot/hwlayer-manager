// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! Fence properties and the writeback connector on the recorded topologies
//! (`docs/sync-fences.md` §3.2).
//!
//! Host tests only: nothing here reaches a kernel, and none of it is a
//! hardware or vkms result.
//!
//! No recorded topology lists a writeback connector's properties. The
//! `props` dumps hold planes, CRTCs and ordinary connectors, and the only
//! trace of writeback is the `Writeback-N` connector lines in the BCM2711
//! and BCM2712 debugfs `state` dumps. So
//! `no_recorded_file_lists_a_writeback_property` asserts over every file
//! under `tests/data` that none names `WRITEBACK_OUT_FENCE_PTR`,
//! `WRITEBACK_FB_ID` or `WRITEBACK_PIXEL_FORMATS`. The other tests use the
//! three `props` dumps with a writeback connector block added in memory (a
//! made-up connector id and made-up property ids) and compare against the
//! dump as recorded. That block is the only synthetic data.

mod common;

use std::fs::{self, File};
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Frame, Layer, Modifier, OutputId, PixelFormat,
    Plan, PlaneId, Rect, Size,
};
use composition_drm::fence::{property_id, FenceTable, Purpose, IN_FENCE_FD, OUT_FENCE_PTR};

const WRITEBACK_FENCE: &str = "WRITEBACK_OUT_FENCE_PTR";
const WRITEBACK_NAMES: [&str; 3] = [
    WRITEBACK_FENCE,
    "WRITEBACK_FB_ID",
    "WRITEBACK_PIXEL_FORMATS",
];
/// Ids of the made-up writeback connector and its properties; the
/// recordings use 18 and 19 for the fence properties.
const WB_CONNECTOR: u32 = 4000;
const WB_FENCE_ID: u32 = 18_000;
const WB_FB_ID: u32 = 18_001;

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

/// The dump with a writeback connector block appended. `parse_props`
/// skips connectors, so the block must not change anything it reports.
fn with_writeback(text: &str) -> String {
    let mut out = text.to_string();
    out.push_str(&format!("\nconnector {WB_CONNECTOR}: Writeback-1\n"));
    out.push_str(&format!(
        "    {WRITEBACK_FENCE} (id {WB_FENCE_ID}): range [0, 18446744073709551615] = 0\n"
    ));
    out.push_str(&format!(
        "    WRITEBACK_FB_ID (id {WB_FB_ID}): object framebuffer = 0\n"
    ));
    out.push_str("    WRITEBACK_PIXEL_FORMATS (id 18002): blob = 0\n");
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

/// Any open descriptor; nothing here reaches a kernel.
fn stand_in() -> OwnedFd {
    File::open("/dev/null").unwrap().into()
}

fn data_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            data_files(&path, out);
        } else {
            out.push(path);
        }
    }
}

#[test]
fn no_recorded_file_lists_a_writeback_property() {
    let mut files = Vec::new();
    data_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data"),
        &mut files,
    );
    assert!(files.len() > 20, "found {} files", files.len());
    for file in files {
        let Ok(text) = fs::read_to_string(&file) else {
            continue;
        };
        for name in WRITEBACK_NAMES {
            assert!(
                !text.contains(name),
                "{} lists {name}: add checks on the recorded connector",
                file.display()
            );
        }
    }
}

#[test]
fn fence_discovery_never_resolves_to_the_writeback_property() {
    for soc in &SOCS {
        let plain = parse_props(soc.props);
        let props = parse_props(&with_writeback(soc.props));
        assert_eq!(props.planes.len(), plain.planes.len(), "{}", soc.name);
        assert_eq!(props.crtcs.len(), plain.crtcs.len(), "{}", soc.name);
        let table = table(&props);
        for (id, _) in &props.planes {
            let found = table.plane_in_fence(PlaneId(*id));
            assert_eq!(found, Some(18), "{} plane {id}", soc.name);
        }
        for (id, _) in &props.crtcs {
            let found = table.output_out_fence(OutputId(*id));
            assert_eq!(found, Some(19), "{} crtc {id}", soc.name);
        }
        // The writeback connector is neither a plane nor a CRTC.
        assert_eq!(table.plane_in_fence(PlaneId(WB_CONNECTOR)), None);
        assert_eq!(table.output_out_fence(OutputId(WB_CONNECTOR)), None);
        // Lookup is by exact name: the writeback property answers to
        // neither fence name.
        let wb_only = [
            (WRITEBACK_FENCE, WB_FENCE_ID),
            ("WRITEBACK_FB_ID", WB_FB_ID),
        ];
        assert_eq!(property_id(wb_only, IN_FENCE_FD), None);
        assert_eq!(property_id(wb_only, OUT_FENCE_PTR), None);
    }
}

#[test]
fn an_acquire_fence_never_adds_a_writeback_property_to_the_commit() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let mut table = table(&parse_props(&with_writeback(soc.props)));
        table.set_acquire_fence(OVERLAY, stand_in());
        table.set_acquire_fence(BACKGROUND, stand_in());
        for purpose in [Purpose::Check, Purpose::Commit] {
            let fences = table.in_fences(&frame, &plan, purpose).unwrap();
            assert_eq!(fences.properties().len(), 2, "{}", soc.name);
            for p in fences.properties() {
                assert_eq!(p.property, 18, "{}", soc.name);
                assert_ne!(p.object, WB_CONNECTOR, "{}", soc.name);
                assert!(![WB_FENCE_ID, WB_FB_ID].contains(&p.property));
                assert!(
                    plan.assignments().iter().any(|a| a.plane.0 == p.object),
                    "{}: object {} is not a planned plane",
                    soc.name,
                    p.object
                );
            }
        }
    }
}

#[test]
fn results_are_the_same_with_and_without_a_writeback_connector() {
    for soc in &SOCS {
        let caps = caps(soc);
        let layers = layers(caps.outputs[0].size);
        let plan = planned(&caps, &layers);
        let frame = Frame {
            output: caps.outputs[0].id,
            layers: &layers,
        };
        let run = |text: &str| {
            let mut table = table(&parse_props(text));
            table.set_acquire_fence(OVERLAY, stand_in());
            let fences = table.in_fences(&frame, &plan, Purpose::Check).unwrap();
            let props: Vec<(u32, u32)> = fences
                .properties()
                .iter()
                .map(|p| (p.object, p.property))
                .collect();
            let planes: Vec<Option<u32>> = caps
                .planes
                .iter()
                .map(|p| table.plane_in_fence(p.id))
                .collect();
            (
                props,
                fences.buffers().to_vec(),
                planes,
                table.output_out_fence(caps.outputs[0].id),
            )
        };
        assert_eq!(
            run(soc.props),
            run(&with_writeback(soc.props)),
            "{}",
            soc.name
        );
    }
}
