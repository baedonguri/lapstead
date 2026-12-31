//! Reading and arranging displays, and noticing when they change.

use crate::on_main;
use block2::RcBlock;
use core_graphics::display::{CGConfigureOption, CGDisplay, CGError};
use lapstead_core::{Display, Rect};
use objc2::rc::Retained;
use objc2_app_kit::{NSApplicationDidChangeScreenParametersNotification, NSScreen};
use objc2_foundation::{
    ns_string, MainThreadMarker, NSNotification, NSNotificationCenter, NSNumber, NSPoint, NSRect, NSSize,
};
use std::ptr::NonNull;

pub fn read(mtm: MainThreadMarker) -> Vec<Display> {
    read_with_ids(mtm).into_iter().map(|(_, d)| d).collect()
}

/// Sets the top left corner of each display, named by its current frame. Stays after a restart,
/// like a change in System Settings.
pub fn arrange(mtm: MainThreadMarker, moves: &[(Rect, (f64, f64))]) -> Result<(), CGError> {
    let main = CGDisplay::main();
    let config = main.begin_configuration()?;
    for (id, display) in read_with_ids(mtm) {
        let Some((_, (x, y))) = moves.iter().find(|(from, _)| *from == display.frame) else { continue };
        if let Err(e) = CGDisplay::new(id).configure_display_origin(&config, x.round() as i32, y.round() as i32) {
            let _ = main.cancel_configuration(&config);
            return Err(e);
        }
    }
    main.complete_configuration(&config, CGConfigureOption::ConfigurePermanently)
}

/// The screen with this frame.
pub fn at(mtm: MainThreadMarker, frame: &Rect) -> Option<Retained<NSScreen>> {
    let flip = flipped(mtm);
    NSScreen::screens(mtm).iter().find(|s| flip(s.frame()) == *frame)
}

/// The frame of a screen as the core measures it.
pub fn frame_of(mtm: MainThreadMarker, screen: &NSScreen) -> Rect {
    flipped(mtm)(screen.frame())
}

/// The usable area of a screen, without the menu bar and the Dock, as the core measures it.
pub fn visible_of(mtm: MainThreadMarker, screen: &NSScreen) -> Rect {
    flipped(mtm)(screen.visibleFrame())
}

/// The way back from the core to AppKit.
pub fn to_appkit(mtm: MainThreadMarker, r: &Rect) -> NSRect {
    // Turning it over twice changes nothing.
    let turned = flipped(mtm)(NSRect::new(NSPoint::new(r.x, r.y), NSSize::new(r.w, r.h)));
    NSRect::new(NSPoint::new(turned.x, turned.y), NSSize::new(turned.w, turned.h))
}

/// AppKit measures from the bottom left of the first screen; everything else here from the top left.
fn flipped(mtm: MainThreadMarker) -> impl Fn(NSRect) -> Rect {
    let first = NSScreen::screens(mtm).firstObject().map_or(NSRect::ZERO, |s| s.frame());
    let top = first.origin.y + first.size.height;
    move |r| Rect::new(r.origin.x, top - r.origin.y - r.size.height, r.size.width, r.size.height)
}

fn read_with_ids(mtm: MainThreadMarker) -> Vec<(u32, Display)> {
    let flip = flipped(mtm);
    NSScreen::screens(mtm)
        .iter()
        .filter_map(|s| {
            let number = s.deviceDescription().objectForKey(ns_string!("NSScreenNumber"))?;
            let id = number.downcast_ref::<NSNumber>()?.unsignedIntValue();
            let d = CGDisplay::new(id);
            let display = Display {
                vendor: d.vendor_number(),
                model: d.model_number(),
                serial: d.serial_number(),
                builtin: d.is_builtin(),
                name: s.localizedName().to_string(),
                frame: flip(s.frame()),
                visible: flip(s.visibleFrame()),
            };
            Some((id, display))
        })
        .collect()
}

/// Call it on the main thread. Calls back there, often several times for one cable. The Dock moving counts too.
pub fn on_change(changed: impl Fn() + 'static) {
    on_main();
    let block = RcBlock::new(move |_: NonNull<NSNotification>| changed());
    // SAFETY: called on the main thread, where AppKit posts this and so runs the block.
    let observer = unsafe {
        NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
            Some(NSApplicationDidChangeScreenParametersNotification),
            None,
            None,
            &block,
        )
    };
    // It lasts as long as the app.
    std::mem::forget(observer);
}
