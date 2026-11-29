//! Showing a file in the system's file manager, selected.

use std::path::Path;
use std::process::{Command, Stdio};

/// Asks the file manager to show `file` selected: Finder on macOS, and on
/// Linux whichever file manager implements the freedesktop
/// `org.freedesktop.FileManager1` D-Bus interface. Returns false if it
/// couldn't be asked, so the caller can open the folder instead.
pub fn reveal(file: &Path) -> bool {
    if cfg!(target_os = "macos") {
        return run(Command::new("open").arg("-R").arg(file));
    }
    let uri = format!(
        "['{}']",
        crate::book_model::file_url(file).replace('\'', "%27")
    );
    run(Command::new("gdbus").args([
        "call",
        "--session",
        "--dest",
        "org.freedesktop.FileManager1",
        "--object-path",
        "/org/freedesktop/FileManager1",
        "--method",
        "org.freedesktop.FileManager1.ShowItems",
        &uri,
        "",
    ]))
}

fn run(command: &mut Command) -> bool {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}
