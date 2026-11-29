//! Commits against latches on the AM62P DSS two-plane topology, on the fake
//! backend (M3, host side, bounded).
//!
//! HOST SIMULATION, NOT A HARDWARE RESULT. Plane `VID` (id 31, primary) and
//! plane `VIDL` (id 41, overlay) share one video port. Nothing here ran on
//! the board. "Latched" is the number of `Presented` events and "commits" is
//! `FakeBackend::commit_count()`; "releases" are `Released` events.
//!
//! Difference from `docs/am62p-dss-gobit-source.md`: the fake keeps one
//! pending commit per output and, when replacement is allowed
//! (`replace_pending`), a second commit before the vsync replaces the first,
//! which is reported `Dropped` and never `Presented`. On the DSS a second GO
//! write while GO is still 1 is, by the study's inferred reading, a no-op on
//! the bit and both shadow writes are latched by one copy. So the fake counts
//! one latch for two commits, as the hardware would, but it does not credit
//! the earlier submission; and it releases the earlier frame's buffers
//! although the hardware never shows them. The fake also has no GO bit,
//! no VFP deadline and no VSYNC/FRAMEDONE distinction.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, DisplayEvent, Engine, FormatModifier, Frame,
    Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps, PlaneId, PlaneKind, Rect, Size,
    SubmissionId, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const VID: PlaneId = PlaneId(31);
const VIDL: PlaneId = PlaneId(41);
const PANEL: Size = Size::new(1280, 720);

type Eng = Engine<FakeBackend>;

fn caps() -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: PANEL,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for (id, kind, z) in [(VID, PlaneKind::Primary, 0), (VIDL, PlaneKind::Overlay, 1)] {
        let mut p = PlaneCaps {
            id,
            kind,
            outputs: 1,
            zpos: Zpos::Fixed(z),
            blend_modes: BlendMode::Opaque.mask() | BlendMode::Premultiplied.mask(),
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

fn engine() -> Eng {
    Engine::new(FakeBackend::new(caps()))
}

fn buf(e: &mut Eng, id: u32) -> BufferId {
    let id = BufferId(id);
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

fn layer(b: BufferId, z: i32) -> Layer {
    let r = Rect::new(0, 0, PANEL.width, PANEL.height);
    let mut l = Layer::new(b, r, r, z);
    l.blend = BlendMode::Premultiplied;
    l
}

fn present(e: &mut Eng, layers: &[Layer]) -> SubmissionId {
    e.present(&Frame {
        output: OUT,
        layers,
    })
    .unwrap()
}

#[derive(Debug, Default, PartialEq)]
struct Counts {
    latched: u32,
    dropped: u32,
    released: Vec<BufferId>,
}

fn drain(e: &mut Eng) -> Counts {
    let mut c = Counts::default();
    while let Some(ev) = e.poll_event().unwrap() {
        match ev {
            DisplayEvent::Presented { .. } => c.latched += 1,
            DisplayEvent::Dropped { .. } => c.dropped += 1,
            DisplayEvent::Released { buffer } => c.released.push(buffer),
            _ => {}
        }
    }
    c
}

#[test]
fn one_commit_per_vsync_latches_each_and_releases_the_previous_frame() {
    let mut e = engine();
    let ids = [buf(&mut e, 1), buf(&mut e, 2), buf(&mut e, 3)];
    let mut latched = 0;
    for (i, id) in ids.into_iter().enumerate() {
        present(&mut e, &[layer(id, 0)]);
        e.backend_mut().vsync();
        let got = drain(&mut e);
        assert_eq!(got.latched, 1);
        assert_eq!(got.dropped, 0);
        // The previous frame's buffer is free once the new one is on screen.
        let expect = if i == 0 { vec![] } else { vec![ids[i - 1]] };
        assert_eq!(got.released, expect);
        latched += got.latched;
    }
    assert_eq!(e.backend().commit_count(), 3);
    assert_eq!(latched, 3);
}

#[test]
fn two_commits_before_one_vsync_give_one_latch_and_free_the_first_frame() {
    let mut e = engine();
    let (a, b) = (buf(&mut e, 1), buf(&mut e, 2));
    present(&mut e, &[layer(a, 0)]);
    present(&mut e, &[layer(b, 0)]);
    assert_eq!(e.backend().commit_count(), 2);
    e.backend_mut().vsync();
    let got = drain(&mut e);
    // Two commits, one latch: as the study reads the GO bit. The earlier
    // submission is `Dropped` here, which the hardware has no event for.
    assert_eq!(got.latched, 1);
    assert_eq!(got.dropped, 1);
    // The earlier frame was never shown and is released without a latch.
    assert_eq!(got.released, [a]);
}

#[test]
fn a_commit_with_no_vsync_is_not_latched_and_releases_nothing() {
    let mut e = engine();
    let a = buf(&mut e, 1);
    let s = present(&mut e, &[layer(a, 0)]);
    assert_eq!(e.backend().commit_count(), 1);
    assert_eq!(e.backend().pending(OUT), Some(s));
    assert!(e.backend().scanout(OUT).is_none());
    assert_eq!(drain(&mut e), Counts::default());
}

#[test]
fn idle_vsyncs_latch_and_release_nothing() {
    let mut e = engine();
    let a = buf(&mut e, 1);
    present(&mut e, &[layer(a, 0)]);
    e.backend_mut().vsync();
    assert_eq!(drain(&mut e).latched, 1);
    for _ in 0..4 {
        e.backend_mut().vsync();
    }
    assert_eq!(drain(&mut e), Counts::default());
    assert_eq!(e.backend().commit_count(), 1);
}

#[test]
fn safety_and_producer_planes_in_one_commit_are_one_latch() {
    let mut e = engine();
    let (prod, safety) = (buf(&mut e, 1), buf(&mut e, 2));
    present(&mut e, &[layer(prod, 0), layer(safety, 1)]);
    e.backend_mut().vsync();
    let got = drain(&mut e);
    assert_eq!(e.backend().commit_count(), 1);
    assert_eq!(got.latched, 1);
    assert_eq!(got.released, Vec::<BufferId>::new());
    let on: Vec<_> = e
        .backend()
        .scanout(OUT)
        .unwrap()
        .iter()
        .map(|p| (p.plane, p.buffer))
        .collect();
    assert_eq!(on, [(VID, prod), (VIDL, safety)]);
}
