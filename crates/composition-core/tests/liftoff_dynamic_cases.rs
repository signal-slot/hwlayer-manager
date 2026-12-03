//! libliftoff `test_dynamic.c` cases, ported as two-frame scenes and run
//! through `composition_core::advise_with_memory` and `report_outcome`.
//!
//! **This is a scene port, not a run of libliftoff.** libliftoff is not
//! built, linked or called here, and nothing in this file measures it. Each
//! test restates what the libliftoff test sets up, as read from source in
//! `test/test_dynamic.c` at libliftoff commit
//! `c4226a79b7a52f59bb51789b1eda112658609125` (the pin of
//! `docs/libliftoff-tests-source.md` section 4), and asserts what the
//! stateful advisor returns for the equivalent `Capabilities` and frames.
//! Host only; no timing, size or speed claim is made.
//!
//! What the libliftoff tests assert, and why most of it cannot be ported
//! one to one (inferred): every case applies twice and asserts, from the
//! number of mock `TEST_ONLY` commits, whether the second apply **re-used**
//! the previous allocation (exactly one commit) or **searched again** (more
//! than one). That commit count is libliftoff-internal. The stateful advisor
//! here has no such contract; its memory (`AdviseMemory`) gives hysteresis
//! and refusals, not "re-use if nothing relevant changed". So these ports
//! assert the part that does carry over: **where the layer sits after each
//! of the two frames**, and for `same` also that the memory keeps the plane
//! stable across further frames. They do not assert re-use vs. new search.
//!
//! Translation (inferred):
//!
//! * libliftoff's setup is one primary plane compatible only with `layer`
//!   (1920x1080), one cursor plane compatible with nothing, and two more
//!   256x256 layers compatible with no plane. libliftoff leaves the two
//!   incompatible layers unplaced and does not compose them. `advise` must
//!   compose layers no plane can take, and its composition target needs a
//!   plane, so the scene has one extra overlay `O` that takes only the
//!   composition target. This is a difference of the scene, not of the
//!   outcome asserted: `layer` must be on the primary.
//! * Layer identity across frames is `StatefulOptions::layer_keys`: `layer`
//!   is key 1, `other_layer` key 2, the third layer key 3, an added layer
//!   key 4. A new framebuffer with the same info is a new `BufferId`.
//! * `FB_ID` 0 (no framebuffer) has no core form; the layer is left out of
//!   the frame instead.
//!
//! Not expressed (reason; section 4 of the source document):
//!
//! * `change-composition-layer`: core has no notion of a layer designated
//!   as the composition layer; the composition target is `AdviseOptions`,
//!   not a layer.
//! * `change-in-fence-fd`: `IN_FENCE_FD` is not a field of `Layer`; a fence
//!   is not part of a scene in core.
//! * `change-fb-damage-clips`: `FB_DAMAGE_CLIPS` is not a field of `Layer`.
//! * `test_priority.c` (`priority`, 600 rounds): libliftoff gives a layer
//!   updated every frame priority for a plane over a static one. `Layer`
//!   carries no per-frame update marker and `advise_with_memory` ranks by
//!   z-order, not by update frequency, so there is nothing to port.
//! * The assertion that the second apply is one commit vs. several: see
//!   above; libliftoff-internal.

use composition_core::{
    advise_stateful::report_outcome, advise_with_memory, AdviseMemory, AdviseOptions, BlendMode,
    BufferId, BufferInfo, BufferLookup, Capabilities, ComposeTarget, FormatModifier, Frame, Layer,
    Modifier, Outcome, OutputCaps, OutputId, PixelFormat, Placement, PlaneCaps, PlaneId, PlaneKind,
    Rect, Size, StatefulAdvice, StatefulOptions, Transform, Verdict, Zpos, ALPHA_OPAQUE,
};

const OUT: OutputId = OutputId(0);
const SCREEN: Size = Size::new(1920, 1080);

/// The primary plane, compatible only with `layer`.
const P: PlaneId = PlaneId(1);
/// The cursor plane, compatible with nothing.
const C: PlaneId = PlaneId(2);
/// The overlay that takes only the composition target (see the header).
const O: PlaneId = PlaneId(3);

/// `layer`'s pixel format (`DRM_FORMAT_ARGB8888` in libliftoff's test).
fn fmt_layer() -> PixelFormat {
    PixelFormat::fourcc(b"AR24")
}

