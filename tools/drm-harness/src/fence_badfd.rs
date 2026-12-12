//! F3b of `docs/fences/imx95-board-check-design.md` §4: bad `IN_FENCE_FD`
//! descriptors. A negative one, a closed one and one that is not a
//! `sync_file` must be refused by an atomic `TEST_ONLY` request, so frame A
//! stays. No real commit is made here; `-1` means "no fence" and is not a bad
//! case.

use std::io;
use std::os::fd::OwnedFd;

use drm::control::atomic::AtomicModeReq;
use drm::control::{
    from_u32, property, AtomicCommitFlags, Device as ControlDevice, RawResourceHandle,
};
use rustix::fs::{memfd_create, MemfdFlags};

/// The raw value of the negative case. `-1` is "no fence", so `-2`.
pub const NEGATIVE_VALUE: i64 = -2;

/// One `(object id, property id, raw value)` of a request.
pub type Triple = (u32, u32, u64);

/// A bad descriptor value and its label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BadFdCase {
    pub label: &'static str,
    pub raw_value: i64,
}

/// The cases: `negative`, `closed` (`closed_fd` must be a number that is
/// closed) and `not-sync-file` (its value is filled in by the caller from
/// [`not_sync_file_fd`]; here `-3` stands in until then, see
/// [`BadFdCase::with_value`]).
pub fn cases(closed_fd: i32) -> Vec<BadFdCase> {
    vec![
        BadFdCase {
            label: "negative",
            raw_value: NEGATIVE_VALUE,
        },
        BadFdCase {
            label: "closed",
            raw_value: i64::from(closed_fd),
        },
        BadFdCase {
            label: "not-sync-file",
            raw_value: -3,
        },
    ]
}

impl BadFdCase {
    /// The same case with another raw value.
    pub fn with_value(self, raw_value: i64) -> Self {
        Self { raw_value, ..self }
    }
}

/// A descriptor that is open but is not a `sync_file`: a memfd.
pub fn not_sync_file_fd() -> io::Result<OwnedFd> {
    Ok(memfd_create(
        "drm-harness-not-a-fence",
        MemfdFlags::CLOEXEC,
    )?)
}

/// The triples of the request: `base`, then `IN_FENCE_FD` of `plane` set to
/// `raw_value` (two's complement for a negative one).
pub fn request_triples(
    plane: u32,
    in_fence_prop: u32,
    raw_value: i64,
    base: &[Triple],
) -> Vec<Triple> {
    let mut triples = base.to_vec();
    triples.push((plane, in_fence_prop, raw_value as u64));
    triples
}

/// Builds the atomic request for a `TEST_ONLY` check; it is never committed
/// for real. Triples with a zero id are skipped.
pub fn test_only_request(
    plane: u32,
    in_fence_prop: u32,
    raw_value: i64,
    base: &[Triple],
) -> AtomicModeReq {
    let mut request = AtomicModeReq::new();
    for (object, prop, value) in request_triples(plane, in_fence_prop, raw_value, base) {
        if let (Some(object), Some(prop)) = (
            RawResourceHandle::new(object),
            from_u32::<property::Handle>(prop),
        ) {
            request.add_raw_property(object, prop, value);
        }
    }
    request
}

/// Runs `request` with `TEST_ONLY` (and `ALLOW_MODESET` if `modeset`).
pub fn test_only_check<D: ControlDevice>(
    card: &D,
    request: AtomicModeReq,
    modeset: bool,
) -> io::Result<()> {
    let mut flags = AtomicCommitFlags::TEST_ONLY;
    if modeset {
        flags |= AtomicCommitFlags::ALLOW_MODESET;
    }
    card.atomic_commit(flags, request)
}

/// What the kernel said to a `TEST_ONLY` request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Refused with this errno.
    Refused(i32),
    /// Accepted.
    Accepted,
}

pub const EBADF: i32 = 9;
pub const EINVAL: i32 = 22;

/// Classifies the result of a `TEST_ONLY` check.
pub fn classify(result: io::Result<()>) -> Outcome {
    match result {
        Ok(()) => Outcome::Accepted,
        Err(e) => Outcome::Refused(e.raw_os_error().unwrap_or(0)),
    }
}

impl Outcome {
    /// `EINVAL`, `EBADF`, or `errno N`; `accepted`.
    pub fn name(&self) -> String {
        match self {
            Outcome::Accepted => "accepted".to_string(),
            Outcome::Refused(EINVAL) => "EINVAL".to_string(),
            Outcome::Refused(EBADF) => "EBADF".to_string(),
            Outcome::Refused(n) => format!("errno {n}"),
        }
    }

    /// F3b expects a refusal.
    pub fn is_refused(&self) -> bool {
        matches!(self, Outcome::Refused(_))
    }
}
