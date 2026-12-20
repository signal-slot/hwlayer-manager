//! Host tests of the real-device mode (`src/real.rs`): the C driver's
//! protocol, the join, the classes and a small frame file end to end.
//!
//! The device is a stub around `composition-fake`'s backend. No test opens
//! a DRM device.

use std::cell::RefCell;
use std::rc::Rc;

use composition_core::{
    BackendError, BackendEvent, BufferId, BufferInfo, Capabilities, DisplayBackend, Frame, Plan,
    ReadyToken, ScaleLimits, SubmissionId,
};
use composition_fake::FakeBackend;
use liftoff_crosscheck::core_side::CoreSide;
use liftoff_crosscheck::real::{
    civil_date, classify, drm_options, errno_name, index_base, options_word, parse_liftoff, render,
    run, timing, AdviseResult, Class, Device, Header, LiftoffFrame, PerPlane, Timing, Verdict,
};
use liftoff_crosscheck::xcheck::{self, XCheck};

// ---------------------------------------------------------------- protocol

const DRIVER_OUTPUT: &str = "\
frame 0 one liftoff verdict=accept placed=1/1 planes=0:31 composed=- apply_ns=1200 test_ns=800
frame 1 two liftoff verdict=accept placed=1/2 planes=0:31,1:- composed=1 apply_ns=2500 test_ns=1900
frame 2 three liftoff verdict=reject:EINVAL placed=0/3 planes=0:-,1:-,2:- composed=0,1,2 apply_ns=9 test_ns=7
frame 3 yuv skipped:unknown-buffer
done frames=4
";

#[test]
fn the_driver_protocol_is_parsed() {
    let frames = parse_liftoff(DRIVER_OUTPUT).unwrap();
    assert_eq!(frames.len(), 4);
    assert_eq!(
        frames[1],
        LiftoffFrame {
            index: 1,
            name: "two".into(),
            verdict: Verdict::Accept,
            placed: (1, 2),
            planes: vec![(0, Some(31)), (1, None)],
            composed: vec![1],
            apply_ns: 2500,
            test_ns: 1900,
        }
    );
    assert_eq!(frames[0].composed, Vec::<usize>::new());
    assert_eq!(frames[2].verdict, Verdict::Reject("EINVAL".into()));
    assert_eq!(frames[2].composed, vec![0, 1, 2]);
    assert_eq!(frames[3].verdict, Verdict::Skipped("unknown-buffer".into()));
    assert_eq!(frames[3].verdict.to_string(), "skipped:unknown-buffer");
    // Comments and empty lines are skipped; a frame without layers is `-`.
    let text = "# note\n\nframe 5 empty liftoff verdict=accept placed=0/0 planes=- composed=- apply_ns=1 test_ns=0\ndone frames=1\n";
    let frames = parse_liftoff(text).unwrap();
    assert_eq!(frames[0].index, 5);
    assert!(frames[0].planes.is_empty());
}

#[test]
fn a_malformed_driver_output_is_refused_with_its_line() {
    let line = |text: &str| parse_liftoff(text).unwrap_err().line;
    let ok =
        "frame 0 a liftoff verdict=accept placed=1/1 planes=0:31 composed=- apply_ns=1 test_ns=1\n";
    // No done line: a run that stopped early must not look complete.
    assert_eq!(line(ok), 0);
    assert_eq!(line(&format!("{ok}done frames=2\n")), 2);
    assert_eq!(line(&format!("{ok}{ok}done frames=2\n")), 2);
    assert_eq!(line(&format!("{ok}done frames=1\n{ok}")), 3);
    assert_eq!(line("result frame=a\ndone frames=0\n"), 1);
    for bad in [
        "frame x a liftoff verdict=accept placed=1/1 planes=0:31 composed=- apply_ns=1 test_ns=1",
        "frame 0 a liftoff verdict=maybe placed=1/1 planes=0:31 composed=- apply_ns=1 test_ns=1",
        "frame 0 a liftoff verdict=reject: placed=1/1 planes=0:31 composed=- apply_ns=1 test_ns=1",
        "frame 0 a liftoff placed=1/1 verdict=accept planes=0:31 composed=- apply_ns=1 test_ns=1",
        "frame 0 a liftoff verdict=accept placed=1 planes=0:31 composed=- apply_ns=1 test_ns=1",
        "frame 0 a liftoff verdict=accept placed=1/1 planes=31 composed=- apply_ns=1 test_ns=1",
        "frame 0 a liftoff verdict=accept placed=1/1 planes=0:31 composed=x apply_ns=1 test_ns=1",
        "frame 0 a liftoff verdict=accept placed=1/1 planes=0:31 composed=- apply_ns=1",
        "frame 0 a liftoff verdict=accept placed=1/1 planes=0:31 composed=- apply_ns=1 test_ns=1 more",
        "frame 0 a skipped:",
        "frame 0 a skipped:why more",
        "frame 0 a",
    ] {
        let error = parse_liftoff(&format!("{bad}\ndone frames=1\n")).unwrap_err();
        assert_eq!(error.line, 1, "{bad}: {error}");
    }
}

