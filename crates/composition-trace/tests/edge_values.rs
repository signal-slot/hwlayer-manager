//! Numeric edge values of the line format (`docs/trace-format.md` 3.2, 3.3,
//! D3): the largest and smallest value of every numeric field formats and
//! parses back exactly, a value one past the range is refused, and the one
//! spelling rule of D3 (decimal, no `+`, no leading zero, `-` only on signed
//! fields and never on 0) is enforced field by field.
//!
//! Where the doc does not decide a case the test says so and pins today's
//! behaviour.

use composition_trace::{parse_line, write_event, write_header, ErrorKind, Record};

/// Type of a numeric field, for its range.
#[derive(Clone, Copy)]
enum Ty {
    U32,
    U64,
    Usize,
    I32,
}

impl Ty {
    fn min(self) -> String {
        match self {
            Ty::I32 => i32::MIN.to_string(),
            _ => "0".into(),
        }
    }
    fn max(self) -> String {
        match self {
            Ty::U32 => u32::MAX.to_string(),
            Ty::U64 => u64::MAX.to_string(),
            Ty::Usize => usize::MAX.to_string(),
            Ty::I32 => i32::MAX.to_string(),
        }
    }
    fn past_max(self) -> String {
        match self {
            Ty::U32 => (u64::from(u32::MAX) + 1).to_string(),
            Ty::U64 => (u128::from(u64::MAX) + 1).to_string(),
            Ty::Usize => (usize::MAX as u128 + 1).to_string(),
            Ty::I32 => (i64::from(i32::MAX) + 1).to_string(),
        }
    }
    fn signed(self) -> bool {
        matches!(self, Ty::I32)
    }
}

/// A field in a line: `template` has one `{}` where the value goes.
struct Field {
    key: &'static str,
    ty: Ty,
    template: &'static str,
}

impl Field {
    fn in_assign(&self) -> bool {
        self.template.contains("assign=") && !self.template.contains("assign=-")
    }
}

const fn f(key: &'static str, ty: Ty, template: &'static str) -> Field {
    Field { key, ty, template }
}

