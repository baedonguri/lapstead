//! Clicks on the small displays while the keys of their shortcut are held down.

use crate::ax;
use core_foundation::runloop::{kCFRunLoopCommonModes, CFRunLoop};
use core_graphics::event::{
    CGEventFlags, CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement, CGEventType, CallbackResult,
};

/// Makes every click a plain one until this is dropped, as if no key was held.
///
/// macOS brings an app to the front when its window is clicked with exactly Control and Option held, even a panel that
/// never does that otherwise. It decides so before the app hears of the click, so the keys have to be taken off earlier.
pub struct PlainClicks {
    _tap: CGEventTap<'static>,
}

impl PlainClicks {
    /// Call it on the main thread. `None` without Accessibility access, which this needs. Then no window can be moved
    /// either, so there is no reason to click.
    pub fn start() -> Option<Self> {
        // Without this check macOS would ask the person for access.
        if !ax::has_access() {
            return None;
        }
        let tap = CGEventTap::new(
            CGEventTapLocation::Session,
            CGEventTapPlacement::HeadInsertEventTap,
            CGEventTapOptions::Default,
            vec![CGEventType::LeftMouseDown, CGEventType::LeftMouseDragged, CGEventType::LeftMouseUp],
            |_, kind, event| {
                // It also hears when macOS turns it off, and there is no event then.
                if matches!(kind, CGEventType::LeftMouseDown | CGEventType::LeftMouseDragged | CGEventType::LeftMouseUp)
                {
                    event.set_flags(CGEventFlags::CGEventFlagNull);
                }
                CallbackResult::Keep
            },
        )
        .ok()?;
        let source = tap.mach_port().create_runloop_source(0).ok()?;
        // SAFETY: the name of the modes is a constant of the system.
        CFRunLoop::get_main().add_source(&source, unsafe { kCFRunLoopCommonModes });
        tap.enable();
        Some(Self { _tap: tap })
    }
}
