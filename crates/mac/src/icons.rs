//! The icons of other apps.

use dispatch2::run_on_main;
use objc2::rc::Retained;
use objc2::AllocAnyThread;
use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSImage, NSWorkspace};
use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};

/// Large enough for the map on a Retina screen.
const SIZE: f64 = 128.;

/// The icon an installed app shows in the Dock, in all its sizes.
pub fn image_of(bundle_id: &str) -> Option<Retained<NSImage>> {
    let workspace = NSWorkspace::sharedWorkspace();
    let app = workspace.URLForApplicationWithBundleIdentifier(&NSString::from_str(bundle_id))?;
    Some(workspace.iconForFile(&*app.path()?))
}

/// The same icon as a PNG.
pub fn app_icon(bundle_id: &str) -> Option<Vec<u8>> {
    let bundle_id = bundle_id.to_owned();
    run_on_main(move |_| {
        let icon = image_of(&bundle_id)?;
        let mut rect = NSRect::new(NSPoint::new(0., 0.), NSSize::new(SIZE, SIZE));
        // SAFETY: `rect` outlives the call, and the two missing arguments are optional.
        let image = unsafe { icon.CGImageForProposedRect_context_hints(&mut rect, None, None) }?;
        let bitmap = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), &image);
        // SAFETY: an empty dictionary holds no values of a wrong type.
        let png =
            unsafe { bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) }?;
        Some(png.to_vec())
    })
}
