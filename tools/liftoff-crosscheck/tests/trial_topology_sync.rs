//! Drift guard: a board's `topologies/*.xcheck` (liftoff-crosscheck) and its
//! `crates/composition-fake/tests/data/trial-scenes/*.xcheck` (WP5 trial)
//! describe the same hardware. Both are read with the tool's own parser and
//! compared on the fields both carry: plane ids and types, format/modifier
//! pairs, the zpos definition and the rotation bits. State (`zpos_now`),
//! scaling, max_source, outputs, groups, buffers and frames are not compared.
//!
//! A difference that is there on purpose goes into `ALLOW` with a reason; a
//! real disagreement goes there too, marked `KNOWN DRIFT`, and is reported in
//! the handoff, not fixed here. An `ALLOW` entry that no longer matches any
//! difference fails the test, so the table cannot go stale.
//! Host only, no device.
#![forbid(unsafe_code)]

use liftoff_crosscheck::xcheck::{self, Plane, XCheck};
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

// provenance: synthetic
// This file holds no recorded board data: the board and file names below
// are only strings. The plane data is read at test time from the
// `.xcheck` files they name.
/// (board, topology file, trial file)
const PAIRS: [(&str, &str, &str); 4] = [
    ("rk3588", "rk3588-nanopc-t6", "rk3588-nanopc-t6"),
    ("rk3572", "rk3572-ok3572-c", "rk3572-ok3572c"),
    ("bcm2712", "bcm2712", "bcm2712-rpi5"),
    ("imx95", "imx95-observed", "imx95-verdin"),
];

/// (board, difference key, reason). A key is `plane <id> <field>` or
/// `planes` (the id/type set); a trailing `*` in the key matches any
/// continuation.
const ALLOW: &[(&str, &str, &str)] = &[];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn load(rel: &str) -> XCheck {
    let p = root().join(rel);
    let text = fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    xcheck::read(&text).unwrap_or_else(|e| panic!("{}: {e:?}", p.display()))
}

fn fmts(p: &Plane) -> BTreeSet<(String, u64)> {
    p.formats
        .iter()
        .map(|f| (String::from_utf8_lossy(&f.fourcc).into_owned(), f.modifier))
        .collect()
}

/// Every difference between the two files, as (key, detail).
fn diffs(topo: &XCheck, trial: &XCheck) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let ids = |x: &XCheck| -> Vec<(u32, String)> {
        let mut v: Vec<_> = x
            .planes
            .iter()
            .map(|p| (p.id, format!("{:?}", p.kind)))
            .collect();
        v.sort();
        v
    };
    if ids(topo) != ids(trial) {
        out.push((
            "planes".to_string(),
            format!("topology {:?} vs trial {:?}", ids(topo), ids(trial)),
        ));
    }
    for a in &topo.planes {
        let Some(b) = trial.planes.iter().find(|p| p.id == a.id) else {
            continue;
        };
        let key = |f: &str| format!("plane {} {f}", a.id);
        if a.zpos != b.zpos {
            out.push((key("zpos"), format!("{:?} vs {:?}", a.zpos, b.zpos)));
        }
        if a.transforms != b.transforms {
            out.push((
                key("rotation"),
                format!("{:#x} vs {:#x}", a.transforms, b.transforms),
            ));
        }
        let (fa, fb) = (fmts(a), fmts(b));
        if fa != fb {
            out.push((
                key("formats"),
                format!(
                    "only topology {}, only trial {}",
                    fa.difference(&fb).count(),
                    fb.difference(&fa).count()
                ),
            ));
        }
    }
    out
}

fn allowed(board: &str, key: &str) -> Option<usize> {
    ALLOW.iter().position(|(b, k, _)| {
        *b == board
            && match k.strip_suffix('*') {
                Some(prefix) => key.starts_with(prefix),
                None => *k == key,
            }
    })
}

#[test]
fn trial_and_topology_agree_on_shared_plane_data() {
    let mut used = BTreeSet::new();
    let mut bad = Vec::new();
    for (board, topo, trial) in PAIRS {
        let t = load(&format!("topologies/{topo}.xcheck"));
        let s = load(&format!(
            "../../crates/composition-fake/tests/data/trial-scenes/{trial}.xcheck"
        ));
        assert!(!t.planes.is_empty() && !s.planes.is_empty(), "{board}");
        for (key, detail) in diffs(&t, &s) {
            match allowed(board, &key) {
                Some(i) => {
                    used.insert(i);
                }
                None => bad.push(format!("{board}: {key}: {detail}")),
            }
        }
    }
    let stale: Vec<_> = (0..ALLOW.len()).filter(|i| !used.contains(i)).collect();
    assert!(
        bad.is_empty() && stale.is_empty(),
        "unallowed differences:\n{}\nstale ALLOW entries: {stale:?}",
        bad.join("\n")
    );
}

#[test]
fn allow_table_entries_carry_a_reason() {
    for (board, key, reason) in ALLOW {
        assert!(PAIRS.iter().any(|p| p.0 == *board), "{board}");
        assert!(
            !key.is_empty() && !reason.trim().is_empty(),
            "{board} {key}"
        );
    }
}
