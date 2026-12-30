//! Pins the expected table of `tests/board/rt1170_blend_check`: parses its
//! `src/vectors.h`, regenerates every case's inputs with the app's PRNG,
//! blends them with `composition_blend::blend` (which `ce_blend` calls; that
//! the two agree is `blend_ffi.rs`) and compares the pixel count and the
//! CRC-32 of the whole destination. Host only; nothing here is a board result.

use composition_blend::{
    blend, CoverageMap, DstFormat, Params, Rect, SrcMode, Surface, SurfaceMut,
};

const HEADER: &str = include_str!("../../../tests/board/rt1170_blend_check/src/vectors.h");

/// One row of `blend_check_cases`.
struct Case {
    name: String,
    format: DstFormat,
    mode: SrcMode,
    alpha: u16,
    use_map: bool,
    subset: bool,
    dst: (u32, u32, u32),
    src: (u32, u32, u32),
    rect: Rect,
    pos: (u32, u32),
    count: u32,
    crc: u32,
}

/// The header without its `/* */` comments.
fn without_comments(mut text: &str) -> String {
    let mut out = String::new();
    while let Some(start) = text.find("/*") {
        out.push_str(&text[..start]);
        let end = text[start..].find("*/").expect("unterminated comment");
        text = &text[start + end + 2..];
    }
    out.push_str(text);
    out
}

fn number(token: &str) -> u32 {
    let token = token.strip_suffix('u').unwrap_or(token);
    match token.strip_prefix("0x") {
        Some(hex) => u32::from_str_radix(hex, 16),
        None => token.parse(),
    }
    .unwrap_or_else(|_| panic!("not a number: {token:?}"))
}

fn flag(token: &str) -> bool {
    match token {
        "0" => false,
        "1" => true,
        _ => panic!("not 0 or 1: {token:?}"),
    }
}

fn define(header: &str, name: &str) -> u32 {
    let prefix = format!("#define {name} ");
    let line = header
        .lines()
        .find_map(|l| l.strip_prefix(&prefix))
        .unwrap_or_else(|| panic!("no {name}"));
    number(line.trim())
}

fn parse_row(row: &str) -> Case {
    let f: Vec<&str> = row.split(',').map(str::trim).collect();
    assert_eq!(f.len(), 20, "fields of row {row:?}");
    let n = |i: usize| number(f[i]);
    Case {
        name: f[0].trim_matches('"').to_string(),
        format: match f[1] {
            "CE_FORMAT_XRGB8888" => DstFormat::Xrgb8888,
            "CE_FORMAT_ARGB8888" => DstFormat::Argb8888,
            other => panic!("format {other}"),
        },
        mode: match f[2] {
            "CE_BLEND_OPAQUE" => SrcMode::Opaque,
            "CE_BLEND_PREMULTIPLIED" => SrcMode::Premultiplied,
            "CE_BLEND_COVERAGE" => SrcMode::Coverage,
            other => panic!("blend {other}"),
        },
        alpha: u16::try_from(n(3)).expect("alpha"),
        use_map: flag(f[4]),
        subset: flag(f[5]),
        dst: (n(6), n(7), n(8)),
        src: (n(9), n(10), n(11)),
        rect: Rect {
            x: n(12),
            y: n(13),
            w: n(14),
            h: n(15),
        },
        pos: (n(16), n(17)),
        count: n(18),
        crc: n(19),
    }
}

/// The rows of the table. Anything between the array's braces that is not a
/// row is an error, so that no row is skipped silently.
fn cases() -> Vec<Case> {
    let text = without_comments(HEADER);
    let start = "blend_check_cases[] = {";
    let body = &text[text.find(start).expect("no table") + start.len()..];
    let mut body = body[..body.find("};").expect("table not closed")].trim();
    let mut rows = Vec::new();
    while !body.is_empty() {
        let row = body.strip_prefix('{').expect("row does not start with {");
        let end = row.find('}').expect("row not closed");
        rows.push(parse_row(&row[..end]));
        body = row[end + 1..].trim_start_matches(',').trim();
    }
    rows
}

/// xorshift32, as `next` of the app.
fn next(state: &mut u32) -> u32 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *state = x;
    x
}

/// As `fill_source` of the app.
fn source(height: u32, stride: u32, state: &mut u32) -> Vec<u32> {
    let mut pixels = Vec::new();
    for _ in 0..height {
        let mut run = 0;
        for x in 0..stride {
            if x % 16 == 0 {
                run = next(state) % 4;
            }
            let v = next(state);
            pixels.push(match run {
                0 => v & 0x00ff_ffff,
                1 => v | 0xff00_0000,
                _ => v,
            });
        }
    }
    pixels
}

