//! RK Q8 on the recorded NanoPC-T6 (RK3588, VOP2): do Cluster `win1` and
//! Esmart multi-area become DRM planes? The recording says no: one plane per
//! window, eight planes.
//!
//! `plane_types_rk3588.rs` already asserts the eight plane ids, their types,
//! `possible_crtcs`, the identical property set, and that no plane is of type
//! Cursor. This file does not repeat those. It covers what that file leaves
//! out: the per-window mapping (each plane id carries one window name from the
//! recorded debugfs `state` dump, one name per window, four Cluster and four
//! Esmart, in id order), that the window class named there agrees with the
//! class seen through KMS (an AFBC modifier in `IN_FORMATS` means Cluster),
//! and that no extra plane, name or id matches a Cluster `win1` or an Esmart
//! sub-area.
//!
//! Recorded facts (observed 2026-11-27 props, 2026-11-28 debugfs state; kernel
//! 6.18.55-current-rockchip64): `tests/data/rk3588/props-2026-11-27.txt` and
//! `tests/data/rk3588/debugfs-2026-11-28-state.txt`. No recorded fact
//! contradicts the source predictions quoted below.

use std::collections::BTreeMap;

const PROPS: &str = include_str!("data/rk3588/props-2026-11-27.txt");
const STATE: &str = include_str!("data/rk3588/debugfs-2026-11-28-state.txt");

/// Plane id -> window name from the debugfs `state` dump (`plane[ID]: NAME`).
fn named_planes() -> BTreeMap<u32, String> {
    STATE
        .lines()
        .filter_map(|l| l.strip_prefix("plane["))
        .map(|rest| {
            let (id, name) = rest.split_once("]: ").expect("plane header");
            (id.parse().expect("plane id"), name.trim().to_string())
        })
        .collect()
}

/// Plane ids of the `props` dump that list an ARM (AFBC) modifier.
fn afbc_plane_ids() -> Vec<u32> {
    let mut out = Vec::new();
    let mut current = 0;
    for line in PROPS.lines() {
        if let Some(rest) = line.strip_prefix("plane ") {
            current = rest.split(':').next().unwrap().parse().unwrap();
        } else if let Some(m) = line.trim_start().strip_prefix("modifier 0x") {
            // Vendor id is the top byte of the modifier; ARM is 0x08.
            if m.starts_with("08") && !out.contains(&current) {
                out.push(current);
            }
        }
    }
    out
}

fn props_plane_ids() -> Vec<u32> {
    PROPS
        .lines()
        .filter_map(|l| l.strip_prefix("plane "))
        .map(|r| r.split(':').next().unwrap().parse().unwrap())
        .collect()
}

#[test]
fn eight_planes_one_per_window() {
    // docs/rk3588-window-class-source.md: "Result: the RK3588 exposes 8 planes
    // (4 Cluster + 4 Esmart)" and "`registered_num_wins = win_size` ... so no
    // extra plane can appear".
    // docs/rk3588-vop2-multiarea-source.md: "so exactly 8 planes exist."
    let named = named_planes();
    assert_eq!(named.len(), 8);
    // The state dump and the props dump list the same planes.
    assert_eq!(named.keys().copied().collect::<Vec<_>>(), props_plane_ids());
    // One name per plane: no window appears twice.
    let mut names: Vec<_> = named.values().cloned().collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), 8);
}

#[test]
fn window_names_map_to_ids_in_table_order() {
    // docs/rk3588-window-class-source.md: "The window table has exactly eight
    // entries for RK3588, named `Cluster0-win0` .. `Cluster3-win0` and
    // `Esmart0-win0` .. `Esmart3-win0`".
    let expected: Vec<(u32, &str)> = vec![
        (33, "Cluster0-win0"),
        (39, "Cluster1-win0"),
        (45, "Cluster2-win0"),
        (51, "Cluster3-win0"),
        (57, "Esmart0-win0"),
        (63, "Esmart1-win0"),
        (69, "Esmart2-win0"),
        (75, "Esmart3-win0"),
    ];
    let named = named_planes();
    let got: Vec<(u32, &str)> = named.iter().map(|(i, n)| (*i, n.as_str())).collect();
    assert_eq!(got, expected);
}

#[test]
fn no_win1_and_no_sub_area_plane() {
    // docs/rk3588-window-class-source.md: "There is no `win1` entry and no
    // multi-area entry."
    // docs/rk3588-vop2-multiarea-source.md: "Cluster win1 and Esmart
    // multi-area do **not** become DRM planes; each of the 8 windows is one
    // plane."
    let named = named_planes();
    for (id, name) in &named {
        assert!(name.ends_with("-win0"), "plane {id} is named {name}");
        assert!(!name.contains("win1"), "plane {id} is named {name}");
        // The vendor tree adds Esmart sub-areas as extra windows; none here.
        assert!(
            !name.contains("area") && !name.contains("sub"),
            "plane {id} is named {name}"
        );
    }
    // Vendor develop-6.1 with `support-multi-area` would register up to 24
    // windows (multiarea doc, "Inferred"); the recording has 8, the mainline
    // count: ids stay on the 6-step grid 33..=75 with no gap filled by a
    // sub-window.
    let ids: Vec<u32> = named.keys().copied().collect();
    assert_eq!(ids, (0..8).map(|n| 33 + 6 * n).collect::<Vec<u32>>());
}

#[test]
fn kms_visible_class_agrees_with_the_window_name() {
    // docs/rk3588-window-class-source.md (Q3): class is recognised through
    // KMS by the AFBC modifier only; names are visible via debugfs.
    // docs/rk3588-vop2-multiarea-source.md: Cluster entries carry
    // `WIN_FEATURE_AFBDC`, Esmart entries do not.
    let afbc = afbc_plane_ids();
    let named = named_planes();
    for (id, name) in &named {
        let is_cluster = name.starts_with("Cluster");
        assert_eq!(afbc.contains(id), is_cluster, "plane {id} ({name})");
    }
    assert_eq!(afbc.len(), 4);
}