/// Every numeric field of the format, each in a line that is otherwise
/// valid and written in the formatter's field order.
fn fields() -> Vec<Field> {
    use Ty::*;
    vec![
        f("seq", U64, "CETRACE v=1 ev=device_lost seq={} t=0 at=0"),
        f("t", U64, "CETRACE v=1 ev=device_lost seq=0 t={} at=0"),
        f("at", U64, "CETRACE v=1 ev=device_lost seq=0 t=0 at={}"),
        f("out", U32, "CETRACE v=1 ev=latched seq=0 t=0 at=0 out={} sub=0"),
        f("sub", U64, "CETRACE v=1 ev=latched seq=0 t=0 at=0 out=0 sub={}"),
        f("tev", U64, "CETRACE v=1 ev=latched seq=0 t=0 at=0 out=0 sub=0 tev={}"),
        f("buf", U32, "CETRACE v=1 ev=released seq=0 t=0 at=0 buf={} sub=-"),
        f("sub", U64, "CETRACE v=1 ev=released seq=0 t=0 at=0 buf=0 sub={}"),
        f("dur", U64, "CETRACE v=1 ev=commit seq=0 t=0 at=0 out=0 result=ok sub=0 dur={}"),
        f("sub", U64, "CETRACE v=1 ev=commit seq=0 t=0 at=0 out=0 result=ok sub={}"),
        f("out", U32, "CETRACE v=1 ev=commit seq=0 t=0 at=0 out={} result=ok sub=0"),
        f("out", U32, "CETRACE v=1 ev=dropped seq=0 t=0 at=0 out={} sub=0 reason=replaced"),
        f("sub", U64, "CETRACE v=1 ev=dropped seq=0 t=0 at=0 out=0 sub={} reason=replaced"),
        f("out", U32, "CETRACE v=1 ev=latch_timeout seq=0 t=0 at=0 out={} sub=0"),
        f("sub", U64, "CETRACE v=1 ev=latch_timeout seq=0 t=0 at=0 out=0 sub={}"),
        f("layers", Usize, "CETRACE v=1 ev=validate seq=0 t=0 at=0 out=0 layers={} result=stale_plan"),
        f("n", Usize, "CETRACE v=1 ev=check seq=0 t=0 at=0 out=0 n={} assign=- result=ok"),
        f("errno", I32, "CETRACE v=1 ev=check seq=0 t=0 at=0 out=0 n=0 assign=- result=platform errno={}"),
        f("count", Usize, "CETRACE v=1 ev=validate seq=0 t=0 at=0 out=0 layers=0 result=plan.too_many_layers count={}"),
        f("layer", Usize, "CETRACE v=1 ev=validate seq=0 t=0 at=0 out=0 layers=0 result=plan.invalid_source layer={}"),
        f("candidates", U32, "CETRACE v=1 ev=validate seq=0 t=0 at=0 out=0 layers=0 result=plan.backend_rejected candidates={}"),
        f("err_out", U32, "CETRACE v=1 ev=validate seq=0 t=0 at=0 out=0 layers=0 result=plan.unknown_output err_out={}"),
        f("buf", U32, "CETRACE v=1 ev=commit seq=0 t=0 at=0 out=0 result=backend.unknown_buffer buf={}"),
        f("err_out", U32, "CETRACE v=1 ev=commit seq=0 t=0 at=0 out=0 result=present.busy err_out={}"),
        f("err_sub", U64, "CETRACE v=1 ev=commit seq=0 t=0 at=0 out=0 result=present.unexpected_latch err_out=0 err_sub={}"),
        f("freq_hz", U64, "CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz={} t0=0 at_unit=same build=\"b\" board=\"b\""),
        f("t0", U64, "CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz=1 t0={} at_unit=same build=\"b\" board=\"b\""),
        f("seq", U64, "CETRACE v=1 ev=hdr seq={} src=linux clock=monotonic_ns freq_hz=1 t0=0 at_unit=same build=\"b\" board=\"b\""),
        // The `assign=` items: layer:plane:index:zpos:x,y,w,h:x,y,w,h.
        f("layer", Usize, "CETRACE v=1 ev=check seq=0 t=0 at=0 out=0 n=1 assign={}:1:0:0:0,0,1,1:0,0,1,1 result=ok"),
        f("plane", U32, "CETRACE v=1 ev=check seq=0 t=0 at=0 out=0 n=1 assign=0:{}:0:0:0,0,1,1:0,0,1,1 result=ok"),
        f("plane_index", Usize, "CETRACE v=1 ev=check seq=0 t=0 at=0 out=0 n=1 assign=0:1:{}:0:0,0,1,1:0,0,1,1 result=ok"),
        f("zpos", I32, "CETRACE v=1 ev=check seq=0 t=0 at=0 out=0 n=1 assign=0:1:0:{}:0,0,1,1:0,0,1,1 result=ok"),
        f("source.x", I32, "CETRACE v=1 ev=check seq=0 t=0 at=0 out=0 n=1 assign=0:1:0:0:{},0,1,1:0,0,1,1 result=ok"),
        f("source.y", I32, "CETRACE v=1 ev=check seq=0 t=0 at=0 out=0 n=1 assign=0:1:0:0:0,{},1,1:0,0,1,1 result=ok"),
        f("source.w", U32, "CETRACE v=1 ev=check seq=0 t=0 at=0 out=0 n=1 assign=0:1:0:0:0,0,{},1:0,0,1,1 result=ok"),
        f("source.h", U32, "CETRACE v=1 ev=check seq=0 t=0 at=0 out=0 n=1 assign=0:1:0:0:0,0,1,{}:0,0,1,1 result=ok"),
        f("destination.x", I32, "CETRACE v=1 ev=check seq=0 t=0 at=0 out=0 n=1 assign=0:1:0:0:0,0,1,1:{},0,1,1 result=ok"),
        f("destination.y", I32, "CETRACE v=1 ev=check seq=0 t=0 at=0 out=0 n=1 assign=0:1:0:0:0,0,1,1:0,{},1,1 result=ok"),
        f("destination.w", U32, "CETRACE v=1 ev=check seq=0 t=0 at=0 out=0 n=1 assign=0:1:0:0:0,0,1,1:0,0,{},1 result=ok"),
        f("destination.h", U32, "CETRACE v=1 ev=check seq=0 t=0 at=0 out=0 n=1 assign=0:1:0:0:0,0,1,1:0,0,1,{} result=ok"),
    ]
}

