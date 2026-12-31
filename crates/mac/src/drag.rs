//! Noticing that the mouse moves a window of another app.
//!
//! macOS reports what the mouse does but not to which window, so the window under it is looked at while the button is
//! down. That needs no permission, asks no other app, and costs nothing while nothing is dragged.

use crate::{mark, on_main, started};
use block2::RcBlock;
use core_foundation::base::{CFType, TCFType};
use core_foundation::dictionary::CFDictionary;
use core_foundation::number::CFNumber;
use core_foundation::string::{CFString, CFStringRef};
use core_graphics::geometry::CGRect;
use core_graphics::window::{
    copy_window_info, kCGWindowBounds, kCGWindowLayer, kCGWindowListOptionIncludingWindow, kCGWindowOwnerPID,
};
use lapstead_core::{Hold, Rect, Signal, WindowMark};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSEvent, NSEventMask, NSEventType, NSRunningApplication, NSWindow};
use objc2_core_graphics::CGEvent;
use objc2_foundation::MainThreadMarker;
use std::cell::RefCell;
use std::ptr::NonNull;
use std::time::Duration;

/// The layer of normal windows. Panels, menus and the Dock are on others.
const NORMAL: i32 = 0;
/// A window that is still where it was after the mouse went this far, in points, for this long, is not what the mouse
/// drags. Both have to pass: a fast hand is far away before the window follows, and a slow one takes long to start.
const FAR: f64 = 100.;
const LONG: Duration = Duration::from_millis(300);

type Tell = Box<dyn Fn(Signal)>;

/// Only the main thread has any of this.
#[derive(Default)]
struct Watch {
    tell: Option<Tell>,
    /// What macOS gave for the reports of the mouse. `None` while nobody wants to know.
    monitor: Option<Retained<AnyObject>>,
    press: Press,
}

/// The mouse button since it went down.
#[derive(Default)]
enum Press {
    /// It is up, or did not move yet.
    #[default]
    Idle,
    On(Grip),
    /// It drags something that is no window, such as a selection of text.
    Elsewhere,
}

/// Where the mouse was, and when since the Mac was started.
#[derive(Clone, Copy, Default)]
struct Moment {
    mouse: (f64, f64),
    at: Duration,
}

/// The window under the mouse when the drag began.
struct Grip {
    number: u32,
    mark: WindowMark,
    frame: Rect,
    since: Moment,
    has_changed: bool,
    is_moving: bool,
}

thread_local! {
    static WATCH: RefCell<Watch> = RefCell::default();
}

/// Call it on the main thread. Calls back there.
pub fn on_drag(tell: impl Fn(Signal) + 'static) {
    on_main();
    WATCH.with_borrow_mut(|watch| watch.tell = Some(Box::new(tell)));
}

/// Starts or stops looking at the mouse. Only called on the main thread.
pub fn watch(on: bool) {
    WATCH.with_borrow_mut(|watch| {
        if on == watch.monitor.is_some() {
            return;
        }
        watch.press = Press::Idle;
        if let Some(monitor) = watch.monitor.take() {
            // SAFETY: it comes from the call below and is removed only once.
            unsafe { NSEvent::removeMonitor(&monitor) };
        } else {
            let block = RcBlock::new(|event: NonNull<NSEvent>| {
                // SAFETY: AppKit passes a valid event.
                on_event(unsafe { event.as_ref() });
            });
            let events = NSEventMask::LeftMouseDown | NSEventMask::LeftMouseDragged | NSEventMask::LeftMouseUp;
            watch.monitor = NSEvent::addGlobalMonitorForEventsMatchingMask_handler(events, &block);
        }
    });
}

/// The window that is dragged now, by its number. Only called on the main thread.
pub fn window() -> Option<u32> {
    WATCH.with_borrow(|watch| match &watch.press {
        Press::On(grip) if grip.is_moving => Some(grip.number),
        _ => None,
    })
}

/// AppKit reports the mouse on the main thread, and only what goes to other apps.
fn on_event(event: &NSEvent) {
    let mtm = on_main();
    WATCH.with_borrow_mut(|watch| {
        let signal = match event.r#type() {
            NSEventType::LeftMouseDragged => watch.press.drag(mtm, Moment::of(event)),
            NSEventType::LeftMouseUp => std::mem::take(&mut watch.press).drop_it(Moment::of(event)),
            // The button goes down again although nobody saw it go up, as behind the lock screen.
            _ => std::mem::take(&mut watch.press).is_moving().then_some(Signal::DragLost),
        };
        if let (Some(tell), Some(signal)) = (&watch.tell, signal) {
            tell(signal);
        }
    });
}

impl Moment {
    fn of(event: &NSEvent) -> Self {
        // The place of the event, not the one the mouse has by now.
        let mouse = event.CGEvent().map(|e| CGEvent::location(Some(&e))).map_or((0., 0.), |at| (at.x, at.y));
        Self { mouse, at: Duration::from_secs_f64(event.timestamp().max(0.)) }
    }
}

impl Press {
    fn drag(&mut self, mtm: MainThreadMarker, now: Moment) -> Option<Signal> {
        if matches!(self, Self::Idle) {
            *self = Grip::under_mouse(mtm, now).map_or(Self::Elsewhere, Self::On);
        }
        let Self::On(grip) = self else { return None };
        let hold = grip.follow(frame_of(grip.number)?, now);
        if grip.is_left_behind(now) {
            *self = Self::Elsewhere;
        }
        hold.map(Signal::Dragged)
    }

    fn is_moving(&self) -> bool {
        matches!(self, Self::On(grip) if grip.is_moving)
    }

