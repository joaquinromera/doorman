//! How Linux starts a browser apart from Doorman.

pub(super) use flatpak::flatpak_command;
use std::{
    os::unix::process::CommandExt,
    process::{Command, Stdio},
};

mod flatpak;

/// A browser that was not running starts as our child: keep it from writing
/// to the terminal Doorman was run from, and from getting its signals.
pub(super) fn detach(command: &mut Command) {
    command.stdin(Stdio::null()).process_group(0);
    command.stdout(Stdio::null()).stderr(Stdio::null());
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
