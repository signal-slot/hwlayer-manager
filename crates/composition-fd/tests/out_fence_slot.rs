//! Host tests of [`composition_fd::OutFenceSlot`] through its public API.
//!
//! The kernel is simulated without `unsafe`: it writes the descriptor
//! number into the slot's cell through the address the slot hands out
//! (`as_ptr_value`), and `/proc/self/mem` lets safe code do exactly that
//! write. Socket pairs stand in for the sync_file descriptor.
//! Host only; nothing here ran against a DRM driver.

use composition_fd::OutFenceSlot;
use std::fs::OpenOptions;
use std::io::{ErrorKind, Read, Write};
use std::os::fd::{AsRawFd, IntoRawFd};
use std::os::unix::fs::FileExt;
use std::os::unix::net::UnixStream;

/// Writes `value` into the slot's cell the way the kernel writes the `s32`
/// behind `OUT_FENCE_PTR`.
fn kernel_writes(slot: &OutFenceSlot, value: i32) {
    let mem = OpenOptions::new()
        .write(true)
        .open("/proc/self/mem")
        .expect("open /proc/self/mem");
    mem.write_all_at(&value.to_ne_bytes(), slot.as_ptr_value())
        .expect("write the cell");
}

/// A connected pair: `(reader, writer)`.
fn pipe() -> (UnixStream, UnixStream) {
    UnixStream::pair().expect("socket pair")
}

#[test]
fn an_empty_slot_reports_no_fence() {
    let slot = Box::new(OutFenceSlot::new());
    assert_eq!(slot.raw(), -1);
    assert!(slot.take_after_ok_commit().is_none());
    assert!(slot.take_after_ok_commit().is_none());
    assert_eq!(slot.raw(), -1);
}

#[test]
fn a_filled_slot_hands_over_an_owned_fd_exactly_once() {
    let (mut reader, writer) = pipe();
    let number = writer.as_raw_fd();
    let slot = Box::new(OutFenceSlot::new());
    kernel_writes(&slot, number);
    // Ownership of the number passes to the slot, as with the kernel.
    let _ = writer.into_raw_fd();
    assert_eq!(slot.raw(), number);

    let owned = slot.take_after_ok_commit().expect("descriptor");
    assert_eq!(owned.as_raw_fd(), number);
    assert_eq!(slot.raw(), -1, "re-armed");
    assert!(
        slot.take_after_ok_commit().is_none(),
        "second take is empty"
    );

    let mut writer = UnixStream::from(owned);
    writer.write_all(b"f").unwrap();
    drop(writer);
    let mut got = Vec::new();
    reader.read_to_end(&mut got).unwrap();
    assert_eq!(got, b"f");
}

#[test]
fn dropping_the_taken_fd_closes_it() {
    let (mut reader, writer) = pipe();
    reader.set_nonblocking(true).unwrap();
    let slot = Box::new(OutFenceSlot::new());
    kernel_writes(&slot, writer.as_raw_fd());
    let _ = writer.into_raw_fd();

    let owned = slot.take_after_ok_commit().expect("descriptor");
    let mut buf = [0u8; 1];
    let open = reader.read(&mut buf).unwrap_err();
    assert_eq!(open.kind(), ErrorKind::WouldBlock, "still open");

    drop(owned);
    assert_eq!(reader.read(&mut buf).unwrap(), 0, "end of file after close");
}

#[test]
fn the_kernel_value_minus_one_means_no_fence() {
    let slot = Box::new(OutFenceSlot::new());
    kernel_writes(&slot, -1);
    assert_eq!(slot.raw(), -1);
    assert!(slot.take_after_ok_commit().is_none());
}

#[test]
fn a_failed_commit_leaves_no_fence() {
    let slot = Box::new(OutFenceSlot::new());
    // The kernel writes -1 back when the ioctl fails.
    kernel_writes(&slot, -1);
    slot.discard_after_failed_commit();
    assert_eq!(slot.raw(), -1);
    assert!(slot.take_after_ok_commit().is_none());
}

#[test]
fn a_taken_slot_can_be_filled_again() {
    let slot = Box::new(OutFenceSlot::new());
    for _ in 0..2 {
        let (mut reader, writer) = pipe();
        kernel_writes(&slot, writer.as_raw_fd());
        let _ = writer.into_raw_fd();
        let owned = slot.take_after_ok_commit().expect("descriptor");
        drop(owned);
        let mut got = Vec::new();
        reader.read_to_end(&mut got).unwrap();
        assert!(got.is_empty());
        assert!(slot.take_after_ok_commit().is_none());
    }
}
