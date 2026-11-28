//! Consistency between `composition_core::advise` and `composition_core::plan`
//! on the same scenes (`docs/advisory-planner-design.md` §2, §3 and the
//! module documentation of `advise.rs`).
//!
//! Only the public API is used, and `plan` is the judge: every property is
//! stated as "what `advise` says, `plan` agrees with". The scenes are
//! deterministic: hand-built ones and a seeded generator written in this
//! file (no dependency). Hardware is hand-typed in the shapes of the AM62P
//! (two planes), the i.MX95 (six planes, shared scalers) and the STM32MP257
//! LTDC (three planes, premultiplied blend only); these are shapes, not the
//! recorded capability tables.
//!
//! Properties checked:
//!
//! 1. Direct case: `plan(frame)` succeeds if and only if `advise` (accept
//!    all) is direct, and then every assignment is equal.
//! 2. Plane budget: planes used by `advise` (promoted layers plus the
//!    composition target) are distinct, valid, and at most the plane count.
//! 3. Promoted layers: each is on a plane that `explain_layer` finds no
//!    static reason against, and `plan` places it alone.
//! 4. Composition: the reduced frame (the run hidden except one full-output
//!    target layer) is accepted by `plan`, and `plan` returns exactly the
//!    advice's assignments for it.
//! 5. Run: composed layers are exactly the contiguous run of the stacking
//!    order that `compose_run` reports.
//! 6. Minimality: no shorter run, and no lower run of the same length, gives
//!    a reduced frame that `plan` accepts.
//! 7. Blockers agree with `plan` run on single layers.
//! 8. No composition allowed: the frame as is, or everything composed.
//! 9. Input errors are the planner's.
//!
//! A failure prints the scene name.

use composition_core::limits::{MAX_LAYERS, MAX_PLANES};
use composition_core::planner::plan;
use composition_core::{
    advise, explain_layer, Advice, AdviceError, AdviseOptions, BlendMode, Blocker, BufferId,
    BufferInfo, BufferLookup, Capabilities, ComposeTarget, FormatModifier, Frame, Layer,
    LayerTraits, Modifier, OutputCaps, OutputId, PixelFormat, Placement, Plan, PlanError,
    PlaneCaps, PlaneId, PlaneKind, Rect, RejectReasons, ResourceGroup, ScaleLimits, Size,
    Transform, Verdict, Zpos, ALPHA_OPAQUE, COMPOSE_LAYER,
};

const OUT: OutputId = OutputId(0);
const XR24: PixelFormat = PixelFormat::XRGB8888;
const AR24: PixelFormat = PixelFormat::ARGB8888;
/// A fourcc no plane lists.
const HWL0: PixelFormat = PixelFormat::fourcc(b"HWL0");
const FORMATS: [PixelFormat; 6] = [
    XR24,
    AR24,
    PixelFormat::RGB565,
    PixelFormat::NV12,
    PixelFormat::YUYV,
    HWL0,
];
const BLENDS: [BlendMode; 3] = [
    BlendMode::Opaque,
    BlendMode::Premultiplied,
    BlendMode::Coverage,
];
/// Buffer id of the composition target in the test's reduced frames.
const TARGET: BufferId = BufferId(0xdead_0000);
const SCREEN: Size = Size::new(1920, 1080);

// ---------------------------------------------------------------- hardware

fn single_output() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    caps
}

fn plane(id: u32, primary: bool, zmax: i32, formats: &[PixelFormat]) -> PlaneCaps {
    let mut p = PlaneCaps {
        id: PlaneId(id),
        kind: if primary {
            PlaneKind::Primary
        } else {
            PlaneKind::Overlay
        },
        outputs: 1,
        plane_alpha: true,
        blend_modes: 0b111,
        transforms: Transform::Normal.mask(),
        zpos: Zpos::Range { min: 0, max: zmax },
        ..PlaneCaps::default()
    };
    for f in formats {
        p.formats.push(FormatModifier::linear(*f)).unwrap();
    }
    p
}

const RGB_YUV: [PixelFormat; 5] = [
    XR24,
    AR24,
    PixelFormat::RGB565,
    PixelFormat::NV12,
    PixelFormat::YUYV,
];

