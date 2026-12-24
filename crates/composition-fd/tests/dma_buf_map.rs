//! [`composition_fd::dma_buf_map::DmaBufMapping`] through its public API.
//!
//! The one test here needs a real dma-buf: a vgem dumb buffer exported
//! with `DRM_IOCTL_PRIME_HANDLE_TO_FD`. It is `#[ignore]`d; it never loads
//! `vgem` and never creates a device node, it only opens the card node an
//! already-loaded `vgem` has. Run it by hand on a machine prepared for it
//! with `cargo test -p composition-fd --test dma_buf_map -- --ignored`.
//! The device-free tests live in the module (`src/dma_buf_map.rs`).

#![cfg(target_os = "linux")]

use composition_fd::dma_buf::SyncAccess;
use composition_fd::dma_buf_map::DmaBufMapping;
use composition_fd::vgem::{find_card_node, Vgem, DEV_DRI, SYS_CLASS_DRM};
use std::os::fd::AsFd;
use std::path::Path;

fn pattern(i: usize) -> u8 {
    (i.wrapping_mul(31) ^ (i >> 8)) as u8
}

#[test]
#[ignore = "needs vgem loaded and access to its /dev/dri/card node; never loads it"]
fn a_vgem_dma_buf_is_written_and_read_back_through_sync_brackets() {
    let node = find_card_node(Path::new(SYS_CLASS_DRM), Path::new(DEV_DRI))
        .expect("read sysfs")
        .expect("vgem card node");
    let vgem = Vgem::open(&node).expect("open vgem");
    let bo = vgem.create_dumb(64, 64, 32).expect("dumb buffer");
    let len = usize::try_from(bo.size()).expect("size fits usize");
    assert!(len >= 64 * 64 * 4);
    let dmabuf = bo.export_dmabuf().expect("export dma-buf");

    let mut writer = DmaBufMapping::new(dmabuf.as_fd(), len).expect("map");
    assert_eq!(writer.len(), len);
    {
        let mut access = writer.begin(SyncAccess::Write).expect("SYNC_START write");
        let bytes = access.as_mut_slice().expect("writable");
        for (i, b) in bytes.iter_mut().enumerate() {
            *b = pattern(i);
        }
        access.end().expect("SYNC_END write");
    }
    {
        // A read bracket hands out no mutable slice.
        let mut access = writer.begin(SyncAccess::Read).expect("SYNC_START read");
        assert!(access.as_mut_slice().is_none());
        // Dropped here: SYNC_END from Drop.
    }
    drop(writer);

    // A second, fresh mapping of the same buffer sees the bytes.
    let mut reader = DmaBufMapping::new(dmabuf.as_fd(), len).expect("map again");
    let access = reader.begin(SyncAccess::Read).expect("SYNC_START read");
    let bytes = access.as_slice();
    assert_eq!(bytes.len(), len);
    let bad = bytes.iter().enumerate().find(|&(i, &b)| b != pattern(i));
    assert!(bad.is_none(), "first mismatch: {bad:?}");
    access.end().expect("SYNC_END read");

    // Read-modify-write in one bracket.
    {
        let mut access = reader.begin(SyncAccess::ReadWrite).expect("SYNC_START rw");
        let bytes = access.as_mut_slice().expect("writable");
        bytes[0] = !bytes[0];
        let flipped = bytes[0];
        access.end().expect("SYNC_END rw");
        let access = reader.begin(SyncAccess::Read).expect("SYNC_START read");
        assert_eq!(access.as_slice()[0], flipped);
    }

    // A mapping longer than the buffer is the exporter's refusal.
    let page = 4096;
    let over = len.div_ceil(page) * page + page;
    assert!(DmaBufMapping::new(dmabuf.as_fd(), over).is_err());
}