/// The format of the two layers no plane can take.
fn fmt_other() -> PixelFormat {
    PixelFormat::fourcc(b"OTHR")
}

/// The composition target's format.
fn fmt_target() -> PixelFormat {
    PixelFormat::fourcc(b"CMPS")
}

/// `I915_FORMAT_MOD_Y_TILED` and `I915_FORMAT_MOD_X_TILED` stand-ins; core
/// treats a modifier as an opaque value.
const Y_TILED: Modifier = Modifier(0x100_0000_0000_0002);
const X_TILED: Modifier = Modifier(0x100_0000_0000_0001);

/// Plane set of `test_dynamic.c`, plus `O`. `plane_alpha` is the primary's
/// `alpha` property; `modifiers` are the modifiers it accepts for `layer`.
fn caps(plane_alpha: bool, modifiers: &[Modifier]) -> Capabilities {
    let mut primary = PlaneCaps {
        id: P,
        kind: PlaneKind::Primary,
        outputs: 1,
        plane_alpha,
        blend_modes: BlendMode::Opaque.mask(),
        transforms: Transform::Normal.mask(),
        zpos: Zpos::Fixed(0),
        ..PlaneCaps::default()
    };
    for m in modifiers {
        primary
            .formats
            .push(FormatModifier {
                format: fmt_layer(),
                modifier: *m,
            })
            .unwrap();
    }
    let cursor = PlaneCaps {
        id: C,
        kind: PlaneKind::Cursor,
        outputs: 1,
        blend_modes: BlendMode::Opaque.mask(),
        transforms: Transform::Normal.mask(),
        zpos: Zpos::Fixed(2),
        ..PlaneCaps::default()
    };
    let mut overlay = PlaneCaps {
        id: O,
        kind: PlaneKind::Overlay,
        outputs: 1,
        blend_modes: BlendMode::Opaque.mask(),
        transforms: Transform::Normal.mask(),
        zpos: Zpos::Fixed(1),
        ..PlaneCaps::default()
    };
    overlay
        .formats
        .push(FormatModifier::linear(fmt_target()))
        .unwrap();
    let mut c = Capabilities::default();
    c.outputs
        .push(OutputCaps {
            id: OUT,
            size: SCREEN,
            refresh_mhz: 60_000,
        })
        .unwrap();
    for p in [primary, cursor, overlay] {
        c.planes.push(p).unwrap();
    }
    c
}

/// One frame of a case: the layers with their keys, and the buffer table.
struct Scene {
    caps: Capabilities,
    buffers: Vec<(u32, BufferInfo)>,
    layers: Vec<Layer>,
    keys: Vec<u64>,
}

impl BufferLookup for Scene {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        self.buffers
            .iter()
            .find(|(id, _)| *id == buffer.0)
            .map(|(_, info)| *info)
    }
}

impl Scene {
    fn new(caps: Capabilities) -> Self {
        Self {
            caps,
            buffers: Vec::new(),
            layers: Vec::new(),
            keys: Vec::new(),
        }
    }

    /// Registers buffer `id`.
    fn buffer(&mut self, id: u32, size: (u32, u32), format: PixelFormat, modifier: Modifier) {
        self.buffers.retain(|(b, _)| *b != id);
        self.buffers.push((
            id,
            BufferInfo {
                size: Size::new(size.0, size.1),
                format,
                modifier,
            },
        ));
    }

    /// Adds a layer with identity `key`, showing buffer `buffer` at
    /// `(x, y)`, stacking order `z`; the source is the whole buffer.
    fn layer(&mut self, key: u64, buffer: u32, z: i32, at: (i32, i32)) -> &mut Layer {
        let size = self
            .buffer_info(BufferId(buffer))
            .expect("buffer registered")
            .size;
        self.keys.push(key);
        self.layers.push(Layer::new(
            BufferId(buffer),
            Rect::new(0, 0, size.width, size.height),
            Rect::new(at.0, at.1, size.width, size.height),
            z,
        ));
        self.layers.last_mut().unwrap()
    }

    /// The layer with identity `key`.
    fn by_key(&mut self, key: u64) -> &mut Layer {
        let i = self.keys.iter().position(|k| *k == key).unwrap();
        &mut self.layers[i]
    }

    /// Removes the layer with identity `key`.
    fn remove(&mut self, key: u64) {
        let i = self.keys.iter().position(|k| *k == key).unwrap();
        self.keys.remove(i);
        self.layers.remove(i);
    }
}

