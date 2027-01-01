//! Hands the picture of a desk over: to the clipboard, or to a file. The clipboard takes a text, too.

use crate::com::Apartment;
use crate::{dialog, pictures};
use lapstead_core::Error;
use std::time::Duration;
use windows::core::{w, Result};
use windows::Win32::Foundation::{GlobalFree, HANDLE, HWND};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Ole::{CF_DIB, CF_UNICODETEXT};
use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, HWND_MESSAGE};

/// Another app may hold the clipboard for a moment.
const TRIES: usize = 10;
const BETWEEN_TRIES: Duration = Duration::from_millis(30);
/// The part of a BMP file that says it is a file. What follows is how Windows itself keeps a picture (DIB).
const BMP_FILE_HEADER: usize = 14;

pub fn copy(png: &[u8]) -> std::result::Result<(), Error> {
    let _apartment = Apartment::enter();
    let put = || {
        let bitmap = bitmap(png)?;
        let clipboard = Clipboard::open()?;
        // Browsers and most editors take the PNG, older programs only the other one.
        // SAFETY: takes a constant text.
        clipboard.put(unsafe { RegisterClipboardFormatW(w!("PNG")) }, png)?;
        clipboard.put(CF_DIB.0.into(), &bitmap)
    };
    put().map_err(|_| Error::PictureFailed)
}

pub fn copy_text(text: &str) -> std::result::Result<(), Error> {
    let bytes: Vec<u8> = text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
    let put = || Clipboard::open()?.put(CF_UNICODETEXT.0.into(), &bytes);
    put().map_err(|_| Error::PictureFailed)
}

/// Lets the person choose a file and waits for them.
pub fn save(png: &[u8]) -> std::result::Result<(), Error> {
    match dialog::save_png().map_err(|_| Error::PictureFailed)? {
        Some(file) => std::fs::write(file, png).map_err(|_| Error::PictureFailed),
        None => Ok(()),
    }
}

fn bitmap(png: &[u8]) -> Result<Vec<u8>> {
    let mut file = pictures::bmp(png)?;
    Ok(file.split_off(BMP_FILE_HEADER))
}

/// The clipboard, emptied and closed to everyone else until this is dropped.
struct Clipboard {
    /// Windows takes nothing for the clipboard from someone without a window. Nobody sees this one.
    owner: HWND,
}

impl Clipboard {
    fn open() -> Result<Self> {
        // SAFETY: the texts are constants. The class `STATIC` is one every program has.
        let owner = unsafe {
            let (none, parent) = (Default::default(), Some(HWND_MESSAGE));
            CreateWindowExW(none, w!("STATIC"), None, Default::default(), 0, 0, 0, 0, parent, None, None, None)
        }?;
        // SAFETY: the window is there. Closed again below.
        let mut opened = unsafe { OpenClipboard(Some(owner)) };
        for _ in 1..TRIES {
            if opened.is_ok() {
                break;
            }
            std::thread::sleep(BETWEEN_TRIES);
            // SAFETY: as above.
            opened = unsafe { OpenClipboard(Some(owner)) };
        }
        let clipboard = Self { owner };
        opened?;
        // SAFETY: the clipboard is open.
        unsafe { EmptyClipboard() }?;
        Ok(clipboard)
    }

    fn put(&self, format: u32, bytes: &[u8]) -> Result<()> {
        // SAFETY: the memory has as many bytes as are copied. It belongs to Windows once the clipboard took it, and
        // is freed here if not.
        unsafe {
            let memory = GlobalAlloc(GMEM_MOVEABLE, bytes.len())?;
            let room = GlobalLock(memory);
            if !room.is_null() {
                room.cast::<u8>().copy_from_nonoverlapping(bytes.as_ptr(), bytes.len());
                let _ = GlobalUnlock(memory); // It answers with an error when nobody else has it locked.
                if SetClipboardData(format, Some(HANDLE(memory.0))).is_ok() {
                    return Ok(());
                }
            }
            let error = windows::core::Error::from_thread();
            let _ = GlobalFree(Some(memory));
            Err(error)
        }
    }
}

impl Drop for Clipboard {
    fn drop(&mut self) {
        // SAFETY: both were made in `open`, on this thread. Closing fails when it never opened, which is fine.
        unsafe {
            let _ = CloseClipboard();
            let _ = DestroyWindow(self.owner);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Without the clipboard, which belongs to the person.
    #[test]
    fn a_picture_becomes_one_that_windows_knows() {
        let _apartment = Apartment::enter();
        let bitmap = bitmap(include_bytes!("../../../src-tauri/icons/icon.png")).unwrap();
        let number = |at: usize| u32::from_le_bytes(bitmap[at..at + 4].try_into().unwrap());
        let [header, w, h] = [number(0), number(4), number(8)];
        assert_eq!((header, w), (40, h));
        assert!(bitmap.len() >= (header + w * h * 3) as usize);
        assert_eq!(copy(b"no picture"), Err(Error::PictureFailed));
    }
}