/// The exact line `print_skipped` in `c/real/driver_real.c` prints
/// (`--dry-run` prints every frame this way).
const DRIVER_SKIPPED: &str = "\
frame 0 one liftoff verdict=skipped:dry-run placed=0/2 planes=0:-,1:- composed=- apply_ns=0 test_ns=0
frame 1 empty liftoff verdict=skipped:unknown-buffer placed=0/0 planes=- composed=- apply_ns=0 test_ns=0
frame 2 old skipped:unknown-output
done frames=3
";

#[test]
fn the_drivers_skipped_line_gives_a_skipped_frame() {
    let frames = parse_liftoff(DRIVER_SKIPPED).unwrap();
    assert_eq!(frames.len(), 3);
    assert_eq!(frames[0].verdict, Verdict::Skipped("dry-run".into()));
    assert_eq!(frames[0].placed, (0, 2));
    assert_eq!(frames[0].planes, vec![(0, None), (1, None)]);
    assert!(frames[0].composed.is_empty());
    assert_eq!((frames[0].apply_ns, frames[0].test_ns), (0, 0));
    assert_eq!(frames[1].verdict.to_string(), "skipped:unknown-buffer");
    assert!(frames[1].planes.is_empty());
    // The old bare form still parses.
    assert_eq!(frames[2].verdict, Verdict::Skipped("unknown-output".into()));
}

#[test]
fn a_skipped_verdict_without_a_reason_is_an_error() {
    for bad in [
        "frame 0 a liftoff verdict=skipped: placed=0/1 planes=0:- composed=- apply_ns=0 test_ns=0",
        "frame 0 a liftoff verdict=skipped:x placed=0/1 planes=0:- composed=-",
    ] {
        let error = parse_liftoff(&format!("{bad}\ndone frames=1\n")).unwrap_err();
        assert_eq!(error.line, 1, "{bad}: {error}");
    }
}

// ------------------------------------------------------- classes and join

fn advised(verdict: Verdict, placed: usize) -> AdviseResult {
    AdviseResult {
        verdict,
        placed: (placed, 3),
        planes: Vec::new(),
        composed: Vec::new(),
        blockers: Vec::new(),
        target: None,
        candidates: 1,
        checks: 1,
        unmatched: 0,
        refusals: Vec::new(),
    }
}

fn lifted(verdict: Verdict, placed: usize) -> LiftoffFrame {
    LiftoffFrame {
        index: 0,
        name: "f".into(),
        verdict,
        placed: (placed, 3),
        planes: Vec::new(),
        composed: Vec::new(),
        apply_ns: 0,
        test_ns: 0,
    }
}

