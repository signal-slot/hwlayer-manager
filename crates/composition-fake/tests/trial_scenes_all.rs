// Scenes and capability files are the recorded/hand-written fixtures under
// tests/data/trial-scenes and tools/liftoff-crosscheck/topologies; models, not
// hardware results. Nothing is measured here.
//! Runs the `trial_advise` logic over every `*.scene` in
//! `tests/data/trial-scenes`, each with its matching capability file: a
//! `*.xcheck` in that directory whose stem begins with the scene stem's first
//! `-`-separated token, else the i.MX95 observed topology.

#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/trial_advise.rs"]
mod trial_advise;

use std::fs;
use std::path::{Path, PathBuf};

use trial_advise::{parse_caps, parse_scene, render};

const HEADER: &str = "| view | compositor: plane or renderer | advise: plane or compose | same? | \
                      kernel accepts advice (TEST_ONLY)? |";

fn stem(p: &Path) -> String {
    p.file_stem().unwrap().to_string_lossy().into_owned()
}

fn files_with_ext(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("read {}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == ext))
        .collect();
    v.sort();
    v
}

#[test]
fn every_trial_scene_renders_with_its_capability_file() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join("tests/data/trial-scenes");
    let default_caps = root.join("../../tools/liftoff-crosscheck/topologies/imx95-observed.xcheck");
    let xchecks = files_with_ext(&dir, "xcheck");
    let scenes = files_with_ext(&dir, "scene");
    assert!(!scenes.is_empty(), "no scenes in {}", dir.display());

    for scene_path in scenes {
        let sstem = stem(&scene_path);
        let token = sstem.split('-').next().unwrap();
        let caps_path = xchecks
            .iter()
            .find(|x| stem(x).starts_with(token))
            .cloned()
            .unwrap_or_else(|| default_caps.clone());
        let name = scene_path.display().to_string();

        let scene_text = fs::read_to_string(&scene_path).unwrap();
        let caps_text = fs::read_to_string(&caps_path)
            .unwrap_or_else(|e| panic!("read {}: {e}", caps_path.display()));
        let caps = parse_caps(&caps_text)
            .unwrap_or_else(|e| panic!("{name}: caps {}: {e}", caps_path.display()));
        let scene = parse_scene(&scene_text).unwrap_or_else(|e| panic!("{name}: scene: {e}"));
        let out = render(&caps, &scene, true).unwrap_or_else(|e| panic!("{name}: render: {e}"));

        assert!(out.contains("| view |"), "{name}: no table header");
        assert!(out.contains(HEADER), "{name}: header differs:\n{out}");
        assert!(out.contains("timing: not measured"), "{name}: {out}");

        let layer_lines = scene_text
            .lines()
            .filter(|l| l.trim_start().starts_with("layer "))
            .count();
        assert!(layer_lines > 0, "{name}: no layer lines");
        let rows = out
            .lines()
            .skip_while(|l| *l != HEADER)
            .skip(1)
            .filter(|l| l.starts_with('|') && !l.starts_with("|-") && !l.starts_with("| -"))
            .count();
        assert_eq!(
            rows, layer_lines,
            "{name}: table rows vs layer lines:\n{out}"
        );
    }
}
