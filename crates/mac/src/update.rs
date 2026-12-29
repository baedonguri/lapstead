//! Replaces the app by a newer version from its releases on GitHub.
//!
//! The work is done by programs that are part of macOS, named by their full path. They bring everything needed
//! without a library for the network in the app. See docs/decisions/0016 for what makes a download trusted.

use crate::signature::is_from_same_maker;
use lapstead_core::{Error, Version};
use objc2_foundation::{ns_string, NSBundle, NSString};
use std::ffi::CString;
use std::fs::{self, DirBuilder};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

const RELEASES: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/releases");
/// Many times the size of the app.
const MOST_BYTES: &str = "200000000";

pub fn newest_version() -> Result<Version, Error> {
    // This address leads to the page of the newest release, whose name ends with the version. The API of
    // GitHub would tell more, but answers only a few times an hour to everyone behind the same connection.
    let answer = curl()
        .args(["--head", "--max-time", "20", "--output", "/dev/null", "--write-out", "%{url_effective}"])
        .arg(format!("{RELEASES}/latest"))
        .output()
        .map_err(|_| Error::UpdateUnreachable)?;
    let address = String::from_utf8_lossy(&answer.stdout);
    version_in(&address).filter(|_| answer.status.success()).ok_or(Error::UpdateUnreachable)
}

fn version_in(address: &str) -> Option<Version> {
    let (_, version) = address.rsplit_once("/releases/tag/v")?;
    version.parse().ok()
}

pub fn install(version: Version) -> Result<(), Error> {
    let folder = Folder::new().map_err(|_| Error::UpdateBlocked)?;
    let archive = folder.0.join("update.zip");
    download(version, &archive)?;
    replace_this_app(&archive, version)
}

fn replace_this_app(archive: &Path, version: Version) -> Result<(), Error> {
    let folder = Folder::new().map_err(|_| Error::UpdateBlocked)?;
    let fresh = folder.0.join("Lapstead.app");
    run(Command::new("/usr/bin/ditto").args(["-x", "-k"]).arg(archive).arg(&folder.0), Error::UpdateRefused)?;
    // The check would follow a link, but the swap would put the link itself in place.
    let is_folder = fs::symlink_metadata(&fresh).is_ok_and(|found| found.is_dir());
    if !is_folder || !is_from_same_maker(&fresh) || !is_update(version_of(&fresh), version) {
        return Err(Error::UpdateRefused);
    }
    let this = PathBuf::from(NSBundle::mainBundle().bundlePath().to_string());
    // The folder then holds this app, and is removed with it.
    swap(&fresh, &this).map_err(|_| Error::UpdateBlocked)
}

pub fn open_download_page() {
    let _ = Command::new("/usr/bin/open").arg(format!("{RELEASES}/latest")).status();
}

/// `-q` has to come first. It leaves out the settings a person has for their own use of curl.
fn curl() -> Command {
    let mut curl = Command::new("/usr/bin/curl");
    curl.args(["-q", "--silent", "--fail", "--location", "--proto", "=https", "--connect-timeout", "15"]);
    curl
}

fn download(version: Version, to: &Path) -> Result<(), Error> {
    let mut curl = curl();
    // Gives up when nothing comes any more, but not on a slow connection.
    curl.args(["--speed-limit", "1", "--speed-time", "30", "--max-filesize", MOST_BYTES, "--output"])
        .arg(to)
        .arg(format!("{RELEASES}/download/v{version}/Lapstead-update.zip"));
    run(&mut curl, Error::UpdateUnreachable)
}

fn run(command: &mut Command, failure: Error) -> Result<(), Error> {
    let status = command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    if status.is_ok_and(|s| s.success()) {
        Ok(())
    } else {
        Err(failure)
    }
}

/// The signature covers the version too, so an older release can't be passed off as an update.
fn is_update(found: Option<Version>, asked: Version) -> bool {
    found == Some(asked) && asked.is_newer()
}

