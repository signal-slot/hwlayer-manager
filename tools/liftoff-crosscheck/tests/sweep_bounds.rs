//! Bounds of the sweep: the per-frame budget and its outcome class
//! `not-compared(timeout:<side>)`, the refusal of topologies without format
//! lists, and the thinning of families above `FAMILY_CAP` (13 and more planes
//! used to panic in `zperm`).
//!
//! Stub libliftoff side, no C build, except the last test, which builds the
//! driver the way `tests/driver.rs` does and is skipped with a note when it
//! cannot. Reads only files inside this crate.

use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use liftoff_crosscheck::compare::{
    classify_bounded, compare, compare_both_with, compare_with, planes_without_formats, Class,
    CoreResult, LiftoffSource, ModelCommit, TimedOut,
};
use liftoff_crosscheck::model::{Model, Setting};
use liftoff_crosscheck::pipe::{
    build_script, run_driver, run_driver_with, AcceptAll, Apply, FrameResult, Mode, Placement, Run,
};
use liftoff_crosscheck::sweep::{self, kept_indices, Bounds, FAMILY_CAP};
use liftoff_crosscheck::xcheck::{self, XCheck};

fn crate_file(rel: &str) -> String {
    let p = format!("{}/{rel}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

/// `n` overlays (ids 11..) and a primary (10), every zpos programmable,
/// AR24 everywhere; synthetic.
fn topology(n_planes: usize, formats: bool) -> String {
    let mut s = String::from(
        "xcheck 1\norigin synthetic 2026-12-08 sweep-bounds test topology, imitates no device\nprofile generic\noutput 7 1280 720 60000\n",
    );
    let max = n_planes as i32 - 1;
    for i in 0..n_planes {
        let kind = if i == 0 { "primary" } else { "overlay" };
        s.push_str(&format!(
            "plane {} kind={kind} outputs=0x1 zpos=0..{max} zpos_now={i} alpha=1 blend=opaque,premul transforms=normal scaling=none max_source=none full_output=0\n",
            10 + i
        ));
        if formats {
            s.push_str("  format AR24 0x0\n");
        }
    }
    s
}

/// `n` disjoint AR24 layers of buffer `buffer`, one column each, z in
/// frame order.
fn disjoint_frame(name: &str, n: usize, buffer: usize) -> String {
    let w = 1280 / n as u32;
    let mut s = format!("frame {name} output=7\n");
    for i in 0..n as u32 {
        s.push_str(&format!(
            "  layer buffer={buffer} src=0,0,{w},100 dst={},0,{w},100 z={i} alpha=65535 blend=premul transform=normal\n",
            i * w
        ));
    }
    s.push_str("end\n");
    s
}

fn file_with(n_planes: usize, frames: &[(&str, usize)]) -> XCheck {
    let mut s = topology(n_planes, true);
    for (k, (_, n)) in frames.iter().enumerate() {
        s.push_str(&format!(
            "buffer {} {} 100 AR24 0x0\n",
            k + 1,
            1280 / *n as u32
        ));
    }
    for (k, (name, n)) in frames.iter().enumerate() {
        s.push_str(&disjoint_frame(name, *n, k + 1));
    }
    xcheck::read(&s).unwrap()
}

/// A stub libliftoff side: every visible layer on the plane of its index
/// (no test commits), `apply=ok`; `deadline(frame, attempt)` sets the flag.
/// Records every budget it was given.
struct Stub<F: Fn(&str, u32) -> bool> {
    deadline: F,
    budgets: Vec<Option<Duration>>,
}

impl<F: Fn(&str, u32) -> bool> LiftoffSource for Stub<F> {
    fn run(&mut self, x: &XCheck, _: &ModelCommit<'_>, attempt: u32) -> Result<Run, String> {
        let mut run = Run::default();
        for f in &x.frames {
            let planes: Vec<Placement> = (0..f.layers.len())
                .map(|i| Placement::Plane(x.planes[i].id))
                .collect();
            run.frames.push(FrameResult {
                frame: f.name.clone(),
                output: f.output,
                layers: f.layers.len() as u32,
                apply: Apply::Ok,
                placed: planes.len() as u32,
                planes,
                deadline: (self.deadline)(&f.name, attempt),
                tests: 0,
                origin: format!("{} {}", x.origin.date, x.origin.text),
            });
        }
        Ok(run)
    }

    fn set_budget(&mut self, budget: Option<Duration>) {
        self.budgets.push(budget);
    }
}

fn stub<F: Fn(&str, u32) -> bool>(deadline: F) -> Stub<F> {
    Stub {
        deadline,
        budgets: Vec::new(),
    }
}

#[test]
fn timeout_labels_name_the_side_and_are_never_agreement() {
    for (side, label) in [
        (TimedOut::Core, "not-compared(timeout:core)"),
        (TimedOut::Liftoff, "not-compared(timeout:liftoff)"),
        (TimedOut::Both, "not-compared(timeout:both)"),
    ] {
        let c = Class::Timeout(side);
        assert_eq!(c.label(), label);
        assert!(
            c.is_finding(),
            "a timeout is neither agreement nor disagreement"
        );
        assert_ne!(c, Class::BothAccept);
        assert_ne!(c, Class::BothReject);
    }
    assert_eq!(TimedOut::from_sides(false, false), None);
    assert_eq!(TimedOut::from_sides(true, false), Some(TimedOut::Core));
    assert_eq!(TimedOut::from_sides(false, true), Some(TimedOut::Liftoff));
    assert_eq!(TimedOut::from_sides(true, true), Some(TimedOut::Both));
}

#[test]
fn a_liftoff_deadline_in_either_run_is_a_liftoff_timeout() {
    let x = file_with(4, &[("ok", 2), ("first", 2), ("second", 2)]);
    for setting in [Setting::Structural, Setting::Full] {
        let mut s =
            stub(|f, attempt| (f == "first" && attempt == 0) || (f == "second" && attempt == 1));
        let r = compare(&x, setting, &mut s).unwrap();
        let classes: Vec<Class> = r.into_iter().map(|r| r.class).collect();
        assert_eq!(
            classes,
            [
                Class::BothAccept,
                Class::Timeout(TimedOut::Liftoff),
                Class::Timeout(TimedOut::Liftoff)
            ],
            "{setting:?}"
        );
        // Without a budget the source is told so (the driver keeps its own
        // default timeout).
        assert_eq!(s.budgets, [None]);
    }
}

#[test]
fn the_same_budget_goes_to_both_sides_and_a_spent_core_budget_is_a_core_timeout() {
    let x = file_with(4, &[("a", 2), ("b", 3)]);
    // A budget no call can stay under: core's whole call takes longer than
    // one nanosecond, so every frame is a core timeout; libliftoff (stub) is
    // within budget except on frame `b`.
    let budget = Some(Duration::from_nanos(1));
    let mut s = stub(|f, _| f == "b");
    let r = compare_both_with(&x, &mut s, budget).unwrap();
    assert_eq!(
        s.budgets,
        [budget, budget],
        "one value per setting, to libliftoff"
    );
    let classes: Vec<(Setting, Class)> = r.iter().map(|r| (r.setting, r.class.clone())).collect();
    assert_eq!(
        classes,
        [
            (Setting::Structural, Class::Timeout(TimedOut::Core)),
            (Setting::Structural, Class::Timeout(TimedOut::Both)),
            (Setting::Full, Class::Timeout(TimedOut::Core)),
            (Setting::Full, Class::Timeout(TimedOut::Both)),
        ]
    );
    for r in &r {
        assert!(r
            .line("[synthetic:t]")
            .contains("class=not-compared(timeout:"));
    }
    // A generous budget changes nothing against no budget.
    let mut a = stub(|_, _| false);
    let mut b = stub(|_, _| false);
    let with = compare_with(&x, Setting::Full, &mut a, Some(Duration::from_secs(60))).unwrap();
    let without = compare(&x, Setting::Full, &mut b).unwrap();
    assert_eq!(with, without);
    assert!(with.iter().all(|r| r.class == Class::BothAccept));
}

#[test]
fn a_timeout_is_classed_before_unstable_and_after_skips() {
    let x = file_with(4, &[("f", 2)]);
    let model = Model::new(&x, Setting::Structural).unwrap();
    let frame = &x.frames[0];
    let result = |placed: u32, deadline: bool, apply: Apply| FrameResult {
        frame: "f".into(),
        output: 7,
        layers: 2,
        apply,
        placed,
        planes: (0..2)
            .map(|i| {
                if i < placed {
                    Placement::Plane(10 + i)
                } else {
                    Placement::Composition
                }
            })
            .collect(),
        deadline,
        tests: 0,
        origin: String::new(),
    };
    let run = Run::default();
    let core = CoreResult::Accept(Vec::new());
    // Runs that differ and one of them timed out: a timeout, not `unstable`.
    let a = result(2, false, Apply::Ok);
    let b = result(1, true, Apply::Ok);
    let (c, _) = classify_bounded(&x, &model, frame, &core, false, Some(&a), Some(&b), &run);
    assert_eq!(c, Class::Timeout(TimedOut::Liftoff));
    let (c, _) = classify_bounded(&x, &model, frame, &core, true, Some(&a), Some(&b), &run);
    assert_eq!(c, Class::Timeout(TimedOut::Both));
    let (c, _) = classify_bounded(&x, &model, frame, &core, true, Some(&a), Some(&a), &run);
    assert_eq!(c, Class::Timeout(TimedOut::Core));
    // A libliftoff skip ran no search: still a skip.
    let s = result(0, false, Apply::Skipped("unknown-buffer".into()));
    let (c, _) = classify_bounded(&x, &model, frame, &core, true, Some(&s), Some(&s), &run);
    assert_eq!(c, Class::Skipped("liftoff:unknown-buffer".into()));
}

#[test]
fn topologies_without_formats_are_found() {
    let x = xcheck::read(&topology(3, false)).unwrap();
    assert_eq!(planes_without_formats(&x), [10, 11, 12]);
    let x = xcheck::read(&topology(3, true)).unwrap();
    assert!(planes_without_formats(&x).is_empty());
    for f in [
        "topologies/imx95-observed.xcheck",
        "topologies/bcm2711.xcheck",
        "topologies/bcm2712.xcheck",
        "fixtures/imx95-synthetic.xcheck",
    ] {
        let x = xcheck::read(&crate_file(f)).unwrap();
        assert!(planes_without_formats(&x).is_empty(), "{f}");
    }
}

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_liftoff-crosscheck")
}

fn scratch(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn run_and_sweep_refuse_a_topology_with_formats_incomplete() {
    let dir = scratch("formats-incomplete");
    let file = dir.join("bcm2711-cm4.xcheck");
    let out = Command::new(bin())
        .args(["convert", "--allow-missing-formats"])
        .arg(format!(
            "{}/fixtures/bcm2711-cm4.probe.txt",
            env!("CARGO_MANIFEST_DIR")
        ))
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("# formats incomplete"));
    std::fs::write(&file, text).unwrap();
    // The driver is never started: the refusal comes first.
    for cmd in ["run", "sweep"] {
        let out = Command::new(bin())
            .arg(cmd)
            .arg(&file)
            .args(["--driver", "/nonexistent/driver", "--out"])
            .arg(dir.join("out"))
            .output()
            .unwrap();
        assert!(!out.status.success(), "{cmd}");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains("have no format list"), "{cmd}: {err}");
        assert!(err.contains("--formats-from"), "{cmd}: {err}");
    }
    let out = Command::new(bin())
        .args([
            "sweep",
            "x.xcheck",
            "--driver",
            "d",
            "--frame-budget-ms",
            "0",
        ])
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&out.stderr).contains("bad --frame-budget-ms"));
}

