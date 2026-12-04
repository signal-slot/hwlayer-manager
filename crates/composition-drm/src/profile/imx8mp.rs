//! NXP i.MX8M Plus LCDIFv3 constraints (vendor driver `imx-lcdifv3`, DRM
//! name `imx-drm`), as on the Atmark Armadillo-X2.
//!
//! Tags: **observed 2026-11-28** and **observed 2026-11-30** = through KMS,
//! atomic `TEST_ONLY`, real commits or the HDMI picture on the KVM on the
//! Armadillo-X2 (Atmark kernel `6.12.105-0-at`; `docs/imx8mp-x2-board.md`,
//! dumps in `docs/platform-capabilities.md` (i.MX8M Plus section) and `-2026-11-30/`); **read from source** =
//! read in NXP `linux-imx` `lf-6.6.52-2.2.2`, file
//! `drivers/gpu/drm/imx/lcdifv3/lcdifv3-plane.c` only
//! (`docs/imx8mp-lcdif-source.md` §9), not run; **inferred** = concluded,
//! neither seen nor stated. The source is a nearby vendor tree (6.6), not the
//! board's 6.12 kernel; where the two could differ, the board wins.
//!
//! - One primary plane per CRTC, no overlay, no cursor: observed 2026-11-28
//!   (planes 32 and 35, one per CRTC); read from source (only the primary
//!   type is handled, overlay is a "TODO"). The profile takes the planes as
//!   KMS reports them and adds or removes none. It adds no resource group:
//!   the plane list already has one plane per CRTC, and no shared unit is
//!   known (inferred).
//! - Formats as KMS lists them: XR24, AR24, RG16, XB24, AB24, AR15, XR15,
//!   linear only, no `IN_FORMATS`, `DRM_CAP_ADDFB2_MODIFIERS` = 0: observed
//!   2026-11-28; the same seven and `fb_modifiers_not_supported`: read from
//!   source. The profile does not change the list. Only XR24 and AR24 were
//!   accepted by `TEST_ONLY` in the 2026-11-28 sweep, which used the modifier
//!   flag; without the flag all seven (RG16, XB24, AB24, AR15 and XR15
//!   included) pass ADDFB2 and `TEST_ONLY` (observed 2026-11-30), so the
//!   earlier `addfb=EINVAL` came from the flag (inferred). That run used
//!   `ALLOW_MODESET`; real commits of XR24, AR24 and AB24 without it were
//!   accepted at the same pitch (observed 2026-11-30). A 16-bit format at the
//!   running mode changes the pitch and would then need `ALLOW_MODESET`
//!   (inferred, not measured).
//! - No scaling: `scaling` is set to `None` on every non-cursor plane, so the
//!   planner plans those planes 1:1. Observed 2026-11-28: any source size
//!   other than the destination size was refused with `ERANGE`, up and down,
//!   on h, v and both (`scale_probe`, first refused factor 1.0039); read from
//!   source (`DRM_PLANE_NO_SCALING` both ways). It is set explicitly, not
//!   left to what discovery reported (inferred: a later default must not
//!   turn scaling on for this driver).
//! - `full_output_only` on every non-cursor plane. Observed 2026-11-28: the
//!   primary is accepted by `TEST_ONLY` only when it covers the whole mode
//!   from (0,0); an offset plane, inside the screen or running off it, and a
//!   plane smaller than the mode at the origin were each refused with
//!   `EINVAL`. The source read only refuses a non-zero position and an
//!   invisible plane (read from source), so the full-size rule comes from
//!   code that was not read (inferred).
//! - zpos immutable, range `0..=0`; writing it is refused even with its
//!   current value: observed 2026-11-28. zpos stays as KMS reports it.
//! - Plane alpha and blend modes stay as KMS reports them: there is no
//!   `alpha` or `pixel blend mode` property (observed 2026-11-28). With one
//!   plane at zpos 0 nothing lies below it, so whether the scanout uses the
//!   AR24/AB24 alpha is invisible to the planner. The alpha byte does not
//!   change the HDMI picture: alpha 0x00 to 0xff all show the stored colour,
//!   the same as XR24 (observed 2026-11-30, KVM `camera-check.py`), so a
//!   translucent layer alone on the primary is shown opaque. A premultiplied
//!   blend over black would look the same with that pattern, so "shown as
//!   stored" is the finding, not the mechanism (inferred).
//! - Cursor planes are left untouched. The board has none (observed
//!   2026-11-28), so the exemption only keeps the rule of the other
//!   profiles.
//!
//! Not modelled (left to `TEST_ONLY` or to the caller): a framebuffer pitch
//! change forces a full modeset, because the pitch registers cannot change
//! while the controller runs (read from source). On the board a pitch change
//! (7680 to 7936) is refused with `EINVAL` without `ALLOW_MODESET` and
//! accepted with it, in `TEST_ONLY` and in a real commit alike, so
//! `TEST_ONLY` reports the rule (observed 2026-11-30); how long the modeset
//! blanks the output is not measured; the second CRTC (LCDIF2 → LVDS) was not
//! testable, its connector being forced off (observed 2026-11-28); limits
//! between the two CRTCs, such as shared pixel clocks, were not worked out.
//!
//! The variant is chosen by the caller, not by driver name: `imx-drm` is also
//! the name of the i.MX6 IPU driver (inferred), so the name is ambiguous.

