//! SoW §3.2 (P13/P15): a C backend that describes more than the bounded
//! maxima. The C ABI cannot carry an extra entry: `ce_capabilities` holds
//! fixed arrays of `MAX_OUTPUTS`, `MAX_PLANES` and `MAX_FORMATS` entries, so
//! "one past the maximum" can only be a *count* above the array size. Today
//! `capabilities_from` (crates/composition-ffi/src/lib.rs:462-523) walks
//! `array.iter().take(count)` (lines 465, 472, 511, 519): a count above the
//! array size is silently clamped to the array, with no error and no event.
//! The header documents the clamp (src/lib.rs:1384-1386). Plane output masks
//! are copied unmasked (line 481), so bits past `MAX_OUTPUTS` are kept but
//! can name no output.
//!
//! Whether an over-count should stay a silent clamp or become an error is an
//! owner decision; these tests pin today's clamp only, and the ignored test
//! records the gap.
//!
//! Host result only: it says nothing about any board.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::ffi::c_void;
use core::mem::size_of;

use composition_core::limits::{MAX_FORMATS, MAX_LAYERS, MAX_OUTPUTS, MAX_PLANES};
use composition_ffi::*;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rect {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct BufferInfo {
    modifier: u64,
    width: u32,
    height: u32,
    format: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Layer {
    buffer: u32,
    source: Rect,
    destination: Rect,
    z_order: i32,
    alpha: u16,
    blend: u8,
    transform: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Frame {
    layers: *const Layer,
    layer_count: usize,
    output: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Assignment {
    layer: u32,
    plane: u32,
    plane_index: u32,
    zpos: i32,
    source: Rect,
    destination: Rect,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Format {
    modifier: u64,
    format: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct PlaneCaps {
    formats: [Format; 32],
    format_count: u32,
    id: u32,
    outputs: u32,
    max_upscale: u32,
    max_downscale: u32,
    max_source_width: u32,
    max_source_height: u32,
    zpos_min: i32,
    zpos_max: i32,
    kind: u8,
    can_scale: u8,
    plane_alpha: u8,
    blend_modes: u8,
    transforms: u8,
    zpos_mutable: u8,
    full_output_only: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct OutputCaps {
    id: u32,
    width: u32,
    height: u32,
    refresh_mhz: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ResourceGroup {
    planes: u32,
    consumers: u8,
    capacity: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Capabilities {
    planes: [PlaneCaps; 16],
    outputs: [OutputCaps; 4],
    groups: [ResourceGroup; 8],
    plane_count: u32,
    output_count: u32,
    group_count: u32,
    replace_pending: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct BackendEvent {
    submission: u64,
    output: u32,
    kind: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Event {
    submission: u64,
    output: u32,
    buffer: u32,
    kind: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Ops {
    capabilities: Option<unsafe extern "C" fn(*mut c_void, *mut Capabilities)>,
    check: Option<unsafe extern "C" fn(*mut c_void, *const Frame, *const Assignment, usize) -> i32>,
    commit: Option<
        unsafe extern "C" fn(*mut c_void, u64, *const Frame, *const Assignment, usize) -> i32,
    >,
    poll_event: Option<unsafe extern "C" fn(*mut c_void, *mut BackendEvent) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ErrorInfo {
    status: i32,
    layer: u32,
    reasons: u32,
    buffer: u32,
    platform: i32,
}

const fn fourcc(a: u8, b: u8, c: u8, d: u8) -> u32 {
    a as u32 | (b as u32) << 8 | (c as u32) << 16 | (d as u32) << 24
}
const XRGB8888: u32 = fourcc(b'X', b'R', b'2', b'4');

const ARGB8888: u32 = fourcc(b'A', b'R', b'2', b'4');

#[test]
fn mirrors_match_the_library_layout() {
    assert!(ce_abi_check(
        size_of::<Capabilities>(),
        size_of::<Layer>(),
        size_of::<Frame>(),
        size_of::<Event>(),
        size_of::<Ops>(),
        size_of::<Assignment>(),
        CE_ENGINE_SIZE,
    ));
}

/// What the scripted backend reports: the counts it claims, and the mask and
/// last-format entries it fills in.
#[derive(Clone, Copy)]
struct Script {
    output_count: u32,
    plane_count: u32,
    format_count: u32,
    plane_outputs: u32,
}

unsafe extern "C" fn be_capabilities(ctx: *mut c_void, out: *mut Capabilities) {
    // SAFETY: `ctx` is the `Script` the fixture passed; `out` is the engine's
    // description area, valid for writes.
    let (script, out) = unsafe { (*ctx.cast::<Script>(), &mut *out) };
    for (index, output) in out.outputs.iter_mut().enumerate() {
        *output = OutputCaps {
            id: index as u32,
            width: 1920,
            height: 1080,
            refresh_mhz: 60_000,
        };
    }
    out.output_count = script.output_count;
    for (index, plane) in out.planes.iter_mut().enumerate() {
        // SAFETY: every field of `PlaneCaps` is a plain integer.
        *plane = unsafe { core::mem::zeroed() };
        plane.id = 10 + index as u32;
        plane.kind = 1;
        plane.outputs = script.plane_outputs;
        // Every slot but the last holds ARGB; the last holds XRGB, so that
        // XRGB is usable only if the last array entry is kept.
        for format in plane.formats.iter_mut() {
            *format = Format {
                modifier: 0,
                format: ARGB8888,
            };
        }
        plane.formats[MAX_FORMATS - 1].format = XRGB8888;
        plane.format_count = script.format_count;
        plane.zpos_mutable = 1;
        plane.zpos_min = 0;
        plane.zpos_max = MAX_PLANES as i32 - 1;
        plane.blend_modes = 0b111;
        plane.transforms = 1;
    }
    out.plane_count = script.plane_count;
}

unsafe extern "C" fn be_ok_check(
    _ctx: *mut c_void,
    _frame: *const Frame,
    _assignments: *const Assignment,
    _count: usize,
) -> i32 {
    CE_OK
}

unsafe extern "C" fn be_commit(
    _ctx: *mut c_void,
    _submission: u64,
    _frame: *const Frame,
    _assignments: *const Assignment,
    _count: usize,
) -> i32 {
    CE_OK
}

unsafe extern "C" fn be_poll(_ctx: *mut c_void, _out: *mut BackendEvent) -> bool {
    false
}

const OPS: Ops = Ops {
    capabilities: Some(be_capabilities),
    check: Some(be_ok_check),
    commit: Some(be_commit),
    poll_event: Some(be_poll),
};

#[repr(C, align(8))]
struct Storage([u8; CE_ENGINE_SIZE]);

struct Fixture {
    _storage: Box<Storage>,
    _script: Box<Script>,
    engine: *mut ce_engine,
}

const AT_MAXIMA: Script = Script {
    output_count: MAX_OUTPUTS as u32,
    plane_count: MAX_PLANES as u32,
    format_count: MAX_FORMATS as u32,
    plane_outputs: (1 << MAX_OUTPUTS) - 1,
};

impl Fixture {
    fn new(script: Script) -> Self {
        let mut storage = Box::new(Storage([0; CE_ENGINE_SIZE]));
        let mut script = Box::new(script);
        // SAFETY: the storage is aligned and `CE_ENGINE_SIZE` bytes; the ops
        // table is valid and copied; the script outlives the engine (the
        // fixture owns both) and is only read.
        let engine = unsafe {
            ce_engine_init(
                storage.0.as_mut_ptr().cast(),
                CE_ENGINE_SIZE,
                (&OPS as *const Ops).cast(),
                (&raw mut *script).cast(),
            )
        };
        assert!(!engine.is_null());
        Fixture {
            _storage: storage,
            _script: script,
            engine,
        }
    }

    fn ready(&mut self, id: u32, format: u32) {
        let info = BufferInfo {
            modifier: 0,
            width: 64,
            height: 64,
            format,
        };
        // SAFETY: the engine is live and `info` is a valid local.
        assert_eq!(
            unsafe { ce_register_buffer(self.engine, id, (&raw const info).cast()) },
            CE_OK
        );
        // SAFETY: the engine is live.
        assert_eq!(unsafe { ce_finish_write(self.engine, id) }, CE_OK);
    }

    fn drain(&mut self) {
        for _ in 0..256 {
            let mut event = Event::default();
            // SAFETY: the engine is live; `event` is a valid local.
            if unsafe { ce_poll_event(self.engine, (&raw mut event).cast()) } != 1 {
                return;
            }
        }
        panic!("poll never ran dry");
    }

    fn present(&mut self, layers: &[Layer], output: u32) -> i32 {
        let frame = Frame {
            layers: layers.as_ptr(),
            layer_count: layers.len(),
            output,
        };
        let mut info = ErrorInfo::default();
        let mut submission = 0u64;
        // SAFETY: the engine is live; `frame` is a valid local whose layer
        // pointer is valid for the count; the out pointers are valid locals.
        let status = unsafe {
            ce_present(
                self.engine,
                (&raw const frame).cast(),
                &mut submission,
                (&raw mut info).cast(),
            )
        };
        self.drain();
        status
    }
}

fn layer(buffer: u32, z_order: i32) -> Layer {
    let rect = Rect {
        x: 0,
        y: 0,
        width: 64,
        height: 64,
    };
    Layer {
        buffer,
        source: rect,
        destination: rect,
        z_order,
        alpha: 0xFFFF,
        blend: 0,
        transform: 0,
    }
}

/// Counts that no array can hold: one past, far past, and the largest.
const OVER: [u32; 3] = [1, 1000, u32::MAX];

#[test]
fn baseline_at_the_maxima_uses_every_entry() {
    let mut f = Fixture::new(AT_MAXIMA);
    f.ready(1, XRGB8888);
    for output in 0..MAX_OUTPUTS as u32 {
        assert_eq!(f.present(&[layer(1, 0)], output), CE_OK);
    }
    // Each output now holds a pending frame, so use a fresh engine.
    let mut f = Fixture::new(AT_MAXIMA);
    f.ready(1, XRGB8888);
    let layers: Vec<Layer> = (0..MAX_PLANES).map(|i| layer(1, i as i32)).collect();
    assert_eq!(f.present(&layers, 0), CE_OK);
}

/// An output count past `MAX_OUTPUTS` is clamped: every array entry is
/// usable, the id `MAX_OUTPUTS` (never described) is unknown, and nothing
/// reports the over-count.
#[test]
fn output_count_past_the_maximum_is_clamped_silently() {
    for extra in OVER {
        let count = (MAX_OUTPUTS as u32).saturating_add(extra);
        let mut f = Fixture::new(Script {
            output_count: count,
            ..AT_MAXIMA
        });
        f.ready(1, XRGB8888);
        for output in 0..MAX_OUTPUTS as u32 {
            assert_eq!(f.present(&[layer(1, 0)], output), CE_OK, "count {count}");
        }
        for output in [MAX_OUTPUTS as u32, count.min(1 << 20), u32::MAX] {
            assert_eq!(
                f.present(&[layer(1, 0)], output),
                CE_ERR_UNKNOWN_OUTPUT,
                "count {count}, output {output}"
            );
        }
    }
}

/// A plane count past `MAX_PLANES` is clamped: all `MAX_PLANES` planes are
/// kept and usable (a layer on each), no engine error.
#[test]
fn plane_count_past_the_maximum_is_clamped_silently() {
    for extra in OVER {
        let count = (MAX_PLANES as u32).saturating_add(extra);
        let mut f = Fixture::new(Script {
            plane_count: count,
            ..AT_MAXIMA
        });
        f.ready(1, XRGB8888);
        let layers: Vec<Layer> = (0..MAX_PLANES).map(|i| layer(1, i as i32)).collect();
        assert_eq!(f.present(&layers, 0), CE_OK, "count {count}");
    }
}

/// A format count past `MAX_FORMATS` is clamped to the array: the last array
/// entry (XRGB) is kept and a buffer of that format is accepted; the over
/// count is not reported.
#[test]
fn format_count_past_the_maximum_is_clamped_silently() {
    for extra in OVER {
        let count = (MAX_FORMATS as u32).saturating_add(extra);
        let mut f = Fixture::new(Script {
            format_count: count,
            ..AT_MAXIMA
        });
        f.ready(1, XRGB8888);
        f.ready(2, ARGB8888);
        assert_eq!(f.present(&[layer(1, 0)], 0), CE_OK, "count {count}");
        // Output 0 holds a pending frame; the other format goes to output 1.
        assert_eq!(f.present(&[layer(2, 0)], 1), CE_OK, "count {count}");
    }
}

/// With a format count one below the maximum the last entry is *not* kept,
/// so the test above does see the last entry: XRGB is refused.
#[test]
fn last_format_entry_is_dropped_below_the_maximum() {
    let mut f = Fixture::new(Script {
        format_count: MAX_FORMATS as u32 - 1,
        ..AT_MAXIMA
    });
    f.ready(1, XRGB8888);
    assert_ne!(f.present(&[layer(1, 0)], 0), CE_OK);
}

/// Mask bits past `MAX_OUTPUTS` are carried but name no output: all-ones
/// behaves like the in-range mask, and a plane whose only bit is past the
/// range can serve no declared output.
#[test]
fn plane_mask_bits_past_max_outputs_name_no_output() {
    let mut f = Fixture::new(Script {
        plane_outputs: u32::MAX,
        ..AT_MAXIMA
    });
    f.ready(1, XRGB8888);
    for output in 0..MAX_OUTPUTS as u32 {
        assert_eq!(f.present(&[layer(1, 0)], output), CE_OK);
    }
    assert_eq!(
        f.present(&[layer(1, 0)], MAX_OUTPUTS as u32),
        CE_ERR_UNKNOWN_OUTPUT
    );

    let mut f = Fixture::new(Script {
        plane_outputs: 1 << MAX_OUTPUTS,
        ..AT_MAXIMA
    });
    f.ready(1, XRGB8888);
    for output in 0..MAX_OUTPUTS as u32 {
        assert_ne!(f.present(&[layer(1, 0)], output), CE_OK, "output {output}");
    }
}

#[test]
fn layer_limit_is_unchanged_by_the_over_counts() {
    // Guards the test file's own assumption: planes and layers share a size.
    assert_eq!(MAX_PLANES, MAX_LAYERS);
}

#[test]
#[ignore = "needs owner decision: error or truncate"]
fn over_count_from_a_c_backend_is_reported() {
    // Not decided: the engine must either refuse a backend whose counts
    // exceed the maxima or keep clamping. If the owner picks "error", the
    // engine's init or first capabilities read must return a non-OK status;
    // today it returns a live engine (see the tests above). This asserts the
    // "error" reading only so that the gap shows up when the ignore is lifted
    // for evaluation.
    let mut storage = Box::new(Storage([0; CE_ENGINE_SIZE]));
    let mut script = Box::new(Script {
        output_count: MAX_OUTPUTS as u32 + 1,
        ..AT_MAXIMA
    });
    // SAFETY: as in `Fixture::new`.
    let engine = unsafe {
        ce_engine_init(
            storage.0.as_mut_ptr().cast(),
            CE_ENGINE_SIZE,
            (&OPS as *const Ops).cast(),
            (&raw mut *script).cast(),
        )
    };
    assert!(engine.is_null(), "an over-count was accepted silently");
}
