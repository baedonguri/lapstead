//! The part of Windows behind its shell, icons and notifications (COM) wants every thread to sign in first.

use windows::core::{Result, PWSTR};
use windows::Win32::System::Com::{
    CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT, COINIT_APARTMENTTHREADED, COINIT_MULTITHREADED,
};

/// Takes a text that Windows made for the caller, and frees it.
///
/// # Safety
/// The text must end with a zero, and nobody else may use it.
pub unsafe fn text(text: PWSTR) -> Result<String> {
    // SAFETY: the caller promises it.
    let copy = unsafe { text.to_string() };
    // SAFETY: the same, and nobody uses it after this.
    unsafe { CoTaskMemFree(Some(text.0.cast())) };
    Ok(copy?)
}

/// Keeps this thread signed in until it is dropped, on the same thread.
pub struct Apartment {
    /// Whether the thread was signed in here, and so has to be signed out.
    entered: bool,
    /// Keeps it on its thread.
    _here: std::marker::PhantomData<*const ()>,
}

impl Apartment {
    /// A thread that someone else signed in, in whatever way, can be used as it is.
    pub fn enter() -> Self {
        Self::enter_as(COINIT_MULTITHREADED)
    }

    /// For a thread that shows windows of Windows itself, such as the file dialog.
    pub fn enter_for_windows() -> Self {
        Self::enter_as(COINIT_APARTMENTTHREADED)
    }

    fn enter_as(kind: COINIT) -> Self {
        // SAFETY: may be called on any thread. Every success is paired with one call in `drop`.
        let entered = unsafe { CoInitializeEx(None, kind) }.is_ok();
        Self { entered, _here: std::marker::PhantomData }
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        if self.entered {
            // SAFETY: pairs with the successful call in `enter`, on the same thread.
            unsafe { CoUninitialize() };
        }
    }
}
