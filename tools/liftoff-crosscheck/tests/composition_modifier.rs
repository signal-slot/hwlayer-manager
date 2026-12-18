// provenance: synthetic
// The driver output lines below are hand-written to the shape of the C real
// driver's output, not recorded from a board; "NanoPC-T6" is only a label.

//! The C drivers' composition-modifier opt-in (`liftoff-composition-modifier
//! <hex>` in the frame file, c/real/PROTOCOL-real.md "Composition modifier")
//! adds no field to the frame line: a `comp=` of an AFBC composition buffer
//! and its one new skip reason (`comp-layout`) are read like the others, and
//! the frame file reader takes the directive and drops it.

use liftoff_crosscheck::real::parse_liftoff;
use liftoff_crosscheck::xcheck::read;

#[test]
fn a_recorded_afbc_comp_output_still_parses() {
    // A driver output as a NanoPC-T6 comp run with the AFBC composition
    // buffer would print it (shape only, not a board result).
    let text = "\
frame 14 combo-5-layers liftoff verdict=accept placed=4/5 planes=0:-,1:57,2:63,3:69,4:75 composed=0 apply_ns=10 test_ns=2 comp=33
frame 15 combo-6-layers liftoff verdict=reject:EINVAL placed=4/6 planes=0:-,1:-,2:57,3:63,4:69,5:75 composed=0,1 apply_ns=10 test_ns=2 comp=33
frame 16 combo-7-layers liftoff verdict=skipped:addfb-EINVAL placed=0/7 planes=0:-,1:-,2:-,3:-,4:-,5:-,6:- composed=- apply_ns=0 test_ns=0 comp=-
done frames=3
";
    let frames = parse_liftoff(text).unwrap();
    assert_eq!(frames.len(), 3);
    assert_eq!(frames[0].verdict.to_string(), "accept");
    assert_eq!(frames[2].verdict.to_string(), "skipped:addfb-EINVAL");
}

#[test]
fn the_comp_layout_skip_reason_is_read() {
    for comp in ["", " comp=-"] {
        let text = format!(
            "frame 0 a liftoff verdict=skipped:comp-layout placed=0/1 planes=0:- composed=- apply_ns=0 test_ns=0{comp}\ndone frames=1\n"
        );
        let frames = parse_liftoff(&text).unwrap();
        assert_eq!(frames[0].verdict.to_string(), "skipped:comp-layout");
    }
}

#[test]
fn a_modifier_field_is_refused() {
    // The opt-in adds no field; a line that has one is not the driver's.
    let line = "frame 0 a liftoff verdict=accept placed=1/1 planes=0:31 composed=- apply_ns=5 test_ns=2 comp=33";
    for bad in ["modifier=0x0", "comp_modifier=0x0800000000000041"] {
        let text = format!("{line} {bad}\ndone frames=1\n");
        assert_eq!(parse_liftoff(&text).unwrap_err().line, 1, "{bad}");
    }
}

#[test]
fn the_frame_file_with_the_opt_in_reads_like_the_one_without() {
    let on = include_str!("../c/testdata/composition.xcheck");
    let model = read(on).unwrap();
    for v in ["0x0", "0x0800000000000041"] {
        let with = on.replace(
            "\nliftoff-composition-layer on\n",
            &format!("\nliftoff-composition-layer on\nliftoff-composition-modifier {v}\n"),
        );
        assert_ne!(with, on);
        assert_eq!(read(&with).unwrap(), model, "{v}");
    }
}
