//! F3b bad-descriptor cases. Host tests only: no device is opened.

#[path = "../src/fence_badfd.rs"]
#[allow(dead_code)]
mod fence_badfd;

use std::io;
use std::os::fd::AsRawFd;

use fence_badfd::*;

#[test]
fn the_cases_are_labelled_and_never_minus_one() {
    let c = cases(4000);
    let labels: Vec<_> = c.iter().map(|c| c.label).collect();
    assert_eq!(labels, ["negative", "closed", "not-sync-file"]);
    assert_eq!(c[0].raw_value, -2);
    assert_eq!(c[1].raw_value, 4000);
    assert!(c.iter().all(|c| c.raw_value != -1));
    assert_eq!(c[2].with_value(7).raw_value, 7);
}

#[test]
fn classification_names_errnos() {
    assert_eq!(classify(Ok(())), Outcome::Accepted);
    let e = |n| classify(Err(io::Error::from_raw_os_error(n)));
    assert_eq!(e(22), Outcome::Refused(22));
    assert_eq!(e(22).name(), "EINVAL");
    assert_eq!(e(9).name(), "EBADF");
    assert_eq!(e(1).name(), "errno 1");
    assert_eq!(Outcome::Accepted.name(), "accepted");
    assert!(e(22).is_refused());
    assert!(!Outcome::Accepted.is_refused());
    assert_eq!(classify(Err(io::Error::other("x"))), Outcome::Refused(0));
}

#[test]
fn triples_append_the_raw_value() {
    let base = [(10, 20, 1), (11, 21, 2)];
    let t = request_triples(30, 40, -2, &base);
    assert_eq!(&t[..2], &base);
    assert_eq!(t[2], (30, 40, (-2i64) as u64));
    assert_eq!(request_triples(30, 40, 5, &[]), vec![(30, 40, 5)]);
}

#[test]
fn a_request_can_be_built() {
    let _ = test_only_request(30, 40, -2, &[(10, 20, 1)]);
    let _ = test_only_request(0, 0, -2, &[]);
}

#[test]
fn the_not_sync_file_descriptor_is_open() {
    let fd = not_sync_file_fd().unwrap();
    assert!(fd.as_raw_fd() >= 0);
}