fn line(f: &Field, value: &str) -> String {
    f.template.replace("{}", value)
}

/// Parses `text`, formats the record back and demands the same text.
fn assert_round_trip(text: &str) {
    let record = parse_line(text)
        .unwrap_or_else(|e| panic!("{text:?}: {e}"))
        .unwrap_or_else(|| panic!("{text:?}: foreign line"));
    let mut out = String::new();
    match record {
        Record::Header { seq, header } => write_header(&mut out, seq, &header).unwrap(),
        Record::Event { stamp, event } => {
            write_event(&mut out, &stamp, &event.as_trace_event()).unwrap()
        }
    }
    assert_eq!(out, format!("{text}\n"), "formatted back differs");
}

/// The kind of error the line is refused with, `None` if accepted.
fn refusal(text: &str) -> Option<ErrorKind> {
    parse_line(text).err().map(|e| e.kind)
}

/// A number refused: `BadNumber` for a plain field; inside an `assign=`
/// item the parser reports the whole item as `BadValue("assign")` (the doc
/// does not decide the kind there).
fn assert_bad_number(f: &Field, text: &str) {
    let r = refusal(text);
    if f.in_assign() {
        assert_eq!(r, Some(ErrorKind::BadValue("assign")), "{text:?}");
    } else {
        assert!(
            matches!(r, Some(ErrorKind::BadNumber(_))),
            "{text:?}: {r:?}"
        );
    }
}

/// Fields whose value can be anything the type holds; `n=` must equal the
/// item count, so it is tested apart.
fn free_fields() -> Vec<Field> {
    fields().into_iter().filter(|f| f.key != "n").collect()
}

#[test]
fn template_lines_are_valid_with_one() {
    for f in free_fields() {
        assert_round_trip(&line(&f, "1"));
    }
}

#[test]
fn largest_and_smallest_values_round_trip() {
    for f in free_fields() {
        for v in [f.ty.max(), f.ty.min()] {
            if f.key == "freq_hz" && v == "0" {
                continue; // refused, see zero_freq_hz_is_refused
            }
            assert_round_trip(&line(&f, &v));
        }
    }
}

#[test]
fn zero_round_trips() {
    for f in free_fields() {
        if f.key == "freq_hz" {
            continue; // refused, see zero_freq_hz_is_refused
        }
        assert_round_trip(&line(&f, "0"));
    }
}

#[test]
fn neighbours_of_the_edges_round_trip() {
    // max-1, min+1 and -1 are fine, so a range check is not off by one in
    // the other direction.
    for f in free_fields() {
        let v = match f.ty {
            Ty::U32 => (u32::MAX - 1).to_string(),
            Ty::U64 => (u64::MAX - 1).to_string(),
            Ty::Usize => (usize::MAX - 1).to_string(),
            Ty::I32 => (i32::MAX - 1).to_string(),
        };
        assert_round_trip(&line(&f, &v));
        if f.ty.signed() {
            assert_round_trip(&line(&f, &(i32::MIN + 1).to_string()));
            assert_round_trip(&line(&f, "-1"));
        }
    }
}

#[test]
fn all_u64_fields_at_max_in_one_line() {
    let m = u64::MAX;
    let o = u32::MAX;
    assert_round_trip(&format!(
        "CETRACE v=1 ev=latched seq={m} t={m} at={m} out={o} sub={m} tev={m}"
    ));
    assert_round_trip(&format!(
        "CETRACE v=1 ev=commit seq={m} t={m} at={m} out={o} result=ok sub={m} dur={m}"
    ));
    assert_round_trip(&format!(
        "CETRACE v=1 ev=hdr seq={m} src=zephyr clock=cyc64 freq_hz={m} t0={m} at_unit=same build=\"b\" board=\"b\""
    ));
}