/// CRC-32 (IEEE 802.3, as Zephyr's `crc32_ieee`) of the words' little-endian
/// bytes.
fn crc32(bytes: impl IntoIterator<Item = u8>) -> u32 {
    !bytes.into_iter().fold(!0u32, |mut crc, byte| {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & 0u32.wrapping_sub(crc & 1));
        }
        crc
    })
}

/// `(count, crc)` of one case, as the app computes them.
fn run(case: &Case, seed: u32) -> (u32, u32) {
    let (dw, dh, ds) = case.dst;
    let (sw, sh, ss) = case.src;
    let mut state = seed;
    let src_pixels = source(sh, ss, &mut state);
    let mut dst: Vec<u32> = (0..dh * ds).map(|_| next(&mut state)).collect();
    let src = Surface {
        pixels: &src_pixels,
        width: sw,
        height: sh,
        stride: ss,
    };
    let mut words = vec![0u32; CoverageMap::words_needed(sw, sh).unwrap()];
    // ce_blend neither builds nor reads the map of an opaque blend.
    let map = (case.use_map && case.mode != SrcMode::Opaque).then(|| {
        let mut map = CoverageMap::new(&mut words, sw, sh).unwrap();
        map.rebuild_all(&src).unwrap();
        map
    });
    let count = blend(
        &mut SurfaceMut {
            pixels: &mut dst,
            width: dw,
            height: dh,
            stride: ds,
        },
        case.pos,
        &src,
        case.rect,
        &Params {
            dst_format: case.format,
            mode: case.mode,
            plane_alpha: case.alpha,
        },
        map.as_ref(),
    )
    .unwrap_or_else(|e| panic!("{}: {e:?}", case.name));
    (count, crc32(dst.iter().flat_map(|w| w.to_le_bytes())))
}

#[test]
fn the_table_matches_composition_blend() {
    let seed = define(HEADER, "BLEND_CHECK_SEED");
    let wrong: Vec<String> = cases()
        .iter()
        .filter_map(|c| {
            let (count, crc) = run(c, seed);
            ((count, crc) != (c.count, c.crc)).then(|| {
                format!(
                    "{}: vectors.h has {}, 0x{:08X}; computed {count}, 0x{crc:08X}",
                    c.name, c.count, c.crc
                )
            })
        })
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_crc_is_crc32_ieee() {
    assert_eq!(crc32(*b"123456789"), 0xcbf4_3926);
}

#[test]
fn the_table_covers_what_the_app_is_for() {
    let cases = cases();
    assert!(cases.len() >= 24);
    let side = define(HEADER, "BLEND_CHECK_MAX_SIDE");
    let max_stride = define(HEADER, "BLEND_CHECK_MAX_STRIDE");
    for (i, c) in cases.iter().enumerate() {
        assert!(cases[..i].iter().all(|o| o.name != c.name), "{}", c.name);
        for (w, h, stride) in [c.dst, c.src] {
            assert!(w <= side && h <= side, "{}", c.name);
            assert!(w <= stride && stride <= max_stride, "{}", c.name);
        }
    }
    for mode in [SrcMode::Opaque, SrcMode::Premultiplied, SrcMode::Coverage] {
        for format in [DstFormat::Xrgb8888, DstFormat::Argb8888] {
            for alpha in [0xffff, 0x8000, 0] {
                assert!(cases
                    .iter()
                    .any(|c| c.mode == mode && c.format == format && c.alpha == alpha));
            }
        }
        for use_map in [false, true] {
            assert!(cases.iter().any(|c| c.mode == mode && c.use_map == use_map));
        }
        assert!(cases.iter().any(|c| c.subset && c.mode == mode));
    }
    let any = |f: fn(&Case) -> bool| assert!(cases.iter().any(f));
    any(|c| c.dst.2 > c.dst.0);
    any(|c| c.src.2 > c.src.0);
    // Right and bottom edges of each surface. ce_blend's coordinates are
    // unsigned, so nothing can be clipped at a left or top edge.
    any(|c| c.pos.0 < c.dst.0 && c.pos.0 + c.rect.w > c.dst.0);
    any(|c| c.pos.1 < c.dst.1 && c.pos.1 + c.rect.h > c.dst.1);
    any(|c| c.rect.x < c.src.0 && c.rect.x + c.rect.w > c.src.0);
    any(|c| c.rect.y < c.src.1 && c.rect.y + c.rect.h > c.src.1);
}
