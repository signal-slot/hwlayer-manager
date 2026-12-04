//! Cursor-plane use on the modelled STM32MP257F-DK (LTDC) topology.
//!
//! MODEL, NOT A HARDWARE RESULT, and partly INFERRED. The three planes (34
//! Primary, 42 and 49 Overlay) are typed in as in `topology_stm32mp257.rs`
//! (`docs/platform-capabilities.md` (STM32MP257 section)). The board reports plane 49 as an
//! Overlay with no size limit observed; nothing recorded says it is a cursor
//! plane. Here plane 49 is therefore modelled as `PlaneKind::Cursor` with a
//! hypothetical 64x64 `max_source` and no scaling, to test how the shared
//! engine treats such a plane. The fake models both pieces (the `Cursor` kind
//! and `max_source`), so both are tested; it models no cursor-specific
//! hardware behaviour (hotspot, ARGB-only formats, fixed size) and no such
//! claim is made. The planner never reads `PlaneKind`: the only things that
//! keep a large or scaled surface off plane 49 are `max_source` (SOURCE_SIZE)
//! and `scaling: None` (SCALING). Nothing here counts toward M1, M2 or M3.

#![forbid(unsafe_code)]

use composition_core::{
    BlendMode, BufferId, BufferInfo, Capabilities, Engine, Error, FormatModifier, Frame, Layer,
    Modifier, OutputCaps, OutputId, PixelFormat, PlanError, PlaneCaps, PlaneId, PlaneKind, Rect,
    RejectReasons, Size, Zpos,
};
use composition_fake::FakeBackend;

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);
const FULL: Rect = Rect::new(0, 0, 1920, 1080);
const WIN: Size = Size::new(384, 540);
const WIN_DST: Rect = Rect::new(960, 270, 384, 540);
const CURSOR_SIZE: Size = Size::new(32, 32);
const CURSOR_LIMIT: Size = Size::new(64, 64);
const P34: u32 = 34;
const P42: u32 = 42;
const P49: u32 = 49;
const AR24: PixelFormat = PixelFormat::ARGB8888;
const XR24: PixelFormat = PixelFormat::XRGB8888;

const RGB_FORMATS: [&[u8; 4]; 17] = [
    b"AR24", b"XR24", b"AB24", b"XB24", b"RA24", b"RX24", b"BA24", b"BX24", b"RG16", b"BG16",
    b"RG24", b"BG24", b"AR15", b"XR15", b"AR12", b"XR12", b"C8  ",
];

fn plane(id: u32, kind: PlaneKind, max_source: Option<Size>) -> PlaneCaps {
    let mut caps = PlaneCaps {
        id: PlaneId(id),
        kind,
        outputs: 1,
        scaling: None,
        max_source,
        plane_alpha: true,
        blend_modes: BlendMode::Premultiplied.mask(),
        transforms: 0,
        zpos: Zpos::Range { min: 0, max: 2 },
        ..PlaneCaps::default()
    };
    for code in RGB_FORMATS {
        caps.formats
            .push(FormatModifier::linear(PixelFormat::fourcc(code)))
            .unwrap();
    }
    caps
}

fn caps(p49_kind: PlaneKind, p49_limit: Option<Size>) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for p in [
        plane(P34, PlaneKind::Primary, None),
        plane(P42, PlaneKind::Overlay, None),
        plane(P49, p49_kind, p49_limit),
    ] {
        caps.planes.push(p).unwrap();
    }
    caps
}

type Eng = Engine<FakeBackend>;

fn engine() -> Eng {
    Engine::new(FakeBackend::new(caps(
        PlaneKind::Cursor,
        Some(CURSOR_LIMIT),
    )))
}

fn register(e: &mut Eng, id: u32, size: Size, format: PixelFormat) -> BufferId {
    let id = BufferId(id);
    e.register_buffer(
        id,
        BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        },
    )
    .unwrap();
    e.finish_write(id).unwrap();
    id
}

fn layer(buffer: BufferId, src: Size, dst: Rect, z: i32) -> Layer {
    let mut l = Layer::new(buffer, Rect::new(0, 0, src.width, src.height), dst, z);
    l.blend = BlendMode::Premultiplied;
    l
}

fn cursor_dst(x: i32, y: i32) -> Rect {
    Rect::new(x, y, CURSOR_SIZE.width, CURSOR_SIZE.height)
}