/// Two planes, one scales, one does not.
fn am62p_like() -> Capabilities {
    let mut caps = single_output();
    let mut vid = plane(31, true, 1, &RGB_YUV);
    vid.scaling = Some(ScaleLimits {
        max_upscale: 8 << 16,
        max_downscale: 4 << 16,
    });
    caps.planes.push(vid).unwrap();
    caps.planes.push(plane(41, false, 1, &RGB_YUV)).unwrap();
    caps
}

/// Six planes and shared scalers.
fn imx95_like() -> Capabilities {
    let mut caps = single_output();
    for i in 0..6u32 {
        let mut p = plane(i + 1, i == 0, 5, &RGB_YUV);
        p.scaling = Some(ScaleLimits {
            max_upscale: 2048 << 16,
            max_downscale: 1 << 16,
        });
        p.max_source = Some(Size::new(8192, 8192));
        caps.planes.push(p).unwrap();
    }
    for (consumers, capacity) in [
        (LayerTraits::SCALED.union(LayerTraits::YUV), 4),
        (LayerTraits::SCALED_H, 1),
        (LayerTraits::SCALED_V, 1),
    ] {
        caps.resource_groups
            .push(ResourceGroup {
                consumers,
                planes: 0b11_1111,
                capacity,
            })
            .unwrap();
    }
    caps
}

/// Three planes, premultiplied blend only, no scaling.
fn ltdc_like() -> Capabilities {
    let mut caps = single_output();
    let rgb = [XR24, AR24, PixelFormat::RGB565];
    for (id, extra) in [
        (34, &[PixelFormat::YUYV][..]),
        (42, &[PixelFormat::YUYV, PixelFormat::NV12][..]),
        (49, &[][..]),
    ] {
        let mut formats = rgb.to_vec();
        formats.extend_from_slice(extra);
        let mut p = plane(id, id == 34, 2, &formats);
        p.blend_modes = BlendMode::Premultiplied.mask();
        caps.planes.push(p).unwrap();
    }
    caps
}

fn hardware() -> [(&'static str, Capabilities); 3] {
    [
        ("am62p", am62p_like()),
        ("imx95", imx95_like()),
        ("ltdc", ltdc_like()),
    ]
}

// ------------------------------------------------------------------- scenes

struct Scene {
    name: String,
    caps: Capabilities,
    buffers: Vec<(BufferId, BufferInfo)>,
    layers: Vec<Layer>,
}

impl BufferLookup for Scene {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.buffers
            .iter()
            .find(|(id, _)| *id == buffer)
            .map(|(_, i)| *i)
    }
}

/// The lookup of a reduced frame: the scene's buffers plus the target.
struct Reduced<'a>(&'a Scene);

impl BufferLookup for Reduced<'_> {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        if buffer == TARGET {
            Some(BufferInfo {
                size: SCREEN,
                format: target().format,
                modifier: target().modifier,
            })
        } else {
            self.0.buffer_info(buffer)
        }
    }
}

fn target() -> ComposeTarget {
    ComposeTarget {
        format: XR24,
        modifier: Modifier::LINEAR,
        blend: BlendMode::Opaque,
    }
}

