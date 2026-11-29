//! AM62P-like two-plane topology on the fake engine: releases match latched
//! submissions.
//!
//! HOST SIMULATION, NOT A HARDWARE RESULT. Nothing here ran on a board, a
//! DSS or an R5F. One output, two planes (a safety plane `vidl1` and a
//! producer plane `vid`), and the fake backend's single latch per vsync
//! stands in for the GO bit. `replace_pending` is on, so a second frame
//! before a vsync supersedes the first.
//!
//! Gap: the fake engine reports no per-plane event. `Presented`/`Dropped`
//! are per submission, `Released` is per buffer. The per-plane view is
//! therefore built by the test: each plane's layer has its own buffers, and
//! the planes' latched buffer is read back from `FakeBackend::scanout`.
//! Whether a frame supersedes another is decided by the test, and the
//! assertions use only what the engine reports.
//!
//! Asserted: (a) each submission gets exactly one of `Presented` or
//! `Dropped`; (b) a buffer that was latched on a plane is released only
//! after a later frame has latched on that plane without it; (c) after the
//! last vsync the buffers on screen are held, and released buffers plus
//! held buffers equal all buffers submitted.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, FormatModifier, Frame,
    Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, Rect, Size,
    SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const PANEL: Size = Size::new(256, 128);
const FULL: Rect = Rect::new(0, 0, 256, 128);
const VSYNCS: usize = 150;

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: PANEL,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for (id, kind) in [
        (PlaneId(1), PlaneKind::Primary),
        (PlaneId(0), PlaneKind::Overlay),
    ] {
        let mut p = PlaneCaps {
            id,
            kind,
            outputs: 1,
            plane_alpha: true,
            blend_modes: BlendMode::Premultiplied.mask() | BlendMode::Opaque.mask(),
            zpos: Zpos::Range { min: 0, max: 1 },
            ..PlaneCaps::default()
        };
        p.formats
            .push(FormatModifier::linear(PixelFormat::ARGB8888))
            .unwrap();
        caps.planes.push(p).unwrap();
    }
    caps.replace_pending = true;
    caps
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

type Eng = Engine<FakeBackend>;

fn new_buffer(e: &mut Eng, next: &mut u32) -> BufferId {
    let id = BufferId(*next);
    *next += 1;
    e.register_buffer(
        id,
        BufferInfo {
            size: PANEL,
            format: PixelFormat::ARGB8888,
            modifier: Modifier::LINEAR,
        },
    )
    .unwrap();
    e.finish_write(id).unwrap();
    id
}

fn drain(e: &mut Eng, log: &mut Vec<DisplayEvent>) {
    while let Some(ev) = e.poll_event().unwrap() {
        // The buffer table is bounded: give a released buffer back.
        if let DisplayEvent::Released { buffer } = ev {
            e.unregister_buffer(buffer).unwrap();
        }
        log.push(ev);
    }
}

