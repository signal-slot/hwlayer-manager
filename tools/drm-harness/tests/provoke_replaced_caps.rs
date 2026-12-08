//! `--provoke replaced` and `--provoke caps-changed` on a host with no DRM
//! device: the harness's backend wrapper (`src/provoked_backend.rs`) driven
//! through the engine over `composition-fake`, with the trace written by
//! `composition-trace` and parsed back, plus option parsing and `--help`.
//!
//! Nothing here touches a display; no hardware result follows from it.

#![forbid(unsafe_code)]
#![allow(dead_code)]

#[path = "../src/provoked_backend.rs"]
mod provoked_backend;

use std::path::PathBuf;
use std::process::{Command, Output};

use composition_core::{
    BackendError, BlendMode, BufferId, BufferInfo, Capabilities, DisplayEvent, DropReason, Engine,
    Error, FormatModifier, Frame, Layer, Modifier, OutputCaps, OutputId, PixelFormat, PlaneCaps,
    PlaneId, PlaneKind, PresentError, Rect, Size, Zpos,
};
use composition_fake::FakeBackend;
use composition_trace::{parse_line, Event, LineTrace, Record};
use provoked_backend::{
    classify, commit_back_to_back, BackToBack, CapsOutcome, Provoked, ReplaceOutcome,
};

const OUT: OutputId = OutputId(0);
const FULL: Rect = Rect::new(0, 0, 640, 480);

type Sink = LineTrace<String, fn() -> u64>;
type TestEngine = Engine<Provoked<FakeBackend>, Sink>;

fn clock() -> u64 {
    0
}

fn caps(replace_pending: bool) -> Capabilities {
    let mut caps = Capabilities::default();
    caps.outputs
        .push(OutputCaps {
            id: OUT,
            size: Size::new(640, 480),
            refresh_mhz: 60_000,
        })
        .unwrap();
    let mut plane = PlaneCaps {
        id: PlaneId(31),
        kind: PlaneKind::Primary,
        outputs: 1,
        zpos: Zpos::Fixed(0),
        blend_modes: BlendMode::Opaque.mask(),
        ..PlaneCaps::default()
    };
    plane
        .formats
        .push(FormatModifier::linear(PixelFormat::XRGB8888))
        .unwrap();
    caps.planes.push(plane).unwrap();
    caps.replace_pending = replace_pending;
    caps
}

/// An engine over the wrapped fake, whose own `replace_pending` is
/// `fake_replaces`, with buffers 1..=3 ready and a first frame latched (as
/// `two-planes` has one on screen when its hold ends).
fn engine(fake_replaces: bool) -> TestEngine {
    let backend = Provoked::new(FakeBackend::new(caps(fake_replaces)));
    let sink: Sink = LineTrace::new(String::new(), clock as fn() -> u64);
    let mut engine = Engine::new(backend).with_trace(sink);
    for id in 1..=3 {
        engine
            .register_buffer(
                BufferId(id),
                BufferInfo {
                    size: Size::new(640, 480),
                    format: PixelFormat::XRGB8888,
                    modifier: Modifier::LINEAR,
                },
            )
            .unwrap();
        engine.finish_write(BufferId(id)).unwrap();
    }
    let shown = engine.present(&frame_of(&layers(1))).unwrap();
    engine.backend_mut().vsync();
    assert!(drain(&mut engine).contains(&DisplayEvent::Presented {
        output: OUT,
        submission: shown
    }));
    engine
}

fn layers(buffer: u32) -> [Layer; 1] {
    [Layer::new(BufferId(buffer), FULL, FULL, 0)]
}

fn frame_of(layers: &[Layer]) -> Frame<'_> {
    Frame {
        output: OUT,
        layers,
    }
}

fn drain(engine: &mut TestEngine) -> Vec<DisplayEvent> {
    let mut events = Vec::new();
    while let Some(event) = engine.poll_event().unwrap() {
        events.push(event);
    }
    events
}

/// The trace lines written so far, parsed strictly.
fn parsed(engine: &TestEngine) -> Vec<Event> {
    engine
        .trace()
        .writer()
        .lines()
        .map(|line| match parse_line(line) {
            Ok(Some(Record::Event { event, .. })) => event,
            other => panic!("not an event line: {line:?}: {other:?}"),
        })
        .collect()
}

