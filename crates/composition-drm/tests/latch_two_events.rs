//! Which submission `DrmBackend` reports `Latched` for when a second commit
//! follows one whose page-flip event it has not read yet.
//!
//! `docs/composition-drm-latch-path.md` sections 4 and 6 describe the path:
//! `DrmBackend::commit` keeps **one** `pending` submission per output and
//! overwrites it on every accepted commit, and `read_events` hands every
//! page-flip event of the CRTC to whatever `pending` holds at that moment
//! (the event carries no submission tag). These tests pin that behaviour.
//!
//! Seams. A `DrmBackend` needs a real DRM descriptor: `from_fd` sets client
//! capabilities and discovers the resources with KMS ioctls, and the helpers
//! in `tests/common` only load recorded capabilities, which the backend
//! cannot be built from. There is no mock card. So, like `tests/vkms.rs` and
//! `tests/lost_master.rs`, these tests need root and a `vkms` device and are
//! ignored by default; on the host `cargo test` only compiles them. Do not
//! load vkms on a desktop machine; use a throwaway VM (a copy of
//! `scripts/vkms-vm-test.sh` that also runs this binary with `--ignored`).
//!
//! They call `DisplayBackend::commit` on the backend directly, not
//! `Engine::commit`: with `replace_pending == false` (every profile today) the
//! engine stops a second commit before the kernel (`PresentError::Busy`), and
//! the question here is what the backend does once the kernel is asked.
//!
//! How case (c) is reached on vkms. vkms refuses a nonblocking commit with
//! `EBUSY` while the previous one has not flipped, which is case (b). Case
//! (c) needs the kernel to accept B while the backend still holds A as
//! pending. That happens when A has flipped in the kernel but A's event is
//! still unread in the descriptor: the backend only reads events from
//! `poll_event`, never in `commit`. From the backend's side the state is the
//! one section 4 describes (A pending, B accepted, then two events, A's
//! first); on the kernel's side A was already done, unlike a kernel that
//! accepts B while A is still in flight. The attribution code path is the
//! same one.
//!
//! vkms is a virtual device: nothing here is a hardware result or says
//! anything about a SoC.

use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use composition_core::{
    BackendError, BackendEvent, BufferId, BufferInfo, DisplayBackend, Engine, Frame, Layer,
    Modifier, OutputId, PixelFormat, Rect, Size, SubmissionId,
};
use composition_drm::{DrmBackend, DrmFailure, DrmOptions, Operation};

/// The tests share one device and one DRM master role.
static DEVICE: Mutex<()> = Mutex::new(());

const EBUSY: i32 = 16;

const SETTLE: SubmissionId = SubmissionId(100);
const A: SubmissionId = SubmissionId(101);
const B: SubmissionId = SubmissionId(102);

struct Vkms {
    _guard: MutexGuard<'static, ()>,
    path: String,
}

fn vkms() -> Vkms {
    let guard = DEVICE.lock().unwrap_or_else(|e| e.into_inner());
    for index in 0..16 {
        let path = format!("/dev/dri/card{index}");
        // Decide from sysfs, without opening anything that is not vkms.
        let is_vkms = std::fs::read_link(format!("/sys/class/drm/card{index}/device/driver"))
            .is_ok_and(|target| target.file_name().is_some_and(|name| name == "vkms"))
            || std::fs::canonicalize(format!("/sys/class/drm/card{index}/device"))
                .is_ok_and(|p| p.ends_with("vkms"));
        if is_vkms {
            return Vkms {
                _guard: guard,
                path,
            };
        }
    }
    panic!("no vkms device; run these tests in a throwaway VM that has one");
}

fn solid(engine: &mut Engine<DrmBackend>, id: u32, size: Size, colour: u32) -> BufferId {
    let id = BufferId(id);
    let info = BufferInfo {
        size,
        format: PixelFormat::XRGB8888,
        modifier: Modifier::LINEAR,
    };
    engine.backend_mut().create_dumb_buffer(id, info).unwrap();
    engine.register_buffer(id, info).unwrap();
    engine
        .backend_mut()
        .draw_dumb_buffer(id, |pixels, _pitch| {
            for pixel in pixels.chunks_exact_mut(4) {
                pixel.copy_from_slice(&colour.to_le_bytes());
            }
        })
        .unwrap();
    engine.finish_write(id).unwrap();
    id
}

