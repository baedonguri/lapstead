//! Noticing when the displays or the whole Mac sleep and wake up, and when the screen is locked.

use crate::on_main;
use lapstead_core::Power;
use objc2::rc::Retained;
use objc2::runtime::{NSObject, NSObjectProtocol};
use objc2::{define_class, msg_send, sel, AllocAnyThread, DefinedClass};
use objc2_app_kit::{
    NSWorkspace, NSWorkspaceDidWakeNotification, NSWorkspaceScreensDidSleepNotification,
    NSWorkspaceScreensDidWakeNotification, NSWorkspaceWillSleepNotification,
};
use objc2_foundation::{ns_string, NSDistributedNotificationCenter, NSNotification, NSNotificationSuspensionBehavior};
use std::rc::Rc;

type Report = (Power, Rc<dyn Fn(Power)>);

define_class!(
    // SAFETY: NSObject has no requirements for subclasses, and this one does not implement Drop.
    #[unsafe(super(NSObject))]
    #[name = "LapsteadPowerListener"]
    #[ivars = Report]
    /// Reports one kind of change.
    struct Listener;

    unsafe impl NSObjectProtocol for Listener {}

    impl Listener {
        #[unsafe(method(posted:))]
        fn posted(&self, _: &NSNotification) {
            let (power, tell) = self.ivars();
            tell(*power);
        }
    }
);

impl Listener {
    /// It lasts as long as the app, so no center is ever left with one that is gone.
    fn forever(power: Power, tell: &Rc<dyn Fn(Power)>) -> &'static Self {
        let listener = Self::alloc().set_ivars((power, tell.clone()));
        // SAFETY: the plain `init` of NSObject, on an object that was just allocated.
        let listener: Retained<Self> = unsafe { msg_send![super(listener), init] };
        // SAFETY: the reference that is given up here is never released.
        unsafe { &*Retained::into_raw(listener) }
    }
}

/// Call it on the main thread. Calls back there.
pub fn on_change(tell: impl Fn(Power) + 'static) {
    on_main();
    let tell: Rc<dyn Fn(Power)> = Rc::new(tell);
    // SAFETY: these names are constants of the framework.
    let power = unsafe {
        [
            (NSWorkspaceScreensDidSleepNotification, Power::Sleeping),
            (NSWorkspaceWillSleepNotification, Power::Sleeping),
            (NSWorkspaceScreensDidWakeNotification, Power::Woke),
            (NSWorkspaceDidWakeNotification, Power::Woke),
        ]
    };
    let workspace = NSWorkspace::sharedWorkspace().notificationCenter();
    for (name, power) in power {
        let listener = Listener::forever(power, &tell);
        // SAFETY: the listener has this method, which takes the notification. AppKit posts these on the main thread.
        unsafe { workspace.addObserver_selector_name_object(listener, sel!(posted:), Some(name), None) };
    }
    // There are no public names for these. Without them, windows that can't be moved behind the lock screen
    // stay where they are.
    let screen = [
        (ns_string!("com.apple.screenIsLocked"), Power::Locked),
        (ns_string!("com.apple.screenIsUnlocked"), Power::Unlocked),
    ];
    let everyone = NSDistributedNotificationCenter::defaultCenter();
    for (name, power) in screen {
        let listener = Listener::forever(power, &tell);
        // AppKit holds these back while the app is in the background, unless told otherwise.
        let at_once = NSNotificationSuspensionBehavior::DeliverImmediately;
        // SAFETY: as above. The center delivers on the main thread, which it was asked for on.
        unsafe {
            everyone.addObserver_selector_name_object_suspensionBehavior(
                listener,
                sel!(posted:),
                Some(name),
                None,
                at_once,
            );
        }
    }
}