#[test]
fn frames_are_classified_by_verdict_and_layers_on_planes() {
    let reject = || Verdict::Reject("EINVAL".into());
    let class = |a: Verdict, an: usize, l: Verdict, ln: usize| {
        classify(Some(&advised(a, an)), Some(&lifted(l, ln)))
    };
    assert_eq!(
        class(Verdict::Accept, 2, Verdict::Accept, 2),
        Class::SameSplit
    );
    assert_eq!(
        class(Verdict::Accept, 3, Verdict::Accept, 2),
        Class::AdviseMorePlanes
    );
    assert_eq!(
        class(Verdict::Accept, 1, Verdict::Accept, 2),
        Class::LiftoffMorePlanes
    );
    assert_eq!(class(reject(), 0, reject(), 0), Class::BothReject);
    assert_eq!(
        class(Verdict::Accept, 2, reject(), 0),
        Class::VerdictDisagree
    );
    assert_eq!(
        class(reject(), 0, Verdict::Accept, 2),
        Class::VerdictDisagree
    );
    let skipped = || Verdict::Skipped("why".into());
    assert_eq!(
        class(skipped(), 0, Verdict::Accept, 1),
        Class::NotCompared("advise-skipped".into())
    );
    assert_eq!(
        class(Verdict::Accept, 1, skipped(), 0),
        Class::NotCompared("liftoff-skipped".into())
    );
    assert_eq!(
        classify(None, Some(&lifted(Verdict::Accept, 1))),
        Class::NotCompared("advise-skipped".into())
    );
    assert_eq!(
        classify(Some(&advised(Verdict::Accept, 1)), None),
        Class::NotCompared("no-liftoff".into())
    );
    let labels: Vec<String> = [
        Class::SameSplit,
        Class::AdviseMorePlanes,
        Class::LiftoffMorePlanes,
        Class::BothReject,
        Class::VerdictDisagree,
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    assert_eq!(
        labels,
        [
            "same-split",
            "advise-more-planes",
            "liftoff-more-planes",
            "both-reject",
            "verdict-disagree"
        ]
    );
}

#[test]
fn timing_is_median_and_nearest_rank_p99() {
    assert_eq!(timing(&[]), Timing::default());
    assert_eq!(
        timing(&[7]),
        Timing {
            median_ns: 7,
            p99_ns: 7
        }
    );
    assert_eq!(
        timing(&[4, 1, 3, 2]),
        Timing {
            median_ns: 2,
            p99_ns: 4
        }
    );
    assert_eq!(timing(&[3, 5]).median_ns, 4);
    // 200 samples 1..=200: the 99th percentile is the 198th.
    let samples: Vec<u64> = (1..=200).rev().collect();
    assert_eq!(
        timing(&samples),
        Timing {
            median_ns: 100,
            p99_ns: 198
        }
    );
    assert_eq!(timing(&[u64::MAX, u64::MAX]).median_ns, u64::MAX);
}

#[test]
fn dates_and_errno_names() {
    assert_eq!(civil_date(0), "1970-01-01");
    assert_eq!(civil_date(11_016), "2000-02-29");
    assert_eq!(civil_date(20_786), "2026-11-29");
    assert_eq!(errno_name(22), "EINVAL");
    assert_eq!(errno_name(13), "EACCES");
    assert_eq!(errno_name(34), "ERANGE");
    assert_eq!(errno_name(28), "ENOSPC");
    assert_eq!(errno_name(200), "E200");
}

// --------------------------------------------------------------- end to end

/// One 200x100 output on the device (id 40; the file's output 99 is not on
/// it). Plane 31: primary, zpos 0, XR24 and AR24.
/// Plane 32: overlay, zpos 1, AR24 only, plane alpha. No plane takes NV12.
const FRAMES: &str = "\
xcheck 1
origin synthetic 2026-11-29 real-mode host test, imitates no device
profile generic
output 40 200 100 60000
output 99 200 100 60000
plane 31 kind=primary outputs=0x1 zpos=fixed:0 alpha=0 blend=opaque,premul transforms=normal scaling=none max_source=none full_output=0
  format XR24 0x0
  format AR24 0x0
plane 32 kind=overlay outputs=0x1 zpos=fixed:1 alpha=1 blend=opaque,premul transforms=normal scaling=none max_source=none full_output=0
  format AR24 0x0
buffer 100 200 100 XR24 0x0
buffer 101 50 50 AR24 0x0
buffer 102 50 50 AR24 0x0
buffer 103 50 50 NV12 0x0
frame one output=40
  layer buffer=100 src=0,0,200,100 dst=0,0,200,100 z=0 alpha=65535 blend=opaque transform=normal
end
frame two output=40
  layer buffer=100 src=0,0,200,100 dst=0,0,200,100 z=0 alpha=65535 blend=opaque transform=normal
  layer buffer=101 src=0,0,50,50 dst=10,10,50,50 z=1 alpha=65535 blend=premul transform=normal
end
frame three output=40
  layer buffer=100 src=0,0,200,100 dst=0,0,200,100 z=0 alpha=65535 blend=opaque transform=normal
  layer buffer=101 src=0,0,50,50 dst=10,10,50,50 z=1 alpha=65535 blend=premul transform=normal
  layer buffer=102 src=0,0,50,50 dst=100,10,50,50 z=2 alpha=65535 blend=premul transform=normal
end
frame yuv output=40
  layer buffer=100 src=0,0,200,100 dst=0,0,200,100 z=0 alpha=65535 blend=opaque transform=normal
  layer buffer=103 src=0,0,50,50 dst=10,10,50,50 z=1 alpha=65535 blend=opaque transform=normal
end
frame invisible output=40
  layer buffer=101 src=0,0,50,50 dst=10,10,50,50 z=1 alpha=0 blend=premul transform=normal
  layer buffer=100 src=0,0,200,100 dst=0,0,200,100 z=0 alpha=65535 blend=opaque transform=normal
end
frame elsewhere output=99
  layer buffer=100 src=0,0,200,100 dst=0,0,200,100 z=0 alpha=65535 blend=opaque transform=normal
end
";

/// What the stub saw.
#[derive(Default)]
struct Seen {
    /// Checks in all.
    checks: u32,
    /// Checks of a frame that holds a composition target.
    composed_checks: u32,
    /// A check named a buffer that was never made.
    unknown_buffer: bool,
}

/// The fake backend as a [`Device`]: it keeps the buffers that were made,
/// refuses plans `refuse` picks (as `EINVAL`) and cannot make `unmakeable`.
struct Stub {
    fake: FakeBackend,
    buffers: Vec<BufferId>,
    unmakeable: Vec<u32>,
    refuse: fn(&Plan) -> bool,
    refusals: Vec<String>,
    /// Reported as the scaling of every plane, as `composition-drm` does
    /// with its one `ScaleLimits`.
    uniform: Option<ScaleLimits>,
    seen: Rc<RefCell<Seen>>,
}

impl Stub {
    fn new(caps: Capabilities, refuse: fn(&Plan) -> bool) -> (Self, Rc<RefCell<Seen>>) {
        let seen = Rc::new(RefCell::new(Seen::default()));
        let stub = Self {
            fake: FakeBackend::new(caps),
            buffers: Vec::new(),
            unmakeable: Vec::new(),
            refuse,
            refusals: Vec::new(),
            uniform: None,
            seen: Rc::clone(&seen),
        };
        (stub, seen)
    }
}

impl DisplayBackend for Stub {
    fn capabilities(&mut self, caps: &mut Capabilities) {
        self.fake.capabilities(caps);
        if self.uniform.is_some() {
            for plane in caps.planes.as_mut_slice() {
                plane.scaling = self.uniform;
            }
        }
    }

    fn check(&mut self, frame: &Frame<'_>, plan: &Plan) -> Result<(), BackendError> {
        let mut seen = self.seen.borrow_mut();
        seen.checks += 1;
        // As the DRM backend: every assignment names a layer of the frame
        // and every layer a buffer that was made.
        for assignment in plan.assignments() {
            let Some(layer) = frame.layers.get(assignment.layer) else {
                seen.unknown_buffer = true;
                return Err(BackendError::Rejected);
            };
            if !self.buffers.contains(&layer.buffer) {
                seen.unknown_buffer = true;
                return Err(BackendError::UnknownBuffer(layer.buffer));
            }
        }
        if frame.layers.iter().any(|l| l.buffer.0 >= 0xFFFF_FF00) {
            seen.composed_checks += 1;
        }
        if (self.refuse)(plan) {
            self.refusals.push("EINVAL".into());
            return Err(BackendError::Rejected);
        }
        self.fake.check(frame, plan)
    }

    fn commit(&mut self, _: SubmissionId, _: &Frame<'_>, _: &Plan) -> Result<(), BackendError> {
        panic!("the real-device mode never commits");
    }

    fn poll_event(&mut self) -> Option<BackendEvent> {
        self.fake.poll_event()
    }

    fn set_readiness(&mut self, _: BufferId, _: ReadyToken) -> Result<(), BackendError> {
        Err(BackendError::Rejected)
    }
}

impl Device for Stub {
    fn driver_name(&self) -> String {
        "stub".into()
    }

    fn add_buffer(&mut self, buffer: BufferId, _: BufferInfo) -> Result<(), String> {
        if self.unmakeable.contains(&buffer.0) {
            return Err("stub cannot make it".into());
        }
        self.buffers.push(buffer);
        Ok(())
    }

    fn take_refusals(&mut self) -> Vec<String> {
        std::mem::take(&mut self.refusals)
    }
}

fn frames() -> XCheck {
    xcheck::read(FRAMES).unwrap()
}

/// The stub's capabilities: the file's first output and its planes. The
/// file's second output (99) is one the device does not have.
fn caps(x: &XCheck) -> Capabilities {
    let mut device = x.clone();
    device.outputs.truncate(1);
    CoreSide::new(&device).unwrap().caps
}

fn header(liftoff: bool) -> Header {
    Header {
        date: "2026-11-29".into(),
        kernel: "Linux 0.0.0-test aarch64".into(),
        device: "/dev/dri/card9".into(),
        input: "frames.xcheck".into(),
        origin: "synthetic 2026-11-29 real-mode host test".into(),
        options: "profile=Generic scaling=none".into(),
        liftoff,
    }
}

/// The value of `key=` on the `frame` line of `name`.
fn value<'a>(text: &'a str, name: &str, key: &str) -> Option<&'a str> {
    let line = text
        .lines()
        .find(|l| l.split(' ').nth(2) == Some(name) && l.starts_with("frame "))?;
    line.split(' ')
        .find_map(|part| part.strip_prefix(key)?.strip_prefix('='))
}

