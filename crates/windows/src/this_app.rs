//! What tells this app, and the development build of it, from others.

use std::path::PathBuf;

pub fn path() -> PathBuf {
    std::env::current_exe().unwrap_or_default()
}

/// The name of the program without its ending: "Lapstead", or "Lapstead Dev" for the development build.
pub fn name() -> String {
    path().file_stem().unwrap_or_default().to_string_lossy().into_owned()
}