/// Two frames back to back (buffers 2, then 3), with vsyncs until the
/// backend holds nothing pending, every event read.
fn back_to_back(engine: &mut TestEngine) -> (BackToBack, Vec<DisplayEvent>) {
    let (a, b) = (layers(2), layers(3));
    let attempt = commit_back_to_back(engine, &frame_of(&a), &frame_of(&b)).unwrap();
    let mut events = drain(engine);
    engine.backend_mut().vsync();
    events.extend(drain(engine));
    (attempt, events)
}

// --- the wrapper itself ---

#[test]
fn with_its_switches_off_the_wrapper_is_the_backend() {
    let mut engine = engine(false);
    assert_eq!(*engine.capabilities(), caps(false));
    // Deref reaches the wrapped backend's own methods.
    assert_eq!(engine.backend().commit_count(), 1);
    assert_eq!(engine.backend().pending(OUT), None);
    // A commit while one is pending is refused by the engine, as without
    // the wrapper.
    engine.present(&frame_of(&layers(2))).unwrap();
    assert_eq!(
        engine.present(&frame_of(&layers(3))),
        Err(Error::Present(PresentError::Busy(OUT)))
    );
    assert!(!engine.backend().caps_change_sent());
    assert!(!parsed(&engine)
        .iter()
        .any(|e| matches!(e, Event::CapabilitiesChanged)));
}

#[test]
fn the_replace_claim_shows_after_a_probe_and_only_while_on() {
    let mut engine = engine(false);
    engine.backend_mut().set_replace_claim(true);
    assert!(!engine.capabilities().replace_pending, "not before a probe");
    engine.probe();
    assert!(engine.capabilities().replace_pending);
    let mut claimed = caps(false);
    claimed.replace_pending = true;
    assert_eq!(*engine.capabilities(), claimed, "nothing else changes");
    engine.backend_mut().set_replace_claim(false);
    engine.probe();
    assert_eq!(*engine.capabilities(), caps(false));
}

#[test]
fn back_to_back_leaves_the_claim_off() {
    let mut engine = engine(true);
    back_to_back(&mut engine);
    assert!(
        engine.capabilities().replace_pending,
        "the fake's own claim"
    );
    let mut engine = engine_without_claim_after_busy();
    assert!(!engine.capabilities().replace_pending);
    // And the engine refuses a commit over a pending one again by itself.
    engine.present(&frame_of(&layers(2))).unwrap();
    assert_eq!(
        engine.present(&frame_of(&layers(3))),
        Err(Error::Present(PresentError::Busy(OUT)))
    );
}

fn engine_without_claim_after_busy() -> TestEngine {
    let mut engine = engine(false);
    let (attempt, _) = back_to_back(&mut engine);
    assert_eq!(classify(&attempt, &[]), ReplaceOutcome::CommitBusy);
    engine
}

// --- `--provoke replaced` ---

/// A backend that refuses a commit over a pending one, as a DRM driver
/// answers a second nonblocking commit with EBUSY: `commit_err` busy.
#[test]
fn a_refusing_backend_gives_commit_err_busy_and_the_first_latches() {
    let mut engine = engine(false);
    let (attempt, events) = back_to_back(&mut engine);
    assert_eq!(
        attempt.second,
        Err(Error::Backend(BackendError::Busy)),
        "the second commit reached the backend"
    );
    let outcome = classify(&attempt, &events);
    assert_eq!(outcome, ReplaceOutcome::CommitBusy);
    assert_eq!(outcome.word(), "commit_err_busy");
    assert!(outcome.accepted());
    assert!(events.contains(&DisplayEvent::Presented {
        output: OUT,
        submission: attempt.first
    }));
    let trace = parsed(&engine);
    assert!(trace.iter().any(|e| matches!(
        e,
        Event::Commit {
            result: Err(Error::Backend(BackendError::Busy)),
            ..
        }
    )));
    assert!(!trace.iter().any(|e| matches!(e, Event::Dropped { .. })));
    let text = engine.trace().writer();
    assert!(text.contains("ev=commit") && text.contains("result=backend.busy"));
}

