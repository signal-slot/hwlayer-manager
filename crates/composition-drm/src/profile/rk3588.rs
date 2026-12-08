//! Rockchip RK3588 VOP2 constraints (driver `rockchip`, mainline).
//!
//! Tags: **observed <date>** = through KMS or `TEST_ONLY` on the NanoPC-T6
//! (kernel `6.18.55-current-rockchip64`, data in
//! `crates/composition-drm/tests/data/rk3588/`); **source** = read from
//! mainline v6.18 (`docs/rk3588-mainline-source.md`,
//! `docs/rk3588-vop2-limits-source.md`, `docs/rk3588-dt-source.md`; files
//! `rockchip_drm_vop2.c` = `V2C`, `rockchip_vop2_reg.c` = `REG`), or from
//! vendor develop-6.1 @ 77168c8d5ab82399f65a80e9f807b50ba37cf483 where it says
//! so; **inferred** = concluded, neither seen nor stated. Precedence: board
//! measurement, then mainline v6.18, then vendor 6.1. The vendor figures of
//! `docs/rk3588-backend-design.md` §4 (Cluster 4x, 4096x7680, AFBC-only
//! rotation) belong to that other kernel and are not used.
//!
//! - Eight windows, four Cluster and four Esmart, each one KMS plane: observed
//!   2026-11-27 (8 planes), source (`REG:1121-1268`). Every plane keeps the
//!   outputs mask, zpos range 0..=7, plane alpha and blend modes KMS reported
//!   (observed 2026-11-27); the profile does not touch them.
//! - Window class: a plane whose formats carry an Arm (vendor `0x08`, AFBC)
//!   modifier is Cluster, any other is Esmart. Observed 2026-11-27: every
//!   Cluster pair is AFBC, no Esmart pair is; source: only Cluster rows use
//!   `format_modifiers_afbc` (`REG:203-239`). KMS names neither class, and
//!   plane type or object id do not tell it (two Cluster planes are
//!   overlays, observed 2026-11-27), so ids are never used. The first-32
//!   cut keeps linear pairs first; a Cluster plane would be taken for Esmart
//!   only if it listed 32 or more linear pairs, which mainline Cluster does
//!   not (no `LINEAR` in its list: source; observed 2026-11-27: 0 linear of
//!   126). The limits below are the same for both classes on this kernel,
//!   so a wrong class changes nothing today (inferred).
//! - Scaling, both classes, up to 8x per axis: observed 2026-11-27 (every
//!   probed plane, Cluster and Esmart, accepted 8.0 on h, v and both and
//!   refused 8.0039 with ERANGE) and source (`max_scale = 8`, `V2C:1004-1005`,
//!   one bound for every window). `max_upscale` = `8 << 16`.
//! - Downscaling up to 8x per axis (`max_downscale` = `8 << 16`): source
//!   (`min_scale = 1/8`, `V2C:1004-1005`) and observed 2026-12-07
//!   (`downscale_probe`, `TEST_ONLY`,
//!   `docs/rk3588-vop2-session-downscale-2026-12-07.md`): Cluster plane 33
//!   and Esmart plane 57 accepted 8.0 on h, v and both (240x135 from
//!   1920x1080) and refused every ratio above it with ERANGE (239 wide or 134
//!   high), the two classes identical. The claim equals the measured edge.
//! - The per-window table factors (Cluster 4, Esmart 8, `REG:1136-1137`,
//!   `REG:1212-1213`) are read by no code (source), so the kernel accepts up
//!   to 8x on Cluster too, and so did the board (observed 2026-11-27). Picture
//!   quality of a Cluster window scaled beyond 4x was not looked at; it is
//!   **not modelled** (inferred: `TEST_ONLY` cannot catch it either).
//! - Plane 39 (a Cluster primary that cannot reach the connected CRTC) was not
//!   scaled on the board (observed 2026-11-27); it gets the Cluster values
//!   by class (inferred).
//! - `max_source` 4096x4320 on both classes: source (`max_input`,
//!   `REG:2525`, checked in `V2C:1042-1051` for every window, no per-class
//!   limit). Not measured on the board. The vendor 4096x7680 is not used.
//! - Transforms, per window class, set to exactly the measured set (any
//!   bit KMS reported is replaced, so no unmeasured bit survives): Cluster
//!   rotate-0, rotate-90, rotate-270, reflect-x and reflect-y; Esmart
//!   rotate-0 and reflect-y. Observed 2026-11-28 (`rotation_probe`,
//!   `TEST_ONLY`, `docs/rk3588-vop2-session-rotation-2026-11-28.md`,
//!   `tests/data/rk3588/rotation-session-2026-11-28.txt`): Cluster planes
//!   33, 45 and 51 accepted those five and refused rotate-180 with EINVAL;
//!   Esmart planes 57, 63, 69 and 75 accepted only rotate-0 and reflect-y.
//!   Matches source (Cluster rotate 90/270 and reflect X/Y, Esmart reflect
//!   Y: `REG:1131-1132`, `REG:1207`). The class comes from the AFBC test
//!   above; the session's class was taken from the accepted set (inferred),
//!   and both agree on the recorded planes (inferred: the Cluster planes
//!   are the ones listing AFBC, observed 2026-11-27).
//! - Cluster plane 39 (no active CRTC reachable) was skipped by the probe
//!   (observed 2026-11-28); it gets the Cluster set by class (inferred).
//!   Combined values (rotate-90 with reflect-x, reflect-x with reflect-y)
//!   were accepted on Cluster (observed 2026-11-28) but the core mask has
//!   no combined bits, so nothing is claimed for them (inferred). Whether
//!   a Cluster rotation needs an AFBC buffer is not modelled; every Cluster
//!   format is AFBC on this kernel (observed 2026-11-27), so the planner
//!   cannot pair a rotation with a linear Cluster buffer (inferred).
//! - Formats and modifiers stay as KMS listed them: Cluster 14 formats under
//!   9 AFBC modifiers (126 pairs, no linear, no NV12), Esmart 21 linear
//!   formats including NV12 (observed 2026-11-27). Only the first 32 pairs of
//!   a Cluster plane are kept by the backend (`MAX_FORMATS`), observed
//!   2026-11-27 in the probe output; the profile does not change the cut.
//! - No shared scaler: each window has its own scaler registers (source).
//! - At most 4 planes per frame, one resource group of every layer over every
//!   plane. Observed 2026-11-27 (`tests/data/rk3588/sweep-combos-2026-11-27.txt`,
//!   `COMBO_MAX accepted_k=4` on CRTC 81): all 20 four-plane sets of the 7
//!   planes that reach the output passed `TEST_ONLY`, all 15 five-, 6 six-
//!   and 1 seven-plane sets were refused with EINVAL; full-screen 1:1 layers,
//!   Cluster and Esmart mixed. The scaled runs (`sweep-combos-scaled-...`,
//!   v 2x, h 2x, h 0.5) gave the same boundary. Source: the CRTC check
//!   refuses more than `vp->nlayers = win_size / nvps` planes with `-EINVAL`
//!   (`V2C:2483`, `V2C:1816-1835`, `docs/rk3588-dt-source.md`), and `nvps`
//!   counts the video ports with a remote endpoint, so 8 / 2 = 4 with the two
//!   used ports of the NanoPC-T6 (two CRTCs observed 2026-11-28; that both
//!   come from the DT is inferred, the DT was not read). That the observed
//!   EINVAL is this check is inferred from the matching count and errno. On a
//!   device tree with one used port the kernel allows 8 and the planner then
//!   refuses frames of 5 to 7 planes the kernel would take (a lost choice);
//!   with three or four used ports it allows 2, and `TEST_ONLY` refuses what
//!   the planner let through.
//!
//! Not modelled (source, left to `TEST_ONLY`): the 4x4 minimum source and
//! destination, odd source x with a YUV format, AFBC width rounded down to a
//! multiple of 4, the per-port output limits (VP0-VP2 4096x2304, VP3
//! 2048x1536), a layer budget other than 4 (see above), and planes already
//! used by the other CRTC (the planner sees one output at a time).
//!
//! The kernel check may therefore still refuse a frame this profile allows;
//! it must not accept one the profile refuses, except through the inferred
//! items above.