fn accept_all(_: &Plan) -> bool {
    false
}

#[test]
fn a_frame_file_runs_end_to_end_on_the_fake_backend() {
    let x = frames();
    let (stub, seen) = Stub::new(caps(&x), accept_all);
    let result = run(stub, &x, 3).unwrap();
    assert_eq!(result.driver, "stub");
    assert_eq!(result.outputs, [40]);
    assert_eq!(result.planes, [31, 32]);
    assert_eq!(result.iterations, 3);
    assert!(result.notes.is_empty(), "{:?}", result.notes);
    assert_eq!(result.frames.len(), 6);
    assert!(!seen.borrow().unknown_buffer);
    assert!(result
        .frames
        .iter()
        .all(|f| f.advise_stable && f.engine_stable));

    let liftoff = parse_liftoff(
        "\
frame 0 one liftoff verdict=accept placed=1/1 planes=0:31 composed=- apply_ns=1200 test_ns=800
frame 1 two liftoff verdict=accept placed=1/2 planes=0:31,1:- composed=1 apply_ns=2500 test_ns=1900
frame 2 three liftoff verdict=accept placed=2/3 planes=0:31,1:32,2:- composed=2 apply_ns=9 test_ns=7
frame 3 yuv liftoff verdict=reject:EINVAL placed=0/2 planes=0:-,1:- composed=0,1 apply_ns=5 test_ns=4
frame 4 invisible liftoff verdict=accept placed=1/1 planes=0:-,1:31 composed=- apply_ns=5 test_ns=4
frame 5 elsewhere skipped:unknown-output
done frames=6
",
    )
    .unwrap();
    let text = render(&header(true), &x, &result, Some(&liftoff)).unwrap();
    let v = |name: &str, key: &str| value(&text, name, key).map(str::to_string);
    let s = |text: &str| Some(text.to_string());

    // One layer, one plane: every planner agrees.
    assert_eq!(v("one", "advise"), s("accept"));
    assert_eq!(v("one", "advise_placed"), s("1/1"));
    assert_eq!(v("one", "advise_planes"), s("0:31"));
    assert_eq!(v("one", "advise_composed"), s("-"));
    assert_eq!(v("one", "advise_target"), s("-"));
    assert_eq!(v("one", "advise_checks"), s("1"));
    assert_eq!(v("one", "plan"), s("accept"));
    assert_eq!(v("one", "engine"), s("accept"));
    assert_eq!(v("one", "engine_planes"), s("0:31"));
    assert_eq!(v("one", "liftoff"), s("accept"));
    assert_eq!(v("one", "liftoff_apply_ns"), s("1200"));
    assert_eq!(v("one", "liftoff_test_ns"), s("800"));
    assert_eq!(v("one", "class"), s("same-split"));

    // Two layers on two planes; the driver's line left one to composition.
    assert_eq!(v("two", "advise_placed"), s("2/2"));
    assert_eq!(v("two", "advise_planes"), s("0:31,1:32"));
    assert_eq!(v("two", "engine_planes"), s("0:31,1:32"));
    assert_eq!(v("two", "liftoff_planes"), s("0:31,1:-"));
    assert_eq!(v("two", "liftoff_composed"), s("1"));
    assert_eq!(v("two", "class"), s("advise-more-planes"));

    // Three layers, two planes: the engine refuses, advise composes the two
    // lower layers into the target on the primary plane (the overlay has no
    // XR24 for the target) and keeps the top layer on the overlay.
    assert_eq!(v("three", "advise"), s("accept"));
    assert_eq!(v("three", "advise_placed"), s("1/3"));
    assert_eq!(v("three", "advise_planes"), s("0:-,1:-,2:32"));
    assert_eq!(v("three", "advise_composed"), s("0,1"));
    assert_eq!(v("three", "advise_target"), s("31"));
    assert_eq!(v("three", "advise_unmatched"), s("0"));
    assert!(v("three", "plan").unwrap().starts_with("reject:NoPlane"));
    assert!(v("three", "engine").unwrap().starts_with("reject:NoPlane"));
    assert_eq!(v("three", "engine_planes"), s("-"));
    assert_eq!(v("three", "class"), s("liftoff-more-planes"));

    // No plane takes NV12: the blocker is static, with the reason.
    assert_eq!(v("yuv", "advise"), s("accept"));
    assert_eq!(v("yuv", "advise_placed"), s("0/2"));
    assert_eq!(v("yuv", "advise_target"), s("31"));
    let blockers = v("yuv", "advise_blockers").unwrap();
    assert!(blockers.contains("1:Static(") && blockers.contains("FORMAT"));
    assert_eq!(v("yuv", "class"), s("verdict-disagree"));

    // The alpha-0 layer is left out; layer numbers stay those of the file.
    assert_eq!(v("invisible", "layers"), s("2"));
    assert_eq!(v("invisible", "alpha0"), s("0"));
    assert_eq!(v("invisible", "advise_placed"), s("1/1"));
    assert_eq!(v("invisible", "advise_planes"), s("1:31"));
    assert_eq!(v("invisible", "engine_planes"), s("1:31"));
    assert_eq!(v("invisible", "class"), s("same-split"));

    // An output the device does not have: not run on either side.
    assert_eq!(v("elsewhere", "skipped"), s("unknown-output"));
    assert_eq!(v("elsewhere", "advise"), None);
    assert_eq!(v("elsewhere", "engine"), None);
    assert_eq!(v("elsewhere", "liftoff"), s("skipped:unknown-output"));
    assert_eq!(v("elsewhere", "class"), s("not-compared(liftoff-skipped)"));

    // The composed candidates were checked as frames that hold the target.
    assert!(seen.borrow().composed_checks > 0);

    // Header, summary and end of the file.
    let header_lines: Vec<&str> = text.lines().take_while(|l| l.starts_with('#')).collect();
    for expected in [
        "# liftoff-crosscheck real 1",
        "# date: 2026-11-29",
        "# kernel: Linux 0.0.0-test aarch64",
        "# driver: stub",
        "# device: /dev/dri/card9",
        "# libliftoff: c4226a7 (v0.5.0), joined from the C driver's output",
        "# input: frames.xcheck",
        "# device-outputs: 40",
        "# device-planes: 31,32",
        "# iterations: 3",
    ] {
        assert!(header_lines.contains(&expected), "{expected}\n{text}");
    }
    assert!(text.contains("# timing: observed 2026-11-29; "));
    assert!(text.contains("median and p99 over 3 iterations"));
    assert!(text.contains("no hardware milestone is claimed"));
    assert!(text.contains(
        "# classes: advise-more-planes=1 liftoff-more-planes=1 not-compared(liftoff-skipped)=1 same-split=2 verdict-disagree=1\n"
    ));
    assert!(text.ends_with("done frames=6\n"));
    // One line per frame, each a single line of `key=value` words.
    let frame_lines: Vec<&str> = text.lines().filter(|l| l.starts_with("frame ")).collect();
    assert_eq!(frame_lines.len(), 6);
    for line in frame_lines {
        assert!(line.split(' ').skip(3).all(|part| part.contains('=')));
        assert!(line.contains(" class="));
    }
}

