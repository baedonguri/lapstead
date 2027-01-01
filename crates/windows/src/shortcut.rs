//! Keys that reach this app whichever one is in front. Windows reports only these, so nothing watches the keyboard.

use lapstead_core::{Action, Error, Shortcut};
use std::sync::mpsc::channel;
use std::sync::OnceLock;
use std::thread::JoinHandle;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetMessageW, PeekMessageW, PostThreadMessageW, MSG, PM_NOREMOVE, WM_HOTKEY, WM_QUIT,
};

static PRESSED: OnceLock<Box<dyn Fn(Action) + Send + Sync>> = OnceLock::new();

/// Calls back on any thread when a registered shortcut goes down, once however long it is held.
/// Only the first call counts.
pub fn on_press(pressed: impl Fn(Action) + Send + Sync + 'static) {
    let _ = PRESSED.set(Box::new(pressed));
}

/// A shortcut that belongs to this app until this is dropped. Windows ties it to the thread that asked for it.
pub struct Registered {
    thread: u32,
    waiting: Option<JoinHandle<()>>,
}

impl Registered {
    /// Fails when another app has the shortcut, or Windows itself.
    pub fn new(action: Action, shortcut: &Shortcut) -> Result<Self, Error> {
        let (held, key) = keys(shortcut).ok_or(Error::ShortcutRefused)?;
        let (tell, answer) = channel();
        let wait = move || {
            // Windows only takes a message for a thread that has asked for one before.
            // SAFETY: the message outlives the call, which finds none.
            let _ = unsafe { PeekMessageW(&mut MSG::default(), None, WM_QUIT, WM_QUIT, PM_NOREMOVE) };
            // SAFETY: takes no pointers.
            let registered = unsafe { RegisterHotKey(None, 1, held | MOD_NOREPEAT, key) };
            // SAFETY: takes nothing.
            let thread = registered.is_ok().then(|| unsafe { GetCurrentThreadId() });
            let _ = tell.send(thread);
            if thread.is_some() {
                report_presses(action);
                // SAFETY: the shortcut registered above, by the same thread.
                let _ = unsafe { UnregisterHotKey(None, 1) };
            }
        };
        let waiting = std::thread::Builder::new().name("shortcut".into()).spawn(wait);
        let waiting = waiting.map_err(|_| Error::ShortcutRefused)?;
        let thread = answer.recv().ok().flatten().ok_or(Error::ShortcutRefused)?;
        Ok(Self { thread, waiting: Some(waiting) })
    }
}

/// Waits, so the same keys are free for the next one.
impl Drop for Registered {
    fn drop(&mut self) {
        // SAFETY: the thread runs until it gets this message, so the number is still its own.
        let told = unsafe { PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0)) };
        if let Some(waiting) = self.waiting.take().filter(|_| told.is_ok()) {
            let _ = waiting.join();
        }
    }
}

/// Until the thread is told to quit.
fn report_presses(action: Action) {
    let mut message = MSG::default();
    // SAFETY: `message` outlives the call. An error counts as the end, too.
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
        if let (WM_HOTKEY, Some(pressed)) = (message.message, PRESSED.get()) {
            pressed(action);
        }
    }
}

/// Windows names the key of a letter or a number by what it types, also on a keyboard with another order. The label
/// is exactly that.
fn keys(shortcut: &Shortcut) -> Option<(HOT_KEY_MODIFIERS, u32)> {
    let [key @ (b'A'..=b'Z' | b'0'..=b'9')] = shortcut.label.as_bytes() else { return None };
    let held =
        [(shortcut.ctrl, MOD_CONTROL), (shortcut.alt, MOD_ALT), (shortcut.shift, MOD_SHIFT), (shortcut.meta, MOD_WIN)];
    let held = held.into_iter().filter(|(is_held, _)| *is_held);
    Some((held.fold(HOT_KEY_MODIFIERS::default(), |all, (_, key)| all | key), (*key).into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shortcut(label: &str) -> Shortcut {
        Shortcut { key: "KeyY".into(), label: label.into(), ctrl: true, alt: true, ..Shortcut::default() }
    }

    #[test]
    fn a_key_goes_by_what_it_types() {
        assert_eq!(keys(&shortcut("Z")), Some((MOD_CONTROL | MOD_ALT, 0x5A)));
        for label in ["", "ㅋ", "z", "AB", "+"] {
            assert_eq!(keys(&shortcut(label)), None, "{label}");
        }
    }

    #[test]
    fn a_shortcut_is_free_again_once_it_is_dropped() {
        let first = Registered::new(Action::Restore, &shortcut("9")).unwrap();
        assert!(Registered::new(Action::Restore, &shortcut("9")).is_err());
        drop(first);
        assert!(Registered::new(Action::Restore, &shortcut("9")).is_ok());
    }
}
