//! Windows of this app that only draw something over the desktop, and the animations in them.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::MainThreadOnly;
use objc2_app_kit::{NSBackingStoreType, NSColor, NSWindow, NSWindowCollectionBehavior, NSWindowStyleMask};
use objc2_foundation::{MainThreadMarker, NSArray, NSNumber, NSRect, NSString};
use objc2_quartz_core::{kCAFillModeBoth, CAKeyframeAnimation, CAMediaTiming};

/// A window with nothing in it that lets every click through and stays where it is on every desktop.
pub fn clear_window(mtm: MainThreadMarker, frame: NSRect) -> Retained<NSWindow> {
    // SAFETY: the window is never released by closing it, see below, so `Retained` stays its owner.
    let window = unsafe {
        let window = NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            frame,
            NSWindowStyleMask::Borderless,
            NSBackingStoreType::Buffered,
            false,
        );
        window.setReleasedWhenClosed(false);
        window
    };
    window.setOpaque(false);
    window.setBackgroundColor(Some(&NSColor::clearColor()));
    window.setHasShadow(false);
    window.setIgnoresMouseEvents(true);
    window.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle
            | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );
    if let Some(view) = window.contentView() {
        view.setWantsLayer(true);
    }
    window
}

/// Goes through the values at an even pace and stays at the last one. `begin` 0 is now.
pub fn keyframes(
    key: &NSString,
    values: &[Retained<AnyObject>],
    seconds: f64,
    begin: f64,
) -> Retained<CAKeyframeAnimation> {
    let animation = CAKeyframeAnimation::animationWithKeyPath(Some(key));
    // SAFETY: every caller gives values of the type that the property has.
    unsafe { animation.setValues(Some(&NSArray::from_retained_slice(values))) };
    animation.setDuration(seconds);
    animation.setBeginTime(begin);
    animation.setRemovedOnCompletion(false);
    // SAFETY: a constant of the framework.
    animation.setFillMode(unsafe { kCAFillModeBoth });
    animation
}

pub fn number(n: f64) -> Retained<AnyObject> {
    NSNumber::new_f64(n).into()
}
