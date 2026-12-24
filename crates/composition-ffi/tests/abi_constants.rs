//! Values of the `CE_*` constants the header defines with `#define` or in an
//! anonymous enum, checked against `include/composition_engine.h`.
//!
//! The expected values are written out from the header text (not computed
//! from the Rust constants), and the header is read too, so a value changed
//! on either side fails here. Safe code only.

use composition_ffi as ffi;

const HEADER: &str = include_str!("../include/composition_engine.h");

/// The header's value for `name`: the `#define` body or the enum member's
/// initialiser, as written.
fn header_value(name: &str) -> String {
    for line in HEADER.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("#define ") {
            let mut it = rest.splitn(2, char::is_whitespace);
            if it.next() == Some(name) {
                return it.next().unwrap_or("").trim().to_string();
            }
        }
    }
    let pat = format!("{name} = ");
    let at = HEADER
        .find(&pat)
        .unwrap_or_else(|| panic!("{name} in the header"));
    let rest = &HEADER[at + pat.len()..];
    let end = rest.find([',', ' ', '}']).unwrap();
    rest[..end].to_string()
}

/// Strip parentheses and the `u`/`ULL` suffixes so `(-1)`, `(1u << 3)` and
/// `0ULL` compare with the Rust literals.
fn norm(v: &str) -> String {
    let v = v
        .replace(['(', ')'], "")
        .replace("ULL", "")
        .replace("1u", "1");
    v.split_whitespace().collect::<Vec<_>>().join("")
}

macro_rules! check {
    ($($name:ident = $val:expr, $text:expr;)*) => {
        #[test]
        fn constants_have_the_header_values() {
            $(
                assert_eq!(ffi::$name as i128, $val as i128, stringify!($name));
                let h = header_value(stringify!($name));
                if !h.contains("CE_FOURCC") {
                    assert_eq!(norm(&h), norm($text), "header {}", stringify!($name));
                }
            )*
        }
    };
}

check! {
    CE_MAX_OUTPUTS = 4, "4";
    CE_MAX_PLANES = 16, "16";
    CE_MAX_LAYERS = 16, "16";
    CE_MAX_FORMATS = 32, "32";
    CE_MAX_BUFFERS = 64, "64";
    CE_MAX_RESOURCE_GROUPS = 8, "8";
    CE_FORMAT_RGB565 = 0x36314752, "0x36314752";
    CE_FORMAT_XRGB8888 = 0x34325258, "0x34325258";
    CE_FORMAT_ARGB8888 = 0x34325241, "0x34325241";
    CE_FORMAT_NV12 = 0x3231564e, "0x3231564e";
    CE_MODIFIER_LINEAR = 0, "0";
    CE_ALPHA_OPAQUE = 0xFFFF, "0xFFFF";
    CE_REJECT_OUTPUT = 1 << 0, "1 << 0";
    CE_REJECT_FORMAT = 1 << 1, "1 << 1";
    CE_REJECT_SCALING = 1 << 2, "1 << 2";
    CE_REJECT_SOURCE_SIZE = 1 << 3, "1 << 3";
    CE_REJECT_ALPHA = 1 << 4, "1 << 4";
    CE_REJECT_BLEND = 1 << 5, "1 << 5";
    CE_REJECT_TRANSFORM = 1 << 6, "1 << 6";
    CE_REJECT_FULL_OUTPUT = 1 << 7, "1 << 7";
    CE_REJECT_Z_ORDER = 1 << 8, "1 << 8";
    CE_REJECT_RESOURCE = 1 << 9, "1 << 9";
    CE_REJECT_IN_USE = 1 << 10, "1 << 10";
    CE_REJECT_COMPOSE_WRITABLE = 1 << 11, "1 << 11";
    CE_REJECT_COMPOSE_MASK = 1 << 12, "1 << 12";
    CE_REJECT_COMPOSE_GEOMETRY = 1 << 13, "1 << 13";
    CE_REJECT_COMPOSE_BOUNDS = 1 << 14, "1 << 14";
    CE_REJECT_COMPOSE_FORMAT = 1 << 15, "1 << 15";
    CE_REJECT_COMPOSE_ALIAS = 1 << 16, "1 << 16";
    CE_BUFFER_FLAG_ENGINE_WRITABLE = 1 << 0, "1 << 0";
    CE_COMPOSE_MASK_ALL = 0xFFFF, "0xFFFF";
    CE_MAX_BLEND_SOURCES = 15, "15";
    CE_ERR_ALREADY_BLENDED = -41, "-41";
    CE_ERR_NO_BLENDER = -60, "-60";
    CE_ERR_BLEND_UNKNOWN_BUFFER = -61, "-61";
    CE_ERR_BLEND_UNSUPPORTED = -62, "-62";
    CE_ERR_BLEND_PLATFORM = -63, "-63";
    CE_ERR_BLEND_BAD_SURFACE = -64, "-64";
    CE_ERR_BLEND_BAD_MAP = -65, "-65";
    CE_BLEND_OPAQUE = 0, "0";
    CE_BLEND_PREMULTIPLIED = 1, "1";
    CE_BLEND_COVERAGE = 2, "2";
    CE_TRANSFORM_NORMAL = 0, "0";
    CE_TRANSFORM_ROTATE_90 = 1, "1";
    CE_TRANSFORM_ROTATE_180 = 2, "2";
    CE_TRANSFORM_ROTATE_270 = 3, "3";
    CE_TRANSFORM_FLIP_H = 4, "4";
    CE_TRANSFORM_FLIP_V = 5, "5";
    CE_PLANE_PRIMARY = 0, "0";
    CE_PLANE_OVERLAY = 1, "1";
    CE_PLANE_CURSOR = 2, "2";
    CE_TRAIT_ANY = 1 << 0, "1 << 0";
    CE_TRAIT_SCALED_H = 1 << 1, "1 << 1";
    CE_TRAIT_SCALED_V = 1 << 2, "1 << 2";
    CE_TRAIT_YUV = 1 << 3, "1 << 3";
    CE_BACKEND_LATCHED = 0, "0";
    CE_BACKEND_DEVICE_LOST = 1, "1";
    CE_BACKEND_CAPABILITIES_CHANGED = 2, "2";
    CE_BUFFER_UNKNOWN = -1, "-1";
    CE_BUFFER_WRITABLE = 0, "0";
    CE_BUFFER_READY = 1, "1";
    CE_BUFFER_SUBMITTED = 2, "2";
    CE_BUFFER_SCANNING = 3, "3";
    CE_EVENT_PRESENTED = 0, "0";
    CE_EVENT_DROPPED = 1, "1";
    CE_EVENT_RELEASED = 2, "2";
    CE_EVENT_DEVICE_LOST = 3, "3";
    CE_EVENT_CAPABILITIES_CHANGED = 4, "4";
    CE_EVENT_LATCH_TIMEOUT = 5, "5";
}