impl Scene {
    fn frame(&self) -> Frame<'_> {
        Frame {
            output: OUT,
            layers: &self.layers,
        }
    }
    fn options(&self) -> AdviseOptions {
        AdviseOptions {
            compose: Some(target()),
            ..AdviseOptions::default()
        }
    }
    fn advise(&self) -> Advice {
        advise(&self.frame(), &self.caps, self, &self.options(), |_, _| {
            Verdict::Accept
        })
        .unwrap_or_else(|e| self.fail(&format!("advise failed: {e:?}")))
    }
    fn plan(&self) -> Result<Plan, PlanError> {
        plan(&self.frame(), &self.caps, self)
    }
    fn fail(&self, msg: &str) -> ! {
        panic!("scene {}: {msg}", self.name);
    }
    /// The layer alone in its own frame.
    fn plan_alone(&self, index: usize) -> Result<Plan, PlanError> {
        let layers = [self.layers[index]];
        plan(
            &Frame {
                output: OUT,
                layers: &layers,
            },
            &self.caps,
            self,
        )
    }
    fn reasons_of(&self, index: usize) -> [RejectReasons; MAX_PLANES] {
        let mut reasons = [RejectReasons::NONE; MAX_PLANES];
        let info = self.buffer_info(self.layers[index].buffer).unwrap();
        explain_layer(&self.layers[index], &info, &self.caps, OUT, &mut reasons).unwrap();
        reasons
    }
    /// Stacking order of the layers advice does not call hidden: bottom
    /// first, equal `z_order` in frame order.
    fn stacking(&self, advice: &Advice) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.layers.len())
            .filter(|&i| advice.layers()[i].placement != Placement::Hidden)
            .collect();
        order.sort_by_key(|&i| self.layers[i].z_order);
        order
    }
    /// The frame with `run` (positions in `order`) replaced by the target.
    fn reduced(&self, order: &[usize], run: (usize, usize)) -> Vec<Layer> {
        let mut layers = self.layers.clone();
        for &i in &order[run.0..=run.1] {
            layers[i].destination = Rect::new(i32::MIN, i32::MIN, 1, 1);
            layers[i].transform = Transform::Normal;
            layers[i].alpha = ALPHA_OPAQUE;
        }
        let low = order[run.0];
        layers[low] = Layer::new(
            TARGET,
            Rect::new(0, 0, SCREEN.width, SCREEN.height),
            Rect::new(0, 0, SCREEN.width, SCREEN.height),
            self.layers[low].z_order,
        );
        layers
    }
    fn plan_reduced(&self, layers: &[Layer]) -> Result<Plan, PlanError> {
        plan(
            &Frame {
                output: OUT,
                layers,
            },
            &self.caps,
            &Reduced(self),
        )
    }
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        // SplitMix64.
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + self.below((hi - lo + 1) as u64) as i64
    }
}

fn gen_layer(rng: &mut Rng, id: u32, z_order: i32) -> (Layer, BufferInfo) {
    let (bw, bh) = (
        rng.range(4, SCREEN.width as i64) as u32,
        rng.range(4, SCREEN.height as i64) as u32,
    );
    let info = BufferInfo {
        size: Size::new(bw, bh),
        format: FORMATS[rng.below(FORMATS.len() as u64) as usize],
        modifier: Modifier::LINEAR,
    };
    let mut layer = Layer::new(
        BufferId(id),
        Rect::new(0, 0, bw, bh),
        Rect::new(0, 0, bw, bh),
        z_order,
    );
    layer.destination = match rng.below(10) {
        0 | 1 => Rect::new(0, 0, SCREEN.width, SCREEN.height),
        2..=4 => Rect::new(
            rng.range(0, (SCREEN.width - bw) as i64) as i32,
            rng.range(0, (SCREEN.height - bh) as i64) as i32,
            bw,
            bh,
        ),
        5 => Rect::new(
            0,
            0,
            rng.range(1, SCREEN.width as i64) as u32,
            rng.range(1, SCREEN.height as i64) as u32,
        ),
        6 | 7 => Rect::new(
            rng.range(-(bw as i64) + 1, SCREEN.width as i64 - 1) as i32,
            rng.range(-(bh as i64) + 1, SCREEN.height as i64 - 1) as i32,
            bw,
            bh,
        ),
        8 => {
            layer.transform = Transform::Rotate90;
            Rect::new(-1, 0, bh, bw)
        }
        _ => Rect::new(SCREEN.width as i32 + rng.range(0, 5) as i32, 0, bw, bh),
    };
    layer.blend = BLENDS[rng.below(3) as usize];
    if rng.below(100) < 15 {
        layer.alpha = rng.below(ALPHA_OPAQUE as u64) as u16;
    }
    (layer, info)
}

type Part = (Layer, BufferInfo);

fn xr24_info(size: Size) -> BufferInfo {
    BufferInfo {
        size,
        format: XR24,
        modifier: Modifier::LINEAR,
    }
}

fn full(id: u32, z: i32) -> Part {
    (
        Layer::new(
            BufferId(id),
            Rect::new(0, 0, SCREEN.width, SCREEN.height),
            Rect::new(0, 0, SCREEN.width, SCREEN.height),
            z,
        ),
        xr24_info(SCREEN),
    )
}

fn small(id: u32, x: i32, y: i32, z: i32) -> Part {
    let size = Size::new(200, 100);
    (
        Layer::new(
            BufferId(id),
            Rect::new(0, 0, size.width, size.height),
            Rect::new(x, y, size.width, size.height),
            z,
        ),
        xr24_info(size),
    )
}

