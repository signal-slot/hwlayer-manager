//! Sweep of `OUT_FENCE_PTR` requests over every recorded topology
//! (`docs/sync-fences.md` §3.2, `docs/fences/out-fence-request.md`).
//!
//! Host tests only; no kernel, no hardware, no vkms. The files under
//! `tests/data` are found at run time (every `*.txt` below a topology
//! directory), so a new recording is covered without editing this file. A
//! file counts when it has a `crtc` block with at least one property line
//! (the `props` dumps; the probe files carry none). The fence table is
//! filled from the recording as the backend's discovery fills it.
//!
//! Per CRTC listing the property, a commit requests it once, on that CRTC,
//! and a check never does. Per CRTC without it (made in memory by removing
//! the entry), no request is made unless the output requires one, which is
//! `BackendError::Rejected`. One-by-one cases stay in `fence_out_request.rs`.

use std::fs;
use std::path::{Path, PathBuf};

use composition_core::{BackendError, OutputId, PlaneId};
use composition_drm::fence::{property_id, FenceTable, Purpose, IN_FENCE_FD, OUT_FENCE_PTR};
use composition_drm::outfence::OutFences;

type Props = Vec<(String, u32)>;
type Objects = Vec<(u32, Props)>;

/// `(planes, crtcs)` of a dump, each `(object id, properties)`.
fn parse(text: &str) -> (Objects, Objects) {
    #[derive(Clone, Copy)]
    enum Block {
        Plane,
        Crtc,
        Other,
    }
    let (mut planes, mut crtcs) = (Vec::new(), Vec::new());
    let mut block = Block::Other;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("plane ") {
            let id = rest.split(':').next().and_then(|s| s.parse().ok());
            match id {
                Some(id) => {
                    planes.push((id, Vec::new()));
                    block = Block::Plane;
                }
                None => block = Block::Other,
            }
        } else if let Some(rest) = line.strip_prefix("crtc ") {
            match rest.split(' ').next().and_then(|s| s.parse().ok()) {
                Some(id) => {
                    crtcs.push((id, Vec::new()));
                    block = Block::Crtc;
                }
                None => block = Block::Other,
            }
        } else if !line.starts_with(' ') {
            block = Block::Other;
        } else if let Some((name, rest)) = line.trim().split_once(" (id ") {
            let Some(id) = rest
                .split_once("):")
                .and_then(|(id, _)| id.parse::<u32>().ok())
            else {
                continue;
            };
            let entry = (name.to_string(), id);
            match block {
                Block::Plane => planes.last_mut().unwrap().1.push(entry),
                Block::Crtc => crtcs.last_mut().unwrap().1.push(entry),
                Block::Other => {}
            }
        }
    }
    (planes, crtcs)
}

fn lookup(list: &Props, name: &str) -> Option<u32> {
    property_id(list.iter().map(|(n, id)| (n.as_str(), *id)), name)
}

struct Recording {
    path: PathBuf,
    planes: Vec<(u32, Props)>,
    crtcs: Vec<(u32, Props)>,
}

impl Recording {
    /// The table the backend would build; `OUT_FENCE_PTR` is dropped on
    /// CRTCs for which `hide` is true.
    fn table(&self, hide: impl Fn(u32) -> bool) -> FenceTable {
        let mut table = FenceTable::new();
        for (id, list) in &self.planes {
            table.set_plane(PlaneId(*id), lookup(list, IN_FENCE_FD));
        }
        for (id, list) in &self.crtcs {
            table.set_output(
                OutputId(*id),
                lookup(list, OUT_FENCE_PTR).filter(|_| !hide(*id)),
            );
        }
        table
    }

    fn name(&self) -> String {
        self.path.display().to_string()
    }
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().is_some_and(|e| e == "txt") {
            out.push(path);
        }
    }
}

/// Every recording under `tests/data` that has CRTC properties.
fn recordings() -> Vec<Recording> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let mut files = Vec::new();
    collect(&root, &mut files);
    files
        .into_iter()
        .filter_map(|path| {
            let text = fs::read_to_string(&path).ok()?;
            let (planes, crtcs) = parse(&text);
            crtcs
                .iter()
                .any(|(_, l)| !l.is_empty())
                .then_some(Recording {
                    path,
                    planes,
                    crtcs,
                })
        })
        .collect()
}

