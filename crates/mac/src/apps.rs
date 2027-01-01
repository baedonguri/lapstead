//! Starting other apps, and noticing when one starts.

use crate::on_main;
use block2::RcBlock;
use dispatch2::run_on_main;
use lapstead_core::Error;
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSRunningApplication, NSWorkspace,
    NSWorkspaceActiveSpaceDidChangeNotification, NSWorkspaceApplicationKey,
    NSWorkspaceDidActivateApplicationNotification, NSWorkspaceDidLaunchApplicationNotification,
    NSWorkspaceDidUnhideApplicationNotification, NSWorkspaceOpenConfiguration,
};
use objc2_foundation::{NSNotification, NSString};
use std::ptr::NonNull;

/// Starts an app behind the others. Fails only if it is not installed.
pub fn open(bundle_id: &str) -> Result<(), Error> {
    let bundle_id = bundle_id.to_owned();
    run_on_main(move |_| {
        let workspace = NSWorkspace::sharedWorkspace();
        let app = workspace
            .URLForApplicationWithBundleIdentifier(&NSString::from_str(&bundle_id))
            .ok_or(Error::NotInstalled)?;
        let how = NSWorkspaceOpenConfiguration::configuration();
        how.setActivates(false);
        workspace.openApplicationAtURL_configuration_completionHandler(&app, &how, None);
        Ok(())
    })
}

/// Hides an app or shows it again, which leaves the one in front where it is. Answers whether macOS took it on.
pub fn set_hidden(bundle_id: &str, hidden: bool) -> bool {
    let bundle_id = bundle_id.to_owned();
    run_on_main(move |_| {
        let apps = NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str(&bundle_id));
        // Every one of them, since an app can run twice.
        apps.iter().map(|app| if hidden { app.hide() } else { app.unhide() }).fold(false, |any, done| any | done)
    })
}

/// The process of the app the person works in.
pub fn front() -> Option<i32> {
    run_on_main(|_| Some(NSWorkspace::sharedWorkspace().frontmostApplication()?.processIdentifier()))
}

/// Makes this app the one the person works in.
pub fn come_forward() {
    // `activate` only asks for it, and macOS says no while the person seems to work in another app.
    #[allow(deprecated)]
    run_on_main(|mtm| NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true));
}

/// Call it on the main thread. Calls back there with the bundle ID of every app with a Dock icon that starts.
pub fn on_start(started: impl Fn(String) + 'static) {
    on_main();
    let block = RcBlock::new(move |note: NonNull<NSNotification>| {
        // SAFETY: AppKit passes a valid notification, and the key is a constant string of the framework.
        let app = unsafe { note.as_ref().userInfo().and_then(|info| info.objectForKey(NSWorkspaceApplicationKey)) };
        let Some(app) = app.and_then(|app| app.downcast::<NSRunningApplication>().ok()) else { return };
        if app.activationPolicy() == NSApplicationActivationPolicy::Regular {
            if let Some(id) = app.bundleIdentifier() {
                started(id.to_string());
            }
        }
    });
    // SAFETY: the name is a constant of the framework.
    observe(unsafe { NSWorkspaceDidLaunchApplicationNotification }, &block);
}

/// Call it on the main thread. Calls back there when another desktop or app comes to the front, or a hidden app
/// is shown again.
pub fn on_show(shown: impl Fn() + 'static) {
    on_main();
    let block = RcBlock::new(move |_: NonNull<NSNotification>| shown());
    // SAFETY: these names are constants of the framework.
    let names = unsafe {
        [
            NSWorkspaceActiveSpaceDidChangeNotification,
            NSWorkspaceDidActivateApplicationNotification,
            NSWorkspaceDidUnhideApplicationNotification,
        ]
    };
    for name in names {
        observe(name, &block);
    }
}

/// For as long as the app runs. Only called on the main thread.
fn observe(name: &NSString, block: &RcBlock<dyn Fn(NonNull<NSNotification>)>) {
    let center = NSWorkspace::sharedWorkspace().notificationCenter();
    // SAFETY: AppKit posts these on the main thread and so runs the block there, where it was made.
    let observer = unsafe { center.addObserverForName_object_queue_usingBlock(Some(name), None, None, block) };
    std::mem::forget(observer);
}

pub fn come_forward_by_ax() {
    run_on_main(|_| crate::ax::Element::app(std::process::id() as i32).set_frontmost());
}
