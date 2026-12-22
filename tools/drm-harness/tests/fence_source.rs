//! Fence-source decision rule on literal inputs. Host tests only: no device,
//! /proc or debugfs is read.

#[path = "../src/fence_source.rs"]
#[allow(dead_code)]
mod fence_source;

use std::io;
use std::os::fd::OwnedFd;

use fence_source::{
    choose, debugfs_mounted, source_line, writeback_line, Choice, FenceSource, NodeState, Requested,
};

const WITH_DEBUGFS: &str = "sysfs /sys sysfs rw,nosuid 0 0\n\
debugfs /sys/kernel/debug debugfs rw,nosuid,nodev,noexec,relatime 0 0\n\
tmpfs /run tmpfs rw 0 0\n";
const WITHOUT_DEBUGFS: &str = "sysfs /sys sysfs rw,nosuid 0 0\n\
proc /proc proc rw 0 0\n\
tracefs /sys/kernel/tracing tracefs rw 0 0\n";
const ELSEWHERE: &str = "debugfs /mnt/dbg debugfs rw 0 0\n\
none /sys/kernel/debug tmpfs rw 0 0\n";

#[test]
fn parse_values() {
    assert_eq!(Requested::parse("auto"), Ok(Requested::Auto));
    assert_eq!(Requested::parse("sw_sync"), Ok(Requested::SwSync));
    assert_eq!(Requested::parse("vgem"), Ok(Requested::Vgem));
    assert_eq!(Requested::parse("none"), Ok(Requested::None));
    assert_eq!(Requested::parse("kbase-kcpu"), Ok(Requested::KbaseKcpu));
    assert_eq!(Requested::parse("pvr-sw"), Ok(Requested::PvrSw));
    assert_eq!(Requested::parse("galcore"), Ok(Requested::Galcore));
    for bad in ["", "Auto", "swsync", "writeback"] {
        assert!(Requested::parse(bad)
            .unwrap_err()
            .contains("--fence-source"));
    }
}

#[test]
fn mounts() {
    assert!(debugfs_mounted(WITH_DEBUGFS));
    assert!(!debugfs_mounted(WITHOUT_DEBUGFS));
    assert!(!debugfs_mounted(ELSEWHERE));
    assert!(!debugfs_mounted(""));
}

fn reason(c: Choice) -> String {
    match c {
        Choice::None { reason } => reason,
        Choice::SwSync
        | Choice::Vgem
        | Choice::Panthor
        | Choice::V3d
        | Choice::KbaseKcpu
        | Choice::PvrSw
        | Choice::Galcore => {
            panic!("expected none")
        }
    }
}

#[test]
fn choose_branches() {
    for r in [Requested::Auto, Requested::SwSync] {
        assert_eq!(choose(r, true, NodeState::Opened), Choice::SwSync);
        assert_eq!(
            reason(choose(r, false, NodeState::Opened)),
            "debugfs-not-mounted"
        );
        assert_eq!(reason(choose(r, true, NodeState::Missing)), "node-missing");
        assert_eq!(
            reason(choose(
                r,
                true,
                NodeState::OpenError(io::ErrorKind::NotFound)
            )),
            "node-missing"
        );
        assert_eq!(
            reason(choose(
                r,
                true,
                NodeState::OpenError(io::ErrorKind::PermissionDenied)
            )),
            "permission-denied"
        );
        assert_eq!(
            reason(choose(
                r,
                true,
                NodeState::OpenError(io::ErrorKind::InvalidInput)
            )),
            "open-failed-invalidinput"
        );
    }
    for mounted in [true, false] {
        assert_eq!(
            reason(choose(Requested::None, mounted, NodeState::Opened)),
            "not-requested"
        );
    }
}

#[test]
fn lines() {
    assert_eq!(
        source_line(&Choice::SwSync),
        "FENCE-SOURCE sw_sync reason=opened"
    );
    let c = choose(Requested::Auto, false, NodeState::Missing);
    assert_eq!(
        source_line(&c),
        "FENCE-SOURCE none reason=debugfs-not-mounted"
    );
    assert_eq!(writeback_line(true), "FENCE-WRITEBACK present (not used)");
    assert_eq!(writeback_line(false), "FENCE-WRITEBACK absent (not used)");
}

