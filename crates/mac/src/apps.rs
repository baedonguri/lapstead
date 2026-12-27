//! Starting other apps, and noticing when one starts.

use block2::RcBlock;
use dispatch2::run_on_main;
use objc2_app_kit::{
    NSApplicationActivationPolicy, NSRunningApplication, NSWorkspace, NSWorkspaceApplicationKey,
    NSWorkspaceDidLaunchApplicationNotification, NSWorkspaceOpenConfiguration,
};
use objc2_foundation::{MainThreadMarker, NSNotification, NSString};
use std::ptr::NonNull;

/// Starts an app behind the others. Fails only if it is not installed.
pub fn open(bundle_id: &str) -> Result<(), String> {
    let bundle_id = bundle_id.to_owned();
    run_on_main(move |_| {
        let workspace = NSWorkspace::sharedWorkspace();
        let app = workspace
            .URLForApplicationWithBundleIdentifier(&NSString::from_str(&bundle_id))
            .ok_or("That app is not installed.")?;
        let how = NSWorkspaceOpenConfiguration::configuration();
        how.setActivates(false);
        workspace.openApplicationAtURL_configuration_completionHandler(&app, &how, None);
        Ok(())
    })
}

/// Calls back on the main thread with the bundle ID of every app with a Dock icon that starts.
pub fn on_start(_: MainThreadMarker, started: impl Fn(String) + 'static) {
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
    // SAFETY: called on the main thread, where AppKit posts this and so runs the block.
    let observer = unsafe {
        NSWorkspace::sharedWorkspace().notificationCenter().addObserverForName_object_queue_usingBlock(
            Some(NSWorkspaceDidLaunchApplicationNotification),
            None,
            None,
            &block,
        )
    };
    // It lasts as long as the app.
    std::mem::forget(observer);
}
