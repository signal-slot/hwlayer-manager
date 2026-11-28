//! `OUT_FENCE_PTR` per CRTC on the recorded multi-CRTC topologies
//! (`docs/sync-fences.md` §3.2). Host tests only; no kernel is reached and
//! nothing here is a hardware or vkms result.
//!
//! Finding: at this tip `composition-drm` only *discovers* `OUT_FENCE_PTR`
//! (`FenceTable::set_output` / `output_out_fence`; module docs of
//! `fence.rs`: "discovered but never requested"). The public API has no
//! function that adds an `OUT_FENCE_PTR` value to a request, so "requested
//! once per active CRTC, with distinct slots" cannot be shown through it.
//! What these tests do show, on every recorded topology:
//!
//! - each recorded topology has several CRTCs (BCM2711: 6, BCM2712: 4,
//!   RK3588: 2), so the single-CRTC fallback is not needed for them;
//! - the table reports `OUT_FENCE_PTR` per CRTC, keyed by that CRTC, and
//!   absent for a CRTC that does not list it;
//! - the request a commit on output 0 builds (`FenceTable::in_fences`)
//!   carries no property on any CRTC, so no CRTC outside the commit gets
//!   one, and nothing is requested twice;
//! - a single-CRTC table behaves the same.
//!
//! When the backend starts requesting out-fences, extend this file with the
//! per-active-CRTC request count and distinct slot addresses.

mod common;

use std::collections::HashSet;
use std::fs::File;
use std::os::fd::OwnedFd;

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BufferId, BufferInfo, Frame, Layer, Modifier, OutputId, PixelFormat, PlaneId, Rect, Size,
};
use composition_drm::fence::{property_id, FenceTable, Purpose, IN_FENCE_FD, OUT_FENCE_PTR};

struct Soc {
    name: &'static str,
    props: &'static str,
    probe: &'static str,
    crtcs: usize,
}

const SOCS: [Soc; 3] = [
    Soc {
        name: "BCM2711",
        props: include_str!("data/bcm2711/props-2026-11-27.txt"),
        probe: include_str!("data/bcm2711/probe-raw-2026-11-27.txt"),
        crtcs: 6,
    },
    Soc {
        name: "BCM2712",
        props: include_str!("data/bcm2712/props-2026-11-27.txt"),
        probe: include_str!("data/bcm2712/probe-raw-2026-11-27.txt"),
        crtcs: 4,
    },
    Soc {
        name: "RK3588",
        props: include_str!("data/rk3588/props-2026-11-27.txt"),
        probe: include_str!("data/rk3588/probe-raw-2026-11-27.txt"),
        crtcs: 2,
    },
];

type Named = Vec<(String, u32)>;
type Blocks = Vec<(u32, Named)>;

/// Plane and CRTC blocks of a `props` dump with their `(name, id)` lines.
fn parse_props(text: &str) -> (Blocks, Blocks) {
    #[derive(Clone, Copy)]
    enum Block {
        Plane,
        Crtc,
        Other,
    }
    let (mut planes, mut crtcs): (Blocks, Blocks) = (Vec::new(), Vec::new());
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

fn lookup(list: &[(String, u32)], name: &str) -> Option<u32> {
    property_id(list.iter().map(|(n, id)| (n.as_str(), *id)), name)
}

fn table(text: &str) -> (FenceTable, Vec<u32>) {
    let (planes, crtcs) = parse_props(text);
    let mut table = FenceTable::new();
    for (id, list) in &planes {
        table.set_plane(PlaneId(*id), lookup(list, IN_FENCE_FD));
    }
    for (id, list) in &crtcs {
        table.set_output(OutputId(*id), lookup(list, OUT_FENCE_PTR));
    }
    (table, crtcs.iter().map(|(id, _)| *id).collect())
}

#[test]
fn every_recorded_topology_has_several_crtcs_each_reporting_out_fence_ptr() {
    for soc in &SOCS {
        let (table, crtcs) = table(soc.props);
        assert_eq!(crtcs.len(), soc.crtcs, "{}", soc.name);
        assert!(crtcs.len() > 1, "{} is a multi-CRTC topology", soc.name);
        let distinct: HashSet<_> = crtcs.iter().collect();
        assert_eq!(distinct.len(), crtcs.len(), "{}: CRTC ids repeat", soc.name);
        for id in &crtcs {
            assert!(
                table.output_out_fence(OutputId(*id)).is_some(),
                "{} crtc {id}",
                soc.name
            );
        }
    }
}

#[test]
fn a_crtc_without_the_property_is_reported_without_it_and_others_keep_theirs() {
    for soc in &SOCS {
        let (mut table, crtcs) = table(soc.props);
        let victim = OutputId(crtcs[1]);
        table.set_output(victim, None);
        for id in &crtcs {
            let expected = (OutputId(*id) != victim).then_some(19);
            assert_eq!(
                table.output_out_fence(OutputId(*id)),
                expected,
                "{}",
                soc.name
            );
        }
    }
}

struct One(Size);

impl BufferLookup for One {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        (buffer == BufferId(1)).then_some(BufferInfo {
            size: self.0,
            format: PixelFormat::XRGB8888,
            modifier: Modifier::LINEAR,
        })
    }
}

#[test]
fn a_commit_on_output_zero_builds_no_property_on_any_crtc() {
    for soc in &SOCS {
        let caps = recorded::load(soc.probe).expect(soc.name).caps;
        let output = caps.outputs[0];
        let full = Rect::new(0, 0, output.size.width, output.size.height);
        let layers = [Layer::new(BufferId(1), full, full, 0)];
        let frame = Frame {
            output: output.id,
            layers: &layers,
        };
        let plan = plan(&frame, &caps, &One(output.size)).expect(soc.name);
        let (mut table, crtcs) = table(soc.props);
        assert!(crtcs.contains(&output.id.0), "{}", soc.name);
        let fence: OwnedFd = File::open("/dev/null").unwrap().into();
        table.set_acquire_fence(BufferId(1), fence);
        for purpose in [Purpose::Check, Purpose::Commit] {
            let fences = table.in_fences(&frame, &plan, purpose).unwrap();
            assert_eq!(fences.properties().len(), 1, "{}", soc.name);
            for p in fences.properties() {
                assert!(
                    !crtcs.contains(&p.object),
                    "{}: property on CRTC {}",
                    soc.name,
                    p.object
                );
            }
        }
    }
}

#[test]
fn the_single_crtc_case_reports_one_output_and_no_other() {
    let mut table = FenceTable::new();
    table.set_output(OutputId(7), Some(19));
    assert_eq!(table.output_out_fence(OutputId(7)), Some(19));
    assert_eq!(table.output_out_fence(OutputId(8)), None);
    // Re-recording the same CRTC replaces it; it does not add a second entry.
    table.set_output(OutputId(7), Some(20));
    assert_eq!(table.output_out_fence(OutputId(7)), Some(20));
    table.clear_topology();
    assert_eq!(table.output_out_fence(OutputId(7)), None);
}
