//! Prints what each `DriverProfile` adds to KMS capabilities, as a Markdown
//! table.
//!
//! Run with `cargo run -p composition-fake --example profile_table`.
//! `docs/driver-profile-table.md` holds this output.
//!
//! A profile has no data fields of its own: it is a function,
//! `DriverProfile::apply(&mut Capabilities)`. So the table is built by
//! applying each profile to the same neutral baseline and printing what
//! changed. The baseline stands for what KMS reports: a primary plane, two
//! overlays and a cursor plane, each with one linear and two non-linear
//! formats, three blend modes and two transforms. It is synthetic and is not
//! the capability set of any board. Only the public API is used.
//!
//! The evidence column is written here by hand. It names the documents that
//! the profile's rustdoc and module docs cite. It is not derived.

use composition_core::{
    BlendMode, Capabilities, FormatModifier, LayerTraits, Modifier, PixelFormat, PlaneCaps,
    PlaneId, PlaneKind, ResourceGroup, ScaleLimits, Size, Transform, Zpos,
};
use composition_drm::DriverProfile;

/// Every variant. The `match` in `evidence` has no wildcard, so a new variant
/// fails to compile there until it is handled; add it here too.
const PROFILES: [DriverProfile; 7] = [
    DriverProfile::Generic,
    DriverProfile::Imx95Dpu,
    DriverProfile::Stm32Ltdc,
    DriverProfile::Rk3588Vop2,
    DriverProfile::Vc4Hvs5,
    DriverProfile::Vc4Hvs6,
    DriverProfile::Imx8mpLcdifv3,
];

/// Broadcom T-tiled and SAND64 modifiers: the pairs `Vc4Hvs6` removes.
const T_TILED: Modifier = Modifier(0x07 << 56 | 1);
const SAND64: Modifier = Modifier(0x07 << 56 | 3);

/// Labels of the baseline planes, in order.
const LABELS: [&str; 4] = ["P", "O1", "O2", "C"];

/// Evidence documents per profile (hand-written, relative to `docs/`).
fn evidence(profile: DriverProfile) -> &'static str {
    match profile {
        DriverProfile::Generic => "none (only what KMS reports)",
        DriverProfile::Imx95Dpu => {
            "[imx95-dpu-source-6.6.md](imx95-dpu-source-6.6.md), \
             [platform-capabilities.md](platform-capabilities.md)"
        }
        DriverProfile::Stm32Ltdc => {
            "[stm32mp257-ltdc-board.md](stm32mp257-ltdc-board.md), \
             [docs/platform-capabilities.md (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc), \
             [stm32mp257-ltdc-source-full.md](stm32mp257-ltdc-source-full.md)"
        }
        DriverProfile::Rk3588Vop2 => {
            "[rk3588-vop2-limits-source.md](rk3588-vop2-limits-source.md), \
             [rk3588-mainline-source.md](rk3588-mainline-source.md), \
             [rk3588-dt-source.md](rk3588-dt-source.md)"
        }
        DriverProfile::Vc4Hvs5 => {
            "[vc4-hvs-scaling-source.md](vc4-hvs-scaling-source.md), \
             [vc4-hvs-lbm-upm-source.md](vc4-hvs-lbm-upm-source.md), \
             [docs/platform-capabilities.md (BCM2711 section)](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal)"
        }
        DriverProfile::Vc4Hvs6 => {
            "[vc4-hvs-scaling-source.md](vc4-hvs-scaling-source.md), \
             [vc4-hvs-lbm-upm-source.md](vc4-hvs-lbm-upm-source.md), \
             [docs/platform-capabilities.md (BCM2712 section)](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5)"
        }
        DriverProfile::Imx8mpLcdifv3 => {
            "[imx8mp-x2-board.md](imx8mp-x2-board.md), \
             [docs/platform-capabilities.md (i.MX8M Plus section)](platform-capabilities.md#nxp-imx8m-plus-lcdifv3), \
             [imx8mp-lcdif-source.md](imx8mp-lcdif-source.md)"
        }
    }
}

/// The neutral baseline: what a KMS probe could report before a profile.
fn baseline() -> Capabilities {
    let mut caps = Capabilities::default();
    let kinds = [
        PlaneKind::Primary,
        PlaneKind::Overlay,
        PlaneKind::Overlay,
        PlaneKind::Cursor,
    ];
    for (index, kind) in kinds.into_iter().enumerate() {
        let mut plane = PlaneCaps {
            id: PlaneId(index as u32),
            kind,
            outputs: 1,
            plane_alpha: true,
            blend_modes: BlendMode::Opaque.mask()
                | BlendMode::Premultiplied.mask()
                | BlendMode::Coverage.mask(),
            transforms: Transform::Normal.mask() | Transform::Rotate180.mask(),
            zpos: Zpos::Range { min: 0, max: 3 },
            ..PlaneCaps::default()
        };
        let pairs = [
            FormatModifier::linear(PixelFormat::ARGB8888),
            FormatModifier {
                format: PixelFormat::ARGB8888,
                modifier: T_TILED,
            },
            FormatModifier {
                format: PixelFormat::ARGB8888,
                modifier: SAND64,
            },
        ];
        for pair in pairs {
            plane.formats.push(pair).expect("baseline fits");
        }
        caps.planes.push(plane).expect("baseline fits");
    }
    caps
}

