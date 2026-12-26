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

// --- galcore-abi-probe on fake galcore builds ---

mod abi_probe {
    use super::fence_source::{
        galcore_scan_inference, galcore_scan_sizes, galcore_size_runs, run_galcore_abi_probe,
        GalcoreAbiProbe, GalcoreProbeChecks,
    };
    use composition_fd::galcore::{
        Ioctl, HAL_USER_SIGNAL, HAL_VERSION, HARDWARE_3D, HARDWARE_3D2D, USER_SIGNAL_CREATE,
        USER_SIGNAL_DESTROY,
    };
    use std::cell::RefCell;
    use std::io;
    use std::path::PathBuf;

    const EINVAL: i32 = 22;
    const ENOTTY: i32 = 25;

    fn get(buf: &[u8], at: usize) -> u32 {
        u32::from_ne_bytes(buf[at..at + 4].try_into().unwrap())
    }
    fn put(buf: &mut [u8], at: usize, v: u32) {
        buf[at..at + 4].copy_from_slice(&v.to_ne_bytes());
    }

    /// A fake galcore build with its own hard-coded layout: the ST rule
    /// (refuses every size but 376, before dispatch) or the NXP rule
    /// (accepts any size up to 384). It panics on any command but
    /// `VERSION` and `USER_SIGNAL` `CREATE`/`DESTROY`.
    struct Build {
        st: bool,
        version: [u32; 4],
        hw_types: Vec<u32>,
        /// `USER_SIGNAL` with a type not in `hw_types` returns 0 and
        /// writes nothing (the silent early returns of
        /// `gckDEVICE_Dispatch`) instead of status -13.
        silent_reject: bool,
        fail_destroy: bool,
        /// The refused call (1-based) after which later `VERSION` replies
        /// fail (a side effect of a refusal); `None`: no side effect.
        taint_after_refusal: Option<usize>,
        refusals: RefCell<usize>,
        next_id: RefCell<u32>,
        live: RefCell<Vec<u32>>,
        /// Every call: its size and whether it was dispatched.
        calls: RefCell<Vec<(usize, bool)>>,
        /// Dispatched `USER_SIGNAL` calls: size, hardwareType, subcommand.
        signals: RefCell<Vec<(usize, u32, u32)>>,
        tainted: RefCell<bool>,
    }

    impl Build {
        fn st() -> Build {
            Build {
                st: true,
                version: [6, 4, 21, 1_058_597],
                hw_types: vec![HARDWARE_3D],
                silent_reject: false,
                fail_destroy: false,
                taint_after_refusal: None,
                refusals: RefCell::new(0),
                next_id: RefCell::new(7),
                live: RefCell::new(vec![]),
                calls: RefCell::new(vec![]),
                signals: RefCell::new(vec![]),
                tainted: RefCell::new(false),
            }
        }
        fn nxp() -> Build {
            Build {
                st: false,
                version: [6, 4, 11, 1_190_909],
                ..Build::st()
            }
        }
        fn accepted_sizes(&self) -> Vec<usize> {
            self.calls
                .borrow()
                .iter()
                .filter(|c| c.1)
                .map(|c| c.0)
                .collect()
        }
    }

    impl Ioctl for Build {
        fn call(&self, buf: &mut [u8]) -> io::Result<()> {
            let (union, status_at, refused) = if self.st {
                (32, 12, (buf.len() != 376).then_some(EINVAL))
            } else {
                (40, 16, (buf.len() > 384).then_some(ENOTTY))
            };
            self.calls.borrow_mut().push((buf.len(), refused.is_none()));
            if let Some(errno) = refused {
                *self.refusals.borrow_mut() += 1;
                if self.taint_after_refusal == Some(*self.refusals.borrow()) {
                    *self.tainted.borrow_mut() = true;
                }
                return Err(io::Error::from_raw_os_error(errno));
            }
            let hw_type = get(buf, 4);
            let mut status: i32 = 0;
            match get(buf, 0) {
                HAL_VERSION => {
                    for (i, v) in self.version.iter().enumerate() {
                        put(buf, union + 4 * i, *v);
                    }
                    if *self.tainted.borrow() {
                        status = -1;
                    }
                }
                HAL_USER_SIGNAL => {
                    let sub = get(buf, union);
                    self.signals.borrow_mut().push((buf.len(), hw_type, sub));
                    if self.silent_reject && !self.hw_types.contains(&hw_type) {
                        return Ok(());
                    }
                    if !self.hw_types.contains(&hw_type) {
                        status = -13;
                    } else if sub == USER_SIGNAL_CREATE {
                        let mut next = self.next_id.borrow_mut();
                        put(buf, union + 4, *next);
                        self.live.borrow_mut().push(*next);
                        *next += 1;
                    } else if sub == USER_SIGNAL_DESTROY {
                        let id = get(buf, union + 4);
                        if self.fail_destroy {
                            status = -2;
                        } else {
                            let mut live = self.live.borrow_mut();
                            let at = live.iter().position(|&l| l == id).expect("a live id");
                            live.remove(at);
                        }
                    } else {
                        panic!("USER_SIGNAL subcommand {sub} is not allowed");
                    }
                }
                other => panic!("command {other} is not allowed"),
            }
            put(buf, status_at, status as u32);
            Ok(())
        }
    }