fn scene(
    name: &str,
    caps: &Capabilities,
    mut parts: Vec<Part>,
    tweak: impl FnOnce(&mut [Part]),
) -> Scene {
    tweak(&mut parts);
    Scene {
        name: name.to_string(),
        caps: *caps,
        buffers: parts.iter().map(|(l, i)| (l.buffer, *i)).collect(),
        layers: parts.iter().map(|(l, _)| *l).collect(),
    }
}

/// Hand-built scenes on every hardware, plus seeded random ones.
fn scenes() -> Vec<Scene> {
    let mut out = Vec::new();
    for (hw, caps) in hardware() {
        let n = |s: &str| format!("{hw}/{s}");
        out.push(scene(&n("empty"), &caps, vec![], |_| {}));
        out.push(scene(&n("one-full"), &caps, vec![full(1, 0)], |_| {}));
        out.push(scene(
            &n("two"),
            &caps,
            vec![full(1, 0), small(2, 100, 100, 1)],
            |_| {},
        ));
        out.push(scene(
            &n("four-stacked"),
            &caps,
            vec![
                full(1, 0),
                small(2, 10, 10, 1),
                small(3, 300, 10, 2),
                small(4, 600, 10, 3),
            ],
            |_| {},
        ));
        // Frame order differs from stacking order.
        out.push(scene(
            &n("reversed-z"),
            &caps,
            vec![
                small(1, 0, 0, 3),
                small(2, 300, 0, 2),
                small(3, 600, 0, 1),
                full(4, 0),
            ],
            |_| {},
        ));
        out.push(scene(
            &n("equal-z"),
            &caps,
            vec![small(1, 0, 0, 0), small(2, 50, 50, 0), small(3, 90, 90, 0)],
            |_| {},
        ));
        out.push(scene(
            &n("offscreen-hidden"),
            &caps,
            vec![full(1, 0), small(2, 5000, 0, 1), small(3, 10, 10, 2)],
            |_| {},
        ));
        // An unsupported format: no plane takes it on its own.
        out.push(scene(
            &n("unsupported-format"),
            &caps,
            vec![full(1, 0), small(2, 0, 0, 1), small(3, 400, 0, 2)],
            |p| p[1].1.format = HWL0,
        ));
        // Partly off the output and rotated: the planner cannot clip it.
        out.push(scene(
            &n("rotated-offscreen"),
            &caps,
            vec![full(1, 0), small(2, 0, 0, 1), small(3, 400, 0, 2)],
            |p| {
                p[1].0.transform = Transform::Rotate90;
                p[1].0.destination = Rect::new(-1, 0, 100, 200);
            },
        ));
        // Scaled YUV layers, which strain the scalers where they are shared.
        out.push(scene(
            &n("scaled-yuv"),
            &caps,
            vec![
                full(1, 0),
                small(2, 0, 0, 1),
                small(3, 300, 0, 2),
                small(4, 600, 0, 3),
                small(5, 900, 0, 4),
            ],
            |p| {
                for (k, part) in p.iter_mut().enumerate().skip(1) {
                    part.1.format = PixelFormat::NV12;
                    part.0.destination.width = 400 + 100 * k as u32;
                    part.0.destination.height = 300;
                }
            },
        ));
        out.push(scene(
            &n("coverage-blend"),
            &caps,
            vec![full(1, 0), small(2, 0, 0, 1), small(3, 400, 0, 2)],
            |p| {
                for part in p.iter_mut().skip(1) {
                    part.1.format = AR24;
                    part.0.blend = BlendMode::Coverage;
                }
            },
        ));
        out.push(scene(
            &n("max-layers"),
            &caps,
            (0..MAX_LAYERS as u32)
                .map(|i| small(i + 1, 10 * i as i32, 10 * i as i32, i as i32))
                .collect(),
            |_| {},
        ));
        for seed in 0..120u64 {
            let mut rng = Rng(seed ^ 0x9e37_79b9_7f4a_7c15);
            let count = rng.below(9) as u32;
            let parts = (0..count)
                .map(|i| {
                    let z = rng.range(0, 3) as i32;
                    gen_layer(&mut rng, i + 1, z)
                })
                .collect();
            out.push(scene(&format!("{hw}/seed{seed}"), &caps, parts, |_| {}));
        }
    }
    out
}

// --------------------------------------------------------------- properties

