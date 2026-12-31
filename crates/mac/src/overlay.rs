//! Windows of this app that only draw something over the desktop, and the animations in them.

use crate::screens;
use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::MainThreadOnly;
use objc2_app_kit::{NSBackingStoreType, NSColor, NSScreen, NSWindow, NSWindowCollectionBehavior, NSWindowStyleMask};
use objc2_foundation::{MainThreadMarker, NSArray, NSNumber, NSPoint, NSRect, NSString, NSValue};
use objc2_quartz_core::{kCAFillModeBoth, CAKeyframeAnimation, CALayer, CAMediaTiming, CATransaction};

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

/// A clear window over a whole display, and a layer in it that takes points of the whole desktop, see [`upwards`].
pub fn board(mtm: MainThreadMarker, screen: &NSScreen) -> Option<(Retained<NSWindow>, Retained<CALayer>)> {
    let window = clear_window(mtm, screen.frame());
    let board = CALayer::new();
    let area = screens::frame_of(mtm, screen);
    board.setPosition(NSPoint::new(-area.x, area.y + area.h));
    window.contentView()?.layer()?.addSublayer(&board);
    Some((window, board))
}

/// Closes the windows once all animations that `animate` adds are over.
pub fn close_after(windows: Vec<Retained<NSWindow>>, animate: impl FnOnce()) {
    CATransaction::begin();
    let close = RcBlock::new(move || windows.iter().for_each(|window| window.close()));
    // SAFETY: Core Animation calls it on the main thread, where this runs, since windows can only be used there.
    unsafe { CATransaction::setCompletionBlock(Some(&close)) };
    animate();
    CATransaction::commit();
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

/// A point of the core in the layer of [`board`], since Core Animation counts upwards.
pub fn upwards((x, y): (f64, f64)) -> NSPoint {
    NSPoint::new(x, -y)
}

pub fn value<T: objc2::Encode + Copy + 'static>(of: T) -> Retained<AnyObject> {
    NSValue::new(of).into()
}
