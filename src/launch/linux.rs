//! How Linux starts a browser apart from Doorman.

use crate::drawing;
pub(super) use flatpak::flatpak_command;
use std::{
    os::unix::process::CommandExt,
    process::{Command, Stdio},
};

mod flatpak;

/// A browser that was not running starts as our child: keep it from writing
/// to the terminal Doorman was run from, from getting its signals, and from
/// drawing as Doorman's picker does.
pub(super) fn detach(command: &mut Command) {
    command.stdin(Stdio::null()).process_group(0);
    command.stdout(Stdio::null()).stderr(Stdio::null());
    drawing::keep_from(command);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silences_what_it_launches() {
        let mut noisy = Command::new("/bin/sh");
        noisy.args(["-c", "echo out; echo err >&2"]);
        detach(&mut noisy);
        let output = noisy.output().unwrap();
        assert!(output.stdout.is_empty() && output.stderr.is_empty());
    }
}
