//! Static guard for SoW §2 (out of scope, principles) and the bounded-core
//! rules. It reads workspace files with `std::fs` and asserts the current
//! state; it runs on the host and says nothing about hardware.
#![forbid(unsafe_code)]

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> String {
    let p = root().join(rel);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("read {}: {e}", p.display()))
}

/// Workspace member directories from the root `Cargo.toml` `members` array.
fn members() -> Vec<String> {
    let toml = read("Cargo.toml");
    let start = toml.find("members").expect("members key");
    let rest = &toml[start..];
    let open = rest.find('[').expect("members [");
    let close = rest.find(']').expect("members ]");
    rest[open + 1..close]
        .split(',')
        .map(|s| s.trim().trim_matches('"').to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).expect("read_dir").flatten() {
        let p = e.path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// True if some line of `src` is exactly the given inner attribute.
fn has_inner_attr(src: &str, attr: &str) -> bool {
    src.lines().any(|l| l.trim() == attr)
}

// SoW §2 Principle "Bounded implementation": core has no dependencies of any kind.
#[test]
fn core_manifest_has_no_dependency_tables() {
    let toml = read("crates/composition-core/Cargo.toml");
    for line in toml.lines() {
        let l = line.trim();
        if l.starts_with('[') {
            assert!(
                !l.contains("dependencies"),
                "composition-core must have no dependencies, found table {l}"
            );
        }
        // Dotted-key or inline forms such as `dependencies.foo = ...`.
        assert!(
            !l.starts_with("dependencies")
                && !l.starts_with("dev-dependencies")
                && !l.starts_with("build-dependencies"),
            "composition-core must have no dependencies: {l}"
        );
    }
}

// SoW §2 Principle "Bounded implementation": core is no_std with no unsafe.
#[test]
fn core_is_no_std_and_forbids_unsafe() {
    let lib = read("crates/composition-core/src/lib.rs");
    assert!(has_inner_attr(&lib, "#![no_std]"));
    assert!(has_inner_attr(&lib, "#![forbid(unsafe_code)]"));
}

// SoW §2 Principle "Bounded implementation": core does not allocate. Current
// state: no `extern crate alloc` and no `alloc::` path anywhere in src, so
// there is no "SoW §2 Bounded implementation gap" to record.
#[test]
fn core_src_does_not_use_alloc() {
    let mut files = Vec::new();
    rs_files(&root().join("crates/composition-core/src"), &mut files);
    assert!(!files.is_empty());
    for f in files {
        let src = fs::read_to_string(&f).unwrap();
        for (n, line) in src.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            assert!(
                !code.contains("extern crate alloc") && !code.contains("alloc::"),
                "{}:{}: core uses alloc",
                f.display(),
                n + 1
            );
        }
    }
}

// SoW §2 Principle "Explicit ownership" / safety: every workspace crate root
// forbids unsafe code. Documented exceptions (CONTRIBUTING.md): composition-ffi,
// the C ABI boundary, which needs unsafe for raw pointers, and composition-fd,
// whose one unsafe call adopts the OUT_FENCE_PTR descriptor
// (docs/fences/out-fence-request.md, option (d)), and am62p-display
// (zephyr-drivers/am62p_display/rust), the AM62P display drivers' register
// logic, which writes device registers and is called from C.
// composition-ffi-staticlib, vm-init and drm-harness carry the attribute
// today.
#[test]
fn every_member_crate_root_forbids_unsafe_except_ffi() {
    let members = members();
    assert!(members.len() >= 9, "members parsed: {members:?}");
    let mut checked = 0;
    for m in &members {
        let dir = root().join(m).join("src");
        let roots: Vec<PathBuf> = ["lib.rs", "main.rs"]
            .iter()
            .map(|f| dir.join(f))
            .filter(|p| p.exists())
            .collect();
        assert!(!roots.is_empty(), "{m}: no lib.rs or main.rs");
        for r in roots {
            let src = fs::read_to_string(&r).unwrap();
            let has = has_inner_attr(&src, "#![forbid(unsafe_code)]");
            if m == "crates/composition-ffi"
                || m == "crates/composition-fd"
                || m == "zephyr-drivers/am62p_display/rust"
            {
                // Documented exceptions: C ABI crate, OUT_FENCE_PTR adoption,
                // the AM62P display drivers' register access.
                assert!(!has, "{m} exception list is stale: it now forbids unsafe");
            } else {
                assert!(has, "{} lacks #![forbid(unsafe_code)]", r.display());
                checked += 1;
            }
        }
    }
    assert!(checked >= 8);
}

/// SoW §2 Out of scope: no compositor, GPU renderer or video decoder stack.
const DENY_PACKAGES: &[&str] = &[
    "wayland-server",
    "wayland-backend",
    "smithay",
    "wgpu",
    "glow",
    "glutin",
    "egl",
    "khronos-egl",
    "ash",
    "vulkano",
    "gstreamer",
    "ffmpeg",
    "slint",
    "qt",
    "gl",
    "gl_generator",
    "skia-safe",
    "openh264",
    "rav1e",
    "dav1d",
];

// SoW §2 Out of scope (compositor, GPU renderer, video decode): the lock file
// has no such package, matched on exact name or a `<deny>-` / `<deny>_` prefix.
#[test]
fn cargo_lock_has_no_compositor_gpu_or_decoder_packages() {
    let lock = read("Cargo.lock");
    let mut names = Vec::new();
    for l in lock.lines() {
        if let Some(n) = l.strip_prefix("name = \"") {
            names.push(n.trim_end_matches('"').to_string());
        }
    }
    assert!(names.iter().any(|n| n == "composition-core"));
    for n in &names {
        for d in DENY_PACKAGES {
            let hit = n == d || n.starts_with(&format!("{d}-")) || n.starts_with(&format!("{d}_"));
            assert!(
                !hit,
                "Cargo.lock contains out-of-scope package {n} (matches {d})"
            );
        }
    }
}

// SoW §2 Out of scope (no compositor, no GPU renderer): no Rust source under
// crates/ defines a Wayland server or creates a GL/EGL/Vulkan context or draws
// via GL.
#[test]
fn crates_sources_do_not_grow_a_compositor_or_gl_renderer() {
    // Split so this file does not match its own needles.
    let needles = [
        concat!("wl_display", "_create"),
        concat!("egl", "CreateContext"),
        concat!("gl", "DrawArrays"),
        concat!("gl", "DrawElements"),
        concat!("vk", "CreateInstance"),
    ];
    let mut files = Vec::new();
    rs_files(&root().join("crates"), &mut files);
    assert!(files.len() > 20);
    for f in files {
        let src = fs::read_to_string(&f).unwrap();
        for n in &needles {
            assert!(!src.contains(n), "{} mentions {n}", f.display());
        }
    }
}
