//! Draws the scene of the core over everything on screen. Each display gets a clear window that lets every click
//! through, and Core Animation moves the icons, so other apps can't make it stutter.

use crate::{icons, screens};
use block2::StackBlock;
use dispatch2::{run_on_main, DispatchQueue, DispatchTime};
use lapstead_core::{Flight, Scene};
use objc2::rc::{autoreleasepool, Retained};
use objc2::runtime::AnyObject;
use objc2::MainThreadOnly;
use objc2_app_kit::{
    NSApplication, NSBackingStoreType, NSColor, NSScreen, NSStatusWindowLevel, NSWindow, NSWindowCollectionBehavior,
    NSWindowStyleMask, NSWorkspace,
};
use objc2_core_graphics::CGImage;
use objc2_foundation::{ns_string, MainThreadMarker, NSArray, NSNumber, NSPoint, NSRect, NSSize, NSString, NSValue};
use objc2_quartz_core::{kCAFillModeBoth, CACurrentMediaTime, CAKeyframeAnimation, CALayer, CAMediaTiming};
use std::cell::RefCell;
use std::sync::mpsc;
use std::time::Duration;

/// How many places of an icon are worked out per second. Core Animation fills in the rest.
const STEPS: f64 = 60.;
/// For making the windows and layers before the first picture, in seconds.
const START: f64 = 0.1;
/// Drawing icons for the first time can take a few tenths of a second. When it takes longer than this, the windows go to
/// their places without a scene.
const PATIENCE: Duration = Duration::from_secs(2);
/// How long the sheets take to uncover the windows, in seconds.
const FADE: f64 = 0.24;
/// The icons that follow each icon: how much later, in seconds, and how visible.
const TRAIL: [(f64, f32); 3] = [(0.09, 0.12), (0.045, 0.28), (0., 1.)];
/// The corners of the sheets, about like those of windows.
const CORNER: f64 = 10.;

thread_local! {
    /// The windows of the scene on screen, one for each display. Only the main thread has any.
    static STAGE: RefCell<Vec<Retained<NSWindow>>> = const { RefCell::new(vec![]) };
    /// Those of the scene before, until they have faded.
    static FADING: RefCell<Vec<Retained<NSWindow>>> = const { RefCell::new(vec![]) };
}

/// Returns once the places of the windows are covered. Never call it on the main thread.
pub fn play(scene: &Scene) {
    if run_on_main(|_| NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()) {
        return;
    }
    let Some(images) = images_for(scene) else { return };
    let covers = scene.covers();
    let scene = scene.clone();
    let is_shown = run_on_main(move |mtm| {
        let show = Show::new(mtm, &scene, images);
        let begin = CACurrentMediaTime() + START;
        let stage: Vec<_> = NSScreen::screens(mtm).iter().filter_map(|s| show.put_on(mtm, &s, begin)).collect();
        let is_shown = !stage.is_empty();
        close(&STAGE.replace(stage));
        is_shown
    });
    if is_shown {
        std::thread::sleep(Duration::from_secs_f64(START + covers));
    }
}

/// The icon of every flight, `None` for an app that is gone by now. Nothing at all when they are not ready in time: they
/// come from another process, and neither the app nor the windows may wait for one that hangs.
fn images_for(scene: &Scene) -> Option<Vec<Option<Retained<CGImage>>>> {
    let apps: Vec<_> = scene.flights.iter().map(|flight| flight.bundle_id.clone()).collect();
    let (done, images) = mpsc::channel();
    std::thread::spawn(move || {
        let drawn = autoreleasepool(|_| apps.iter().map(|id| icons::image_of(id, Flight::ICON)).collect());
        // Nobody listens any more when it took too long.
        let _ = done.send(drawn);
    });
    images.recv_timeout(PATIENCE).ok()
}

/// Uncovers the windows and returns at once.
pub fn end() {
    run_on_main(|_| {
        let stage = STAGE.take();
        for window in &stage {
            let Some(layer) = window.contentView().and_then(|view| view.layer()) else { continue };
            let fade = keyframes(ns_string!("opacity"), &[1., 0.].map(number), FADE, 0.);
            layer.addAnimation_forKey(&fade, None);
        }
        close(&FADING.replace(stage));
    });
    let faded = DispatchTime::try_from(Duration::from_secs_f64(FADE)).unwrap_or(DispatchTime::NOW);
    let _ = DispatchQueue::main().after(faded, || close(&FADING.take()));
}

fn close(windows: &[Retained<NSWindow>]) {
    for window in windows {
        window.close();
    }
}

