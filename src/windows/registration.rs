//! Doorman's place among the browsers of the current user, which Settings
//! lists. No administrator is needed for it.

use super::registry::Registry;
use std::{
    io,
    path::{Path, PathBuf},
    ptr::null,
};
use windows_sys::Win32::UI::Shell::{
    SHCNE_ASSOCCHANGED, SHCNF_FLUSH, SHCNF_IDLIST, SHChangeNotify,
};

/// What Settings lists it as.
pub const NAME: &str = "Doorman";

/// What Windows calls a link or page that Doorman opens.
pub const KIND: &str = "Doorman.Link";

const DESCRIPTION: &str = "Pick the browser and profile for every link you open";

/// The key of [`KIND`].
const KIND_KEY: &str = r"Software\Classes\Doorman.Link";

/// The key that says what Doorman is and opens.
const BROWSER_KEY: &str = r"Software\Clients\StartMenuInternet\Doorman";

/// The key that lists where each app says that.
const APPS_KEY: &str = r"Software\RegisteredApplications";

/// Register `program` as a browser.
pub fn add(registry: &Registry, program: &Path) -> io::Result<()> {
    let program = program.to_str().ok_or(io::ErrorKind::InvalidFilename)?;
    add_kind(registry, program)?;
    add_browser(registry, program)?;
    // Last, as it is what makes Windows look at the others.
    registry.set(APPS_KEY, NAME, &format!(r"{BROWSER_KEY}\Capabilities"))?;
    tell_windows();
    Ok(())
}

/// Take away all that [`add`] wrote.
pub fn remove(registry: &Registry) -> io::Result<()> {
    registry.remove(APPS_KEY, NAME)?;
    registry.remove_key(BROWSER_KEY)?;
    registry.remove_key(KIND_KEY)?;
    tell_windows();
    Ok(())
}

/// The program registered, if one is.
pub fn program(registry: &Registry) -> Option<PathBuf> {
    let command = registry.get(&format!(r"{KIND_KEY}\shell\open\command"), "")?;
    command.split('"').nth(1).map(PathBuf::from)
}

fn add_kind(registry: &Registry, program: &str) -> io::Result<()> {
    let set = |key: &str, name, text: &str| registry.set(&format!("{KIND_KEY}{key}"), name, text);
    set("", "", "Web page")?;
    set("", "URL Protocol", "")?;
    // Without a name here, Windows asks whether to open with "doorman.exe".
    set(r"\Application", "ApplicationName", NAME)?;
    set(r"\DefaultIcon", "", &icon(program))?;
    set(r"\shell\open\command", "", &format!(r#""{program}" "%1""#))
}

fn add_browser(registry: &Registry, program: &str) -> io::Result<()> {
    let set =
        |key: &str, name, text: &str| registry.set(&format!("{BROWSER_KEY}{key}"), name, text);
    set("", "", NAME)?;
    set(r"\DefaultIcon", "", &icon(program))?;
    set(r"\shell\open\command", "", &format!(r#""{program}""#))?;
    set(r"\Capabilities", "ApplicationName", NAME)?;
    set(r"\Capabilities", "ApplicationDescription", DESCRIPTION)?;
    set(r"\Capabilities", "ApplicationIcon", &icon(program))?;
    set(r"\Capabilities\Startmenu", "StartMenuInternet", NAME)?;
    for scheme in ["http", "https"] {
        set(r"\Capabilities\URLAssociations", scheme, KIND)?;
    }
    for ending in [".htm", ".html"] {
        set(r"\Capabilities\FileAssociations", ending, KIND)?;
    }
    Ok(())
}

/// The first picture in `program`.
fn icon(program: &str) -> String {
    format!("{program},0")
}

/// Have Windows read again what opens what.
fn tell_windows() {
    // SAFETY: this message carries nothing.
    unsafe {
        SHChangeNotify(
            SHCNE_ASSOCCHANGED as i32,
            SHCNF_IDLIST | SHCNF_FLUSH,
            null(),
            null(),
        )
    };
}

#[cfg(test)]
mod tests {
    use super::{super::testing::ScratchRegistry, *};

    #[test]
    fn registers_a_browser_that_windows_can_follow() {
        let registry = ScratchRegistry::new("registers");
        let app = Path::new(r"C:\Program Files\é\Doorman.exe");
        add(&registry, app).unwrap();
        let about = registry.get(APPS_KEY, NAME).unwrap();
        assert_eq!(registry.get(&about, "ApplicationName").unwrap(), NAME);
        let icon = registry.get(&about, "ApplicationIcon").unwrap();
        assert_eq!(icon, r"C:\Program Files\é\Doorman.exe,0");
        // Settings leaves out an app without one.
        assert!(registry.get(&about, "ApplicationDescription").is_some());
        for (list, name) in [
            ("URLAssociations", "http"),
            ("URLAssociations", "https"),
            ("FileAssociations", ".htm"),
            ("FileAssociations", ".html"),
        ] {
            let kind = registry.get(&format!(r"{about}\{list}"), name).unwrap();
            let command = format!(r"Software\Classes\{kind}\shell\open\command");
            let command = registry.get(&command, "").unwrap();
            assert_eq!(command, r#""C:\Program Files\é\Doorman.exe" "%1""#);
        }
        assert_eq!(program(&registry).unwrap(), app);
    }

    #[test]
    fn leaves_nothing_behind_but_what_others_wrote() {
        let registry = ScratchRegistry::new("leaves-nothing");
        registry.set(APPS_KEY, "Other", "x").unwrap();
        add(&registry, Path::new(r"C:\Doorman.exe")).unwrap();
        remove(&registry).unwrap();
        assert_eq!(registry.get(APPS_KEY, NAME), None);
        assert_eq!(registry.get(BROWSER_KEY, ""), None);
        assert_eq!(registry.get(KIND_KEY, ""), None);
        assert_eq!(program(&registry), None);
        assert_eq!(registry.get(APPS_KEY, "Other").unwrap(), "x");
    }
}