/// Every backend event queued now, without waiting.
fn drain(backend: &mut DrmBackend) -> Vec<BackendEvent> {
    std::iter::from_fn(|| backend.poll_event()).collect()
}

/// Submissions reported `Latched` until `want` have arrived or `wait` passes.
fn latched(backend: &mut DrmBackend, want: usize, wait: Duration) -> Vec<SubmissionId> {
    let deadline = Instant::now() + wait;
    let mut seen = Vec::new();
    loop {
        for event in drain(backend) {
            match event {
                BackendEvent::Latched { submission, .. } => seen.push(submission),
                other => panic!("unexpected backend event {other:?}"),
            }
        }
        if seen.len() >= want || Instant::now() >= deadline {
            return seen;
        }
        backend
            .wait_for_events(Some(Duration::from_millis(20)))
            .unwrap();
    }
}

/// A backend whose first frame (the blocking modeset commit) has latched,
/// with three full-screen buffers to flip between.
struct Rig {
    _vkms: Vkms,
    engine: Engine<DrmBackend>,
    out: OutputId,
    size: Size,
    buffers: [BufferId; 3],
}

fn rig() -> Rig {
    let vkms = vkms();
    let backend = DrmBackend::open(&vkms.path, DrmOptions::default()).expect("open vkms");
    assert_eq!(backend.driver_name().unwrap(), "vkms");
    let mut engine = Engine::new(backend);
    let out = engine.capabilities().outputs[0].id;
    let size = engine.capabilities().outputs[0].size;
    let buffers = [
        solid(&mut engine, 1, size, 0xFFFF_0000),
        solid(&mut engine, 2, size, 0xFF00_FF00),
        solid(&mut engine, 3, size, 0xFF00_00FF),
    ];
    let mut rig = Rig {
        _vkms: vkms,
        engine,
        out,
        size,
        buffers,
    };
    rig.commit(SETTLE, 0).expect("first (modeset) commit");
    assert_eq!(
        latched(rig.backend(), 1, Duration::from_secs(2)),
        [SETTLE],
        "the modeset commit latches as itself"
    );
    rig.backend().take_failures().for_each(drop);
    rig.backend().take_latches().for_each(drop);
    rig
}

impl Rig {
    /// `DisplayBackend::commit` on the backend: no engine bookkeeping, so no
    /// `PresentError::Busy` before the kernel is asked.
    fn commit(&mut self, submission: SubmissionId, buffer: usize) -> Result<(), BackendError> {
        let whole = Rect::new(0, 0, self.size.width, self.size.height);
        let layers = [Layer::new(self.buffers[buffer], whole, whole, 0)];
        let frame = Frame {
            output: self.out,
            layers: &layers,
        };
        let plan = self.engine.validate(&frame).expect("TEST_ONLY check");
        self.engine.backend_mut().commit(submission, &frame, &plan)
    }

    fn backend(&mut self) -> &mut DrmBackend {
        self.engine.backend_mut()
    }

    fn pending(&mut self) -> Option<SubmissionId> {
        let out = self.out;
        self.backend().pending_latch(out).map(|(s, _)| s)
    }

    /// Waits until the descriptor has an event to read, without reading it.
    fn wait_readable(&mut self) {
        assert!(
            self.backend()
                .wait_for_events(Some(Duration::from_millis(500)))
                .unwrap(),
            "no page-flip event became readable"
        );
    }
}

/// (a) A, then its event: `Latched` for A, nothing left pending, no further
/// event.
#[test]
#[ignore = "needs root and vkms"]
fn a_commit_and_its_event_latch_that_commit() {
    let mut rig = rig();
    rig.commit(A, 1).expect("commit A");
    assert_eq!(rig.pending(), Some(A));

    assert_eq!(latched(rig.backend(), 1, Duration::from_secs(2)), [A]);
    assert_eq!(rig.pending(), None);
    let latches: Vec<_> = rig.backend().take_latches().collect();
    assert_eq!(latches.len(), 1);
    assert_eq!(latches[0].submission, A);
    assert!(
        latched(rig.backend(), 1, Duration::from_millis(200)).is_empty(),
        "one commit, one Latched"
    );
}