#[test]
fn one_past_the_maximum_is_refused_not_wrapped() {
    for f in fields() {
        assert_bad_number(&f, &line(&f, &f.ty.past_max()));
    }
}

#[test]
fn far_past_the_maximum_is_refused() {
    // Many digits: no wrap or saturation on the way.
    for f in fields() {
        assert_bad_number(&f, &line(&f, &"9".repeat(60)));
    }
}

#[test]
fn one_past_the_minimum_of_signed_fields_is_refused() {
    for f in fields().iter().filter(|f| f.ty.signed()) {
        assert_bad_number(f, &line(f, &(i64::from(i32::MIN) - 1).to_string()));
    }
}

#[test]
fn error_names_the_field() {
    // Plain key=value fields name their key; the items of `assign=` are
    // reported under the key `assign` or a part name, so they are skipped.
    for f in fields().iter().filter(|f| !f.in_assign()) {
        let text = line(f, &f.ty.past_max());
        let e = parse_line(&text).unwrap_err();
        let ErrorKind::BadNumber(name) = e.kind else {
            panic!("{text:?}: {e}");
        };
        assert_eq!(name, f.key, "{text:?}");
    }
}

#[test]
fn leading_plus_is_refused() {
    // `+` is not a character of the grammar's `word` (3.2), so the parser
    // refuses it as a bad value before it reads a number; D3 only says "no
    // `+`", not which kind.
    for f in fields() {
        for v in ["+1", "+0"] {
            let text = line(&f, v);
            let r = refusal(&text);
            assert!(
                matches!(r, Some(ErrorKind::BadValue(_) | ErrorKind::BadNumber(_))),
                "{text:?}: {r:?}"
            );
        }
    }
}

#[test]
fn minus_on_unsigned_fields_is_refused() {
    for f in fields().iter().filter(|f| !f.ty.signed()) {
        for v in ["-1", "-0"] {
            assert_bad_number(f, &line(f, v));
        }
    }
}

#[test]
fn minus_zero_on_signed_fields_is_refused() {
    // D3: `-` never on 0.
    for f in fields().iter().filter(|f| f.ty.signed()) {
        for v in ["-0", "-00"] {
            assert_bad_number(f, &line(f, v));
        }
    }
}

#[test]
fn leading_zeros_are_refused() {
    for f in fields() {
        for v in ["00", "01", "007"] {
            assert_bad_number(&f, &line(&f, v));
        }
        assert_bad_number(&f, &line(&f, &format!("0{}", f.ty.max())));
        if f.ty.signed() {
            for v in ["-01", "-007"] {
                assert_bad_number(&f, &line(&f, v));
            }
        }
    }
}

#[test]
fn hex_float_and_stray_forms_are_refused() {
    for f in fields() {
        for v in [
            "0x1", "0X1", "0xff", "1.0", "1.", ".5", "1e3", "1E3", "1_000", "NaN", "inf", "one",
            "1a", "a", "0b1", "--1", "-",
        ] {
            // Inside an `assign=` item a stray `.`/`,`/`:` can change the
            // item's shape, so there any refusal counts; elsewhere D3
            // wants BadNumber.
            let text = line(&f, v);
            if v == "-" && f.template.contains("ev=released") && f.key == "sub" {
                continue; // `sub=-` is the valid `None` of `released`
            }
            if f.in_assign() {
                assert!(refusal(&text).is_some(), "{text:?} was accepted");
            } else {
                assert_bad_number(&f, &text);
            }
        }
        // Non-ASCII digits are not digits.
        assert!(refusal(&line(&f, "\u{663}")).is_some());
    }
}

#[test]
fn empty_value_is_refused() {
    for f in fields() {
        let text = line(&f, "");
        assert!(refusal(&text).is_some(), "{text:?} was accepted");
        if !f.in_assign() {
            // 3.2: a `word` is 1*(...), so `key=` is a grammar error.
            assert_eq!(refusal(&text), Some(ErrorKind::Syntax), "{text:?}");
        }
    }
}