/// libliftoff's setup: `layer` (key 1, 1920x1080), `other_layer` (key 2)
/// and a third layer (key 3), both 256x256, compatible with no plane.
fn setup(plane_alpha: bool, modifiers: &[Modifier]) -> Scene {
    let mut s = Scene::new(caps(plane_alpha, modifiers));
    s.buffer(1, (1920, 1080), fmt_layer(), Modifier::LINEAR);
    s.buffer(2, (256, 256), fmt_other(), Modifier::LINEAR);
    s.buffer(3, (256, 256), fmt_other(), Modifier::LINEAR);
    s.layer(1, 1, 0, (0, 0));
    s.layer(2, 2, 1, (0, 0));
    s.layer(3, 3, 2, (0, 0));
    s
}

/// The state that persists between the frames of a case.
struct Session {
    memory: AdviseMemory,
    hold_frames: u16,
    ttl: u16,
}

impl Session {
    fn new() -> Self {
        Self {
            memory: AdviseMemory::new(),
            hold_frames: 2,
            ttl: 2,
        }
    }

    /// One frame: `advise_with_memory` on `scene`, every plan accepted.
    fn frame(&mut self, scene: &Scene) -> StatefulAdvice {
        let options = StatefulOptions {
            advise: AdviseOptions {
                compose: Some(ComposeTarget {
                    format: fmt_target(),
                    modifier: Modifier::LINEAR,
                    blend: BlendMode::Opaque,
                }),
                ..AdviseOptions::default()
            },
            layer_keys: &scene.keys,
            hold_frames: self.hold_frames,
            refusal_ttl_frames: self.ttl,
        };
        let frame = Frame {
            output: OUT,
            layers: &scene.layers,
        };
        advise_with_memory(
            &mut self.memory,
            &frame,
            &scene.caps,
            scene,
            &options,
            0,
            |_, _| Verdict::Accept,
        )
        .expect("advise_with_memory accepts the scene")
    }
}

/// The plane of the layer with identity `key` in `scene`, or `None`.
fn on(advice: &StatefulAdvice, scene: &Scene, key: u64) -> Option<PlaneId> {
    let i = scene.keys.iter().position(|k| *k == key).unwrap();
    match advice.advice().layers()[i].placement {
        Placement::Plane(a) => Some(a.plane),
        _ => None,
    }
}

/// `layer` (key 1) is on the primary.
fn assert_on_primary(advice: &StatefulAdvice, scene: &Scene) {
    assert_eq!(on(advice, scene, 1), Some(P), "layer on the primary plane");
    // The cursor plane is compatible with nothing in every case.
    for key in &scene.keys {
        assert_ne!(on(advice, scene, *key), Some(C));
    }
}

/// libliftoff `test_dynamic.c` `same` (commit c4226a7): nothing changes
/// between two applies; `layer` stays on the primary.
///
/// Also pins what the memory adds: five further frames, each reported as
/// committed, keep `layer` on the primary and keep the advice identical.
/// libliftoff's "one commit" re-use assertion is not ported.
#[test]
fn same() {
    let s = setup(true, &[Modifier::LINEAR]);
    let mut session = Session::new();
    let first = session.frame(&s);
    assert_on_primary(&first, &s);
    // The two unplaceable layers are composed onto the overlay, not placed.
    assert_eq!(on(&first, &s, 2), None);
    assert_eq!(on(&first, &s, 3), None);
    report_outcome(&mut session.memory, OUT, Outcome::Committed, session.ttl).unwrap();
    let second = session.frame(&s);
    assert_on_primary(&second, &s);
    assert_eq!(first.advice().layers(), second.advice().layers());
    for _ in 0..5 {
        report_outcome(&mut session.memory, OUT, Outcome::Committed, session.ttl).unwrap();
        let again = session.frame(&s);
        assert_on_primary(&again, &s);
        assert_eq!(first.advice().layers(), again.advice().layers());
        assert!(!again.held());
    }
}

/// libliftoff `test_dynamic.c` `change-fb` (commit c4226a7): a new `FB_ID`
/// whose info (size, format, modifier) equals the old one's. `layer` stays
/// on the primary. Here: a new `BufferId` with the same `BufferInfo`.
#[test]
fn change_fb() {
    let mut s = setup(true, &[Modifier::LINEAR]);
    let mut session = Session::new();
    assert_on_primary(&session.frame(&s), &s);
    s.buffer(11, (1920, 1080), fmt_layer(), Modifier::LINEAR);
    s.by_key(1).buffer = BufferId(11);
    assert_on_primary(&session.frame(&s), &s);
}

