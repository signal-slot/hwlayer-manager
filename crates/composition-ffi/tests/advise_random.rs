//! `ce_advise` over seeded pseudo-random input: layer counts from zero to
//! beyond the limit, random geometry, formats and capability data (valid and
//! invalid), and a check callback that answers at random. Whatever goes in,
//! the call must neither panic nor abort, must return a documented status,
//! and on success must return advice that is in range. The seeds are fixed,
//! so a failure reproduces; the failing seed and case are in the message.

// Reason: this file calls the `extern "C"` API, whose functions are `unsafe`,
// and builds the C-layout structures a C caller would pass.
#![allow(unsafe_code)]

use core::ffi::c_void;
use core::ptr::null_mut;

use composition_ffi::*;

const MAX_LAYERS: usize = 16;
const MAX_PLANES: usize = 16;
const MAX_OUTPUTS: usize = 4;
const MAX_GROUPS: usize = 8;
const MAX_FORMATS: usize = 32;

// ---- C-layout mirrors of the header's structures (see tests/advise.rs) ----

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rect {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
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
#[derive(Clone, Copy, Default)]
struct Format {
    modifier: u64,
    format: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct PlaneCaps {
    formats: [Format; MAX_FORMATS],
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
    planes: [PlaneCaps; MAX_PLANES],
    outputs: [OutputCaps; MAX_OUTPUTS],
    groups: [ResourceGroup; MAX_GROUPS],
    plane_count: u32,
    output_count: u32,
    group_count: u32,
    replace_pending: u8,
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

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ComposeTarget {
    modifier: u64,
    format: u32,
    blend: u8,
    enabled: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct AdviseOptions {
    max_steps: u32,
    max_backend_checks: u32,
    max_candidates: u32,
    compose: ComposeTarget,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct LayerAdvice {
    assignment: Assignment,
    reasons: u32,
    placement: u8,
    blocker: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Advice {
    layers: [LayerAdvice; MAX_LAYERS],
    compose: Assignment,
    layer_count: u32,
    compose_low: u32,
    compose_high: u32,
    has_compose: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct BufferEntry {
    buffer: u32,
    info: BufferInfo,
}

type Check = unsafe extern "C" fn(*mut c_void, *const Frame, *const Assignment, usize) -> i32;
type LibCheck =
    unsafe extern "C" fn(*mut c_void, *const ce_frame, *const ce_assignment, usize) -> i32;

/// Every status `ce_advise` may return.
const DOCUMENTED: &[i32] = &[
    CE_OK,
    CE_ERR_INVALID_ARGUMENT,
    CE_ERR_UNKNOWN_OUTPUT,
    CE_ERR_TOO_MANY_LAYERS,
    CE_ERR_UNKNOWN_BUFFER,
    CE_ERR_INVALID_SOURCE,
    CE_ERR_INVALID_DESTINATION,
    CE_ERR_NO_COMPOSE_PLANE,
    CE_ERR_BACKEND_REJECTED,
    CE_ERR_SEARCH_LIMIT,
    CE_ERR_BACKEND_BUSY,
    CE_ERR_DEVICE_LOST,
    CE_ERR_BACKEND_PLATFORM,
    CE_ERR_BACKEND_UNKNOWN_BUFFER,
];

// ---- the pseudo-random generator -------------------------------------------

/// xorshift64*: tiny, deterministic, good enough to vary inputs.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        // A zero state would stay zero.
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: u32) -> u32 {
        ((self.next() >> 32) % u64::from(n.max(1))) as u32
    }
    fn chance(&mut self, percent: u32) -> bool {
        self.below(100) < percent
    }
    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len() as u32) as usize]
    }
    /// Mostly small values, sometimes the extremes.
    fn u32_wide(&mut self, small: u32) -> u32 {
        match self.below(10) {
            0 => self.pick(&[0, 1, u32::MAX, u32::MAX - 1, 1 << 31, 65_536]),
            1 => self.next() as u32,
            _ => self.below(small),
        }
    }
    fn i32_wide(&mut self, small: u32) -> i32 {
        match self.below(10) {
            0 => self.pick(&[0, -1, i32::MIN, i32::MAX, i32::MIN + 1, i32::MAX - 1]),
            1 => self.next() as i32,
            _ => self.below(small * 2) as i32 - small as i32,
        }
    }
}

const FORMATS: [u32; 5] = [
    u32::from_le_bytes(*b"XR24"),
    u32::from_le_bytes(*b"AR24"),
    u32::from_le_bytes(*b"NV12"),
    u32::from_le_bytes(*b"RG16"),
    0,
];

fn format(rng: &mut Rng) -> u32 {
    if rng.chance(10) {
        rng.next() as u32
    } else {
        rng.pick(&FORMATS)
    }
}

// ---- random scenes ---------------------------------------------------------

fn random_plane(rng: &mut Rng, ids: &[u32]) -> PlaneCaps {
    // SAFETY: every field of `PlaneCaps` is a plain integer.
    let mut plane: PlaneCaps = unsafe { core::mem::zeroed() };
    plane.id = rng.pick(ids);
    // Kinds 0..=2 are defined; 3 and above are invalid.
    plane.kind = if rng.chance(90) {
        rng.below(3) as u8
    } else {
        rng.next() as u8
    };
    plane.outputs = if rng.chance(70) { 1 } else { rng.next() as u32 };
    // A count above the array size is invalid too.
    plane.format_count = if rng.chance(90) {
        rng.below(5)
    } else {
        rng.u32_wide(64)
    };
    for slot in &mut plane.formats {
        *slot = Format {
            modifier: if rng.chance(80) { 0 } else { rng.next() },
            format: format(rng),
        };
    }
    plane.max_upscale = rng.u32_wide(16);
    plane.max_downscale = rng.u32_wide(16);
    plane.max_source_width = rng.u32_wide(4096);
    plane.max_source_height = rng.u32_wide(4096);
    plane.zpos_min = rng.i32_wide(8);
    plane.zpos_max = rng.i32_wide(8);
    plane.can_scale = rng.below(3) as u8;
    plane.plane_alpha = rng.below(3) as u8;
    plane.blend_modes = rng.next() as u8;
    plane.transforms = rng.next() as u8;
    plane.zpos_mutable = rng.below(3) as u8;
    plane.full_output_only = rng.below(3) as u8;
    plane
}

fn random_caps(rng: &mut Rng) -> Box<Capabilities> {
    // SAFETY: every field of `Capabilities` is a plain integer.
    let mut caps: Box<Capabilities> = Box::new(unsafe { core::mem::zeroed() });
    // Counts beyond the arrays are invalid values the call must survive.
    caps.output_count = if rng.chance(90) {
        1 + rng.below(2)
    } else {
        rng.u32_wide(8)
    };
    for output in &mut caps.outputs {
        *output = OutputCaps {
            id: rng.below(4),
            width: rng.u32_wide(4096),
            height: rng.u32_wide(4096),
            refresh_mhz: rng.u32_wide(240_000),
        };
    }
    caps.plane_count = if rng.chance(90) {
        rng.below(MAX_PLANES as u32 + 1)
    } else {
        rng.u32_wide(64)
    };
    let ids: Vec<u32> = (0..1 + rng.below(20)).map(|_| rng.u32_wide(100)).collect();
    for plane in &mut caps.planes {
        *plane = random_plane(rng, &ids);
    }
    caps.group_count = if rng.chance(90) {
        rng.below(MAX_GROUPS as u32 + 1)
    } else {
        rng.u32_wide(32)
    };
    for group in &mut caps.groups {
        *group = ResourceGroup {
            planes: rng.next() as u32,
            consumers: rng.next() as u8,
            capacity: rng.below(6) as u8,
        };
    }
    caps.replace_pending = rng.below(3) as u8;
    caps
}

fn random_rect(rng: &mut Rng, size: u32) -> Rect {
    Rect {
        x: rng.i32_wide(size),
        y: rng.i32_wide(size),
        width: rng.u32_wide(size),
        height: rng.u32_wide(size),
    }
}

fn random_layer(rng: &mut Rng, buffers: &[BufferEntry]) -> Layer {
    // Mostly a registered buffer; sometimes an unknown one.
    let buffer = if !buffers.is_empty() && rng.chance(92) {
        rng.pick(buffers).buffer
    } else {
        rng.u32_wide(12)
    };
    let known = buffers.iter().find(|e| e.buffer == buffer).map(|e| e.info);
    let (bw, bh) = known.map_or((64, 64), |i| {
        (i.width.clamp(1, 8192), i.height.clamp(1, 8192))
    });
    let source = if rng.chance(70) {
        Rect {
            x: 0,
            y: 0,
            width: 1 + rng.below(bw),
            height: 1 + rng.below(bh),
        }
    } else {
        random_rect(rng, 8192)
    };
    let destination = if rng.chance(70) {
        Rect {
            x: rng.i32_wide(700),
            y: rng.i32_wide(500),
            width: 1 + rng.below(800),
            height: 1 + rng.below(600),
        }
    } else {
        random_rect(rng, 8192)
    };
    Layer {
        buffer,
        source,
        destination,
        z_order: rng.i32_wide(8),
        alpha: rng.next() as u16,
        // 0..=2 and 0..=5 are defined; the rest are invalid.
        blend: if rng.chance(92) {
            rng.below(3) as u8
        } else {
            rng.next() as u8
        },
        transform: if rng.chance(92) {
            rng.below(6) as u8
        } else {
            rng.next() as u8
        },
    }
}

fn random_buffers(rng: &mut Rng) -> Vec<BufferEntry> {
    (0..rng.below(8))
        .map(|_| BufferEntry {
            buffer: rng.below(10),
            info: BufferInfo {
                modifier: if rng.chance(80) { 0 } else { rng.next() },
                width: rng.u32_wide(1024),
                height: rng.u32_wide(1024),
                format: format(rng),
            },
        })
        .collect()
}

fn random_options(rng: &mut Rng) -> AdviseOptions {
    AdviseOptions {
        // Zero means the default; small values hit the limits.
        max_steps: rng.pick(&[0, 0, 1, 2, 10, 1000, u32::MAX]),
        max_backend_checks: rng.pick(&[0, 0, 1, 2, 5, 100, u32::MAX]),
        max_candidates: rng.pick(&[0, 0, 1, 2, 8, u32::MAX]),
        compose: ComposeTarget {
            modifier: if rng.chance(80) { 0 } else { rng.next() },
            format: format(rng),
            // 0..=2 are defined; larger is invalid.
            blend: if rng.chance(90) {
                rng.below(3) as u8
            } else {
                rng.next() as u8
            },
            enabled: if rng.chance(70) {
                1
            } else {
                rng.below(3) as u8
            },
        },
    }
}

/// The check callback's state: a seeded generator for its answers.
struct Checker {
    rng: Rng,
    calls: usize,
    /// Plane indices in assignments must be below this.
    plane_limit: usize,
}

unsafe extern "C" fn random_check(
    ctx: *mut c_void,
    _frame: *const Frame,
    assignments: *const Assignment,
    count: usize,
) -> i32 {
    // SAFETY: `ctx` is the `Checker` the test passed; the library hands over
    // `count` valid assignments.
    let (checker, assignments) = unsafe {
        (
            &mut *ctx.cast::<Checker>(),
            core::slice::from_raw_parts(assignments, count),
        )
    };
    checker.calls += 1;
    assert!(count <= MAX_LAYERS, "check got {count} assignments");
    for a in assignments {
        assert!(
            (a.plane_index as usize) < checker.plane_limit,
            "check got plane index {}",
            a.plane_index
        );
    }
    match checker.rng.below(10) {
        0..=4 => CE_OK,
        5..=7 => CE_ERR_BACKEND_REJECTED,
        8 => CE_ERR_BACKEND_BUSY,
        _ => checker.rng.pick(&[
            CE_ERR_DEVICE_LOST,
            CE_ERR_BACKEND_UNKNOWN_BUFFER,
            -777,
            CE_ERR_BACKEND_PLATFORM,
            CE_ERR_INVALID_ARGUMENT,
        ]),
    }
}

// ---- the property ----------------------------------------------------------

/// Turns a random scene into a well-formed one: valid counts and kinds, one
/// 640x480 output, planes with formats, known buffers.
fn make_sane(
    rng: &mut Rng,
    caps: &mut Capabilities,
    buffers: &mut Vec<BufferEntry>,
    options: &mut AdviseOptions,
) {
    caps.output_count = 1;
    caps.outputs[0] = OutputCaps {
        id: 0,
        width: 640,
        height: 480,
        refresh_mhz: 60_000,
    };
    caps.plane_count = 1 + rng.below(5);
    caps.group_count = 0;
    for (index, plane) in caps.planes.iter_mut().enumerate() {
        plane.id = 30 + index as u32;
        plane.kind = if index == 0 { 0 } else { 1 };
        plane.outputs = 1;
        plane.format_count = 1 + rng.below(3);
        plane.blend_modes |= 1;
        plane.zpos_min = index as i32;
        plane.zpos_max = plane.zpos_min;
        plane.zpos_mutable = 0;
        plane.max_source_width = 0;
        plane.max_source_height = 0;
    }
    *buffers = (0..4)
        .map(|buffer| BufferEntry {
            buffer,
            info: BufferInfo {
                modifier: 0,
                width: 32 + rng.below(480),
                height: 32 + rng.below(480),
                format: FORMATS[rng.below(3) as usize],
            },
        })
        .collect();
    options.compose.blend = rng.below(3) as u8;
    options.compose.enabled = 1;
    options.compose.format = FORMATS[rng.below(2) as usize];
    options.compose.modifier = 0;
}

/// Keeps a random layer's geometry inside its buffer and the output.
fn make_layer_sane(rng: &mut Rng, mut layer: Layer, buffers: &[BufferEntry]) -> Layer {
    let info = buffers[rng.below(buffers.len() as u32) as usize];
    layer.buffer = info.buffer;
    layer.source = Rect {
        x: 0,
        y: 0,
        width: 1 + rng.below(info.info.width),
        height: 1 + rng.below(info.info.height),
    };
    layer.destination = Rect {
        x: rng.below(600) as i32,
        y: rng.below(440) as i32,
        width: 1 + rng.below(40),
        height: 1 + rng.below(40),
    };
    layer.blend = rng.below(3) as u8;
    layer.transform = rng.below(6) as u8;
    layer
}

/// Returns whether the call succeeded.
fn run_case(seed: u64, case: u32) -> bool {
    let mut rng = Rng::new(seed ^ (u64::from(case) << 32));
    // Odd cases keep the scene well-formed so that the success checks run.
    let sane = case % 2 == 1;
    let mut caps = random_caps(&mut rng);
    let mut buffers = random_buffers(&mut rng);
    let mut options = random_options(&mut rng);
    if sane {
        make_sane(&mut rng, &mut caps, &mut buffers, &mut options);
    }
    // Zero up to beyond the limit of sixteen.
    let count = match rng.below(10) {
        0 => 0,
        1 => MAX_LAYERS + 1 + rng.below(8) as usize,
        2 => MAX_LAYERS,
        _ => rng.below(MAX_LAYERS as u32 + 1) as usize,
    };
    let count = if sane { count.min(MAX_LAYERS) } else { count };
    let layers: Vec<Layer> = (0..count)
        .map(|_| {
            let layer = random_layer(&mut rng, &buffers);
            if sane {
                make_layer_sane(&mut rng, layer, &buffers)
            } else {
                layer
            }
        })
        .collect();
    let frame = Frame {
        layers: layers.as_ptr(),
        layer_count: count,
        output: if sane {
            0
        } else if rng.chance(85) {
            rng.below(2)
        } else {
            rng.u32_wide(8)
        },
    };
    let plane_limit = (caps.plane_count as usize).min(MAX_PLANES);
    let mut checker = Checker {
        rng: Rng::new(rng.next()),
        calls: 0,
        plane_limit,
    };
    let check: Option<LibCheck> = if rng.chance(50) {
        // SAFETY: the mirrors of the frame and assignment have the layout of
        // the library's types, so the two function types are ABI-identical.
        Some(unsafe { core::mem::transmute::<Check, LibCheck>(random_check) })
    } else {
        None
    };

    // SAFETY: every field of `Advice` is a plain integer.
    let mut advice: Box<Advice> = Box::new(unsafe { core::mem::zeroed() });
    let mut info = ErrorInfo::default();
    let at = format!("seed {seed:#x} case {case}");
    // SAFETY: the mirrors have the header's layout; the tables are live and
    // sized as passed, `frame.layers` has `layer_count` entries, and the
    // callback (if any) has the declared type with a `Checker` as context.
    let status = unsafe {
        ce_advise(
            (&raw const *caps).cast(),
            buffers.as_ptr().cast(),
            buffers.len(),
            (&raw const frame).cast(),
            (&raw const options).cast(),
            check,
            (&raw mut checker).cast(),
            (&raw mut *advice).cast(),
            (&raw mut info).cast(),
        )
    };
    assert!(DOCUMENTED.contains(&status), "{at}: status {status}");
    assert_eq!(info.status, status, "{at}: info.status");
    if check.is_none() {
        assert_eq!(checker.calls, 0, "{at}: callback called though unset");
    }
    if count > MAX_LAYERS {
        assert_eq!(status, CE_ERR_TOO_MANY_LAYERS, "{at}");
    }
    if status != CE_OK {
        return false;
    }

    // ---- success: the advice is in range ----
    assert_eq!(advice.layer_count as usize, count, "{at}: layer_count");
    assert!(advice.has_compose <= 1, "{at}: has_compose");
    for (index, entry) in advice.layers[..count].iter().enumerate() {
        assert!(entry.placement <= CE_PLACE_HIDDEN, "{at}: placement");
        assert!(entry.blocker <= CE_BLOCKER_BUDGET, "{at}: blocker");
        if entry.placement == CE_PLACE_PLANE {
            let a = &entry.assignment;
            assert_eq!(a.layer as usize, index, "{at}: assignment layer");
            assert!(
                (a.plane_index as usize) < plane_limit,
                "{at}: plane index {} of {plane_limit}",
                a.plane_index
            );
            assert_eq!(
                a.plane, caps.planes[a.plane_index as usize].id,
                "{at}: plane id does not match its index"
            );
            assert_eq!(entry.blocker, CE_BLOCKER_NONE, "{at}");
        }
    }
    if advice.has_compose == 1 {
        let c = &advice.compose;
        assert_eq!(c.layer, CE_COMPOSE_LAYER, "{at}");
        assert!(
            (c.plane_index as usize) < plane_limit,
            "{at}: compose plane"
        );
        assert_eq!(c.plane, caps.planes[c.plane_index as usize].id, "{at}");
        assert!(advice.compose_low <= advice.compose_high, "{at}");
        assert!((advice.compose_high as usize) < count, "{at}");
    } else {
        assert!(
            options.compose.enabled == 0
                || advice.layers[..count]
                    .iter()
                    .all(|l| l.placement != CE_PLACE_COMPOSE),
            "{at}: composed layers without a composition plane"
        );
    }
    true
}

fn sweep(seed: u64) {
    let ok = (0..1500).filter(|case| run_case(seed, *case)).count();
    // The sweep must reach the success checks, not only the error paths.
    assert!(
        ok >= 150,
        "seed {seed:#x}: only {ok} of 1500 cases succeeded"
    );
    eprintln!("seed {seed:#x}: {ok} of 1500 cases succeeded");
}

#[test]
fn random_input_seed_1() {
    sweep(0x0000_0000_0000_0001);
}

#[test]
fn random_input_seed_2() {
    sweep(0xDEAD_BEEF_CAFE_F00D);
}

#[test]
fn random_input_seed_3() {
    sweep(0x0123_4567_89AB_CDEF);
}

#[test]
fn random_input_without_buffers_never_aborts() {
    // Every layer names an unregistered buffer, and there is no callback.
    let mut rng = Rng::new(42);
    for _ in 0..500 {
        let caps = random_caps(&mut rng);
        let options = random_options(&mut rng);
        let layers: Vec<Layer> = (0..rng.below(20))
            .map(|_| random_layer(&mut rng, &[]))
            .collect();
        let frame = Frame {
            layers: layers.as_ptr(),
            layer_count: layers.len(),
            output: rng.below(3),
        };
        // SAFETY: every field of `Advice` is a plain integer.
        let mut advice: Box<Advice> = Box::new(unsafe { core::mem::zeroed() });
        // SAFETY: valid tables as the function requires; no buffers (null with
        // a zero count), no callback.
        let status = unsafe {
            ce_advise(
                (&raw const *caps).cast(),
                core::ptr::null(),
                0,
                (&raw const frame).cast(),
                (&raw const options).cast(),
                None,
                null_mut(),
                (&raw mut *advice).cast(),
                null_mut(),
            )
        };
        assert!(DOCUMENTED.contains(&status), "status {status}");
    }
}
