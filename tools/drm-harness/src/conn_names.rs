//! Connector names as the kernel writes them, and matching of `--connector`.

use drm::control::connector::Interface;

/// The kernel's name of a connector type (`HDMI-A`, `DP`, `eDP`), as in
/// `/sys/class/drm/card0-HDMI-A-1`; the `Debug` text of the enum is not it.
pub fn interface_name(interface: Interface) -> String {
    use Interface as I;
    match interface {
        I::VGA => "VGA".into(),
        I::DVII => "DVI-I".into(),
        I::DVID => "DVI-D".into(),
        I::DVIA => "DVI-A".into(),
        I::SVideo => "SVIDEO".into(),
        I::NinePinDIN => "DIN".into(),
        I::DisplayPort => "DP".into(),
        I::HDMIA => "HDMI-A".into(),
        I::HDMIB => "HDMI-B".into(),
        I::EmbeddedDisplayPort => "eDP".into(),
        other => format!("{other:?}"),
    }
}

/// Whether the connector `name` is the one asked for: `want` is a prefix of
/// it, ignoring case and dashes, so `HDMI-A-1`, `HDMIA-1` and `hdmi` all
/// match `HDMI-A-1`. The prefix may not cut a connector index in half:
/// `DP-1` asks for connector 1, so it does not match `DP-11`.
pub fn connector_matches(name: &str, want: &str) -> bool {
    let squash = |text: &str| {
        text.chars()
            .filter(|c| *c != '-')
            .flat_map(char::to_lowercase)
            .collect::<String>()
    };
    let name = squash(name);
    let want = squash(want);
    let Some(rest) = name.strip_prefix(&want) else {
        return false;
    };
    // `want` may end at the whole name or before an index (`DP` for `DP-11`);
    // stopping inside an index would make `DP-1` pick `DP-11`.
    !want.ends_with(char::is_numeric) || !rest.starts_with(char::is_numeric)
}

/// The outcome of choosing a connector for `--connector`.
#[derive(Debug, PartialEq, Eq)]
pub struct Pick<'a> {
    /// Position and name of the first match, if any.
    pub chosen: Option<(usize, &'a str)>,
    /// Every other match, in the order given.
    pub others: Vec<&'a str>,
}

impl Pick<'_> {
    /// The warning for several matches, `None` for zero or one.
    pub fn warning(&self, want: &str) -> Option<String> {
        let (_, name) = self.chosen?;
        if self.others.is_empty() {
            return None;
        }
        Some(format!(
            "warning: --connector {want} matches {} connectors; using {name}, ignoring {}",
            self.others.len() + 1,
            self.others.join(", ")
        ))
    }
}

/// Picks the first of `names` that `want` matches (see [`connector_matches`])
/// and lists the other matches.
pub fn pick<'a>(names: impl IntoIterator<Item = &'a str>, want: &str) -> Pick<'a> {
    let mut chosen = None;
    let mut others = Vec::new();
    for (index, name) in names.into_iter().enumerate() {
        if connector_matches(name, want) {
            if chosen.is_none() {
                chosen = Some((index, name));
            } else {
                others.push(name);
            }
        }
    }
    Pick { chosen, others }
}

/// The error for a `want` that matched nothing: lists the available names,
/// and says to drop a `cardN-` prefix, which the harness does not use.
pub fn no_match_message<'a>(
    names: impl IntoIterator<Item = &'a str>,
    want: &str,
    what: &str,
) -> String {
    let names: Vec<&str> = names.into_iter().collect();
    let mut text = format!("no connected {what} matches {want}");
    if names.is_empty() {
        text.push_str("; no connectors are available");
    } else {
        text.push_str(&format!("; available: {}", names.join(", ")));
    }
    if let Some(rest) = strip_card_prefix(want) {
        text.push_str(&format!(
            "; drop the card prefix: the harness uses the kernel connector name \
             without `cardN-`, so write {rest}"
        ));
    }
    text
}

/// `want` without a leading `card<digits>-`, if it has one.
fn strip_card_prefix(want: &str) -> Option<&str> {
    let rest = want.strip_prefix("card")?;
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    rest[digits..].strip_prefix('-')
}

#[cfg(test)]
mod tests {
    use super::*;
    use Interface as I;

    /// Each connector type as the kernel's `drm_connector.c` names it. That
    /// is the name `/sys/class/drm/card<N>-<name>-<index>` uses; the `Debug`
    /// text of a variant matches only when it happens to read the same.
    #[test]
    fn connectors_are_named_as_the_kernel_does() {
        let kernel = [
            (I::Unknown, "Unknown"),
            (I::VGA, "VGA"),
            (I::DVII, "DVI-I"),
            (I::DVID, "DVI-D"),
            (I::DVIA, "DVI-A"),
            (I::Composite, "Composite"),
            (I::SVideo, "SVIDEO"),
            (I::LVDS, "LVDS"),
            (I::Component, "Component"),
            (I::NinePinDIN, "DIN"),
            (I::DisplayPort, "DP"),
            (I::HDMIA, "HDMI-A"),
            (I::HDMIB, "HDMI-B"),
            (I::TV, "TV"),
            (I::EmbeddedDisplayPort, "eDP"),
            (I::Virtual, "Virtual"),
            (I::DSI, "DSI"),
            (I::DPI, "DPI"),
            (I::Writeback, "Writeback"),
            (I::SPI, "SPI"),
            (I::USB, "USB"),
        ];
        for (interface, name) in kernel {
            assert_eq!(interface_name(interface), name, "{interface:?}");
        }
    }

