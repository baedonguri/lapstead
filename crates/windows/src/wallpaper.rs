//! The picture on the desktop of each display.

use crate::com::{self, Apartment};
use crate::{pictures, registry, screens};
use lapstead_core::{Error, Rect, Wallpaper};
use windows::core::{Result, HSTRING};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
use windows::Win32::UI::Shell::{
    DesktopWallpaper, IDesktopWallpaper, DESKTOP_WALLPAPER_POSITION, DSS_SLIDESHOW, DWPOS_FILL,
};

/// Where Windows keeps which kind of wallpaper the person chose.
const KIND_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Wallpapers";
/// Pictures that Windows chooses and changes itself (Spotlight).
const FROM_WINDOWS: u32 = 3;

/// The picture on a display. `None` for anything that can't be put back: a plain color, changing pictures, or those
/// that Windows chooses.
pub fn read(display: &Rect) -> Option<Wallpaper> {
    let _apartment = Apartment::enter();
    if registry::number(KIND_KEY, "BackgroundType") == Some(FROM_WINDOWS) {
        return None;
    }
    let desktop = desktop().ok()?;
    // SAFETY: only reads.
    if unsafe { desktop.GetStatus() }.is_ok_and(|status| status.contains(DSS_SLIDESHOW)) {
        return None;
    }
    let monitor = monitor(&desktop, display)?;
    // SAFETY: only reads, and the text is ours.
    let (file, position) =
        unsafe { (com::text(desktop.GetWallpaper(&monitor).ok()?).ok()?, desktop.GetPosition().ok()?) };
    let is_picture = std::path::Path::new(&file).is_file();
    is_picture.then(|| Wallpaper { file: pictures::one_spelling(file), style: Some(position.0.to_string()) })
}

/// Puts a picture on a display. How it covers the display counts for all displays on Windows, so the pictures of the
/// others follow.
pub fn set(display: &Rect, wallpaper: &Wallpaper) -> std::result::Result<(), Error> {
    let _apartment = Apartment::enter();
    // Windows also takes files that it can't show.
    if !pictures::is_picture(&wallpaper.file) {
        return Err(Error::WallpaperRefused);
    }
    let desktop = desktop().map_err(|_| Error::WallpaperRefused)?;
    let monitor = monitor(&desktop, display).ok_or(Error::NoDisplay)?;
    let position = position(wallpaper.style.as_deref());
    // SAFETY: the texts outlive the call.
    let hang = || unsafe {
        desktop.SetWallpaper(&monitor, &HSTRING::from(&wallpaper.file))?;
        if desktop.GetPosition()? != position {
            desktop.SetPosition(position)?;
        }
        Result::Ok(())
    };
    hang().map_err(|_| Error::WallpaperRefused)
}

fn position(style: Option<&str>) -> DESKTOP_WALLPAPER_POSITION {
    style.and_then(|number| number.parse().ok()).map_or(DWPOS_FILL, DESKTOP_WALLPAPER_POSITION)
}

fn desktop() -> Result<IDesktopWallpaper> {
    // SAFETY: asks for the interface that belongs to this class.
    unsafe { CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL) }
}

/// What the wallpapers call the display with this frame.
fn monitor(desktop: &IDesktopWallpaper, display: &Rect) -> Option<HSTRING> {
    let devices = screens::devices_at(display);
    // SAFETY: only reads, and each text is ours.
    let name = |i| unsafe { desktop.GetMonitorDevicePathAt(i).and_then(|text| com::text(text)) };
    // SAFETY: only reads.
    let count = unsafe { desktop.GetMonitorDevicePathCount() }.ok()?;
    (0..count)
        .filter_map(|i| name(i).ok())
        .find(|name| devices.iter().any(|device| device.eq_ignore_ascii_case(name)))
        .map(HSTRING::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::Shell::DWPOS_FIT;

    #[test]
    fn a_picture_fills_the_display_unless_it_did_not_before() {
        assert_eq!(position(None), DWPOS_FILL);
        assert_eq!(position(Some(&DWPOS_FIT.0.to_string())), DWPOS_FIT);
    }

    #[test]
    fn only_a_picture_becomes_a_wallpaper() {
        let text = Wallpaper { file: concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml").into(), style: None };
        assert_eq!(set(&Rect::default(), &text), Err(Error::WallpaperRefused));
    }
}
