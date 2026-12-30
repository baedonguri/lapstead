//! The icons of other apps.

use dispatch2::run_on_main;
use objc2::rc::Retained;
use objc2::{AllocAnyThread, MainThreadMarker};
use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSWorkspace};
use objc2_core_graphics::CGImage;
use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};

/// In points. On a Retina screen that is twice as many pixels, enough for the map and the scene.
const SIZE: f64 = 128.;

/// The icon an installed app shows in the Dock. The first time, the system takes about 20 ms to draw one.
pub fn image_of(_: MainThreadMarker, bundle_id: &str) -> Option<Retained<CGImage>> {
    let workspace = NSWorkspace::sharedWorkspace();
    let app = workspace.URLForApplicationWithBundleIdentifier(&NSString::from_str(bundle_id))?;
    let icon = workspace.iconForFile(&*app.path()?);
    let mut rect = NSRect::new(NSPoint::ZERO, NSSize::new(SIZE, SIZE));
    // SAFETY: `rect` outlives the call, and the two missing arguments are optional.
    unsafe { icon.CGImageForProposedRect_context_hints(&mut rect, None, None) }
}

/// The same icon as a PNG.
pub fn app_icon(bundle_id: &str) -> Option<Vec<u8>> {
    let bundle_id = bundle_id.to_owned();
    run_on_main(move |mtm| {
        let image = image_of(mtm, &bundle_id)?;
        let bitmap = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), &image);
        // SAFETY: an empty dictionary holds no values of a wrong type.
        let png =
            unsafe { bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) }?;
        Some(png.to_vec())
    })
}
