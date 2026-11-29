//! `drm-harness fence-caps`: which planes list `IN_FENCE_FD` and which
//! CRTCs list `OUT_FENCE_PTR` (docs/sync-fences.md §3.2).
//!
//! The decision is composition-drm's own: a property counts as present
//! when [`composition_drm::fence::property_id`] finds it by name, the same
//! call the backend makes when it discovers fences. Only presence of the
//! property is reported; it does not say the driver honours a fence.
//!
//! [`caps`] and [`lines`] are pure and are tested on recorded topologies
//! (`tests/fence_caps.rs`). [`probe`] is the only part that opens a device;
//! no test runs it.

use std::fs::OpenOptions;
use std::io;
use std::os::fd::OwnedFd;
use std::path::Path;

use composition_drm::fence::{property_id, IN_FENCE_FD, OUT_FENCE_PTR};
use composition_drm::Card;
use drm::control::{Device as ControlDevice, ResourceHandle};
use drm::{ClientCapability, Device as BasicDevice};

/// One plane or CRTC with the `(name, property id)` pairs it lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Object {
    /// The KMS object id.
    pub id: u32,
    /// Its properties, by name.
    pub properties: Vec<(String, u32)>,
}

/// The planes and CRTCs of one DRM device, with their properties.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Topology {
    /// Every plane, in the order the device lists them.
    pub planes: Vec<Object>,
    /// Every CRTC, in the order the device lists them.
    pub crtcs: Vec<Object>,
}

/// Fence property presence of one object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cap {
    /// The KMS object id.
    pub id: u32,
    /// Whether the object lists the property.
    pub present: bool,
}

/// Fence property presence of a whole topology.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FenceCaps {
    /// `IN_FENCE_FD` per plane.
    pub planes: Vec<Cap>,
    /// `OUT_FENCE_PTR` per CRTC.
    pub crtcs: Vec<Cap>,
}

fn cap(object: &Object, name: &str) -> Cap {
    let found = property_id(
        object.properties.iter().map(|(n, id)| (n.as_str(), *id)),
        name,
    );
    Cap {
        id: object.id,
        present: found.is_some(),
    }
}

/// Whether each plane lists `IN_FENCE_FD` and each CRTC `OUT_FENCE_PTR`.
pub fn caps(topology: &Topology) -> FenceCaps {
    FenceCaps {
        planes: topology
            .planes
            .iter()
            .map(|o| cap(o, IN_FENCE_FD))
            .collect(),
        crtcs: topology
            .crtcs
            .iter()
            .map(|o| cap(o, OUT_FENCE_PTR))
            .collect(),
    }
}

fn yes_no(present: bool) -> &'static str {
    if present {
        "yes"
    } else {
        "no"
    }
}

/// The report, one line per object: `plane <id>: IN_FENCE_FD yes|no`, then
/// `crtc <id>: OUT_FENCE_PTR yes|no`.
pub fn lines(caps: &FenceCaps) -> Vec<String> {
    let planes = caps
        .planes
        .iter()
        .map(|c| format!("plane {}: {IN_FENCE_FD} {}", c.id, yes_no(c.present)));
    let crtcs = caps
        .crtcs
        .iter()
        .map(|c| format!("crtc {}: {OUT_FENCE_PTR} {}", c.id, yes_no(c.present)));
    planes.chain(crtcs).collect()
}

fn properties<H: ResourceHandle>(card: &Card, handle: H) -> io::Result<Vec<(String, u32)>> {
    let set = card.get_properties(handle)?;
    let mut named = Vec::new();
    for (prop, _) in set.iter() {
        let info = card.get_property(*prop)?;
        named.push((
            info.name().to_string_lossy().into_owned(),
            u32::from(info.handle()),
        ));
    }
    Ok(named)
}

/// Reads the topology of `device`. Needs no DRM master: the descriptor
/// asks for universal planes and atomic properties, then only reads.
pub fn probe(device: &Path) -> io::Result<Topology> {
    let file = OpenOptions::new().read(true).write(true).open(device)?;
    let card = Card::from_fd(OwnedFd::from(file));
    card.set_client_capability(ClientCapability::UniversalPlanes, true)?;
    card.set_client_capability(ClientCapability::Atomic, true)?;
    let mut topology = Topology::default();
    for plane in card.plane_handles()? {
        topology.planes.push(Object {
            id: u32::from(plane),
            properties: properties(&card, plane)?,
        });
    }
    for crtc in card.resource_handles()?.crtcs() {
        topology.crtcs.push(Object {
            id: u32::from(*crtc),
            properties: properties(&card, *crtc)?,
        });
    }
    Ok(topology)
}
