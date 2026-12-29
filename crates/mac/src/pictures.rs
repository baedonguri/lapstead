//! Picture files: letting the person choose one, and showing it in small.

use block2::RcBlock;
use core_foundation::base::{CFType, CFTypeRef, TCFType};
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
use core_foundation::number::CFNumber;
use core_foundation::string::{CFString, CFStringRef};
use core_foundation::url::{CFURLRef, CFURL};
use dispatch2::run_on_main;
use objc2::AllocAnyThread;
use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSModalResponse, NSModalResponseOK, NSOpenPanel};
use objc2_foundation::{ns_string, NSArray, NSDictionary, NSString};
use std::path::Path;
use std::ptr;
use std::sync::mpsc::channel;

/// The longer side in pixels. Enough for a display that fills the map.
const SIZE: i32 = 1200;

#[link(name = "ImageIO", kind = "framework")]
extern "C" {
    static kCGImageSourceCreateThumbnailFromImageAlways: CFStringRef;
    static kCGImageSourceCreateThumbnailWithTransform: CFStringRef;
    static kCGImageSourceThumbnailMaxPixelSize: CFStringRef;
    fn CGImageSourceCreateWithURL(url: CFURLRef, options: CFDictionaryRef) -> CFTypeRef;
    fn CGImageSourceCreateThumbnailAtIndex(source: CFTypeRef, index: usize, options: CFDictionaryRef) -> CFTypeRef;
}

/// Opens the file dialog of macOS and waits for the person, so never call it on the main thread.
pub fn choose() -> Option<String> {
    let (sender, receiver) = channel();
    run_on_main(move |mtm| {
        let panel = NSOpenPanel::openPanel(mtm);
        // The replacement needs another crate for the one word "image".
        #[allow(deprecated)]
        panel.setAllowedFileTypes(Some(&NSArray::from_slice(&[ns_string!("public.image")])));
        let chosen = panel.clone();
        let done = RcBlock::new(move |response: NSModalResponse| {
            let url = chosen.URL().filter(|_| response == NSModalResponseOK);
            let _ = sender.send(url.and_then(|url| url.path()).map(|path| path.to_string()));
        });
        panel.beginWithCompletionHandler(&done);
    });
    receiver.recv().ok()?.map(one_spelling)
}

/// The same path for the same file. The file dialog and the wallpaper settings can name one in two ways: through a link,
/// or with accents and Korean letters in one piece or in parts.
pub fn one_spelling(path: String) -> String {
    let real = std::fs::canonicalize(&path).ok().and_then(|real| real.into_os_string().into_string().ok());
    let whole = NSString::from_str(real.as_ref().unwrap_or(&path)).precomposedStringWithCanonicalMapping().to_string();
    // Not every disk takes both ways of writing letters.
    if Path::new(&whole).is_file() {
        whole
    } else {
        path
    }
}

/// A picture file as a small JPEG, turned the way it was taken.
pub fn small(file: &str) -> Option<Vec<u8>> {
    let url = CFURL::from_path(Path::new(file), false)?;
    // SAFETY: the names are constants of the framework, and the options have the types they ask for. Both functions
    // hand out an object that belongs to the caller, or null.
    let image = unsafe {
        let name = |name| CFString::wrap_under_get_rule(name);
        let options = CFDictionary::from_CFType_pairs(&[
            (name(kCGImageSourceCreateThumbnailFromImageAlways), CFBoolean::true_value().as_CFType()),
            (name(kCGImageSourceCreateThumbnailWithTransform), CFBoolean::true_value().as_CFType()),
            (name(kCGImageSourceThumbnailMaxPixelSize), CFNumber::from(SIZE).as_CFType()),
        ]);
        let source = owned(CGImageSourceCreateWithURL(url.as_concrete_TypeRef(), ptr::null()))?;
        let options = options.as_concrete_TypeRef();
        owned(CGImageSourceCreateThumbnailAtIndex(source.as_CFTypeRef(), 0, options))?
    };
    // SAFETY: it is a CGImage, and `image` keeps it alive.
    let bitmap = unsafe { NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), &*image.as_CFTypeRef().cast()) };
    // SAFETY: an empty dictionary holds no values of a wrong type.
    let jpeg = unsafe { bitmap.representationUsingType_properties(NSBitmapImageFileType::JPEG, &NSDictionary::new()) }?;
    Some(jpeg.to_vec())
}

/// # Safety
/// `object` must belong to the caller, or be null.
unsafe fn owned(object: CFTypeRef) -> Option<CFType> {
    // SAFETY: the caller promises it.
    (!object.is_null()).then(|| unsafe { CFType::wrap_under_create_rule(object) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_picture_gets_small() {
        let icon = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src-tauri/icons/icon.png");
        assert!(small(icon).is_some_and(|jpeg| jpeg.starts_with(&[0xff, 0xd8])));
        assert_eq!(small(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")), None);
        assert_eq!(small("/nowhere"), None);
    }

    #[test]
    fn a_file_has_one_spelling() {
        let folder = std::env::temp_dir().join(format!("lapstead-pictures-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let [whole, parts, link] = ["\u{ac00}.png", "\u{1100}\u{1161}.png", "link.png"].map(|name| folder.join(name));
        std::fs::write(&whole, "").unwrap();
        std::os::unix::fs::symlink(&whole, &link).unwrap();
        let spelled = [whole, parts, link].map(|path| one_spelling(path.to_str().unwrap().into()));
        std::fs::remove_dir_all(&folder).unwrap();
        assert!(spelled[0].ends_with("\u{ac00}.png"));
        assert!(spelled.iter().all(|path| *path == spelled[0]), "{spelled:?}");
    }
}
