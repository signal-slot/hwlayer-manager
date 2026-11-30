//! Search counters of `composition_core::advise` on dense scenes.
//!
//! These are HOST OPERATION COUNTS ONLY: how many candidates were planned
//! (`Advice::candidates`) and how often the caller's check was called
//! (`Advice::backend_checks`) on modelled scenes. There is no timing here, no
//! hardware result, and no comparison with libliftoff. Run with
//! `--nocapture` to print the table.
//!
//! Scenes: 4, 8, 12 and 16 layers on 2, 4 and 8 planes (one primary plus
//! overlays, all reaching one output, XRGB8888 linear). Each size runs with
//! the default options (no composition allowed) and with the default limits
//! plus a composition target, and is checked for (a) counters within the
//! limits of `AdviseOptions` / `SearchLimits`, (b) the counters equal what a
//! counting check saw, and (c) identical counters across two identical calls.

use composition_core::{
    advise, AdviseOptions, BlendMode, BufferId, BufferInfo, BufferLookup, Capabilities,
    ComposeTarget, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat,
    PlaneCaps, PlaneId, PlaneKind, Rect, Size, Verdict, Zpos, MAX_CANDIDATES,
};

const XR24: PixelFormat = PixelFormat::XRGB8888;
const OUTPUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);
const SIDE: u32 = 256;

struct Buffers;

impl BufferLookup for Buffers {
    fn buffer_info(&self, _buffer: BufferId) -> Option<BufferInfo> {
        Some(BufferInfo {
            size: Size::new(SIDE, SIDE),
            format: XR24,
            modifier: Modifier::LINEAR,
        })
    }
}

fn caps(planes: u32) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUTPUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for i in 0..planes {
        let mut p = PlaneCaps {
            id: PlaneId(30 + i),
            kind: if i == 0 {
                PlaneKind::Primary
            } else {
                PlaneKind::Overlay
            },
            outputs: 0b1,
            zpos: Zpos::Range { min: 0, max: 15 },
            plane_alpha: true,
            blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
            ..PlaneCaps::default()
        };
        p.formats.push(FormatModifier::linear(XR24)).unwrap();
        caps.planes.push(p).unwrap();
    }
    caps
}

/// `n` overlapping layers of the same size, stacked in order.
fn layers(n: usize) -> Vec<Layer> {
    (0..n)
        .map(|i| {
            let off = 16 * i as i32;
            Layer::new(
                BufferId(100 + i as u32),
                Rect::new(0, 0, SIDE, SIDE),
                Rect::new(off, off, SIDE, SIDE),
                i as i32,
            )
        })
        .collect()
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct Counters {
    ok: bool,
    candidates: u32,
    checks: u32,
}

fn run(n: usize, planes: u32, options: &AdviseOptions) -> Counters {
    let caps = caps(planes);
    let ls = layers(n);
    let frame = Frame {
        output: OUTPUT,
        layers: &ls,
    };
    let mut seen = 0u32;
    let result = advise(&frame, &caps, &Buffers, options, |_, _| {
        seen += 1;
        Verdict::Accept
    });
    match result {
        Ok(a) => {
            assert_eq!(a.backend_checks(), seen, "{n} layers / {planes} planes");
            Counters {
                ok: true,
                candidates: a.candidates(),
                checks: a.backend_checks(),
            }
        }
        // An error carries no counters; the check count is what we saw.
        Err(_) => Counters {
            ok: false,
            candidates: 0,
            checks: seen,
        },
    }
}

#[test]
fn counters_stay_within_limits_and_are_deterministic() {
    let default = AdviseOptions::default();
    let composing = AdviseOptions {
        compose: Some(ComposeTarget {
            format: XR24,
            modifier: Modifier::LINEAR,
            blend: BlendMode::Opaque,
        }),
        ..AdviseOptions::default()
    };
    println!("host operation counts only; no timing, no hardware, no libliftoff comparison");
    println!("options    layers planes  ok  candidates  backend_checks");
    for (name, options) in [("default", &default), ("+compose", &composing)] {
        let max_cand = options.max_candidates.min(MAX_CANDIDATES);
        for planes in [2u32, 4, 8] {
            for n in [4usize, 8, 12, 16] {
                let a = run(n, planes, options);
                let b = run(n, planes, options);
                assert_eq!(a, b, "{name} {n}/{planes}: counters differ across calls");
                assert!(
                    a.candidates <= max_cand,
                    "{name} {n}/{planes}: {} candidates > {max_cand}",
                    a.candidates
                );
                assert!(
                    a.checks <= options.limits.backend_checks,
                    "{name} {n}/{planes}: {} checks > {}",
                    a.checks,
                    options.limits.backend_checks
                );
                println!(
                    "{name:<10} {n:>6} {planes:>6}  {:>2}  {:>10}  {:>14}",
                    a.ok as u8, a.candidates, a.checks
                );
            }
        }
    }
}