#[derive(Default)]
struct Fake {
    calls: Vec<String>,
}

impl FenceSource for Fake {
    fn create(&mut self, point: u32) -> io::Result<OwnedFd> {
        self.calls.push(format!("create {point}"));
        Ok(OwnedFd::from(std::fs::File::open("/dev/null")?))
    }
    fn signal_to(&mut self, point: u32) -> io::Result<()> {
        self.calls.push(format!("signal_to {point}"));
        Ok(())
    }
    fn signal_all(&mut self) -> io::Result<()> {
        self.calls.push("signal_all".into());
        Ok(())
    }
}

#[test]
fn fake_records_calls() {
    let mut f = Fake::default();
    let src: &mut dyn FenceSource = &mut f;
    src.create(1).unwrap();
    src.signal_to(1).unwrap();
    src.signal_all().unwrap();
    assert_eq!(f.calls, ["create 1", "signal_to 1", "signal_all"]);
}

#[test]
fn pvr_sw_is_by_name_only_and_gives_its_reasons() {
    use fence_source::{choose_pvr_sw, PvrSwState};
    // Never picked by the sw_sync rule, whatever it sees.
    for r in [Requested::Auto, Requested::SwSync, Requested::PvrSw] {
        for node in [NodeState::Opened, NodeState::Missing] {
            assert_ne!(choose(r, true, node), Choice::PvrSw);
        }
    }
    assert_eq!(
        reason(choose(Requested::PvrSw, true, NodeState::Opened)),
        "pvr-sw-not-tried"
    );
    assert_eq!(choose_pvr_sw(PvrSwState::Opened), Choice::PvrSw);
    assert_eq!(
        source_line(&Choice::PvrSw),
        "FENCE-SOURCE pvr-sw reason=opened"
    );
    assert_eq!(
        reason(choose_pvr_sw(PvrSwState::NotPresent)),
        "pvr-sw-not-present"
    );
    assert_eq!(
        reason(choose_pvr_sw(PvrSwState::NoNativeSync)),
        "pvr-sw-no-native-sync"
    );
    assert_eq!(
        reason(choose_pvr_sw(PvrSwState::OpenError(
            io::ErrorKind::PermissionDenied
        ))),
        "pvr-sw-permission-denied"
    );
    assert_eq!(
        reason(choose_pvr_sw(PvrSwState::SelfTestFailed("status"))),
        "pvr-sw-self-test-failed-status"
    );
}

#[test]
fn galcore_is_by_name_only_and_gives_its_reasons() {
    use composition_fd::galcore::Step;
    use fence_source::{choose_galcore, GalcoreState};
    // Never picked by the sw_sync rule, whatever it sees.
    for r in [Requested::Auto, Requested::SwSync, Requested::Galcore] {
        for node in [NodeState::Opened, NodeState::Missing] {
            assert_ne!(choose(r, true, node), Choice::Galcore);
        }
    }
    assert_eq!(
        reason(choose(Requested::Galcore, true, NodeState::Opened)),
        "galcore-not-tried"
    );
    assert_eq!(choose_galcore(GalcoreState::Opened), Choice::Galcore);
    assert_eq!(
        source_line(&Choice::Galcore),
        "FENCE-SOURCE galcore reason=opened"
    );
    for (state, want) in [
        (GalcoreState::NotPresent, "galcore-not-present"),
        (
            GalcoreState::OpenError(io::ErrorKind::PermissionDenied),
            "galcore-permission-denied",
        ),
        (
            GalcoreState::OpenError(io::ErrorKind::Other),
            "galcore-open-failed-other",
        ),
        (GalcoreState::AbiUnknown, "galcore-abi-unknown"),
        (GalcoreState::NoNativeFence, "galcore-no-native-fence"),
        (
            GalcoreState::SetupFailed(Step::Signal),
            "galcore-setup-failed-signal",
        ),
        (
            GalcoreState::SelfTestFailed("hold"),
            "galcore-self-test-failed-hold",
        ),
    ] {
        assert_eq!(reason(choose_galcore(state)), want);
    }
}
