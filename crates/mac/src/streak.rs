//! Draws the light that a thrown window leaves behind, on its way to the next display.

use crate::overlay::{board, close_after, keyframes, number, upwards, value};
use lapstead_core::{Rect, Streak};
use objc2::rc::Retained;
use objc2_app_kit::{NSColor, NSScreen, NSStatusWindowLevel, NSWorkspace};
use objc2_foundation::{ns_string, MainThreadMarker, NSPoint, NSRect, NSSize};
use objc2_quartz_core::{CACurrentMediaTime, CALayer};

/// How many places are worked out per second. Core Animation fills in the rest.
const STEPS: f64 = 60.;
/// How long the light takes to go out at its end, in seconds.
const FADE: f64 = 0.22;
/// The lights that follow each other: how much later, in seconds, and how visible.
const TRAIL: [(f64, f64); 5] = [(0.08, 0.06), (0.06, 0.09), (0.04, 0.13), (0.02, 0.18), (0., 0.34)];
/// About like the corners of windows.
const CORNER: f64 = 12.;

pub fn show(mtm: MainThreadMarker, streak: &Streak) {
    if NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion() {
        return;
    }
    let color = NSColor::controlAccentColor();
    let begin = CACurrentMediaTime();
    // Every display draws everything, and what lies beyond its edges is cut off.
    let boards: Vec<_> = NSScreen::screens(mtm).iter().filter_map(|screen| board(mtm, &screen)).collect();
    let windows = boards.iter().map(|(window, _)| window.clone()).collect();
    close_after(windows, || {
        for (window, board) in &boards {
            window.setLevel(NSStatusWindowLevel);
            for (delay, opacity) in TRAIL {
                board.addSublayer(&light(streak, &color, opacity, begin + delay));
            }
            window.orderFrontRegardless();
        }
    });
}

fn light(streak: &Streak, color: &NSColor, opacity: f64, begin: f64) -> Retained<CALayer> {
    let layer = CALayer::new();
    layer.setBackgroundColor(Some(&color.CGColor()));
    layer.setCornerRadius(CORNER);
    layer.setOpacity(0.); // As it is before and after the animation.
    let time = Streak::TIME + FADE;
    let steps = (time * STEPS).ceil() as u32;
    let moments = || (0..=steps).map(|i| time * f64::from(i) / f64::from(steps));
    let places: Vec<_> = moments().map(|at| value(upwards(streak.frame_at(at).center()))).collect();
    let sizes: Vec<_> = moments().map(|at| value(size_of(streak.frame_at(at)))).collect();
    let shine = |at: f64| opacity * (1. - (at - Streak::TIME).max(0.) / FADE);
    let shines: Vec<_> = moments().map(|at| number(shine(at))).collect();
    layer.addAnimation_forKey(&keyframes(ns_string!("position"), &places, time, begin), None);
    layer.addAnimation_forKey(&keyframes(ns_string!("bounds"), &sizes, time, begin), None);
    layer.addAnimation_forKey(&keyframes(ns_string!("opacity"), &shines, time, begin), None);
    layer
}

fn size_of(frame: Rect) -> NSRect {
    NSRect::new(NSPoint::ZERO, NSSize::new(frame.w, frame.h))
}
