//! Numeric field limits of the strict parser (`docs/trace-format.md` 3.3, D3):
//! the maximum of each common field round-trips, one past it is refused, and
//! negative numbers, `+`, leading zeros, an empty value and hex are refused
//! with a `ParseError` (never a panic).

use composition_trace::{parse_line, write_event, write_header, Record};

/// (key, line template with one `{}`, maximum, one past the maximum).
fn cases() -> Vec<(&'static str, &'static str, String, String)> {
    let u32max = u32::MAX.to_string();
    let u32over = (u64::from(u32::MAX) + 1).to_string();
    let u64max = u64::MAX.to_string();
    let u64over = (u128::from(u64::MAX) + 1).to_string();
    let rows: [(&'static str, &'static str, &String, &String); 8] = [
        (
            "seq",
            "CETRACE v=1 ev=device_lost seq={} t=0 at=0",
            &u64max,
            &u64over,
        ),
        (
            "t",
            "CETRACE v=1 ev=device_lost seq=0 t={} at=0",
            &u64max,
            &u64over,
        ),
        (
            "at",
            "CETRACE v=1 ev=device_lost seq=0 t=0 at={}",
            &u64max,
            &u64over,
        ),
        (
            "tev",
            "CETRACE v=1 ev=latched seq=0 t=0 at=0 out=0 sub=0 tev={}",
            &u64max,
            &u64over,
        ),
        (
            "out",
            "CETRACE v=1 ev=latched seq=0 t=0 at=0 out={} sub=0",
            &u32max,
            &u32over,
        ),
        (
            "sub",
            "CETRACE v=1 ev=latched seq=0 t=0 at=0 out=0 sub={}",
            &u64max,
            &u64over,
        ),
        (
            "buf",
            "CETRACE v=1 ev=released seq=0 t=0 at=0 buf={} sub=-",
            &u32max,
            &u32over,
        ),
        (
            "dur",
            "CETRACE v=1 ev=commit seq=0 t=0 at=0 out=0 result=ok sub=0 dur={}",
            &u64max,
            &u64over,
        ),
    ];
    rows.into_iter()
        .map(|(k, t, a, b)| (k, t, a.clone(), b.clone()))
        .collect()
}

fn line(tpl: &str, v: &str) -> String {
    tpl.replace("{}", v)
}

#[test]
fn maximum_round_trips() {
    for (key, tpl, max, _) in cases() {
        let text = line(tpl, &max);
        let record = parse_line(&text)
            .unwrap_or_else(|e| panic!("{key}: {text:?}: {e}"))
            .unwrap_or_else(|| panic!("{key}: foreign line"));
        let mut out = String::new();
        match record {
            Record::Header { seq, header } => write_header(&mut out, seq, &header).unwrap(),
            Record::Event { stamp, event } => {
                write_event(&mut out, &stamp, &event.as_trace_event()).unwrap()
            }
        }
        assert_eq!(out, format!("{text}\n"), "{key}");
    }
}

#[test]
fn header_maximum_round_trips() {
    let text = format!(
        "CETRACE v=1 ev=hdr seq=0 src=linux clock=monotonic_ns freq_hz={m} t0={m} \
         at_unit=same build=\"b\" board=\"b\"",
        m = u64::MAX
    );
    let Ok(Some(Record::Header { seq, header })) = parse_line(&text) else {
        panic!("header with maximum values refused");
    };
    assert_eq!((seq, header.freq_hz, header.t0), (0, u64::MAX, u64::MAX));
    let mut out = String::new();
    write_header(&mut out, seq, &header).unwrap();
    assert_eq!(out, format!("{text}\n"));
}

fn assert_all_refused(label: &str, value: impl Fn(&str) -> String) {
    for (key, tpl, _, over) in cases() {
        let v = value(&over);
        let text = line(tpl, &v);
        assert!(
            parse_line(&text).is_err(),
            "{label}: {key}={v:?} accepted in {text:?}"
        );
    }
}

#[test]
fn one_past_maximum_is_refused() {
    assert_all_refused("past max", |over| over.to_string());
}

#[test]
fn far_past_maximum_is_refused() {
    assert_all_refused("far past max", |over| format!("{over}{over}"));
}

#[test]
fn negative_is_refused() {
    assert_all_refused("negative", |_| "-1".into());
    assert_all_refused("negative zero", |_| "-0".into());
}

#[test]
fn leading_plus_is_refused() {
    assert_all_refused("plus", |_| "+1".into());
}

#[test]
fn leading_zero_is_refused() {
    assert_all_refused("leading zero", |_| "01".into());
    assert_all_refused("leading zeros", |_| "00".into());
}

#[test]
fn empty_value_is_refused() {
    assert_all_refused("empty", |_| String::new());
}

#[test]
fn hex_is_refused() {
    assert_all_refused("hex", |_| "0x1".into());
    assert_all_refused("hex letters", |_| "ff".into());
}
