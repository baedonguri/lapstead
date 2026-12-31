//! Which app a window belongs to, and starting apps.
//!
//! macOS gives every app an ID. Windows has one only for apps that came as a package. Every other app goes by the
//! path of its program, with a star in place of a version that is part of it.

use crate::com::{self, Apartment};
use crate::process::Process;
use crate::window::{Desktops, Handle};
use lapstead_core::Error;
use std::cmp::Reverse;
use std::path::{Path, PathBuf};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoExW, GetFileVersionInfoSizeExW, VerQueryValueW, FILE_VER_GET_LOCALISED,
};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::Shell::{
    IShellItem, SHCreateItemFromParsingName, ShellExecuteExW, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW,
    SIGDN_NORMALDISPLAY,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNOACTIVATE;

/// The program that holds the windows of many apps from the Store.
const FRAME_HOST: &str = r"\ApplicationFrameHost.exe";
/// Installers of the Squirrel family put every version into a folder that starts like this.
const VERSION_FOLDER: &str = "app-";

#[derive(Clone)]
pub struct RunningApp {
    pub id: String,
    pub name: String,
}

/// The thread has to be in an [`Apartment`] for this and the next one.
pub fn of(window: Handle) -> Option<RunningApp> {
    let path = Process::open(window.pid())?.path()?;
    let id = id_of(window)?;
    let name = if is_package(&id) { package_name(&id) } else { description(&path) };
    // The program itself always has a name.
    Some(RunningApp { name: name.or_else(|| Some(Path::new(&path).file_stem()?.to_str()?.into()))?, id })
}

/// Whether no other window of its app is open, so the app has just started for the person.
pub fn is_first_window(window: Handle, desktops: &Desktops) -> Option<String> {
    let id = id_of(window)?;
    let others = desktops.windows().into_iter().filter(|other| *other != window);
    others.filter_map(id_of).all(|other| other != id).then_some(id)
}

fn id_of(window: Handle) -> Option<String> {
    let process = Process::open(window.pid())?;
    let path = process.path()?;
    if path.ends_with(FRAME_HOST) {
        return package_app_of(window);
    }
    Some(process.package_app().unwrap_or_else(|| without_version(&path)))
}

/// The app inside a window of [`FRAME_HOST`].
fn package_app_of(window: Handle) -> Option<String> {
    // SAFETY: a window that is gone is an error, and `value` frees what it holds.
    let id = unsafe {
        let store: IPropertyStore = SHGetPropertyStoreForWindow(window.raw()).ok()?;
        store.GetValue(&PKEY_AppUserModel_ID).ok()?.to_string()
    };
    (!id.is_empty()).then_some(id)
}

/// Only an app that came as a package is named like `Family_hash!App`.
fn is_package(id: &str) -> bool {
    id.contains('!') && !id.contains('\\')
}

fn without_version(path: &str) -> String {
    let star = |part| if version_in(part).is_some() { "app-*" } else { part };
    path.split('\\').map(star).collect::<Vec<_>>().join(r"\")
}

fn version_in(folder: &str) -> Option<Vec<u32>> {
    folder.strip_prefix(VERSION_FOLDER)?.split('.').map(|number| number.parse().ok()).collect()
}

/// The program an ID stands for: of several versions the newest that is there.
fn program(id: &str) -> Option<PathBuf> {
    let Some((before, after)) = id.split_once(r"\app-*\") else {
        return Some(PathBuf::from(id)).filter(|p| p.is_file());
    };
    let folders = std::fs::read_dir(before).ok()?.flatten();
    let mut versions: Vec<_> =
        folders.filter_map(|f| Some((version_in(f.file_name().to_str()?)?, f.path().join(after)))).collect();
    versions.sort_by_key(|(version, _)| Reverse(version.clone()));
    versions.into_iter().map(|(_, path)| path).find(|path| path.is_file())
}

/// What Windows knows about an installed app: its name and its icon. The thread has to be in an [`Apartment`].
pub fn shell_item(id: &str) -> Option<IShellItem> {
    let place = if is_package(id) { HSTRING::from(package_place(id)) } else { HSTRING::from(program(id)?.as_path()) };
    // SAFETY: the text outlives the call.
    unsafe { SHCreateItemFromParsingName(&place, None) }.ok()
}

fn package_place(id: &str) -> String {
    format!(r"shell:AppsFolder\{id}")
}

fn package_name(id: &str) -> Option<String> {
    // SAFETY: only reads, and the text is ours.
    unsafe { com::text(shell_item(id)?.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?) }.ok()
}

/// The name a program gives itself, in the language of Windows if it has it.
fn description(path: &str) -> Option<String> {
    let path = HSTRING::from(path);
    // SAFETY: the text outlives the call.
    let size = unsafe { GetFileVersionInfoSizeExW(FILE_VER_GET_LOCALISED, &path, &mut 0) };
    let mut info = vec![0_u8; size as usize];
    // SAFETY: there is as much room as said.
    unsafe { GetFileVersionInfoExW(FILE_VER_GET_LOCALISED, &path, None, size, info.as_mut_ptr().cast()) }.ok()?;
    let [language, letters] = *value::<[u16; 2]>(&info, w!(r"\VarFileInfo\Translation"))?.first()?;
    let place = HSTRING::from(format!(r"\StringFileInfo\{language:04x}{letters:04x}\FileDescription"));
    let name = String::from_utf16_lossy(value::<u16>(&info, PCWSTR(place.as_ptr()))?);
    let name = name.trim_end_matches('\0').trim();
    (!name.is_empty()).then(|| name.into())
}

/// A value inside the version information of a program. Texts are counted in letters, everything else in bytes.
fn value<T>(info: &[u8], place: PCWSTR) -> Option<&[T]> {
    let (mut found, mut length) = (std::ptr::null_mut(), 0);
    // SAFETY: `info` was filled by Windows, and both answers outlive the call.
    let is_there = unsafe { VerQueryValueW(info.as_ptr().cast(), place, &mut found, &mut length) }.as_bool();
    let count = if size_of::<T>() == size_of::<u16>() { length as usize } else { length as usize / size_of::<T>() };
    if !is_there || found.is_null() || count == 0 {
        return None;
    }
    // SAFETY: the answer points into `info`, to as many values as it says. Windows aligns them to four bytes.
    Some(unsafe { std::slice::from_raw_parts(found.cast(), count) })
}

/// Starts an app without bringing it to the front, as far as the app plays along. Fails only if it is not installed.
pub fn open(id: &str) -> Result<(), Error> {
    let _apartment = Apartment::enter();
    let (file, folder) = if is_package(id) {
        (HSTRING::from(package_place(id)), HSTRING::new())
    } else {
        let program = program(id).ok_or(Error::NotInstalled)?;
        (HSTRING::from(program.as_path()), HSTRING::from(program.parent().unwrap_or(&program)))
    };
    let mut what = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpFile: PCWSTR(file.as_ptr()),
        lpDirectory: PCWSTR(folder.as_ptr()),
        nShow: SW_SHOWNOACTIVATE.0,
        ..Default::default()
    };
    // SAFETY: `what` says its size, and the texts in it outlive the call.
    unsafe { ShellExecuteExW(&mut what) }.map_err(|_| Error::NotInstalled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_update_of_an_app_does_not_change_its_id() {
        let id = r"C:\Users\a\AppData\Local\slack\app-*\slack.exe";
        assert_eq!(without_version(r"C:\Users\a\AppData\Local\slack\app-4.35.0\slack.exe"), id);
        for path in [r"C:\Program Files\app-store\app.exe", r"C:\app-\a.exe", r"C:\Windows\explorer.exe"] {
            assert_eq!(without_version(path), path);
        }
    }

    #[test]
    fn the_newest_version_that_is_there_is_started() {
        let folder = std::env::temp_dir().join(format!("lapstead-apps-{}", std::process::id()));
        for version in ["app-1.9.0", "app-1.10.0", "app-2.0.0", "packages"] {
            std::fs::create_dir_all(folder.join(version)).unwrap();
        }
        for version in ["app-1.9.0", "app-1.10.0"] {
            std::fs::write(folder.join(version).join("a.exe"), "").unwrap();
        }
        let id = |program: &str| folder.join("app-*").join(program).to_str().unwrap().to_owned();
        assert_eq!(program(&id("a.exe")), Some(folder.join("app-1.10.0").join("a.exe")));
        assert_eq!(program(&id("b.exe")), None);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_package_is_told_from_a_path() {
        assert!(is_package("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"));
        assert!(!is_package(r"C:\Tools\Wow!\wow.exe"));
    }

    #[test]
    fn what_is_not_installed_does_not_start() {
        assert_eq!(open(r"C:\nowhere\nothing.exe"), Err(Error::NotInstalled));
    }
}