/// Joins `(label, text)` entries, merging neighbours with equal text.
fn grouped(entries: &[(&str, String)]) -> String {
    let mut parts: Vec<(Vec<&str>, &str)> = Vec::new();
    for (label, text) in entries {
        match parts.last_mut() {
            Some((labels, last)) if *last == text.as_str() => labels.push(label),
            _ => parts.push((vec![label], text)),
        }
    }
    parts
        .iter()
        .map(|(labels, text)| format!("{}: {text}", labels.join(",")))
        .collect::<Vec<_>>()
        .join("; ")
}

/// A 16.16 factor as text.
fn factor(fixed: u32) -> String {
    if fixed & 0xffff == 0 {
        format!("{}x", fixed >> 16)
    } else {
        format!("{:.3}x", f64::from(fixed) / 65536.0)
    }
}

fn scaling_text(scaling: Option<ScaleLimits>) -> String {
    match scaling {
        None => "none".to_string(),
        Some(s) if s.max_downscale <= 1 << 16 => {
            format!("up {}, no down", factor(s.max_upscale))
        }
        Some(s) => format!(
            "up {}, down {}",
            factor(s.max_upscale),
            factor(s.max_downscale)
        ),
    }
}

fn source_text(max: Option<Size>) -> String {
    max.map_or("none".to_string(), |s| format!("{}x{}", s.width, s.height))
}

fn blend_text(mask: u8) -> String {
    let names = [
        (BlendMode::Opaque, "opaque"),
        (BlendMode::Premultiplied, "premultiplied"),
        (BlendMode::Coverage, "coverage"),
    ];
    names
        .iter()
        .filter(|(mode, _)| mask & mode.mask() != 0)
        .map(|(_, name)| *name)
        .collect::<Vec<_>>()
        .join("+")
}

fn traits_text(traits: LayerTraits) -> String {
    let names = [
        (LayerTraits::SCALED_H, "scaled-h"),
        (LayerTraits::SCALED_V, "scaled-v"),
        (LayerTraits::YUV, "yuv"),
    ];
    let mut parts: Vec<&str> = names
        .iter()
        .filter(|(t, _)| traits.0 & t.0 != 0)
        .map(|(_, n)| *n)
        .collect();
    if parts.is_empty() {
        parts.push("any");
    }
    parts.join("/")
}

fn group_text(group: &ResourceGroup, plane_count: usize) -> String {
    let all = (1u64 << plane_count) - 1;
    let members = if u64::from(group.planes) == all {
        "all planes".to_string()
    } else {
        format!("planes {:#b}", group.planes)
    };
    format!(
        "{} x{} over {members}",
        traits_text(group.consumers),
        group.capacity
    )
}

/// One table row: what `profile` changed in `baseline()`.
fn row(profile: DriverProfile) -> String {
    let before = baseline();
    let mut after = before;
    profile.apply(&mut after);
    let old = before.planes.as_slice();
    let new = after.planes.as_slice();
    let n = old.len();

    let per_plane = |text: &dyn Fn(&PlaneCaps) -> String| -> Vec<(&str, String)> {
        (0..n).map(|i| (LABELS[i], text(&new[i]))).collect()
    };
    let scaling = per_plane(&|p| scaling_text(p.scaling));
    let sources = per_plane(&|p| source_text(p.max_source));
    let blend = per_plane(&|p| blend_text(p.blend_modes));

    let blend_changed = (0..n).any(|i| new[i].blend_modes != old[i].blend_modes);
    let transforms_changed = (0..n).any(|i| new[i].transforms != old[i].transforms);
    let structure_changed = new.len() != n
        || (0..n).any(|i| {
            new[i].kind != old[i].kind
                || new[i].outputs != old[i].outputs
                || new[i].zpos != old[i].zpos
                || new[i].plane_alpha != old[i].plane_alpha
        });
    let total: usize = old.iter().map(|p| p.formats.len()).sum();
    let removed = total - new.iter().map(|p| p.formats.len()).sum::<usize>();

    let groups = if after.resource_groups.as_slice().is_empty() {
        "none".to_string()
    } else {
        after
            .resource_groups
            .as_slice()
            .iter()
            .map(|g| group_text(g, n))
            .collect::<Vec<_>>()
            .join("; ")
    };
    let unchanged = || "unchanged".to_string();
    format!(
        "| `{profile:?}` | {} | {} | {} | {groups} | {} | {} | {} | {} |",
        if structure_changed {
            "changed".to_string()
        } else {
            unchanged()
        },
        grouped(&scaling),
        grouped(&sources),
        if blend_changed {
            grouped(&blend)
        } else {
            unchanged()
        },
        if transforms_changed {
            "changed".to_string()
        } else {
            unchanged()
        },
        if removed == 0 {
            unchanged()
        } else {
            format!("{removed} of {total} pairs removed")
        },
        evidence(profile),
    )
}

fn main() {
    println!(
        "| Profile | Plane count, types, zpos, alpha | Scaling per baseline plane | Largest source | Resource groups | Blend modes | Rotation/flip | Formats | Evidence docs |"
    );
    println!("| --- | --- | --- | --- | --- | --- | --- | --- | --- |");
    for profile in PROFILES {
        println!("{}", row(profile));
    }
}
