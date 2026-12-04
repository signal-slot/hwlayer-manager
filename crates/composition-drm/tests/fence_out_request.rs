// Fixture provenance: recorded board dumps included from crates/composition-drm/tests/data/bcm2711/, crates/composition-drm/tests/data/bcm2712/, crates/composition-drm/tests/data/imx8mp-x2/, crates/composition-drm/tests/data/rk3588/,
// observed 2026-11-27, 2026-11-28 (file names carry the date); see docs/platform-capabilities.md.
// Host test only: no device is opened and nothing here is a hardware result.
//! `OUT_FENCE_PTR` requests per CRTC on the recorded topologies
//! (`docs/sync-fences.md` §3.2, design (d) of
//! `docs/fences/out-fence-request.md`, §6 tests 1 to 3 and the item's five
//! groups).
//!
//! Host tests only: nothing here reaches a kernel, and none of it is a
//! hardware or vkms result. A `DrmBackend` needs a device, so the request is
//! built the way `check` and `commit` build it: a [`FenceTable`] filled from
//! the recorded `props` dumps as the backend's discovery fills it, the
//! in-fence entries of [`FenceTable::in_fences`] and the out-fence entry of
//! [`OutFences::request`]. The files under `tests/data` are never edited; a
//! missing property is made by changing the parsed list in memory.
//!
//! Groups:
//! 1. requested where listed: a real commit on a CRTC that lists
//!    `OUT_FENCE_PTR` carries one entry, on that CRTC, with a non-null value;
//! 2. never on `TEST_ONLY`: a check request never carries it;
//! 3. absent property, no request: the request is the same as before;
//! 4. refusal: an out-fence required on a CRTC without the property is
//!    `BackendError::Rejected` for check and commit;
//! 5. at most one request per CRTC per commit, and no descriptor kept from a
//!    commit the kernel never saw.

mod common;

use std::fs::File;
use std::os::fd::OwnedFd;

use common::recorded;
use composition_core::planner::{plan, BufferLookup};
use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, Capabilities, Frame, Layer, Modifier, OutputId,
    PixelFormat, Plan, PlaneId, Rect, Size,
};
use composition_drm::fence::{
    property_id, FenceProperty, FenceTable, Purpose, IN_FENCE_FD, OUT_FENCE_PTR,
};
use composition_drm::outfence::OutFences;

struct Soc {
    name: &'static str,
    props: &'static str,
    probe: &'static str,
}

const SOCS: [Soc; 4] = [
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
    Soc {
        name: "i.MX8MP",
        props: include_str!("data/imx8mp-x2/props-2026-11-28.txt"),
        probe: include_str!("data/imx8mp-x2/probe-raw-2026-11-28.txt"),
    },
];

const PURPOSES: [Purpose; 2] = [Purpose::Check, Purpose::Commit];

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

fn lookup(list: &[(String, u32)], name: &str) -> Option<u32> {
    property_id(list.iter().map(|(n, id)| (n.as_str(), *id)), name)
}

/// The fence table the backend would build, with `OUT_FENCE_PTR` hidden on
/// the CRTCs for which `hide_crtc` is true.
fn table(soc: &Soc, hide_crtc: impl Fn(u32) -> bool) -> FenceTable {
    let (planes, crtcs) = parse_props(soc.props);
    let mut table = FenceTable::new();
    for (id, list) in &planes {
        table.set_plane(PlaneId(*id), lookup(list, IN_FENCE_FD));
    }
    for (id, list) in &crtcs {
        let found = lookup(list, OUT_FENCE_PTR).filter(|_| !hide_crtc(*id));
        table.set_output(OutputId(*id), found);
    }
    table
}

