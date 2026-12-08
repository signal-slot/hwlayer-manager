//! [`OutFenceRequest::apply`] puts the `OUT_FENCE_PTR` entry into the atomic
//! request (`docs/sync-fences.md` §3.2).
//!
//! `drm` 0.15 keeps the fields of `AtomicModeReq` private and has no
//! accessor, so the request is read through its derived `Debug` output:
//! the lists `objects`, `count_props_per_object`, `props` and `values`.
//! That ties these tests to the field names of the pinned `drm` version.
//!
//! Host tests only: no DRM device, not a hardware or vkms result.

use composition_core::OutputId;
use composition_drm::fence::{FenceTable, Purpose};
use composition_drm::outfence::{OutFenceRequest, OutFences};
use drm::control::atomic::AtomicModeReq;

const CRTC: OutputId = OutputId(31);
const OUT_PROP: u32 = 27;

/// The numbers in the list printed for `field`, in order.
fn numbers(request: &AtomicModeReq, field: &str) -> Vec<u64> {
    let text = format!("{request:?}");
    let start = text
        .find(&format!("{field}: ["))
        .unwrap_or_else(|| panic!("no field {field} in {text}"));
    let list = &text[start + field.len() + 3..];
    let list = &list[..list.find(']').expect("the list ends")];
    list.split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap())
        .collect()
}

fn out_fence_request(outs: &OutFences) -> OutFenceRequest {
    let mut table = FenceTable::new();
    table.set_output(CRTC, Some(OUT_PROP));
    outs.request(&table, CRTC, Purpose::Commit)
        .unwrap()
        .expect("the CRTC lists OUT_FENCE_PTR")
}

#[test]
fn apply_adds_one_entry_on_the_crtc_with_the_cell_address() {
    let outs = OutFences::new();
    let out = out_fence_request(&outs);
    let mut request = AtomicModeReq::new();
    assert!(numbers(&request, "objects").is_empty());

    out.apply(&mut request);

    let p = out.property();
    assert_ne!(p.value, 0, "the kernel refuses a null OUT_FENCE_PTR");
    assert_eq!(numbers(&request, "objects"), [u64::from(CRTC.0)]);
    assert_eq!(numbers(&request, "count_props_per_object"), [1]);
    assert_eq!(numbers(&request, "props"), [u64::from(OUT_PROP)]);
    assert_eq!(numbers(&request, "values"), [p.value]);
}

#[test]
fn applying_twice_keeps_one_entry() {
    let outs = OutFences::new();
    let out = out_fence_request(&outs);
    let mut request = AtomicModeReq::new();
    out.apply(&mut request);
    out.apply(&mut request);
    assert_eq!(numbers(&request, "count_props_per_object"), [1]);
    assert_eq!(numbers(&request, "props"), [u64::from(OUT_PROP)]);
    assert_eq!(numbers(&request, "values"), [out.property().value]);
}

#[test]
fn apply_leaves_other_entries_of_the_request_alone() {
    let outs = OutFences::new();
    let out = out_fence_request(&outs);
    let mut request = AtomicModeReq::new();
    let plane = drm::control::RawResourceHandle::new(40).unwrap();
    let prop = drm::control::from_u32::<drm::control::property::Handle>(9).unwrap();
    request.add_raw_property(plane, prop, 123);

    out.apply(&mut request);

    assert_eq!(numbers(&request, "objects"), [u64::from(CRTC.0), 40]);
    assert_eq!(numbers(&request, "count_props_per_object"), [1, 1]);
    assert_eq!(numbers(&request, "props"), [u64::from(OUT_PROP), 9]);
    assert_eq!(numbers(&request, "values"), [out.property().value, 123]);
}