#[test]
fn releases_match_latched_submissions_per_plane() {
    let mut e = Engine::new(FakeBackend::new(caps()));
    let mut rng = Lcg(0x62_50);
    let mut next = 1u32;
    let mut log: Vec<DisplayEvent> = Vec::new();

    // Current buffer per plane; None until first created. Safety plane
    // changes rarely, producer plane often.
    let mut safety: Option<BufferId> = None;
    let mut producer: Option<BufferId> = None;
    let mut submissions: Vec<SubmissionId> = Vec::new();
    // All buffers ever used on each plane, in submission order.
    let mut used: [Vec<BufferId>; 2] = [Vec::new(), Vec::new()];
    // Per vsync: index into `log` after draining, and what each plane
    // showed (safety, producer buffer ids).
    let mut shown: Vec<(usize, Option<BufferId>, Option<BufferId>)> = Vec::new();

    for tick in 0..VSYNCS {
        let frames = 1 + (rng.next() % 3 == 0) as usize + (rng.next() % 7 == 0) as usize;
        let idle = rng.next() % 6 == 0;
        for _ in 0..if idle { 0 } else { frames } {
            if safety.is_none() || rng.next() % 5 == 0 {
                let b = new_buffer(&mut e, &mut next);
                used[0].push(b);
                safety = Some(b);
            }
            if producer.is_none() || rng.next() % 4 != 0 {
                let b = new_buffer(&mut e, &mut next);
                used[1].push(b);
                producer = Some(b);
            }
            let mut a = Layer::new(safety.unwrap(), FULL, FULL, 0);
            a.blend = BlendMode::Opaque;
            let mut b = Layer::new(producer.unwrap(), FULL, FULL, 1);
            b.blend = BlendMode::Premultiplied;
            let layers = [a, b];
            let s = e
                .present(&Frame {
                    output: OUT,
                    layers: &layers,
                })
                .unwrap();
            submissions.push(s);
            drain(&mut e, &mut log);
        }
        e.backend_mut().vsync();
        drain(&mut e, &mut log);
        let on = e.backend().scanout(OUT).map(|s| s.to_vec());
        let (mut sb, mut pb) = (None, None);
        for p in on.iter().flatten() {
            if p.plane == PlaneId(1) {
                sb = Some(p.buffer);
            } else {
                pb = Some(p.buffer);
            }
        }
        shown.push((log.len(), sb, pb));
        let _ = tick;
    }

    // (a) every submission is reported exactly once.
    let mut seen: BTreeMap<SubmissionId, usize> = BTreeMap::new();
    for ev in &log {
        match ev {
            DisplayEvent::Presented { submission, .. }
            | DisplayEvent::Dropped { submission, .. } => {
                *seen.entry(*submission).or_default() += 1
            }
            _ => {}
        }
    }
    for s in &submissions {
        assert_eq!(seen.get(s), Some(&1), "submission {s:?} reported once");
    }
    assert_eq!(seen.len(), submissions.len(), "no unknown submission");
    assert!(
        log.iter()
            .any(|e| matches!(e, DisplayEvent::Dropped { .. })),
        "scenario must supersede at least one frame"
    );

    // Release position of each buffer; a buffer is released at most once.
    let mut released_at: BTreeMap<BufferId, usize> = BTreeMap::new();
    for (i, ev) in log.iter().enumerate() {
        if let DisplayEvent::Released { buffer } = ev {
            assert!(released_at.insert(*buffer, i).is_none(), "{buffer:?} twice");
        }
    }

    // (b) a latched buffer is released only after a later buffer latched on
    // the same plane.
    for (plane, name) in [(1usize, "producer"), (0usize, "safety")] {
        let latched_seq: Vec<(usize, BufferId)> = shown
            .iter()
            .filter_map(|(at, s, p)| {
                let b = if plane == 1 { *p } else { *s };
                b.map(|b| (*at, b))
            })
            .collect();
        for w in latched_seq.windows(2) {
            let ((_, old), (at_new, new)) = (w[0], w[1]);
            if old == new {
                assert!(
                    released_at.get(&old).is_none_or(|&r| r >= at_new),
                    "{name}: {old:?} released while still on screen"
                );
            }
        }
        for (k, (_, b)) in latched_seq.iter().enumerate() {
            let Some(&r) = released_at.get(b) else {
                continue;
            };
            // First vsync at which a different buffer was on screen after b.
            let later = latched_seq[k..]
                .iter()
                .find(|(_, x)| x != b)
                .map(|(at, _)| *at);
            let later = later.unwrap_or_else(|| panic!("{name}: {b:?} released while on screen"));
            // The event order inside a vsync batch: release follows the latch
            // that replaced it, so it must lie within or after that batch.
            let batch_start = shown
                .iter()
                .position(|(at, ..)| *at == later)
                .map(|i| if i == 0 { 0 } else { shown[i - 1].0 })
                .unwrap();
            assert!(
                r >= batch_start,
                "{name}: {b:?} released before its successor latched"
            );
        }
    }

    // (c) held plus released buffers equal everything submitted.
    let (_, sb, pb) = *shown.last().unwrap();
    let held: BTreeSet<BufferId> = [sb, pb].into_iter().flatten().collect();
    assert_eq!(
        held.len(),
        2,
        "both planes show a buffer after the last vsync"
    );
    for b in &held {
        assert!(!released_at.contains_key(b), "{b:?} on screen but released");
    }
    let all: BTreeSet<BufferId> = used.iter().flatten().copied().collect();
    let released: BTreeSet<BufferId> = released_at.keys().copied().collect();
    assert!(released.is_disjoint(&held));
    assert_eq!(
        released.len() + held.len(),
        all.len(),
        "releases + held = buffers"
    );
    assert_eq!(
        &released.union(&held).copied().collect::<BTreeSet<_>>(),
        &all
    );
}