/// libliftoff `test_dynamic.c` `change-fb-modifier` (commit c4226a7): the
/// same `FB_ID` is re-created with another modifier (Y-tiled to X-tiled);
/// libliftoff must search again, and `layer` is on the primary after both
/// applies.
///
/// libliftoff's mock accepts any modifier (it has no `IN_FORMATS` here).
/// Core checks modifiers, so the primary here lists both; with both listed
/// `layer` stays on the primary. The case where the new modifier is not
/// listed is pinned too: `layer` leaves the primary (a difference of the
/// scene, asserted as `advise_with_memory` returns it).
#[test]
fn change_fb_modifier() {
    let mut s = setup(true, &[Y_TILED, X_TILED]);
    s.buffer(1, (1920, 1080), fmt_layer(), Y_TILED);
    let mut session = Session::new();
    assert_on_primary(&session.frame(&s), &s);
    s.buffer(1, (1920, 1080), fmt_layer(), X_TILED);
    assert_on_primary(&session.frame(&s), &s);

    // Only Y-tiled is accepted: the second frame must leave the plane.
    let mut s = setup(true, &[Y_TILED]);
    s.buffer(1, (1920, 1080), fmt_layer(), Y_TILED);
    let mut session = Session::new();
    assert_on_primary(&session.frame(&s), &s);
    s.buffer(1, (1920, 1080), fmt_layer(), X_TILED);
    let second = session.frame(&s);
    assert_eq!(on(&second, &s, 1), None);
}

/// libliftoff `test_dynamic.c` `unset-fb` (commit c4226a7): `FB_ID` of
/// `layer` set to 0 after the first apply; the plane ends up with no layer.
/// Here the layer is left out of the second frame.
#[test]
fn unset_fb() {
    let mut s = setup(true, &[Modifier::LINEAR]);
    let mut session = Session::new();
    assert_on_primary(&session.frame(&s), &s);
    s.remove(1);
    let second = session.frame(&s);
    for key in &s.keys {
        assert_ne!(on(&second, &s, *key), Some(P));
    }
}

/// libliftoff `test_dynamic.c` `set-fb` (commit c4226a7): `layer` starts
/// with `FB_ID` 0 (nothing on the plane) and gets a framebuffer in the
/// second apply (then on the plane). Here the layer is absent in frame one
/// and present in frame two.
#[test]
fn set_fb() {
    let mut s = setup(true, &[Modifier::LINEAR]);
    let full = (s.layers[0], s.keys[0]);
    s.remove(1);
    let mut session = Session::new();
    let first = session.frame(&s);
    for key in &s.keys {
        assert_ne!(on(&first, &s, *key), Some(P));
    }
    s.layers.insert(0, full.0);
    s.keys.insert(0, full.1);
    assert_on_primary(&session.frame(&s), &s);
}

/// libliftoff `test_dynamic.c` `add-layer` (commit c4226a7): a 256x256
/// layer compatible with no plane is added after the first apply; `layer`
/// stays on the primary. Here the added layer is key 4.
#[test]
fn add_layer() {
    let mut s = setup(true, &[Modifier::LINEAR]);
    let mut session = Session::new();
    assert_on_primary(&session.frame(&s), &s);
    s.buffer(4, (256, 256), fmt_other(), Modifier::LINEAR);
    s.layer(4, 4, 3, (0, 0));
    let second = session.frame(&s);
    assert_on_primary(&second, &s);
    assert_eq!(on(&second, &s, 4), None);
}

/// libliftoff `test_dynamic.c` `remove-layer` (commit c4226a7):
/// `other_layer` is destroyed after the first apply; `layer` stays on the
/// primary.
#[test]
fn remove_layer() {
    let mut s = setup(true, &[Modifier::LINEAR]);
    let mut session = Session::new();
    assert_on_primary(&session.frame(&s), &s);
    s.remove(2);
    assert_on_primary(&session.frame(&s), &s);
}

