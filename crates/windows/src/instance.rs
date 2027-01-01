//! Starting the app while it runs already. macOS brings the running one to the front by itself, Windows would
//! start a second one.

use crate::{listener, this_app};
use windows::core::HSTRING;
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows::Win32::System::Threading::CreateMutexW;

/// Whether no other copy of this app runs for the person. If one does, it is told that it was asked for.
pub fn is_only_one(at_login: bool) -> bool {
    let name = HSTRING::from(format!(r"Local\{}", this_app::name()));
    // The first one keeps it until it ends, so it is never closed.
    // SAFETY: the text outlives the call, and the error is read before anything else can change it.
    let exists = unsafe { CreateMutexW(None, false, &name).is_ok() && GetLastError() == ERROR_ALREADY_EXISTS };
    if exists && !at_login {
        listener::tell_running_app();
    }
    !exists
}
