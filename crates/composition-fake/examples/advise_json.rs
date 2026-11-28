//! `composition_core::advise` over a few fixed scenes, printed as JSON Lines.
//!
//! Run with `cargo run -p composition-fake --example advise_json`.
//!
//! The output is host-only advice from the advisory planner on modelled
//! capability sets. It is not a hardware result: no `TEST_ONLY` or commit
//! reached a kernel, and nothing here is timed or compared with another
//! planner. The scenes are fixed, so the output is the same on every run.
//!
//! One JSON object per line, in this order of keys:
//!
//! ```text
//! {"scene": str, "output": {"id": n, "width": n, "height": n},
//!  "planes": n, "compose_allowed": bool,
//!  "layers": [{"index": n, "buffer": n, "buffer_width": n,
//!              "buffer_height": n, "format": "FOURCC", "z_order": n,
//!              "alpha": n, "blend": str, "transform": str,
//!              "source": RECT, "destination": RECT}, ...],
//!  "advice": null | {"direct": bool, "promoted": n, "candidates": n,
//!                    "backend_checks": n,
//!                    "compose_run": null | [low, high],
//!                    "compose": null | ASSIGNMENT,
//!                    "layers": [{"index": n, "placement": "plane" |
//!                                "compose" | "hidden", "assignment": null |
//!                                ASSIGNMENT, "blocker": str,
//!                                "reasons": [str, ...]}, ...]},
//!  "error": null | str}
//! ```
//!
//! `RECT` is `{"x": n, "y": n, "width": n, "height": n}`. `ASSIGNMENT` is
//! `{"layer": n, "plane": n, "plane_index": n, "zpos": n, "source": RECT,
//! "destination": RECT}`; `layer` of the composition target is the API's
//! `COMPOSE_LAYER` value. Exactly one of `advice` and `error` is non-null.
//! `blocker` is the `Blocker` variant name, `reasons` the names of the
//! `RejectReasons` bits, `error` the `AdviceError` in debug form.

#![forbid(unsafe_code)]

use std::fmt::Write as _;

use composition_core::{
    advise, Advice, AdviseOptions, Assignment, BlendMode, BufferId, BufferInfo, BufferLookup,
    Capabilities, ComposeTarget, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId,
    PixelFormat, Placement, PlaneCaps, PlaneId, PlaneKind, Rect, ScaleLimits, Size, Transform,
    Verdict, Zpos,
};

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);
const ONE: u32 = 0x1_0000;

const UI: BufferId = BufferId(1);
const VIDEO: BufferId = BufferId(2);
const THUMB: BufferId = BufferId(3);
const MISSING: BufferId = BufferId(99);

struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        let (size, format) = match buffer {
            UI => (SCREEN, PixelFormat::ARGB8888),
            VIDEO => (SCREEN, PixelFormat::NV12),
            THUMB => (Size::new(960, 540), PixelFormat::XRGB8888),
            _ => return None,
        };
        Some(BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        })
    }
}

/// A fixed scene: capabilities, layers and whether composing is allowed.
pub struct Scene {
    /// Scene name, as printed.
    pub name: &'static str,
    /// Modelled planes and output.
    pub caps: Capabilities,
    /// Input layers in frame order.
    pub layers: Vec<Layer>,
    /// Whether a composition target is offered to `advise`.
    pub compose: bool,
}

/// A primary plane plus `overlays` overlays; overlays take NV12 only if
/// `overlay_nv12`.
fn caps(overlays: usize, overlay_nv12: bool) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for index in 0..=overlays {
        let primary = index == 0;
        let mut plane = PlaneCaps {
            id: PlaneId(30 + index as u32),
            kind: if primary {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            },
            outputs: 1,
            zpos: if primary {
                Zpos::Fixed(0)
            } else {
                Zpos::Range {
                    min: 1,
                    max: overlays as i32,
                }
            },
            plane_alpha: !primary,
            blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
            transforms: Transform::Normal.mask(),
            ..PlaneCaps::default()
        };
        let mut formats = vec![PixelFormat::XRGB8888, PixelFormat::ARGB8888];
        if !primary && overlay_nv12 {
            formats.push(PixelFormat::NV12);
        }
        for format in formats {
            plane.formats.push(FormatModifier::linear(format)).unwrap();
        }
        if !primary {
            plane.scaling = Some(ScaleLimits {
                max_upscale: 8 * ONE,
                max_downscale: 4 * ONE,
            });
        }
        caps.planes.push(plane).unwrap();
    }
    caps
}

fn ui(z: i32) -> Layer {
    let mut l = Layer::new(
        UI,
        Rect::new(0, 0, 1920, 1080),
        Rect::new(0, 0, 1920, 1080),
        z,
    );
    l.blend = BlendMode::Premultiplied;
    l
}

fn video(z: i32) -> Layer {
    Layer::new(
        VIDEO,
        Rect::new(0, 0, 1280, 720),
        Rect::new(320, 180, 1280, 720),
        z,
    )
}

fn thumb(z: i32, at: i32) -> Layer {
    Layer::new(
        THUMB,
        Rect::new(0, 0, 960, 540),
        Rect::new(at, at, 640, 360),
        z,
    )
}

