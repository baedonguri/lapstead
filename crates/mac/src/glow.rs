//! Lights up a place on the desktop, right behind the window that is dragged.

use crate::overlay::{clear_window, keyframes, number};
use crate::{drag, screens};
use block2::RcBlock;
use lapstead_core::{Glow, Rect};
use objc2::rc::Retained;
use objc2_app_kit::{NSColor, NSFloatingWindowLevel, NSNormalWindowLevel, NSWindow, NSWindowOrderingMode};
use objc2_foundation::{ns_string, MainThreadMarker, NSPoint, NSRect, NSSize};
use objc2_quartz_core::{CALayer, CATransaction};
use std::cell::RefCell;

/// How long the light takes to come and go, in seconds.
const FADE: f64 = 0.18;
/// How strong its inside and its edge are, and how wide the edge is: from afar, and when the window goes there.
const FAINT: (f64, f64, f64) = (0.10, 0.45, 2.);
const STRONG: (f64, f64, f64) = (0.28, 0.95, 4.);
/// About like the corners of windows.
const CORNER: f64 = 12.;

struct Light {
    place: Rect,
    window: Retained<NSWindow>,
    layer: Retained<CALayer>,
}

thread_local! {
    /// The place that is lit up. Only the main thread has one.
    static LIGHT: RefCell<Option<Light>> = const { RefCell::new(None) };
}

pub fn show(mtm: MainThreadMarker, glow: Option<Glow>) {
    LIGHT.with_borrow_mut(|light| {
        if let Some(old) = light.take_if(|light| glow.is_none_or(|glow| glow.place != light.place)) {
            old.put_out();
        }
        let Some(glow) = glow else { return };
        if light.is_none() {
            *light = Light::new(mtm, glow.place);
        }
        if let Some(light) = light {
            light.set_strength(if glow.is_near { STRONG } else { FAINT });
        }
    });
}

impl Light {
    fn new(mtm: MainThreadMarker, place: Rect) -> Option<Self> {
        let window = clear_window(mtm, screens::for_app_kit(mtm, &place));
        let layer = CALayer::new();
        layer.setFrame(NSRect::new(NSPoint::ZERO, NSSize::new(place.w, place.h)));
        layer.setCornerRadius(CORNER);
        window.contentView()?.layer()?.addSublayer(&layer);
        let light = Self { place, window, layer };
        light.fade([0., 1.]);
        if let Some(dragged) = drag::window() {
            light.window.setLevel(NSNormalWindowLevel);
            light.window.orderWindow_relativeTo(NSWindowOrderingMode::Below, dragged as isize);
        } else {
            // The mouse was faster and let go of it. The light goes out in a moment.
            light.window.setLevel(NSFloatingWindowLevel);
            light.window.orderFrontRegardless();
        }
        Some(light)
    }

    /// Core Animation makes the change a soft one by itself.
    fn set_strength(&self, (inside, edge, width): (f64, f64, f64)) {
        let color = |alpha| NSColor::controlAccentColor().colorWithAlphaComponent(alpha).CGColor();
        self.layer.setBackgroundColor(Some(&color(inside)));
        self.layer.setBorderColor(Some(&color(edge)));
        self.layer.setBorderWidth(width);
    }

    fn put_out(self) {
        let Self { window, layer, .. } = self;
        CATransaction::begin();
        let close = RcBlock::new(move || window.close());
        // SAFETY: Core Animation calls it once, on the main thread, where this runs.
        unsafe { CATransaction::setCompletionBlock(Some(&close)) };
        layer.addAnimation_forKey(&keyframes(ns_string!("opacity"), &[1., 0.].map(number), FADE, 0.), None);
        CATransaction::commit();
    }

    fn fade(&self, from_to: [f64; 2]) {
        self.layer.addAnimation_forKey(&keyframes(ns_string!("opacity"), &from_to.map(number), FADE, 0.), None);
    }
}
