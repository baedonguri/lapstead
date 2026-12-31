//! Starting the app when the person logs in. The app writes itself into a list that Windows reads at login. In its
//! settings Windows lists the same apps, and keeps there which of them the person turned off.

use crate::{registry, this_app};
use lapstead_core::Error;

const LIST: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const TURNED_OFF: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
/// Only the entry in the list starts the app with it.
const AT_LOGIN: &str = "--at-login";

pub fn started_at_login() -> bool {
    std::env::args().any(|argument| argument == AT_LOGIN)
}

/// Whether Windows opens this app at login. `None` when it was turned off in the settings of Windows, where only
/// the person can allow it again.
pub fn opens_at_login() -> Option<bool> {
    let name = this_app::name();
    if !registry::exists(LIST, &name) {
        return Some(false);
    }
    let is_off = registry::bytes(TURNED_OFF, &name).is_some_and(|state| is_turned_off(&state));
    (!is_off).then_some(true)
}

/// Windows writes an odd number in front of the time when an app was turned off, and an even one without a time
/// for an app that is on.
fn is_turned_off(state: &[u8]) -> bool {
    state.first().is_some_and(|first| first % 2 == 1)
}

pub fn set_opens_at_login(on: bool) -> Result<(), Error> {
    let name = this_app::name();
    let result = if on {
        registry::set_text(LIST, &name, &format!("\"{}\" {AT_LOGIN}", this_app::path().display()))
    } else {
        registry::remove(LIST, &name)
    };
    result.map_err(|_| Error::LoginRefused)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_at_login_once_it_is_in_the_list() {
        assert_eq!(opens_at_login(), Some(false));
        set_opens_at_login(true).unwrap();
        assert_eq!(opens_at_login(), Some(true));
        set_opens_at_login(false).unwrap();
        assert_eq!(opens_at_login(), Some(false));
    }

    #[test]
    fn windows_marks_what_was_turned_off_with_an_odd_number() {
        assert!(is_turned_off(&[3, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8]));
        assert!(!is_turned_off(&[2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]) && !is_turned_off(&[]));
    }
}