#[test]
fn direct_advice_is_exactly_the_plan() {
    let (mut direct, mut composed) = (0, 0);
    for s in scenes() {
        let advice = s.advise();
        match s.plan() {
            Ok(p) => {
                direct += 1;
                if !advice.is_direct()
                    || advice.compose().is_some()
                    || advice.compose_run().is_some()
                {
                    s.fail("plan succeeds but advice is not direct");
                }
                if advice.candidates() != 1 {
                    s.fail("plan succeeds but advise tried more than the frame as is");
                }
                for (i, l) in advice.layers().iter().enumerate() {
                    match p.assignments().iter().find(|a| a.layer == i) {
                        Some(a) => {
                            if l.placement != Placement::Plane(*a) {
                                s.fail(&format!("layer {i}: assignment differs from the plan's"));
                            }
                        }
                        None => {
                            if l.placement != Placement::Hidden {
                                s.fail(&format!("layer {i}: unplanned but not hidden"));
                            }
                        }
                    }
                }
            }
            Err(_) => {
                composed += 1;
                if advice.is_direct() || advice.compose_run().is_none() {
                    s.fail("plan fails but advice is direct");
                }
            }
        }
    }
    // The scene set exercises both outcomes.
    assert!(
        direct > 20 && composed > 20,
        "{direct} direct, {composed} composed"
    );
}

#[test]
fn planes_used_are_valid_distinct_and_within_the_capabilities() {
    for s in scenes() {
        let advice = s.advise();
        let mut used = Vec::new();
        for (i, l) in advice.layers().iter().enumerate() {
            if let Placement::Plane(a) = l.placement {
                if a.layer != i {
                    s.fail("assignment names another layer");
                }
                used.push((a.plane, a.plane_index));
            }
        }
        if advice.promoted() != used.len() {
            s.fail("promoted() is not the number of plane placements");
        }
        match (advice.compose(), advice.compose_run()) {
            (Some(a), Some(_)) => {
                if a.layer != COMPOSE_LAYER {
                    s.fail("compose assignment is not marked COMPOSE_LAYER");
                }
                let whole = Rect::new(0, 0, SCREEN.width, SCREEN.height);
                if a.source != whole || a.destination != whole {
                    s.fail("compose assignment is not the whole output");
                }
                used.push((a.plane, a.plane_index));
            }
            (None, None) => {}
            _ => s.fail("compose() and compose_run() disagree"),
        }
        if used.len() > s.caps.planes.len() {
            s.fail("more planes used than the capabilities have");
        }
        for (k, (id, index)) in used.iter().enumerate() {
            if s.caps.planes.get(*index).map(|p| p.id) != Some(*id) {
                s.fail("plane_index does not name the plane id");
            }
            if used[..k].iter().any(|(other, _)| other == id) {
                s.fail("one plane is used twice");
            }
        }
    }
}

#[test]
fn promoted_layers_are_ones_plan_could_place() {
    for s in scenes() {
        let advice = s.advise();
        for (i, l) in advice.layers().iter().enumerate() {
            let Placement::Plane(a) = l.placement else {
                continue;
            };
            if s.reasons_of(i)[a.plane_index] != RejectReasons::NONE {
                s.fail(&format!(
                    "layer {i}: its plane has static reasons against it"
                ));
            }
            if s.plan_alone(i).is_err() {
                s.fail(&format!("layer {i}: promoted but plan refuses it alone"));
            }
            // The assignment keeps the source inside the buffer and the
            // destination inside the output.
            let info = s.buffer_info(s.layers[i].buffer).unwrap();
            if !a.source.fits_within(info.size) || a.source.is_empty() {
                s.fail(&format!("layer {i}: assigned source leaves the buffer"));
            }
            let d = a.destination;
            if d.is_empty()
                || d.x < 0
                || d.y < 0
                || d.x as i64 + d.width as i64 > SCREEN.width as i64
                || d.y as i64 + d.height as i64 > SCREEN.height as i64
            {
                s.fail(&format!(
                    "layer {i}: assigned destination leaves the output"
                ));
            }
        }
    }
}