/// A backend that takes the second commit: the engine drops the first,
/// traced `dropped reason=replaced`.
#[test]
fn a_replacing_backend_gives_dropped_replaced() {
    let mut engine = engine(true);
    let (attempt, events) = back_to_back(&mut engine);
    let second = attempt.second.unwrap();
    let outcome = classify(&attempt, &events);
    assert_eq!(outcome, ReplaceOutcome::DroppedReplaced);
    assert_eq!(outcome.word(), "dropped_replaced");
    assert!(outcome.accepted());
    assert!(events.contains(&DisplayEvent::Dropped {
        output: OUT,
        submission: attempt.first
    }));
    assert!(events.contains(&DisplayEvent::Presented {
        output: OUT,
        submission: second
    }));
    let trace = parsed(&engine);
    assert!(trace.contains(&Event::Dropped {
        output: OUT,
        submission: attempt.first,
        reason: DropReason::Replaced,
    }));
    assert!(engine
        .trace()
        .writer()
        .lines()
        .any(|l| l.contains("ev=dropped") && l.contains("reason=replaced")));
}

/// The first frame latches while the second is being committed: nothing is
/// left to replace, and that is reported too.
#[test]
fn a_flip_between_the_commits_gives_first_latched() {
    let mut engine = engine(false);
    // The steps of `commit_back_to_back`, by hand, so that the fake's vsync
    // can land inside the second commit.
    let (a, b) = (layers(2), layers(3));
    engine.backend_mut().set_replace_claim(true);
    engine.probe();
    let plan_a = engine.validate(&frame_of(&a)).unwrap();
    let plan_b = engine.validate(&frame_of(&b)).unwrap();
    let first = engine.commit(&frame_of(&a), &plan_a).unwrap();
    engine.backend_mut().vsync_in_next_commit();
    let second = engine.commit(&frame_of(&b), &plan_b);
    engine.backend_mut().set_replace_claim(false);
    engine.probe();
    assert!(second.is_ok());
    let attempt = BackToBack { first, second };
    let mut events = drain(&mut engine);
    engine.backend_mut().vsync();
    events.extend(drain(&mut engine));
    let outcome = classify(&attempt, &events);
    assert_eq!(outcome, ReplaceOutcome::FirstLatched);
    assert!(outcome.accepted());
    assert!(!parsed(&engine)
        .iter()
        .any(|e| matches!(e, Event::Dropped { .. })));
}

/// Without the claim the engine refuses by itself: not an answer of the
/// backend, and not accepted.
#[test]
fn an_engine_refusal_is_reported_and_not_accepted() {
    let mut engine = engine(false);
    let first = engine.present(&frame_of(&layers(2))).unwrap();
    let second = engine.present(&frame_of(&layers(3)));
    let attempt = BackToBack { first, second };
    let outcome = classify(&attempt, &[]);
    assert_eq!(outcome, ReplaceOutcome::EngineBusy);
    assert!(!outcome.accepted());
    assert!(outcome.reason().contains("present.busy"));
}

#[test]
fn a_device_loss_between_is_other() {
    let mut engine = engine(true);
    let (a, b) = (layers(2), layers(3));
    let attempt = commit_back_to_back(&mut engine, &frame_of(&a), &frame_of(&b)).unwrap();
    engine.backend_mut().lose_device();
    let events = drain(&mut engine);
    // The first was dropped as replaced before the loss.
    assert_eq!(classify(&attempt, &events), ReplaceOutcome::DroppedReplaced);
    let lost_only = [DisplayEvent::DeviceLost];
    let outcome = classify(&attempt, &lost_only);
    assert_eq!(outcome.word(), "other");
    assert!(!outcome.accepted());
}

// --- `--provoke caps-changed` ---

#[test]
fn caps_changed_is_reported_once_through_the_capability_path() {
    let mut engine = engine(false);
    let before = *engine.capabilities();
    // A plan made before the change.
    let stale = engine.validate(&frame_of(&layers(2))).unwrap();
    assert!(engine.backend_mut().arm_caps_change());
    assert!(!engine.backend_mut().arm_caps_change(), "once per run");
    let events = drain(&mut engine);
    assert!(engine.backend().caps_change_sent());
    let outcome = CapsOutcome::new(&events, true);
    assert_eq!(outcome.seen, 1);
    // The engine read the capabilities again: earlier plans are stale.
    assert_eq!(
        engine.commit(&frame_of(&layers(2)), &stale),
        Err(Error::StalePlan)
    );
    // The content is the wrapped backend's, unchanged.
    assert_eq!(*engine.capabilities(), before);
    // A frame planned again latches.
    let again = engine.present(&frame_of(&layers(1))).unwrap();
    engine.backend_mut().vsync();
    assert!(drain(&mut engine).contains(&DisplayEvent::Presented {
        output: OUT,
        submission: again
    }));
    // Never again.
    assert!(!drain(&mut engine).contains(&DisplayEvent::CapabilitiesChanged));
    let trace = parsed(&engine);
    assert_eq!(
        trace
            .iter()
            .filter(|e| matches!(e, Event::CapabilitiesChanged))
            .count(),
        1
    );
    assert_eq!(
        engine
            .trace()
            .writer()
            .lines()
            .filter(|l| l.contains("ev=caps_changed"))
            .count(),
        1
    );
}

