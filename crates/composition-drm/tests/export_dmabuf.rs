//! `DrmBackend::export_dmabuf` on the host.
//!
//! A `DrmBackend` needs a DRM device, so these tests open the first card
//! node of the machine without becoming master or changing any mode, and
//! skip (with a note on stderr) when there is none. The happy path (the
//! exported descriptor is a dma-buf of the scanout memory) needs a driver
//! that makes dumb buffers and is covered by the vkms test of the
//! implicit-sync item, not here.

use composition_core::BufferId;
use composition_drm::{DrmBackend, DrmOptions};
use std::io::ErrorKind;

fn open_any() -> Option<DrmBackend> {
    for index in 0..16 {
        let path = format!("/dev/dri/card{index}");
        if let Ok(backend) = DrmBackend::open(&path, DrmOptions::default()) {
            return Some(backend);
        }
    }
    None
}

#[test]
fn unknown_buffer_is_not_found() {
    let Some(backend) = open_any() else {
        eprintln!("skipped: no usable /dev/dri/card* on this machine");
        return;
    };
    let error = backend.export_dmabuf(BufferId(0xdead)).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotFound);
}