use composition_core::{
    Capabilities, LayerTraits, PlaneCaps, ResourceGroup, ScaleLimits, Size, Transform,
};

/// Arm modifier vendor (AFBC), in the top byte of a modifier.
const VENDOR_ARM: u64 = 0x08;

/// Planes one CRTC may use: 8 windows over the 2 used video ports.
const LAYERS_PER_PORT: u8 = 4;

/// VOP2 window class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Window {
    Cluster,
    Esmart,
}

impl Window {
    /// Cluster if the plane lists any AFBC modifier.
    fn of(plane: &PlaneCaps) -> Self {
        if plane
            .formats
            .iter()
            .any(|f| f.modifier.0 >> 56 == VENDOR_ARM)
        {
            Window::Cluster
        } else {
            Window::Esmart
        }
    }

    /// Scaling limits and largest source of the class.
    const fn limits(self) -> (ScaleLimits, Size) {
        let scaling = ScaleLimits {
            max_upscale: 8 << 16,
            max_downscale: 8 << 16,
        };
        let max_source = Size::new(4096, 4320);
        match self {
            Window::Cluster => (scaling, max_source),
            Window::Esmart => (scaling, max_source),
        }
    }

    /// Transforms the class accepted on the board (`TEST_ONLY`, 2026-11-28).
    const fn transforms(self) -> u8 {
        match self {
            Window::Cluster => {
                Transform::Normal.mask()
                    | Transform::Rotate90.mask()
                    | Transform::Rotate270.mask()
                    | Transform::FlipH.mask()
                    | Transform::FlipV.mask()
            }
            Window::Esmart => Transform::Normal.mask() | Transform::FlipV.mask(),
        }
    }
}

/// Adds the RK3588 VOP2 constraints to `caps`.
pub(super) fn apply_rk3588_vop2(caps: &mut Capabilities) {
    for plane in caps.planes.as_mut_slice() {
        let window = Window::of(plane);
        let (scaling, max_source) = window.limits();
        plane.scaling = Some(scaling);
        plane.max_source = Some(max_source);
        plane.transforms = window.transforms();
    }

    // Widened so that a (currently unreachable) count of 32 cannot overflow.
    let all = ((1u64 << caps.planes.len()) - 1) as u32;
    let budget = ResourceGroup {
        consumers: LayerTraits::ANY,
        planes: all,
        capacity: LAYERS_PER_PORT,
    };
    // Applying twice must not duplicate the group.
    if !caps.resource_groups.as_slice().contains(&budget) {
        let _ = caps.resource_groups.push(budget);
    }
}
