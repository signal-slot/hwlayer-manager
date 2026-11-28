//! `IN_FENCE_FD` / `OUT_FENCE_PTR` support the backend reports on every
//! recorded topology, against the recorded data and
//! `docs/fences/property-presence.md`.
//!
//! Host test only. A `DrmBackend` needs a device, so the support the backend
//! reports is read from a [`FenceTable`] filled the way the backend's own
//! discovery fills it: [`property_id`] over the property names the object
//! lists, which `plane_in_fence_supported` and `output_out_fence_supported`
//! answer from (`is_some()`). The names come from the recorded files under
//! `tests/data/*/`: every `.txt` there that has plane or CRTC sections is a
//! topology, found at run time, so a new recording is covered without
//! editing this file. The ids are not in every format, so a listed property
//! gets a placeholder id; only presence is compared. None of this is a
//! hardware or vkms result.
//!
//! The doc is read as well: each table row naming a recorded file must give
//! the same `N/M: ids` cells as the data, and each topology must have a row.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use composition_core::{OutputId, PlaneId};
use composition_drm::fence::{property_id, FenceTable, IN_FENCE_FD, OUT_FENCE_PTR};

const DOC: &str = include_str!("../../../docs/fences/property-presence.md");

/// One recorded file: per object its id and whether it lists the property.
struct Topology {
    name: String,
    planes: Vec<(u32, Vec<String>)>,
    crtcs: Vec<(u32, Vec<String>)>,
}

/// Reads plane and CRTC sections as `scripts/check-fence-presence.sh` does:
/// a `plane N` (followed by `:` or ` type`) or `crtc N (index|active|inactive`
/// line opens one, any other unindented line closes it, and indented lines
/// whose first word is the property name belong to it.
fn parse(name: &str, text: &str) -> Topology {
    enum Sec {
        None,
        Plane,
        Crtc,
    }
    let mut t = Topology {
        name: name.to_string(),
        planes: Vec::new(),
        crtcs: Vec::new(),
    };
    let mut sec = Sec::None;
    for line in text.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let id = || {
            words
                .get(1)
                .map(|w| w.trim_end_matches(':'))
                .and_then(|w| w.parse::<u32>().ok())
        };
        if !line.starts_with([' ', '\t']) {
            let plane = words.first() == Some(&"plane")
                && id().is_some()
                && (words.get(1).is_some_and(|w| w.ends_with(':'))
                    || words.get(2) == Some(&"type"));
            let crtc = words.first() == Some(&"crtc")
                && id().is_some()
                && matches!(
                    words.get(2),
                    Some(&"(index") | Some(&"active") | Some(&"inactive")
                );
            if plane {
                t.planes.push((id().unwrap(), Vec::new()));
                sec = Sec::Plane;
            } else if crtc {
                t.crtcs.push((id().unwrap(), Vec::new()));
                sec = Sec::Crtc;
            } else {
                sec = Sec::None;
            }
        } else if let Some(first) = words.first() {
            let prop = first.split([':', '(']).next().unwrap().to_string();
            match sec {
                Sec::Plane => t.planes.last_mut().unwrap().1.push(prop),
                Sec::Crtc => t.crtcs.last_mut().unwrap().1.push(prop),
                Sec::None => {}
            }
        }
    }
    t
}

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data")
}

/// Every recorded `.txt` with plane or CRTC sections, as
/// `crates/composition-drm/tests/data/<dir>/<file>`.
fn topologies() -> Vec<Topology> {
    let mut out = Vec::new();
    let mut dirs: Vec<_> = fs::read_dir(data_dir())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    for dir in dirs {
        let mut files: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "txt"))
            .collect();
        files.sort();
        for file in files {
            let text = fs::read_to_string(&file).unwrap();
            let name = format!(
                "crates/composition-drm/tests/data/{}/{}",
                dir.file_name().unwrap().to_string_lossy(),
                file.file_name().unwrap().to_string_lossy()
            );
            let t = parse(&name, &text);
            if !t.planes.is_empty() || !t.crtcs.is_empty() {
                out.push(t);
            }
        }
    }
    out
}

