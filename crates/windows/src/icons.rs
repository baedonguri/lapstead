//! The icons of other apps.

use crate::com::Apartment;
use crate::{apps, pictures};
use windows::core::{Interface, Result};
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{DeleteObject, HBITMAP, HPALETTE};
use windows::Win32::Graphics::Imaging::{GUID_ContainerFormatPng, WICBitmapUsePremultipliedAlpha};
use windows::Win32::UI::Shell::{IShellItemImageFactory, SIIGBF_ICONONLY};

/// The icon an installed app shows in the Start menu, as a PNG this many pixels wide.
pub fn app_icon(id: &str, size: u32) -> Option<Vec<u8>> {
    let size = i32::try_from(size).ok()?;
    let _apartment = Apartment::enter();
    let icons: IShellItemImageFactory = apps::shell_item(id)?.cast().ok()?;
    // SAFETY: takes no pointers. The picture is ours.
    let picture = Picture(unsafe { icons.GetImage(SIZE { cx: size, cy: size }, SIIGBF_ICONONLY) }.ok()?);
    png(&picture).ok()
}

struct Picture(HBITMAP);

impl Drop for Picture {
    fn drop(&mut self) {
        // SAFETY: the picture is ours and used by nobody after this.
        let _ = unsafe { DeleteObject(self.0.into()) };
    }
}

fn png(picture: &Picture) -> Result<Vec<u8>> {
    let factory = pictures::factory()?;
    // SAFETY: the picture is there until the call returns.
    let bitmap =
        unsafe { factory.CreateBitmapFromHBITMAP(picture.0, HPALETTE::default(), WICBitmapUsePremultipliedAlpha) }?;
    pictures::encoded(&factory, &bitmap, &GUID_ContainerFormatPng)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_has_an_icon() {
        let png = app_icon(r"C:\Windows\explorer.exe", 256).unwrap();
        assert!(png.starts_with(b"\x89PNG"));
        let width = u32::from_be_bytes(png[16..20].try_into().unwrap());
        assert!(width >= 256, "{width}");
        assert_eq!(app_icon(r"C:\nowhere\nothing.exe", 128), None);
    }
}