fn version_of(app: &Path) -> Option<Version> {
    let bundle = NSBundle::bundleWithPath(&NSString::from_str(app.to_str()?))?;
    let version = bundle.objectForInfoDictionaryKey(ns_string!("CFBundleShortVersionString"))?;
    version.downcast::<NSString>().ok()?.to_string().parse().ok()
}

/// Exchanges two folders in one step, so there is a whole app at every moment. Fails across disks, and where the
/// person may not write.
fn swap(a: &Path, b: &Path) -> std::io::Result<()> {
    let [a, b] = [a, b].map(|path| CString::new(path.as_os_str().as_bytes()));
    let (a, b) = (a?, b?);
    // SAFETY: both are valid C strings until the call returns.
    let status = unsafe { libc::renamex_np(a.as_ptr(), b.as_ptr(), libc::RENAME_SWAP) };
    if status == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

/// A folder only this person can open, removed with everything in it when dropped.
struct Folder(PathBuf);

impl Folder {
    fn new() -> std::io::Result<Self> {
        // A new name each time: macOS remembers what it read about an app by its path.
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let n = COUNT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("lapstead-update-{}-{n}", std::process::id()));
        // Left over from a crash, if at all.
        let _ = fs::remove_dir_all(&path);
        DirBuilder::new().mode(0o700).create(&path)?;
        Ok(Self(path))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_version_is_in_the_address_of_its_release() {
        let page = |end: &str| format!("https://github.com/baedonguri/lapstead/releases{end}");
        assert_eq!(version_in(&page("/tag/v0.10.2")), Some(Version(0, 10, 2)));
        // The second is where the address leads while there is no release.
        for other in ["/tag/v1.0.0-beta", "", "/tag/nightly"] {
            assert_eq!(version_in(&page(other)), None);
        }
    }

    #[test]
    fn only_the_newer_version_that_was_asked_for_is_an_update() {
        let running = Version::running();
        let next = Version(running.0 + 1, 0, 0);
        assert!(is_update(Some(next), next));
        for (found, asked) in [(None, next), (Some(running), next), (Some(running), running)] {
            assert!(!is_update(found, asked));
        }
    }

    #[test]
    fn swapping_exchanges_two_folders() {
        let folder = Folder::new().unwrap();
        let [a, b] = ["a", "b"].map(|name| folder.0.join(name));
        for path in [&a, &b] {
            fs::create_dir(path).unwrap();
            fs::write(path.join("name"), path.file_name().unwrap().as_bytes()).unwrap();
        }
        swap(&a, &b).unwrap();
        assert_eq!(fs::read(a.join("name")).unwrap(), b"b");
        assert_eq!(fs::read(b.join("name")).unwrap(), b"a");
        assert!(swap(&a, &folder.0.join("missing")).is_err());
    }

    /// Runs as an app with a certificate, which scripts/check-update.sh makes together with the archives.
    #[test]
    #[ignore = "needs scripts/check-update.sh"]
    fn only_a_newer_version_of_the_same_maker_replaces_the_app() {
        let archives = PathBuf::from(std::env::var_os("ARCHIVES").expect("scripts/check-update.sh sets it"));
        let this = PathBuf::from(NSBundle::mainBundle().bundlePath().to_string());
        let info = || fs::read_to_string(this.join("Contents/Info.plist")).unwrap();
        let (before, version) = (info(), Version(99, 0, 0));
        for refused in ["changed", "other-certificate", "no-certificate", "other-id", "older", "link", "missing"] {
            let answer = replace_this_app(&archives.join(refused).with_extension("zip"), version);
            assert_eq!(answer, Err(Error::UpdateRefused), "{refused}");
            assert_eq!(info(), before, "{refused}");
        }
        assert_eq!(replace_this_app(&archives.join("good.zip"), version), Ok(()));
        assert!(info().contains("99.0.0"));
    }
}
