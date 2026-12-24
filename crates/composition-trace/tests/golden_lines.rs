//! Golden text: the exact line the formatter writes for one representative
//! value of every `TraceEvent` variant and every `DropReason`, each literal
//! written from the grammar of `docs/trace-format.md` (sections 3.3, 3.4,
//! 3.6, 6). A round trip alone passes if the text drifts; this does not.
//! Each literal is also parsed and must give the value back.

use composition_core::{
    Assignment, BackendError, BufferId, DropReason, Error, OutputId, PlaneId, Rect, SubmissionId,
    TraceEvent,
};
use composition_trace::{parse_line, write_event, Record, Stamp};

fn stamp(seq: u64) -> Stamp {
    Stamp {
        seq,
        t: 1_000_300_000,
        at: 1_000_200_000,
        tev: None,
        dur: None,
    }
}

const ONE: [Assignment; 1] = [Assignment {
    layer: 0,
    plane: PlaneId(31),
    plane_index: 0,
    zpos: 0,
    source: Rect::new(0, 0, 1920, 1200),
    destination: Rect::new(0, 0, 1920, 1200),
}];

const TWO: [Assignment; 2] = [
    ONE[0],
    Assignment {
        layer: 1,
        plane: PlaneId(35),
        plane_index: 2,
        zpos: 1,
        source: Rect::new(0, 0, 256, 256),
        destination: Rect::new(100, 80, 256, 256),
    },
];

/// Formats `event` and checks the text equals `expected`, then parses
/// `expected` and checks it gives the stamp and the event back.
fn golden(stamp: Stamp, event: TraceEvent<'_>, expected: &str) {
    let mut s = String::new();
    write_event(&mut s, &stamp, &event).unwrap();
    assert_eq!(s, expected);
    let record = parse_line(expected)
        .unwrap_or_else(|e| panic!("{expected:?}: {e}"))
        .unwrap();
    let Record::Event {
        stamp: parsed_stamp,
        event: parsed,
    } = record
    else {
        panic!("{expected:?} parsed as a header");
    };
    assert_eq!(parsed_stamp, stamp);
    assert_eq!(parsed.as_trace_event(), event);
}

#[test]
fn check() {
    golden(
        stamp(1),
        TraceEvent::Check {
            output: OutputId(0),
            assignments: &ONE,
            result: Ok(()),
        },
        "CETRACE v=1 ev=check seq=1 t=1000300000 at=1000200000 out=0 n=1 assign=0:31:0:0:0,0,1920,1200:0,0,1920,1200 result=ok\n",
    );
    golden(
        stamp(2),
        TraceEvent::Check {
            output: OutputId(0),
            assignments: &TWO,
            result: Err(BackendError::Rejected),
        },
        "CETRACE v=1 ev=check seq=2 t=1000300000 at=1000200000 out=0 n=2 assign=0:31:0:0:0,0,1920,1200:0,0,1920,1200;1:35:2:1:0,0,256,256:100,80,256,256 result=rejected\n",
    );
}

#[test]
fn validate() {
    golden(
        stamp(3),
        TraceEvent::Validate {
            output: OutputId(0),
            layers: 1,
            result: Ok(&ONE),
        },
        "CETRACE v=1 ev=validate seq=3 t=1000300000 at=1000200000 out=0 layers=1 n=1 assign=0:31:0:0:0,0,1920,1200:0,0,1920,1200 result=ok\n",
    );
    // With the optional `dur` of section 3.4.
    let mut s = stamp(4);
    s.dur = Some(15_000);
    golden(
        s,
        TraceEvent::Validate {
            output: OutputId(0),
            layers: 1,
            result: Ok(&ONE),
        },
        "CETRACE v=1 ev=validate seq=4 t=1000300000 at=1000200000 out=0 layers=1 n=1 assign=0:31:0:0:0,0,1920,1200:0,0,1920,1200 result=ok dur=15000\n",
    );
    golden(
        stamp(5),
        TraceEvent::Validate {
            output: OutputId(0),
            layers: 3,
            result: Err(Error::StalePlan),
        },
        "CETRACE v=1 ev=validate seq=5 t=1000300000 at=1000200000 out=0 layers=3 result=stale_plan\n",
    );
}