    fn options(checks: GalcoreProbeChecks) -> GalcoreAbiProbe {
        GalcoreAbiProbe {
            device: PathBuf::from("/dev/galcore"),
            checks,
            max_size: 512,
        }
    }

    fn run(build: &Build, checks: GalcoreProbeChecks) -> (bool, Vec<String>) {
        let mut lines = Vec::new();
        let ok = run_galcore_abi_probe(&options(checks), |_| Ok(build), &mut |l| {
            lines.push(l.to_string())
        });
        (ok, lines)
    }

    impl Ioctl for &Build {
        fn call(&self, buf: &mut [u8]) -> io::Result<()> {
            (*self).call(buf)
        }
    }

    fn of<'a>(lines: &'a [String], check: &str) -> Vec<&'a str> {
        let prefix = format!("galcore_abi_probe check={check} ");
        lines
            .iter()
            .filter(|l| l.starts_with(&prefix))
            .map(|l| &l[prefix.len()..])
            .collect()
    }

    #[test]
    fn the_scan_sizes_are_the_stepped_range_and_the_candidates() {
        let sizes = galcore_scan_sizes(512);
        assert_eq!(sizes.len(), 57);
        assert_eq!((sizes[0], sizes[56]), (64, 512));
        assert!(sizes.contains(&376) && sizes.contains(&384));
        assert_eq!(
            galcore_scan_sizes(128),
            vec![64, 72, 80, 88, 96, 104, 112, 120, 128, 376, 384]
        );
        assert!(galcore_scan_sizes(4096).iter().all(|&s| s <= 4096));
    }

    #[test]
    fn the_scan_inference_names_each_pattern() {
        let sizes = [64, 72, 80, 88];
        let cases: [([bool; 4], &str, &str); 6] = [
            ([false; 4], "inference=none", "-"),
            (
                [false, false, true, false],
                "inference=exact sizeof=80",
                "80",
            ),
            (
                [true, false, false, false],
                "inference=exact sizeof=64",
                "64",
            ),
            (
                [true, true, true, false],
                "inference=upper-bound sizeof=80",
                "64..=80",
            ),
            ([true; 4], "inference=open-ended", "64..=88"),
            (
                [true, false, true, true],
                "inference=irregular",
                "64,80..=88",
            ),
        ];
        for (accepted, inference, runs) in cases {
            assert_eq!(galcore_scan_inference(&sizes, &accepted), inference);
            assert_eq!(galcore_size_runs(&sizes, &accepted), runs);
        }
    }

    #[test]
    fn the_st_build_shows_its_exact_size_3d_and_a_clean_refusal() {
        let build = Build::st();
        let (ok, lines) = run(&build, GalcoreProbeChecks::ALL);
        assert!(ok, "{lines:#?}");
        assert_eq!(
            of(&lines, "version"),
            [
                "form=nxp-6.4.11 size=64 ret=-1 errno=22",
                "form=st-6.4.21 size=376 ret=0 status=0 version=6.4.21 build=1058597",
                "result=st-6.4.21",
            ]
        );
        assert_eq!(
            of(&lines, "refusal"),
            [
                "step=st-before size=376 ret=0 status=0 version=6.4.21 build=1058597",
                "mark=dmesg-before-nxp-form",
                "step=nxp-form size=64 ret=-1 errno=22 untouched=yes",
                "mark=dmesg-after-nxp-form",
                "step=st-after size=376 ret=0 status=0 version=6.4.21 build=1058597",
                "result=no-side-effect refused=yes same_reply=yes usable=yes untouched=yes",
            ]
        );
        let scan = of(&lines, "size-scan");
        assert_eq!(scan.len(), 58);
        assert_eq!(scan[0], "size=64 ret=-1 errno=22");
        assert!(scan.contains(&"size=376 ret=0 status=0 version=6.4.21 build=1058597"));
        assert_eq!(
            scan.iter().filter(|l| l.contains("ret=0")).count(),
            1,
            "only 376 is accepted"
        );
        assert_eq!(
            scan[57],
            "result=done sizes=57 accepted=376 inference=exact sizeof=376"
        );
        assert_eq!(
            of(&lines, "hw-type"),
            [
                "hw_type=2 create=ok signal_id=7 destroy=ok",
                "hw_type=1 create=failed step=create status=-13",
                "result=answered answered=2 answering=2",
            ]
        );
        assert_eq!(
            lines.last().unwrap(),
            "galcore_abi_probe result=done abi=st-6.4.21"
        );
        // Every dispatched call is the 376-byte ST form; every signal is gone.
        assert!(build.accepted_sizes().iter().all(|&s| s == 376));
        assert!(build.live.borrow().is_empty());
    }

    #[test]
    fn the_nxp_build_shows_its_size_bound_and_never_gets_the_refusal_check() {
        let build = Build::nxp();
        let (ok, lines) = run(&build, GalcoreProbeChecks::ALL);
        assert!(ok, "{lines:#?}");
        assert_eq!(
            of(&lines, "version"),
            [
                "form=nxp-6.4.11 size=64 ret=0 status=0 version=6.4.11 build=1190909",
                "result=nxp-6.4.11",
            ]
        );
        assert_eq!(
            of(&lines, "refusal"),
            ["result=not-applicable abi=nxp-6.4.11"]
        );
        let scan = of(&lines, "size-scan");
        assert!(scan.contains(&"size=384 ret=0 status=0 version=6.4.11 build=1190909"));
        assert!(scan.contains(&"size=392 ret=-1 errno=25"));
        assert_eq!(
            scan[57],
            "result=done sizes=57 accepted=64..=384 inference=upper-bound sizeof=384"
        );
        assert_eq!(
            of(&lines, "hw-type"),
            [
                "hw_type=2 create=ok signal_id=7 destroy=ok",
                "hw_type=1 create=failed step=create status=-13",
                "result=answered answered=2 answering=2",
            ]
        );
        assert_eq!(
            lines.last().unwrap(),
            "galcore_abi_probe result=done abi=nxp-6.4.11"
        );
        // The scan's sizes are the only non-64-byte calls; USER_SIGNAL is
        // always the 64-byte NXP form.
        let sizes = build.calls.borrow().len();
        assert_eq!(sizes, 1 + 57 + 3);
        assert!(build.signals.borrow().iter().all(|s| s.0 == 64));
        assert!(build.live.borrow().is_empty());
    }

    #[test]
    fn an_open_ended_scan_says_so() {
        let build = Build::nxp();
        let mut lines = Vec::new();
        let mut o = options(GalcoreProbeChecks::parse("size-scan").unwrap());
        o.max_size = 256;
        assert!(run_galcore_abi_probe(&o, |_| Ok(&build), &mut |l| lines.push(l.to_string())));
        assert_eq!(
            of(&lines, "size-scan").last().unwrap(),
            &"result=done sizes=27 accepted=64..=256,376..=384 inference=open-ended"
        );
        o.max_size = 384;
        lines.clear();
        let build = Build::nxp();
        run_galcore_abi_probe(&o, |_| Ok(&build), &mut |l| lines.push(l.to_string()));
        assert_eq!(
            of(&lines, "size-scan").last().unwrap(),
            &"result=done sizes=41 accepted=64..=384 inference=open-ended"
        );
    }

    #[test]
    fn the_hw_type_report_lists_every_answering_type_for_both_abis() {
        for (build, sizes) in [(Build::st(), 376), (Build::nxp(), 64)] {
            let mut build = build;
            build.hw_types = vec![HARDWARE_3D2D];
            let (ok, lines) = run(&build, GalcoreProbeChecks::parse("hw-type").unwrap());
            assert!(ok);
            assert_eq!(
                of(&lines, "hw-type"),
                [
                    "hw_type=2 create=failed step=create status=-13",
                    "hw_type=1 create=ok signal_id=7 destroy=ok",
                    "result=answered answered=1 answering=1",
                ]
            );
            assert!(of(&lines, "refusal").is_empty());
            assert!(of(&lines, "size-scan").is_empty());
            assert!(build.signals.borrow().iter().all(|s| s.0 == sizes));
            assert!(build.live.borrow().is_empty());

            build.hw_types = vec![HARDWARE_3D, HARDWARE_3D2D];
            let (ok, lines) = run(&build, GalcoreProbeChecks::parse("hw-type").unwrap());
            assert!(ok);
            assert_eq!(
                of(&lines, "hw-type").last().unwrap(),
                &"result=answered answered=2 answering=2,1"
            );
            assert!(build.live.borrow().is_empty());

            build.hw_types = vec![];
            let (ok, lines) = run(&build, GalcoreProbeChecks::parse("hw-type").unwrap());
            assert!(!ok);
            assert_eq!(of(&lines, "hw-type").last().unwrap(), &"result=none");
            assert!(lines
                .last()
                .unwrap()
                .starts_with("galcore_abi_probe result=failed abi="));
        }
    }

    #[test]
    fn a_silent_rejection_is_not_an_answer() {
        for build in [Build::st(), Build::nxp()] {
            let mut build = build;
            build.silent_reject = true;
            let (ok, lines) = run(&build, GalcoreProbeChecks::parse("hw-type").unwrap());
            assert!(ok);
            assert_eq!(
                of(&lines, "hw-type"),
                [
                    "hw_type=2 create=ok signal_id=7 destroy=ok",
                    "hw_type=1 create=failed step=create cause=untouched field=status",
                    "result=answered answered=2 answering=2",
                ]
            );
            build.hw_types = vec![];
            let (ok, lines) = run(&build, GalcoreProbeChecks::parse("hw-type").unwrap());
            assert!(!ok);
            assert_eq!(of(&lines, "hw-type").last().unwrap(), &"result=none");
            assert!(build.live.borrow().is_empty());
        }
    }

    #[test]
    fn a_failed_destroy_fails_the_probe() {
        let mut build = Build::st();
        build.fail_destroy = true;
        let (ok, lines) = run(&build, GalcoreProbeChecks::parse("hw-type").unwrap());
        assert!(!ok);
        assert_eq!(
            of(&lines, "hw-type")[0],
            "hw_type=2 create=ok signal_id=7 destroy=failed step=destroy status=-2"
        );
        assert_eq!(
            lines.last().unwrap(),
            "galcore_abi_probe result=failed abi=st-6.4.21"
        );
    }

    #[test]
    fn a_refusal_with_a_side_effect_is_reported() {
        // The version probe's own refused NXP form already taints this
        // build, so the ST form that follows fails: abi-unknown.
        let mut build = Build::st();
        build.taint_after_refusal = Some(1);
        let (ok, lines) = run(&build, GalcoreProbeChecks::parse("refusal").unwrap());
        assert!(!ok);
        assert_eq!(of(&lines, "version").last().unwrap(), &"result=abi-unknown");
        assert_eq!(
            lines.last().unwrap(),
            "galcore_abi_probe result=failed abi=unknown"
        );
        assert_eq!(build.calls.borrow().len(), 2, "nothing more is sent");

        // The refusal check's own NXP form taints it: the reply after
        // differs from the one before.
        let mut build = Build::st();
        build.taint_after_refusal = Some(2);
        let (ok, lines) = run(&build, GalcoreProbeChecks::parse("refusal").unwrap());
        assert!(!ok);
        assert_eq!(
            of(&lines, "refusal"),
            [
                "step=st-before size=376 ret=0 status=0 version=6.4.21 build=1058597",
                "mark=dmesg-before-nxp-form",
                "step=nxp-form size=64 ret=-1 errno=22 untouched=yes",
                "mark=dmesg-after-nxp-form",
                "step=st-after size=376 ret=0 status=-1 version=6.4.21 build=1058597",
                "result=side-effect refused=yes same_reply=no usable=no untouched=yes",
            ]
        );
        assert_eq!(
            lines.last().unwrap(),
            "galcore_abi_probe result=failed abi=st-6.4.21"
        );
    }

    #[test]
    fn an_unknown_version_ends_the_probe_for_both_abis() {
        for mut build in [Build::st(), Build::nxp()] {
            build.version = [6, 4, 99, 1];
            let (ok, lines) = run(&build, GalcoreProbeChecks::ALL);
            assert!(!ok);
            assert_eq!(of(&lines, "version").last().unwrap(), &"result=abi-unknown");
            assert!(of(&lines, "size-scan").is_empty());
            assert!(build.signals.borrow().is_empty());
        }
    }

    #[test]
    fn an_open_failure_is_one_line() {
        let mut lines = Vec::new();
        let ok = run_galcore_abi_probe::<&Build>(
            &options(GalcoreProbeChecks::ALL),
            |_| Err(io::Error::from_raw_os_error(13)),
            &mut |l| lines.push(l.to_string()),
        );
        assert!(!ok);
        assert_eq!(lines, ["galcore_abi_probe result=open-failed errno=13"]);
    }
}