#[test]
fn kept_indices_are_all_at_or_below_the_cap_and_evenly_spaced_above() {
    assert_eq!(kept_indices(7, 10, 2), (0..7).collect::<Vec<_>>());
    assert_eq!(kept_indices(10, 10, 1), (0..10).collect::<Vec<_>>());
    assert_eq!(kept_indices(10, 4, 1), [0, 2, 5, 7]);
    // Pairs stay whole: 6 pairs, 2 kept.
    assert_eq!(kept_indices(12, 4, 2), [0, 1, 6, 7]);
    let k = kept_indices(504, 500, 2);
    assert_eq!(k.len(), 500);
    assert!(k.windows(2).all(|w| w[0] < w[1]));
    assert!(k.chunks(2).all(|p| p[0] % 2 == 0 && p[1] == p[0] + 1));
    assert_eq!(k, kept_indices(504, 500, 2), "deterministic");
}

fn zperm_names(sets: &[sweep::FrameSet]) -> Vec<String> {
    sets.iter()
        .filter(|s| s.family == "zperm")
        .flat_map(|s| s.xcheck.frames.iter().map(|f| f.name.clone()))
        .collect()
}

#[test]
fn thirteen_planes_sweep_without_panic_and_zperm_is_thinned_to_the_cap() {
    let x = xcheck::read(&crate_file("topologies/bcm2712.xcheck")).unwrap();
    assert_eq!(x.planes.iter().filter(|p| p.outputs & 1 != 0).count(), 13);
    let (sets, notes) = sweep::generate_with_notes(&x, "bcm2712", Bounds::default());
    // 2..4 layers: 32 orders; 5..15 layers: 2n orders each; two frames per
    // order (disjoint, overlapping): 64 + 440 = 504 frames.
    assert_eq!(notes.len(), 1);
    assert_eq!(
        (notes[0].family, notes[0].generated, notes[0].kept),
        ("zperm", 504, FAMILY_CAP)
    );
    let names = zperm_names(&sets);
    assert_eq!(names.len(), FAMILY_CAP);
    // Names keep their index in the whole family; pairs stay whole.
    let idx: Vec<usize> = names.iter().map(|n| n[6..].parse().unwrap()).collect();
    assert_eq!(idx, kept_indices(504, FAMILY_CAP, 2));
    assert_eq!(idx[0], 0);
    assert!(
        *idx.last().unwrap() >= 500,
        "the last layer counts keep frames"
    );
    // Every layer count of the family is still there (2 ..= 15).
    let mut counts: Vec<usize> = sets
        .iter()
        .filter(|s| s.family == "zperm")
        .flat_map(|s| s.xcheck.frames.iter().map(|f| f.layers.len()))
        .collect();
    counts.dedup();
    assert_eq!(counts, (2..=15).collect::<Vec<_>>());
    // Deterministic, and every file is valid xcheck.
    assert_eq!(sets, sweep::generate(&x, "bcm2712", Bounds::default()));
    for s in &sets {
        xcheck::read(&xcheck::write(&s.xcheck).unwrap()).unwrap();
    }
}

