//! Prints the advice of `composition_core::advise` for a recorded plane
//! capability set and a scene, in the table form of
//! `docs/wp5-compositor-trial-plan.md` section 4.
//!
//! Usage: `cargo run -p composition-fake --example trial_advise -- <caps> <scene> [--no-compose]`
//!
//! `<caps>` is an `xcheck` v1 topology file (`tools/liftoff-crosscheck/topologies/`,
//! `docs/libliftoff-crosscheck.md` section 5). Only its `origin`, `profile`,
//! `output`, `plane`, `format` and `group` lines are read; `frame` and `buffer`
//! records are ignored. `profile` is `generic`, `imx95dpu` or `imx8mp`
//! (`DriverProfile::Imx8mpLcdifv3`), applied after all lines are read. `<scene>` is the small text format of
//! `docs/wp5-trial-advise.md`. This crate cannot depend on the harness, so the
//! reader below is a minimal copy of the part of the `xcheck` reader this needs.
//!
//! The advice is the pure planner answer (the check closure accepts every
//! legal assignment). No `TEST_ONLY` commit is made, so the kernel column
//! says "not measured", and so does every timing. Host-only: nothing here is
//! a hardware result.

#![forbid(unsafe_code)]
// Public fields exist for tests/trial_advise.rs, which includes this file.
#![allow(missing_docs)]

use std::collections::HashMap;
use std::fmt::Write as _;

use composition_core::{
    advise, Advice, AdviseOptions, BlendMode, Blocker, BufferId, BufferInfo, BufferLookup,
    Capabilities, ComposeTarget, FormatModifier, Frame, Layer, LayerAdvice, LayerTraits, Modifier,
    OutputCaps, OutputId, PixelFormat, Placement, PlaneCaps, PlaneId, PlaneKind, Rect,
    ResourceGroup, ScaleLimits, Size, Transform, Verdict, Zpos,
};
use composition_drm::DriverProfile;

/// What the compositor did with a view, if the scene records it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compositor {
    /// Scanned out on this plane id.
    Plane(u32),
    /// Drawn by the compositor's renderer.
    Renderer,
}

/// One view of a scene.
#[derive(Clone, Debug)]
pub struct View {
    pub name: String,
    pub info: BufferInfo,
    pub layer: Layer,
    pub compositor: Option<Compositor>,
}

/// A scene: views in file order, which is the frame order.
#[derive(Clone, Debug)]
pub struct Scene {
    pub name: String,
    pub output: Option<u32>,
    pub views: Vec<View>,
}

/// A capability set with the label that heads the table.
pub struct Caps {
    pub caps: Capabilities,
    pub origin: String,
}

struct Buffers(Vec<BufferInfo>);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.0.get(buffer.0 as usize).copied()
    }
}

type Res<T> = Result<T, String>;

fn num<T: std::str::FromStr>(what: &str, s: &str) -> Res<T> {
    s.parse().map_err(|_| format!("bad {what} `{s}`"))
}

fn hex(what: &str, s: &str) -> Res<u64> {
    let digits = s.strip_prefix("0x").ok_or(format!("bad {what} `{s}`"))?;
    u64::from_str_radix(digits, 16).map_err(|_| format!("bad {what} `{s}`"))
}

fn fourcc(s: &str) -> Res<PixelFormat> {
    match s.as_bytes() {
        [a, b, c, d] => Ok(PixelFormat::fourcc(&[*a, *b, *c, *d])),
        _ => Err(format!("bad fourcc `{s}`")),
    }
}

fn nums<const N: usize, T: std::str::FromStr + Copy + Default>(
    what: &str,
    s: &str,
    sep: char,
) -> Res<[T; N]> {
    let mut out = [T::default(); N];
    let mut parts = s.split(sep);
    for slot in &mut out {
        *slot = num(what, parts.next().ok_or(format!("bad {what} `{s}`"))?)?;
    }
    if parts.next().is_some() {
        return Err(format!("bad {what} `{s}`"));
    }
    Ok(out)
}