    fn drop_it(self, now: Moment) -> Option<Signal> {
        let Self::On(mut grip) = self else { return None };
        // The window may be closed by now, but the drag has to end.
        let frame = frame_of(grip.number).unwrap_or(grip.frame);
        grip.follow(frame, now).map(Signal::Dropped)
    }
}

impl Grip {
    fn under_mouse(mtm: MainThreadMarker, since: Moment) -> Option<Self> {
        let number = NSWindow::windowNumberAtPoint_belowWindowWithWindowNumber(NSEvent::mouseLocation(), 0, mtm);
        let number = u32::try_from(number).ok()?;
        let info = Info::of(number)?;
        if info.layer()? != NORMAL {
            return None;
        }
        let pid = info.owner()?;
        let app = NSRunningApplication::runningApplicationWithProcessIdentifier(pid)?;
        let (mark, frame) = (mark(started(&app)?, pid, number), info.frame()?);
        Some(Self { number, mark, frame, since, has_changed: false, is_moving: false })
    }

    /// Whether the mouse drags something else, so that nothing has to be asked until the button goes down again.
    fn is_left_behind(&self, now: Moment) -> bool {
        let far = (now.mouse.0 - self.since.mouse.0).hypot(now.mouse.1 - self.since.mouse.1);
        !self.has_changed && far >= FAR && now.at.saturating_sub(self.since.at) >= LONG
    }

    /// `None` until the window moves. One that is resized at its left or top edge changes its size at the same time,
    /// and so does one that macOS takes out of a tile, which starts to move right after that.
    fn follow(&mut self, frame: Rect, Moment { mouse, at }: Moment) -> Option<Hold> {
        let before = std::mem::replace(&mut self.frame, frame);
        self.has_changed |= frame != before;
        self.is_moving |= (frame.w, frame.h) == (before.w, before.h) && frame != before;
        self.is_moving.then(|| Hold { window: self.mark.clone(), frame, mouse, at })
    }
}

fn frame_of(window: u32) -> Option<Rect> {
    Info::of(window)?.frame()
}

/// What the window server tells about a window, without asking its app.
struct Info(CFDictionary<CFString, CFType>);

impl Info {
    fn of(window: u32) -> Option<Self> {
        let list = copy_window_info(kCGWindowListOptionIncludingWindow, window)?;
        let info = *list.get(0)?;
        // SAFETY: the list holds one dictionary for each window, with text as keys, and lends it, so it is retained.
        Some(Self(unsafe { CFDictionary::wrap_under_get_rule(info.cast()) }))
    }

    fn layer(&self) -> Option<i32> {
        // SAFETY: a constant of the framework, like the ones below.
        self.get(unsafe { kCGWindowLayer })?.downcast::<CFNumber>()?.to_i32()
    }

    fn owner(&self) -> Option<i32> {
        // SAFETY: see above.
        self.get(unsafe { kCGWindowOwnerPID })?.downcast::<CFNumber>()?.to_i32()
    }

    fn frame(&self) -> Option<Rect> {
        // SAFETY: see above.
        let bounds = self.get(unsafe { kCGWindowBounds })?.downcast::<CFDictionary>()?;
        let r = CGRect::from_dict_representation(&bounds)?;
        Some(Rect::new(r.origin.x, r.origin.y, r.size.width, r.size.height))
    }

    fn get(&self, key: CFStringRef) -> Option<CFType> {
        // SAFETY: only called with constants of the framework, which are valid and only lent.
        let key = unsafe { CFString::wrap_under_get_rule(key) };
        self.0.find(&key).map(|value| value.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOME: Rect = Rect::new(100., 100., 600., 400.);

    fn follow(grip: &mut Grip, frame: Rect) -> Option<Hold> {
        grip.follow(frame, Moment::default())
    }

    fn grip() -> Grip {
        Grip {
            number: 1,
            mark: "app".to_owned().into(),
            frame: HOME,
            since: Moment::default(),
            has_changed: false,
            is_moving: false,
        }
    }

    #[test]
    fn a_window_counts_as_dragged_once_it_moves() {
        let mut grip = grip();
        assert_eq!(follow(&mut grip, HOME), None);
        let frame = Rect::new(104., 100., 600., 400.);
        assert_eq!(follow(&mut grip, frame).map(|hold| hold.frame), Some(frame));
        assert!(follow(&mut grip, frame).is_some(), "resting for a moment does not end it");
    }

    #[test]
    fn a_window_that_is_resized_is_not_dragged() {
        let mut grip = grip();
        for step in 1..20 {
            let d = f64::from(step);
            assert_eq!(follow(&mut grip, Rect::new(100. + d, 100. + d, 600. - d, 400. - d)), None);
        }
    }

    #[test]
    fn a_window_that_stays_while_the_mouse_goes_far_is_not_asked_about_any_longer() {
        let after = |ms, x| Moment { mouse: (x, 0.), at: Duration::from_millis(ms) };
        let mut grip = grip();
        assert!(!grip.is_left_behind(after(60, 200.)), "the window may follow in a moment");
        assert!(!grip.is_left_behind(after(2000, 3.)), "the hand may be slow");
        assert!(grip.is_left_behind(after(300, 100.)));
        follow(&mut grip, Rect::new(150., 102., 500., 300.));
        assert!(!grip.is_left_behind(after(2000, 900.)), "it leaves a tile or gets another size");
    }

    #[test]
    fn a_window_that_leaves_a_tile_is_dragged_once_it_has_its_size() {
        let mut grip = grip();
        assert_eq!(follow(&mut grip, Rect::new(150., 102., 500., 300.)), None);
        assert!(follow(&mut grip, Rect::new(155., 104., 500., 300.)).is_some());
    }
}