/// The fence table the backend's discovery would build for `t`.
fn table(t: &Topology) -> FenceTable {
    let lookup = |list: &[String], name| property_id(list.iter().map(|n| (n.as_str(), 1)), name);
    let mut table = FenceTable::new();
    for (id, list) in &t.planes {
        table.set_plane(PlaneId(*id), lookup(list, IN_FENCE_FD));
    }
    for (id, list) in &t.crtcs {
        table.set_output(OutputId(*id), lookup(list, OUT_FENCE_PTR));
    }
    table
}

/// `N/M: ids` as the doc and script write it, from the reported support.
fn cell(supported: &[u32], total: usize) -> String {
    let ids: Vec<String> = supported.iter().map(u32::to_string).collect();
    if ids.is_empty() {
        format!("0/{total}")
    } else {
        format!("{}/{total}: {}", ids.len(), ids.join(" "))
    }
}

/// Doc rows: file path to its (planes, CRTCs) cells.
fn doc_rows() -> Vec<(String, String, String)> {
    let mut rows = Vec::new();
    for line in DOC.lines().filter(|l| l.starts_with('|')) {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        // "", SoC, board, file, date, planes, CRTCs, tag, ""
        if cells.len() < 8 {
            continue;
        }
        let path = cells[3].trim_matches('`');
        if path.starts_with("crates/composition-drm/tests/data/") {
            rows.push((path.to_string(), cells[5].to_string(), cells[6].to_string()));
        }
    }
    rows
}

#[test]
fn there_are_recorded_topologies_to_check() {
    let all = topologies();
    assert!(
        all.len() >= 3,
        "found only {} recorded topologies under tests/data",
        all.len()
    );
}

#[test]
fn backend_support_matches_the_data_on_every_recorded_topology() {
    for t in topologies() {
        let table = table(&t);
        for (id, list) in &t.planes {
            let listed = list.iter().any(|n| n == IN_FENCE_FD);
            assert_eq!(
                table.plane_in_fence(PlaneId(*id)).is_some(),
                listed,
                "{}: plane {id}: backend reports IN_FENCE_FD support {} but the recording {} it",
                t.name,
                !listed,
                if listed { "lists" } else { "does not list" }
            );
        }
        for (id, list) in &t.crtcs {
            let listed = list.iter().any(|n| n == OUT_FENCE_PTR);
            assert_eq!(
                table.output_out_fence(OutputId(*id)).is_some(),
                listed,
                "{}: crtc {id}: backend reports OUT_FENCE_PTR support {} but the recording {} it",
                t.name,
                !listed,
                if listed { "lists" } else { "does not list" }
            );
        }
    }
}

#[test]
fn the_presence_doc_has_a_matching_row_for_every_recorded_topology() {
    let rows = doc_rows();
    let mut seen = BTreeSet::new();
    for t in topologies() {
        let table = table(&t);
        let planes: Vec<u32> = t
            .planes
            .iter()
            .map(|(id, _)| *id)
            .filter(|id| table.plane_in_fence(PlaneId(*id)).is_some())
            .collect();
        let crtcs: Vec<u32> = t
            .crtcs
            .iter()
            .map(|(id, _)| *id)
            .filter(|id| table.output_out_fence(OutputId(*id)).is_some())
            .collect();
        let want = (cell(&planes, t.planes.len()), cell(&crtcs, t.crtcs.len()));
        let row = rows.iter().find(|(path, _, _)| *path == t.name);
        let Some((_, doc_planes, doc_crtcs)) = row else {
            panic!(
                "{}: no row in docs/fences/property-presence.md (backend reports planes `{}`, CRTCs `{}`)",
                t.name, want.0, want.1
            );
        };
        assert_eq!(
            (doc_planes.as_str(), doc_crtcs.as_str()),
            (want.0.as_str(), want.1.as_str()),
            "{}: docs/fences/property-presence.md disagrees with the backend's reported support",
            t.name
        );
        seen.insert(t.name.clone());
    }
    for (path, _, _) in &rows {
        assert!(
            seen.contains(path),
            "doc row for {path} has no recorded topology listing planes or CRTCs"
        );
    }
}