fn rect(what: &str, s: &str) -> Res<Rect> {
    let [x, y, w, h] = nums::<4, i64>(what, s, ',')?;
    let (w, h) = (
        u32::try_from(w).map_err(|_| format!("bad {what} `{s}`"))?,
        u32::try_from(h).map_err(|_| format!("bad {what} `{s}`"))?,
    );
    let (x, y) = (
        i32::try_from(x).map_err(|_| format!("bad {what} `{s}`"))?,
        i32::try_from(y).map_err(|_| format!("bad {what} `{s}`"))?,
    );
    Ok(Rect::new(x, y, w, h))
}

/// `key=value` tokens of one line; refuses a duplicate or a token without `=`.
fn fields<'a>(tokens: &[&'a str]) -> Res<HashMap<&'a str, &'a str>> {
    let mut map = HashMap::new();
    for t in tokens {
        let (k, v) = t
            .split_once('=')
            .ok_or(format!("expected key=value, got `{t}`"))?;
        if map.insert(k, v).is_some() {
            return Err(format!("duplicate key `{k}`"));
        }
    }
    Ok(map)
}

fn set_of<T: Copy>(what: &str, s: &str, names: &[(&str, T)], bit: impl Fn(T) -> u8) -> Res<u8> {
    if s == "-" {
        return Ok(0);
    }
    let mut bits = 0;
    for part in s.split(',') {
        let (_, v) = names
            .iter()
            .find(|(n, _)| *n == part)
            .ok_or(format!("unknown {what} `{part}`"))?;
        bits |= bit(*v);
    }
    Ok(bits)
}

const BLENDS: [(&str, BlendMode); 3] = [
    ("opaque", BlendMode::Opaque),
    ("premul", BlendMode::Premultiplied),
    ("coverage", BlendMode::Coverage),
];
const TRANSFORMS: [(&str, Transform); 6] = [
    ("normal", Transform::Normal),
    ("rot90", Transform::Rotate90),
    ("rot180", Transform::Rotate180),
    ("rot270", Transform::Rotate270),
    ("flip_h", Transform::FlipH),
    ("flip_v", Transform::FlipV),
];

fn lookup<T: Copy>(what: &str, s: &str, names: &[(&str, T)]) -> Res<T> {
    names
        .iter()
        .find(|(n, _)| *n == s)
        .map(|(_, v)| *v)
        .ok_or(format!("unknown {what} `{s}`"))
}