#[test]
fn fourteen_planes_and_sixteen_layers_also_generate() {
    let x = xcheck::read(&topology(14, true)).unwrap();
    let (sets, notes) = sweep::generate_with_notes(&x, "t14", Bounds::default());
    assert!(notes
        .iter()
        .all(|n| n.kept <= FAMILY_CAP && n.kept < n.generated));
    assert!(notes.iter().any(|n| n.family == "zperm"));
    assert_eq!(zperm_names(&sets).len(), FAMILY_CAP);
    for family in sweep::FAMILIES.iter().filter(|f| **f != "rand") {
        let n: usize = sets
            .iter()
            .filter(|s| s.family == *family)
            .map(|s| s.xcheck.frames.len())
            .sum();
        assert!(n <= FAMILY_CAP, "{family}: {n}");
    }
}

#[test]
fn families_at_or_below_the_cap_are_unchanged() {
    // 11 planes on the output (the BCM2711 view): 388 zperm frames, below
    // the cap, all kept with contiguous indices; nothing thinned. The same
    // for the i.MX95 topology of the dated report.
    for (f, stem, zperm) in [
        ("topologies/bcm2711.xcheck", "bcm2711", 388),
        ("topologies/imx95-observed.xcheck", "imx95-observed", 168),
    ] {
        let x = xcheck::read(&crate_file(f)).unwrap();
        let (sets, notes) = sweep::generate_with_notes(&x, stem, Bounds::default());
        assert!(notes.is_empty(), "{f}");
        let names = zperm_names(&sets);
        assert_eq!(names.len(), zperm, "{f}");
        for (i, n) in names.iter().enumerate() {
            assert_eq!(*n, format!("zperm.{i:04}"), "{f}");
        }
    }
}

