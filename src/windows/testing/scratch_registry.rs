//! A place of a test's own in the registry.

use super::super::registry::Registry;
use std::{ops::Deref, process, ptr::null_mut};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, RegCloseKey, RegCreateKeyW, RegDeleteTreeW,
};

/// Removed with all in it when dropped. Code under test gets the open key,
/// not where it is: broken, as mutation testing makes it, it could otherwise
/// remove the keys of the user who runs the tests.
pub struct ScratchRegistry {
    path: Vec<u16>,
    key: HKEY,
    registry: Registry,
}

impl ScratchRegistry {
    pub fn new(test: &str) -> Self {
        let path = format!("Software\\Doorman test {test} {}\0", process::id());
        // Not with `wide`, which mutation testing breaks as well.
        let path: Vec<u16> = path.encode_utf16().collect();
        let mut key = null_mut();
        // SAFETY: `path` ends in a zero, and `key` is there to write to.
        let made = unsafe { RegCreateKeyW(HKEY_CURRENT_USER, path.as_ptr(), &mut key) };
        assert_eq!(made, 0);
        let registry = Registry::below(key);
        Self {
            path,
            key,
            registry,
        }
    }
}

impl Deref for ScratchRegistry {
    type Target = Registry;

    fn deref(&self) -> &Registry {
        &self.registry
    }
}

impl Drop for ScratchRegistry {
    fn drop(&mut self) {
        // SAFETY: made in `new`, where `path` got its zero and its name.
        unsafe {
            RegCloseKey(self.key);
            RegDeleteTreeW(HKEY_CURRENT_USER, self.path.as_ptr());
        }
    }
}