#[test]
fn reduced_frame_is_accepted_by_plan_with_the_advised_assignments() {
    let mut checked = 0;
    for s in scenes() {
        let advice = s.advise();
        let Some(run) = advice.compose_run() else {
            continue;
        };
        checked += 1;
        let order = s.stacking(&advice);
        let layers = s.reduced(&order, run);
        let p = s
            .plan_reduced(&layers)
            .unwrap_or_else(|e| s.fail(&format!("reduced frame refused by plan: {e:?}")));
        let low = order[run.0];
        let compose = advice.compose().unwrap();
        let on_target = p.assignments().iter().find(|a| a.layer == low).unwrap();
        if on_target.plane != compose.plane
            || on_target.plane_index != compose.plane_index
            || on_target.zpos != compose.zpos
            || on_target.source != compose.source
            || on_target.destination != compose.destination
        {
            s.fail("compose assignment differs from plan's for the target layer");
        }
        for (i, l) in advice.layers().iter().enumerate() {
            let planned = p.assignments().iter().find(|a| a.layer == i);
            match l.placement {
                Placement::Plane(a) => {
                    if planned != Some(&a) {
                        s.fail(&format!("layer {i}: assignment differs from plan's"));
                    }
                }
                _ if i == low => {}
                _ => {
                    if planned.is_some() {
                        s.fail(&format!("layer {i}: plan places a layer advise composes"));
                    }
                }
            }
        }
        if p.assignments().len() != advice.promoted() + 1 {
            s.fail("plan and advice disagree on the number of planes");
        }
    }
    assert!(checked > 40, "only {checked} composed scenes");
}

#[test]
fn composed_layers_are_exactly_the_reported_contiguous_run() {
    for s in scenes() {
        let advice = s.advise();
        let order = s.stacking(&advice);
        let composed: Vec<usize> = order
            .iter()
            .enumerate()
            .filter(|(_, &i)| advice.layers()[i].placement == Placement::Compose)
            .map(|(pos, _)| pos)
            .collect();
        match advice.compose_run() {
            None => {
                if !composed.is_empty() {
                    s.fail("layers are composed but there is no run");
                }
            }
            Some((low, high)) => {
                if low > high || high >= order.len() {
                    s.fail("run is outside the stacking order");
                }
                let want: Vec<usize> = (low..=high).collect();
                if composed != want {
                    s.fail(&format!(
                        "composed positions {composed:?}, run {low}..={high}"
                    ));
                }
            }
        }
    }
}

#[test]
fn no_shorter_or_lower_run_is_accepted_by_plan() {
    let mut checked = 0;
    for s in scenes() {
        let advice = s.advise();
        let Some((low, high)) = advice.compose_run() else {
            continue;
        };
        checked += 1;
        let order = s.stacking(&advice);
        let len = high - low + 1;
        // Every run tried before the advised one: shorter, or equal length
        // and lower. The frame as it is has already been shown to fail.
        for l in 1..=len {
            for start in 0..=(order.len() - l) {
                if l == len && start >= low {
                    break;
                }
                let layers = s.reduced(&order, (start, start + l - 1));
                if s.plan_reduced(&layers).is_ok() {
                    s.fail(&format!(
                        "run {start}..={} is accepted by plan but advise chose {low}..={high}",
                        start + l - 1
                    ));
                }
            }
        }
    }
    assert!(checked > 40, "only {checked} composed scenes");
}

#[test]
fn blockers_agree_with_plan_on_single_layers() {
    let (mut statics, mut combos, mut clips) = (0, 0, 0);
    for s in scenes() {
        let advice = s.advise();
        for (i, l) in advice.layers().iter().enumerate() {
            let composed = l.placement == Placement::Compose;
            if (l.blocker == Blocker::None) == composed {
                s.fail(&format!(
                    "layer {i}: {:?} with {:?}",
                    l.blocker, l.placement
                ));
            }
            if l.blocker != Blocker::Static && l.reasons != RejectReasons::NONE {
                s.fail(&format!("layer {i}: reasons set without Blocker::Static"));
            }
            let alone = s.plan_alone(i);
            match l.blocker {
                Blocker::Static => {
                    statics += 1;
                    if alone.is_ok() {
                        s.fail(&format!("layer {i}: Static but plan places it alone"));
                    }
                    if l.reasons == RejectReasons::NONE {
                        s.fail(&format!("layer {i}: Static without reasons"));
                    }
                    let per_plane = s.reasons_of(i);
                    if per_plane[..s.caps.planes.len()].contains(&RejectReasons::NONE) {
                        s.fail(&format!("layer {i}: Static but a plane has no reason"));
                    }
                }
                Blocker::Combination => {
                    combos += 1;
                    if alone.is_err() {
                        s.fail(&format!("layer {i}: Combination but plan refuses it alone"));
                    }
                }
                Blocker::Clip => {
                    clips += 1;
                    if !matches!(alone, Err(PlanError::CannotClip { .. })) {
                        s.fail(&format!("layer {i}: Clip but plan does not say CannotClip"));
                    }
                }
                // No check and no limits in these scenes.
                Blocker::Backend | Blocker::Budget => s.fail(&format!(
                    "layer {i}: {:?} without a check or limit",
                    l.blocker
                )),
                Blocker::None => {
                    if alone.is_err() && l.placement != Placement::Hidden {
                        s.fail(&format!("layer {i}: on a plane but plan refuses it alone"));
                    }
                }
            }
        }
    }
    assert!(
        statics > 0 && combos > 0 && clips > 0,
        "{statics} {combos} {clips}"
    );
}