#[test]
fn the_sweep_finds_the_recorded_topologies() {
    let found = recordings();
    // Four topologies are recorded today; more may be added.
    assert!(found.len() >= 4, "found {} recordings", found.len());
    for r in &found {
        assert!(!r.crtcs.is_empty(), "{}", r.name());
    }
}

#[test]
fn out_fence_is_requested_exactly_where_the_crtc_lists_it() {
    for r in recordings() {
        let table = r.table(|_| false);
        let outs = OutFences::new();
        for (crtc, list) in &r.crtcs {
            let listed = lookup(list, OUT_FENCE_PTR);
            assert_eq!(
                table.output_out_fence(OutputId(*crtc)),
                listed,
                "{}",
                r.name()
            );
            let commit = outs
                .request(&table, OutputId(*crtc), Purpose::Commit)
                .unwrap_or_else(|e| panic!("{} crtc {crtc}: {e:?}", r.name()));
            match listed {
                Some(id) => {
                    let p = commit
                        .unwrap_or_else(|| panic!("{} crtc {crtc}: not requested", r.name()))
                        .property();
                    assert_eq!((p.object, p.property), (*crtc, id), "{}", r.name());
                    assert_ne!(p.value, 0, "{} crtc {crtc}: null pointer", r.name());
                }
                None => assert!(commit.is_none(), "{} crtc {crtc}", r.name()),
            }
            // A check never requests it, whatever the CRTC lists.
            let check = outs.request(&table, OutputId(*crtc), Purpose::Check);
            assert!(check.unwrap().is_none(), "{} crtc {crtc}", r.name());
        }
    }
}

#[test]
fn a_required_out_fence_is_refused_exactly_where_the_property_is_absent() {
    for r in recordings() {
        let table = r.table(|_| false);
        for (crtc, list) in &r.crtcs {
            let mut outs = OutFences::new();
            outs.set_required(OutputId(*crtc), true);
            for purpose in [Purpose::Check, Purpose::Commit] {
                let got = outs.request(&table, OutputId(*crtc), purpose);
                if lookup(list, OUT_FENCE_PTR).is_some() {
                    assert!(got.is_ok(), "{} crtc {crtc} {purpose:?}", r.name());
                } else {
                    assert_eq!(
                        got.unwrap_err(),
                        BackendError::Rejected,
                        "{} crtc {crtc} {purpose:?}",
                        r.name()
                    );
                }
            }
        }
    }
}

#[test]
fn hiding_the_property_on_each_crtc_refuses_only_that_crtc() {
    for r in recordings() {
        for (hidden, _) in &r.crtcs {
            let table = r.table(|id| id == *hidden);
            for (crtc, list) in &r.crtcs {
                let listed = crtc != hidden && lookup(list, OUT_FENCE_PTR).is_some();
                let mut outs = OutFences::new();
                outs.set_required(OutputId(*crtc), true);
                let got = outs.request(&table, OutputId(*crtc), Purpose::Commit);
                if listed {
                    assert!(got.unwrap().is_some(), "{} crtc {crtc}", r.name());
                } else {
                    assert_eq!(
                        got.unwrap_err(),
                        BackendError::Rejected,
                        "{} hidden {hidden} crtc {crtc}",
                        r.name()
                    );
                }
                // Not required: a request where listed, none and no error
                // where absent.
                let plain = OutFences::new()
                    .request(&table, OutputId(*crtc), Purpose::Commit)
                    .unwrap();
                assert_eq!(plain.is_some(), listed, "{} crtc {crtc}", r.name());
            }
        }
    }
}

#[test]
fn an_output_the_recording_does_not_have_is_unlisted() {
    for r in recordings() {
        let table = r.table(|_| false);
        let none = OutFences::new().request(&table, OutputId(u32::MAX), Purpose::Commit);
        assert!(none.unwrap().is_none(), "{}", r.name());
        let mut outs = OutFences::new();
        outs.set_required(OutputId(u32::MAX), true);
        assert_eq!(
            outs.request(&table, OutputId(u32::MAX), Purpose::Commit)
                .unwrap_err(),
            BackendError::Rejected,
            "{}",
            r.name()
        );
    }
}
