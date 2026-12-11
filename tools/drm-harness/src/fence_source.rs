//! Fence-source decision rule (docs/fences/imx95-board-check-design.md §3,
//! narrowed by plan #413). Pure: device and filesystem access come in as
//! arguments. A writeback connector is reported for information only and is
//! never used as a source.

use std::io;
use std::os::fd::OwnedFd;

/// What `--fence-source` asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Requested {
    Auto,
    SwSync,
    None,
}

impl Requested {
    /// Parses the `--fence-source` value; anything else is a usage error.
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "auto" => Ok(Self::Auto),
            "sw_sync" => Ok(Self::SwSync),
            "none" => Ok(Self::None),
            other => Err(format!(
                "--fence-source: expected auto, sw_sync or none, got '{other}'"
            )),
        }
    }
}

/// True when `/proc/mounts` text lists a `debugfs` mount at /sys/kernel/debug.
pub fn debugfs_mounted(proc_mounts: &str) -> bool {
    proc_mounts.lines().any(|line| {
        let mut fields = line.split_whitespace();
        let _source = fields.next();
        let target = fields.next();
        let fstype = fields.next();
        target == Some("/sys/kernel/debug") && fstype == Some("debugfs")
    })
}

/// Result of trying to open `/sys/kernel/debug/sync/sw_sync`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeState {
    Missing,
    Opened,
    OpenError(io::ErrorKind),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    SwSync,
    None { reason: String },
}

fn none(reason: impl Into<String>) -> Choice {
    Choice::None {
        reason: reason.into(),
    }
}

/// Picks the source. No mount or configuration change is ever implied: an
/// unavailable sw_sync gives `None` with the reason, also when explicitly
/// requested.
pub fn choose(requested: Requested, debugfs_mounted: bool, node: NodeState) -> Choice {
    if requested == Requested::None {
        return none("not-requested");
    }
    if !debugfs_mounted {
        return none("debugfs-not-mounted");
    }
    match node {
        NodeState::Opened => Choice::SwSync,
        NodeState::Missing | NodeState::OpenError(io::ErrorKind::NotFound) => none("node-missing"),
        NodeState::OpenError(io::ErrorKind::PermissionDenied) => none("permission-denied"),
        NodeState::OpenError(kind) => none(format!(
            "open-failed-{}",
            format!("{kind:?}").to_lowercase()
        )),
    }
}

pub fn source_line(choice: &Choice) -> String {
    match choice {
        Choice::SwSync => "FENCE-SOURCE sw_sync reason=opened".to_string(),
        Choice::None { reason } => format!("FENCE-SOURCE none reason={reason}"),
    }
}

pub fn writeback_line(present: bool) -> String {
    let word = if present { "present" } else { "absent" };
    format!("FENCE-WRITEBACK {word} (not used)")
}

/// A fence source the harness controls. Exists so that every fence can be
/// signalled before exit.
pub trait FenceSource {
    /// Creates a fence that signals when the timeline reaches `point`.
    fn create(&mut self, point: u32) -> io::Result<OwnedFd>;
    /// Advances the timeline to `point`.
    fn signal_to(&mut self, point: u32) -> io::Result<()>;
    /// Signals every fence created so far.
    fn signal_all(&mut self) -> io::Result<()>;
}
