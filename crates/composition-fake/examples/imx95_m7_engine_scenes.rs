//! The scenes of `tests/board/imx95_m7_engine`, planned on the host.
//!
//! Builds the same five scenes the i.MX95 Cortex-M7 app submits (same
//! buffers, sizes, formats, layers and z-order) against a capability set that
//! mirrors the app's one-plane backend, and prints one deterministic line per
//! plan decision, followed by one `M7E: plan` line per assignment in the
//! app's own format. A later M7 log can be diffed against this output.
//! Everything here is host output of the portable planner with the fake
//! backend: **not measured** on any board, and no hardware claim.
//!
//! Run with `cargo run -p composition-fake --example imx95_m7_engine_scenes`
//! (it takes no arguments and prints the same text on every run). To compare
//! with a captured M7 log, keep only the `M7E: plan` lines of each side, for
//! example `grep '^M7E: plan'`, and run `diff` on them; the `scene` lines use
//! the `result=` and `assign=` fields of `docs/trace-format.md` §3.6 and §3.7
//! and can be matched against the app's `plan:` and `not planned:` lines by
//! scene order.
//!
//! Assumptions, taken from the app's source and not from hardware:
//! - one output, id 0, 1280x800 (the app's `OUT_W` x `OUT_H`), refresh unknown;
//! - one primary plane, id 0, linear RGB565, RGB888 (`RG24`) and ARGB8888, no
//!   scaling, no plane alpha, opaque blend and normal transform only, fixed
//!   zpos 0, full-output only, `replace_pending` off (the C app's capability
//!   table);
//! - the app's backend accepts every assignment on plane index 0; the fake
//!   backend does the same here, so the planner's own rules decide;
//! - every layer's buffer is drawn and ready before its scene is presented;
//! - the C app reports the latch at once; here `FakeBackend::vsync` stands in.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, Error, FormatModifier,
    Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, Rect,
    Size, Transform, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const OUT_W: u32 = 1280;
const OUT_H: u32 = 800;

const BUF_UI: BufferId = BufferId(1);
const BUF_VIDEO: BufferId = BufferId(2);
const BUF_SMALL: BufferId = BufferId(3);
const BUF_FB: BufferId = BufferId(4);

const RGB888: PixelFormat = PixelFormat::fourcc(b"RG24");

fn capabilities() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(OUT_W, OUT_H),
            refresh_mhz: 0,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PlaneId(0),
        kind: PlaneKind::Primary,
        outputs: 1,
        scaling: None,
        max_source: None,
        plane_alpha: false,
        blend_modes: BlendMode::Opaque.mask(),
        transforms: Transform::Normal.mask(),
        zpos: Zpos::Fixed(0),
        full_output_only: true,
        ..PlaneCaps::default()
    };
    for format in [PixelFormat::RGB565, RGB888, PixelFormat::ARGB8888] {
        plane.formats.push(FormatModifier::linear(format)).unwrap();
    }
    caps.planes.push(plane).unwrap();
    caps.replace_pending = false;
    caps
}

fn buffer(width: u32, height: u32, format: PixelFormat) -> BufferInfo {
    BufferInfo {
        size: Size::new(width, height),
        format,
        modifier: Modifier::LINEAR,
    }
}

fn rect_list(r: &Rect) -> String {
    format!("{},{},{},{}", r.x, r.y, r.width, r.height)
}

fn reason_names(bits: u32) -> String {
    const NAMES: [&str; 11] = [
        "output",
        "format",
        "scaling",
        "source-size",
        "alpha",
        "blend",
        "transform",
        "full-output",
        "z-order",
        "resource",
        "in-use",
    ];
    NAMES
        .iter()
        .enumerate()
        .filter(|(i, _)| bits & (1 << i) != 0)
        .map(|(_, n)| *n)
        .collect::<Vec<_>>()
        .join(",")
}

/// The trace-format code of a planning error (docs/trace-format.md §3.7).
fn refusal(error: &Error) -> String {
    match error {
        Error::Plan(composition_core::PlanError::NoPlane { layer, reasons }) => format!(
            "plan.no_plane layer={layer} reasons=0x{:x} reason-names={}",
            reasons.bits(),
            reason_names(reasons.bits())
        ),
        other => format!("error={other:?}"),
    }
}