use composition_core::{Capabilities, PlaneKind};

/// Adds the i.MX8M Plus LCDIFv3 constraints to `caps`.
pub(super) fn apply_imx8mp_lcdifv3(caps: &mut Capabilities) {
    for plane in caps.planes.as_mut_slice() {
        if plane.kind != PlaneKind::Cursor {
            plane.scaling = None;
            plane.full_output_only = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::DriverProfile;
    use composition_core::planner::{plan, BufferLookup};
    use composition_core::{
        BlendMode, BufferId, BufferInfo, Capabilities, FormatModifier, Frame, Layer, Modifier,
        OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
        RejectReasons, ScaleLimits, Size, Zpos,
    };

    const OUT: OutputId = OutputId(0);
    const MODE: Size = Size::new(1920, 1080);
    const FULL: Rect = Rect::new(0, 0, 1920, 1080);
    const XR24: BufferId = BufferId(1);
    const SMALL: BufferId = BufferId(2);

    /// The seven formats the plane lists, linear only.
    const FORMATS: [PixelFormat; 7] = [
        PixelFormat::XRGB8888,
        PixelFormat::ARGB8888,
        PixelFormat::RGB565,
        PixelFormat::XBGR8888,
        PixelFormat::ABGR8888,
        PixelFormat::fourcc(b"AR15"),
        PixelFormat::fourcc(b"XR15"),
    ];

    struct Buffers;

    impl BufferLookup for Buffers {
        fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
            let size = match buffer {
                XR24 => MODE,
                SMALL => Size::new(960, 540),
                _ => return None,
            };
            Some(BufferInfo {
                size,
                format: PixelFormat::XRGB8888,
                modifier: Modifier::LINEAR,
            })
        }
    }

    /// A plane shaped like the board's primary: zpos fixed 0, no plane
    /// alpha, the discovery default blend mode, the seven linear formats.
    fn plane(id: u32, kind: PlaneKind) -> PlaneCaps {
        let mut plane = PlaneCaps {
            id: PlaneId(id),
            kind,
            outputs: 1,
            zpos: Zpos::Fixed(0),
            plane_alpha: false,
            blend_modes: BlendMode::Premultiplied.mask(),
            ..PlaneCaps::default()
        };
        for format in FORMATS {
            plane.formats.push(FormatModifier::linear(format)).unwrap();
        }
        plane
    }

    /// One output with the given planes, before the profile.
    fn caps_with(planes: &[PlaneCaps]) -> Capabilities {
        let mut caps = Capabilities::default();
        caps.outputs
            .push(OutputCaps {
                id: OUT,
                size: MODE,
                refresh_mhz: 60_000,
            })
            .unwrap();
        for p in planes {
            caps.planes.push(*p).unwrap();
        }
        caps
    }

    /// The board's HDMI CRTC after the profile: its one primary plane.
    fn x2_hdmi() -> Capabilities {
        let mut caps = caps_with(&[plane(35, PlaneKind::Primary)]);
        DriverProfile::Imx8mpLcdifv3.apply(&mut caps);
        caps
    }

    fn plan_layers(caps: &Capabilities, layers: &[Layer]) -> Result<usize, PlanError> {
        let frame = Frame {
            output: OUT,
            layers,
        };
        plan(&frame, caps, &Buffers).map(|p| p.assignments().len())
    }

    fn refused(caps: &Capabilities, layer: Layer) -> RejectReasons {
        match plan_layers(caps, &[layer]) {
            Err(PlanError::NoPlane { layer: 0, reasons }) => reasons,
            other => panic!("{layer:?} must be refused, got {other:?}"),
        }
    }

    #[test]
    fn sets_no_scaling_and_full_output_only() {
        let mut before = plane(35, PlaneKind::Primary);
        // A scaling claim from elsewhere is removed, not kept.
        before.scaling = Some(ScaleLimits {
            max_upscale: 4 << 16,
            max_downscale: 2 << 16,
        });
        let mut caps = caps_with(&[before]);
        DriverProfile::Imx8mpLcdifv3.apply(&mut caps);
        let after = caps.planes.as_slice()[0];
        assert_eq!(after.scaling, None);
        assert!(after.full_output_only);

        // Nothing else changes: formats, zpos, alpha, blend, groups.
        let mut expected = before;
        expected.scaling = None;
        expected.full_output_only = true;
        assert_eq!(after, expected);
        assert!(caps.resource_groups.as_slice().is_empty());
        assert_eq!(caps.planes.len(), 1);
    }

    #[test]
    fn every_non_cursor_plane_is_set_and_a_cursor_is_left_alone() {
        let mut cursor = plane(3, PlaneKind::Cursor);
        cursor.scaling = Some(ScaleLimits {
            max_upscale: 1 << 16,
            max_downscale: 1 << 16,
        });
        let planes = [
            plane(1, PlaneKind::Primary),
            plane(2, PlaneKind::Overlay),
            cursor,
        ];
        let mut caps = caps_with(&planes);
        DriverProfile::Imx8mpLcdifv3.apply(&mut caps);
        let after = caps.planes.as_slice();
        for p in &after[..2] {
            assert_eq!(p.scaling, None, "{:?}", p.kind);
            assert!(p.full_output_only, "{:?}", p.kind);
        }
        assert_eq!(after[2], cursor);
    }

    #[test]
    fn applying_twice_changes_nothing_more() {
        let mut caps = x2_hdmi();
        let once = caps;
        DriverProfile::Imx8mpLcdifv3.apply(&mut caps);
        assert_eq!(caps, once);
    }

    #[test]
    fn a_full_screen_unscaled_layer_gets_the_primary() {
        assert_eq!(
            plan_layers(&x2_hdmi(), &[Layer::new(XR24, FULL, FULL, 0)]),
            Ok(1)
        );
    }

    /// The three refused positions of the 2026-11-28 `TEST_ONLY` table.
    #[test]
    fn a_layer_not_covering_the_mode_from_the_origin_is_refused() {
        let caps = x2_hdmi();
        let inside = Layer::new(
            XR24,
            Rect::new(0, 0, 1820, 980),
            Rect::new(100, 100, 1820, 980),
            0,
        );
        let off_screen = Layer::new(XR24, FULL, Rect::new(100, 100, 1920, 1080), 0);
        let half = Rect::new(0, 0, 960, 540);
        let at_origin = Layer::new(SMALL, half, half, 0);
        for layer in [inside, off_screen, at_origin] {
            assert!(refused(&caps, layer).contains(RejectReasons::FULL_OUTPUT));
        }
    }

    #[test]
    fn scaling_is_refused_both_ways() {
        let caps = x2_hdmi();
        let half = Rect::new(0, 0, 960, 540);
        let up = Layer::new(SMALL, half, FULL, 0);
        assert_eq!(refused(&caps, up), RejectReasons::SCALING);
        // Downscaling cannot also cover the mode, so both reasons apply.
        let down = Layer::new(XR24, FULL, half, 0);
        let reasons = refused(&caps, down);
        assert!(reasons.contains(RejectReasons::SCALING));
        assert!(reasons.contains(RejectReasons::FULL_OUTPUT));
    }

    /// One plane per CRTC: a second layer has no plane, and the caller must
    /// compose it into the primary's buffer.
    #[test]
    fn a_second_layer_has_no_plane() {
        let caps = x2_hdmi();
        let layers = [
            Layer::new(XR24, FULL, FULL, 0),
            Layer::new(XR24, FULL, FULL, 1),
        ];
        assert!(matches!(
            plan_layers(&caps, &layers),
            Err(PlanError::NoPlane { .. })
        ));
    }
}