#[test]
fn without_a_driver_output_the_frames_are_not_compared() {
    let x = frames();
    let (stub, _) = Stub::new(caps(&x), accept_all);
    let result = run(stub, &x, 1).unwrap();
    let text = render(&header(false), &x, &result, None).unwrap();
    assert!(text.contains("# libliftoff: not run (pin c4226a7 (v0.5.0))"));
    assert_eq!(value(&text, "two", "liftoff"), Some("not-run"));
    assert_eq!(
        value(&text, "two", "class"),
        Some("not-compared(no-liftoff)")
    );
    assert!(text.starts_with("# liftoff-crosscheck real 1\n"));
    assert!(text.contains("\nframe 0 one "));
}

fn uses_overlay(plan: &Plan) -> bool {
    plan.assignments().iter().any(|a| a.plane.0 == 32)
}

#[test]
fn a_refusal_of_the_device_moves_layers_to_composition() {
    // The device refuses every request that uses the overlay, which the
    // capability data does not say.
    let x = frames();
    let (stub, seen) = Stub::new(caps(&x), uses_overlay);
    let result = run(stub, &x, 2).unwrap();
    let text = render(&header(false), &x, &result, None).unwrap();
    let v = |name: &str, key: &str| value(&text, name, key).unwrap().to_string();

    // The static plan accepts; the engine's validate is refused by the device.
    assert_eq!(v("two", "plan"), "accept");
    assert!(v("two", "engine").starts_with("reject:BackendRejected"));
    assert_eq!(v("two", "engine_refusals"), "EINVAL");
    // advise falls back to both layers in the target on the primary plane.
    assert_eq!(v("two", "advise"), "accept");
    assert_eq!(v("two", "advise_placed"), "0/2");
    assert_eq!(v("two", "advise_composed"), "0,1");
    assert_eq!(v("two", "advise_target"), "31");
    assert!(v("two", "advise_blockers").contains("Backend"));
    assert!(v("two", "advise_refusals").contains("EINVAL"));
    assert_eq!(v("two", "advise_stable"), "1");
    // One layer on the primary plane is untouched by the refusal.
    assert_eq!(v("one", "engine"), "accept");
    assert_eq!(v("one", "advise_refusals"), "-");
    let seen = seen.borrow();
    assert!(seen.composed_checks > 0 && !seen.unknown_buffer);
}