fn scene(engine: &mut Engine<FakeBackend>, index: usize, name: &str, layers: &[Layer]) {
    // Every buffer is drawn and ready; ignore "not writable" for a buffer
    // that an earlier scene already finished.
    for layer in layers {
        let _ = engine.finish_write(layer.buffer);
    }
    let frame = Frame {
        output: OUT,
        layers,
    };
    let head = format!(
        "scene={index} name=\"{name}\" out={} layers={}",
        OUT.0,
        layers.len()
    );
    match engine.validate(&frame) {
        Ok(plan) => {
            let assign = if plan.assignments().is_empty() {
                "-".to_string()
            } else {
                plan.assignments()
                    .iter()
                    .map(|a| {
                        format!(
                            "{}:{}:{}:{}:{}:{}",
                            a.layer,
                            a.plane.0,
                            a.plane_index,
                            a.zpos,
                            rect_list(&a.source),
                            rect_list(&a.destination)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(";")
            };
            println!(
                "{head} result=ok n={} assign={assign}",
                plan.assignments().len()
            );
            for a in plan.assignments() {
                println!(
                    "M7E: plan {} {} {} {} {} {} {}",
                    OUT.0,
                    a.plane.0,
                    layers[a.layer].buffer.0,
                    a.destination.x,
                    a.destination.y,
                    a.destination.width,
                    a.destination.height
                );
            }
            engine
                .commit(&frame, &plan)
                .expect("commit of a valid plan");
            engine.backend_mut().vsync();
            let mut presented = 0;
            while let Ok(Some(event)) = engine.poll_event() {
                if matches!(event, DisplayEvent::Presented { .. }) {
                    presented += 1;
                }
            }
            println!("{head} presented={presented}");
        }
        Err(error) => println!("{head} result={}", refusal(&error)),
    }
}

fn main() {
    let mut engine = Engine::new(FakeBackend::new(capabilities()));
    for (id, info) in [
        (BUF_UI, buffer(OUT_W, OUT_H, PixelFormat::XRGB8888)),
        (BUF_VIDEO, buffer(640, 360, PixelFormat::RGB565)),
        (BUF_SMALL, buffer(640, 360, PixelFormat::ARGB8888)),
        (BUF_FB, buffer(OUT_W, OUT_H, PixelFormat::ARGB8888)),
    ] {
        engine.register_buffer(id, info).unwrap();
    }

    let full = Rect::new(0, 0, OUT_W, OUT_H);
    let video_src = Rect::new(0, 0, 640, 360);
    let video_dst = Rect::new(320, 220, 640, 360);
    let scaled_dst = Rect::new(0, 0, 1280, 720);

    println!("# imx95_m7_engine scenes, planned on the host with composition-fake");
    println!("# not measured on hardware; assumptions in the example's doc comment");

    // 1. A full-screen XRGB8888 layer: the plane lists no XRGB8888.
    let s1 = [Layer::new(BUF_UI, full, full, 0)];
    scene(&mut engine, 1, "XRGB8888 primary", &s1);

    // 2. A full-screen ARGB8888 primary, opaque: one plane, one assignment.
    let s2 = [Layer::new(BUF_FB, full, full, 0)];
    scene(&mut engine, 2, "primary only", &s2);

    // 3. The primary plus a 640x360 RGB565 window above it: one plane only.
    let s3 = [
        Layer::new(BUF_FB, full, full, 0),
        Layer::new(BUF_VIDEO, video_src, video_dst, 1),
    ];
    scene(&mut engine, 3, "primary + overlay", &s3);

    // 4. A single window scaled to 1280x720: no scaling, not full output.
    let s4 = [Layer::new(BUF_SMALL, video_src, scaled_dst, 0)];
    scene(&mut engine, 4, "scaled window", &s4);

    // 5. The primary again from the same buffer.
    scene(&mut engine, 5, "primary again", &s2);
}
