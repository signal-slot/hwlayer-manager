//! Parsing of the recorded `props` dumps and a buffer lookup shared by the
//! fence tests.

use composition_core::planner::BufferLookup;
use composition_core::{BufferId, BufferInfo, Modifier, PixelFormat, Size};
use composition_drm::fence::property_id;

pub type Props = Vec<(u32, Vec<(String, u32)>)>;

/// Plane and CRTC blocks of a `props` dump with `(name, id)` properties.
pub fn parse_props(text: &str) -> (Props, Props) {
    let (mut planes, mut crtcs): (Props, Props) = (Vec::new(), Vec::new());
    // 0 = other, 1 = plane, 2 = crtc
    let mut block = 0;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("plane ") {
            planes.push((rest.split(':').next().unwrap().parse().unwrap(), Vec::new()));
            block = 1;
        } else if let Some(rest) = line.strip_prefix("crtc ") {
            crtcs.push((rest.split(' ').next().unwrap().parse().unwrap(), Vec::new()));
            block = 2;
        } else if !line.starts_with(' ') {
            block = 0;
        } else if let Some((name, rest)) = line.trim().split_once(" (id ") {
            let Some((id, _)) = rest.split_once("):") else {
                continue;
            };
            let entry = (name.to_string(), id.parse().unwrap());
            match block {
                1 => planes.last_mut().unwrap().1.push(entry),
                2 => crtcs.last_mut().unwrap().1.push(entry),
                _ => {}
            }
        }
    }
    (planes, crtcs)
}

pub fn lookup(list: &[(String, u32)], name: &str) -> Option<u32> {
    property_id(list.iter().map(|(n, id)| (n.as_str(), *id)), name)
}

/// Buffer ids `1..=count`: id 1 is `size` XRGB8888, the rest 128x128 ARGB8888.
pub struct Buffers(pub Size, pub u32);

impl BufferLookup for Buffers {
    fn buffer_info(&self, buffer: BufferId) -> Option<BufferInfo> {
        if !(1..=self.1).contains(&buffer.0) {
            return None;
        }
        let (size, format) = if buffer.0 == 1 {
            (self.0, PixelFormat::XRGB8888)
        } else {
            (Size::new(128, 128), PixelFormat::ARGB8888)
        };
        Some(BufferInfo {
            size,
            format,
            modifier: Modifier::LINEAR,
        })
    }
}