/// Reads the capability description from an `xcheck` v1 text.
pub fn parse_caps(text: &str) -> Res<Caps> {
    let mut caps = Capabilities::default();
    let mut origin = String::from("no origin line");
    let mut profile = DriverProfile::Generic;
    let mut plane_ids: Vec<u32> = Vec::new();
    let mut groups: Vec<(LayerTraits, Vec<u32>, u8)> = Vec::new();
    let mut in_frame = false;
    for (n, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        let t: Vec<&str> = line.split_whitespace().collect();
        let Some(&head) = t.first() else { continue };
        let at = |e: String| format!("caps line {}: {e}", n + 1);
        match head {
            "origin" => origin = t[1..].join(" "),
            "profile" => {
                profile = match t.get(1).copied() {
                    Some("generic") => DriverProfile::Generic,
                    Some("imx95dpu") => DriverProfile::Imx95Dpu,
                    // i.MX8M Plus LCDIFv3 (imx-drm), as on the Armadillo-X2:
                    // no scaling and full-output-only on every non-cursor
                    // plane (crates/composition-drm/src/profile/imx8mp.rs).
                    Some("imx8mp") => DriverProfile::Imx8mpLcdifv3,
                    other => return Err(at(format!("unknown profile {other:?}"))),
                }
            }
            "frame" => in_frame = true,
            "end" => in_frame = false,
            _ if in_frame => {}
            "output" if t.len() == 5 => {
                let o = OutputCaps {
                    id: OutputId(num("output id", t[1]).map_err(at)?),
                    size: Size::new(
                        num("width", t[2]).map_err(at)?,
                        num("height", t[3]).map_err(at)?,
                    ),
                    refresh_mhz: num("refresh", t[4]).map_err(at)?,
                };
                caps.outputs
                    .push(o)
                    .map_err(|_| at("too many outputs".into()))?;
            }
            "plane" if t.len() >= 2 => {
                let id: u32 = num("plane id", t[1]).map_err(at)?;
                plane_ids.push(id);
                let p = plane_line(id, &t[2..]).map_err(at)?;
                caps.planes
                    .push(p)
                    .map_err(|_| at("too many planes".into()))?;
            }
            "format" if t.len() == 3 => {
                let p = caps
                    .planes
                    .as_mut_slice()
                    .last_mut()
                    .ok_or(at("format before any plane".into()))?;
                let fm = FormatModifier {
                    format: fourcc(t[1]).map_err(at)?,
                    modifier: Modifier(hex("modifier", t[2]).map_err(at)?),
                };
                p.formats
                    .push(fm)
                    .map_err(|_| at("too many formats".into()))?;
            }
            "group" => {
                let f = fields(&t[1..]).map_err(at)?;
                let get = |k: &str| f.get(k).copied().ok_or(at(format!("group needs {k}=")));
                let names = [
                    ("any", LayerTraits::ANY),
                    ("scaled_h", LayerTraits::SCALED_H),
                    ("scaled_v", LayerTraits::SCALED_V),
                    ("yuv", LayerTraits::YUV),
                ];
                let mut traits = LayerTraits(0);
                for part in get("consumers")?.split(',') {
                    traits = traits.union(lookup("consumer", part, &names).map_err(at)?);
                }
                let ids = get("planes")?
                    .split(',')
                    .map(|p| num("plane id", p))
                    .collect::<Res<Vec<u32>>>()
                    .map_err(at)?;
                groups.push((traits, ids, num("capacity", get("capacity")?).map_err(at)?));
            }
            // Header and anything else of the topology format is not needed here.
            "xcheck" | "buffer" | "layer" => {}
            other => return Err(at(format!("unknown record `{other}`"))),
        }
    }
    if caps.outputs.is_empty() || caps.planes.is_empty() {
        return Err("caps: need at least one output and one plane".into());
    }
    for (traits, ids, capacity) in groups {
        let mut mask = 0u32;
        for id in ids {
            let i = plane_ids
                .iter()
                .position(|p| *p == id)
                .ok_or(format!("caps: group names unknown plane {id}"))?;
            mask |= 1 << i;
        }
        let g = ResourceGroup {
            consumers: traits,
            planes: mask,
            capacity,
        };
        caps.resource_groups
            .push(g)
            .map_err(|_| "caps: too many groups".to_string())?;
    }
    profile.apply(&mut caps);
    Ok(Caps { caps, origin })
}

fn plane_line(id: u32, t: &[&str]) -> Res<PlaneCaps> {
    let mut f = fields(t)?;
    let mut take = |k: &str| f.remove(k).ok_or(format!("plane {id} needs {k}="));
    let kind = match take("kind")? {
        "primary" => PlaneKind::Primary,
        "overlay" => PlaneKind::Overlay,
        "cursor" => PlaneKind::Cursor,
        k => return Err(format!("unknown kind `{k}`")),
    };
    let outputs = hex("outputs", take("outputs")?)? as u32;
    let zpos = {
        let z = take("zpos")?;
        if let Some(n) = z.strip_prefix("fixed:") {
            Zpos::Fixed(num("zpos", n)?)
        } else {
            let (min, max) = z.split_once("..").ok_or(format!("bad zpos `{z}`"))?;
            let (min, max) = (num("zpos", min)?, num("zpos", max)?);
            Zpos::Range { min, max }
        }
    };
    let plane_alpha = take("alpha")? == "1";
    let blend_modes = set_of("blend", take("blend")?, &BLENDS, |m| m.mask())?;
    let transforms = set_of("transform", take("transforms")?, &TRANSFORMS, |m| m.mask())?;
    let scaling = match f.remove("scaling") {
        None | Some("none") => None,
        Some(s) => {
            let bad = || format!("bad scaling `{s}`");
            let (up, down) = s.split_once('/').ok_or_else(bad)?;
            let up = up.strip_prefix("up:").ok_or_else(bad)?;
            let down = down.strip_prefix("down:").ok_or_else(bad)?;
            Some(ScaleLimits {
                max_upscale: hex("scaling", up)? as u32,
                max_downscale: hex("scaling", down)? as u32,
            })
        }
    };
    let max_source = match f.remove("max_source") {
        None | Some("none") => None,
        Some(s) => {
            let [w, h] = nums::<2, u32>("max_source", s, 'x')?;
            Some(Size::new(w, h))
        }
    };
    let full_output_only = f.remove("full_output") == Some("1");
    // zpos_now orders planes for libliftoff only; the advisory planner ignores it.
    f.remove("zpos_now");
    if let Some(k) = f.keys().next() {
        return Err(format!("unknown plane key `{k}`"));
    }
    Ok(PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs,
        scaling,
        max_source,
        plane_alpha,
        blend_modes,
        transforms,
        zpos,
        full_output_only,
        ..PlaneCaps::default()
    })
}

