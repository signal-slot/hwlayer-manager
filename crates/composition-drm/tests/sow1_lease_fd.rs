//! SoW §1 Objective 5: the DRM backend accepts a DRM lease file descriptor
//! and core logic is not coupled to drm-lease-manager or libdlmclient.
//!
//! Host only: no DRM device, no vkms. The constructor takes nothing but an
//! `OwnedFd`, so a lease fd from any source (a lease manager, a compositor,
//! `drmModeCreateLease`, an inherited descriptor) fits. Descriptors that are
//! not DRM devices must be refused with an `io::Error`, without a panic and
//! without leaking the descriptor.

#![cfg(target_os = "linux")]

use std::fs::{self, File};
use std::io::{self, Write};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use composition_drm::{Card, DrmBackend, DrmOptions};

/// The tests open files; the descriptor count must not race with them.
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn open_fd_count() -> usize {
    fs::read_dir("/proc/self/fd")
        .expect("/proc/self/fd")
        .count()
}

fn expect_refused(fd: OwnedFd) -> io::Error {
    match DrmBackend::from_fd(fd, DrmOptions::default()) {
        Ok(_) => panic!("a non-DRM descriptor was accepted as a DRM device"),
        Err(e) => e,
    }
}

fn scratch_dir() -> PathBuf {
    let base = std::env::var_os("TMPDIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join(format!("sow1_lease_fd-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}

#[test]
fn non_drm_fds_are_refused_without_panic_or_leak() {
    let _guard = serial();
    let dir = scratch_dir();
    let regular = dir.join("not-a-card");
    File::create(&regular)
        .and_then(|mut f| f.write_all(b"not a drm device"))
        .expect("write regular file");

    // Sources of an OwnedFd: regular file, /dev/null, a socketpair's two ends.
    let (sock_a, sock_b) = UnixStream::pair().expect("socketpair");
    let fds: Vec<OwnedFd> = vec![
        File::open(&regular).expect("open regular").into(),
        File::open("/dev/null").expect("open /dev/null").into(),
        sock_a.into(),
        sock_b.into(),
    ];

    let before = open_fd_count();
    let mut errors = Vec::new();
    for fd in fds {
        errors.push(expect_refused(fd));
    }
    let after = open_fd_count();
    // The four descriptors moved into the constructor and were closed again
    // on the error path.
    assert_eq!(
        after + 4,
        before,
        "descriptors leaked: {before} open before, {after} after"
    );
    for e in &errors {
        assert!(e.raw_os_error().is_some(), "expected an OS error, got {e}");
    }

    // Card wraps any OwnedFd as well, without touching the device.
    let card = Card::from_fd(File::open("/dev/null").expect("open").into());
    drop(card);

    let _ = fs::remove_dir_all(&dir);
}

fn manifest_dependency_names(path: &Path) -> Vec<String> {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut in_deps = false;
    let mut names = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(header) = line.strip_prefix('[') {
            let header = header.trim_end_matches(']');
            // [dependencies], [dev-dependencies], [target.*.dependencies]
            // and [dependencies.name] tables.
            if let Some((_, name)) = header.split_once("dependencies.") {
                names.push(name.to_string());
                in_deps = false;
            } else {
                in_deps = header.ends_with("dependencies");
            }
        } else if in_deps && !line.starts_with('#') {
            if let Some((name, _)) = line.split_once('=') {
                names.push(name.trim().trim_matches('"').to_string());
            }
        }
    }
    names
}

#[test]
fn no_lease_manager_dependency() {
    let _guard = serial();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut checked = 0;
    for krate in ["composition-drm", "composition-core"] {
        let names = manifest_dependency_names(&root.join(krate).join("Cargo.toml"));
        for name in &names {
            let lower = name.to_ascii_lowercase();
            assert!(
                !lower.contains("dlm") && !lower.contains("lease"),
                "{krate} depends on {name}"
            );
        }
        checked += names.len();
    }
    // composition-drm at least has composition-core, drm and rustix.
    assert!(checked >= 3, "parsed only {checked} dependencies");
}