/// The recorded CRTCs with the `OUT_FENCE_PTR` id each lists.
fn crtcs(soc: &Soc) -> Vec<(u32, Option<u32>)> {
    let (_, crtcs) = parse_props(soc.props);
    crtcs
        .iter()
        .map(|(id, list)| (*id, lookup(list, OUT_FENCE_PTR)))
        .collect()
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

/// A frame of one background and one overlay for every output the planner
/// accepts it on: `(output, layers, plan)`.
fn frames(caps: &Capabilities) -> Vec<(OutputId, [Layer; 2], Plan)> {
    let mut out = Vec::new();
    for output in caps.outputs.iter() {
        let size = output.size;
        if size.width < 256 || size.height < 256 {
            continue;
        }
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
        let layers = [background, overlay];
        let frame = Frame {
            output: output.id,
            layers: &layers,
        };
        if let Ok(p) = plan(&frame, caps, &Buffers(size)) {
            out.push((output.id, layers, p));
        }
    }
    out
}

/// Any open descriptor; nothing here reaches a kernel.
fn stand_in() -> OwnedFd {
    File::open("/dev/null").unwrap().into()
}

/// The fence properties of one request as `check` / `commit` add them:
/// in-fences first, then the out-fence entry; the error if refused.
fn request(
    table: &FenceTable,
    outs: &OutFences,
    frame: &Frame<'_>,
    plan: &Plan,
    purpose: Purpose,
) -> Result<Vec<FenceProperty>, BackendError> {
    let in_fences = table.in_fences(frame, plan, purpose)?;
    let out = outs.request(table, frame.output, purpose)?;
    let mut list = in_fences.properties().to_vec();
    list.extend(out.as_ref().map(|o| o.property()));
    Ok(list)
}

fn out_entries(list: &[FenceProperty], out_id: u32) -> Vec<FenceProperty> {
    list.iter()
        .copied()
        .filter(|p| p.property == out_id)
        .collect()
}

#[test]
fn every_recorded_crtc_lists_out_fence_ptr() {
    // The premise of groups 1 and 5: every recorded CRTC lists it, so the
    // "absent" cases below are made in memory.
    for soc in &SOCS {
        let list = crtcs(soc);
        assert!(list.len() >= 2, "{}", soc.name);
        for (crtc, id) in list {
            assert!(id.is_some(), "{} crtc {crtc}", soc.name);
        }
    }
}

// Group 1: requested where listed.

#[test]
fn a_real_commit_requests_out_fence_ptr_on_every_crtc_that_lists_it() {
    for soc in &SOCS {
        let t = table(soc, |_| false);
        let outs = OutFences::new();
        for (crtc, id) in crtcs(soc) {
            let id = id.unwrap();
            let request = outs
                .request(&t, OutputId(crtc), Purpose::Commit)
                .unwrap()
                .unwrap_or_else(|| panic!("{} crtc {crtc}: no request", soc.name));
            assert_eq!(request.output(), OutputId(crtc));
            let p = request.property();
            assert_eq!(p.object, crtc, "{}", soc.name);
            assert_eq!(p.property, id, "{}", soc.name);
            assert_ne!(p.value, 0, "{}: a null pointer", soc.name);
            assert_eq!(p.value % 4, 0, "{}: an s32 is aligned", soc.name);
        }
    }
}

#[test]
fn a_planned_frame_commit_carries_the_out_fence_on_its_own_crtc() {
    let mut planned = 0;
    for soc in &SOCS {
        let caps = caps(soc);
        for (output, layers, plan) in frames(&caps) {
            planned += 1;
            let frame = Frame {
                output,
                layers: &layers,
            };
            let mut t = table(soc, |_| false);
            let out_id = t.output_out_fence(output).unwrap();
            for fenced in [false, true] {
                if fenced {
                    t.set_acquire_fence(OVERLAY, stand_in());
                }
                let list = request(&t, &OutFences::new(), &frame, &plan, Purpose::Commit)
                    .unwrap_or_else(|e| panic!("{} {output:?}: {e:?}", soc.name));
                let out = out_entries(&list, out_id);
                assert_eq!(out.len(), 1, "{} {output:?}", soc.name);
                assert_eq!(out[0].object, output.0, "{}", soc.name);
                // In-fence entries are only on planes, never on the CRTC.
                let in_count = list.iter().filter(|p| p.property != out_id).count();
                assert_eq!(in_count, usize::from(fenced), "{}", soc.name);
                assert!(list
                    .iter()
                    .filter(|p| p.property != out_id)
                    .all(|p| p.object != output.0));
            }
        }
    }
    assert!(planned >= 3, "frames planned on {planned} outputs only");
}

// Group 2: never on TEST_ONLY.

#[test]
fn a_check_never_requests_out_fence_ptr() {
    for soc in &SOCS {
        let t = table(soc, |_| false);
        for required in [false, true] {
            let mut outs = OutFences::new();
            for (crtc, _) in crtcs(soc) {
                outs.set_required(OutputId(crtc), required);
                let r = outs.request(&t, OutputId(crtc), Purpose::Check).unwrap();
                assert!(r.is_none(), "{} crtc {crtc} required {required}", soc.name);
            }
        }
    }
}

#[test]
fn a_planned_frame_check_carries_no_out_fence_entry() {
    for soc in &SOCS {
        let caps = caps(soc);
        for (output, layers, plan) in frames(&caps) {
            let frame = Frame {
                output,
                layers: &layers,
            };
            let mut t = table(soc, |_| false);
            t.set_acquire_fence(OVERLAY, stand_in());
            let out_id = t.output_out_fence(output).unwrap();
            let mut outs = OutFences::new();
            outs.set_required(output, true);
            let list = request(&t, &outs, &frame, &plan, Purpose::Check).unwrap();
            assert!(out_entries(&list, out_id).is_empty(), "{}", soc.name);
            assert_eq!(list.len(), 1, "{}: only the in-fence", soc.name);
        }
    }
}

// Group 3: absent property means no request.

#[test]
fn a_crtc_without_out_fence_ptr_gets_no_request() {
    for soc in &SOCS {
        for (hidden, _) in crtcs(soc) {
            let t = table(soc, |id| id == hidden);
            let outs = OutFences::new();
            for purpose in PURPOSES {
                let r = outs.request(&t, OutputId(hidden), purpose).unwrap();
                assert!(r.is_none(), "{} crtc {hidden} {purpose:?}", soc.name);
            }
            // The other CRTCs keep theirs.
            for (crtc, _) in crtcs(soc).into_iter().filter(|(c, _)| *c != hidden) {
                let r = outs.request(&t, OutputId(crtc), Purpose::Commit).unwrap();
                assert!(r.is_some(), "{} crtc {crtc}", soc.name);
            }
        }
        // An output the table does not know is treated as unlisted.
        let t = table(soc, |_| false);
        let r = OutFences::new().request(&t, OutputId(u32::MAX), Purpose::Commit);
        assert!(r.unwrap().is_none(), "{}", soc.name);
    }
}

#[test]
fn without_out_fence_ptr_the_request_is_the_same_as_before() {
    for soc in &SOCS {
        let caps = caps(soc);
        for (output, layers, plan) in frames(&caps) {
            let frame = Frame {
                output,
                layers: &layers,
            };
            for fenced in [false, true] {
                let mut t = table(soc, |id| id == output.0);
                if fenced {
                    t.set_acquire_fence(OVERLAY, stand_in());
                }
                for purpose in PURPOSES {
                    let before = t.in_fences(&frame, &plan, purpose).unwrap();
                    let list = request(&t, &OutFences::new(), &frame, &plan, purpose).unwrap();
                    // Same planes and properties as the in-fences alone.
                    let key = |l: &[FenceProperty]| -> Vec<(u32, u32)> {
                        l.iter().map(|p| (p.object, p.property)).collect()
                    };
                    assert_eq!(key(&list), key(before.properties()), "{}", soc.name);
                    assert_eq!(list.is_empty(), !fenced, "{}", soc.name);
                }
            }
        }
    }
}

// Group 4: refusal when an out-fence is required on a CRTC without it.

#[test]
fn a_required_out_fence_on_a_crtc_without_the_property_is_rejected() {
    for soc in &SOCS {
        for (hidden, _) in crtcs(soc) {
            let t = table(soc, |id| id == hidden);
            let mut outs = OutFences::new();
            outs.set_required(OutputId(hidden), true);
            assert!(outs.is_required(OutputId(hidden)));
            for purpose in PURPOSES {
                assert_eq!(
                    outs.request(&t, OutputId(hidden), purpose).unwrap_err(),
                    BackendError::Rejected,
                    "{} crtc {hidden} {purpose:?}",
                    soc.name
                );
            }
            // Required only there: another CRTC without the property is not
            // refused, and one with it is requested.
            let others: Vec<u32> = crtcs(soc)
                .into_iter()
                .map(|(c, _)| c)
                .filter(|c| *c != hidden)
                .collect();
            let t2 = table(soc, |_| true);
            for crtc in &others {
                assert!(outs
                    .request(&t2, OutputId(*crtc), Purpose::Commit)
                    .unwrap()
                    .is_none());
                assert!(outs
                    .request(&t, OutputId(*crtc), Purpose::Commit)
                    .unwrap()
                    .is_some());
            }
            // Lifting the requirement restores the unfenced behaviour.
            outs.set_required(OutputId(hidden), false);
            assert!(!outs.is_required(OutputId(hidden)));
            for purpose in PURPOSES {
                assert!(outs
                    .request(&t, OutputId(hidden), purpose)
                    .unwrap()
                    .is_none());
            }
        }
    }
}

#[test]
fn a_required_out_fence_refuses_the_whole_planned_frame_and_keeps_its_in_fences() {
    for soc in &SOCS {
        let caps = caps(soc);
        for (output, layers, plan) in frames(&caps) {
            let frame = Frame {
                output,
                layers: &layers,
            };
            let mut t = table(soc, |id| id == output.0);
            t.set_acquire_fence(OVERLAY, stand_in());
            let mut outs = OutFences::new();
            outs.set_required(output, true);
            for purpose in PURPOSES {
                assert_eq!(
                    request(&t, &outs, &frame, &plan, purpose).unwrap_err(),
                    BackendError::Rejected,
                    "{} {purpose:?}",
                    soc.name
                );
            }
            assert!(t.acquire_fence(OVERLAY).is_some(), "{}", soc.name);
            // Where the property is listed, the requirement is met.
            let listed = table(soc, |_| false);
            let r = outs.request(&listed, output, Purpose::Commit).unwrap();
            assert!(r.is_some(), "{}", soc.name);
        }
    }
}

// Group 5: at most one request per CRTC per commit.

#[test]
fn at_most_one_out_fence_entry_per_crtc_per_commit() {
    for soc in &SOCS {
        let caps = caps(soc);
        for (output, layers, plan) in frames(&caps) {
            let frame = Frame {
                output,
                layers: &layers,
            };
            let out_id = table(soc, |_| false).output_out_fence(output).unwrap();
            for hide in [false, true] {
                let mut t = table(soc, |id| hide && id == output.0);
                t.set_acquire_fence(BACKGROUND, stand_in());
                t.set_acquire_fence(OVERLAY, stand_in());
                for purpose in PURPOSES {
                    let list = request(&t, &OutFences::new(), &frame, &plan, purpose).unwrap();
                    let out = out_entries(&list, out_id);
                    let expected = usize::from(!hide && purpose == Purpose::Commit);
                    assert_eq!(out.len(), expected, "{} {purpose:?}", soc.name);
                    // Every entry is on a distinct (object, property).
                    let mut keys: Vec<_> = list.iter().map(|p| (p.object, p.property)).collect();
                    keys.sort_unstable();
                    keys.dedup();
                    assert_eq!(keys.len(), list.len(), "{}", soc.name);
                    // No out-fence entry on another CRTC.
                    assert!(out.iter().all(|p| p.object == output.0));
                }
            }
        }
    }
}

#[test]
fn each_commit_has_its_own_cell_and_keeps_nothing_the_kernel_did_not_write() {
    for soc in &SOCS {
        let t = table(soc, |_| false);
        let mut outs = OutFences::new();
        for (crtc, _) in crtcs(soc) {
            let output = OutputId(crtc);
            let a = outs.request(&t, output, Purpose::Commit).unwrap().unwrap();
            let b = outs.request(&t, output, Purpose::Commit).unwrap().unwrap();
            assert_ne!(a.property().value, b.property().value, "{}", soc.name);
            // Nothing reached a kernel, so the cells still hold -1: neither a
            // "successful" nor a failed commit leaves a descriptor behind.
            outs.committed(Some(a));
            outs.failed(Some(b));
            assert!(outs.out_fence(output).is_none(), "{}", soc.name);
            assert!(outs.take(output).is_none(), "{}", soc.name);
            outs.committed(None);
            outs.failed(None);
            outs.latched(output);
        }
        assert_eq!(outs.held(), 0, "{}", soc.name);
    }
}
