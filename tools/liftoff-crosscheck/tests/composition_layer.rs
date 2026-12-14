//! The C real driver's `comp=<plane-id|->` field, printed with the frame
//! file's `liftoff-composition-layer on` (c/real/PROTOCOL-real.md), is read
//! by `parse_liftoff` and checked; without it nothing changes.

use liftoff_crosscheck::real::parse_liftoff;

const LINE: &str =
    "frame 0 a liftoff verdict=accept placed=1/3 planes=0:-,1:-,2:32 composed=0,1 apply_ns=5 test_ns=2";

#[test]
fn a_trailing_comp_field_is_accepted() {
    let plain = parse_liftoff(&format!("{LINE}\ndone frames=1\n")).unwrap();
    for comp in ["comp=31", "comp=-"] {
        let with = parse_liftoff(&format!("{LINE} {comp}\ndone frames=1\n")).unwrap();
        assert_eq!(with, plain, "{comp}");
    }
    let skipped = "frame 0 a liftoff verdict=skipped:dry-run placed=0/1 planes=0:- composed=- apply_ns=0 test_ns=0 comp=-\ndone frames=1\n";
    assert_eq!(parse_liftoff(skipped).unwrap().len(), 1);
}

#[test]
fn a_bad_comp_field_is_refused() {
    for bad in [
        "comp=x",
        "comp=",
        "compo=31",
        "comp=31 comp=31",
        "comp=31 extra",
    ] {
        let text = format!("{LINE} {bad}\ndone frames=1\n");
        assert_eq!(parse_liftoff(&text).unwrap_err().line, 1, "{bad}");
    }
}