/// The fixed scenes, in output order.
pub fn scenes() -> Vec<Scene> {
    let mut faded = ui(2);
    faded.alpha = 0x8000;
    vec![
        Scene {
            name: "direct-ui-video",
            caps: caps(2, true),
            layers: vec![ui(0), video(1)],
            compose: true,
        },
        Scene {
            name: "compose-four-layers-two-planes",
            caps: caps(1, true),
            layers: vec![ui(0), thumb(1, 0), thumb(2, 100), faded],
            compose: true,
        },
        Scene {
            name: "static-video-format",
            caps: caps(2, false),
            layers: vec![ui(0), video(1)],
            compose: true,
        },
        Scene {
            name: "compose-forbidden",
            caps: caps(1, true),
            layers: vec![ui(0), thumb(1, 0), thumb(2, 100)],
            compose: false,
        },
        Scene {
            name: "unknown-buffer-error",
            caps: caps(1, true),
            layers: vec![
                ui(0),
                Layer::new(MISSING, Rect::new(0, 0, 64, 64), Rect::new(0, 0, 64, 64), 1),
            ],
            compose: true,
        },
    ]
}

fn json_str(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn fourcc(format: PixelFormat) -> String {
    format
        .0
        .to_le_bytes()
        .iter()
        .map(|b| {
            if b.is_ascii_graphic() {
                *b as char
            } else {
                '?'
            }
        })
        .collect()
}

fn rect(r: Rect) -> String {
    format!(
        "{{\"x\":{},\"y\":{},\"width\":{},\"height\":{}}}",
        r.x, r.y, r.width, r.height
    )
}

fn assignment(a: &Assignment) -> String {
    format!(
        "{{\"layer\":{},\"plane\":{},\"plane_index\":{},\"zpos\":{},\"source\":{},\"destination\":{}}}",
        a.layer,
        a.plane.0,
        a.plane_index,
        a.zpos,
        rect(a.source),
        rect(a.destination)
    )
}

fn advice_json(advice: &Advice) -> String {
    let mut s = String::new();
    let run = advice
        .compose_run()
        .map_or("null".to_string(), |(l, h)| format!("[{l},{h}]"));
    let compose = advice.compose().map_or("null".to_string(), assignment);
    let _ = write!(
        s,
        "{{\"direct\":{},\"promoted\":{},\"candidates\":{},\"backend_checks\":{},\"compose_run\":{},\"compose\":{},\"layers\":[",
        advice.is_direct(),
        advice.promoted(),
        advice.candidates(),
        advice.backend_checks(),
        run,
        compose
    );
    for (i, l) in advice.layers().iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        let (placement, assign) = match l.placement {
            Placement::Plane(a) => ("plane", assignment(&a)),
            Placement::Compose => ("compose", "null".to_string()),
            Placement::Hidden => ("hidden", "null".to_string()),
        };
        let _ = write!(
            s,
            "{{\"index\":{i},\"placement\":\"{placement}\",\"assignment\":{assign},\"blocker\":"
        );
        json_str(&mut s, &format!("{:?}", l.blocker));
        s.push_str(",\"reasons\":[");
        if !l.reasons.is_empty() {
            let text = format!("{:?}", l.reasons);
            for (k, name) in text.split(" | ").enumerate() {
                if k > 0 {
                    s.push(',');
                }
                json_str(&mut s, name);
            }
        }
        s.push_str("]}");
    }
    s.push_str("]}");
    s
}

/// One JSON object (no newline) for `scene`.
pub fn render(scene: &Scene) -> String {
    let buffers = Buffers;
    let mut s = String::from("{\"scene\":");
    json_str(&mut s, scene.name);
    let _ = write!(
        s,
        ",\"output\":{{\"id\":{},\"width\":{},\"height\":{}}},\"planes\":{},\"compose_allowed\":{},\"layers\":[",
        OUT.0,
        SCREEN.width,
        SCREEN.height,
        scene.caps.planes.len(),
        scene.compose
    );
    for (i, l) in scene.layers.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        let (bw, bh, fmt) = buffers
            .buffer_info(l.buffer)
            .map_or((0, 0, "????".to_string()), |b| {
                (b.size.width, b.size.height, fourcc(b.format))
            });
        let _ = write!(
            s,
            "{{\"index\":{i},\"buffer\":{},\"buffer_width\":{bw},\"buffer_height\":{bh},\"format\":",
            l.buffer.0
        );
        json_str(&mut s, &fmt);
        let _ = write!(
            s,
            ",\"z_order\":{},\"alpha\":{},\"blend\":",
            l.z_order, l.alpha
        );
        json_str(&mut s, &format!("{:?}", l.blend));
        s.push_str(",\"transform\":");
        json_str(&mut s, &format!("{:?}", l.transform));
        let _ = write!(
            s,
            ",\"source\":{},\"destination\":{}}}",
            rect(l.source),
            rect(l.destination)
        );
    }
    s.push_str("],");
    let options = AdviseOptions {
        compose: scene.compose.then_some(ComposeTarget {
            format: PixelFormat::ARGB8888,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Premultiplied,
        }),
        ..AdviseOptions::default()
    };
    let frame = Frame {
        output: OUT,
        layers: &scene.layers,
    };
    match advise(&frame, &scene.caps, &buffers, &options, |_, _| {
        Verdict::Accept
    }) {
        Ok(advice) => {
            let _ = write!(s, "\"advice\":{},\"error\":null}}", advice_json(&advice));
        }
        Err(e) => {
            s.push_str("\"advice\":null,\"error\":");
            json_str(&mut s, &format!("{e:?}"));
            s.push('}');
        }
    }
    s
}

/// Every scene as one JSON line each, newline-terminated.
pub fn render_all() -> String {
    scenes().iter().fold(String::new(), |mut out, scene| {
        out.push_str(&render(scene));
        out.push('\n');
        out
    })
}

#[allow(dead_code)]
fn main() {
    print!("{}", render_all());
}