#[test]
fn zero_freq_hz_is_refused() {
    // D7. The kind (BadValue, not BadNumber) is not stated in the doc.
    let f = fields().into_iter().find(|f| f.key == "freq_hz").unwrap();
    assert!(matches!(
        refusal(&line(&f, "0")),
        Some(ErrorKind::BadValue(_))
    ));
}

#[test]
fn version_edges() {
    // The doc only says an unknown version is refused (3.1, D9) and does
    // not give `v` a range; the parser reads it as u32 and reports
    // UnknownVersion(n) for any u32 other than 1. This pins that.
    for v in [0u32, 2, u32::MAX] {
        assert_eq!(
            refusal(&format!("CETRACE v={v} ev=device_lost seq=0 t=0 at=0")),
            Some(ErrorKind::UnknownVersion(v))
        );
    }
    for v in ["4294967296", "01", "-1", "0x1", "1.0", "1e0"] {
        assert_eq!(
            refusal(&format!("CETRACE v={v} ev=device_lost seq=0 t=0 at=0")),
            Some(ErrorKind::BadNumber("v")),
            "v={v}"
        );
    }
    // `+` is not a `word` character (see leading_plus_is_refused).
    assert!(refusal("CETRACE v=+1 ev=device_lost seq=0 t=0 at=0").is_some());
    assert!(refusal("CETRACE v= ev=device_lost seq=0 t=0 at=0").is_some());
}

#[test]
fn reasons_edges() {
    // `reasons=` is `0x` plus lower-case hex without leading zero, `0x0`
    // for none (D3); bits the core does not define are refused (D6).
    let l = |v: &str| {
        format!(
            "CETRACE v=1 ev=validate seq=0 t=0 at=0 out=0 layers=0 \
             result=plan.no_plane layer=0 reasons={v}"
        )
    };
    assert_round_trip(&l("0x0"));
    assert_round_trip(&l("0x1"));
    assert_round_trip(&l("0x7ff"));
    // Past u32: refused as a number, not wrapped into a defined bit.
    for v in ["0x100000000", "0x1ffffffff", "0x10000000000000000"] {
        assert_eq!(refusal(&l(v)), Some(ErrorKind::BadNumber("reasons")), "{v}");
    }
    // u32::MAX fits the type but holds undefined bits.
    for v in ["0xffffffff", "0x800"] {
        assert!(
            matches!(refusal(&l(v)), Some(ErrorKind::BadValue(_))),
            "{v}"
        );
    }
    // Spelling: leading zero, upper case, bare decimal, signs, empty digits.
    for v in [
        "0x00", "0x07", "0X7", "0xF", "0xA", "7", "-0x1", "0x-1", "0x", "0x1.0",
    ] {
        assert_eq!(refusal(&l(v)), Some(ErrorKind::BadNumber("reasons")), "{v}");
    }
    assert!(refusal(&l("+0x1")).is_some());
    assert!(refusal(&l("")).is_some());
}

#[test]
fn n_edges() {
    // `n=` must equal the number of `assign=` items (D4), so a large `n`
    // cannot be written validly; it must be refused, not wrapped to a
    // smaller count, and one past usize is not a number.
    let l = |n: &str| format!("CETRACE v=1 ev=check seq=0 t=0 at=0 out=0 n={n} assign=- result=ok");
    assert_round_trip(&l("0"));
    for n in [
        usize::MAX.to_string(),
        (usize::MAX - 1).to_string(),
        "1".into(),
    ] {
        assert_eq!(refusal(&l(&n)), Some(ErrorKind::CountMismatch), "{n}");
    }
    assert!(matches!(
        refusal(&l(&(usize::MAX as u128 + 1).to_string())),
        Some(ErrorKind::BadNumber("n"))
    ));
    for n in ["+1", "-1", "-0", "00", "01", "0x0", "0.0", "1e0", ""] {
        assert!(refusal(&l(n)).is_some(), "n={n}");
    }
    // n=0 with an item is a mismatch the other way.
    assert_eq!(
        refusal("CETRACE v=1 ev=check seq=0 t=0 at=0 out=0 n=0 assign=0:1:0:0:0,0,1,1:0,0,1,1 result=ok"),
        Some(ErrorKind::CountMismatch)
    );
}