/// (b) A, then B at once, which vkms refuses with `EBUSY` because A has not
/// flipped: B is `BackendError::Busy` with `Refused { Commit, EBUSY }` logged,
/// A stays pending and is the submission that latches. B never latches.
#[test]
#[ignore = "needs root and vkms"]
fn a_second_commit_refused_with_ebusy_is_busy_and_the_first_latches() {
    let mut rig = rig();
    rig.commit(A, 1).expect("commit A");
    let b = rig.commit(B, 2);
    println!("(b) B right after A: {b:?}");
    assert_eq!(
        b,
        Err(BackendError::Busy),
        "vkms refuses B while A is in flight"
    );
    let failures: Vec<_> = rig.backend().take_failures().collect();
    assert!(
        failures.iter().any(|f| matches!(
            f,
            DrmFailure::Refused {
                operation: Operation::Commit,
                errno: EBUSY,
                ..
            }
        )),
        "the raw EBUSY is in the failure log: {failures:?}"
    );
    assert_eq!(rig.pending(), Some(A), "a refused B leaves A pending");
    assert!(!rig.backend().is_lost());

    assert_eq!(
        latched(rig.backend(), 2, Duration::from_millis(500)),
        [A],
        "A latches as itself; B was never committed"
    );
    assert_eq!(rig.pending(), None);
}

/// (c) A and B both accepted, two page-flip events, A's first.
///
/// FINDING (`docs/composition-drm-latch-path.md` section 4, and section 6 on
/// why a profile cannot set `replace_pending` until this is decided): the
/// backend reports A's event as `Latched` for **B**. `DrmBackend::commit`
/// overwrote the single `pending` slot with B, so `read_events` gives the
/// first event (A's flip, by its vblank sequence) to B, then finds `pending`
/// empty and ignores B's own event. A is never reported latched, and B is
/// reported one flip before the kernel's B event. This test pins that as
/// today's behaviour; if `DrmBackend` is changed to key events to
/// submissions, these assertions are the ones to revisit.
#[test]
#[ignore = "needs root and vkms"]
fn two_accepted_commits_and_two_events_report_the_first_event_as_latched_for_b() {
    let mut rig = rig();
    rig.commit(A, 1).expect("commit A");
    // A flips in the kernel; its event waits in the descriptor, unread.
    rig.wait_readable();
    assert_eq!(rig.pending(), Some(A), "the backend has not read A's event");

    let b = rig.commit(B, 2);
    println!("(c) B with A's event unread: {b:?}");
    assert_eq!(b, Ok(()), "vkms accepts B once A has flipped");
    assert_eq!(rig.pending(), Some(B), "B overwrote the pending slot");

    // First event: A's.
    let first = drain(rig.backend());
    let latches: Vec<_> = rig.backend().take_latches().collect();
    println!("(c) first event: {first:?}, {latches:?}");
    assert_eq!(
        first,
        [BackendEvent::Latched {
            output: rig.out,
            submission: B
        }],
        "A's event is reported as Latched for B"
    );
    assert_eq!(latches.len(), 1);
    let a_sequence = latches[0].sequence;
    assert_eq!(rig.pending(), None);

    // Second event: B's, which the backend reads and drops.
    rig.wait_readable();
    let second = drain(rig.backend());
    let more: Vec<_> = rig.backend().take_latches().collect();
    println!("(c) second event: {second:?}, {more:?}");
    assert!(second.is_empty(), "B's own event finds nothing pending");
    assert!(more.is_empty());
    assert!(
        !rig.backend()
            .wait_for_events(Some(Duration::from_millis(100)))
            .unwrap(),
        "B's event was read (and ignored), not left in the descriptor"
    );
    assert!(rig.backend().take_failures().next().is_none());

    // The next commit latches as itself, at a later vblank than A's event.
    rig.commit(SubmissionId(103), 0).expect("commit C");
    assert_eq!(
        latched(rig.backend(), 1, Duration::from_secs(2)),
        [SubmissionId(103)]
    );
    let c = rig.backend().take_latches().next().unwrap();
    assert!(
        c.sequence > a_sequence.wrapping_add(1),
        "C's vblank {} comes after A's {a_sequence} and B's",
        c.sequence
    );
    println!(
        "VERDICT latch_two_events: (c) A's flip (vblank {a_sequence}) reported as Latched for B; \
         B's flip ignored; A never reported"
    );
}
