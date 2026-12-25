//! How a Flatpak browser is started, and lent the file that a link names.

use crate::launch;
use gtk::glib;
use std::{
    fs,
    path::{Component, Path, PathBuf},
    process::Command,
};

/// Opens `url` with the Flatpak app whose exported command is `exported`. The
/// app sees only the folders it was granted, so Flatpak lends it a file that
/// is there. Any other link goes to the exported command: Flatpak refuses to
/// start the app over a file it cannot lend, where a browser says what is
/// wrong. An app removed since goes there too, for its start to fail.
pub fn flatpak_command(exported: &str, args: &[String], url: &str) -> Command {
    match link_to_lend(url).filter(|_| Path::new(exported).exists()) {
        Some(link) => lending_command(exported, args, &link),
        None => launch::run(exported, args, url),
    }
}

/// The link to give Flatpak for the file that `url` leads to, if one is
/// there. The path in `url` is read as Flatpak reads it.
fn link_to_lend(url: &str) -> Option<String> {
    let (named, _) = glib::filename_from_uri(url).ok()?;
    let named = tidied_as_text(&named);
    let file = fs::canonicalize(&named).ok().filter(|f| f.is_file())?;
    if file.file_name() == named.file_name() || ends_otherwise(&named, &file) {
        // Flatpak knows a file's link by a scheme in small letters only.
        return Some(format!("file{}", &url["file".len()..]));
    }
    // A symbolic link by another name. The file is lent under its own, but
    // Flatpak tells the app to look for the name it was given.
    let after_path = url.find(['?', '#']).map_or("", |start| &url[start..]);
    let link = glib::filename_to_uri(&file, None).ok()?;
    Some(format!("{link}{after_path}"))
}

/// Whether `named` has an ending and `file` has not the same one. A browser
/// tells what a file is by it, so a page is better off under its own name.
fn ends_otherwise(named: &Path, file: &Path) -> bool {
    named.extension().is_some() && named.extension() != file.extension()
}

/// `path` with each `..` taken as text, as Flatpak takes it, whatever
/// symbolic link comes before it.
fn tidied_as_text(path: &Path) -> PathBuf {
    let mut tidied = PathBuf::new();
    for part in path.components() {
        if part == Component::ParentDir {
            tidied.pop();
        } else {
            tidied.push(part);
        }
    }
    tidied
}

/// Has Flatpak lend the app the file of `link`, which goes between the marks
/// that the app's own desktop entry puts there.
fn lending_command(exported: &str, args: &[String], link: &str) -> Command {
    // Flatpak names the command it exports after the app's ID.
    let id = Path::new(exported).file_name().unwrap_or_default();
    let mut flatpak = Command::new("flatpak");
    flatpak.args(["run", "--file-forwarding"]).arg(id);
    flatpak.args(args).args(["@@u", link, "@@"]);
    flatpak
}

#[cfg(test)]
mod tests;