/// Reads a scene text (format in `docs/wp5-trial-advise.md`).
pub fn parse_scene(text: &str) -> Res<Scene> {
    let mut scene = Scene {
        name: String::from("unnamed"),
        output: None,
        views: Vec::new(),
    };
    for (n, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        let t: Vec<&str> = line.split_whitespace().collect();
        let Some(&head) = t.first() else { continue };
        let at = |e: String| format!("scene line {}: {e}", n + 1);
        match (head, t.len()) {
            ("scene", 2) => scene.name = t[1].to_string(),
            ("output", 2) => scene.output = Some(num("output id", t[1]).map_err(at)?),
            ("layer", len) if len >= 2 => {
                let view = view_line(scene.views.len(), t[1], &t[2..]).map_err(at)?;
                scene.views.push(view);
            }
            _ => return Err(at(format!("cannot read `{line}`"))),
        }
    }
    if scene.views.is_empty() {
        return Err("scene: no layer lines".into());
    }
    Ok(scene)
}

fn view_line(index: usize, name: &str, t: &[&str]) -> Res<View> {
    let mut f = fields(t)?;
    let mut take = |k: &str| f.remove(k).ok_or(format!("layer {name} needs {k}="));
    let [w, h] = nums::<2, u32>("size", take("size")?, 'x')?;
    let info = BufferInfo {
        size: Size::new(w, h),
        format: fourcc(take("format")?)?,
        modifier: Modifier(hex("modifier", take("modifier")?)?),
    };
    let dst = rect("dst", take("dst")?)?;
    let src = match f.remove("src") {
        Some(s) => rect("src", s)?,
        None => Rect::new(0, 0, w, h),
    };
    let z = match f.remove("z") {
        Some(z) => num("z", z)?,
        None => index as i32,
    };
    let mut layer = Layer::new(BufferId(index as u32), src, dst, z);
    if let Some(a) = f.remove("alpha") {
        layer.alpha = num("alpha", a)?;
    }
    if let Some(b) = f.remove("blend") {
        layer.blend = lookup("blend", b, &BLENDS)?;
    }
    if let Some(x) = f.remove("transform") {
        layer.transform = lookup("transform", x, &TRANSFORMS)?;
    }
    let compositor = match f.remove("compositor") {
        None => None,
        Some("renderer") => Some(Compositor::Renderer),
        Some(s) => match s.strip_prefix("plane:") {
            Some(id) => Some(Compositor::Plane(num("compositor plane", id)?)),
            None => return Err(format!("bad compositor `{s}` (plane:<id> or renderer)")),
        },
    };
    if let Some(k) = f.keys().next() {
        return Err(format!("unknown layer key `{k}`"));
    }
    Ok(View {
        name: name.to_string(),
        info,
        layer,
        compositor,
    })
}

fn blocker_name(b: Blocker) -> &'static str {
    match b {
        Blocker::None => "none",
        Blocker::Static => "static",
        Blocker::Combination => "combination",
        Blocker::Backend => "backend",
        Blocker::Clip => "clip",
        Blocker::Budget => "budget",
    }
}

fn advice_cell(a: &LayerAdvice) -> String {
    match a.placement {
        Placement::Plane(asg) => format!("plane {} (zpos {})", asg.plane.0, asg.zpos),
        Placement::Hidden => "hidden".to_string(),
        Placement::Compose if a.reasons.is_empty() => {
            format!("compose (blocker: {})", blocker_name(a.blocker))
        }
        Placement::Compose => format!(
            "compose (blocker: {}, {:?})",
            blocker_name(a.blocker),
            a.reasons
        ),
    }
}

