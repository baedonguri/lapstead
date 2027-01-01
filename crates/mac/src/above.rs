//! Shows a window of this app above all others without bringing the app to the front. A click on a normal window does
//! that, and one of an app with a Dock icon stays behind other apps in full screen. Only a panel is different, so the
//! content of the window moves into one.

use crate::clicks::PlainClicks;
use crate::screens;
use dispatch2::run_on_main;
use lapstead_core::Rect;
use objc2::rc::Retained;
use objc2::MainThreadOnly;
use objc2_app_kit::{
    NSApplication, NSBackingStoreType, NSColor, NSEvent, NSPanel, NSScreen, NSStatusWindowLevel, NSView,
    NSWindowAnimationBehavior, NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_foundation::{MainThreadMarker, NSMouseInRect, NSRect};
use std::cell::RefCell;
use std::collections::HashMap;

/// The corners of the panel, about like those of the windows of macOS.
const CORNER: f64 = 16.;

thread_local! {
    /// The panels made so far, by the title of their window. Only the main thread has any. They last as long as the app.
    static PANELS: RefCell<HashMap<String, Retained<NSPanel>>> = RefCell::default();
    /// Only while a panel shows, so no other click is touched.
    static CLICKS: RefCell<Option<PlainClicks>> = const { RefCell::new(None) };
}

/// `frame` answers where, see [`Platform::show_above`](lapstead_core::Platform::show_above).
pub fn show(title: &str, frame: impl Fn(&[Rect], &Rect) -> Rect + Send + 'static) {
    let title = title.to_owned();
    run_on_main(move |mtm| {
        let (Some(panel), Some(on)) = (panel_of(mtm, &title), screen_with_mouse(mtm)) else { return };
        let displays: Vec<_> = NSScreen::screens(mtm).iter().map(|s| screens::frame_of(mtm, &s)).collect();
        let frame = frame(&displays, &screens::visible_of(mtm, &on));
        panel.setFrame_display(screens::to_appkit(mtm, &frame), true);
        panel.orderFrontRegardless();
        CLICKS.set(PlainClicks::start());
    });
}

pub fn hide(title: &str) {
    let title = title.to_owned();
    run_on_main(move |_| {
        CLICKS.take();
        PANELS.with_borrow(|panels| panels.get(&title).inspect(|panel| panel.orderOut(None)).is_some());
    });
}

/// The panel with the content of the window of this title. `None` while there is no such window.
fn panel_of(mtm: MainThreadMarker, title: &str) -> Option<Retained<NSPanel>> {
    if let Some(panel) = PANELS.with_borrow(|panels| panels.get(title).cloned()) {
        return Some(panel);
    }
    let windows = NSApplication::sharedApplication(mtm).windows();
    let window = windows.iter().find(|window| window.title().to_string() == title)?;
    let content = window.contentView()?;
    // Its owner expects a window to have some content.
    window.setContentView(Some(&NSView::new(mtm)));
    let panel = new_panel(mtm);
    panel.setContentView(Some(&content));
    content.setWantsLayer(true);
    if let Some(layer) = content.layer() {
        layer.setCornerRadius(CORNER);
        layer.setMasksToBounds(true);
    }
    PANELS.with_borrow_mut(|panels| panels.insert(title.to_owned(), panel.clone()));
    Some(panel)
}

/// Without a title bar it can't get the keyboard, and with `NonactivatingPanel` a click on it leaves the app in front
/// where it is.
fn new_panel(mtm: MainThreadMarker) -> Retained<NSPanel> {
    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(mtm),
        NSRect::ZERO,
        NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
        NSBackingStoreType::Buffered,
        false,
    );
    // SAFETY: the panel is never released by closing it, so `Retained` stays its owner.
    unsafe { panel.setReleasedWhenClosed(false) };
    panel.setOpaque(false);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setHasShadow(true);
    // macOS would grow it in and shrink it out, which takes a fifth of a second.
    panel.setAnimationBehavior(NSWindowAnimationBehavior::None);
    // Panels hide while another app is in front, which is when this one is needed.
    panel.setHidesOnDeactivate(false);
    // Above the Dock and the menu bar.
    panel.setLevel(NSStatusWindowLevel);
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle
            | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );
    panel
}

fn screen_with_mouse(mtm: MainThreadMarker) -> Option<Retained<NSScreen>> {
    let mouse = NSEvent::mouseLocation();
    let screens = NSScreen::screens(mtm);
    screens.iter().find(|s| NSMouseInRect(mouse, s.frame(), false)).or_else(|| screens.firstObject())
}
