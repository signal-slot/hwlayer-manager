// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! `OUT_FENCE_PTR` per CRTC on the recorded multi-CRTC topologies
//! (`docs/sync-fences.md` §3.2). Host tests only; no kernel is reached and
//! nothing here is a hardware or vkms result.
//!
//! Finding: `DrmBackend` requests `OUT_FENCE_PTR` on real commits for the
//! CRTC of the frame's output, where that CRTC lists it
//! (`composition_drm::outfence::OutFences::request`, called by
//! `attach_out_fence`). A `DrmBackend` needs a device, so these tests drive
//! `OutFences::request` with a `FenceTable` built from the recorded dumps.
//! A frame names one output, so a commit covers one CRTC. Observed:
//!
//! - a commit request on CRTC *c* carries one `OUT_FENCE_PTR` entry, on *c*,
//!   and none on any other CRTC; the same holds with `require_out_fence` set
//!   on every CRTC or on none (listing, not the opt-in, decides whether it is
//!   requested; the opt-in only makes a missing property a refusal);
//! - a `TEST_ONLY` request carries none;
//! - a CRTC without the property next to one that has it is not requested
//!   (`Ok(None)`) unless it opted in, when `request` returns
//!   `BackendError::Rejected` for check and commit; its neighbours are
//!   unaffected either way;
//! - each recorded topology has several CRTCs (BCM2711: 6, BCM2712: 4,
//!   RK3588: 2).
//!
//! Host tests only; nothing here reaches a kernel and none of it is a
//! hardware or vkms result.

mod common;

use std::collections::HashSet;
use std::fs::File;
use std::os::fd::OwnedFd;

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BackendError, BufferId, BufferInfo, Frame, Layer, Modifier, OutputId, PixelFormat, PlaneId,
    Rect, Size,
};
use composition_drm::fence::{property_id, FenceTable, Purpose, IN_FENCE_FD, OUT_FENCE_PTR};
use composition_drm::outfence::OutFences;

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

#[test]
fn a_commit_requests_out_fence_ptr_on_its_own_crtc_only() {
    for soc in &SOCS {
        let (table, crtcs) = table(soc.props);
        for opted_in in [false, true] {
            let mut out = OutFences::new();
            for id in &crtcs {
                out.set_required(OutputId(*id), opted_in);
            }
            for id in &crtcs {
                let request = out
                    .request(&table, OutputId(*id), Purpose::Commit)
                    .unwrap()
                    .unwrap_or_else(|| panic!("{} crtc {id} not requested", soc.name));
                let p = request.property();
                assert_eq!(p.object, *id, "{}", soc.name);
                assert_eq!(p.property, 19, "{}", soc.name);
                assert_ne!(p.value, 0, "{}", soc.name);
                assert_eq!(request.output(), OutputId(*id));
                assert!(out
                    .request(&table, OutputId(*id), Purpose::Check)
                    .unwrap()
                    .is_none());
            }
            // A CRTC that is not in the topology gets nothing.
            let unknown = OutputId(1);
            assert!(!crtcs.contains(&unknown.0));
            let r = out.request(&table, unknown, Purpose::Commit);
            assert!(r.unwrap().is_none(), "{}", soc.name);
        }
    }
}

#[test]
fn only_the_opted_in_crtc_without_the_property_is_refused() {
    for soc in &SOCS {
        let (mut table, crtcs) = table(soc.props);
        let victim = OutputId(crtcs[1]);
        table.set_output(victim, None);
        let mut out = OutFences::new();
        for purpose in PURPOSES {
            // Not opted in: not requested, no error.
            assert!(out.request(&table, victim, purpose).unwrap().is_none());
        }
        out.set_required(victim, true);
        for purpose in PURPOSES {
            assert_eq!(
                out.request(&table, victim, purpose).err(),
                Some(BackendError::Rejected),
                "{}",
                soc.name
            );
        }
        // The other CRTCs still get their request; the victim's opt-in does
        // not refuse them.
        for id in crtcs.iter().filter(|c| OutputId(**c) != victim) {
            let r = out
                .request(&table, OutputId(*id), Purpose::Commit)
                .unwrap()
                .unwrap();
            assert_eq!(r.property().object, *id, "{}", soc.name);
        }
    }
}

const PURPOSES: [Purpose; 2] = [Purpose::Check, Purpose::Commit];
