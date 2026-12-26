//! What is kept in the Windows registry, below one of its keys.

use super::wide;
use std::{io, ptr::null_mut};
use windows_sys::Win32::{
    Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR},
    System::Registry::{
        HKEY, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegDeleteKeyValueW,
        RegDeleteTreeW, RegGetValueW, RegSetKeyValueW,
    },
};

/// The keys below one that is open. Nothing here reaches outside it.
pub struct Registry(HKEY);

impl Registry {
    /// What Windows keeps for the current user.
    pub fn of_this_user() -> Self {
        Self(HKEY_CURRENT_USER)
    }

    /// The keys below `open`, a key that stays open while this is used.
    #[cfg(test)]
    pub fn below(open: HKEY) -> Self {
        Self(open)
    }

    /// Write `text` as `name` in `key`, which is made if missing. The empty
    /// name is the default value of the key.
    pub fn set(&self, key: &str, name: &str, text: &str) -> io::Result<()> {
        let (key, name, text) = (wide(key), wide(name), wide(text));
        let size = size_of_val(text.as_slice()) as u32;
        // SAFETY: all end in a zero and outlive the call, and `size` is that
        // of `text`.
        result(unsafe {
            RegSetKeyValueW(
                self.0,
                key.as_ptr(),
                name.as_ptr(),
                REG_SZ,
                text.as_ptr().cast(),
                size,
            )
        })
    }

    /// The text `name` in `key`, if there is one.
    pub fn get(&self, key: &str, name: &str) -> Option<String> {
        let (key, name) = (wide(key), wide(name));
        // Longer than any path Windows starts a program from by default.
        let mut text = [0u16; 2048];
        let mut size = size_of_val(&text) as u32;
        // SAFETY: the names end in a zero, and `size` is that of `text`.
        let read = result(unsafe {
            RegGetValueW(
                self.0,
                key.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_SZ,
                null_mut(),
                text.as_mut_ptr().cast(),
                &mut size,
            )
        });
        let text = text.split(|&unit| unit == 0).next()?;
        read.ok().and_then(|()| String::from_utf16(text).ok())
    }

    /// The number `name` in `key`, if there is one.
    pub fn number(&self, key: &str, name: &str) -> Option<u32> {
        let (key, name) = (wide(key), wide(name));
        let mut number = 0u32;
        let mut size = size_of_val(&number) as u32;
        // SAFETY: the names end in a zero, and `size` is that of `number`.
        let read = result(unsafe {
            RegGetValueW(
                self.0,
                key.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_DWORD,
                null_mut(),
                (&raw mut number).cast(),
                &mut size,
            )
        });
        read.ok().map(|()| number)
    }

    /// Take `name` out of `key`. Fine if it is not there.
    pub fn remove(&self, key: &str, name: &str) -> io::Result<()> {
        let (key, name) = (wide(key), wide(name));
        // SAFETY: both end in a zero and outlive the call.
        gone(unsafe { RegDeleteKeyValueW(self.0, key.as_ptr(), name.as_ptr()) })
    }

    /// Take out `key` with all in it. Fine if it is not there.
    pub fn remove_key(&self, key: &str) -> io::Result<()> {
        let key = wide(key);
        assert_ne!(key[0], 0, "that would be everything");
        // SAFETY: ends in a zero and outlives the call.
        gone(unsafe { RegDeleteTreeW(self.0, key.as_ptr()) })
    }
}

fn result(code: WIN32_ERROR) -> io::Result<()> {
    match code {
        ERROR_SUCCESS => Ok(()),
        code => Err(io::Error::from_raw_os_error(code as i32)),
    }
}

fn gone(code: WIN32_ERROR) -> io::Result<()> {
    match code {
        ERROR_FILE_NOT_FOUND => Ok(()),
        code => result(code),
    }
}

#[cfg(test)]
mod tests {
    use super::{super::testing::ScratchRegistry, *};

    #[test]
    fn keeps_text_until_it_is_removed() {
        let registry = ScratchRegistry::new("keeps-text");
        assert_eq!(registry.get("A", "x"), None);
        registry.set("A", "x", "é 1").unwrap();
        registry.set("A", "", "the key's own").unwrap();
        assert_eq!(registry.get("A", "x").unwrap(), "é 1");
        assert_eq!(registry.get("A", "").unwrap(), "the key's own");
        registry.remove("A", "x").unwrap();
        assert_eq!(registry.get("A", "x"), None);
        assert!(registry.get("A", "").is_some());
    }

    #[test]
    fn reads_a_number_but_not_text_as_one() {
        let registry = ScratchRegistry::new("reads-a-number");
        assert_eq!(registry.number("A", "x"), None);
        registry.set_number("A", "x", 7);
        assert_eq!(registry.number("A", "x"), Some(7));
        registry.set("A", "x", "7").unwrap();
        assert_eq!(registry.number("A", "x"), None);
    }

    #[test]
    fn removes_a_key_with_all_in_it() {
        let registry = ScratchRegistry::new("removes-a-key");
        registry.set(r"A\B", "x", "1").unwrap();
        registry.set("C", "x", "2").unwrap();
        registry.remove_key("A").unwrap();
        assert_eq!(registry.get(r"A\B", "x"), None);
        assert_eq!(registry.get("C", "x").unwrap(), "2");
    }

    #[test]
    fn has_nothing_against_what_is_gone_already() {
        let registry = ScratchRegistry::new("gone-already");
        registry.remove("A", "x").unwrap();
        registry.remove_key("A").unwrap();
    }

    #[test]
    fn says_when_it_cannot_write() {
        let registry = Registry::below(null_mut());
        assert!(registry.set("A", "x", "1").is_err());
        assert!(registry.remove("A", "x").is_err());
        assert!(registry.remove_key("A").is_err());
    }
}
