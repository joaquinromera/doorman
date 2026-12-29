//! Has GTK draw the picker without the GPU. After an update of its driver, a
//! GPU can fail every program that draws with it until a restart. GTK then
//! ends the process, and no link opens. GTK still looks the GPU up as it
//! starts, which did no harm then. The picker is small, and drawn this way
//! it also shows sooner.

use std::{
    env,
    process::Command,
    sync::atomic::{AtomicBool, Ordering},
};

/// Names what GTK draws with. One the user set stays, for Doorman and for
/// the browsers it starts.
const RENDERER: &str = "GSK_RENDERER";

/// Whether `RENDERER` was set here, and not by the user.
static SET_HERE: AtomicBool = AtomicBool::new(false);

/// Have GTK draw with the processor, unless the user chose otherwise.
///
/// # Safety
///
/// No other thread may read or change the environment meanwhile.
pub unsafe fn without_the_gpu() {
    if env::var_os(RENDERER).is_none() {
        // SAFETY: the caller promises that no other thread uses it.
        unsafe { env::set_var(RENDERER, "cairo") };
        SET_HERE.store(true, Ordering::Relaxed);
    }
}

/// Keep what was set here for the picker from the browser `command` starts.
pub(crate) fn keep_from(command: &mut Command) {
    if SET_HERE.load(Ordering::Relaxed) {
        command.env_remove(RENDERER);
    }
}