#[test]
fn commit() {
    golden(
        stamp(6),
        TraceEvent::Commit {
            output: OutputId(0),
            result: Ok(SubmissionId(1)),
        },
        "CETRACE v=1 ev=commit seq=6 t=1000300000 at=1000200000 out=0 result=ok sub=1\n",
    );
    let mut s = stamp(7);
    s.dur = Some(80_000);
    golden(
        s,
        TraceEvent::Commit {
            output: OutputId(0),
            result: Ok(SubmissionId(2)),
        },
        "CETRACE v=1 ev=commit seq=7 t=1000300000 at=1000200000 out=0 result=ok sub=2 dur=80000\n",
    );
    golden(
        stamp(8),
        TraceEvent::Commit {
            output: OutputId(0),
            result: Err(Error::Backend(BackendError::Busy)),
        },
        "CETRACE v=1 ev=commit seq=8 t=1000300000 at=1000200000 out=0 result=backend.busy\n",
    );
}

#[test]
fn latched() {
    golden(
        stamp(9),
        TraceEvent::Latched {
            output: OutputId(0),
            submission: SubmissionId(1),
        },
        "CETRACE v=1 ev=latched seq=9 t=1000300000 at=1000200000 out=0 sub=1\n",
    );
    let mut s = stamp(10);
    s.tev = Some(1_016_667_000);
    golden(
        s,
        TraceEvent::Latched {
            output: OutputId(0),
            submission: SubmissionId(1),
        },
        "CETRACE v=1 ev=latched seq=10 t=1000300000 at=1000200000 out=0 sub=1 tev=1016667000\n",
    );
}

#[test]
fn compose() {
    golden(
        stamp(8),
        TraceEvent::Compose {
            output: OutputId(0),
            submission: SubmissionId(1),
            destination: 2,
            blended: 0b1001,
            pixels: 2_304_000,
            blend_time: None,
        },
        "CETRACE v=1 ev=compose seq=8 t=1000300000 at=1000200000 out=0 sub=1 dst=2 blended=0;3 pixels=2304000\n",
    );
    golden(
        stamp(9),
        TraceEvent::Compose {
            output: OutputId(0),
            submission: SubmissionId(1),
            destination: 0,
            blended: 0,
            pixels: 0,
            blend_time: Some(41_000),
        },
        "CETRACE v=1 ev=compose seq=9 t=1000300000 at=1000200000 out=0 sub=1 dst=0 blended=- pixels=0 blend_dur=41000\n",
    );
}

#[test]
fn released() {
    golden(
        stamp(11),
        TraceEvent::Released {
            buffer: BufferId(7),
            submission: Some(SubmissionId(1)),
        },
        "CETRACE v=1 ev=released seq=11 t=1000300000 at=1000200000 buf=7 sub=1\n",
    );
    golden(
        stamp(12),
        TraceEvent::Released {
            buffer: BufferId(5),
            submission: None,
        },
        "CETRACE v=1 ev=released seq=12 t=1000300000 at=1000200000 buf=5 sub=-\n",
    );
}

#[test]
fn dropped_every_reason() {
    golden(
        stamp(13),
        TraceEvent::Dropped {
            output: OutputId(0),
            submission: SubmissionId(1),
            reason: DropReason::Replaced,
        },
        "CETRACE v=1 ev=dropped seq=13 t=1000300000 at=1000200000 out=0 sub=1 reason=replaced\n",
    );
    golden(
        stamp(14),
        TraceEvent::Dropped {
            output: OutputId(0),
            submission: SubmissionId(4),
            reason: DropReason::DeviceLost,
        },
        "CETRACE v=1 ev=dropped seq=14 t=1000300000 at=1000200000 out=0 sub=4 reason=device_lost\n",
    );
}

#[test]
fn latch_timeout() {
    golden(
        stamp(15),
        TraceEvent::LatchTimeout {
            output: OutputId(0),
            submission: SubmissionId(4),
        },
        "CETRACE v=1 ev=latch_timeout seq=15 t=1000300000 at=1000200000 out=0 sub=4\n",
    );
}

#[test]
fn device_lost() {
    golden(
        stamp(16),
        TraceEvent::DeviceLost,
        "CETRACE v=1 ev=device_lost seq=16 t=1000300000 at=1000200000\n",
    );
}

#[test]
fn caps_changed() {
    golden(
        stamp(17),
        TraceEvent::CapabilitiesChanged,
        "CETRACE v=1 ev=caps_changed seq=17 t=1000300000 at=1000200000\n",
    );
}