#[test]
fn a_buffer_the_device_cannot_make_skips_its_frames() {
    let x = frames();
    let (mut stub, seen) = Stub::new(caps(&x), accept_all);
    stub.unmakeable = vec![103];
    let result = run(stub, &x, 1).unwrap();
    assert_eq!(result.notes, ["buffer 103 not made: stub cannot make it"]);
    let text = render(&header(false), &x, &result, None).unwrap();
    assert!(text.contains("# note: buffer 103 not made: stub cannot make it\n"));
    assert_eq!(value(&text, "yuv", "skipped"), Some("buffer-103-not-made"));
    assert_eq!(value(&text, "yuv", "advise"), None);
    assert_eq!(value(&text, "two", "advise"), Some("accept"));
    assert!(!seen.borrow().unknown_buffer);

    // Without a composition target advise only plans the frame as it is.
    let (mut stub, _) = Stub::new(caps(&x), accept_all);
    stub.unmakeable = vec![0xFFFF_FF00];
    let result = run(stub, &x, 1).unwrap();
    assert_eq!(result.notes.len(), 1);
    assert!(result.notes[0].starts_with("output 40: no composition target"));
    let text = render(&header(false), &x, &result, None).unwrap();
    assert_eq!(value(&text, "two", "advise"), Some("accept"));
    assert_eq!(
        value(&text, "three", "advise"),
        Some("reject:no-direct-assignment")
    );
    assert_eq!(value(&text, "three", "advise_placed"), Some("0/3"));
    assert_eq!(value(&text, "three", "advise_target"), Some("-"));
}