/// Builds the driver, or says why not (then the test is skipped); as in
/// `tests/driver.rs`.
fn driver() -> Option<PathBuf> {
    for tool in ["gcc", "ninja", "meson"] {
        if Command::new(tool).arg("--version").output().is_err() {
            eprintln!("SKIP driver bound test: {tool} not found");
            return None;
        }
    }
    let out = match Command::new("bash").arg(build_script()).output() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("SKIP driver bound test: cannot run bash: {e}");
            return None;
        }
    };
    if !out.status.success() {
        eprintln!(
            "SKIP driver bound test: build-liftoff.sh failed (libliftoff checkout or build unavailable?):\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        return None;
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    let path = PathBuf::from(stdout.lines().last()?.trim());
    path.is_file().then_some(path)
}

/// The cause of the unbounded BCM2711 sweep on a small input: on disjoint
/// layers that every plane accepts, libliftoff's search makes several times
/// more test commits per added layer (the sweep answers each one over the
/// pipe). With a budget, a 10-layer frame stops at libliftoff's deadline
/// and is `not-compared(timeout:liftoff)`.
#[test]
fn libliftoff_search_grows_per_layer_and_the_budget_bounds_it() {
    let Some(driver) = driver() else { return };
    let dir = scratch("driver-bound");
    let x = file_with(8, &[("d4", 4), ("d5", 5), ("d6", 6)]);
    let path = dir.join("growth.xcheck");
    std::fs::write(&path, xcheck::write(&x).unwrap()).unwrap();
    let run = run_driver(&driver, &path, Mode::DriverAcceptAll, &AcceptAll).unwrap();
    let tests: Vec<u32> = run.frames.iter().map(|f| f.tests).collect();
    assert!(run
        .frames
        .iter()
        .all(|f| !f.deadline && f.apply == Apply::Ok));
    assert!(
        tests.windows(2).all(|w| w[1] >= 3 * w[0]),
        "test commits per frame for 4, 5, 6 disjoint layers: {tests:?}"
    );

    // A 10-layer disjoint frame on 10 planes (some 10^5 test commits at that
    // rate) with a 50 ms budget: libliftoff's deadline.
    let x = file_with(10, &[("d10", 10)]);
    let path = dir.join("bound.xcheck");
    std::fs::write(&path, xcheck::write(&x).unwrap()).unwrap();
    let run = run_driver_with(
        &driver,
        &path,
        Mode::DriverAcceptAll,
        &AcceptAll,
        Some(50_000_000),
    )
    .unwrap();
    assert!(run.frames[0].deadline, "{:?}", run.frames[0]);

    // Through the comparison: the same budget, the side that timed out.
    let mut src = liftoff_crosscheck::compare::DriverSource::new(&driver, &dir.join("scratch"));
    let started = std::time::Instant::now();
    let r = compare_with(
        &x,
        Setting::Structural,
        &mut src,
        Some(Duration::from_millis(50)),
    )
    .unwrap();
    assert_eq!(r[0].class, Class::Timeout(TimedOut::Liftoff));
    assert!(started.elapsed() < Duration::from_secs(20), "bounded");
}