/// `Some(true/false)` if both sides are known, `None` for the renderer-vs-hidden case.
fn same(c: Option<Compositor>, a: &LayerAdvice) -> &'static str {
    match (c, a.placement) {
        (None, _) => "-",
        (Some(Compositor::Plane(p)), Placement::Plane(asg)) => {
            if asg.plane.0 == p {
                "yes"
            } else {
                "no"
            }
        }
        (Some(Compositor::Renderer), Placement::Compose) => "yes",
        (Some(_), Placement::Hidden) => "n/a",
        _ => "no",
    }
}

/// Runs `advise` for the scene and returns the §4 table with its heading.
pub fn render(caps: &Caps, scene: &Scene, compose: bool) -> Res<String> {
    let output = match scene.output {
        Some(id) => OutputId(id),
        None => caps.caps.outputs[0].id,
    };
    let out_caps = caps
        .caps
        .output_index(output)
        .map(|i| caps.caps.outputs[i])
        .ok_or(format!("scene: output {} is not in the caps", output.0))?;
    let layers: Vec<Layer> = scene.views.iter().map(|v| v.layer).collect();
    let buffers = Buffers(scene.views.iter().map(|v| v.info).collect());
    let frame = Frame {
        output,
        layers: &layers,
    };
    let options = AdviseOptions {
        compose: compose.then_some(ComposeTarget {
            format: PixelFormat::ARGB8888,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Premultiplied,
        }),
        ..AdviseOptions::default()
    };
    let advice: Advice = advise(&frame, &caps.caps, &buffers, &options, |_, _| {
        Verdict::Accept
    })
    .map_err(|e| format!("advise: {e:?}"))?;

    let mut s = String::new();
    let _ = writeln!(s, "scene: {}", scene.name);
    let _ = writeln!(
        s,
        "output: {} {}x{}",
        out_caps.id.0, out_caps.size.width, out_caps.size.height
    );
    let _ = writeln!(s, "caps origin: {}", caps.origin);
    let _ = writeln!(
        s,
        "advice: planner only, composition {}",
        if compose { "allowed" } else { "forbidden" }
    );
    s.push('\n');
    s.push_str(
        "| view | compositor: plane or renderer | advise: plane or compose | same? | \
         kernel accepts advice (TEST_ONLY)? |\n|---|---|---|---|---|\n",
    );
    let (mut known, mut equal) = (0, 0);
    for (v, a) in scene.views.iter().zip(advice.layers()) {
        let c = match v.compositor {
            None => "not recorded".to_string(),
            Some(Compositor::Plane(p)) => format!("plane {p}"),
            Some(Compositor::Renderer) => "renderer".to_string(),
        };
        let verdict = same(v.compositor, a);
        if verdict == "yes" || verdict == "no" {
            known += 1;
            equal += usize::from(verdict == "yes");
        }
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | not measured |",
            v.name,
            c,
            advice_cell(a),
            verdict
        );
    }
    s.push('\n');
    let _ = writeln!(
        s,
        "promoted: {} of {} views on planes",
        advice.promoted(),
        scene.views.len()
    );
    match (advice.compose_run(), advice.compose()) {
        (Some((lo, hi)), Some(c)) => {
            let _ = writeln!(
                s,
                "compose run: {lo}..{hi} (stack positions, inclusive), target on plane {}",
                c.plane.0
            );
        }
        (Some((lo, hi)), None) => {
            let _ = writeln!(s, "compose run: {lo}..{hi}, no composition target");
        }
        _ => {
            let _ = writeln!(s, "compose run: none");
        }
    }
    if known > 0 {
        let _ = writeln!(s, "same placement: {equal} of {known} compared views");
    }
    let _ = writeln!(s, "candidates: {}", advice.candidates());
    let _ = writeln!(s, "timing: not measured");
    Ok(s)
}

fn run(args: &[String]) -> Res<String> {
    let compose = !args.iter().any(|a| a == "--no-compose");
    let paths: Vec<&String> = args.iter().filter(|a| *a != "--no-compose").collect();
    let [caps_path, scene_path] = paths[..] else {
        return Err("usage: trial_advise <caps.xcheck> <scene> [--no-compose]".into());
    };
    let read = |p: &str| std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"));
    let caps = parse_caps(&read(caps_path)?)?;
    let scene = parse_scene(&read(scene_path)?)?;
    render(&caps, &scene, compose)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(out) => print!("{out}"),
        Err(e) => {
            eprintln!("trial_advise: {e}");
            std::process::exit(2);
        }
    }
}
