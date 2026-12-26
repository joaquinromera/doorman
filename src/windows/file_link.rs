//! Links to files, which Windows gives as paths.

use std::path::Path;

/// The link to the file at `path`, if that says where from the drive or the
/// server on.
pub fn to(path: &str) -> Option<String> {
    if !Path::new(path).is_absolute() {
        return None;
    }
    let path = path.replace('\\', "/");
    // On a server, the path starts with the slashes the link needs.
    let start = if path.starts_with("//") {
        "file:"
    } else {
        "file:///"
    };
    Some(path.bytes().fold(start.into(), with_byte))
}

/// `link` with one more byte of a path, escaped unless it stands for itself.
/// Windows's own function for this does not escape all letters as UTF-8.
fn with_byte(link: String, byte: u8) -> String {
    if byte.is_ascii_alphanumeric() || b"/:-._~".contains(&byte) {
        format!("{link}{}", char::from(byte))
    } else {
        format!("{link}%{byte:02X}")
    }
}

#[cfg(test)]
mod tests {
    use super::to;

    #[test]
    fn leads_to_files_on_drives_and_servers() {
        let link = |path| to(path).unwrap();
        let escaped = "file:///C:/a%20b/100%25%231.html";
        assert_eq!(link(r"C:\a b\100%#1.html"), escaped);
        assert_eq!(
            link(r"\\server\share\a-b.htm"),
            "file://server/share/a-b.htm"
        );
        assert_eq!(link(r"C:\é\Д.html"), "file:///C:/%C3%A9/%D0%94.html");
    }

    #[test]
    fn leads_nowhere_without_the_whole_path() {
        assert_eq!(to("page.html"), None);
        assert_eq!(to(r"C:page.html"), None);
    }
}
