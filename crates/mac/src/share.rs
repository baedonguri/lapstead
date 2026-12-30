//! Hands the picture of a desk over: to the clipboard, or to a file.

use block2::RcBlock;
use dispatch2::run_on_main;
use lapstead_core::Error;
use objc2_app_kit::{NSModalResponse, NSModalResponseOK, NSPasteboard, NSPasteboardTypePNG, NSSavePanel};
use objc2_foundation::{ns_string, NSArray, NSData};
use std::path::PathBuf;
use std::sync::mpsc::channel;

pub fn copy(png: &[u8]) -> Result<(), Error> {
    let png = png.to_vec();
    run_on_main(move |_| put(&NSPasteboard::generalPasteboard(), &png))
}

fn put(clipboard: &NSPasteboard, png: &[u8]) -> Result<(), Error> {
    clipboard.clearContents();
    // SAFETY: the type is a constant string of the framework.
    let is_there = clipboard.setData_forType(Some(&NSData::with_bytes(png)), unsafe { NSPasteboardTypePNG });
    is_there.then_some(()).ok_or(Error::PictureFailed)
}

/// Opens the file dialog of macOS and waits for the person, so never call it on the main thread.
pub fn save(png: &[u8]) -> Result<(), Error> {
    match choose_place()? {
        Some(file) => std::fs::write(file, png).map_err(|_| Error::PictureFailed),
        None => Ok(()),
    }
}

/// `None` when the person chose nothing.
fn choose_place() -> Result<Option<PathBuf>, Error> {
    let (sender, receiver) = channel();
    run_on_main(move |mtm| {
        let panel = NSSavePanel::savePanel(mtm);
        panel.setNameFieldStringValue(ns_string!("Lapstead.png"));
        // The replacement needs another crate for the one word "png".
        #[allow(deprecated)]
        panel.setAllowedFileTypes(Some(&NSArray::from_slice(&[ns_string!("public.png")])));
        let chosen = panel.clone();
        let done = RcBlock::new(move |response: NSModalResponse| {
            let place = (response == NSModalResponseOK).then(|| {
                let path = chosen.URL().and_then(|url| url.path()).ok_or(Error::PictureFailed)?;
                Ok(PathBuf::from(path.to_string()))
            });
            let _ = sender.send(place.transpose());
        });
        panel.beginWithCompletionHandler(&done);
    });
    receiver.recv().map_err(|_| Error::PictureFailed)?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_gets_to_a_clipboard_as_it_is() {
        // One of its own, so the test leaves the clipboard of the person alone.
        let clipboard = NSPasteboard::pasteboardWithUniqueName();
        let png = include_bytes!("../../../src-tauri/icons/icon.png");
        put(&clipboard, png).unwrap();
        // SAFETY: the type is a constant string of the framework.
        let there = clipboard.dataForType(unsafe { NSPasteboardTypePNG }).map(|data| data.to_vec());
        clipboard.clearContents();
        assert!(there.is_some_and(|there| there == png));
    }
}
