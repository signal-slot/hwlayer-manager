//! The C real driver's apply-repeat fields (`apply_n=` and, for a count
//! above 0, the median and spread of the repeat apply times), printed with
//! the frame file's `liftoff-apply-repeat <N>` (c/real/PROTOCOL-real.md
//! "Apply-repeat opt-in"), are read by `parse_liftoff` and checked; without
//! them nothing changes.

use liftoff_crosscheck::real::parse_liftoff;

const LINE: &str =
    "frame 0 a liftoff verdict=accept placed=1/3 planes=0:-,1:-,2:32 composed=0,1 apply_ns=5 test_ns=2";
const STATS: &str =
    "apply_n=100 apply_med_ns=7 apply_min_ns=6 apply_max_ns=90 apply_p10_ns=6 apply_p90_ns=12";

fn parse(fields: &str) -> Result<(), usize> {
    parse_liftoff(&format!("{LINE}{fields}\ndone frames=1\n"))
        .map(|_| ())
        .map_err(|e| e.line)
}

#[test]
fn trailing_apply_repeat_fields_are_accepted() {
    let plain = parse_liftoff(&format!("{LINE}\ndone frames=1\n")).unwrap();
    for fields in [
        format!(" {STATS}"),
        format!(" comp=31 {STATS}"),
        format!(" comp=- {STATS}"),
        " apply_n=0".to_string(),
        " comp=- apply_n=0".to_string(),
        " apply_n=1 apply_med_ns=7 apply_min_ns=7 apply_max_ns=7 apply_p10_ns=7 apply_p90_ns=7"
            .to_string(),
        " apply_n=1000 apply_med_ns=0 apply_min_ns=0 apply_max_ns=0 apply_p10_ns=0 apply_p90_ns=0"
            .to_string(),
    ] {
        let with = parse_liftoff(&format!("{LINE}{fields}\ndone frames=1\n")).unwrap();
        assert_eq!(with, plain, "{fields}");
    }
    // A skipped frame ends with apply_n=0, after comp= when that is on.
    for tail in ["apply_n=0", "comp=- apply_n=0"] {
        let skipped = format!(
            "frame 0 a liftoff verdict=skipped:dry-run placed=0/1 planes=0:- composed=- apply_ns=0 test_ns=0 {tail}\ndone frames=1\n"
        );
        assert_eq!(parse_liftoff(&skipped).unwrap().len(), 1, "{tail}");
    }
}

#[test]
fn bad_apply_repeat_fields_are_refused() {
    for bad in [
        // Missing, misspelled or extra fields.
        " apply_n=".to_string(),
        " apply_n=x".to_string(),
        " apply_n=00".to_string(),
        " apply_n=05 apply_med_ns=7 apply_min_ns=6 apply_max_ns=9 apply_p10_ns=6 apply_p90_ns=9"
            .to_string(),
        " apply_n=5".to_string(),
        " apply_n=0 apply_med_ns=1".to_string(),
        " apply_n=0 apply_n=0".to_string(),
        format!(" {STATS} extra"),
        format!(" {STATS} comp=-"),
        format!(" {}", STATS.replace("apply_med_ns", "apply_median_ns")),
        format!(" {}", STATS.replace(" apply_p90_ns=12", "")),
        format!(" {}", STATS.replace("apply_min_ns=6", "apply_min_ns=-6")),
        // Out of range or out of order.
        " apply_n=1001 apply_med_ns=7 apply_min_ns=7 apply_max_ns=7 apply_p10_ns=7 apply_p90_ns=7"
            .to_string(),
        " apply_n=3 apply_med_ns=7 apply_min_ns=8 apply_max_ns=9 apply_p10_ns=8 apply_p90_ns=9"
            .to_string(),
        " apply_n=3 apply_med_ns=7 apply_min_ns=1 apply_max_ns=6 apply_p10_ns=1 apply_p90_ns=6"
            .to_string(),
        " apply_n=3 apply_med_ns=7 apply_min_ns=1 apply_max_ns=9 apply_p10_ns=8 apply_p90_ns=9"
            .to_string(),
        // Fields of no opt-in.
        " apply_med_ns=7".to_string(),
        " repeat=5".to_string(),
    ] {
        assert_eq!(parse(&bad), Err(1), "{bad}");
    }
}