#[test]
fn the_join_follows_the_drivers_index_base_and_checks_names() {
    let x = frames();
    let lines = |text: &str| parse_liftoff(text).unwrap();
    let zero = lines("frame 0 one skipped:x\nframe 2 three skipped:x\ndone frames=2\n");
    assert_eq!(index_base(&x.frames, &zero), Ok(0));
    let one = lines("frame 1 one skipped:x\nframe 3 three skipped:x\ndone frames=2\n");
    assert_eq!(index_base(&x.frames, &one), Ok(1));
    assert_eq!(index_base(&x.frames, &[]), Ok(0));
    let other = lines("frame 0 two skipped:x\nframe 2 three skipped:x\ndone frames=2\n");
    assert!(index_base(&x.frames, &other).is_err());
    let beyond = lines("frame 9 one skipped:x\ndone frames=1\n");
    assert!(index_base(&x.frames, &beyond).is_err());

    // With a driver that counts from 1 the result uses its indices, and a
    // frame the driver has no line for is not compared.
    let (stub, _) = Stub::new(caps(&x), accept_all);
    let result = run(stub, &x, 1).unwrap();
    let text = render(&header(true), &x, &result, Some(&one)).unwrap();
    assert!(text.contains("\nframe 1 one "));
    assert!(text.contains("\nframe 6 elsewhere "));
    assert_eq!(value(&text, "one", "liftoff"), Some("skipped:x"));
    assert_eq!(value(&text, "two", "liftoff"), Some("not-run"));
    assert_eq!(
        value(&text, "two", "class"),
        Some("not-compared(no-liftoff)")
    );
    assert!(render(&header(true), &x, &result, Some(&other)).is_err());
}

#[test]
fn reserved_buffer_ids_are_refused() {
    let mut x = frames();
    x.buffers[0].id = 0xFFFF_FF00;
    let (stub, _) = Stub::new(caps(&x), accept_all);
    assert!(run(stub, &x, 1).unwrap_err().contains("reserved"));
}

// ------------------------------------------------- per-plane scaling limits

/// One 200x100 output. Plane 31 primary, no scaling. Plane 32 overlay that
/// scales up to 2x, plane 33 overlay that scales up to 8x, plane 34 cursor
/// without a `scaling=`. Layer 1 is 4x enlarged, layer 2 is 2x enlarged.
const SCALING: &str = "\
xcheck 1
origin synthetic 2026-12-14 per-plane scaling host test, imitates no device
profile generic
output 40 200 100 60000
plane 31 kind=primary outputs=0x1 zpos=fixed:0 alpha=0 blend=opaque,premul transforms=normal scaling=none max_source=none full_output=0
  format XR24 0x0
plane 32 kind=overlay outputs=0x1 zpos=fixed:1 alpha=1 blend=opaque,premul transforms=normal scaling=up:0x20000/down:0x10000 max_source=none full_output=0
  format AR24 0x0
plane 33 kind=overlay outputs=0x1 zpos=fixed:2 alpha=1 blend=opaque,premul transforms=normal scaling=up:0x80000/down:0x10000 max_source=none full_output=0
  format AR24 0x0
plane 34 kind=cursor outputs=0x1 zpos=fixed:3 alpha=1 blend=opaque,premul transforms=normal scaling=none max_source=none full_output=0
  format AR24 0x0
buffer 100 200 100 XR24 0x0
buffer 101 16 16 AR24 0x0
buffer 102 16 16 AR24 0x0
frame four-times output=40
  layer buffer=100 src=0,0,200,100 dst=0,0,200,100 z=0 alpha=65535 blend=opaque transform=normal
  layer buffer=101 src=0,0,16,16 dst=10,10,64,64 z=1 alpha=65535 blend=premul transform=normal
end
frame two-times output=40
  layer buffer=100 src=0,0,200,100 dst=0,0,200,100 z=0 alpha=65535 blend=opaque transform=normal
  layer buffer=101 src=0,0,16,16 dst=10,10,32,32 z=1 alpha=65535 blend=premul transform=normal
  layer buffer=102 src=0,0,16,16 dst=100,10,32,32 z=2 alpha=65535 blend=premul transform=normal
end
";

fn planes_of(text: &str, name: &str) -> Vec<(usize, u32)> {
    value(text, name, "engine_planes")
        .unwrap_or("-")
        .split(',')
        .filter_map(|p| {
            let (layer, plane) = p.split_once(':')?;
            Some((layer.parse().ok()?, plane.parse().ok()?))
        })
        .collect()
}

fn run_scaling(text: &str, uniform: Option<ScaleLimits>) -> (String, XCheck) {
    let x = xcheck::read(text).unwrap();
    let (mut stub, _) = Stub::new(caps(&x), accept_all);
    stub.uniform = uniform;
    let result = run(stub, &x, 1).unwrap();
    (render(&header(false), &x, &result, None).unwrap(), x)
}

/// The device reports 8x for every plane, as `composition-drm` with one
/// limit does: the cursor plane must not be offered a scaled layer.
const EIGHT: ScaleLimits = ScaleLimits {
    max_upscale: 0x80000,
    max_downscale: 0x10000,
};

