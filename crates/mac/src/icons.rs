//! The icons of other apps.

use objc2::rc::{autoreleasepool, Retained};
use objc2::AllocAnyThread;
use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSWorkspace};
use objc2_core_graphics::CGImage;
use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};

/// The icon an installed app shows in the Dock. `size` is in points, so a Retina display makes it twice as many pixels
/// wide. The first time, the system takes about 20 ms to draw one.
pub fn image_of(bundle_id: &str, size: f64) -> Option<Retained<CGImage>> {
    let workspace = NSWorkspace::sharedWorkspace();
    let app = workspace.URLForApplicationWithBundleIdentifier(&NSString::from_str(bundle_id))?;
    let icon = workspace.iconForFile(&*app.path()?);
    let mut rect = NSRect::new(NSPoint::ZERO, NSSize::new(size, size));
    // SAFETY: `rect` outlives the call, and the two missing arguments are optional.
    unsafe { icon.CGImageForProposedRect_context_hints(&mut rect, None, None) }
}

/// The same icon as a PNG. Never call it on the main thread: the system may take long to answer, and the whole app would
/// stand still.
pub fn app_icon(bundle_id: &str, size: u32) -> Option<Vec<u8>> {
    autoreleasepool(|_| {
        let image = image_of(bundle_id, size.into())?;
        let bitmap = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), &image);
        // SAFETY: an empty dictionary holds no values of a wrong type.
        let png =
            unsafe { bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) }?;
        Some(png.to_vec())
    })
}
