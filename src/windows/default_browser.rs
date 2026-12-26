//! Becoming the default browser. Windows lets no program make itself that,
//! only show the page of Settings where the user can.

use super::{
    registration::{self, KIND, NAME},
    registry::Registry,
    wide,
};
use std::{io, path::Path, ptr::null};
use windows_sys::Win32::UI::Shell::{ASSOCF_IS_PROTOCOL, ASSOCSTR_PROGID, AssocQueryStringW};

/// Register `program`, and have `open` open Doorman's page in Settings
/// unless it `is_default` already.
pub fn offer(
    registry: &Registry,
    program: &Path,
    is_default: bool,
    open: impl FnOnce(&str) -> io::Result<()>,
) -> io::Result<()> {
    if !another_is_registered(registry, program) {
        registration::add(registry, program)?;
    }
    if is_default {
        return Ok(());
    }
    // Before April 2023's Windows 11, Settings opens its list of all apps.
    open(&format!("ms-settings:defaultapps?registeredAppUser={NAME}"))
}

/// Whether links go to a copy other than `program`. An installed one is not
/// to lose them to one just tried out.
fn another_is_registered(registry: &Registry, program: &Path) -> bool {
    registration::program(registry).is_some_and(|other| other != program && other.exists())
}

/// Whether web links, http and https alike, go to Doorman.
pub fn is_doorman() -> bool {
    ["http", "https"]
        .iter()
        .all(|scheme| kind_of(scheme).is_some_and(|kind| kind == KIND))
}

/// What Windows calls the links of `scheme`, which says what opens them.
fn kind_of(scheme: &str) -> Option<String> {
    let scheme = wide(scheme);
    let mut kind = [0u16; 256];
    let mut len = kind.len() as u32;
    // SAFETY: `scheme` ends in a zero, and `len` is that of `kind`.
    let found = unsafe {
        AssocQueryStringW(
            ASSOCF_IS_PROTOCOL,
            ASSOCSTR_PROGID,
            scheme.as_ptr(),
            null(),
            kind.as_mut_ptr(),
            &mut len,
        )
    };
    let kind = kind.split(|&unit| unit == 0).next()?;
    (found == 0).then(|| String::from_utf16_lossy(kind))
}

#[cfg(test)]
mod tests {
    use super::{super::testing::ScratchRegistry, *};
    use std::env;

    const PAGE: &str = "ms-settings:defaultapps?registeredAppUser=Doorman";

    /// What is opened when `program` offers itself.
    fn offered(registry: &Registry, program: &Path, is_default: bool) -> Option<String> {
        let mut opened = None;
        let open = |page: &str| {
            opened = Some(page.to_string());
            Ok(())
        };
        offer(registry, program, is_default, open).unwrap();
        opened
    }

    #[test]
    fn registers_and_opens_settings_unless_it_is_the_default() {
        let registry = ScratchRegistry::new("offers");
        let program = Path::new(r"C:\Doorman.exe");
        assert_eq!(offered(&registry, program, false).unwrap(), PAGE);
        assert_eq!(registration::program(&registry).unwrap(), program);
        assert_eq!(offered(&registry, program, true), None);
    }

    #[test]
    fn takes_links_only_from_a_copy_that_is_gone() {
        let registry = ScratchRegistry::new("takes-links");
        let (gone, new) = (Path::new(r"C:\gone\a.exe"), Path::new(r"C:\new\b.exe"));
        registration::add(&registry, gone).unwrap();
        offered(&registry, new, true);
        assert_eq!(registration::program(&registry).unwrap(), new);
        let there = env::current_exe().unwrap();
        registration::add(&registry, &there).unwrap();
        offered(&registry, new, true);
        assert_eq!(registration::program(&registry).unwrap(), there);
    }

    #[test]
    fn knows_what_opens_links() {
        assert_eq!(kind_of("doorman-no-such-scheme"), None);
        let browser = kind_of("http").expect("Windows brings one");
        assert_ne!(browser, "");
        let both = ["http", "https"].map(|scheme| kind_of(scheme).as_deref() == Some(KIND));
        assert_eq!(is_doorman(), both == [true, true]);
    }
}
