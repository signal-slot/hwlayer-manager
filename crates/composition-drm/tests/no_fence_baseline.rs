//! Baseline: a commit without fences carries no fence properties.
//!
//! `DrmBackend::request` builds the atomic request, but it is private and needs
//! an opened device, so no public API exposes a commit's property list without
//! one. This test therefore checks two things that are observable on the host:
//!
//! 1. Every recorded topology (`tests/data/*/props-*.txt`) does list
//!    `IN_FENCE_FD` on its planes and `OUT_FENCE_PTR` on its CRTCs, so the
//!    absence of fences in a commit is the backend's choice, not a lack of
//!    driver support.
//! 2. The backend source never looks up either property by name. A request can
//!    only carry a property whose id was looked up by name, so without a lookup
//!    no plane gets `IN_FENCE_FD` and no CRTC gets `OUT_FENCE_PTR`.
//!
//! Host-only evidence; nothing here ran on a device or on vkms. When the fence
//! item adds the lookups, check 2 is expected to fail and must be adapted to
//! assert that they are only used when a fence is given.

const TOPOLOGIES: [(&str, &str); 3] = [
    ("rk3588", include_str!("data/rk3588/props-2026-11-27.txt")),
    ("bcm2711", include_str!("data/bcm2711/props-2026-11-27.txt")),
    ("bcm2712", include_str!("data/bcm2712/props-2026-11-27.txt")),
];

/// Counts the objects of `kind` in a `props` dump, and how many of them list
/// the property `name`.
fn listed(dump: &str, kind: &str, name: &str) -> (usize, usize) {
    let prefix = format!("{name} (id ");
    let (mut objects, mut with) = (0, 0);
    let mut in_kind = false;
    let mut found = false;
    for line in dump.lines() {
        if !line.starts_with(' ') && !line.starts_with('#') {
            if in_kind && found {
                with += 1;
            }
            in_kind = line.split_whitespace().next() == Some(kind);
            found = false;
            if in_kind {
                objects += 1;
            }
        } else if in_kind && line.trim_start().starts_with(&prefix) {
            found = true;
        }
    }
    if in_kind && found {
        with += 1;
    }
    (objects, with)
}

#[test]
fn recorded_topologies_offer_fence_properties_on_every_plane_and_crtc() {
    for (name, dump) in TOPOLOGIES {
        let (planes, with_in) = listed(dump, "plane", "IN_FENCE_FD");
        assert!(planes > 0, "{name}: no planes parsed");
        assert_eq!(planes, with_in, "{name}: IN_FENCE_FD on every plane");
        let (crtcs, with_out) = listed(dump, "crtc", "OUT_FENCE_PTR");
        assert!(crtcs > 0, "{name}: no CRTCs parsed");
        assert_eq!(crtcs, with_out, "{name}: OUT_FENCE_PTR on every CRTC");
    }
}

#[test]
fn backend_source_never_looks_up_a_fence_property() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for (n, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap();
            for prop in ["IN_FENCE_FD", "OUT_FENCE_PTR"] {
                assert!(
                    !code.contains(prop),
                    "{}:{}: {prop} appears in code",
                    path.display(),
                    n + 1
                );
            }
        }
    }
}