#[test]
fn without_composition_the_frame_is_planned_or_everything_is_composed() {
    for s in scenes() {
        let options = AdviseOptions::default();
        assert!(options.compose.is_none());
        let advice = advise(&s.frame(), &s.caps, &s, &options, |_, _| Verdict::Accept)
            .unwrap_or_else(|e| s.fail(&format!("advise failed: {e:?}")));
        if advice.compose().is_some() {
            s.fail("a composition target without a ComposeTarget");
        }
        match s.plan() {
            Ok(p) => {
                if !advice.is_direct() {
                    s.fail("plan succeeds but advice is not direct");
                }
                for a in p.assignments() {
                    if advice.layers()[a.layer].placement != Placement::Plane(*a) {
                        s.fail("assignment differs from plan's");
                    }
                }
            }
            Err(_) => {
                // Every layer on the output is composed; the others hidden.
                for (i, l) in advice.layers().iter().enumerate() {
                    if !matches!(l.placement, Placement::Compose | Placement::Hidden) {
                        s.fail(&format!("layer {i}: on a plane though the frame failed"));
                    }
                }
                if advice
                    .layers()
                    .iter()
                    .all(|l| l.placement == Placement::Hidden)
                {
                    s.fail("plan fails but nothing is composed");
                }
            }
        }
    }
}

#[test]
fn input_errors_are_the_planners() {
    let caps = am62p_like();
    let mut s = scene("errors", &caps, vec![full(1, 0)], |_| {});
    let run = |s: &Scene, output: OutputId| {
        let frame = Frame {
            output,
            layers: &s.layers,
        };
        (
            plan(&frame, &s.caps, s),
            advise(&frame, &s.caps, s, &s.options(), |_, _| Verdict::Accept),
        )
    };

    let (p, a) = run(&s, OutputId(7));
    assert_eq!(p.unwrap_err(), PlanError::UnknownOutput(OutputId(7)));
    assert_eq!(a.unwrap_err(), AdviceError::UnknownOutput(OutputId(7)));

    s.layers[0].buffer = BufferId(99);
    let (p, a) = run(&s, OUT);
    let buffer = BufferId(99);
    assert_eq!(
        p.unwrap_err(),
        PlanError::UnknownBuffer { layer: 0, buffer }
    );
    assert_eq!(
        a.unwrap_err(),
        AdviceError::UnknownBuffer { layer: 0, buffer }
    );

    s.layers[0].buffer = BufferId(1);
    s.layers[0].source = Rect::new(0, 0, SCREEN.width + 1, 1);
    let (p, a) = run(&s, OUT);
    assert_eq!(p.unwrap_err(), PlanError::InvalidSource { layer: 0 });
    assert_eq!(a.unwrap_err(), AdviceError::InvalidSource { layer: 0 });

    s.layers[0].source = Rect::new(0, 0, SCREEN.width, SCREEN.height);
    s.layers[0].destination = Rect::new(0, 0, 0, 0);
    let (p, a) = run(&s, OUT);
    assert_eq!(p.unwrap_err(), PlanError::InvalidDestination { layer: 0 });
    assert_eq!(a.unwrap_err(), AdviceError::InvalidDestination { layer: 0 });

    // One layer too many.
    let parts: Vec<Part> = (0..=MAX_LAYERS as u32)
        .map(|i| small(i + 1, 0, 0, 0))
        .collect();
    let s = scene("too-many", &caps, parts, |_| {});
    let (p, a) = run(&s, OUT);
    let count = MAX_LAYERS + 1;
    assert_eq!(p.unwrap_err(), PlanError::TooManyLayers { count });
    assert_eq!(a.unwrap_err(), AdviceError::TooManyLayers { count });
}
