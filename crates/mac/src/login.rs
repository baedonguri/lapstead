//! Starting the app when the person logs in. macOS keeps this setting and lists it in System Settings.

use crate::on_main;
use lapstead_core::Error;
use objc2_foundation::NSAppleEventManager;
use objc2_service_management::{SMAppService, SMAppServiceStatus};

const fn code(name: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*name)
}
const OPEN_APP: u32 = code(b"oapp"); // kAEOpenApplication
const REASON: u32 = code(b"prdt"); // keyAEPropData
const AT_LOGIN: u32 = code(b"lgit"); // keyAELaunchedAsLogInItem

/// Whether macOS opens this app at login. `None` when it was turned off in System Settings,
/// where only the person can allow it again.
pub fn opens_at_login() -> Option<bool> {
    // SAFETY: takes nothing and may be called from any thread.
    match unsafe { SMAppService::mainAppService().status() } {
        SMAppServiceStatus::Enabled => Some(true),
        SMAppServiceStatus::RequiresApproval => None,
        _ => Some(false),
    }
}

pub fn set_opens_at_login(on: bool) -> Result<(), Error> {
    // SAFETY: as above.
    let service = unsafe { SMAppService::mainAppService() };
    // SAFETY: `service` is valid, and errors come back as a value.
    let result = unsafe {
        if on {
            service.registerAndReturnError()
        } else {
            service.unregisterAndReturnError()
        }
    };
    result.map_err(|_| Error::LoginRefused)
}

pub fn open_login_settings() {
    // SAFETY: takes nothing and only opens System Settings.
    unsafe { SMAppService::openSystemSettingsLoginItems() }
}

/// Call it on the main thread. Only true while the app is starting: macOS says why in the event it is handling then.
pub fn started_at_login() -> bool {
    on_main();
    let Some(event) = NSAppleEventManager::sharedAppleEventManager().currentAppleEvent() else { return false };
    event.eventID() == OPEN_APP
        && event.paramDescriptorForKeyword(REASON).is_some_and(|reason| reason.enumCodeValue() == AT_LOGIN)
}
