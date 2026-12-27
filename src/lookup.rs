use uiicons::EmbeddedIcons;

/// SVG returned when the requested name is missing.
pub(crate) const NOT_FOUND_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="9"/><path d="M9 9l6 6M15 9l-6 6"/></svg>"#;

/// Icon name carried by a custom-protocol path such as `/home.svg`.
///
/// Percent-encoding is decoded. A trailing `.svg` is removed. Empty names and
/// `.` / `..` segments are rejected.
pub(crate) fn icon_name_from_path(path: &str) -> Option<String> {
    let path = path.split(['?', '#']).next().unwrap_or(path);
    let decoded = percent_decode(path);
    let decoded = decoded.trim_matches('/');
    if decoded.is_empty() {
        return None;
    }
    let name = decoded.strip_suffix(".svg").unwrap_or(decoded);
    if name.is_empty()
        || name
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return None;
    }
    Some(name.to_string())
}

/// SVG bytes for a protocol path, if that name resolves to one icon.
pub(crate) fn bytes_for<'a>(icons: &'a EmbeddedIcons, path: &str) -> Option<&'a [u8]> {
    let name = icon_name_from_path(path)?;
    icons.get(&name)
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let Some(value) = hex_byte(bytes[index + 1], bytes[index + 2]) {
                out.push(value);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_byte(hi: u8, lo: u8) -> Option<u8> {
    Some((hex_nibble(hi)? << 4) | hex_nibble(lo)?)
}

fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uiicons::{IconPackBuilder, IconSpec};

    fn pack() -> EmbeddedIcons {
        let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"></svg>"#;
        let mut builder = IconPackBuilder::new();
        builder
            .add(IconSpec {
                key: "home",
                svg,
                provider: "lucide",
                kind: "default",
                icon: "house",
                aliases: &["house-home"],
                auto_aliases: &[],
            })
            .expect("home");
        builder
            .add(IconSpec {
                key: "act_accessible",
                svg,
                provider: "google",
                kind: "sharp",
                icon: "action/accessible",
                aliases: &[],
                auto_aliases: &[],
            })
            .expect("accessible");
        builder.finish().expect("pack")
    }

    #[test]
    fn paths_decode_to_icon_names() {
        assert_eq!(icon_name_from_path("/home.svg").as_deref(), Some("home"));
        assert_eq!(
            icon_name_from_path("/lucide%3Ahouse.svg").as_deref(),
            Some("lucide:house")
        );
        assert_eq!(
            icon_name_from_path("/action/accessible.svg").as_deref(),
            Some("action/accessible")
        );
        assert_eq!(icon_name_from_path("/../secret.svg"), None);
        assert_eq!(icon_name_from_path("/.svg"), None);
        assert_eq!(icon_name_from_path("/"), None);
    }

    #[test]
    fn lookup_uses_uiicons_aliases() {
        let icons = pack();
        let home = bytes_for(&icons, "/home.svg").expect("home");
        let alias = bytes_for(&icons, "/house-home.svg").expect("alias");
        let qualified = bytes_for(&icons, "/lucide:house.svg").expect("qualified");
        assert!(std::ptr::eq(home, alias));
        assert!(std::ptr::eq(home, qualified));
        assert!(bytes_for(&icons, "/missing.svg").is_none());
        assert!(bytes_for(&icons, "/google:sharp:action/accessible.svg").is_some());
    }
}