/// Runs `first` then `second` alpha for `layer` on a primary with an
/// `alpha` property, returning whether `layer` is on the primary each time.
fn alpha_pair(first: u16, second: u16) -> (bool, bool) {
    let mut s = setup(true, &[Modifier::LINEAR]);
    let mut session = Session::new();
    s.by_key(1).alpha = first;
    let a = session.frame(&s);
    let one = on(&a, &s, 1) == Some(P);
    s.by_key(1).alpha = second;
    let b = session.frame(&s);
    (one, on(&b, &s, 1) == Some(P))
}

/// libliftoff `test_dynamic.c` `change-alpha` (commit c4226a7): alpha 42 to
/// 43 on a plane with an `alpha` property; `layer` is on the plane both
/// times (libliftoff re-uses; not asserted here).
#[test]
fn change_alpha() {
    assert_eq!(alpha_pair(42, 43), (true, true));
}

/// libliftoff `test_dynamic.c` `set-alpha-from-opaque` (commit c4226a7):
/// alpha 0xFFFF to 42; on the plane both times.
#[test]
fn set_alpha_from_opaque() {
    assert_eq!(alpha_pair(ALPHA_OPAQUE, 42), (true, true));
}

/// libliftoff `test_dynamic.c` `unset-alpha-to-opaque` (commit c4226a7):
/// alpha 42 to 0xFFFF; on the plane both times.
#[test]
fn unset_alpha_to_opaque() {
    assert_eq!(alpha_pair(42, ALPHA_OPAQUE), (true, true));
}

/// libliftoff `test_dynamic.c` `set-alpha-from-transparent` (commit
/// c4226a7): alpha 0 (fully transparent, unplaced) to 42 (placed).
///
/// Documented difference: libliftoff treats a layer with alpha 0 as
/// invisible and leaves it off the plane. Core does not (read here from what
/// `advise_with_memory` returns): a layer with alpha 0 is an ordinary layer,
/// so it is on the plane both times. Asserted as returned; not a defect
/// claim, the callers of core drop invisible layers themselves.
#[test]
fn set_alpha_from_transparent() {
    assert_eq!(alpha_pair(0, 42), (true, true));
}

/// libliftoff `test_dynamic.c` `unset-alpha-to-transparent` (commit
/// c4226a7): alpha 42 (placed) to 0 (unplaced).
///
/// Documented difference: see `set_alpha_from_transparent`; in core the
/// layer stays on the plane.
#[test]
fn unset_alpha_to_transparent() {
    assert_eq!(alpha_pair(42, 0), (true, true));
}

/// libliftoff `test_dynamic.c` `change-position-same-intersection` (commit
/// c4226a7): `other_layer` moves 1 px in x; `layer` stays on the primary.
#[test]
fn change_position_same_intersection() {
    let mut s = setup(true, &[Modifier::LINEAR]);
    let mut session = Session::new();
    assert_on_primary(&session.frame(&s), &s);
    s.by_key(2).destination.x = 1;
    assert_on_primary(&session.frame(&s), &s);
}

/// libliftoff `test_dynamic.c` `change-position-different-intersection`
/// (commit c4226a7): `other_layer` moves to (2000, 2000), off the 1920x1080
/// output, so its intersections change; `layer` stays on the primary. In
/// core the moved layer is outside the output and is not shown.
#[test]
fn change_position_different_intersection() {
    let mut s = setup(true, &[Modifier::LINEAR]);
    let mut session = Session::new();
    assert_on_primary(&session.frame(&s), &s);
    let d = &mut s.by_key(2).destination;
    d.x = 2000;
    d.y = 2000;
    let second = session.frame(&s);
    assert_on_primary(&second, &s);
    assert_eq!(on(&second, &s, 2), None);
}

/// Not a libliftoff case: a failed commit between two frames of `same`.
/// libliftoff has no such call (a failed test commit is internal to the
/// search); this pins that reporting `CommitFailed` for the advice that has
/// `layer` on the primary does not move it elsewhere in the next frame, as
/// the primary is the only plane `layer` can take.
#[test]
fn same_after_commit_failed() {
    let s = setup(true, &[Modifier::LINEAR]);
    let mut session = Session::new();
    assert_on_primary(&session.frame(&s), &s);
    report_outcome(&mut session.memory, OUT, Outcome::CommitFailed, session.ttl).unwrap();
    let second = session.frame(&s);
    // The refused plan is skipped; if no other plan exists `layer` cannot
    // be on a plane. Either way it is never on the cursor plane.
    for key in &s.keys {
        assert_ne!(on(&second, &s, *key), Some(C));
    }
}