#[test]
fn caps_changed_comes_ahead_of_the_backends_own_events() {
    let mut engine = engine(false);
    let sub = engine.present(&frame_of(&layers(2))).unwrap();
    engine.backend_mut().vsync();
    engine.backend_mut().arm_caps_change();
    let events = drain(&mut engine);
    let caps_at = events
        .iter()
        .position(|e| *e == DisplayEvent::CapabilitiesChanged)
        .unwrap();
    let latch_at = events
        .iter()
        .position(|e| {
            *e == DisplayEvent::Presented {
                output: OUT,
                submission: sub,
            }
        })
        .unwrap();
    assert!(caps_at < latch_at, "{events:?}");
}

#[test]
fn caps_outcome_words() {
    let one = [DisplayEvent::CapabilitiesChanged];
    let two = [
        DisplayEvent::CapabilitiesChanged,
        DisplayEvent::CapabilitiesChanged,
    ];
    assert_eq!(CapsOutcome::new(&one, true).word(), "caps_changed_seen");
    assert_eq!(CapsOutcome::new(&[], true).word(), "caps_changed_not_seen");
    assert_eq!(
        CapsOutcome::new(&one, false).word(),
        "caps_changed_no_relatch"
    );
    assert_eq!(CapsOutcome::new(&two, true).word(), "caps_changed_repeated");
    assert!(CapsOutcome::new(&one, true).accepted());
    for o in [
        CapsOutcome::new(&[], true),
        CapsOutcome::new(&one, false),
        CapsOutcome::new(&two, true),
    ] {
        assert!(!o.accepted());
        assert!(o.reason().contains("harness-injected, not DRM-originated"));
    }
}

// --- the command line ---

fn missing_device() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("provoke-replaced-caps-no-such-card")
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_drm-harness"))
        .args(args)
        .output()
        .expect("run the harness")
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn help_lists_both_values() {
    let out = run(&["--help"]);
    assert_eq!(out.status.code(), Some(0));
    let help = String::from_utf8_lossy(&out.stdout);
    for value in ["replaced", "caps-changed"] {
        assert!(
            help.lines()
                .any(|l| l.trim_start().starts_with(&format!("{value} "))),
            "{value} missing from --help:\n{help}"
        );
    }
    assert!(help.contains("harness-injected"));
    assert!(help.contains("dropped_replaced") && help.contains("commit_err_busy"));
}

#[test]
fn both_values_are_accepted_for_two_planes_and_fail_only_on_the_device() {
    let device = missing_device();
    assert!(!device.exists());
    for value in ["replaced", "caps-changed"] {
        let out = run(&[
            "--device",
            device.to_str().unwrap(),
            "--seconds",
            "1",
            "--provoke",
            value,
            "two-planes",
        ]);
        let all = text(&out);
        assert_eq!(out.status.code(), Some(1), "{all}");
        assert!(!all.contains("is for the two-planes"), "{all}");
        assert!(all.contains("VERDICT two-planes FAIL"), "{all}");
        assert!(all.contains("No such file or directory"), "{all}");
        assert!(!all.contains("panicked"), "{all}");
    }
}

#[test]
fn other_scenarios_are_rejected_with_a_clear_message() {
    for value in ["replaced", "caps-changed"] {
        for scenario in ["revoke", "recovery", "modeset", "rotate"] {
            let out = run(&["--provoke", value, scenario]);
            let err = String::from_utf8_lossy(&out.stderr).into_owned();
            assert_eq!(out.status.code(), Some(2), "{value} {scenario}: {err}");
            assert!(
                err.contains(&format!(
                    "--provoke {value} is for the two-planes scenario, not {scenario}"
                )),
                "{err}"
            );
        }
    }
}

#[test]
fn an_unknown_trigger_names_all_four() {
    let out = run(&["--provoke", "caps_changed", "two-planes"]);
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(2), "{err}");
    for value in ["latch-timeout", "pending-loss", "replaced", "caps-changed"] {
        assert!(err.contains(value), "{err}");
    }
}
