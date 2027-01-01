//! Opening an address: a page in the browser, or one of the settings of Windows.

use crate::com::Apartment;
use windows::core::{w, HSTRING};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

pub fn open(address: &str) {
    let _apartment = Apartment::enter();
    // SAFETY: the texts outlive the call.
    unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(address), None, None, SW_SHOWNORMAL) };
}