    /// The drm crate copies its names from the kernel. For every connector
    /// type id a driver can report, the harness must land on the same name,
    /// so a variant added to the enum cannot slip through the `Debug`
    /// fallback with a name the kernel never writes.
    #[test]
    fn connector_type_ids_agree_with_the_drm_crates_table() {
        for id in 0..=64 {
            let interface = I::from(id);
            assert_eq!(
                interface_name(interface),
                interface.as_str(),
                "type id {id}"
            );
        }
    }

    /// A connector type the drm crate does not know arrives as `Unknown`:
    /// the harness then asks for a sysfs name that cannot exist, instead of
    /// inventing a plausible one from a number it cannot name.
    #[test]
    fn an_unknown_connector_type_maps_to_unknown() {
        assert_eq!(I::from(u32::MAX), I::Unknown);
        assert_eq!(interface_name(I::Unknown), "Unknown");
    }

    /// The harness names a connector `<type>-<index>` (session.rs), and a
    /// reader adds the card number to reach the sysfs directory. The card
    /// number never changes the connector part, and every connector index
    /// names like index 1.
    #[test]
    fn connector_names_compose_sysfs_names_on_any_card_and_index() {
        assert_eq!(
            format!("card1-{}-2", interface_name(I::HDMIA)),
            "card1-HDMI-A-2"
        );
        assert_eq!(
            format!("card0-{}-1", interface_name(I::SVideo)),
            "card0-SVIDEO-1"
        );
        assert_eq!(
            format!("card2-{}-3", interface_name(I::Writeback)),
            "card2-Writeback-3"
        );
    }

    #[test]
    fn connector_requests_match_by_prefix() {
        assert!(connector_matches("HDMI-A-1", "HDMI-A-1"));
        assert!(connector_matches("HDMI-A-1", "hdmi"));
        assert!(connector_matches("HDMI-A-1", "HDMIA-1"));
        assert!(connector_matches("DP-2", "dp"));
        assert!(connector_matches("eDP-1", "eDP"));
        assert!(connector_matches("DVI-D-2", "DVID-2")); // the Debug spelling matches too
        assert!(connector_matches("HDMI-A-2", "HDMI-A")); // any HDMI-A connector
        assert!(!connector_matches("HDMI-A-2", "HDMI-A-1"));
        assert!(!connector_matches("DP-3", "DP-2")); // connector index 3 is not 2
        assert!(!connector_matches("DP-1", "eDP"));
        assert!(!connector_matches("HDMI-B-1", "HDMI-A")); // HDMI-B is not HDMI-A
    }

    /// The prefix rule must not cut a connector index in half: `DP-1` asks
    /// for connector 1, not for connector 11.
    #[test]
    fn a_request_never_matches_a_longer_connector_index() {
        assert!(!connector_matches("DP-11", "DP-1"));
        assert!(!connector_matches("HDMI-A-12", "HDMI-A-1"));
        assert!(!connector_matches("DP-101", "DP-10"));
        // A type name still matches every index of that type, and `DP-`
        // squashes to `dp`, so it stays a type name, not an index prefix.
        assert!(connector_matches("DP-11", "DP"));
        assert!(connector_matches("DP-11", "DP-"));
        assert!(connector_matches("DP-11", "DP-11"));
    }

    const TWO_HDMI: [&str; 3] = ["DSI-1", "HDMI-A-1", "HDMI-A-2"];

    #[test]
    fn pick_one_match() {
        let got = pick(TWO_HDMI, "HDMI-A-2");
        assert_eq!(got.chosen, Some((2, "HDMI-A-2")));
        assert!(got.others.is_empty());
        assert_eq!(got.warning("HDMI-A-2"), None);
    }

    #[test]
    fn pick_several_matches_keeps_order() {
        let got = pick(["HDMI-A-2", "DP-1", "HDMI-A-1", "HDMI-A-3"], "HDMI");
        assert_eq!(got.chosen, Some((0, "HDMI-A-2")));
        assert_eq!(got.others, ["HDMI-A-1", "HDMI-A-3"]);
        let warning = got.warning("HDMI").unwrap();
        assert!(warning.contains("using HDMI-A-2"), "{warning}");
        assert!(warning.contains("HDMI-A-1, HDMI-A-3"), "{warning}");
    }

    #[test]
    fn pick_no_match_lists_available() {
        let got = pick(TWO_HDMI, "DP");
        assert_eq!(got.chosen, None);
        let message = no_match_message(TWO_HDMI, "DP", "connector");
        assert!(
            message.contains("available: DSI-1, HDMI-A-1, HDMI-A-2"),
            "{message}"
        );
        assert!(!message.contains("card"), "{message}");
        assert!(no_match_message([], "DP", "connector").contains("no connectors"));
    }

    #[test]
    fn pick_no_match_with_card_prefix_hints() {
        let want = "card0-HDMI-A-1";
        assert_eq!(pick(TWO_HDMI, want).chosen, None);
        let message = no_match_message(TWO_HDMI, want, "connector");
        assert!(message.contains("drop the card prefix"), "{message}");
        assert!(message.contains("write HDMI-A-1"), "{message}");
        // Not a cardN- prefix: no hint.
        for plain in ["card-X", "cardx-1", "card0", "DP"] {
            let message = no_match_message(TWO_HDMI, plain, "connector");
            assert!(
                !message.contains("drop the card prefix"),
                "{plain}: {message}"
            );
        }
    }
}
