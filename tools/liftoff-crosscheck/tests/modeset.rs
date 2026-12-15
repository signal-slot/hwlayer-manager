//! The C real driver's modeset opt-in (`liftoff-modeset on|off` in the frame
//! file, c/real/PROTOCOL-real.md "Modeset opt-in") adds no field to the frame
//! line: its new skip reasons are read like the others, and the reader takes
//! the directive and drops it.

use liftoff_crosscheck::real::parse_liftoff;
use liftoff_crosscheck::xcheck::read;

const LINE: &str =
    "frame 0 a liftoff verdict=accept placed=1/2 planes=0:31,1:- composed=1 apply_ns=5 test_ns=2";

#[test]
fn the_modeset_skip_reasons_are_read() {
    for reason in [
        "no-mode",
        "modeset-no-free-connector",
        "modeset-property",
        "modeset-blob-EINVAL",
        "crtc-inactive",
    ] {
        let text = format!(
            "frame 0 a liftoff verdict=skipped:{reason} placed=0/1 planes=0:- composed=- apply_ns=0 test_ns=0\ndone frames=1\n"
        );
        let frames = parse_liftoff(&text).unwrap();
        assert_eq!(frames[0].verdict.to_string(), format!("skipped:{reason}"));
        // With the composition-layer opt-in on as well, only comp= follows.
        let text = format!(
            "frame 0 a liftoff verdict=skipped:{reason} placed=0/1 planes=0:- composed=- apply_ns=0 test_ns=0 comp=-\ndone frames=1\n"
        );
        assert_eq!(parse_liftoff(&text).unwrap(), frames, "{reason}");
    }
}

#[test]
fn a_modeset_field_is_refused() {
    // The opt-in adds no field; a line that has one is not the driver's.
    for bad in ["modeset=1", "modeset=0", "comp=31 modeset=1"] {
        let text = format!("{LINE} {bad}\ndone frames=1\n");
        assert_eq!(parse_liftoff(&text).unwrap_err().line, 1, "{bad}");
    }
}

#[test]
fn the_frame_file_with_the_opt_in_reads_like_the_one_without() {
    let on = include_str!("../c/testdata/modeset.xcheck");
    let off = on.replace("\nliftoff-modeset on\n", "\nliftoff-modeset off\n");
    let absent = on.replace("\nliftoff-modeset on\n", "\n");
    assert_ne!(on, off);
    assert_ne!(on, absent);
    let model = read(&absent).unwrap();
    assert_eq!(read(on).unwrap(), model);
    assert_eq!(read(&off).unwrap(), model);
}