fn frame(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

/// (layer, plane, zpos) per assignment.
fn placement(e: &mut Eng, layers: &[Layer]) -> Vec<(usize, u32, i32)> {
    e.validate(&frame(layers))
        .unwrap()
        .assignments()
        .iter()
        .map(|a| (a.layer, a.plane.0, a.zpos))
        .collect()
}

fn refusal(e: &mut Eng, layers: &[Layer]) -> (usize, RejectReasons) {
    match e.validate(&frame(layers)).unwrap_err() {
        Error::Plan(PlanError::NoPlane { layer, reasons }) => (layer, reasons),
        other => panic!("expected NoPlane, got {other:?}"),
    }
}

/// Background, window and a 32x32 pointer on top, in z order.
fn three(e: &mut Eng, top: Size, top_dst: Rect) -> [Layer; 3] {
    let bg = register(e, 1, SCREEN, XR24);
    let win = register(e, 2, WIN, AR24);
    let top_buf = register(e, 3, top, AR24);
    [
        layer(bg, SCREEN, FULL, 0),
        layer(win, WIN, WIN_DST, 1),
        layer(top_buf, top, top_dst, 2),
    ]
}

/// A small top surface lands on plane 49 at zpos 2.
#[test]
fn small_top_surface_goes_to_the_cursor_plane() {
    let mut e = engine();
    let layers = three(&mut e, CURSOR_SIZE, cursor_dst(100, 100));
    assert_eq!(
        placement(&mut e, &layers),
        [(0, P34, 0), (1, P42, 1), (2, P49, 2)]
    );
}

/// The size limit is inclusive: 64x64 fits, 65x64 is refused for SOURCE_SIZE.
#[test]
fn size_limit_is_inclusive_and_oversize_is_refused() {
    let mut e = engine();
    let layers = three(&mut e, CURSOR_LIMIT, Rect::new(0, 0, 64, 64));
    assert_eq!(placement(&mut e, &layers)[2], (2, P49, 2));

    let mut e = engine();
    let layers = three(&mut e, Size::new(65, 64), Rect::new(0, 0, 65, 64));
    let (idx, reasons) = refusal(&mut e, &layers);
    assert_eq!(idx, 2);
    assert!(reasons.contains(RejectReasons::SOURCE_SIZE), "{reasons:?}");
}

/// A large top surface is not placed on the cursor plane.
#[test]
fn large_top_surface_is_not_placed_on_the_cursor_plane() {
    let mut e = engine();
    let layers = three(&mut e, Size::new(640, 480), Rect::new(0, 0, 640, 480));
    let (idx, reasons) = refusal(&mut e, &layers);
    assert_eq!(idx, 2);
    assert!(reasons.contains(RejectReasons::SOURCE_SIZE), "{reasons:?}");
}

/// A scaled pointer (32x32 shown at 64x64) is refused: no scaling modelled.
#[test]
fn scaled_top_surface_is_not_placed_on_the_cursor_plane() {
    let mut e = engine();
    let layers = three(&mut e, CURSOR_SIZE, Rect::new(100, 100, 64, 64));
    let (idx, reasons) = refusal(&mut e, &layers);
    assert_eq!(idx, 2);
    assert!(reasons.contains(RejectReasons::SCALING), "{reasons:?}");
}

/// The plane kind alone changes nothing: with two layers the placement equals
/// that of an unrestricted Overlay on plane 49.
#[test]
fn kind_alone_does_not_change_placement() {
    let run = |kind, limit| {
        let mut e = Engine::new(FakeBackend::new(caps(kind, limit)));
        let bg = register(&mut e, 1, SCREEN, XR24);
        let cur = register(&mut e, 2, CURSOR_SIZE, AR24);
        let layers = [
            layer(bg, SCREEN, FULL, 0),
            layer(cur, CURSOR_SIZE, cursor_dst(10, 10), 1),
        ];
        placement(&mut e, &layers)
    };
    let got = run(PlaneKind::Cursor, Some(CURSOR_LIMIT));
    assert_eq!(got[0], (0, P34, 0), "{got:?}");
    assert_eq!(got, run(PlaneKind::Overlay, None));
}

/// With the cursor plane in use, zpos is strictly increasing with layer z and
/// the top layer is on plane 49, whatever the order of the layer slice.
#[test]
fn z_order_holds_with_the_cursor_plane_in_use() {
    for reversed in [false, true] {
        let mut e = engine();
        let mut layers = three(&mut e, CURSOR_SIZE, cursor_dst(100, 100)).to_vec();
        if reversed {
            layers.reverse();
        }
        let got = placement(&mut e, &layers);
        let find = |z: i32| {
            let idx = layers.iter().position(|l| l.z_order == z).unwrap();
            *got.iter().find(|a| a.0 == idx).unwrap()
        };
        assert!(
            find(0).2 < find(1).2 && find(1).2 < find(2).2,
            "reversed={reversed} {got:?}"
        );
        assert_eq!(find(2).1, P49, "reversed={reversed} {got:?}");
    }
}

/// A small surface in the middle of the stack never produces a crossed
/// order: the plan is either ordered by z or refused.
#[test]
fn small_surface_below_a_window_never_crosses_z_order() {
    let mut e = engine();
    let bg = register(&mut e, 1, SCREEN, XR24);
    let win = register(&mut e, 2, WIN, AR24);
    let cur = register(&mut e, 3, CURSOR_SIZE, AR24);
    let layers = [
        layer(bg, SCREEN, FULL, 0),
        layer(cur, CURSOR_SIZE, cursor_dst(100, 100), 1),
        layer(win, WIN, WIN_DST, 2),
    ];
    match e.validate(&frame(&layers)) {
        Ok(plan) => {
            let mut a = plan.assignments().to_vec();
            a.sort_by_key(|x| layers[x.layer].z_order);
            assert!(a.windows(2).all(|w| w[0].zpos < w[1].zpos), "{a:?}");
        }
        Err(Error::Plan(PlanError::NoPlane { .. })) => {}
        Err(other) => panic!("unexpected {other:?}"),
    }
}

/// Presenting the pointer on plane 49 reaches the scanout state.
#[test]
fn cursor_plane_reaches_scanout() {
    let mut e = engine();
    let layers = three(&mut e, CURSOR_SIZE, cursor_dst(5, 5));
    e.present(&frame(&layers)).unwrap();
    e.backend_mut().vsync();
    let got: Vec<(u32, i32)> = e
        .backend()
        .scanout(OUT)
        .unwrap()
        .iter()
        .map(|s| (s.plane.0, s.zpos))
        .collect();
    assert_eq!(got, [(P34, 0), (P42, 1), (P49, 2)]);
}
