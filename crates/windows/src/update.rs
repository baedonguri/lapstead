//! Looks for a newer version among the releases on GitHub. Like on macOS the work is done by a program that is part
//! of the system, so the app needs no library for the network.

use crate::address;
use lapstead_core::{Error, Version};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

pub fn newest_version() -> Result<Version, Error> {
    // `-q` has to come first. It leaves out the settings a person has for their own use of curl.
    let answer = Command::new(system_folder().join("curl.exe"))
        .args(["-q", "--silent", "--fail", "--location", "--proto", "=https", "--connect-timeout", "15"])
        .args(["--head", "--max-time", "20", "--output", "NUL", "--write-out", "%{url_effective}"])
        .arg(Version::newest_page())
        .creation_flags(CREATE_NO_WINDOW.0)
        .output()
        .map_err(|_| Error::UpdateUnreachable)?;
    let address = String::from_utf8_lossy(&answer.stdout);
    Version::of_release(&address).filter(|_| answer.status.success()).ok_or(Error::UpdateUnreachable)
}

pub fn open_download_page() {
    address::open(Version::newest_page());
}

/// The full path, so no other program by the same name is started.
fn system_folder() -> PathBuf {
    let mut text = [0; 260];
    // SAFETY: takes the room for the text together with its length.
    let length = unsafe { GetSystemDirectoryW(Some(&mut text)) } as usize;
    PathBuf::from(String::from_utf16_lossy(text.get(..length).unwrap_or_default()))
}
