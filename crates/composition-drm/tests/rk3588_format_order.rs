//! RK3588 `IN_FORMATS` order (RK Q1): where linear sits relative to AFBC, and
//! which pairs the `MAX_FORMATS` cap keeps.
//!
//! Data: the same recorded constants as `rk3588_format_cap.rs` (copied, since
//! integration tests cannot import each other): NanoPC-T6, observed
//! 2026-11-28, docs/rk3588-vop2-session-2026-11-28.md.
//! - Cluster: 14 formats x 9 AFBC modifiers = 126 pairs, modifier-major,
//!   no linear entry at all.
//! - Esmart: 21 linear pairs.
//!
//! Two cuts are checked: `kernel_order_cut` (plain truncation in blob order)
//! and `backend_cut` (what `DrmBackend::from_fd` does: stable sort with linear
//! first, then truncation; restated here because the parser is private).
//!
//! FINDING (not fixed here; `MAX_FORMATS` is a composition-core decision):
//! Cluster planes list no linear pair, so "linear first" never applies to them;
//! the cap drops 94 of 126 pairs and hides six of the nine AFBC modifiers.
//! Linear XRGB8888/ARGB8888 survive only on Esmart planes; no Cluster plane
//! lists them, so the cap drops none, but none exists to keep either.

use composition_core::limits::MAX_FORMATS;
use composition_core::{FormatModifier, Modifier, PixelFormat, PlaneCaps};

const CLUSTER_FORMATS: [&str; 14] = [
    "XR30", "XB30", "XR24", "AR24", "XB24", "AB24", "RG24", "BG24", "RG16", "BG16", "YU08", "YU10",
    "YUYV", "Y210",
];

const CLUSTER_MODIFIERS: [u64; 9] = [
    0x0800_0000_0000_0001,
    0x0800_0000_0000_0041,
    0x0800_0000_0000_0011,
    0x0800_0000_0000_0081,
    0x0800_0000_0000_0051,
    0x0800_0000_0000_00c1,
    0x0800_0000_0000_0091,
    0x0800_0000_0000_00d1,
    0x0800_0000_0000_0071,
];

const ESMART_FORMATS: [&str; 21] = [
    "XR24", "AR24", "XB24", "AB24", "RG24", "BG24", "RG16", "BG16", "NV12", "NV21", "NV16", "NV61",
    "NV20", "NV24", "NV42", "NV30", "NV15", "YVYU", "VYUY", "YUYV", "UYVY",
];

fn fourcc(name: &str) -> PixelFormat {
    let b: [u8; 4] = name.as_bytes().try_into().expect("four characters");
    PixelFormat::fourcc(&b)
}

fn cluster_blob() -> Vec<FormatModifier> {
    CLUSTER_MODIFIERS
        .iter()
        .flat_map(|m| {
            CLUSTER_FORMATS.iter().map(move |f| FormatModifier {
                format: fourcc(f),
                modifier: Modifier(*m),
            })
        })
        .collect()
}

fn esmart_blob() -> Vec<FormatModifier> {
    ESMART_FORMATS
        .iter()
        .map(|f| FormatModifier::linear(fourcc(f)))
        .collect()
}

fn push_capped(pairs: impl IntoIterator<Item = FormatModifier>) -> Vec<FormatModifier> {
    let mut caps = PlaneCaps::default();
    for pair in pairs.into_iter().take(MAX_FORMATS) {
        let _ = caps.formats.push(pair);
    }
    caps.formats.as_slice().to_vec()
}

fn kernel_order_cut(blob: &[FormatModifier]) -> Vec<FormatModifier> {
    push_capped(blob.iter().copied())
}

fn backend_cut(mut blob: Vec<FormatModifier>) -> Vec<FormatModifier> {
    blob.sort_by_key(|p| p.modifier != Modifier::LINEAR);
    push_capped(blob)
}

fn first_linear(blob: &[FormatModifier]) -> Option<usize> {
    blob.iter().position(|p| p.modifier == Modifier::LINEAR)
}

fn first_afbc(blob: &[FormatModifier]) -> Option<usize> {
    blob.iter()
        .position(|p| CLUSTER_MODIFIERS.contains(&p.modifier.0))
}

fn is_xr_ar_linear(p: &FormatModifier) -> bool {
    p.modifier == Modifier::LINEAR && (p.format == fourcc("XR24") || p.format == fourcc("AR24"))
}

#[test]
fn cluster_has_afbc_first_and_no_linear() {
    let blob = cluster_blob();
    assert_eq!(first_linear(&blob), None);
    assert_eq!(first_afbc(&blob), Some(0));
}

#[test]
fn esmart_has_linear_first_and_no_afbc() {
    let blob = esmart_blob();
    assert_eq!(first_linear(&blob), Some(0));
    assert_eq!(first_afbc(&blob), None);
}

#[test]
fn cluster_cut_in_kernel_order_keeps_the_prefix_only() {
    let blob = cluster_blob();
    let kept = kernel_order_cut(&blob);
    assert_eq!(kept.as_slice(), &blob[..MAX_FORMATS]);
    let count = |m: u64| kept.iter().filter(|p| p.modifier == Modifier(m)).count();
    assert_eq!(count(CLUSTER_MODIFIERS[0]), 14);
    assert_eq!(count(CLUSTER_MODIFIERS[1]), 14);
    assert_eq!(count(CLUSTER_MODIFIERS[2]), 4);
    for m in &CLUSTER_MODIFIERS[3..] {
        assert_eq!(count(*m), 0, "{m:#x}");
    }
    // Finding: 94 pairs are dropped, hiding six AFBC modifiers.
    assert_eq!(blob.len() - kept.len(), 94);
}

#[test]
fn backend_sort_changes_nothing_for_cluster() {
    let blob = cluster_blob();
    assert_eq!(backend_cut(blob.clone()), kernel_order_cut(&blob));
}

#[test]
fn esmart_survives_in_full_under_both_cuts() {
    let blob = esmart_blob();
    assert_eq!(kernel_order_cut(&blob), blob);
    assert_eq!(backend_cut(blob.clone()), blob);
}

#[test]
fn linear_xrgb_argb_survive_where_listed() {
    let esmart = esmart_blob();
    let listed = esmart.iter().filter(|p| is_xr_ar_linear(p)).count();
    assert_eq!(listed, 2);
    for kept in [kernel_order_cut(&esmart), backend_cut(esmart.clone())] {
        assert_eq!(kept.iter().filter(|p| is_xr_ar_linear(p)).count(), listed);
    }
    // Cluster lists none, so the cap cannot drop any; none is kept either.
    let cluster = cluster_blob();
    assert_eq!(cluster.iter().filter(|p| is_xr_ar_linear(p)).count(), 0);
    let kept = backend_cut(cluster);
    assert_eq!(kept.iter().filter(|p| is_xr_ar_linear(p)).count(), 0);
}
