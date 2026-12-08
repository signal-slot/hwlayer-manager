//! Every trace line is in the file right after it is recorded, so a run
//! killed by SIGKILL keeps all commit and latched events. No DRM device.
#![forbid(unsafe_code)]
#![allow(dead_code)]

#[path = "../src/trace.rs"]
mod trace;

use composition_core::{OutputId, SubmissionId, Trace, TraceEvent};

#[test]
fn each_line_is_readable_before_the_sink_is_dropped_or_finished() {
    let dir = std::env::var_os("CARGO_TARGET_TMPDIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let path = dir.join(format!("trace_flush_{}.log", std::process::id()));
    trace::enable(&path).unwrap();

    let mut sink = trace::SharedTrace;
    assert!(sink.enabled());
    let out = OutputId(1);
    let (mut commits, mut latched) = (0u64, 0u64);
    for i in 1..=50u64 {
        let sub = SubmissionId(i);
        sink.record(
            i,
            TraceEvent::Commit {
                output: out,
                result: Ok(sub),
            },
        );
        commits += 1;
        // Read back with no flush(), finish() or drop in between.
        let c = trace::count(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(c.commit_ok, commits, "commit {i} not in the file");
        sink.record(
            i,
            TraceEvent::Latched {
                output: out,
                submission: sub,
            },
        );
        latched += 1;
        let c = trace::count(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(c.latched, latched, "latched {i} not in the file");
    }
    // The file ends on a complete line.
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.ends_with('\n'));
    let _ = std::fs::remove_file(&path);
}