#[test]
fn a_cursor_plane_without_scaling_is_not_offered_a_scaled_layer() {
    let (text, _) = run_scaling(SCALING, Some(EIGHT));
    // Layer 1 (4x) goes to plane 33 (8x), never to 32 (2x) or the cursor 34.
    assert_eq!(value(&text, "four-times", "engine"), Some("accept"));
    assert_eq!(planes_of(&text, "four-times"), vec![(0, 31), (1, 33)]);

    // Without the file's limit on plane 33 the cursor would be the only
    // plane left that the device calls capable: take plane 33's away.
    let without = SCALING.replace("scaling=up:0x80000/down:0x10000", "scaling=none");
    let (text, _) = run_scaling(&without, Some(EIGHT));
    let planes = planes_of(&text, "four-times");
    assert!(
        planes.iter().all(|&(layer, _)| layer != 1),
        "scaled layer on {planes:?}"
    );
}

#[test]
fn planes_with_different_limits_get_their_own() {
    let (text, x) = run_scaling(SCALING, Some(EIGHT));
    // Both layers 2x: plane 32 (2x) and plane 33 (8x) each take one, the
    // cursor none, though the device said 8x everywhere.
    assert_eq!(value(&text, "two-times", "engine"), Some("accept"));
    let planes = planes_of(&text, "two-times");
    assert!(
        planes.contains(&(1, 32)) || planes.contains(&(1, 33)),
        "{planes:?}"
    );
    assert!(planes.iter().all(|&(_, plane)| plane != 34), "{planes:?}");
    assert_eq!(planes.len(), 3, "{planes:?}");

    // The capabilities the engine plans with carry each plane's own limits.
    let mut wrapped = PerPlane::new(Stub::new(caps(&x), accept_all).0, &x);
    let mut got = Capabilities::default();
    wrapped.capabilities(&mut got);
    let scaling = |id: u32| got.planes.iter().find(|p| p.id.0 == id).unwrap().scaling;
    assert_eq!(scaling(31), None);
    assert_eq!(
        scaling(32),
        Some(ScaleLimits {
            max_upscale: 0x20000,
            max_downscale: 0x10000
        })
    );
    assert_eq!(scaling(33), Some(EIGHT));
    assert_eq!(scaling(34), None);
}

#[test]
fn the_header_lists_the_limits_per_plane() {
    let x = xcheck::read(SCALING).unwrap();
    let word = options_word(&drm_options(&x), &x);
    assert_eq!(
        word,
        "profile=Generic scaling=31=none,32=up:0x20000/down:0x10000,33=up:0x80000/down:0x10000,34=none"
    );
    assert_eq!(drm_options(&x).scaling, None);
}

/// A `full_output=1` plane line reaches the capabilities `real` plans with
/// (the Armadillo-X2 trial lost it under `profile generic`, so scenes A and
/// C got an extra EINVAL candidate and the blocker read Backend/Combination
/// instead of FULL_OUTPUT).
const FULL_OUTPUT: &str = "\
xcheck 1
origin synthetic 2026-12-20 full_output host test, imitates no device
profile generic
output 40 200 100 60000
plane 31 kind=primary outputs=0x1 zpos=fixed:0 alpha=0 blend=opaque,premul transforms=normal scaling=none max_source=none full_output=1
  format XR24 0x0
plane 32 kind=overlay outputs=0x1 zpos=fixed:1 alpha=1 blend=opaque,premul transforms=normal scaling=none max_source=none full_output=0
  format AR24 0x0
buffer 100 200 100 XR24 0x0
frame one output=40
  layer buffer=100 src=0,0,200,100 dst=0,0,200,100 z=0 alpha=65535 blend=opaque transform=normal
end
";

#[test]
fn full_output_is_carried_from_the_plane_lines() {
    let x = xcheck::read(FULL_OUTPUT).unwrap();
    // The device reports no full-output planes, as `composition-drm` does.
    let mut device = caps(&x);
    for plane in device.planes.as_mut_slice() {
        plane.full_output_only = false;
    }
    let mut wrapped = PerPlane::new(Stub::new(device, accept_all).0, &x);
    let mut got = Capabilities::default();
    wrapped.capabilities(&mut got);
    let flag = |id: u32| {
        got.planes
            .iter()
            .find(|p| p.id.0 == id)
            .unwrap()
            .full_output_only
    };
    assert!(flag(31));
    assert!(!flag(32));

    // Dry path: a window on the full-output plane is blocked for that reason.
    let layer = composition_core::Layer::new(
        BufferId(100),
        composition_core::Rect {
            x: 0,
            y: 0,
            width: 50,
            height: 50,
        },
        composition_core::Rect {
            x: 10,
            y: 10,
            width: 50,
            height: 50,
        },
        0,
    );
    let info = BufferInfo {
        size: composition_core::Size {
            width: 200,
            height: 100,
        },
        format: composition_core::PixelFormat::fourcc(b"XR24"),
        modifier: composition_core::Modifier::LINEAR,
    };
    let output = got.outputs[0].id;
    let mut out = [composition_core::RejectReasons::NONE; 16];
    composition_core::explain_layer(&layer, &info, &got, output, &mut out).unwrap();
    let i = got.planes.iter().position(|p| p.id.0 == 31).unwrap();
    assert!(out[i].contains(composition_core::RejectReasons::FULL_OUTPUT));
}