fn clear_window(mtm: MainThreadMarker, frame: NSRect) -> Retained<NSWindow> {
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
    // Above the Dock and the menu bar.
    window.setLevel(NSStatusWindowLevel);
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

/// The color of an empty window, light or dark like the app.
fn sheet_color(mtm: MainThreadMarker) -> Retained<NSColor> {
    let color = RefCell::new(NSColor::windowBackgroundColor());
    // A color of the system means light or dark only until it is turned into fixed parts.
    let fix = StackBlock::new(|| {
        let fixed = NSColor::colorWithCGColor(&color.borrow().CGColor());
        if let Some(fixed) = fixed {
            color.replace(fixed);
        }
    });
    NSApplication::sharedApplication(mtm).effectiveAppearance().performAsCurrentDrawingAppearance(&fix);
    color.into_inner()
}

type Values = Vec<Retained<AnyObject>>;

/// The scene as Core Animation takes it. All displays share it, so an icon that crosses from one to the next is the
/// same at the same moment. Its points are those of the core with y turned around, because AppKit counts upwards.
struct Show {
    seconds: f64,
    color: Retained<NSColor>,
    tracks: Vec<Track>,
}

/// What belongs to one window.
struct Track {
    /// All its layers share it, so it is drawn only once, before the scene begins. `None` for an app that is gone by
    /// now.
    image: Option<Retained<CGImage>>,
    places: Values,
    sizes: Values,
    /// The center of the sheet.
    center: NSPoint,
    sheets: Values,
    /// When the sheet is visible.
    is_open: Values,
}

impl Show {
    fn new(mtm: MainThreadMarker, scene: &Scene, images: Vec<Option<Retained<CGImage>>>) -> Self {
        let track = |(flight, image): (&Flight, _)| {
            let is_open = |time| number(f64::from(u8::from(time >= flight.lands())));
            let icons: Vec<_> = moments(scene).map(|time| flight.icon_at(time)).collect();
            Track {
                image,
                places: icons.iter().map(|(center, _)| value(upwards(*center))).collect(),
                sizes: icons.iter().map(|(_, size)| number(*size)).collect(),
                center: upwards(flight.to.center()),
                sheets: moments(scene).map(|time| value(sized(flight.sheet_at(time)))).collect(),
                is_open: moments(scene).map(is_open).collect(),
            }
        };
        let tracks = scene.flights.iter().zip(images).map(track).collect();
        Self { seconds: scene.covers(), color: sheet_color(mtm), tracks }
    }

    /// Every display draws everything, and what lies beyond its edges is cut off. `begin` is in the time of Core
    /// Animation.
    fn put_on(&self, mtm: MainThreadMarker, screen: &NSScreen, begin: f64) -> Option<Retained<NSWindow>> {
        let window = clear_window(mtm, screen.frame());
        let board = CALayer::new();
        let area = screens::frame_of(mtm, screen);
        board.setPosition(NSPoint::new(-area.x, area.y + area.h));
        window.contentView()?.layer()?.addSublayer(&board);
        for track in &self.tracks {
            board.addSublayer(&self.sheet(track, begin));
        }
        for track in &self.tracks {
            let Some(image) = &track.image else { continue };
            for (delay, opacity) in TRAIL {
                let icon = self.icon(track, image, begin + delay);
                icon.setOpacity(opacity);
                board.addSublayer(&icon);
            }
        }
        window.orderFrontRegardless();
        Some(window)
    }

    fn icon(&self, track: &Track, image: &CGImage, begin: f64) -> Retained<CALayer> {
        let layer = CALayer::new();
        layer.setBounds(sized((Flight::ICON, Flight::ICON)));
        // SAFETY: an image is something a layer can show.
        unsafe { layer.setContents(Some(image.as_ref())) };
        layer.addAnimation_forKey(&keyframes(ns_string!("position"), &track.places, self.seconds, begin), None);
        layer.addAnimation_forKey(&keyframes(ns_string!("transform.scale"), &track.sizes, self.seconds, begin), None);
        layer
    }

    fn sheet(&self, track: &Track, begin: f64) -> Retained<CALayer> {
        let layer = CALayer::new();
        layer.setPosition(track.center);
        layer.setBackgroundColor(Some(&self.color.CGColor()));
        layer.setCornerRadius(CORNER);
        layer.addAnimation_forKey(&keyframes(ns_string!("bounds"), &track.sheets, self.seconds, begin), None);
        layer.addAnimation_forKey(&keyframes(ns_string!("opacity"), &track.is_open, self.seconds, begin), None);
        layer
    }
}

/// From the start until everything is covered, both included.
fn moments(scene: &Scene) -> impl Iterator<Item = f64> {
    let end = scene.covers();
    let steps = (end * STEPS).ceil();
    (0..=steps as u32).map(move |i| end * f64::from(i) / steps)
}

/// Goes through the values at an even pace and stays at the last one. `begin` 0 is now.
fn keyframes(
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

fn upwards((x, y): (f64, f64)) -> NSPoint {
    NSPoint::new(x, -y)
}

fn sized((w, h): (f64, f64)) -> NSRect {
    NSRect::new(NSPoint::ZERO, NSSize::new(w, h))
}

fn number(n: f64) -> Retained<AnyObject> {
    NSNumber::new_f64(n).into()
}

fn value<T: objc2::Encode + Copy + 'static>(of: T) -> Retained<AnyObject> {
    NSValue::new(of).into()
}