/// The engine's own values, which the header copies.
#[test]
fn constants_match_composition_core() {
    use composition_core::limits as l;
    assert_eq!(ffi::CE_MAX_OUTPUTS, l::MAX_OUTPUTS);
    assert_eq!(ffi::CE_MAX_PLANES, l::MAX_PLANES);
    assert_eq!(ffi::CE_MAX_LAYERS, l::MAX_LAYERS);
    assert_eq!(ffi::CE_MAX_FORMATS, l::MAX_FORMATS);
    assert_eq!(ffi::CE_MAX_BUFFERS, l::MAX_BUFFERS);
    assert_eq!(ffi::CE_MAX_RESOURCE_GROUPS, l::MAX_RESOURCE_GROUPS);
    assert_eq!(ffi::CE_ALPHA_OPAQUE, composition_core::ALPHA_OPAQUE);
    assert_eq!(
        ffi::CE_MAX_BLEND_SOURCES,
        composition_core::MAX_BLEND_SOURCES
    );
    assert_eq!(
        ffi::CE_COMPOSE_MASK_ALL,
        composition_core::LayerMask::ALL.bits()
    );
    assert_eq!(
        ffi::CE_BUFFER_FLAG_ENGINE_WRITABLE,
        composition_core::BufferFlags::ENGINE_WRITABLE.bits()
    );
    let r = composition_core::RejectReasons::COMPOSE_WRITABLE;
    assert_eq!(ffi::CE_REJECT_COMPOSE_WRITABLE, r.bits());
    let r = composition_core::RejectReasons::COMPOSE_ALIAS;
    assert_eq!(ffi::CE_REJECT_COMPOSE_ALIAS, r.bits());
    assert_eq!(ffi::CE_FORMAT_NV12, u32::from_le_bytes(*b"NV12"));
    assert_eq!(ffi::CE_FORMAT_RGB565, u32::from_le_bytes(*b"RG16"));
    assert_eq!(ffi::CE_FORMAT_XRGB8888, u32::from_le_bytes(*b"XR24"));
    assert_eq!(ffi::CE_FORMAT_ARGB8888, u32::from_le_bytes(*b"AR24"));
}
